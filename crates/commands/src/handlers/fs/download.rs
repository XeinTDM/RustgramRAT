use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct DownloadCommand;

#[async_trait]
impl IBotCommand for DownloadCommand {
    fn name(&self) -> &'static str {
        "download"
    }

    fn description(&self) -> &'static str {
        "Downloads a file from the host to the chat. Usage: /download <file_path>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Please provide the path to the file. Usage: /download <file_path>".to_string()));
        }

        let path = request.args.join(" ");

        let _ = ctx.bot_session.send_document(request.user_id, &path).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to send file '{}': {}", path, e)))?;
        Ok(CommandResponse::success(format!("Successfully sent '{}'", path)))
    }
}
