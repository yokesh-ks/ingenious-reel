// Component interface contracts for the five top-level skills (ADR-002).
// These are capability boundaries only; implementations live in Phase 3–6.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ── Shared types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VideoMetadata {
    pub title: Option<String>,
    pub duration_secs: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub format: Option<String>,
    pub uploader: Option<String>,
    pub upload_date: Option<String>,
    pub description: Option<String>,
    pub ext: Option<String>,
    pub chapters: Vec<MetadataChapter>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetadataChapter {
    pub start_secs: f64,
    pub end_secs: Option<f64>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadOptions {
    pub output_dir: PathBuf,
    pub format: Option<String>,
    pub max_height: Option<u32>,
    /// Path to a Netscape-format cookies file for age-restricted/private videos.
    pub cookie_file: Option<PathBuf>,
    /// HTTP proxy URL passed to yt-dlp for geo-restricted content.
    pub proxy: Option<String>,
    /// Resume a partial download (-c / --continue).
    pub resume: bool,
    /// Maximum retry attempts on transient failure (0 = no retries).
    pub max_retries: u32,
    /// Extract automatic captions for TR-01 fallback.
    pub extract_captions: bool,
    /// Return metadata only on download failure rather than propagating the error.
    pub metadata_only_on_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadOutput {
    /// None when metadata_only_on_error triggered and the download failed.
    pub video_path: Option<PathBuf>,
    pub metadata: VideoMetadata,
    /// Paths to downloaded caption/subtitle files, keyed by language tag.
    pub caption_paths: Vec<(String, PathBuf)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DetailLevel {
    Minimal,
    Low,
    Standard,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribeOptions {
    pub model: Option<String>,
    pub language: Option<String>,
    pub output_dir: PathBuf,
    pub formats: Vec<TranscriptFormat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptFormat {
    Json,
    Vtt,
    Srt,
    Txt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start_secs: f64,
    pub end_secs: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribeOutput {
    pub segments: Vec<TranscriptSegment>,
    pub language: Option<String>,
    pub output_paths: Vec<(TranscriptFormat, PathBuf)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeOptions {
    pub output_dir: PathBuf,
    pub detail: DetailLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameRef {
    pub path: PathBuf,
    pub timestamp_secs: f64,
    pub is_scene_boundary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeOutput {
    pub frames: Vec<FrameRef>,
    pub scene_boundaries_secs: Vec<f64>,
    pub total_frames_extracted: usize,
    pub deduplicated_frames: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntelligenceOptions {
    pub output_dir: PathBuf,
    pub include_chapters: bool,
    pub include_qa: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub start_secs: f64,
    pub end_secs: Option<f64>,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntelligenceOutput {
    pub summary: String,
    pub chapters: Vec<Chapter>,
    pub report_md_path: Option<PathBuf>,
    pub report_json_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSpec {
    pub include_download: bool,
    pub include_transcription: bool,
    pub include_analysis: bool,
    pub include_intelligence: bool,
    pub detail: DetailLevel,
    pub transcript_formats: Vec<TranscriptFormat>,
}

impl Default for WorkflowSpec {
    fn default() -> Self {
        Self {
            include_download: true,
            include_transcription: true,
            include_analysis: true,
            include_intelligence: true,
            detail: DetailLevel::Standard,
            transcript_formats: vec![TranscriptFormat::Json, TranscriptFormat::Vtt],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestrateOutput {
    pub run_id: String,
    pub report_path: Option<PathBuf>,
    pub download: Option<DownloadOutput>,
    pub transcription: Option<TranscribeOutput>,
    pub analysis: Option<AnalyzeOutput>,
    pub intelligence: Option<IntelligenceOutput>,
}

// ── Skill traits ──────────────────────────────────────────────────────────────

/// Downloads a video and extracts its metadata.
pub trait VideoDownloader: Send + Sync {
    fn download(
        &self,
        url: &str,
        opts: &DownloadOptions,
    ) -> impl std::future::Future<Output = Result<DownloadOutput>> + Send;

    fn metadata(
        &self,
        url: &str,
    ) -> impl std::future::Future<Output = Result<VideoMetadata>> + Send;
}

/// Transcribes audio extracted from a video into timestamped text.
pub trait VideoTranscriber: Send + Sync {
    fn transcribe(
        &self,
        audio_path: &std::path::Path,
        opts: &TranscribeOptions,
    ) -> impl std::future::Future<Output = Result<TranscribeOutput>> + Send;
}

/// Visually inspects video frames and detects scene boundaries.
pub trait VideoAnalyzer: Send + Sync {
    fn analyze(
        &self,
        video_path: &std::path::Path,
        opts: &AnalyzeOptions,
    ) -> impl std::future::Future<Output = Result<AnalyzeOutput>> + Send;
}

/// Synthesises transcript and visual observations into reports and chapters.
pub trait VideoIntelligence: Send + Sync {
    fn generate(
        &self,
        transcription: &TranscribeOutput,
        analysis: &AnalyzeOutput,
        opts: &IntelligenceOptions,
    ) -> impl std::future::Future<Output = Result<IntelligenceOutput>> + Send;
}

/// Coordinates the other four skills into an end-to-end workflow.
pub trait VideoOrchestrator: Send + Sync {
    fn run(
        &self,
        url: &str,
        spec: &WorkflowSpec,
    ) -> impl std::future::Future<Output = Result<OrchestrateOutput>> + Send;

    fn resume(
        &self,
        run_id: &str,
    ) -> impl std::future::Future<Output = Result<OrchestrateOutput>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workflow_spec_default_is_full_pipeline() {
        let spec = WorkflowSpec::default();
        assert!(spec.include_download);
        assert!(spec.include_transcription);
        assert!(spec.include_analysis);
        assert!(spec.include_intelligence);
        assert_eq!(spec.detail, DetailLevel::Standard);
    }

    #[test]
    fn transcript_format_roundtrip() {
        let fmt = TranscriptFormat::Vtt;
        let json = serde_json::to_string(&fmt).unwrap();
        let back: TranscriptFormat = serde_json::from_str(&json).unwrap();
        assert_eq!(fmt, back);
    }
}
