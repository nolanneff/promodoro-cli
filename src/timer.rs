use crate::sound_manager;
use crate::promo_settings::ConfigManager;
use chrono::{DateTime, Local};
use console::{Term, style};
use humantime::parse_duration;
use indicatif::{ProgressBar, ProgressStyle};
use std::sync::mpsc::Receiver;
use std::time::Instant;
use crate::sound_manager::{SoundManager, LONG_BREAK_SOUND, SHORT_BREAK_SOUND, WORK_SOUND};
use crate::timer::TimerState::LongBreak;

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
                ProgressStyle::with_template("{msg} {bar:40.green/blue} [{eta}]")
                    .unwrap()
                    .progress_chars("██░")
            }
            _ => ProgressStyle::with_template("{msg} {bar:40.blue} [{eta}]")
                .unwrap()
                .progress_chars("██░"),
        }
    }

    pub fn exit(&self) {
        hide_cursor();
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
        show_cursor();
        std::process::exit(0);
    }
    pub fn style_state(&self, string: &str) -> String {
        match self.current_state {
            TimerState::Work => format!("{}", style(string).green().bold()),
            TimerState::LongBreak | TimerState::ShortBreak => format!("{}", style(string).blue().bold()),
        }
    }


    pub fn run_promodoro(&mut self, config_manager: &ConfigManager, rx: Receiver<()>, sound_manager: &SoundManager) {
        use TimerState::*;

        let target = config_manager.settings.cycles_per_long_break;
        self.cycles = 0;
        self.total_cycles = 0;
        self.work_cycles = 0;
        self.long_break_cycles = 0;
        self.short_break_cycles = 0;
        // Terminal Handling
        hide_cursor();

        loop {
            // Setup
            let (duration_str, message) = match self.current_state {
                Work => (config_manager.settings.durations.work_time.clone(), "Work"),
                ShortBreak => (config_manager.settings.durations.short_break_time.clone(), "Short Break"),
                LongBreak => (config_manager.settings.durations.long_break_time.clone(), "Long Break"),
            };
            let total_seconds = parse_duration(&duration_str).unwrap().as_secs();
            let total_milliseconds = total_seconds * 1000;
            println!("{} {} {} {}", self.style_state("Starting"), self.style_state(&message),self.style_state("for"), self.style_state(&duration_str));
            std::thread::sleep(std::time::Duration::from_millis(1500));
            clear_terminal(1);
            // Style the state message
            let styled_message = self.style_state(&message);

            let start_time = Instant::now();
            let progress_style = Self::get_progressbar_style(self.current_state);
            let progress_bar = ProgressBar::new(total_milliseconds)
                .with_style(progress_style)
                .with_message(styled_message);

            let play_sound = match self.current_state {
                Work => WORK_SOUND,
                ShortBreak => SHORT_BREAK_SOUND,
                LongBreak => LONG_BREAK_SOUND,
            };

            sound_manager.play_sound(play_sound);

            // Run timer loop unless ctrl-c is clicked
            while start_time.elapsed().as_secs() * 8 < total_seconds {
                if rx.try_recv().is_ok() {
                    sound_manager.stop_all();
                    progress_bar.finish_and_clear();
                    show_cursor();
                    self.exit();
                    return;
                }
                let elapsed = start_time.elapsed().as_millis() * 8;
                progress_bar.set_position(elapsed as u64);

                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            let final_message = self.style_state(&format!("{} ✓", message));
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
                        "{} {} {}",
                        style(&config_manager.settings.durations.work_time).green(), style("Work cycle completed").green(),
                        style(formatted_time()).green()
                    );
                    if self.cycles >= target {
                        self.current_state = LongBreak;
                        self.total_cycles += 1;
                        self.cycles = 0; // Reset for the next long break cycle
                    } else {
                        self.total_cycles += 1;
                        self.current_state = ShortBreak;
                    }
                }
                ShortBreak => {
                    self.short_break_cycles += 1;
                    self.current_state = Work;
                }
                LongBreak => {
                    self.long_break_cycles += 1;
                    self.current_state = Work;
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
pub fn hide_cursor() {
    let term = Term::stdout();
    term.hide_cursor().unwrap();
}
pub fn show_cursor() {
    let term = Term::stdout();
    term.show_cursor().unwrap();
}

// Helper function to get time in a human-readable format
pub fn formatted_time() -> String {
    let local_time: DateTime<Local> = Local::now();
    let formatted_time = format!("@{}",local_time.format("%I:%M %p").to_string());
    // strip the prefix if it contains a 0 so the time will display 4:45 PM instead of 04:45 PM
    if let Some(stripped) = formatted_time.strip_prefix('0') {
        stripped.to_string()
    } else {
        formatted_time
    }
}
