//! Tool registry and permission control — stub pending Phase 5.

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub tool: String,
    pub input: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub output: serde_json::Value,
}

#[async_trait]
pub trait ToolExecutor: Send + Sync {
    fn tools(&self) -> Vec<ToolDefinition>;
    async fn execute(&self, call: &ToolCall) -> Result<ToolResult>;
}
