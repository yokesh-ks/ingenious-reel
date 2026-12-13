// MetadataExtractor: ffprobe JSON → VideoMetadata struct.
// Uses ffprobe subprocess to avoid reimplementing container parsing.

use crate::error::DownloadError;
use anyhow::Result;
use ingenious_skills::VideoMetadata;
use std::path::Path;
use std::process::Command;

/// Extract video metadata from a local file using ffprobe.
pub fn extract(path: &Path) -> Result<VideoMetadata> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
            path.to_str().unwrap_or(""),
        ])
        .output()
        .map_err(DownloadError::ProcessSpawn)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(DownloadError::OutputParse(format!("ffprobe failed: {stderr}")).into());
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| DownloadError::OutputParse(e.to_string()))?;

    Ok(parse_ffprobe_json(&json, path))
}

fn parse_ffprobe_json(json: &serde_json::Value, path: &Path) -> VideoMetadata {
    let format = &json["format"];
    let streams = json["streams"].as_array();

    let video_stream =
        streams.and_then(|s| s.iter().find(|s| s["codec_type"].as_str() == Some("video")));

    let (width, height, fps) = video_stream
        .map(|s| {
            let w = s["width"].as_u64().map(|n| n as u32);
            let h = s["height"].as_u64().map(|n| n as u32);
            let fps = parse_rate(s["r_frame_rate"].as_str());
            (w, h, fps)
        })
        .unwrap_or((None, None, None));

    let duration_secs = format["duration"]
        .as_str()
        .and_then(|d| d.parse::<f64>().ok());

    let title = format["tags"]["title"]
        .as_str()
        .or_else(|| path.file_stem().and_then(|s| s.to_str()))
        .map(str::to_owned);

    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_owned);

    VideoMetadata {
        title,
        duration_secs,
        width,
        height,
        fps,
        format: ext.clone(),
        uploader: None,
        upload_date: None,
        description: None,
        ext,
        chapters: vec![],
    }
}

fn parse_rate(r: Option<&str>) -> Option<f64> {
    let r = r?;
    if let Some((num, den)) = r.split_once('/') {
        let n: f64 = num.parse().ok()?;
        let d: f64 = den.parse().ok()?;
        if d == 0.0 {
            return None;
        }
        Some(n / d)
    } else {
        r.parse().ok()
    }
}

/// Validate that a URL is a supported scheme for yt-dlp (basic check).
pub fn validate_url(url: &str) -> bool {
    url.starts_with("https://")
        || url.starts_with("http://")
        || url.starts_with("youtube.com/")
        || url.starts_with("youtu.be/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rate_handles_fraction() {
        assert_eq!(parse_rate(Some("30000/1001")), Some(30000.0 / 1001.0));
        assert_eq!(parse_rate(Some("25/1")), Some(25.0));
        assert_eq!(parse_rate(Some("0/0")), None);
    }

    #[test]
    fn validate_url_accepts_https() {
        assert!(validate_url("https://youtube.com/watch?v=abc"));
        assert!(!validate_url("ftp://example.com/video.mp4"));
    }
}
