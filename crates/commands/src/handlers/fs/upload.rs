use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct UploadCommand;

#[async_trait]
impl IBotCommand for UploadCommand {
    fn name(&self) -> &'static str {
        "upload"
    }

    fn description(&self) -> &'static str {
        "Uploads a document to the host. Send a file with the caption: /upload [dest_name]"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        let file_id = match &request.file_id {
            Some(id) => id,
            None => return Err(core_crate::error::RatError::CommandFailed("No document found. Please attach a file and set the caption to /upload [dest_name].".to_string())),
        };

        let dest_path = if !request.args.is_empty() {
            request.args.join(" ")
        } else {
            "uploaded_file.bin".to_string()
        };

        ctx.bot_session
            .download_file(file_id, &dest_path)
            .await
            .map_err(|e| {
                core_crate::error::RatError::CommandFailed(format!(
                    "Failed to download file: {}",
                    e
                ))
            })?;
        Ok(CommandResponse::success(format!(
            "Successfully saved file to '{}'",
            dest_path
        )))
    }
}
