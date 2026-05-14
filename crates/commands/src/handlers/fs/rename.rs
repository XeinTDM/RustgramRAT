use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};
use std::path::Path;

pub struct RenameCommand;

#[async_trait]
impl IBotCommand for RenameCommand {
    fn name(&self) -> &'static str {
        "rename"
    }

    fn description(&self) -> &'static str {
        "Rename file or directory. Usage: /rename <old_path> <new_name>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.len() < 2 {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /rename <old_path> <new_name>".to_string(),
            ));
        }

        let old_path = &request.args[0];
        let new_name = &request.args[1];

        let dir = Path::new(old_path)
            .parent()
            .unwrap_or_else(|| Path::new(""));
        let new_path = dir.join(new_name).to_string_lossy().into_owned();

        let _ = ctx
            .file_service
            .rename(old_path, &new_path)
            .await
            .map_err(|e| {
                core_crate::error::RatError::CommandFailed(format!("Failed to rename: {}", e))
            })?;
        Ok(CommandResponse::success("Renamed successfully."))
    }
}
