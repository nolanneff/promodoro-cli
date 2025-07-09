use crate::timer::clear_terminal;
use config::Config;
use console::style;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::Path;
use toml;

#[derive(Serialize, Deserialize, Debug)]
pub struct ConfigManager {
    pub settings: Settings,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Settings {
    pub durations: Durations,
    pub cycles_per_long_break: i32,
    pub notifications: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Durations {
    pub work_time: String,
    pub short_break_time: String,
    pub long_break_time: String,
}

impl Default for Durations {
    fn default() -> Self {
        Self {
            work_time: "25m".into(),
            short_break_time: "5m".into(),
            long_break_time: "15m".into(),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            durations: Durations::default(),
            cycles_per_long_break: 4,
            notifications: true,
        }
    }
}
impl fmt::Display for Settings {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let title = style("|------- SETTINGS -------|").blue().bold();
        let heading_time = style("|--------- Time ---------|").blue().bold();
        let work_time = style(" Work:").blue().bold();
        let short_break_time = style(" Short Break:").blue().bold();
        let long_break_time = style(" Long Break:").blue().bold();

        let times = format!(
            "{work_time} {}\n{short_break_time} {}\n{long_break_time} {}",
            style(self.durations.work_time.clone()).white().bold(),
            style(self.durations.short_break_time.clone())
                .white()
                .bold(),
            style(self.durations.long_break_time.clone()).white().bold()
        );
        let other_heading = style("|-------- Other ---------|").blue().bold();
        let other_notifications = style(" Notifications:").blue().bold();
        let other_cycles_per_long_break = style(" Cycles per Long Break:").blue().bold();
        let other = format!(
            "{other_notifications} {}\n{other_cycles_per_long_break} {}",
            style(self.notifications).white().bold(),
            style(self.cycles_per_long_break).white().bold(),
        );
        write!(
            f,
            "{}\n\n{}\n{}\n\n{}\n{}\n",
            title, heading_time, times, other_heading, other
        )
    }
}

const CONFIG_FILE_PATH: &str = "./config/config.toml";
const CONFIG_DIR: &str = "./config";

impl ConfigManager {
    pub fn new_configmanager() -> ConfigManager {
        ConfigManager {
            settings: Self::init_settings().unwrap(),
        }
    }

    pub fn init_settings() -> Result<Settings, config::ConfigError> {
        if let Err(e) = build_config_path(Path::new(CONFIG_DIR)) {
            eprint!("Error building settings dir: {e}")
        }
        if let Err(e) = build_config_file(Path::new(CONFIG_FILE_PATH)) {
            eprint!("Error building settings file {e}")
        }
        let cfg = init_default_settings()?;
        Ok(cfg)
    }
    pub fn print_settings(&self) {
        println!("\n{}", self.settings)
    }
    pub fn save_settings(&self) {
        let config_file = Path::new(CONFIG_FILE_PATH);
        build_config().unwrap();
        let toml_str = toml::to_string_pretty(&self.settings).expect("Failed to save settings!");
        fs::write(config_file, toml_str).unwrap();
    }

    pub fn change_settings_worktime(&mut self, new_value: &String) {
        let owned_value = new_value.to_string();
        let new_time = owned_value + "m";
        self.settings.durations.work_time = new_time.clone();
        self.reprint_settings();
        println!(
            "{} {}",
            style("Changed work time settings to").blue().bold(),
            style(new_time).blue().bold()
        );
        self.save_settings();
    }

    pub fn change_settings_short_break(&mut self, new_value: &String) {
        let owned_value = new_value.to_string();
        let new_time = owned_value + "m";
        self.settings.durations.short_break_time = new_time.clone();
        self.reprint_settings();
        println!(
            "{} {}",
            style("Changed short break time to").blue().bold(),
            style(new_time).blue().bold()
        );
        self.save_settings()
    }
    fn reprint_settings(&self) {
        clear_terminal(12);
        println!("{}", self.settings);
    }

    pub fn change_settings_long_break(&mut self, new_value: &String) {
        let owned_value = new_value.to_string();
        let new_time = owned_value + "m";
        self.settings.durations.long_break_time = new_time.clone();
        self.reprint_settings();
        println!(
            "{} {}",
            style("Changed long break time to").blue().bold(),
            style(new_time).blue().bold()
        );
        self.save_settings()
    }

    pub fn change_settings_notifications(&mut self, new_value: bool) {
        self.settings.notifications = new_value;
        let value_string: String = if new_value {
            String::from("Enabled")
        } else {
            String::from("Disabled")
        };
        self.reprint_settings();
        println!(
            "{} {}",
            style("Notifications").blue().bold(),
            style(value_string).blue().bold()
        );
        self.save_settings();
    }
    pub fn change_settings_cycles(&mut self, new_value: i32) {
        self.settings.cycles_per_long_break = new_value;
        self.reprint_settings();
        println!(
            "{} {}",
            style("Cycles per Long-break set to").blue().bold(),
            style(new_value.to_string()).blue().bold()
        );
        self.save_settings();
    }
}

fn build_config_path(path: &Path) -> std::io::Result<()> {
    if path.exists() {
        //println!("file dir found!")
    } else {
        //println!("created config dir!");
        fs::create_dir(path)?;
    }

    Ok(())
}

fn build_config_file(path: &Path) -> Result<(), std::io::Error> {
    if path.exists() {
        //println!("File exists!")
    } else {
        let template = Settings::default();
        let toml_str = toml::to_string_pretty(&template).expect("Failed to write with toml");
        fs::write(path, toml_str)?;
        println!("file not found created new file")
    }
    Ok(())
}

fn build_config() -> std::io::Result<()> {
    let config_path = Path::new(CONFIG_DIR);
    let config_file = Path::new(CONFIG_FILE_PATH);
    build_config_path(config_path)?;
    build_config_file(config_file)?;
    Ok(())
}

fn init_default_settings() -> Result<Settings, config::ConfigError> {
    let config_file = Path::new(CONFIG_FILE_PATH);
    //println!("loading config file from {}", config_file.display());

    let settings_builder = Config::builder()
        .add_source(config::File::from(config_file).required(true))
        .build()?
        .try_deserialize::<Settings>()?;

    Ok(settings_builder)
}
