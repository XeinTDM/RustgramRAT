use crate::base::{CommandContext, IBotCommand};
use core_crate::models::{CommandRequest, CommandResponse};
use std::collections::HashMap;

#[derive(Default)]
pub struct CommandDispatcher {
    commands: HashMap<String, Box<dyn IBotCommand>>,
    aliases: HashMap<String, String>,
}

impl CommandDispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<C: IBotCommand + 'static>(&mut self, command: C) {
        let name = command.name().to_lowercase();
        for alias in command.aliases() {
            self.aliases.insert(alias.to_lowercase(), name.clone());
        }
        self.commands.insert(name, Box::new(command));
    }

    pub async fn dispatch(&self, request: &CommandRequest, ctx: &CommandContext) -> core_crate::error::Result<CommandResponse> {
        let cmd_name = request.command_name.to_lowercase();
        
        if cmd_name == "commands" {
            let mut help_text = String::from("List of all commands:\n\n");
            let mut sorted_commands: Vec<_> = self.commands.keys().collect();
            sorted_commands.sort();
            
            for name in sorted_commands {
                help_text.push_str(&format!("/{name}\n"));
            }
            help_text.push_str("\nHold to copy command");
            return Ok(CommandResponse::success(help_text));
        }

        if cmd_name == "help" {
            if request.args.is_empty() {
                let help_text = "Use this command to retrieve description of other commands, like this: /help screenshot\nTo get list of all commands - type /commands";
                return Ok(CommandResponse::success(help_text));
            }

            let target = request.args[0].to_lowercase();
            let actual_name = self.aliases.get(&target).unwrap_or(&target);

            if let Some(command) = self.commands.get(actual_name) {
                let mut description = format!("<b>/{}</b>\n", command.name().to_uppercase());
                let aliases = command.aliases();
                if !aliases.is_empty() {
                    description.push_str(&format!("Aliases: {}\n\n", aliases.join(", ")));
                }
                description.push_str(&format!("{}\n", command.description()));
                if let Some(example) = command.example() {
                    description.push_str(&format!("Example: {}", example));
                }
                return Ok(CommandResponse::success_html(description));
            } else {
                return Ok(CommandResponse::error("This command doesn't exist! To get list of all commands - type /commands".to_string()));
            }
        }

        if let Some(cmd) = self.commands.get(&cmd_name) {
            cmd.execute(request, ctx).await
        } else if let Some(target_name) = self.aliases.get(&cmd_name) {
            if let Some(cmd) = self.commands.get(target_name) {
                cmd.execute(request, ctx).await
            } else {
                Ok(CommandResponse::error(format!("Unknown command: {}", cmd_name)))
            }
        } else {
            Ok(CommandResponse::error(format!("Unknown command: {}", cmd_name)))
        }
    }
}
