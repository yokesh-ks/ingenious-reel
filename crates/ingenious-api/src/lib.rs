//! Claude / LLM HTTP client — stub pending Phase 4.

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRequest {
    pub model: String,
    pub prompt: String,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub text: String,
    pub tokens_used: u32,
}

#[async_trait]
pub trait ModelClient: Send + Sync {
    async fn complete(&self, req: &ModelRequest) -> Result<ModelResponse>;
}
