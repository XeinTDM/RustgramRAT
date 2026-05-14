use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct DeleteCommand;

#[async_trait]
impl IBotCommand for DeleteCommand {
    fn name(&self) -> &'static str {
        "delete"
    }

    fn description(&self) -> &'static str {
        "Deletes a file or directory. Usage: /delete <path>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Please provide a path to delete. Usage: /delete <path>".to_string()));
        }

        let path = request.args.join(" ");

        let _ = ctx.file_service.delete_file(&path).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to delete '{}': {}", path, e)))?;
        Ok(CommandResponse::success(format!("Successfully deleted '{}'", path)))
    }
}
