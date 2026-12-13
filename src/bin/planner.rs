use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;

static HEX_COLOR: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)#?([0-9A-F]{6}|[0-9A-F]{3})").unwrap());

use ingenious_reel::config::{
    AnimationConfig, AudioConfig, BackgroundConfig, CompareConfig, EffectsConfig, GlowConfig,
    ImageLayerConfig, IngeniousReelConfig, LayerConfig, OutputConfig, ParticlesConfig, SceneConfig,
    TextLayerConfig,
};

#[derive(Parser)]
#[command(
    name = "planner",
    about = "Ingenious Reel — analysis.json → config.json"
)]
struct Args {
    analysis: Option<PathBuf>,

    #[arg(long, default_value = "config.json")]
    output: PathBuf,

    #[arg(
        long,
        help = "Write a blank template config instead of converting analysis"
    )]
    stub: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.stub {
        let cfg = stub_config();
        write_config(&cfg, &args.output)?;
        println!("Stub config → {}", args.output.display());
        return Ok(());
    }

    let analysis_path = args
        .analysis
        .ok_or_else(|| anyhow::anyhow!("analysis JSON path required"))?;
    let raw = std::fs::read_to_string(&analysis_path)?;
    let analysis: Value = serde_json::from_str(&raw)?;

    let cfg = build_config(&analysis)?;

    let n = cfg.scenes.len();
    let total: f32 = cfg.scenes.iter().map(|s| s.duration_s).sum();
    write_config(&cfg, &args.output)?;

    println!("Config scaffold → {}", args.output.display());
    println!("Scenes detected : {}", n);
    println!("Total duration  : {:.1}s", total);
    println!(
        "Resolution      : {}x{} @ {}fps",
        cfg.output.resolution[0], cfg.output.resolution[1], cfg.output.fps
    );
    println!();
    println!("Review config.json, adjust placeholder values, then run:");
    println!("  renderer --config {}", args.output.display());
    Ok(())
}

// ── Analysis → Config ─────────────────────────────────────────────────────────

fn build_config(a: &Value) -> Result<IngeniousReelConfig> {
    let res = a["resolution"]
        .as_array()
        .and_then(|r| Some([r[0].as_u64()? as u32, r[1].as_u64()? as u32]))
        .unwrap_or([1920, 1080]);
    let fps = a["fps"].as_u64().unwrap_or(30) as u32;
    let audio = a["audio_source"].as_str().map(|s| s.to_string());
    let ref_frames = a["reference_frames_dir"].as_str().map(|s| s.to_string());

    let mut scenes = vec![];
    if let Some(arr) = a["scenes"].as_array() {
        for (i, s) in arr.iter().enumerate() {
            let start = s["start_s"].as_f64().unwrap_or(0.0) as f32;
            let end = s["end_s"].as_f64().unwrap_or(start as f64 + 5.0) as f32;
            let duration = (end - start).max(0.1);
            let id = s["id"]
                .as_str()
                .unwrap_or(&format!("scene_{}", i + 1))
                .to_string();

            let bg = parse_background(&s["background"]);
            let mut layers = vec![];

            if let Some(tls) = s["text_layers"].as_array() {
                for tl in tls {
                    layers.push(LayerConfig::Text(TextLayerConfig {
                        content: str_or(tl, "content", "Replace me"),
                        font: tl["font_path"]
                            .as_str()
                            .or(tl["font"].as_str())
                            .unwrap_or("Arial")
                            .to_string(),
                        size: tl["size_estimate"].as_u64().unwrap_or(48) as u32,
                        color: parse_color(tl["color"].as_str().unwrap_or("#ffffff"), "#ffffff"),
                        position: pos_or(tl, "position_normalized", [0.5, 0.5]),
                        shadow: tl["shadow"].as_bool().unwrap_or(false),
                        glow: tl["glow"].as_bool().unwrap_or(false),
                        glow_color: tl["glow_color"].as_str().map(|s| s.to_string()),
                        glow_radius: tl["glow_radius"].as_u64().unwrap_or(8) as u32,
                        animation: AnimationConfig {
                            kind: str_or(tl, "animation_type", "fade_in"),
                            easing: str_or(tl, "easing", "ease_out_cubic"),
                            duration_s: tl["animation_duration_s"].as_f64().unwrap_or(0.5) as f32,
                            delay_s: 0.0,
                        },
                        ..Default::default()
                    }));
                }
            }

            if let Some(ils) = s["image_layers"].as_array() {
                for il in ils {
                    layers.push(LayerConfig::Image(ImageLayerConfig {
                        source: str_or(il, "source", "./assets/placeholder.png"),
                        position: pos_or(il, "position_normalized", [0.5, 0.5]),
                        scale: il["scale"].as_f64().unwrap_or(1.0) as f32,
                        opacity: il["opacity"].as_f64().unwrap_or(1.0) as f32,
                        animation: AnimationConfig {
                            kind: str_or(il, "animation_type", "fade_in"),
                            easing: str_or(il, "easing", "ease_out_cubic"),
                            duration_s: il["animation_duration_s"].as_f64().unwrap_or(0.5) as f32,
                            delay_s: 0.0,
                        },
                        ..Default::default()
                    }));
                }
            }

            let effects = parse_effects(&s["effects"]);

            scenes.push(SceneConfig {
                id,
                duration_s: duration,
                background: bg,
                layers,
                effects,
                transition_in: s["transition_in"].as_str().unwrap_or("none").to_string(),
                transition_in_duration_s: s["transition_in_duration_s"].as_f64().unwrap_or(0.3)
                    as f32,
                ..Default::default()
            });
        }
    }

    if scenes.is_empty() {
        scenes = stub_scenes();
    }

    Ok(IngeniousReelConfig {
        output: OutputConfig {
            resolution: res,
            fps,
            ..Default::default()
        },
        audio: AudioConfig {
            source: audio,
            ..Default::default()
        },
        scenes,
        compare: CompareConfig {
            reference_frames_dir: ref_frames,
            ..Default::default()
        },
        ..Default::default()
    })
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn parse_background(v: &Value) -> BackgroundConfig {
    BackgroundConfig {
        kind: v["type"].as_str().unwrap_or("solid").to_string(),
        color: parse_color(v["color"].as_str().unwrap_or("#000000"), "#000000"),
        colors: v["colors"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(|s| parse_color(s, s))
                    .collect()
            })
            .unwrap_or_default(),
        angle: v["angle"].as_f64().unwrap_or(135.0) as f32,
        source: v["source"].as_str().map(|s| s.to_string()),
    }
}

