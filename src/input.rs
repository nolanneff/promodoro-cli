use crate::input::clap::arg;
use clap::{self, ArgAction, ArgGroup, Command};

pub fn init_commands() -> Command {
    let commands = Command::new("promodoro-cli")
        .arg_required_else_help(true)
        .author("ThePipeFixer")
        .version("0.1.0")
        .about("Promodoro CLI is a promodoro timer in the cli (who would have thought?)")
        .arg(
            arg!(
                timerchild: --timerchild
            )
            .action(ArgAction::SetTrue)
            .hide(true),
        )
        .arg(
            arg!(
                ownerpid: --ownerpid [PID]
            )
            .hide(true),
        )
        .subcommand(
            Command::new("time")
                .about("Sets duration time for work/break")
                .arg(arg!(
                    work_time: -w --work [NUMBER] "Sets the work time"
                ))
                .arg_required_else_help(true)
                .arg(arg!(
                    short_break_time: -s --shortbreak [NUMBER] "Sets the short break time"
                ))
                .arg_required_else_help(true)
                .arg(arg!(
                    long_break_time: -l --longbreak [NUMBER] "Sets the long break time"
                ))
                .arg_required_else_help(true)
                .arg(arg!(
                    cycles_per_long_break: -c --cycles [NUMBER] "Sets the cycles per long break"
                ))
                .arg_required_else_help(true)
                .group(
                    ArgGroup::new("durations")
                        .args([
                            "work_time",
                            "short_break_time",
                            "long_break_time",
                            "cycles_per_long_break",
                        ])
                        .required(true),
                ),
        )
        .subcommand(
            Command::new("notify")
                .about("Set notifications on/off")
                .arg(arg!(
                    notification_value: [BOOL] "Sets the notifications true|false"
                )),
        )
        .subcommand(Command::new("start").about("Starts the pomodoro timer"))
        .subcommand(Command::new("settings").about("Prints the pomodoro settings"));
    commands
}
