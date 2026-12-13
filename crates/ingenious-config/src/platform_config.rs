// Platform configuration: TOML file + environment variable overrides.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlatformConfig {
    pub data_dir: PathBuf,
    pub log_level: String,
    pub models: ModelsConfig,
    pub projects: ProjectsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelsConfig {
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectsConfig {
    pub dir: PathBuf,
    pub keep_days: u32,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        let data_dir = default_data_dir();
        Self {
            log_level: "info".into(),
            models: ModelsConfig {
                dir: data_dir.join("models"),
            },
            projects: ProjectsConfig {
                dir: data_dir.join("projects"),
                keep_days: 30,
            },
            data_dir,
        }
    }
}

impl Default for ModelsConfig {
    fn default() -> Self {
        Self {
            dir: default_data_dir().join("models"),
        }
    }
}

impl Default for ProjectsConfig {
    fn default() -> Self {
        Self {
            dir: default_data_dir().join("projects"),
            keep_days: 30,
        }
    }
}

fn default_data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ingenious-reel")
}

impl PlatformConfig {
    /// Load from a TOML file, falling back to defaults for any missing keys.
    /// Environment variables override file values:
    ///   IR_DATA_DIR, IR_LOG_LEVEL, IR_MODELS_DIR, IR_PROJECTS_DIR
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path.as_ref()).unwrap_or_default();
        let mut cfg: PlatformConfig =
            toml::from_str(&raw).map_err(|e| anyhow::anyhow!("config parse error: {e}"))?;
        cfg.apply_env_overrides();
        Ok(cfg)
    }

    /// Load defaults + env overrides without requiring a config file.
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        cfg.apply_env_overrides();
        cfg
    }

    fn apply_env_overrides(&mut self) {
        if let Ok(v) = std::env::var("IR_DATA_DIR") {
            self.data_dir = PathBuf::from(&v);
            // Re-anchor sub-dirs to the new data_dir unless overridden below.
            self.models.dir = PathBuf::from(&v).join("models");
            self.projects.dir = PathBuf::from(&v).join("projects");
        }
        if let Ok(v) = std::env::var("IR_LOG_LEVEL") {
            self.log_level = v;
        }
        if let Ok(v) = std::env::var("IR_MODELS_DIR") {
            self.models.dir = PathBuf::from(v);
        }
        if let Ok(v) = std::env::var("IR_PROJECTS_DIR") {
            self.projects.dir = PathBuf::from(v);
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("ingenious-reel.db")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_sensible_paths() {
        let cfg = PlatformConfig::default();
        assert!(cfg.data_dir.to_str().unwrap().contains("ingenious-reel"));
        assert!(cfg.models.dir.starts_with(&cfg.data_dir));
        assert!(cfg.projects.dir.starts_with(&cfg.data_dir));
        assert_eq!(cfg.projects.keep_days, 30);
    }

    #[test]
    fn from_toml_string_partial_override() {
        let raw = r#"
log_level = "debug"
"#;
        let cfg: PlatformConfig = toml::from_str(raw).unwrap();
        assert_eq!(cfg.log_level, "debug");
        assert_eq!(cfg.projects.keep_days, 30);
    }

    #[test]
    fn db_path_is_inside_data_dir() {
        let cfg = PlatformConfig::default();
        assert!(cfg.db_path().starts_with(&cfg.data_dir));
    }

    #[test]
    fn ir_data_dir_env_re_anchors_subdirs() {
        std::env::set_var("IR_DATA_DIR", "/tmp/ir-test");
        let cfg = PlatformConfig::from_env();
        assert_eq!(cfg.data_dir, std::path::PathBuf::from("/tmp/ir-test"));
        assert_eq!(
            cfg.models.dir,
            std::path::PathBuf::from("/tmp/ir-test/models")
        );
        assert_eq!(
            cfg.projects.dir,
            std::path::PathBuf::from("/tmp/ir-test/projects")
        );
        std::env::remove_var("IR_DATA_DIR");
    }
}
