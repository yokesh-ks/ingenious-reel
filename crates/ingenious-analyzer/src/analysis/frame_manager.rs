// FrameManager: output directory management, manifest entries, and cleanup.
// Implements the VideoAnalyzer trait by wiring sampler → scene → dedup → visual.

use crate::analysis::{dedup, sampler, scene};
use crate::error::AnalyzeError;
use anyhow::Result;
use ingenious_skills::{AnalyzeOptions, AnalyzeOutput, FrameRef, VideoAnalyzer};
use std::path::Path;
use std::process::Command;
use tokio::task;

pub struct FrameAnalyzer;

impl VideoAnalyzer for FrameAnalyzer {
    async fn analyze(&self, video_path: &Path, opts: &AnalyzeOptions) -> Result<AnalyzeOutput> {
        let video = video_path.to_owned();
        let opts = opts.clone();

        task::spawn_blocking(move || analyze_blocking(&video, &opts))
            .await
            .map_err(|e| anyhow::anyhow!("spawn_blocking: {e}"))?
    }
}

fn analyze_blocking(video_path: &Path, opts: &AnalyzeOptions) -> Result<AnalyzeOutput> {
    if !video_path.exists() {
        return Err(AnalyzeError::VideoNotFound(video_path.to_owned()).into());
    }

    // Probe video duration via ffprobe.
    let duration = probe_duration(video_path).unwrap_or(0.0);

    // Determine sampling interval and extract frames.
    let interval = sampler::interval_secs(opts.detail, duration);
    let frames_dir = opts.output_dir.join("frames");
    std::fs::create_dir_all(&frames_dir).map_err(AnalyzeError::OutputWrite)?;

    extract_frames_at_interval(video_path, &frames_dir, interval)?;

    // Collect extracted frame paths.
    let mut frame_paths: Vec<std::path::PathBuf> = std::fs::read_dir(&frames_dir)
        .map_err(|e| AnalyzeError::FrameExtraction(e.to_string()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("jpg"))
        .map(|e| e.path())
        .collect();
    frame_paths.sort();

    let total_extracted = frame_paths.len();

    // Run perceptual dedup.
    let path_refs: Vec<&Path> = frame_paths.iter().map(|p| p.as_path()).collect();
    let deduped_paths = dedup::deduplicate(&path_refs, 10).unwrap_or(frame_paths.clone());
    let dedup_count = deduped_paths.len();

    // Detect scene boundaries.
    let boundaries = scene::detect(video_path, 0.4).unwrap_or_default();
    let scene_secs: Vec<f64> = boundaries.iter().map(|b| b.timestamp_secs).collect();

    // Build FrameRef list from deduped frames.
    let frames: Vec<FrameRef> = deduped_paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let approx_ts = i as f64 * interval;
            let is_scene = scene_secs.iter().any(|&s| (s - approx_ts).abs() < interval);
            FrameRef {
                path: path.clone(),
                timestamp_secs: approx_ts,
                is_scene_boundary: is_scene,
            }
        })
        .collect();

    Ok(AnalyzeOutput {
        frames,
        scene_boundaries_secs: scene_secs,
        total_frames_extracted: total_extracted,
        deduplicated_frames: dedup_count,
    })
}

fn extract_frames_at_interval(video_path: &Path, out_dir: &Path, interval: f64) -> Result<()> {
    let fps = format!("1/{}", interval.max(1.0) as u64);
    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vf",
            &format!("fps={fps}"),
            "-q:v",
            "3",
            out_dir.join("frame_%06d.jpg").to_str().unwrap_or(""),
        ])
        .status()
        .map_err(|e| AnalyzeError::FrameExtraction(format!("ffmpeg spawn: {e}")))?;

    if !status.success() {
        return Err(AnalyzeError::FrameExtraction("ffmpeg frame extraction failed".into()).into());
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn analyze_returns_error_for_missing_video() {
        let opts = AnalyzeOptions {
            output_dir: std::path::PathBuf::from("/tmp/ir_test_analysis"),
            detail: ingenious_skills::DetailLevel::Minimal,
        };
        let analyzer = FrameAnalyzer;
        let result = analyzer
            .analyze(Path::new("/no/such/video.mp4"), &opts)
            .await;
        assert!(result.is_err());
    }

    // Phase 5 integration test with a real fixture video would go here (Phase 8).
}
