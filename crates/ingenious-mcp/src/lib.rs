//! MCP server exposing skill interfaces externally — stub pending Phase 5.

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub host: String,
    pub port: u16,
}

#[async_trait]
pub trait McpServer: Send + Sync {
    async fn serve(&self, cfg: &McpServerConfig) -> Result<()>;
}
