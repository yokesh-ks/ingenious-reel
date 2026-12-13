// Transcriber: STT engine interface + whisper-cli subprocess backend.
// Implements VideoTranscriber trait (ADR-002).
// Engine choice is deferred to ADR-003 benchmark; this uses whisper-cli (subprocess)
// as the interim default, keeping build-time requirements minimal.

use anyhow::Result;
use ingenious_skills::{
    TranscribeOptions, TranscribeOutput, TranscriptFormat, TranscriptSegment, VideoTranscriber,
};
use std::path::Path;
use std::process::Command;
use tokio::task;

use crate::transcription::subtitles;

pub struct WhisperCliTranscriber {
    /// Path to the whisper-cli (or whisper.cpp main) binary.
    pub binary: String,
    /// Path to the ggml model file.
    pub model_path: String,
}

impl WhisperCliTranscriber {
    pub fn new(binary: impl Into<String>, model_path: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
            model_path: model_path.into(),
        }
    }
}

impl VideoTranscriber for WhisperCliTranscriber {
    async fn transcribe(
        &self,
        audio_path: &Path,
        opts: &TranscribeOptions,
    ) -> Result<TranscribeOutput> {
        let binary = self.binary.clone();
        let model = self.model_path.clone();
        let audio = audio_path.to_owned();
        let opts = opts.clone();

        task::spawn_blocking(move || transcribe_blocking(&binary, &model, &audio, &opts))
            .await
            .map_err(|e| anyhow::anyhow!("spawn_blocking: {e}"))?
    }
}

fn transcribe_blocking(
    binary: &str,
    model: &str,
    audio: &Path,
    opts: &TranscribeOptions,
) -> Result<TranscribeOutput> {
    std::fs::create_dir_all(&opts.output_dir)?;

    // Run whisper-cli with JSON output.
    let json_path = opts.output_dir.join("transcript.json");
    let mut args = vec![
        "-m".to_owned(),
        model.to_owned(),
        "-f".to_owned(),
        audio.to_str().unwrap_or("").to_owned(),
        "-oj".to_owned(), // output JSON
        "-of".to_owned(),
        opts.output_dir.to_str().unwrap_or("").to_owned(),
    ];

    if let Some(lang) = &opts.language {
        args.push("-l".to_owned());
        args.push(lang.clone());
    }

    let output = Command::new(binary)
        .args(&args)
        .output()
        .map_err(|e| crate::error::TranscribeError::ModelLoad(format!("whisper spawn: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(crate::error::TranscribeError::InferenceFailed(stderr).into());
    }

    // Parse the JSON output.
    let raw = if json_path.exists() {
        std::fs::read_to_string(&json_path)?
    } else {
        // Some whisper builds write to stdout instead of a file.
        String::from_utf8_lossy(&output.stdout).to_string()
    };

    let segments = parse_whisper_json(&raw)?;
    let language = extract_language_from_json(&raw);

    // Export requested formats.
    let mut output_paths = vec![(TranscriptFormat::Json, json_path.clone())];
    for fmt in &opts.formats {
        match fmt {
            TranscriptFormat::Json => {} // already written by whisper
            TranscriptFormat::Vtt => {
                let p = opts.output_dir.join("transcript.vtt");
                subtitles::write_vtt(&segments, &p)?;
                output_paths.push((TranscriptFormat::Vtt, p));
            }
            TranscriptFormat::Srt => {
                let p = opts.output_dir.join("transcript.srt");
                subtitles::write_srt(&segments, &p)?;
                output_paths.push((TranscriptFormat::Srt, p));
            }
            TranscriptFormat::Txt => {
                let p = opts.output_dir.join("transcript.txt");
                subtitles::write_txt(&segments, &p)?;
                output_paths.push((TranscriptFormat::Txt, p));
            }
        }
    }

    Ok(TranscribeOutput {
        segments,
        language,
        output_paths,
    })
}

fn parse_whisper_json(raw: &str) -> Result<Vec<TranscriptSegment>> {
    let json: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| crate::error::TranscribeError::InferenceFailed(e.to_string()))?;

    let mut segments = Vec::new();

    // whisper-cli JSON schema: { "transcription": [ { "offsets": { "from": ms, "to": ms }, "text": "..." } ] }
    if let Some(arr) = json["transcription"].as_array() {
        for item in arr {
            let start = item["offsets"]["from"].as_f64().unwrap_or(0.0) / 1000.0;
            let end = item["offsets"]["to"].as_f64().unwrap_or(0.0) / 1000.0;
            let text = item["text"].as_str().unwrap_or("").trim().to_owned();
            if !text.is_empty() {
                segments.push(TranscriptSegment {
                    start_secs: start,
                    end_secs: end,
                    text,
                });
            }
        }
        return Ok(segments);
    }

    // Fallback: segments array.
    if let Some(arr) = json["segments"].as_array() {
        for item in arr {
            let start = item["start"].as_f64().unwrap_or(0.0);
            let end = item["end"].as_f64().unwrap_or(0.0);
            let text = item["text"].as_str().unwrap_or("").trim().to_owned();
            if !text.is_empty() {
                segments.push(TranscriptSegment {
                    start_secs: start,
                    end_secs: end,
                    text,
                });
            }
        }
    }

    Ok(segments)
}

fn extract_language_from_json(raw: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(raw).ok()?;
    json["result"]["language"]
        .as_str()
        .or_else(|| json["language"].as_str())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_whisper_json_transcription_format() {
        let raw = r#"{
            "transcription": [
                {"offsets": {"from": 0, "to": 2000}, "text": "Hello world."},
                {"offsets": {"from": 2000, "to": 4000}, "text": "Second line."}
            ]
        }"#;
        let segs = parse_whisper_json(raw).unwrap();
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].text, "Hello world.");
        assert!((segs[0].start_secs - 0.0).abs() < 0.001);
        assert!((segs[1].start_secs - 2.0).abs() < 0.001);
    }

    #[test]
    fn parse_whisper_json_segments_format() {
        let raw = r#"{"segments": [{"start": 0.0, "end": 1.5, "text": " Hi there."}]}"#;
        let segs = parse_whisper_json(raw).unwrap();
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].text, "Hi there.");
    }

    #[test]
    fn parse_whisper_json_empty_text_filtered() {
        let raw = r#"{"transcription": [{"offsets": {"from": 0, "to": 1000}, "text": "   "}]}"#;
        let segs = parse_whisper_json(raw).unwrap();
        assert_eq!(segs.len(), 0);
    }
}
