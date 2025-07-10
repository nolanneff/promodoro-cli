pub mod input;
mod interactive_modules;
pub mod promo_settings;
mod timer;
mod sound_manager;
mod config_paths;

use crate::interactive_modules::i_term_settings;
use crate::timer::TimerManager;
use ctrlc;
use input::init_commands;
use std::num::ParseIntError;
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
    console::set_colors_enabled(true);
    let sound_manager = match sound_manager::SoundManager::new() {
        Ok(manager) => manager,
        Err(e) => {
            eprintln!("Failed to initialize sound manager: {}", e);
            return Ok(()); // Continue without sound
        }
    };


    let mut timer_manager = TimerManager::new();
    let mut config_manager = promo_settings::ConfigManager::new_configmanager();
    let commands = init_commands().get_matches();
    match commands.subcommand() {
        Some(("start", _sub_matches)) => {
            // CTRL-C handling
            let (tx, rx) = channel();
            ctrlc::set_handler(move || tx.send(()).expect("Could not send signal on channel."))
                .expect("Error setting Ctrl-C handler");
            timer_manager.run_promodoro(&config_manager, rx, &sound_manager)
        }
        Some(("settings", _sub_matches)) => {
            config_manager.print_settings();
            i_term_settings(&mut config_manager);
        }
        _ => {}
    }
    Ok(())
}
