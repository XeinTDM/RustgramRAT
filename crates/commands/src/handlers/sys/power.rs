use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PowerCommand;

#[async_trait]
impl IBotCommand for PowerCommand {
    fn name(&self) -> &'static str {
        "power"
    }

    fn description(&self) -> &'static str {
        "Switch PC power state. Usage: /power <off|restart|logoff>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /power <off|restart|logoff>".to_string(),
            ));
        }

        let action = request.args[0].to_lowercase();
        match action.as_str() {
            "off" => ctx.system_service.shutdown().await,
            "restart" => ctx.system_service.restart().await,
            "logoff" => ctx.system_service.logoff().await,
            _ => {
                return Err(core_crate::error::RatError::CommandFailed(
                    "Wrong usage. Available options: off, restart, logoff.".to_string(),
                ))
            }
        }.map_err(|e| {
            core_crate::error::RatError::CommandFailed(format!(
                "Failed to execute power command: {}",
                e
            ))
        })?;

        Ok(CommandResponse::success(format!(
            "Power command '{}' executed.",
            action
        )))
    }
}
