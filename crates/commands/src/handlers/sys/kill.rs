use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct KillCommand;

#[async_trait]
impl IBotCommand for KillCommand {
    fn name(&self) -> &'static str {
        "kill"
    }

    fn description(&self) -> &'static str {
        "Terminates a specific process. Usage: /kill <pid>"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed("Please provide a process ID (PID) to kill. Usage: /kill <pid>".to_string()));
        }

        let pid_str = &request.args[0];
        let pid: u32 = match pid_str.parse() {
            Ok(p) => p,
            Err(_) => return Err(core_crate::error::RatError::CommandFailed(format!("Invalid PID: {}", pid_str))),
        };

        ctx.system_service.kill_process(pid).await.map_err(|e| core_crate::error::RatError::CommandFailed(format!("Failed to kill process {}: {}", pid, e)))?;
        Ok(CommandResponse::success(format!("Successfully killed process {}", pid)))
    }
}
