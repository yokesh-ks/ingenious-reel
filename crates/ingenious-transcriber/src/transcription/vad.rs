// VAD: lightweight voice activity detection via ffmpeg silencedetect filter.
// Segments audio into speech regions before passing to STT, reducing inference
// time and memory usage on low-RAM devices (ADR-003 requirement).

use anyhow::Result;
use std::path::Path;
use std::process::Command;

/// A contiguous speech region in the audio.
#[derive(Debug, Clone)]
pub struct SpeechSegment {
    pub start_secs: f64,
    pub end_secs: f64,
}

impl SpeechSegment {
    pub fn duration(&self) -> f64 {
        self.end_secs - self.start_secs
    }
}

/// Detect speech segments in a WAV file using ffmpeg silencedetect.
/// Returns segments longer than `min_duration_secs`.
pub fn detect_speech_segments(
    wav_path: &Path,
    silence_threshold_db: f64,
    min_duration_secs: f64,
) -> Result<Vec<SpeechSegment>> {
    let output = Command::new("ffmpeg")
        .args([
            "-i",
            wav_path.to_str().unwrap_or(""),
            "-af",
            &format!("silencedetect=noise={}dB:d=0.3", silence_threshold_db),
            "-f",
            "null",
            "-",
        ])
        .output()
        .map_err(|e| anyhow::anyhow!("ffmpeg vad spawn: {e}"))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    let silent = parse_silence_events(&stderr);
    let total_duration = probe_duration(wav_path).unwrap_or(0.0);

    let segments = silence_to_speech(silent, total_duration, min_duration_secs);
    Ok(segments)
}

#[derive(Debug)]
struct SilenceEvent {
    start: f64,
    end: Option<f64>,
}

fn parse_silence_events(ffmpeg_stderr: &str) -> Vec<SilenceEvent> {
    let mut events: Vec<SilenceEvent> = Vec::new();

    for line in ffmpeg_stderr.lines() {
        if line.contains("silence_start:") {
            if let Some(t) = extract_float_after(line, "silence_start:") {
                events.push(SilenceEvent {
                    start: t,
                    end: None,
                });
            }
        } else if line.contains("silence_end:") {
            if let Some(t) = extract_float_after(line, "silence_end:") {
                if let Some(last) = events.last_mut() {
                    last.end = Some(t);
                }
            }
        }
    }

    events
}

fn extract_float_after(s: &str, key: &str) -> Option<f64> {
    let idx = s.find(key)?;
    let rest = s[idx + key.len()..].trim();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn silence_to_speech(
    silences: Vec<SilenceEvent>,
    total_duration: f64,
    min_duration_secs: f64,
) -> Vec<SpeechSegment> {
    let mut segments = Vec::new();
    let mut pos = 0.0f64;

    for silence in &silences {
        if silence.start > pos + min_duration_secs {
            segments.push(SpeechSegment {
                start_secs: pos,
                end_secs: silence.start,
            });
        }
        pos = silence.end.unwrap_or(silence.start + 0.3);
    }

    if total_duration > 0.0 && total_duration - pos > min_duration_secs {
        segments.push(SpeechSegment {
            start_secs: pos,
            end_secs: total_duration,
        });
    }

    segments
}

fn probe_duration(path: &Path) -> Option<f64> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            path.to_str()?,
        ])
        .output()
        .ok()?;

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    json["format"]["duration"]
        .as_str()
        .and_then(|d| d.parse().ok())
}

/// Fallback: if VAD fails or the file is short, treat the whole file as one segment.
pub fn whole_file_segment(duration_secs: f64) -> Vec<SpeechSegment> {
    vec![SpeechSegment {
        start_secs: 0.0,
        end_secs: duration_secs,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_float_after_basic() {
        assert_eq!(
            extract_float_after("silence_start: 3.50 |", "silence_start:"),
            Some(3.50)
        );
        assert_eq!(
            extract_float_after("silence_end: 7.0 |", "silence_end:"),
            Some(7.0)
        );
    }

    #[test]
    fn silence_to_speech_generates_correct_segments() {
        let silences = vec![
            SilenceEvent {
                start: 5.0,
                end: Some(10.0),
            },
            SilenceEvent {
                start: 20.0,
                end: Some(25.0),
            },
        ];
        let segs = silence_to_speech(silences, 30.0, 1.0);
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0].start_secs, 0.0);
        assert_eq!(segs[0].end_secs, 5.0);
        assert_eq!(segs[1].start_secs, 10.0);
        assert_eq!(segs[1].end_secs, 20.0);
        assert_eq!(segs[2].start_secs, 25.0);
        assert_eq!(segs[2].end_secs, 30.0);
    }

    #[test]
    fn whole_file_segment_covers_full_duration() {
        let segs = whole_file_segment(60.0);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].start_secs, 0.0);
        assert_eq!(segs[0].end_secs, 60.0);
    }
}
