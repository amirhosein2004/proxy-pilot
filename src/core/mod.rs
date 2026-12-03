pub mod xray;

use async_trait::async_trait;

use crate::error::Result;

/// Abstraction over a proxy runtime core (e.g. Xray, sing-box).
#[async_trait]
pub trait ProxyCore: Send + Sync {
    fn name(&self) -> &'static str;
    async fn is_installed(&self) -> bool;
    async fn install(&self) -> Result<()>;
    async fn active_profile(&self) -> Result<Option<String>>;
    async fn switch_profile(&self, outbound_tag: &str) -> Result<()>;
    async fn reload(&self) -> Result<()>;
}
