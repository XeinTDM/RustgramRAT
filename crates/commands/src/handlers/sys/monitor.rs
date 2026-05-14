use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct MonitorCommand;

#[async_trait]
impl IBotCommand for MonitorCommand {
    fn name(&self) -> &'static str {
        "monitor"
    }

    fn description(&self) -> &'static str {
        "Turn monitor off or on. Usage: /monitor <off|on>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /monitor <off|on>".to_string()));
        }

        let on = match request.args[0].to_lowercase().as_str() {
            "on" => true,
            "off" => false,
            _ => return Err(core_crate::error::RatError::CommandFailed("Argument must be 'on' or 'off'".to_string())),
        };

        ctx.system_service.set_monitor_state(on).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to change monitor state: {}", e)))?;
        Ok(CommandResponse::success(format!("Monitor turned {}.", if on { "on" } else { "off" })))
    }
}