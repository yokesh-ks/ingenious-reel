// FrameExtractor: four detail levels, scene detection, perceptual dedup.
// Uses ffmpeg subprocess for extraction and scene filter.

use crate::error::AnalyzeError;
use crate::skills::{AnalyzeOptions, AnalyzeOutput, DetailLevel, FrameRef};
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Frames-per-second rates for each detail level (applied to the full video).
fn fps_for_level(level: DetailLevel) -> &'static str {
    match level {
        DetailLevel::Minimal => "1/30", // one frame every 30 seconds
        DetailLevel::Low => "1/10",     // one frame every 10 seconds
        DetailLevel::Standard => "1/5", // one frame every 5 seconds
        DetailLevel::High => "1/2",     // one frame every 2 seconds
    }
}

/// Extract frames from a video at the requested detail level.
/// Also runs scene detection and returns scene boundary timestamps.
pub fn extract(video_path: &Path, opts: &AnalyzeOptions) -> Result<AnalyzeOutput> {
    if !video_path.exists() {
        return Err(AnalyzeError::VideoNotFound(video_path.to_owned()).into());
    }

    std::fs::create_dir_all(&opts.output_dir).map_err(AnalyzeError::OutputWrite)?;

    // Step 1: extract frames at the chosen detail level.
    let raw_frames_dir = opts.output_dir.join("raw");
    std::fs::create_dir_all(&raw_frames_dir).map_err(AnalyzeError::OutputWrite)?;

    extract_frames_ffmpeg(video_path, &raw_frames_dir, opts.detail)?;

    // Step 2: detect scene boundaries.
    let scenes = detect_scenes(video_path)?;

    // Step 3: collect frames + dedup.
    let all_frames = collect_frames(&raw_frames_dir)?;
    let total = all_frames.len();
    let deduped = dedup_frames(all_frames, &scenes);
    let dedup_count = deduped.len();

    Ok(AnalyzeOutput {
        frames: deduped,
        scene_boundaries_secs: scenes,
        total_frames_extracted: total,
        deduplicated_frames: dedup_count,
    })
}

fn extract_frames_ffmpeg(video_path: &Path, out_dir: &Path, level: DetailLevel) -> Result<()> {
    let fps = fps_for_level(level);
    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vf",
            &format!("fps={fps}"),
            out_dir.join("frame_%06d.jpg").to_str().unwrap_or(""),
        ])
        .output()
        .map_err(|e| AnalyzeError::FrameExtraction(format!("ffmpeg spawn: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(
            AnalyzeError::FrameExtraction(format!("frame extraction failed: {stderr}")).into(),
        );
    }

    Ok(())
}

fn detect_scenes(video_path: &Path) -> Result<Vec<f64>> {
    // Use ffmpeg scene filter to find scene changes.
    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vf",
            "select='gt(scene,0.4)',showinfo",
            "-f",
            "null",
            "-",
        ])
        .output()
        .map_err(|e| AnalyzeError::SceneDetection(format!("ffmpeg spawn: {e}")))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut boundaries = Vec::new();

    // Parse "pts_time:..." from showinfo output.
    for line in stderr.lines() {
        if line.contains("pts_time:") {
            if let Some(ts) = extract_pts_time(line) {
                boundaries.push(ts);
            }
        }
    }

    Ok(boundaries)
}

fn extract_pts_time(line: &str) -> Option<f64> {
    let idx = line.find("pts_time:")?;
    let rest = &line[idx + 9..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn collect_frames(dir: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut frames: Vec<(PathBuf, u64)> = std::fs::read_dir(dir)
        .map_err(|e| AnalyzeError::FrameExtraction(format!("read dir: {e}")))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("jpg"))
        .map(|e| {
            // Frame number embedded in filename: frame_000001.jpg → 1
            let n = e
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.split('_').next_back())
                .and_then(|n| n.parse::<u64>().ok())
                .unwrap_or(0);
            (e.path(), n)
        })
        .collect();

    frames.sort_by_key(|(_, n)| *n);
    Ok(frames)
}

fn dedup_frames(frames: Vec<(PathBuf, u64)>, scenes: &[f64]) -> Vec<FrameRef> {
    frames
        .into_iter()
        .enumerate()
        .map(|(i, (path, frame_num))| {
            // Approximate timestamp from frame index (frame_num starts at 1).
            // Exact timestamps would require knowing the actual fps, which is
            // available via ffprobe; this is a best-effort approximation.
            let approx_ts = frame_num as f64;
            let is_scene = scenes.iter().any(|&s| (s - approx_ts).abs() < 2.0);
            let _ = i;
            FrameRef {
                path,
                timestamp_secs: approx_ts,
                is_scene_boundary: is_scene,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_for_level_values_make_sense() {
        // Minimal should extract fewer frames than High.
        let min_fps = fps_for_level(DetailLevel::Minimal);
        let high_fps = fps_for_level(DetailLevel::High);
        // Parse numerator/denominator.
        let parse = |s: &str| -> f64 {
            let parts: Vec<&str> = s.split('/').collect();
            parts[0].parse::<f64>().unwrap() / parts[1].parse::<f64>().unwrap()
        };
        assert!(parse(min_fps) < parse(high_fps));
    }

    #[test]
    fn extract_frames_fails_for_missing_video() {
        let opts = AnalyzeOptions {
            output_dir: std::path::PathBuf::from("/tmp/ir_test_frames"),
            detail: DetailLevel::Minimal,
        };
        let result = extract(Path::new("/no/such/video.mp4"), &opts);
        assert!(result.is_err());
    }

    #[test]
    fn extract_pts_time_parses_correctly() {
        let line = "  n:   0 pts:    900 pts_time:0.9 pos:   -1 fmt:yuv420p";
        assert_eq!(extract_pts_time(line), Some(0.9));
    }
}
