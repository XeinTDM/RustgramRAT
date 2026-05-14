use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct InputCommand;

#[async_trait]
impl IBotCommand for InputCommand {
    fn name(&self) -> &'static str {
        "input"
    }

    fn description(&self) -> &'static str {
        "Simulate keyboard input with virtual keycode, expressed in hexadecimal. Usage: /input <hex> [+<hex>]"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /input <hex> [+<hex>]".to_string()));
        }

        for arg in &request.args {
            let parts: Vec<&str> = arg.split('+').collect();
            let mut keys = Vec::new();
            
            for part in parts {
                match u16::from_str_radix(part, 16) {
                    Ok(k) => keys.push(k),
                    Err(_) => return Ok(CommandResponse::error(format!("Invalid hex code: {}", part))),
                }
            }

            if let Err(e) = ctx.remote_service.send_keys(&keys).await {
                return Err(core_crate::error::RatError::CommandFailed(format!("Failed to simulate keys: {}", e)));
            }
        }

        Ok(CommandResponse::success("Keys sent successfully."))
    }
}