use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PsCommand;

#[async_trait]
impl IBotCommand for PsCommand {
    fn name(&self) -> &'static str {
        "ps"
    }

    fn description(&self) -> &'static str {
        "Lists top running processes."
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        match ctx.system_service.list_processes().await {
            Ok(mut processes) => {
                processes.truncate(50);
                if processes.is_empty() {
                    Ok(CommandResponse::success("No processes found."))
                } else {
                    let out = format!("Running processes (top 50):\n{}", processes.join("\n"));
                    let safe_output = out.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
                    Ok(CommandResponse::success_html(format!("<pre><code>{}</code></pre>", safe_output)))
                }
            }
            Err(e) => Ok(CommandResponse::error(format!("Failed to list processes: {}", e))),
        }
    }
}
