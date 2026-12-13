use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read config file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid config JSON in '{path}': {source}")]
    Parse {
        path: String,
        #[source]
        source: serde_json::Error,
    },
}

// ── Helpers ───────────────────────────────────────────────────────────────────

pub fn hex_to_rgba(color: &str) -> [u8; 4] {
    let c = color.trim_start_matches('#');
    let r = u8::from_str_radix(&c[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&c[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&c[4..6], 16).unwrap_or(255);
    [r, g, b, 255]
}

// ── Output ────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct OutputConfig {
    pub resolution: [u32; 2],
    pub fps: u32,
    pub format: String,
    pub path: String,
    pub codec: String,
    pub crf: u32,
    pub preset: String,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            resolution: [1920, 1080],
            fps: 30,
            format: "mp4".into(),
            path: "./out/render.mp4".into(),
            codec: "libx264".into(),
            crf: 18,
            preset: "slow".into(),
        }
    }
}

// ── Audio ─────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct AudioConfig {
    pub source: Option<String>,
    pub volume: f32,
    pub fade_in_s: f32,
    pub fade_out_s: f32,
    pub delay_s: f32,
}

// ── Animation ─────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AnimationConfig {
    #[serde(rename = "type")]
    pub kind: String,
    pub easing: String,
    pub duration_s: f32,
    pub delay_s: f32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            kind: "none".into(),
            easing: "ease_out_cubic".into(),
            duration_s: 0.5,
            delay_s: 0.0,
        }
    }
}

// ── Layers ────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct TextLayerConfig {
    pub content: String,
    pub font: String,
    pub size: u32,
    pub color: String,
    pub opacity: f32,
    pub position: [f32; 2],
    pub anchor: String,
    pub shadow: bool,
    pub shadow_color: String,
    pub shadow_offset: [i32; 2],
    pub shadow_blur: u32,
    pub glow: bool,
    pub glow_color: Option<String>,
    pub glow_radius: u32,
    pub animation: AnimationConfig,
    pub exit_animation: AnimationConfig,
}

impl Default for TextLayerConfig {
    fn default() -> Self {
        Self {
            content: String::new(),
            font: "Arial".into(),
            size: 48,
            color: "#ffffff".into(),
            opacity: 1.0,
            position: [0.5, 0.5],
            anchor: "center".into(),
            shadow: false,
            shadow_color: "#000000".into(),
            shadow_offset: [2, 2],
            shadow_blur: 4,
            glow: false,
            glow_color: None,
            glow_radius: 8,
            animation: AnimationConfig::default(),
            exit_animation: AnimationConfig::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ImageLayerConfig {
    pub source: String,
    pub position: [f32; 2],
    pub scale: f32,
    pub opacity: f32,
    pub tint_color: Option<String>,
    pub tint_strength: f32,
    pub animation: AnimationConfig,
    pub exit_animation: AnimationConfig,
}

impl Default for ImageLayerConfig {
    fn default() -> Self {
        Self {
            source: String::new(),
            position: [0.5, 0.5],
            scale: 1.0,
            opacity: 1.0,
            tint_color: None,
            tint_strength: 0.0,
            animation: AnimationConfig::default(),
            exit_animation: AnimationConfig::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LayerConfig {
    Text(TextLayerConfig),
    Image(ImageLayerConfig),
}

// ── Background ────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct BackgroundConfig {
    #[serde(rename = "type")]
    pub kind: String,
    pub color: String,
    pub colors: Vec<String>,
    pub angle: f32,
    pub source: Option<String>,
}

impl Default for BackgroundConfig {
    fn default() -> Self {
        Self {
            kind: "solid".into(),
            color: "#000000".into(),
            colors: vec![],
            angle: 135.0,
            source: None,
        }
    }
}

// ── Effects ───────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ParticlesConfig {
    pub enabled: bool,
    pub count: usize,
    pub color: String,
    pub size_range: [f32; 2],
    pub speed_range: [f32; 2],
    pub lifetime_range: [f32; 2],
    pub gravity: f32,
    pub opacity: f32,
    pub spawn_area: [f32; 4],
}

impl Default for ParticlesConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            count: 50,
            color: "#ffffff".into(),
            size_range: [1.0, 4.0],
            speed_range: [10.0, 50.0],
            lifetime_range: [1.0, 3.0],
            gravity: 0.0,
            opacity: 0.6,
            spawn_area: [0.0, 0.0, 1.0, 1.0],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct GlowConfig {
    pub enabled: bool,
    pub radius: u32,
    pub intensity: f32,
    pub color: Option<String>,
}

impl Default for GlowConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            radius: 12,
            intensity: 0.6,
            color: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct EffectsConfig {
    pub motion_blur: bool,
    pub motion_blur_strength: f32,
    pub particles: ParticlesConfig,
    pub glow: GlowConfig,
    pub vignette: f32,
    pub film_grain: f32,
}

// ── Scene ─────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct SceneConfig {
    pub id: String,
    pub duration_s: f32,
    pub background: BackgroundConfig,
    pub layers: Vec<LayerConfig>,
    pub effects: EffectsConfig,
    pub transition_in: String,
    pub transition_in_duration_s: f32,
    pub transition_out: String,
    pub transition_out_duration_s: f32,
}

impl Default for SceneConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            duration_s: 5.0,
            background: BackgroundConfig::default(),
            layers: vec![],
            effects: EffectsConfig::default(),
            transition_in: "none".into(),
            transition_in_duration_s: 0.3,
            transition_out: "none".into(),
            transition_out_duration_s: 0.3,
        }
    }
}

// ── Compare ───────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct CompareConfig {
    pub enabled: bool,
    pub reference_frames_dir: Option<String>,
    pub ssim_threshold: f32,
    pub output_dir: String,
}

impl Default for CompareConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            reference_frames_dir: None,
            ssim_threshold: 0.75,
            output_dir: "./compare".into(),
        }
    }
}

// ── Root ──────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct IngeniousReelConfig {
    pub output: OutputConfig,
    pub audio: AudioConfig,
    pub scenes: Vec<SceneConfig>,
    pub effects: EffectsConfig,
    pub compare: CompareConfig,
}

impl IngeniousReelConfig {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let p = path.as_ref();
        let data = std::fs::read_to_string(p).map_err(|e| ConfigError::Io {
            path: p.display().to_string(),
            source: e,
        })?;
        serde_json::from_str(&data).map_err(|e| ConfigError::Parse {
            path: p.display().to_string(),
            source: e,
        })
    }
}
