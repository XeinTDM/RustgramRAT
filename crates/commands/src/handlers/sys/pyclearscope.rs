use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PyClearScopeCommand;

#[async_trait]
impl IBotCommand for PyClearScopeCommand {
    fn name(&self) -> &'static str {
        "pyclearscope"
    }

    fn description(&self) -> &'static str {
        "Clear python execution scope."
    }

    async fn execute(&self, _request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let _ = ctx.python_service.clear_scope().await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to clear scope: {}", e)))?;
        Ok(CommandResponse::success("Python scope cleared!"))
    }
}