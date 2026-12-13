use anyhow::Result;
use clap::Parser;
use ingenious_reel::{
    orchestrator::runner::WorkflowRunner,
    skills::{DetailLevel, TranscriptFormat, VideoOrchestrator, WorkflowSpec},
};

#[derive(Parser, Debug)]
#[command(name = "orchestrate", about = "Run the video intelligence pipeline")]
struct Args {
    /// URL of the video to process.
    #[arg(long)]
    url: String,

    /// Project slug to organise this run under (default: "default").
    #[arg(long, default_value = "default")]
    project: String,

    /// Detail level: minimal | low | standard | high
    #[arg(long, default_value = "standard")]
    detail: String,

    /// Comma-separated transcript formats: json,vtt,srt,txt
    #[arg(long, default_value = "json,vtt")]
    formats: String,

    /// Skip download (video already on disk).
    #[arg(long, default_value_t = false)]
    no_download: bool,

    /// Skip transcription.
    #[arg(long, default_value_t = false)]
    no_transcribe: bool,

    /// Skip visual analysis.
    #[arg(long, default_value_t = false)]
    no_analyze: bool,

    /// Skip intelligence report generation.
    #[arg(long, default_value_t = false)]
    no_intelligence: bool,
}

fn parse_detail(s: &str) -> DetailLevel {
    match s.to_lowercase().as_str() {
        "minimal" => DetailLevel::Minimal,
        "low" => DetailLevel::Low,
        "high" => DetailLevel::High,
        _ => DetailLevel::Standard,
    }
}

fn parse_formats(s: &str) -> Vec<TranscriptFormat> {
    s.split(',')
        .filter_map(|f| match f.trim().to_lowercase().as_str() {
            "json" => Some(TranscriptFormat::Json),
            "vtt" => Some(TranscriptFormat::Vtt),
            "srt" => Some(TranscriptFormat::Srt),
            "txt" => Some(TranscriptFormat::Txt),
            _ => None,
        })
        .collect()
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    ingenious_reel::logger::init(None);

    let spec = WorkflowSpec {
        include_download: !args.no_download,
        include_transcription: !args.no_transcribe,
        include_analysis: !args.no_analyze,
        include_intelligence: !args.no_intelligence,
        detail: parse_detail(&args.detail),
        transcript_formats: parse_formats(&args.formats),
    };

    let runner = WorkflowRunner::default();
    let output = runner.run(&args.url, &spec).await?;

    println!("Project : {}", args.project);
    println!("Run ID  : {}", output.run_id);
    if let Some(path) = &output.report_path {
        println!("Report  : {}", path.display());
    }

    Ok(())
}
