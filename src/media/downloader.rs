// Downloader: yt-dlp subprocess wrapper.
// Implements VideoDownloader trait for the video-downloader skill (ADR-002).

use crate::error::DownloadError;
use crate::skills::{DownloadOptions, DownloadOutput, VideoDownloader, VideoMetadata};
use anyhow::Result;
use std::path::Path;
use std::process::Command;
use tokio::task;

pub struct YtDlpDownloader {
    /// Path to the yt-dlp binary; defaults to "yt-dlp" on PATH.
    pub binary: String,
}

impl Default for YtDlpDownloader {
    fn default() -> Self {
        Self {
            binary: "yt-dlp".into(),
        }
    }
}

impl YtDlpDownloader {
    pub fn new(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
        }
    }
}

impl VideoDownloader for YtDlpDownloader {
    async fn download(&self, url: &str, opts: &DownloadOptions) -> Result<DownloadOutput> {
        let binary = self.binary.clone();
        let url = url.to_owned();
        let opts = opts.clone();

        task::spawn_blocking(move || download_blocking(&binary, &url, &opts))
            .await
            .map_err(|e| anyhow::anyhow!("spawn_blocking: {e}"))?
    }

    async fn metadata(&self, url: &str) -> Result<VideoMetadata> {
        let binary = self.binary.clone();
        let url = url.to_owned();

        task::spawn_blocking(move || fetch_metadata_blocking(&binary, &url))
            .await
            .map_err(|e| anyhow::anyhow!("spawn_blocking: {e}"))?
    }
}

// ── Blocking helpers (run in spawn_blocking) ──────────────────────────────────

fn download_blocking(binary: &str, url: &str, opts: &DownloadOptions) -> Result<DownloadOutput> {
    let out_dir = &opts.output_dir;
    std::fs::create_dir_all(out_dir)?;

    let format_str = opts
        .max_height
        .map(|h| format!("bestvideo[height<={}]+bestaudio/best[height<={}]", h, h))
        .or_else(|| opts.format.clone())
        .unwrap_or_else(|| "bestvideo+bestaudio/best".into());

    let output_template = out_dir.join("%(id)s.%(ext)s");

    let output = Command::new(binary)
        .args([
            "--no-playlist",
            "--write-info-json",
            "--format",
            &format_str,
            "-o",
            output_template.to_str().unwrap_or("%(id)s.%(ext)s"),
            url,
        ])
        .output()
        .map_err(DownloadError::ProcessSpawn)?;

    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(DownloadError::SubprocessFailed { code, stderr }.into());
    }

    // Find the downloaded video file.
    let video_path = find_downloaded_file(out_dir)?;
    let metadata = read_info_json(out_dir, &video_path)?;

    Ok(DownloadOutput {
        video_path,
        metadata,
    })
}

fn fetch_metadata_blocking(binary: &str, url: &str) -> Result<VideoMetadata> {
    let output = Command::new(binary)
        .args(["--dump-json", "--no-playlist", url])
        .output()
        .map_err(DownloadError::ProcessSpawn)?;

    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(DownloadError::SubprocessFailed { code, stderr }.into());
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| DownloadError::OutputParse(e.to_string()))?;

    Ok(parse_metadata_json(&json))
}

fn find_downloaded_file(dir: &Path) -> Result<std::path::PathBuf> {
    let video_exts = ["mp4", "mkv", "webm", "avi", "mov", "flv", "m4v"];
    let entry = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .find(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .map(|ext| video_exts.contains(&ext))
                .unwrap_or(false)
        })
        .ok_or_else(|| DownloadError::OutputParse("no video file found after download".into()))?;
    Ok(entry.path())
}

fn read_info_json(dir: &Path, video_path: &Path) -> Result<VideoMetadata> {
    let stem = video_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let info_path = dir.join(format!("{stem}.info.json"));

    if info_path.exists() {
        let raw = std::fs::read_to_string(&info_path)?;
        let json: serde_json::Value =
            serde_json::from_str(&raw).map_err(|e| DownloadError::OutputParse(e.to_string()))?;
        Ok(parse_metadata_json(&json))
    } else {
        // No info JSON — return minimal metadata from the filename.
        Ok(VideoMetadata {
            title: video_path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::to_owned),
            ..Default::default()
        })
    }
}

pub fn parse_metadata_json(json: &serde_json::Value) -> VideoMetadata {
    VideoMetadata {
        title: json["title"].as_str().map(str::to_owned),
        duration_secs: json["duration"].as_f64(),
        width: json["width"].as_u64().map(|n| n as u32),
        height: json["height"].as_u64().map(|n| n as u32),
        fps: json["fps"].as_f64(),
        format: json["ext"].as_str().map(str::to_owned),
        uploader: json["uploader"].as_str().map(str::to_owned),
        upload_date: json["upload_date"].as_str().map(str::to_owned),
        description: json["description"].as_str().map(str::to_owned),
        ext: json["ext"].as_str().map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_metadata_json_handles_partial_data() {
        let json = serde_json::json!({
            "title": "Test Video",
            "duration": 120.5,
            "ext": "mp4"
        });
        let m = parse_metadata_json(&json);
        assert_eq!(m.title.as_deref(), Some("Test Video"));
        assert_eq!(m.duration_secs, Some(120.5));
        assert_eq!(m.ext.as_deref(), Some("mp4"));
        assert!(m.width.is_none());
    }
}
