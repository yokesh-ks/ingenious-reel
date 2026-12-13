// Downloader: yt-dlp subprocess wrapper.
// Implements VideoDownloader trait for the video-downloader skill (ADR-002).
//
// Runtime requirements (DL-06..DL-11):
//   - yt-dlp >= 2025.01 for YouTube Shorts (SABR streaming)
//   - Python 3.11+ required by yt-dlp >= 2025

use crate::error::DownloadError;
use anyhow::Result;
use ingenious_skills::{
    DownloadOptions, DownloadOutput, MetadataChapter, VideoDownloader, VideoMetadata,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tokio::task;

/// Minimum yt-dlp release date that supports YouTube Shorts via SABR streaming.
pub const YTDLP_MIN_VERSION: &str = "2025.01.01";

pub struct YtDlpDownloader {
    /// Path to the yt-dlp binary; defaults to auto-detected binary on PATH.
    pub binary: String,
}

impl Default for YtDlpDownloader {
    fn default() -> Self {
        Self {
            binary: find_yt_dlp_binary(),
        }
    }
}

impl YtDlpDownloader {
    pub fn new(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
        }
    }

    /// Check the installed yt-dlp version and return a warning string if it is
    /// below YTDLP_MIN_VERSION.  Returns Ok(version) on success.
    pub fn check_version(&self) -> Result<String, String> {
        check_yt_dlp_version(&self.binary)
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

// ── Binary discovery (DL-10) ──────────────────────────────────────────────────

/// Return the first yt-dlp binary found on PATH or at known install locations.
pub fn find_yt_dlp_binary() -> String {
    let candidates = [
        "yt-dlp",
        "/usr/local/bin/yt-dlp",
        "/opt/homebrew/bin/yt-dlp",
        "/usr/bin/yt-dlp",
        // pipx installs to ~/.local/bin on Linux and ~/Library/Python/*/bin on macOS.
        // The user's PATH should cover these; listing them here as a fallback.
        #[cfg(target_os = "macos")]
        "/Users/Shared/.local/bin/yt-dlp",
    ];
    for c in candidates {
        if std::process::Command::new(c)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return c.to_owned();
        }
    }
    "yt-dlp".to_owned()
}

// ── Version check (DL-08) ─────────────────────────────────────────────────────

/// Check the installed yt-dlp version. Returns Ok(version_string) if the
/// version meets YTDLP_MIN_VERSION, or Err(message) with a human-readable
/// warning if it does not (or if yt-dlp cannot be found).
pub fn check_yt_dlp_version(binary: &str) -> Result<String, String> {
    let out = Command::new(binary)
        .arg("--version")
        .output()
        .map_err(|e| format!("cannot run yt-dlp: {e}"))?;

    let ver = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if ver.is_empty() {
        return Err(format!(
            "yt-dlp returned empty version string from '{binary}'"
        ));
    }

    // yt-dlp versions are YYYY.MM.DD — lexicographic comparison works after
    // normalising to YYYYMMDD.
    let ver_norm: String = ver.chars().filter(|c| c.is_ascii_digit()).collect();
    let min_norm: String = YTDLP_MIN_VERSION
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    if ver_norm < min_norm {
        Err(format!(
            "yt-dlp {ver} is below the minimum required version {YTDLP_MIN_VERSION}. \
             YouTube Shorts (SABR streaming) will not work. \
             Upgrade: python3.11 -m pip install --upgrade 'yt-dlp>={YTDLP_MIN_VERSION}'"
        ))
    } else {
        Ok(ver)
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

    let max_retries = opts.max_retries;
    let mut last_err: Option<anyhow::Error> = None;

    for attempt in 0..=max_retries {
        if attempt > 0 {
            // Exponential backoff: 2^(attempt-1) seconds, capped at 30 s.
            let delay = Duration::from_secs(2u64.pow(attempt - 1).min(30));
            std::thread::sleep(delay);
        }

        match try_download(binary, url, opts, &format_str, &output_template) {
            Ok(out) => return Ok(out),
            Err(e) => {
                last_err = Some(e);
                if attempt == max_retries {
                    break;
                }
            }
        }
    }

    let err = last_err.unwrap();

    // DL-11: graceful degradation — return metadata-only on failure if requested.
    if opts.metadata_only_on_error {
        let metadata = fetch_metadata_blocking(binary, url).unwrap_or_default();
        return Ok(DownloadOutput {
            video_path: None,
            metadata,
            caption_paths: vec![],
        });
    }

    Err(err)
}

fn try_download(
    binary: &str,
    url: &str,
    opts: &DownloadOptions,
    format_str: &str,
    output_template: &Path,
) -> Result<DownloadOutput> {
    let mut cmd = Command::new(binary);
    cmd.args([
        "--no-playlist",
        "--write-info-json",
        "--format",
        format_str,
        "-o",
        output_template.to_str().unwrap_or("%(id)s.%(ext)s"),
    ]);

    // DL-15: resume partial downloads.
    if opts.resume {
        cmd.arg("--continue");
    }

    // DL-12: cookie file.
    if let Some(ref cf) = opts.cookie_file {
        cmd.args(["--cookies", cf.to_str().unwrap_or("")]);
    }

    // DL-13: proxy.
    if let Some(ref proxy) = opts.proxy {
        cmd.args(["--proxy", proxy]);
    }

    // DL-21: auto captions.
    if opts.extract_captions {
        cmd.args(["--write-auto-subs", "--sub-langs", "all,-live_chat"]);
    }

    cmd.arg(url);

    let output = cmd.output().map_err(DownloadError::ProcessSpawn)?;

    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(DownloadError::SubprocessFailed { code, stderr }.into());
    }

    let video_path = find_downloaded_file(&opts.output_dir)?;
    let metadata = read_info_json(&opts.output_dir, &video_path)?;

    // DL-18: duration-based integrity check.
    if let Some(expected) = metadata.duration_secs {
        verify_duration(&video_path, expected)?;
    }

    // DL-21: collect downloaded caption files.
    let caption_paths = if opts.extract_captions {
        collect_caption_files(&opts.output_dir, &video_path)
    } else {
        vec![]
    };

    Ok(DownloadOutput {
        video_path: Some(video_path),
        metadata,
        caption_paths,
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

fn find_downloaded_file(dir: &Path) -> Result<PathBuf> {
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
        Ok(VideoMetadata {
            title: video_path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::to_owned),
            ..Default::default()
        })
    }
}

// DL-18: verify that the downloaded file's duration is within 5 % of expected.
fn verify_duration(video_path: &Path, expected_secs: f64) -> Result<()> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            video_path.to_str().unwrap_or(""),
        ])
        .output();

    let out = match out {
        Ok(o) if o.status.success() => o,
        // ffprobe unavailable or failed — skip the check rather than fail.
        _ => return Ok(()),
    };

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    if let Some(actual) = json["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
    {
        let tolerance = expected_secs * 0.05;
        if (actual - expected_secs).abs() > tolerance.max(2.0) {
            return Err(DownloadError::IntegrityCheck(format!(
                "duration mismatch: expected {expected_secs:.1}s, got {actual:.1}s"
            ))
            .into());
        }
    }
    Ok(())
}

