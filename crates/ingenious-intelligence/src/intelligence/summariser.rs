use ingenious_skills::{AnalyzeOutput, TranscribeOutput};

/// Builds a plain-text summary from transcript segments and visual frame observations.
///
/// Strategy (deterministic, no LLM):
///  - Collect all transcript text and join with spaces.
///  - Prepend a one-line video stats header (duration, scene count, frame count).
///  - Trim to at most `max_chars` characters.
pub fn summarise(
    transcription: &TranscribeOutput,
    analysis: &AnalyzeOutput,
    max_chars: usize,
) -> String {
    let scene_count = analysis.scene_boundaries_secs.len();
    let frame_count = analysis.total_frames_extracted;
    let duration_secs = transcription
        .segments
        .last()
        .map(|s| s.end_secs)
        .unwrap_or(0.0);

    let header = format!(
        "Video duration: {:.1}s | Scenes: {} | Frames sampled: {}\n\n",
        duration_secs, scene_count, frame_count
    );

    let body: String = transcription
        .segments
        .iter()
        .map(|s| s.text.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    let full = format!("{}{}", header, body);

    if full.len() <= max_chars {
        full
    } else {
        let mut s = full[..max_chars].to_owned();
        // Avoid splitting mid-word.
        if let Some(pos) = s.rfind(' ') {
            s.truncate(pos);
        }
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::{AnalyzeOutput, FrameRef, TranscribeOutput, TranscriptSegment};
    use std::path::PathBuf;

    fn make_outputs() -> (TranscribeOutput, AnalyzeOutput) {
        let t = TranscribeOutput {
            segments: vec![
                TranscriptSegment {
                    start_secs: 0.0,
                    end_secs: 5.0,
                    text: "Hello world".into(),
                },
                TranscriptSegment {
                    start_secs: 5.0,
                    end_secs: 10.0,
                    text: "Foo bar baz".into(),
                },
            ],
            language: Some("en".into()),
            output_paths: vec![],
        };
        let a = AnalyzeOutput {
            frames: vec![FrameRef {
                path: PathBuf::from("/tmp/f.jpg"),
                timestamp_secs: 1.0,
                is_scene_boundary: false,
            }],
            scene_boundaries_secs: vec![3.0, 7.0],
            total_frames_extracted: 10,
            deduplicated_frames: 8,
        };
        (t, a)
    }

    #[test]
    fn summary_contains_header() {
        let (t, a) = make_outputs();
        let s = summarise(&t, &a, 10_000);
        assert!(s.contains("Scenes: 2"));
        assert!(s.contains("Frames sampled: 10"));
    }

    #[test]
    fn summary_contains_transcript_text() {
        let (t, a) = make_outputs();
        let s = summarise(&t, &a, 10_000);
        assert!(s.contains("Hello world"));
        assert!(s.contains("Foo bar baz"));
    }

    #[test]
    fn summary_truncates_to_max_chars() {
        let (t, a) = make_outputs();
        let s = summarise(&t, &a, 50);
        assert!(s.len() <= 55, "length={}", s.len()); // slight slack for ellipsis
    }
}
