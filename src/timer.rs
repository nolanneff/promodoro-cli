use crate::promo_settings::ConfigManager;
use chrono::{DateTime, Local};
use console::{Term, style};
use humantime::parse_duration;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::Instant;
use winrt_toast::{Toast, ToastManager, register};

pub struct TimerManager {
    total_cycles: i32,
    work_cycles: i32,
    short_break_cycles: i32,
    long_break_cycles: i32,
    cycles: i32,
    current_state: TimerState,
}
#[derive(Clone, Copy)]
pub enum TimerState {
    Work,
    ShortBreak,
    LongBreak,
}
const APP_ID: &str = "ThePipeFixerSoft.Promodoro";
const APP_NAME: &str = "Promodoro-cli";
const ICON_PATH: &str = r"C:\Dev\projects\rust-learning\promodoro-cli\icons\promodoro.ico";
impl TimerManager {
    pub fn new() -> TimerManager {
        TimerManager {
            total_cycles: 0,
            cycles: 0,
            work_cycles: 0,
            short_break_cycles: 0,
            long_break_cycles: 0,
            current_state: TimerState::Work,
        }
    }
    pub fn get_progressbar_style(state: TimerState) -> ProgressStyle {
        // Progress bar style
        match state {
            TimerState::Work => {
                ProgressStyle::with_template("{msg} {bar:40.cyan/blue} [{eta_precise}]")
                    .unwrap()
                    .progress_chars("██░")
            }
            _ => ProgressStyle::with_template("{msg} {bar:40.blue} [{eta_precise}]")
                .unwrap()
                .progress_chars("██░"),
        }
    }

    fn show_toast_finished(&self, state: TimerState) {
        register(APP_ID, APP_NAME, Option::from(Path::new(ICON_PATH)))
            .expect("Could not get icon path");
        let mut toast = Toast::new();
        let manager = ToastManager::new(APP_NAME);
        let title = "Promodoro Timer".to_string();

        let state_message = match state {
            TimerState::Work => "Work",
            TimerState::ShortBreak => "ShortBreak",
            TimerState::LongBreak => "LongBreak",
        };

        let body_text = format!("{} Timer Finished", state_message);

        toast.text1("Promodoro Timer").text2(body_text);

        manager
            .show_with_callbacks(
                &toast,
                None,
                None,
                Some(Box::new(move |e| {
                    // This will be called if Windows fails to show the toast.
                    eprintln!("Failed to show toast: {:?}", e);
                })),
            )
            .expect("Failed to show toast");
    }
    pub fn exit(&self) {
        let term = Term::stdout();
        println!("{}", style("|---- Cycle Count ----|").green().bold());
        println!(
            "{} {}",
            style("    Total cycles:").green().bright().bold(),
            style(self.total_cycles).white()
        );
        println!("{}", style("|---------------------|").green().bold());
        println!(
            "{} {}",
            style(" Work cycles:").green().dim().bold(),
            style(self.work_cycles).white().dim()
        );
        println!(
            "{} {}",
            style(" Short break cycles:").green().dim(),
            style(self.short_break_cycles).white().dim()
        );
        println!(
            "{} {}",
            style(" Long break cycles:").green().dim(),
            style(self.long_break_cycles).white().dim()
        );
        println!("{}", style("|---------------------|").green().bold());
        println!("{}", style("Exiting...").red().blink_fast());
        std::thread::sleep(std::time::Duration::from_millis(2300));
        clear_terminal(1);
        std::process::exit(0);
    }

    pub fn run_promodoro(&mut self, config_manager: &ConfigManager, rx: Receiver<()>) {
        use TimerState::*;

        let target = config_manager.settings.cycles_per_long_break;
        self.cycles = 0;
        self.total_cycles = 0;
        self.work_cycles = 0;
        self.long_break_cycles = 0;
        self.short_break_cycles = 0;
        // Terminal Handling
        let term = Term::stdout();
        term.hide_cursor().unwrap();

        loop {
            // Setup
            let (duration_str, message) = match self.current_state {
                Work => (config_manager.settings.durations.work_time.clone(), "Work"),
                ShortBreak => (
                    config_manager.settings.durations.short_break_time.clone(),
                    "ShortBreak",
                ),
                LongBreak => (
                    config_manager.settings.durations.long_break_time.clone(),
                    "LongBreak",
                ),
            };
            let total_seconds = parse_duration(&duration_str).unwrap().as_secs();
            let total_milliseconds = total_seconds * 1000;
            println!("Starting {} for {}", message, duration_str);
            std::thread::sleep(std::time::Duration::from_millis(1500));
            clear_terminal(1);

            let start_time = Instant::now();
            let progress_style = Self::get_progressbar_style(self.current_state);
            let progress_bar = ProgressBar::new(total_milliseconds)
                .with_style(progress_style)
                .with_message(message);

            while start_time.elapsed().as_secs() < total_seconds {
                if rx.try_recv().is_ok() {
                    progress_bar.finish_and_clear();
                    term.show_cursor().unwrap();
                    self.exit();
                    return;
                }
                let elapsed = start_time.elapsed().as_millis() as u64;
                progress_bar.set_position(elapsed);

                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            let final_message = format!("{} ✓", message);
            progress_bar.set_message(final_message);
            std::thread::sleep(std::time::Duration::from_secs(1));
            progress_bar.finish_and_clear();

            // State logic
            match self.current_state {
                Work => {
                    self.total_cycles += 1;
                    self.cycles += 1; // Increment the cycles
                    self.work_cycles += 1;
                    println!(
                        "{} Work cycle completed @{}",
                        config_manager.settings.durations.work_time,
                        formatted_time()
                    );
                    self.show_toast_finished(TimerState::Work);
                    if self.cycles >= target {
                        self.current_state = LongBreak;
                        self.total_cycles += 1;
                        self.long_break_cycles += 1;
                        self.cycles = 0; // Reset for the next long break cycle
                    } else {
                        self.total_cycles += 1;
                        self.current_state = ShortBreak;
                        self.short_break_cycles += 1;
                    }
                }
                ShortBreak | LongBreak => {
                    self.current_state = Work; // After any break, go back to work
                }
            }
        }
    }
}

// Helper to have less boilerplate
pub fn clear_terminal(lines: usize) {
    let term = Term::stdout();
    term.clear_last_lines(lines).unwrap();
}

// Helper function to get time in a human-readable format
pub fn formatted_time() -> String {
    let local_time: DateTime<Local> = Local::now();
    let formatted_time = local_time.format("%I:%M %p").to_string();
    // strip the prefix if it contains a 0 so the time will display 4:45 PM instead of 04:45 PM
    if let Some(stripped) = formatted_time.strip_prefix('0') {
        stripped.to_string()
    } else {
        formatted_time
    }
}
