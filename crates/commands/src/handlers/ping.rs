use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PingCommand;

#[async_trait]
impl IBotCommand for PingCommand {
    fn name(&self) -> &'static str {
        "ping"
    }

    fn description(&self) -> &'static str {
        "Checks if the bot is responsive."
    }

    async fn execute(&self, _request: &CommandRequest, _ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        Ok(CommandResponse::success("Pong! System is active."))
    }
}
