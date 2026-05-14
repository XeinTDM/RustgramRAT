use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct MkdirCommand;

#[async_trait]
impl IBotCommand for MkdirCommand {
    fn name(&self) -> &'static str {
        "mkdir"
    }

    fn description(&self) -> &'static str {
        "Creates a new directory. Usage: /mkdir <name>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /mkdir <name>".to_string()));
        }

        let dir_name = request.args.join(" ");

        let _ = ctx.file_service.create_directory(&dir_name).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to create directory: {}", e)))?;
        Ok(CommandResponse::success(format!("Directory '{}' created successfully.", dir_name)))
    }
}
