use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct ExecCommand;

#[async_trait]
impl IBotCommand for ExecCommand {
    fn name(&self) -> &'static str {
        "exec"
    }

    fn description(&self) -> &'static str {
        "Executes a system shell command. Usage: /exec <command>"
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if request.args.is_empty() {
            return Err(core_crate::error::RatError::CommandFailed(
                "Please provide a command to execute. Usage: /exec <command>".to_string(),
            ));
        }

        let cmd = request.raw_args.clone();

        match ctx.system_service.execute_command(&cmd).await {
            Ok(output) => {
                let safe_output = output
                    .replace("&", "&amp;")
                    .replace("<", "&lt;")
                    .replace(">", "&gt;");

                Ok(CommandResponse::success_html(format!(
                    "Output:\n<pre><code>{}</code></pre>",
                    safe_output
                )))
            }
            Err(e) => Ok(CommandResponse::error(format!(
                "Failed to execute command: {}",
                e
            ))),
        }
    }
}
