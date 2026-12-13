use anyhow::Result;
use clap::Parser;
use ingenious_reel::{
    db::Database,
    manifest::RunStatus,
    media::{audio::extract_wav, downloader::YtDlpDownloader},
    platform_config::PlatformConfig,
    run_manager::RunManager,
    skills::{DownloadOptions, VideoDownloader},
    storage::StorageManager,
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

    /// Skip download (video already on disk).
    #[arg(long, default_value_t = false)]
    no_download: bool,

    /// Skip audio extraction.
    #[arg(long, default_value_t = false)]
    no_audio: bool,

    /// Skip transcription.
    #[arg(long, default_value_t = false)]
    no_transcribe: bool,

    /// Skip visual analysis.
    #[arg(long, default_value_t = false)]
    no_analyze: bool,

    /// Skip intelligence report generation.
    #[arg(long, default_value_t = false)]
    no_intelligence: bool,

    /// Resume an existing run by ID.
    #[arg(long)]
    resume: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let cfg = PlatformConfig::from_env();

    ingenious_reel::logger::init(None);

    // ── Bootstrap storage and database ────────────────────────────────────────
    let storage = StorageManager::from_config(&cfg);
    storage.init()?;

    let db = Database::open(&cfg.db_path()).await?;
    let rm = RunManager::new(storage, db);

    // ── Create (or load for resume) the run record ────────────────────────────
    let mut manifest = match &args.resume {
        Some(run_id) => rm
            .load_run(run_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("run {run_id} not found"))?,
        None => {
            rm.create_run(&args.project, &args.url, &args.detail)
                .await?
        }
    };

    println!("Project : {}", args.project);
    println!("Run ID  : {}", manifest.run_id);

    // Re-build a storage handle to resolve project-asset paths.
    let storage2 = StorageManager::from_config(&cfg);
    let project_dirs = storage2.create_project_dirs(&args.project)?;

    // ── Download stage ────────────────────────────────────────────────────────
    let mut video_path = None;

    if !args.no_download {
        let stage = RunManager::stage_started("download", "download");
        rm.upsert_stage(&mut manifest, stage.clone()).await?;
        rm.set_status(&mut manifest, RunStatus::Downloading).await?;

        let dl = YtDlpDownloader::default();
        let opts = DownloadOptions {
            output_dir: project_dirs.videos.clone(),
            format: None,
            max_height: None,
            cookie_file: None,
            proxy: None,
            resume: args.resume.is_some(),
            max_retries: 2,
            extract_captions: false,
            metadata_only_on_error: false,
        };

        match dl.download(&args.url, &opts).await {
            Ok(out) => {
                println!(
                    "Downloaded : {}",
                    out.video_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                );
                if let Some(title) = &out.metadata.title {
                    println!("Title      : {title}");
                }
                if let Some(dur) = out.metadata.duration_secs {
                    println!("Duration   : {dur:.1}s");
                }
                video_path = out.video_path.clone();
                rm.upsert_stage(&mut manifest, RunManager::stage_completed(stage))
                    .await?;
                rm.set_status(&mut manifest, RunStatus::Downloaded).await?;
            }
            Err(e) => {
                rm.upsert_stage(
                    &mut manifest,
                    RunManager::stage_failed(stage, &e.to_string()),
                )
                .await?;
                rm.set_status(&mut manifest, RunStatus::Failed).await?;
                return Err(e);
            }
        }
    }

    // ── Audio extraction stage ────────────────────────────────────────────────
    if !args.no_audio {
        if let Some(ref vp) = video_path {
            let stage = RunManager::stage_started("extract_audio", "extract_audio");
            rm.upsert_stage(&mut manifest, stage.clone()).await?;
            rm.set_status(&mut manifest, RunStatus::ExtractingAudio)
                .await?;

            match extract_wav(vp, &project_dirs.audio) {
                Ok(wav_path) => {
                    println!("Audio      : {}", wav_path.display());
                    rm.upsert_stage(&mut manifest, RunManager::stage_completed(stage))
                        .await?;
                }
                Err(e) => {
                    rm.upsert_stage(
                        &mut manifest,
                        RunManager::stage_failed(stage, &e.to_string()),
                    )
                    .await?;
                    rm.set_status(&mut manifest, RunStatus::Failed).await?;
                    return Err(e);
                }
            }
        }
    }

    // ── Mark completed ────────────────────────────────────────────────────────
    rm.set_status(&mut manifest, RunStatus::Completed).await?;
    println!("Status     : completed");

    Ok(())
}
