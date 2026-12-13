use ingenious_skills::TranscribeOutput;

/// A single Q&A result with supporting evidence.
#[derive(Debug, Clone)]
pub struct QaResult {
    pub question: String,
    /// Best-matching transcript passage.
    pub answer_text: String,
    /// Timestamp of the best-matching segment.
    pub timestamp_secs: f64,
    /// Match score (0.0–1.0).
    pub score: f64,
}

/// Answers a question by keyword matching over transcript segments.
///
/// Returns `None` when no segment scores above the minimum threshold.
pub fn answer(transcript: &TranscribeOutput, question: &str, min_score: f64) -> Option<QaResult> {
    let query_tokens: Vec<String> = tokenise(question);

    let best = transcript
        .segments
        .iter()
        .map(|seg| {
            let score = keyword_score(&tokenise(&seg.text), &query_tokens);
            (seg, score)
        })
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    best.and_then(|(seg, score)| {
        if score >= min_score {
            Some(QaResult {
                question: question.to_owned(),
                answer_text: seg.text.clone(),
                timestamp_secs: seg.start_secs,
                score,
            })
        } else {
            None
        }
    })
}

fn tokenise(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Jaccard-like score: intersect / union of token sets.
fn keyword_score(segment_tokens: &[String], query_tokens: &[String]) -> f64 {
    if query_tokens.is_empty() {
        return 0.0;
    }
    let matches = query_tokens
        .iter()
        .filter(|q| segment_tokens.contains(q))
        .count();
    matches as f64 / query_tokens.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::TranscriptSegment;

    fn transcript_with(texts: &[&str]) -> TranscribeOutput {
        TranscribeOutput {
            segments: texts
                .iter()
                .enumerate()
                .map(|(i, t)| TranscriptSegment {
                    start_secs: i as f64 * 10.0,
                    end_secs: (i + 1) as f64 * 10.0,
                    text: t.to_string(),
                })
                .collect(),
            language: None,
            output_paths: vec![],
        }
    }

    #[test]
    fn finds_matching_segment() {
        let t = transcript_with(&["hello world", "rust programming language", "goodbye"]);
        let result = answer(&t, "rust language", 0.5);
        assert!(result.is_some());
        assert!(result.unwrap().answer_text.contains("rust"));
    }

    #[test]
    fn returns_none_below_threshold() {
        let t = transcript_with(&["completely unrelated content"]);
        let result = answer(&t, "rust programming", 0.5);
        assert!(result.is_none());
    }

    #[test]
    fn empty_transcript_returns_none() {
        let t = TranscribeOutput {
            segments: vec![],
            language: None,
            output_paths: vec![],
        };
        assert!(answer(&t, "anything", 0.0).is_none());
    }
}
