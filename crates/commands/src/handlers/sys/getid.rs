use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct GetIdCommand;

#[async_trait]
impl IBotCommand for GetIdCommand {
    fn name(&self) -> &'static str {
        "getid"
    }

    fn description(&self) -> &'static str {
        "Get current chat id."
    }

    async fn execute(&self, request: &CommandRequest, _ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        Ok(CommandResponse::success(format!("Chat ID: {}", request.user_id)))
    }
}