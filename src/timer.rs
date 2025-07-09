use crate::promo_settings::ConfigManager;
use chrono::{DateTime, Local};
use console::{Term, style};
use humantime::parse_duration;
use indicatif::{ProgressBar, ProgressStyle};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use crate::sound_manager::{SoundManager, LONG_BREAK_SOUND, SHORT_BREAK_SOUND, WORK_SOUND};
use crate::timer::TimerState::{LongBreak, ShortBreak, Work};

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
    fn get_progressbar_style(state: TimerState) -> ProgressStyle {
        // Progress bar style
        match state {
            TimerState::Work => {
                ProgressStyle::with_template("{prefix} {bar:40.green/blue} {msg}")
                    .unwrap()
                    .progress_chars("██░")
            }
            _ => ProgressStyle::with_template("{prefix} {bar:40.blue} {msg}")
                .unwrap()
                .progress_chars("██░"),
        }
    }

    fn get_progress_spinner_style(state: Option<&TimerState>) -> ProgressStyle {
        match state {
            Some(TimerState::Work) => {ProgressStyle::with_template("{msg} {spinner:.green}")
                .unwrap()
                .tick_chars("⣾⣽⣻⢿⡿⣟⣯⣷")},
            _ => {ProgressStyle::with_template("{msg} {spinner:.blue}")
                .unwrap()
                .tick_chars("⣾⣽⣻⢿⡿⣟⣯⣷")},
        }
    }
    fn print_cycles(&self) {
        println!("{}", style("\n|---- Cycle Count ----|").green().bold());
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
        println!("{}", style("|---------------------|\n").green().bold());
    }
    pub fn exit(&self) {
        hide_cursor();
        self.print_cycles();
        println!("{}", style("Exiting...").red().blink_fast());
        std::thread::sleep(std::time::Duration::from_millis(1500));
        clear_terminal(1);
        show_cursor();
        std::process::exit(0);
    }
     fn style_state(&self, string: &str) -> String {
        match self.current_state {
            TimerState::Work => format!("{}", style(string).green().bold()),
            TimerState::LongBreak | TimerState::ShortBreak => format!("{}", style(string).blue().bold()),
        }
    }
    fn play_state_sound(&self, sound_manager: &SoundManager, config_manager: &ConfigManager) {
        if config_manager.settings.notifications == true {
            // Play sound based off state if notifications enabled
            let play_sound = match self.current_state {
                Work => WORK_SOUND,
                ShortBreak => SHORT_BREAK_SOUND,
                LongBreak => LONG_BREAK_SOUND,
            };

            sound_manager.play_sound(play_sound);
        } else { return }
    }

    fn run_promodoro_init_message(&self) {
        // Timer logic
        let progress_style = Self::get_progress_spinner_style(None);
        let spinner_message = format!("{}",style("Starting Timer").blue().bold());
        let progress_spinner = ProgressBar::new_spinner().with_message(spinner_message).with_style(progress_style);
        let tick_rate = Duration::from_millis(80);
        progress_spinner.enable_steady_tick(tick_rate);
        std::thread::sleep(Duration::from_millis(900));



        progress_spinner.finish_and_clear();
        println!("\nPress {} to quit.\n", style("Ctrl-C").red().bold());
    }

    pub fn run_promodoro(&mut self, config_manager: &ConfigManager, rx: Receiver<()>, sound_manager: &SoundManager) {
        use TimerState::*;
        // Terminal Handling
        hide_cursor();
        self.run_promodoro_init_message();

        let target = config_manager.settings.cycles_per_long_break;
        self.cycles = 0;
        self.total_cycles = 0;
        self.work_cycles = 0;
        self.long_break_cycles = 0;
        self.short_break_cycles = 0;

        loop {
            // Setup
            let (duration_str, message) = match self.current_state {
                Work => (config_manager.settings.durations.work_time.clone(), "Work"),
                ShortBreak => (config_manager.settings.durations.short_break_time.clone(), "Short Break"),
                LongBreak => (config_manager.settings.durations.long_break_time.clone(), "Long Break"),
            };
            let total_duration = parse_duration(&duration_str).unwrap();
            let total_milliseconds = total_duration.as_millis() as u64;


            self.play_state_sound(sound_manager, config_manager);
            
            // Create a spinner (THis could be abstracted to have less duplicated code...)
            let progress_style = Self::get_progress_spinner_style(Option::from(&self.current_state));
            let spinner_message = format!("{} {} {} {}", self.style_state("Starting"), self.style_state(&message),self.style_state("for"), self.style_state(&duration_str));
            let progress_spinner = ProgressBar::new_spinner().with_message(spinner_message).with_style(progress_style);
            let tick_rate = Duration::from_millis(80);
            // Run the spinner
            progress_spinner.enable_steady_tick(tick_rate);

            std::thread::sleep(Duration::from_millis(1500));
            // drop the spinner
            progress_spinner.finish_and_clear();
            // Style the state message using helper function
            let styled_message = self.style_state(&message);
            
            // Create the progress bar
            let progress_style = Self::get_progressbar_style(self.current_state);
            let progress_bar = ProgressBar::new(total_milliseconds)
                .with_style(progress_style)
                .with_prefix(styled_message);



            let start_time = Instant::now();
            // Run timer loop unless ctrl-c is clicked
            while start_time.elapsed() * 200 < total_duration {
                let elapsed = start_time.elapsed() * 200;
                if rx.try_recv().is_ok() {
                    sound_manager.stop_all();
                    progress_bar.finish_and_clear();
                    show_cursor();
                    self.exit();
                    return;
                }

                // Custom ETA String
                let remaining_duration = total_duration.checked_sub(elapsed).unwrap_or(Duration::ZERO);
                let custom_eta_string = self.style_state(&format!("{}", formatted_eta(remaining_duration)));

                progress_bar.set_position(elapsed.as_millis() as u64);
                progress_bar.set_message(custom_eta_string);

                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            // Finish the progress bar and apply styling for state
            let final_message = self.style_state("✓");
            progress_bar.set_message(final_message);
            std::thread::sleep(std::time::Duration::from_secs(1));
            progress_bar.finish_and_clear();

            let formatted_time_string = formatted_time();

            // State logic
            match self.current_state {
                Work => {
                    self.total_cycles += 1;
                    self.cycles += 1;
                    self.work_cycles += 1;
                    println!(
                        "{} {}       {}",
                        style(&config_manager.settings.durations.work_time).green(), style("Work cycle completed").green(),
                        style(formatted_time_string).green()
                    );
                    if self.cycles >= target {
                        self.current_state = LongBreak;
                        self.total_cycles += 1;
                        self.cycles = 0;
                    } else {
                        self.total_cycles += 1;
                        self.current_state = ShortBreak;
                    }
                }
                ShortBreak => {
                    self.short_break_cycles += 1;
                    println!(
                        "{} {} {}",
                        style(&config_manager.settings.durations.short_break_time).blue(), style("Short-break cycle completed").blue(),
                        style(formatted_time_string).blue()
                    );
                    self.current_state = Work;
                }
                LongBreak => {
                    self.long_break_cycles += 1;
                    println!(
                        "{} {} {}",
                        style(&config_manager.settings.durations.long_break_time).blue(), style("Long-break cycle completed").blue(),
                        style(formatted_time_string).blue()
                    );
                    self.current_state = Work;
                }
            }
        }
    }
}

// Helpers to have less boilerplate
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
    let formatted_time = local_time.format("%I:%M %p").to_string();
    // strip the prefix if it contains a 0 so the time will display 4:45 PM instead of 04:45 PM
    if let Some(stripped) = formatted_time.strip_prefix('0') {
        format!("@{}",stripped.to_string())
    } else {
        format!("@{}",formatted_time)
    }
}

pub fn formatted_eta(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    format!("{}m {}s", minutes, seconds)
}
