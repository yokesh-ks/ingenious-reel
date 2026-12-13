// Media infrastructure: download, metadata extraction, audio/frame extraction.
// All heavy lifting is delegated to external tools (yt-dlp, ffmpeg) via subprocess.

pub mod audio;
pub mod downloader;
pub mod frames;
pub mod metadata;
