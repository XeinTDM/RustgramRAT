use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct ClipperCommand;

#[async_trait]
impl IBotCommand for ClipperCommand {
    fn name(&self) -> &'static str {
        "clipper"
    }

    fn description(&self) -> &'static str {
        "Toggle clipboard clipper on or off. Usage: /clipper <on|off>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Usage: /clipper <on|off>".to_string(),
            ));
        }

        let action = request.args[0].to_lowercase();
        match action.as_str() {
            "on" => {
                if let Err(e) = ctx.clipper.start().await {
                    return Err(core_crate::error::RatError::CommandFailed(format!(
                        "Failed to start clipper: {}",
                        e
                    )));
                }
                Ok(CommandResponse::success("Clipboard clipper started."))
            }
            "off" => {
                if let Err(e) = ctx.clipper.stop().await {
                    return Err(core_crate::error::RatError::CommandFailed(format!(
                        "Failed to stop clipper: {}",
                        e
                    )));
                }
                Ok(CommandResponse::success("Clipboard clipper stopped."))
            }
            _ => Err(core_crate::error::RatError::CommandFailed(
                "Usage: /clipper <on|off>".to_string(),
            )),
        }
    }
}
