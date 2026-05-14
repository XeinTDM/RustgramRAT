use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};
use std::path::Path;

pub struct CopyFileCommand;

#[async_trait]
impl IBotCommand for CopyFileCommand {
    fn name(&self) -> &'static str {
        "copyfile"
    }

    fn description(&self) -> &'static str {
        "Copy file. First argument is file path, second is destination path. Usage: /copyfile <src> <dst>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.len() < 2 {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /copyfile <src> <dst>".to_string(),
            ));
        }

        let src = &request.args[0];
        let dst = &request.args[1];

        let dst_path = Path::new(dst);
        let final_dst = if dst_path.is_dir() {
            let file_name = Path::new(src).file_name().unwrap_or_default();
            dst_path.join(file_name).to_string_lossy().into_owned()
        } else {
            dst.to_string()
        };

        let _ = ctx
            .file_service
            .copy_file(src, &final_dst)
            .await
            .map_err(|e| {
                core_crate::error::RatError::CommandFailed(format!("Failed to copy file: {}", e))
            })?;
        Ok(CommandResponse::success("File copied successfully."))
    }
}