fn parse_effects(v: &Value) -> EffectsConfig {
    EffectsConfig {
        motion_blur: v["motion_blur"].as_bool().unwrap_or(false),
        motion_blur_strength: v["motion_blur_strength"].as_f64().unwrap_or(0.5) as f32,
        glow: GlowConfig {
            enabled: v["glow"].as_bool().unwrap_or(false),
            color: v["glow_color"].as_str().map(|s| s.to_string()),
            intensity: v["glow_intensity"].as_f64().unwrap_or(0.6) as f32,
            ..Default::default()
        },
        particles: ParticlesConfig {
            enabled: v["particles"].as_bool().unwrap_or(false),
            color: v["particles_color"]
                .as_str()
                .unwrap_or("#7c6af7")
                .to_string(),
            count: v["particles_count"].as_u64().unwrap_or(60) as usize,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn str_or(v: &Value, key: &str, default: &str) -> String {
    v[key].as_str().unwrap_or(default).to_string()
}

/// Extract the first valid hex colour from a string, normalising to `#RRGGBB`.
fn parse_color(raw: &str, default: &str) -> String {
    if let Some(cap) = HEX_COLOR.captures(raw) {
        let hex = cap.get(1).unwrap().as_str();
        if hex.len() == 3 {
            let r = &hex[0..1];
            let g = &hex[1..2];
            let b = &hex[2..3];
            return format!("#{}{}{}{}{}{}", r, r, g, g, b, b).to_uppercase();
        }
        return format!("#{}", hex.to_uppercase());
    }
    default.to_string()
}

fn pos_or(v: &Value, key: &str, default: [f32; 2]) -> [f32; 2] {
    v[key]
        .as_array()
        .and_then(|a| Some([a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32]))
        .unwrap_or(default)
}

fn write_config(cfg: &IngeniousReelConfig, path: &PathBuf) -> Result<()> {
    let json = serde_json::to_string_pretty(cfg)?;
    std::fs::write(path, json)?;
    Ok(())
}

// ── Stub ──────────────────────────────────────────────────────────────────────

fn stub_scenes() -> Vec<SceneConfig> {
    vec![
        SceneConfig {
            id: "scene_1".into(),
            duration_s: 4.0,
            background: BackgroundConfig {
                kind: "gradient".into(),
                colors: vec!["#0a0a1a".into(), "#1a0a3a".into()],
                ..Default::default()
            },
            layers: vec![LayerConfig::Text(TextLayerConfig {
                content: "Your Headline".into(),
                size: 72,
                color: "#ffffff".into(),
                position: [0.5, 0.45],
                glow: true,
                animation: AnimationConfig {
                    kind: "slide_up".into(),
                    easing: "ease_out_cubic".into(),
                    duration_s: 0.6,
                    delay_s: 0.0,
                },
                ..Default::default()
            })],
            effects: EffectsConfig {
                glow: GlowConfig {
                    enabled: true,
                    radius: 14,
                    intensity: 0.4,
                    color: None,
                },
                particles: ParticlesConfig {
                    enabled: true,
                    count: 40,
                    color: "#7c6af7".into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        },
        SceneConfig {
            id: "scene_2".into(),
            duration_s: 3.0,
            background: BackgroundConfig {
                kind: "solid".into(),
                color: "#0f1117".into(),
                ..Default::default()
            },
            layers: vec![LayerConfig::Text(TextLayerConfig {
                content: "Supporting copy here".into(),
                size: 36,
                color: "#8892a4".into(),
                position: [0.5, 0.52],
                animation: AnimationConfig {
                    kind: "fade_in".into(),
                    easing: "ease_in_out".into(),
                    duration_s: 0.8,
                    delay_s: 0.0,
                },
                ..Default::default()
            })],
            transition_in: "fade".into(),
            transition_in_duration_s: 0.4,
            ..Default::default()
        },
    ]
}

fn stub_config() -> IngeniousReelConfig {
    IngeniousReelConfig {
        scenes: stub_scenes(),
        ..Default::default()
    }
}
