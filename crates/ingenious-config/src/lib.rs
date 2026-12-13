pub mod error;
pub mod hardware;
pub mod platform_config;

pub use hardware::{HardwareInfo, HardwareProfile};
pub use platform_config::{PlatformConfig, ModelsConfig, ProjectsConfig};
