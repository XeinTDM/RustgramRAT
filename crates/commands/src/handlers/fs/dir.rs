use crate::base::{CommandContext, IBotCommand};
use async_trait::async_trait;
use core_crate::models::{CommandRequest, CommandResponse};

pub struct DirCommand;

#[async_trait]
impl IBotCommand for DirCommand {
    fn name(&self) -> &'static str {
        "dir"
    }

    fn description(&self) -> &'static str {
        "Lists the contents of a directory. Usage: /dir [path]"
    }

    async fn execute(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let path_str = request.args.join(" ");
        let path = if path_str.is_empty() {
            "."
        } else {
            &path_str
        };

        match ctx.file_service.list_directory(path).await {
            Ok(entries) => {
                if entries.is_empty() {
                    let safe_path = path.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
                    Ok(CommandResponse::success_html(format!("Directory '{}' is empty.", safe_path)))
                } else {
                    let formatted_entries = entries.join("\n");
                    let safe_output = formatted_entries.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
                    let safe_path = path.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;");
                    Ok(CommandResponse::success_html(format!("<b>Contents of '{}':</b>\n<pre><code>{}</code></pre>", safe_path, safe_output)))
                }
            }
            Err(e) => Ok(CommandResponse::error(format!("Failed to list directory: {}", e))),
        }
    }
}
