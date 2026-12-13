// AudioExtractor: ffmpeg subprocess → 16 kHz mono WAV.
// All STT engines require 16 kHz mono WAV as input (ADR-003).

use crate::error::AnalyzeError;
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Extract a 16 kHz mono WAV from the given video file.
/// Returns the path to the produced WAV file.
pub fn extract_wav(video_path: &Path, output_dir: &Path) -> Result<PathBuf> {
    if !video_path.exists() {
        return Err(AnalyzeError::VideoNotFound(video_path.to_owned()).into());
    }

    std::fs::create_dir_all(output_dir).map_err(AnalyzeError::OutputWrite)?;

    let stem = video_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("audio");
    let out_path = output_dir.join(format!("{stem}.wav"));

    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vn",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "-ac",
            "1",
            out_path.to_str().unwrap_or(""),
        ])
        .output()
        .map_err(|e| AnalyzeError::FrameExtraction(format!("ffmpeg spawn: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AnalyzeError::FrameExtraction(format!(
            "ffmpeg audio extraction failed: {stderr}"
        ))
        .into());
    }

    Ok(out_path)
}

/// Probe a WAV file to verify it is 16 kHz mono (best-effort).
/// Returns Ok(()) if the file appears correct, Err with explanation otherwise.
pub fn verify_wav(path: &Path) -> Result<()> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_streams",
            path.to_str().unwrap_or(""),
        ])
        .output();

    let Ok(output) = output else {
        // ffprobe not available — skip validation
        return Ok(());
    };

    if !output.status.success() {
        return Ok(()); // best effort
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    if let Some(streams) = json["streams"].as_array() {
        for s in streams {
            if s["codec_type"].as_str() == Some("audio") {
                let rate = s["sample_rate"]
                    .as_str()
                    .and_then(|r| r.parse::<u32>().ok());
                let channels = s["channels"].as_u64();
                if let (Some(rate), Some(ch)) = (rate, channels) {
                    if rate != 16000 || ch != 1 {
                        return Err(crate::error::TranscribeError::AudioInvalid(format!(
                            "expected 16000 Hz mono, got {rate} Hz {ch}-channel"
                        ))
                        .into());
                    }
                }
                break;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_wav_fails_for_missing_video() {
        let result = extract_wav(Path::new("/no/such/video.mp4"), Path::new("/tmp"));
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("not found") || msg.contains("video"),
            "unexpected: {msg}"
        );
    }
}
