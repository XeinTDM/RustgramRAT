use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct ScreenshotCommand;

#[async_trait]
impl IBotCommand for ScreenshotCommand {
    fn name(&self) -> &'static str {
        "screenshot"
    }

    fn description(&self) -> &'static str {
        "Take a screenshot of the primary display."
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let image_bytes = ctx.remote_service.take_screenshot().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to take screenshot: {}", e)))?;

        let chat_id = request.user_id;
        
        ctx.bot_session.send_photo(chat_id, image_bytes).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to send screenshot: {}", e)))?;
        Ok(CommandResponse::success("Screenshot captured and sent."))
    }
}