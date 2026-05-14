use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct TextCommand;

#[async_trait]
impl IBotCommand for TextCommand {
    fn name(&self) -> &'static str {
        "text"
    }

    fn description(&self) -> &'static str {
        "Send text input. Usage: /text <message>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /text <message>".to_string()));
        }

        let text = request.raw_args.clone();
        let _ = ctx.remote_service.send_text(&text).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to send text: {}", e)))?;
        Ok(CommandResponse::success("Text sent successfully."))
    }
}