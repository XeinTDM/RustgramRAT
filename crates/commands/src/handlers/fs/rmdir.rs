use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct RmdirCommand;

#[async_trait]
impl IBotCommand for RmdirCommand {
    fn name(&self) -> &'static str {
        "rmdir"
    }

    fn description(&self) -> &'static str {
        "Remove directory recursively. Usage: /rmdir <path>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /rmdir <path>".to_string()));
        }

        let target_dir = request.args.join(" ");

        let _ = ctx.file_service.delete_file(&target_dir).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to remove directory: {}", e)))?;
        Ok(CommandResponse::success("Directory removed."))
    }
}