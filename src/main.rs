pub mod input;
pub mod promo_settings;

use humantime::parse_duration;
use input::init_commands;
use promo_settings::ConfigManager;
use serde::{Deserialize, Serialize};
use std::num::ParseIntError;
use std::os::windows::process::CommandExt;
use thiserror::Error;
use win_toast_notify::{CropCircle, Duration, WinToastNotify};
use windows_sys60::Win32::System::Threading::CREATE_NO_WINDOW;
use floating_duration::TimeAsFloat;
use sysinfo::{System, Signal, ProcessesToUpdate};
use indicatif::{ProgressBar, ProgressStyle};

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
    let mut config_manager = promo_settings::ConfigManager::new_configmanager();
    config_manager.print_settings();
    let commands = init_commands().get_matches();
    // spawn child timer
    // TODO delete this and anything to do with spawning a child process as its no longer needed
    if commands.get_flag("timerchild") {
        let timer_handler = run_promodoro(&config_manager);
        return Ok(());
    }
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
                        println!("Notifications set to {}", bool_value);
                    }
                    Err(_) => {
                        println!("When setting Notification value must use 'true' or 'false'")
                    }
                }
                config_manager.save_settings();
            } else if config_manager.settings.notifications == true {
                config_manager.change_settings_notifications(false);
                println!("Notifications set to false");
                config_manager.save_settings();
            } else {
                config_manager.change_settings_notifications(true);
                println!("Notifications set to true");
                config_manager.save_settings();
            }
        }
        Some(("start", _sub_matches)) => {
            run_promodoro(&config_manager)
            // timer_spawn().expect("Failed to spawn timer");
        }
        Some(("stop", _sub_matches)) => {
            kill_by_name("promodoro-cli.exe")
        }
        _ => {}
    }
    //timer_handle;
    Ok(())
}

fn timer_spawn() -> std::io::Result<()> {
    std::process::Command::new(std::env::current_exe().expect("Failed to start exe"))
        .args(["--timerchild"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .expect("failed to spawn child");
    Ok(())
}
pub enum TimerState {
    Work,
    ShortBreak,
    LongBreak,
}


fn timer_start(config_manager: &ConfigManager, state: TimerState) {
    let work_time = &config_manager.settings.durations.work_time;
    let short_break_time = &config_manager.settings.durations.short_break_time;
    let long_break_time = &config_manager.settings.durations.long_break_time;



    let (total_minutes, status) = match state {
        TimerState::Work => (parse_duration(&work_time).unwrap().as_secs(), "Work Timer |".to_string()),
        TimerState::ShortBreak => (parse_duration(&short_break_time).unwrap().as_secs(), "Short Break |".to_string()),
        TimerState::LongBreak => (parse_duration(&long_break_time).unwrap().as_secs(), "Long Break |".to_string()),
    };
    // Progress bar style
    let progress_style = ProgressStyle::with_template("{msg} {bar:40.cyan/blue} [{eta_precise}]")
        .unwrap();
    
    // Progress bar
    let progress_bar = ProgressBar::new(total_minutes)
        .with_style(progress_style)
        .with_message(status);

    for elapsed in 1..=total_minutes {
        std::thread::sleep(std::time::Duration::from_secs(1));
        progress_bar.inc(1);

    }
    println!("\nTimer finished!");
}

const APP_ID: &str = "ThePipeFixerSoft.Promodoro";
const APP_NAME: &str = "Promodoro-cli";
const ICON_PATH: &str = r"C:\Dev\projects\rust-learning\promodoro-cli\icons\promodoro.ico";


fn show_timer_toast(config_manager: &ConfigManager, state: TimerState) {
    let tag = "weekly-playlist";
    let title = "Promodoro-cli";
    let mut value = 0.0;
    let mut value_string = String::from("");
    let work_time = &config_manager.settings.durations.work_time;
    let short_break_time = &config_manager.settings.durations.short_break_time;
    let long_break_time = &config_manager.settings.durations.long_break_time;

    let (max_min, mut status) = match state {
        TimerState::Work => (parse_duration(&work_time).unwrap().as_secs(), "Work Timer:".to_string()),
        TimerState::ShortBreak => (parse_duration(&short_break_time).unwrap().as_secs(), "Short Break:".to_string()),
        TimerState::LongBreak => (parse_duration(&long_break_time).unwrap().as_secs(), "Long Break:".to_string()),
    };


    println!("Work time: {}", max_min);

    WinToastNotify::new()
        .set_duration(Duration::Long)
        .set_title(title)
        .set_progress(tag, title, &status, value, &value_string)
        .show()
        .expect("Failed to show toast notification");

    for elapsed in 1..=max_min {
        std::thread::sleep(std::time::Duration::from_secs(1));
        value = elapsed as f32 / max_min as f32;
        if elapsed != max_min {
            let total_min = max_min / 60;
            let mins = elapsed / 60;
            let secs = elapsed % 60;
            value_string = format!("{mins} min {secs:02} sec / {total_min} min");
            WinToastNotify::progress_update(None, tag, value, &value_string).expect("Failed to update");
        } else {
            status = String::from("Completed");
            WinToastNotify::progress_complete(None, tag, &status, &value_string).expect("Failed to complete");
        };
    };
}

pub fn run_promodoro(config_manager: &ConfigManager) {
    use TimerState::*;

    let target = config_manager.settings.cycles_per_long_break;
    let mut cycles = 0;

    loop {
        timer_start(&config_manager, Work);
        cycles += 1;

        if cycles == target {
            timer_start(&config_manager, LongBreak);
            cycles = 0;
        }
        else {
            timer_start(&config_manager, ShortBreak);
        }
    }
}

/// Kills **all** processes whose executable name matches `target` (case-insensitive).
fn kill_by_name(target: &str) {
    let mut sys = System::new_all();      // mutable for .kill_with()
    sys.refresh_processes(ProcessesToUpdate::All, true);

    for (pid, process) in sys.processes() {
        if process
            .name()
            .to_string_lossy()
            .eq_ignore_ascii_case(target)
        {
            println!("Killing {:?} (PID {})",
                     process.name(), pid.as_u32());

            if process.kill_with(Signal::Kill).unwrap_or(false) {
                // success
            } else {
                eprintln!("Couldn’t kill PID {}", pid);
            }
        }
    }
}










