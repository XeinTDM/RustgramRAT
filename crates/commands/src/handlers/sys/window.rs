use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct WindowCommand;

#[async_trait]
impl IBotCommand for WindowCommand {
    fn name(&self) -> &'static str {
        "window"
    }

    fn description(&self) -> &'static str {
        "Manage windows. Usage: /window <info|min|max|r|c> <title_or_pointer>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /window <action> <title_or_pointer>".to_string()));
        }

        let action = &request.args[0];
        let title_or_pointer = if request.args.len() > 1 {
            request.args[1..].join(" ")
        } else {
            String::new()
        };

        let res = ctx.system_service.manage_window(&title_or_pointer, action).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to manage window: {}", e)))?;
        Ok(CommandResponse::success(res))
    }
}