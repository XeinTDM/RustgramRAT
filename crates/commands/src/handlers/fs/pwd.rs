use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct CurDirCommand;

#[async_trait]
impl IBotCommand for CurDirCommand {
    fn name(&self) -> &'static str {
        "curdir"
    }

    fn description(&self) -> &'static str {
        "Show current directory."
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let dir = ctx.file_service.get_current_directory().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to get current directory: {}", e)))?;
        Ok(CommandResponse::success(format!("Current directory:\n{}", dir)))
    }
}