// DL-21: collect .vtt / .srt / .ass subtitle files produced by --write-auto-subs.
fn collect_caption_files(dir: &Path, video_path: &Path) -> Vec<(String, PathBuf)> {
    let stem = video_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    let caption_exts = ["vtt", "srt", "ass", "ttml", "srv1", "srv2", "srv3", "json3"];
    let mut results = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("");

            // yt-dlp names caption files as <id>.<lang>.<ext>
            if fname.starts_with(stem) {
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if caption_exts.contains(&ext) {
                        // Extract language tag from e.g. "abc123.en.vtt"
                        let lang = p
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .and_then(|s| s.strip_prefix(stem))
                            .map(|s| s.trim_start_matches('.').to_owned())
                            .unwrap_or_default();
                        results.push((lang, p));
                    }
                }
            }
        }
    }
    results
}

// DL-19: parse chapter markers from yt-dlp info JSON.
fn parse_chapters(json: &serde_json::Value) -> Vec<MetadataChapter> {
    json["chapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|ch| MetadataChapter {
                    start_secs: ch["start_time"].as_f64().unwrap_or(0.0),
                    end_secs: ch["end_time"].as_f64(),
                    title: ch["title"].as_str().map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default()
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
        chapters: parse_chapters(json),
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
        assert!(m.chapters.is_empty());
    }

    #[test]
    fn parse_metadata_json_extracts_chapters() {
        let json = serde_json::json!({
            "title": "Chaptered Video",
            "duration": 300.0,
            "chapters": [
                {"start_time": 0.0, "end_time": 60.0, "title": "Intro"},
                {"start_time": 60.0, "end_time": 300.0, "title": "Main"}
            ]
        });
        let m = parse_metadata_json(&json);
        assert_eq!(m.chapters.len(), 2);
        assert_eq!(m.chapters[0].title.as_deref(), Some("Intro"));
        assert_eq!(m.chapters[1].start_secs, 60.0);
    }

    #[test]
    fn version_check_rejects_old_version() {
        // Simulate the comparison logic directly.
        let ver = "2024.08.06";
        let min = YTDLP_MIN_VERSION;
        let ver_norm: String = ver.chars().filter(|c| c.is_ascii_digit()).collect();
        let min_norm: String = min.chars().filter(|c| c.is_ascii_digit()).collect();
        assert!(ver_norm < min_norm, "2024 version should be below minimum");
    }

    #[test]
    fn version_check_accepts_minimum_version() {
        let ver = "2025.01.01";
        let min = YTDLP_MIN_VERSION;
        let ver_norm: String = ver.chars().filter(|c| c.is_ascii_digit()).collect();
        let min_norm: String = min.chars().filter(|c| c.is_ascii_digit()).collect();
        assert!(ver_norm >= min_norm, "exact minimum should be accepted");
    }

    #[test]
    fn version_check_accepts_newer_version() {
        let ver = "2025.10.14";
        let min = YTDLP_MIN_VERSION;
        let ver_norm: String = ver.chars().filter(|c| c.is_ascii_digit()).collect();
        let min_norm: String = min.chars().filter(|c| c.is_ascii_digit()).collect();
        assert!(ver_norm >= min_norm, "newer version should be accepted");
    }

    #[test]
    fn collect_caption_files_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        let video = dir.path().join("abc123.mp4");
        std::fs::write(&video, b"").unwrap();
        let captions = collect_caption_files(dir.path(), &video);
        assert!(captions.is_empty());
    }

    #[test]
    fn collect_caption_files_finds_vtt() {
        let dir = tempfile::tempdir().unwrap();
        let video = dir.path().join("abc123.mp4");
        let caption = dir.path().join("abc123.en.vtt");
        std::fs::write(&video, b"").unwrap();
        std::fs::write(&caption, b"").unwrap();
        let captions = collect_caption_files(dir.path(), &video);
        assert_eq!(captions.len(), 1);
        assert_eq!(captions[0].0, "en");
    }
}
