use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct WallpaperCommand;

#[async_trait]
impl IBotCommand for WallpaperCommand {
    fn name(&self) -> &'static str {
        "wallpaper"
    }

    fn description(&self) -> &'static str {
        "Change wallpaper. Attach an image to the command."
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if let Some(file_id) = &request.file_id {
            let temp_img =
                std::env::temp_dir().join(format!("wallpaper_{}.jpg", std::process::id()));
            let temp_path_str = temp_img.to_string_lossy().to_string();

            if let Err(e) = ctx.bot_session.download_file(file_id, &temp_path_str).await {
                return Err(core_crate::error::RatError::CommandFailed(format!(
                    "Failed to download wallpaper: {}",
                    e
                )));
            }

            let result = ctx.system_service.set_wallpaper(&temp_path_str).await;

            match result {
                Ok(_) => Ok(CommandResponse::success("Wallpaper updated successfully!")),
                Err(e) => Ok(CommandResponse::error(format!(
                    "Failed to set wallpaper: {}",
                    e
                ))),
            }
        } else {
            Err(core_crate::error::RatError::CommandFailed(
                "No image attached. Please attach an image when sending the command.".to_string(),
            ))
        }
    }
}
