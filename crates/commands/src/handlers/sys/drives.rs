use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct DrivesCommand;

#[async_trait]
impl IBotCommand for DrivesCommand {
    fn name(&self) -> &'static str {
        "drives"
    }

    fn description(&self) -> &'static str {
        "Show all logical drives on this computer."
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let info = ctx.system_service.get_drives().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to get drives information: {}", e)))?;
        let safe_output = info.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
        Ok(CommandResponse::success_html(format!("<b>Drives:</b>\n<pre><code>{}</code></pre>", safe_output)))
    }
}