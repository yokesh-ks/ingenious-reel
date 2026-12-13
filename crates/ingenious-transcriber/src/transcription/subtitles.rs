// SubtitleExporter: write VTT, SRT, plain text from TranscriptSegments.

use crate::error::TranscribeError;
use ingenious_skills::TranscriptSegment;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

pub fn write_vtt(segments: &[TranscriptSegment], path: &Path) -> Result<(), TranscribeError> {
    let mut buf = String::from("WEBVTT\n\n");
    for (i, seg) in segments.iter().enumerate() {
        writeln!(
            buf,
            "{}\n{} --> {}\n{}\n",
            i + 1,
            format_vtt_time(seg.start_secs),
            format_vtt_time(seg.end_secs),
            seg.text.trim(),
        )
        .expect("write to string is infallible");
    }
    write_file(path, buf.as_bytes())
}

pub fn write_srt(segments: &[TranscriptSegment], path: &Path) -> Result<(), TranscribeError> {
    let mut buf = String::new();
    for (i, seg) in segments.iter().enumerate() {
        writeln!(
            buf,
            "{}\n{} --> {}\n{}\n",
            i + 1,
            format_srt_time(seg.start_secs),
            format_srt_time(seg.end_secs),
            seg.text.trim(),
        )
        .expect("write to string is infallible");
    }
    write_file(path, buf.as_bytes())
}

pub fn write_txt(segments: &[TranscriptSegment], path: &Path) -> Result<(), TranscribeError> {
    let text: String = segments
        .iter()
        .map(|s| s.text.trim())
        .collect::<Vec<_>>()
        .join(" ");
    write_file(path, text.as_bytes())
}

pub fn write_json(segments: &[TranscriptSegment], path: &Path) -> Result<(), TranscribeError> {
    let json = serde_json::to_vec_pretty(segments)
        .map_err(|e| TranscribeError::OutputWrite(std::io::Error::other(e)))?;
    write_file(path, &json)
}

fn write_file(path: &Path, data: &[u8]) -> Result<(), TranscribeError> {
    let mut f = std::fs::File::create(path).map_err(TranscribeError::OutputWrite)?;
    f.write_all(data).map_err(TranscribeError::OutputWrite)
}

// ── Time formatting ───────────────────────────────────────────────────────────

/// Format seconds as HH:MM:SS.mmm (VTT).
fn format_vtt_time(secs: f64) -> String {
    format_time(secs, '.')
}

/// Format seconds as HH:MM:SS,mmm (SRT — comma instead of dot).
fn format_srt_time(secs: f64) -> String {
    format_time(secs, ',')
}

fn format_time(secs: f64, ms_sep: char) -> String {
    let total_ms = (secs * 1000.0) as u64;
    let ms = total_ms % 1000;
    let total_s = total_ms / 1000;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h:02}:{m:02}:{s:02}{ms_sep}{ms:03}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_segments() -> Vec<TranscriptSegment> {
        vec![
            TranscriptSegment {
                start_secs: 0.0,
                end_secs: 1.5,
                text: "Hello world.".into(),
            },
            TranscriptSegment {
                start_secs: 1.5,
                end_secs: 3.0,
                text: "Second line.".into(),
            },
        ]
    }

    #[test]
    fn format_vtt_time_correct() {
        assert_eq!(format_vtt_time(0.0), "00:00:00.000");
        assert_eq!(format_vtt_time(3661.5), "01:01:01.500");
    }

    #[test]
    fn format_srt_time_uses_comma() {
        assert_eq!(format_srt_time(1.234), "00:00:01,234");
    }

    #[test]
    fn write_vtt_produces_correct_header() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("test.vtt");
        write_vtt(&sample_segments(), &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("WEBVTT"));
        assert!(content.contains("Hello world."));
    }

    #[test]
    fn write_srt_numbered_correctly() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("test.srt");
        write_srt(&sample_segments(), &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("1\n"));
        assert!(content.contains("2\n"));
        assert!(content.contains(","));
    }

    #[test]
    fn write_txt_joins_segments() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("test.txt");
        write_txt(&sample_segments(), &path).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("Hello world."));
        assert!(content.contains("Second line."));
    }
}
