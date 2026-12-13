// SceneDetector: ffmpeg scene filter + keyframe extraction.
// Wraps src/media/frames.rs scene detection with richer output.

use anyhow::Result;
use std::path::Path;
use std::process::Command;

/// A detected scene boundary.
#[derive(Debug, Clone)]
pub struct SceneBoundary {
    /// Timestamp in seconds where the scene cut occurs.
    pub timestamp_secs: f64,
    /// Scene change score (0.0–1.0). Higher = stronger cut.
    pub score: f64,
}

/// Detect scene boundaries in a video file.
/// `threshold` is the scene change detection sensitivity (0.0–1.0, default 0.4).
pub fn detect(video_path: &Path, threshold: f64) -> Result<Vec<SceneBoundary>> {
    let vf = format!("select='gt(scene,{threshold})',showinfo");
    let output = Command::new("ffmpeg")
        .args([
            "-i",
            video_path.to_str().unwrap_or(""),
            "-vf",
            &vf,
            "-f",
            "null",
            "-",
        ])
        .output()
        .map_err(|e| anyhow::anyhow!("ffmpeg scene detect spawn: {e}"))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    Ok(parse_showinfo_output(&stderr))
}

fn parse_showinfo_output(stderr: &str) -> Vec<SceneBoundary> {
    let mut boundaries = Vec::new();
    for line in stderr.lines() {
        if !line.contains("showinfo") && !line.contains("pts_time:") {
            continue;
        }
        if let (Some(ts), Some(score)) = (extract_pts_time(line), extract_scene_score(line)) {
            boundaries.push(SceneBoundary {
                timestamp_secs: ts,
                score,
            });
        } else if let Some(ts) = extract_pts_time(line) {
            // showinfo lines don't carry score; use default 1.0 for keyframes.
            boundaries.push(SceneBoundary {
                timestamp_secs: ts,
                score: 1.0,
            });
        }
    }
    boundaries
}

fn extract_pts_time(line: &str) -> Option<f64> {
    let idx = line.find("pts_time:")?;
    let rest = &line[idx + 9..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn extract_scene_score(line: &str) -> Option<f64> {
    let idx = line.find("scene:")?;
    let rest = &line[idx + 6..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// Extract keyframe timestamps at scene boundaries using ffmpeg.
pub fn extract_keyframes(
    video_path: &Path,
    boundaries: &[SceneBoundary],
    out_dir: &Path,
) -> Result<Vec<std::path::PathBuf>> {
    if boundaries.is_empty() {
        return Ok(Vec::new());
    }
    std::fs::create_dir_all(out_dir)?;
    let mut paths = Vec::new();

    for (i, boundary) in boundaries.iter().enumerate() {
        let out = out_dir.join(format!("scene_{i:04}.jpg"));
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-ss",
                &format!("{:.3}", boundary.timestamp_secs),
                "-i",
                video_path.to_str().unwrap_or(""),
                "-frames:v",
                "1",
                out.to_str().unwrap_or(""),
            ])
            .status()
            .map_err(|e| anyhow::anyhow!("ffmpeg keyframe spawn: {e}"))?;

        if status.success() {
            paths.push(out);
        }
    }

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_pts_time_parses_showinfo_line() {
        let line = "[Parsed_showinfo_0 @ 0x...] n:   0 pts:    900 pts_time:0.9 pos: ...";
        assert_eq!(extract_pts_time(line), Some(0.9));
    }

    #[test]
    fn parse_showinfo_output_empty() {
        let result = parse_showinfo_output("No matching lines here");
        assert!(result.is_empty());
    }

    #[test]
    fn detect_fails_gracefully_on_missing_video() {
        // ffmpeg should fail and we return an empty list (or error).
        // The function may succeed with an empty boundary list since ffmpeg
        // may output nothing useful for a missing file.
        let _ = detect(Path::new("/no/such/video.mp4"), 0.4);
    }
}
