use anyhow::Result;
use clap::Parser;
use ingenious_config::PlatformConfig;
use ingenious_media::media::{audio::extract_wav, downloader::YtDlpDownloader};
use ingenious_skills::{DownloadOptions, VideoDownloader};
use ingenious_storage::{
    db::Database, manifest::RunStatus, run_manager::RunManager, StorageManager,
};

#[derive(Parser, Debug)]
#[command(name = "orchestrate", about = "Run the video intelligence pipeline")]
struct Args {
    #[arg(long)]
    url: String,

    #[arg(long, default_value = "default")]
    project: String,

    #[arg(long, default_value = "standard")]
    detail: String,

    #[arg(long, default_value_t = false)]
    no_download: bool,

    #[arg(long, default_value_t = false)]
    no_audio: bool,

    #[arg(long, default_value_t = false)]
    no_transcribe: bool,

    #[arg(long, default_value_t = false)]
    no_analyze: bool,

    #[arg(long, default_value_t = false)]
    no_intelligence: bool,

    #[arg(long)]
    resume: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let cfg = PlatformConfig::from_env();

    ingenious_telemetry::init(None);

    let storage = StorageManager::from_config(&cfg);
    storage.init()?;

    let db = Database::open(&cfg.db_path()).await?;
    let rm = RunManager::new(storage, db);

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

    let storage2 = StorageManager::from_config(&cfg);
    let project_dirs = storage2.create_project_dirs(&args.project)?;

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

    rm.set_status(&mut manifest, RunStatus::Completed).await?;
    println!("Status     : completed");

    Ok(())
}
