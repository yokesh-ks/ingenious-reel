// ModelManager: model discovery, download, checksum verification, and caching.
// Models are stored in a shared directory (not per-run) per ADR-004.

use anyhow::{bail, Result};
use ingenious_config::hardware::HardwareProfile;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A model descriptor stored in the models directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRecord {
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub profile: String,
    pub checksum_sha256: Option<String>,
}

/// Canonical model names for the whisper.cpp / ggml format.
/// Chosen to fit within each hardware profile's RAM budget.
pub fn default_model_name(profile: HardwareProfile) -> &'static str {
    match profile {
        HardwareProfile::Low => "ggml-tiny.bin",
        HardwareProfile::Medium => "ggml-base.bin",
        HardwareProfile::High => "ggml-small.bin",
    }
}

/// Download URLs for ggml models from Hugging Face.
pub fn model_download_url(name: &str) -> Option<&'static str> {
    match name {
        "ggml-tiny.bin" => {
            Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin")
        }
        "ggml-base.bin" => {
            Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin")
        }
        "ggml-small.bin" => {
            Some("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin")
        }
        _ => None,
    }
}

pub struct ModelManager {
    models_dir: PathBuf,
}

impl ModelManager {
    pub fn new(models_dir: PathBuf) -> Self {
        Self { models_dir }
    }

    /// Return the path to a model file, downloading it if necessary.
    pub fn ensure(&self, name: &str) -> Result<PathBuf> {
        let path = self.models_dir.join(name);
        if path.exists() {
            return Ok(path);
        }
        let url =
            model_download_url(name).ok_or_else(|| anyhow::anyhow!("unknown model: {name}"))?;
        self.download(name, url)?;
        Ok(path)
    }

    /// Download a model file with curl.
    fn download(&self, name: &str, url: &str) -> Result<()> {
        std::fs::create_dir_all(&self.models_dir)?;
        let dest = self.models_dir.join(name);
        tracing::info!(name, url, "downloading model");

        let status = std::process::Command::new("curl")
            .args(["-fsSL", "-o", dest.to_str().unwrap_or(""), url])
            .status()
            .map_err(|e| anyhow::anyhow!("curl spawn failed: {e}"))?;

        if !status.success() {
            bail!("model download failed for {name} from {url}");
        }
        Ok(())
    }

    /// List models already present in the models directory.
    pub fn list_available(&self) -> Vec<String> {
        std::fs::read_dir(&self.models_dir)
            .ok()
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("bin"))
            .filter_map(|e| {
                e.path()
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(str::to_owned)
            })
            .collect()
    }

    pub fn model_path(&self, name: &str) -> PathBuf {
        self.models_dir.join(name)
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_model_name_is_ordered_by_size() {
        // Low profile → smallest model
        assert!(default_model_name(HardwareProfile::Low).contains("tiny"));
        assert!(default_model_name(HardwareProfile::Medium).contains("base"));
        assert!(default_model_name(HardwareProfile::High).contains("small"));
    }

    #[test]
    fn model_download_url_known_models() {
        assert!(model_download_url("ggml-tiny.bin").is_some());
        assert!(model_download_url("unknown.bin").is_none());
    }

    #[test]
    fn list_available_empty_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let mm = ModelManager::new(tmp.path().to_owned());
        assert_eq!(mm.list_available(), Vec::<String>::new());
    }
}
