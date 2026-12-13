//! Pre/post-skill hook execution — stub pending Phase 5.

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookPoint {
    PreSkill,
    PostSkill,
    OnError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookContext {
    pub skill_name: String,
    pub point: HookPoint,
}

#[async_trait]
pub trait HookRunner: Send + Sync {
    async fn run(&self, ctx: &HookContext) -> Result<()>;
}
