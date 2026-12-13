// VisualAnalyser: frame descriptions and key-moment identification.
// Phase 5 provides the data model and pipeline integration point.
// Actual vision model calls (e.g. LLaVA, moondream) are a Phase 6+ extension.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A human-readable observation about a single video frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameObservation {
    pub frame_path: PathBuf,
    pub timestamp_secs: f64,
    pub description: Option<String>,
    pub is_key_moment: bool,
    pub tags: Vec<String>,
}

/// Heuristic key-moment detection based on scene boundaries.
/// Marks frames that coincide with a known scene boundary as key moments.
pub fn mark_key_moments(
    observations: &mut [FrameObservation],
    scene_boundaries_secs: &[f64],
    tolerance_secs: f64,
) {
    for obs in observations.iter_mut() {
        obs.is_key_moment = scene_boundaries_secs
            .iter()
            .any(|&b| (b - obs.timestamp_secs).abs() < tolerance_secs);
    }
}

/// Build a list of observations from frame paths and timestamps.
/// Descriptions are left as None; they can be filled by a vision model later.
pub fn build_observations(frames: &[(PathBuf, f64)]) -> Vec<FrameObservation> {
    frames
        .iter()
        .map(|(path, ts)| FrameObservation {
            frame_path: path.clone(),
            timestamp_secs: *ts,
            description: None,
            is_key_moment: false,
            tags: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_key_moments_sets_flag_for_nearby_frames() {
        let frames = vec![
            (PathBuf::from("f1.jpg"), 0.0),
            (PathBuf::from("f2.jpg"), 5.0),
            (PathBuf::from("f3.jpg"), 10.0),
        ];
        let mut obs = build_observations(&frames);
        let scenes = vec![5.1];
        mark_key_moments(&mut obs, &scenes, 1.0);

        assert!(!obs[0].is_key_moment);
        assert!(obs[1].is_key_moment); // 5.0 is within 1.0s of 5.1
        assert!(!obs[2].is_key_moment);
    }

    #[test]
    fn build_observations_has_none_descriptions() {
        let frames = vec![(PathBuf::from("x.jpg"), 0.5)];
        let obs = build_observations(&frames);
        assert_eq!(obs.len(), 1);
        assert!(obs[0].description.is_none());
        assert!(!obs[0].is_key_moment);
    }
}
