use ingenious_skills::WorkflowSpec;

/// A named pipeline stage.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Stage {
    Download,
    Transcribe,
    Analyze,
    Intelligence,
}

impl Stage {
    pub fn name(&self) -> &'static str {
        match self {
            Stage::Download => "download",
            Stage::Transcribe => "transcribe",
            Stage::Analyze => "analyze",
            Stage::Intelligence => "intelligence",
        }
    }
}

/// Deterministically maps a `WorkflowSpec` to an ordered list of stages.
///
/// Dependency order is always Download → Transcribe → Analyze → Intelligence.
/// Stages not requested in the spec are omitted.
pub fn parse(spec: &WorkflowSpec) -> Vec<Stage> {
    let mut stages = Vec::new();
    if spec.include_download {
        stages.push(Stage::Download);
    }
    if spec.include_transcription {
        stages.push(Stage::Transcribe);
    }
    if spec.include_analysis {
        stages.push(Stage::Analyze);
    }
    if spec.include_intelligence {
        stages.push(Stage::Intelligence);
    }
    stages
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::{DetailLevel, TranscriptFormat};

    fn full_spec() -> WorkflowSpec {
        WorkflowSpec {
            include_download: true,
            include_transcription: true,
            include_analysis: true,
            include_intelligence: true,
            detail: DetailLevel::Standard,
            transcript_formats: vec![TranscriptFormat::Vtt],
        }
    }

    #[test]
    fn full_spec_produces_all_stages() {
        let stages = parse(&full_spec());
        assert_eq!(stages.len(), 4);
        assert_eq!(stages[0], Stage::Download);
        assert_eq!(stages[3], Stage::Intelligence);
    }

    #[test]
    fn partial_spec_omits_disabled_stages() {
        let mut spec = full_spec();
        spec.include_analysis = false;
        spec.include_intelligence = false;
        let stages = parse(&spec);
        assert_eq!(stages.len(), 2);
        assert!(!stages.contains(&Stage::Analyze));
    }

    #[test]
    fn empty_spec_produces_no_stages() {
        let spec = WorkflowSpec {
            include_download: false,
            include_transcription: false,
            include_analysis: false,
            include_intelligence: false,
            detail: DetailLevel::Minimal,
            transcript_formats: vec![],
        };
        assert!(parse(&spec).is_empty());
    }
}
