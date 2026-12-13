// FrameSampler: duration-aware adaptive sampling intervals for each detail level.

use ingenious_skills::DetailLevel;

/// Return the frame extraction interval in seconds for the given detail level
/// and video duration. For long videos, intervals are widened to keep the
/// total frame count within a sensible budget.
pub fn interval_secs(level: DetailLevel, duration_secs: f64) -> f64 {
    let base = match level {
        DetailLevel::Minimal => 30.0,
        DetailLevel::Low => 10.0,
        DetailLevel::Standard => 5.0,
        DetailLevel::High => 2.0,
    };

    // Target frame budgets per level.
    let target_frames = match level {
        DetailLevel::Minimal => 20,
        DetailLevel::Low => 60,
        DetailLevel::Standard => 150,
        DetailLevel::High => 400,
    } as f64;

    if duration_secs <= 0.0 {
        return base;
    }

    // If base interval would exceed budget, widen it.
    let budget_interval = duration_secs / target_frames;
    base.max(budget_interval)
}

/// Return the total number of frames that would be extracted at the given interval.
pub fn frame_count(duration_secs: f64, interval_secs: f64) -> usize {
    if interval_secs <= 0.0 {
        return 0;
    }
    (duration_secs / interval_secs).ceil() as usize
}

/// Return timestamps (in seconds) for each frame to extract.
pub fn sample_timestamps(duration_secs: f64, interval: f64) -> Vec<f64> {
    if interval <= 0.0 || duration_secs <= 0.0 {
        return Vec::new();
    }
    let mut ts = Vec::new();
    let mut t = 0.0f64;
    while t < duration_secs {
        ts.push(t);
        t += interval;
    }
    ts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_respects_detail_level_ordering() {
        let dur = 300.0;
        let min = interval_secs(DetailLevel::Minimal, dur);
        let hi = interval_secs(DetailLevel::High, dur);
        assert!(
            min > hi,
            "minimal interval {min} should be > high interval {hi}"
        );
    }

    #[test]
    fn interval_widens_for_long_videos() {
        let short = interval_secs(DetailLevel::Standard, 60.0);
        let long = interval_secs(DetailLevel::Standard, 7200.0);
        assert!(long >= short);
    }

    #[test]
    fn sample_timestamps_covers_full_duration() {
        let ts = sample_timestamps(10.0, 2.0);
        assert_eq!(ts, vec![0.0, 2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn sample_timestamps_empty_for_zero_interval() {
        assert!(sample_timestamps(10.0, 0.0).is_empty());
    }

    #[test]
    fn frame_count_matches_timestamps_len() {
        let count = frame_count(10.0, 2.0);
        let ts_len = sample_timestamps(10.0, 2.0).len();
        assert_eq!(count, ts_len);
    }
}
