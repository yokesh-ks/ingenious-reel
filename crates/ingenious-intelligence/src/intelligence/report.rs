use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

use ingenious_skills::{AnalyzeOutput, Chapter, IntelligenceOutput, TranscribeOutput};

/// Full structured report persisted as both Markdown and JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub summary: String,
    pub chapters: Vec<Chapter>,
    pub segment_count: usize,
    pub scene_count: usize,
    pub frame_count: usize,
    pub duration_secs: f64,
}

impl Report {
    pub fn build(
        summary: String,
        chapters: Vec<Chapter>,
        transcription: &TranscribeOutput,
        analysis: &AnalyzeOutput,
    ) -> Self {
        let duration_secs = transcription
            .segments
            .last()
            .map(|s| s.end_secs)
            .unwrap_or(0.0);
        Self {
            summary,
            chapters,
            segment_count: transcription.segments.len(),
            scene_count: analysis.scene_boundaries_secs.len(),
            frame_count: analysis.total_frames_extracted,
            duration_secs,
        }
    }

    /// Write Markdown report and return the path.
    pub fn write_markdown(&self, output_dir: &Path) -> Result<std::path::PathBuf> {
        let path = output_dir.join("report.md");
        let mut md = String::new();

        md.push_str("# Video Intelligence Report\n\n");
        md.push_str(&format!(
            "**Duration:** {:.1}s | **Scenes:** {} | **Frames:** {} | **Segments:** {}\n\n",
            self.duration_secs, self.scene_count, self.frame_count, self.segment_count
        ));

        md.push_str("## Summary\n\n");
        md.push_str(&self.summary);
        md.push_str("\n\n");

        if !self.chapters.is_empty() {
            md.push_str("## Chapters\n\n");
            for (i, ch) in self.chapters.iter().enumerate() {
                let end = ch
                    .end_secs
                    .map(|e| format!("–{:.1}s", e))
                    .unwrap_or_default();
                md.push_str(&format!(
                    "{}. **{}** ({:.1}s{})\n",
                    i + 1,
                    ch.title,
                    ch.start_secs,
                    end
                ));
            }
        }

        std::fs::write(&path, md)?;
        Ok(path)
    }

    /// Write JSON report and return the path.
    pub fn write_json(&self, output_dir: &Path) -> Result<std::path::PathBuf> {
        let path = output_dir.join("report.json");
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)?;
        Ok(path)
    }
}

/// Builds an `IntelligenceOutput` from the report.
pub fn into_intelligence_output(
    report: Report,
    md_path: Option<std::path::PathBuf>,
    json_path: Option<std::path::PathBuf>,
) -> IntelligenceOutput {
    IntelligenceOutput {
        summary: report.summary,
        chapters: report.chapters,
        report_md_path: md_path,
        report_json_path: json_path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::{AnalyzeOutput, TranscriptSegment};
    use tempfile::tempdir;

    fn dummy_outputs() -> (TranscribeOutput, AnalyzeOutput) {
        (
            TranscribeOutput {
                segments: vec![TranscriptSegment {
                    start_secs: 0.0,
                    end_secs: 60.0,
                    text: "Hello world.".into(),
                }],
                language: Some("en".into()),
                output_paths: vec![],
            },
            AnalyzeOutput {
                frames: vec![],
                scene_boundaries_secs: vec![10.0, 30.0],
                total_frames_extracted: 20,
                deduplicated_frames: 18,
            },
        )
    }

    #[test]
    fn build_report_captures_stats() {
        let (t, a) = dummy_outputs();
        let r = Report::build("Summary text".into(), vec![], &t, &a);
        assert_eq!(r.segment_count, 1);
        assert_eq!(r.scene_count, 2);
        assert_eq!(r.frame_count, 20);
        assert!((r.duration_secs - 60.0).abs() < 0.01);
    }

    #[test]
    fn write_markdown_creates_file() {
        let (t, a) = dummy_outputs();
        let r = Report::build("My summary".into(), vec![], &t, &a);
        let dir = tempdir().unwrap();
        let path = r.write_markdown(dir.path()).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("My summary"));
        assert!(content.contains("**Scenes:** 2"));
    }

    #[test]
    fn write_json_produces_valid_json() {
        let (t, a) = dummy_outputs();
        let r = Report::build("Summary".into(), vec![], &t, &a);
        let dir = tempdir().unwrap();
        let path = r.write_json(dir.path()).unwrap();
        let parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(parsed["scene_count"], 2);
    }
}
