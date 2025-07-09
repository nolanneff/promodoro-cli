use clap::{self, Command};

pub fn init_commands() -> Command {
    let commands = Command::new("promodoro-cli")
        .arg_required_else_help(true)
        .author("ThePipeFixer")
        .version("0.2.0")
        .about("Promodoro CLI is a promodoro timer in the cli")
        .subcommand(Command::new("start").about("Starts the pomodoro timer"))
        .subcommand(Command::new("settings").about("Change the settings"));
    commands
}
