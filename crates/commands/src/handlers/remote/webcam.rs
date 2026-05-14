use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct WebcamCommand;

#[async_trait]
impl IBotCommand for WebcamCommand {
    fn name(&self) -> &'static str {
        "webcam"
    }

    fn description(&self) -> &'static str {
        "Take a photo from webcamera."
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let image_bytes = ctx.remote_service.take_webcam_photo().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to take webcam photo: {}", e)))?;

        ctx.bot_session.send_photo(request.user_id, image_bytes).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to send webcam photo: {}", e)))?;
        Ok(CommandResponse::success("Webcam photo captured and sent."))
    }
}