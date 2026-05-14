use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct MessageCommand;

#[async_trait]
impl IBotCommand for MessageCommand {
    fn name(&self) -> &'static str {
        "message"
    }

    fn description(&self) -> &'static str {
        "Send message with dialog window. Usage: /message <text>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /message <text>".to_string(),
            ));
        }

        let text = request.raw_args.clone();
        let svc = ctx.remote_service.clone();
        let _ = ctx
            .bot_session
            .send_message(request.user_id, "Message box sent!")
            .await;

        let _ = svc.show_message_box(&text).await.map_err(|e| {
            core_crate::error::RatError::CommandFailed(format!("Failed to show message box: {}", e))
        })?;
        Ok(CommandResponse::success("Message box closed."))
    }
}
