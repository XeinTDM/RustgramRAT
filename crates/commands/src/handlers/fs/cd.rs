use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};
use std::env;

pub struct CdCommand;

#[async_trait]
impl IBotCommand for CdCommand {
    fn name(&self) -> &'static str {
        "cd"
    }

    fn description(&self) -> &'static str {
        "Changes the current working directory. Usage: /cd <path>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        _ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Please provide a path. Usage: /cd <path>".to_string(),
            ));
        }

        let path = request.args.join(" ");

        match env::set_current_dir(&path) {
            Ok(_) => {
                let current_dir = env::current_dir().unwrap_or_default();
                Ok(CommandResponse::success(format!(
                    "Directory changed to '{}'",
                    current_dir.display()
                )))
            }
            Err(e) => Ok(CommandResponse::error(format!(
                "Failed to change directory to '{}': {}",
                path, e
            ))),
        }
    }
}
