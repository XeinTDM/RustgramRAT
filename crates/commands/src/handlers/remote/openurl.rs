use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct OpenUrlCommand;

#[async_trait]
impl IBotCommand for OpenUrlCommand {
    fn name(&self) -> &'static str {
        "openurl"
    }

    fn description(&self) -> &'static str {
        "Open URL on default browser. Usage: /openurl <url>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /openurl <url>".to_string()));
        }

        let mut url = request.args[0].clone();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            url = format!("https://{}", url);
        }

        let _ = ctx.remote_service.open_url(&url).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to open URL: {}", e)))?;
        Ok(CommandResponse::success(format!("URL '{}' opened.", url)))
    }
}