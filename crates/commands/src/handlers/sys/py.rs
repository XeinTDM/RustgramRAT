use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct PyCommand;

#[async_trait]
impl IBotCommand for PyCommand {
    fn name(&self) -> &'static str {
        "py"
    }

    fn description(&self) -> &'static str {
        "Execute python expression or file in a persistent scope. Usage: /py <code> or attach a file."
    }

    async fn execute(
        &self,
        request: &CommandRequest,
        ctx: &CommandContext,
    ) -> core_crate::error::Result<CommandResponse> {
        if let Some(file_id) = &request.file_id {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let exec_id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let temp_script =
                std::env::temp_dir().join(format!("script_{}_{}.py", std::process::id(), exec_id));
            let temp_path_str = temp_script.to_string_lossy().to_string();

            if let Err(e) = ctx.bot_session.download_file(file_id, &temp_path_str).await {
                return Err(core_crate::error::RatError::CommandFailed(format!(
                    "Failed to download script: {}",
                    e
                )));
            }

            let output = ctx.python_service.execute_file(&temp_path_str).await;
            let _ = std::fs::remove_file(temp_script);

            match output {
                Ok(res) => {
                    let out = if res.is_empty() { "Executed!" } else { &res };
                    let safe_output = out
                        .replace("&", "&amp;")
                        .replace("<", "&lt;")
                        .replace(">", "&gt;");
                    Ok(CommandResponse::success_html(format!(
                        "<pre><code>{}</code></pre>",
                        safe_output
                    )))
                }
                Err(e) => Ok(CommandResponse::error(format!("Python Error: {}", e))),
            }
        } else {
            if request.args.is_empty() {
                return Err(core_crate::error::RatError::CommandFailed(
                    "Need an expression or file to execute.".to_string(),
                ));
            }

            let code = request.raw_args.clone();
            match ctx.python_service.execute(&code).await {
                Ok(res) => {
                    let out = if res.is_empty() { "Executed!" } else { &res };
                    let safe_output = out
                        .replace("&", "&amp;")
                        .replace("<", "&lt;")
                        .replace(">", "&gt;");
                    Ok(CommandResponse::success_html(format!(
                        "<pre><code>{}</code></pre>",
                        safe_output
                    )))
                }
                Err(e) => Ok(CommandResponse::error(format!("Python Error: {}", e))),
            }
        }
    }
}
