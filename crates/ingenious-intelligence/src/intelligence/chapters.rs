use ingenious_skills::{Chapter, TranscribeOutput};

/// Generates timestamped chapters from transcript segments.
///
/// Algorithm (deterministic):
///  - Merge consecutive segments into windows of approximately `window_secs`.
///  - Title each chapter from the first few words of its first segment.
pub fn generate(transcript: &TranscribeOutput, window_secs: f64) -> Vec<Chapter> {
    if transcript.segments.is_empty() {
        return vec![];
    }

    let mut chapters: Vec<Chapter> = vec![];
    let mut window_start = transcript.segments[0].start_secs;
    let mut window_text: Vec<&str> = vec![];

    for (i, seg) in transcript.segments.iter().enumerate() {
        window_text.push(seg.text.trim());

        let is_last = i + 1 == transcript.segments.len();
        let window_full = seg.end_secs - window_start >= window_secs;

        if window_full || is_last {
            let next_start = transcript
                .segments
                .get(i + 1)
                .map(|s| s.start_secs)
                .unwrap_or(seg.end_secs);

            chapters.push(Chapter {
                start_secs: window_start,
                end_secs: Some(seg.end_secs),
                title: chapter_title(&window_text),
            });

            window_start = next_start;
            window_text.clear();
        }
    }

    chapters
}

fn chapter_title(texts: &[&str]) -> String {
    let joined: String = texts
        .iter()
        .copied()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let words: Vec<&str> = joined.split_whitespace().take(6).collect();
    if words.is_empty() {
        return "Chapter".to_owned();
    }
    let mut title = words.join(" ");
    // Capitalise first letter.
    if let Some(c) = title.get_mut(0..1) {
        c.make_ascii_uppercase();
    }
    if !title.ends_with('.') {
        title.push('…');
    }
    title
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::TranscriptSegment;

    fn seg(start: f64, end: f64, text: &str) -> TranscriptSegment {
        TranscriptSegment {
            start_secs: start,
            end_secs: end,
            text: text.into(),
        }
    }

    #[test]
    fn empty_transcript_produces_no_chapters() {
        let t = TranscribeOutput {
            segments: vec![],
            language: None,
            output_paths: vec![],
        };
        assert!(generate(&t, 60.0).is_empty());
    }

    #[test]
    fn single_window_produces_one_chapter() {
        let t = TranscribeOutput {
            segments: vec![
                seg(0.0, 30.0, "intro text"),
                seg(30.0, 55.0, "more content"),
            ],
            language: None,
            output_paths: vec![],
        };
        let chapters = generate(&t, 120.0);
        assert_eq!(chapters.len(), 1);
        assert_eq!(chapters[0].start_secs, 0.0);
    }

    #[test]
    fn long_transcript_splits_into_multiple_chapters() {
        let segs: Vec<TranscriptSegment> = (0..6)
            .map(|i| seg(i as f64 * 30.0, (i + 1) as f64 * 30.0, "word"))
            .collect();
        let t = TranscribeOutput {
            segments: segs,
            language: None,
            output_paths: vec![],
        };
        let chapters = generate(&t, 60.0);
        assert!(chapters.len() >= 2);
    }
}
