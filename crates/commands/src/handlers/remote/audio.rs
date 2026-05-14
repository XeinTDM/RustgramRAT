use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct AudioCommand;

#[async_trait]
impl IBotCommand for AudioCommand {
    fn name(&self) -> &'static str {
        "audio"
    }

    fn description(&self) -> &'static str {
        "Record audio from microphone for given amount of secs. Usage: /audio <seconds>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /audio <seconds>".to_string(),
            ));
        }

        let duration_secs: u32 = request.args[0].parse().map_err(|_| {
            core_crate::error::RatError::CommandFailed(
                "Duration must be a positive integer.".to_string(),
            )
        })?;

        let _ = ctx
            .bot_session
            .send_message(
                request.user_id,
                &format!("Recording for {} seconds...", duration_secs),
            )
            .await;

        let audio_bytes = ctx.remote_service.record_audio(duration_secs).await?;

        ctx.bot_session
            .send_voice(request.user_id, audio_bytes)
            .await
            .map_err(|e| {
                core_crate::error::RatError::CommandFailed(format!("Failed to send audio: {}", e))
            })?;

        Ok(CommandResponse::success("Audio recorded and sent."))
    }
}
