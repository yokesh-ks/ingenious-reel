// Hardware detection and profile selection via sysinfo.

use serde::{Deserialize, Serialize};
use sysinfo::System;

/// Hardware capability profile, chosen by available RAM.
/// Governs model size selection and concurrency limits throughout the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareProfile {
    /// ≤ 4 GB RAM — tiny quantised models, no concurrency
    Low,
    /// 4–8 GB RAM — small models, limited concurrency
    Medium,
    /// > 8 GB RAM — standard models, full concurrency
    High,
}

impl HardwareProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            HardwareProfile::Low => "low",
            HardwareProfile::Medium => "medium",
            HardwareProfile::High => "high",
        }
    }

    /// Maximum parallel Tokio tasks allowed for CPU-bound work at this profile.
    pub fn max_parallelism(&self) -> usize {
        match self {
            HardwareProfile::Low => 1,
            HardwareProfile::Medium => 2,
            HardwareProfile::High => 4,
        }
    }
}

impl std::fmt::Display for HardwareProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Detected hardware capabilities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub total_ram_mb: u64,
    pub cpu_count: usize,
    pub os: String,
    pub profile: HardwareProfile,
}

impl HardwareInfo {
    /// Detect hardware capabilities from the running system.
    pub fn detect() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();

        let total_ram_mb = sys.total_memory() / 1024 / 1024;
        let cpu_count = sys.cpus().len().max(1);
        let os = System::long_os_version().unwrap_or_else(|| "unknown".into());

        let profile = match total_ram_mb {
            0..=4096 => HardwareProfile::Low,
            4097..=8192 => HardwareProfile::Medium,
            _ => HardwareProfile::High,
        };

        Self {
            total_ram_mb,
            cpu_count,
            os,
            profile,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_from_ram() {
        // 2 GB → Low
        let p = match 2048u64 {
            0..=4096 => HardwareProfile::Low,
            4097..=8192 => HardwareProfile::Medium,
            _ => HardwareProfile::High,
        };
        assert_eq!(p, HardwareProfile::Low);

        // 6 GB → Medium
        let p = match 6144u64 {
            0..=4096 => HardwareProfile::Low,
            4097..=8192 => HardwareProfile::Medium,
            _ => HardwareProfile::High,
        };
        assert_eq!(p, HardwareProfile::Medium);
    }

    #[test]
    fn hardware_info_detect_runs() {
        let info = HardwareInfo::detect();
        assert!(info.total_ram_mb > 0, "RAM should be detectable");
        assert!(info.cpu_count > 0, "CPU count should be > 0");
    }

    #[test]
    fn profile_serialises() {
        let s = serde_json::to_string(&HardwareProfile::Low).unwrap();
        assert_eq!(s, r#""low""#);
    }

    #[test]
    fn max_parallelism_ordered() {
        assert!(
            HardwareProfile::Low.max_parallelism() <= HardwareProfile::Medium.max_parallelism()
        );
        assert!(
            HardwareProfile::Medium.max_parallelism() <= HardwareProfile::High.max_parallelism()
        );
    }
}
