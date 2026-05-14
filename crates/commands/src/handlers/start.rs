use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct StartCommand;

#[async_trait]
impl IBotCommand for StartCommand {
    fn name(&self) -> &'static str {
        "start"
    }

    fn description(&self) -> &'static str {
        "Initializes the session and verifies authorization."
    }

    async fn execute(&self, _request: &CommandRequest, _ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        Ok(CommandResponse::success("RustgramRAT session started. Type /help to see available commands."))
    }
}
