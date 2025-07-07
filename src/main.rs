pub mod input;
mod interactive_modules;
pub mod promo_settings;
mod timer;

use crate::interactive_modules::i_term_settings;
use crate::timer::TimerManager;
use chrono;
use console::{Term, style};
use ctrlc;
use floating_duration::TimeAsFloat;
use input::init_commands;
use serde::{Deserialize, Serialize};
use std::num::ParseIntError;
use std::os::windows::process::CommandExt;
use std::sync::mpsc::channel;
use thiserror::Error;

#[derive(Error, Debug)]
enum CliError {
    #[error("Please enter a valid number for cycle count!")]
    CycleParseError(#[from] ParseIntError),
}
fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
    }
}
fn run() -> Result<(), CliError> {
    let term = Term::stdout();
    let mut timer_manager = TimerManager::new();
    let mut config_manager = promo_settings::ConfigManager::new_configmanager();
    let commands = init_commands().get_matches();
    match commands.subcommand() {
        Some(("time", sub_matches)) => {
            // TODO implement rest of args and update the config manager
            if let Some(min) = sub_matches.get_one::<String>("work_time") {
                config_manager.change_settings_worktime(min);
            }

            if let Some(min) = sub_matches.get_one::<String>("short_break_time") {
                config_manager.change_settings_short_break(min);
            }

            if let Some(min) = sub_matches.get_one::<String>("long_break_time") {
                config_manager.change_settings_long_break(min);
            }

            if let Some(min) = sub_matches.get_one::<String>("cycles_per_long_break") {
                config_manager
                    .change_settings_cycles(min.parse::<i32>().map_err(CliError::CycleParseError)?);
            }
        }
        Some(("notify", sub_matches)) => {
            if let Some(user_value) = sub_matches.get_one::<String>("notification_value") {
                match user_value.parse() {
                    Ok(bool_value) => {
                        config_manager.change_settings_notifications(bool_value);
                    }
                    Err(_) => {
                        println!("When setting Notification value must use 'true' or 'false'")
                    }
                }
            } else if config_manager.settings.notifications == true {
                config_manager.change_settings_notifications(false);
            } else {
                config_manager.change_settings_notifications(true);
            }
        }
        Some(("start", _sub_matches)) => {
            // CTRL-C handling
            let (tx, rx) = channel();
            ctrlc::set_handler(move || tx.send(()).expect("Could not send signal on channel."))
                .expect("Error setting Ctrl-C handler");
            // Timer logic
            println!("Starting Timer...");
            std::thread::sleep(std::time::Duration::from_millis(800));
            term.clear_last_lines(1).expect("Could not clear terminal");
            println!("\nPress {} to quit.\n", style("Ctrl-C").red().bold());
            timer_manager.run_promodoro(&config_manager, rx)
        }
        Some(("settings", _sub_matches)) => {
            config_manager.print_settings();
            i_term_settings(&mut config_manager);
        }
        _ => {}
    }
    Ok(())
}
