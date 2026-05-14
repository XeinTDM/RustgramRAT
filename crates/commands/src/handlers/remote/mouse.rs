use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct MouseCommand;

#[async_trait]
impl IBotCommand for MouseCommand {
    fn name(&self) -> &'static str {
        "mouse"
    }

    fn description(&self) -> &'static str {
        "Control the mouse cursor. Usage:\n/mouse to <x> <y>\n/mouse by <dx> <dy>\n/mouse click <left|right>\n/mouse dclick <left|right>\n/mouse down <left|right>\n/mouse up <left|right>\n/mouse scroll <v> <h>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Usage: /mouse <action> [args]".to_string()));
        }

        let action = request.args[0].to_lowercase();
        let svc = &ctx.remote_service;

        match action.as_str() {
            "to" => {
                if request.args.len() < 3 { return Err(core_crate::error::RatError::CommandFailed("Usage: /mouse to <x> <y>".to_string())); }
                let x: f64 = request.args[1].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid X coordinate".into()))?;
                let y: f64 = request.args[2].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid Y coordinate".into()))?;
                svc.mouse_move_to(x, y).await?;
            }
            "click" | "clk" => {
                let btn = if request.args.len() > 1 { &request.args[1] } else { "left" };
                svc.mouse_click(btn, false).await?;
            }
            "dclick" | "dclk" => {
                let btn = if request.args.len() > 1 { &request.args[1] } else { "left" };
                svc.mouse_click(btn, true).await?;
            }
            "down" | "dn" => {
                let btn = if request.args.len() > 1 { &request.args[1] } else { "left" };
                svc.mouse_down(btn).await?;
            }
            "up" => {
                let btn = if request.args.len() > 1 { &request.args[1] } else { "left" };
                svc.mouse_up(btn).await?;
            }
            "scroll" | "scr" => {
                if request.args.len() < 3 { return Err(core_crate::error::RatError::CommandFailed("Usage: /mouse scroll <v> <h>".to_string())); }
                let v: i32 = request.args[1].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid V scroll".into()))?;
                let h: i32 = request.args[2].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid H scroll".into()))?;
                svc.mouse_scroll(v, h).await?;
            }
            "by" => {
                if request.args.len() < 3 { return Err(core_crate::error::RatError::CommandFailed("Usage: /mouse by <dx> <dy>".to_string())); }
                let dx: f64 = request.args[1].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid dx coordinate".into()))?;
                let dy: f64 = request.args[2].parse().map_err(|_| core_crate::error::RatError::CommandFailed("Invalid dy coordinate".into()))?;
                svc.mouse_move_by(dx, dy).await?;
            }
            _ => return Ok(CommandResponse::error("Unknown action. Check /help mouse.")),
        }

        Ok(CommandResponse::success("Mouse command executed successfully."))
    }
}