use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct RepeatCommand;

#[async_trait]
impl IBotCommand for RepeatCommand {
    fn name(&self) -> &'static str {
        "repeat"
    }

    fn description(&self) -> &'static str {
        "Repeat command by replying to a message. (Note: Currently limited in RustgramRAT)."
    }

    async fn execute(&self, _request: &CommandRequest, _ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        Ok(CommandResponse::success("Repeat command is currently not fully supported because replied message contexts are not yet parsed."))
    }
}