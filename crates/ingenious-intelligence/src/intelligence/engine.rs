use anyhow::Result;

use ingenious_skills::{
    AnalyzeOutput, IntelligenceOptions, IntelligenceOutput, TranscribeOutput, VideoIntelligence,
};

use super::{chapters, report, summariser};

pub struct IntelligenceEngine;

impl VideoIntelligence for IntelligenceEngine {
    fn generate(
        &self,
        transcription: &TranscribeOutput,
        analysis: &AnalyzeOutput,
        opts: &IntelligenceOptions,
    ) -> impl std::future::Future<Output = Result<IntelligenceOutput>> + Send {
        let transcription = transcription.clone();
        let analysis = analysis.clone();
        let opts = opts.clone();

        async move {
            let summary = summariser::summarise(&transcription, &analysis, 4_000);

            let chapter_list = if opts.include_chapters {
                chapters::generate(&transcription, 120.0)
            } else {
                vec![]
            };

            let rep = report::Report::build(summary, chapter_list, &transcription, &analysis);

            std::fs::create_dir_all(&opts.output_dir)?;

            let md_path = rep.write_markdown(&opts.output_dir).ok();
            let json_path = rep.write_json(&opts.output_dir).ok();

            Ok(report::into_intelligence_output(rep, md_path, json_path))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::{AnalyzeOutput, TranscriptSegment};
    use tempfile::tempdir;

    #[tokio::test]
    async fn generate_produces_output_files() {
        let dir = tempdir().unwrap();
        let engine = IntelligenceEngine;

        let t = TranscribeOutput {
            segments: vec![TranscriptSegment {
                start_secs: 0.0,
                end_secs: 60.0,
                text: "This is a test transcript for the engine.".into(),
            }],
            language: Some("en".into()),
            output_paths: vec![],
        };
        let a = AnalyzeOutput {
            frames: vec![],
            scene_boundaries_secs: vec![20.0],
            total_frames_extracted: 5,
            deduplicated_frames: 5,
        };
        let opts = IntelligenceOptions {
            output_dir: dir.path().to_owned(),
            include_chapters: true,
            include_qa: false,
        };

        let out = engine.generate(&t, &a, &opts).await.unwrap();
        assert!(!out.summary.is_empty());
        assert!(out
            .report_md_path
            .as_ref()
            .map(|p| p.exists())
            .unwrap_or(false));
        assert!(out
            .report_json_path
            .as_ref()
            .map(|p| p.exists())
            .unwrap_or(false));
    }
}
