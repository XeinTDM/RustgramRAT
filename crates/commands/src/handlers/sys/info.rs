use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct InfoCommand;

#[async_trait]
impl IBotCommand for InfoCommand {
    fn name(&self) -> &'static str {
        "info"
    }

    fn description(&self) -> &'static str {
        "Displays system specifications and network information."
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let info = ctx.system_service.get_system_info().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to retrieve system info: {}", e)))?;
        let safe_output = info.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
        Ok(CommandResponse::success_html(format!("<b>System Info:</b>\n<pre><code>{}</code></pre>", safe_output)))
    }
}
