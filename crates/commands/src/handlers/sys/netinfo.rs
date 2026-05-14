use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct NetInfoCommand;

#[async_trait]
impl IBotCommand for NetInfoCommand {
    fn name(&self) -> &'static str {
        "netinfo"
    }

    fn description(&self) -> &'static str {
        "Show info about internet connection"
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let info = ctx.network_service.get_network_info().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to get network information: {}", e)))?;
        let safe_output = info.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
        Ok(CommandResponse::success_html(format!("<b>Network Info:</b>\n<pre><code>{}</code></pre>", safe_output)))
    }
}