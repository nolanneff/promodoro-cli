use crate::promo_settings::ConfigManager;
use crate::timer::clear_terminal;
use console::style;
use dialoguer::theme::Theme;
use dialoguer::{Input, Select};
use std::fmt::Write;

struct MyTheme;

impl Theme for MyTheme {
    fn format_select_prompt(&self, f: &mut dyn Write, prompt: &str) -> std::fmt::Result {
        let bordercount = prompt.len();
        let border = String::from("|") + "-".repeat(bordercount).as_str() + "|";
        write!(
            f,
            " {}\n{}",
            style(prompt).blue().bold(),
            style(border).blue().bold()
        )
    }
    fn format_select_prompt_item(
        &self,
        f: &mut dyn Write,
        text: &str,
        active: bool,
    ) -> std::fmt::Result {
        if active {
            write!(f, " {}", style(text).blue().bold())
        } else {
            write!(f, "{}", style(text).blue().dim())
        }
    }

    fn format_input_prompt(
        &self,
        f: &mut dyn Write,
        prompt: &str,
        default: Option<&str>,
    ) -> std::fmt::Result {
        let full_prompt = format!("{}: ", prompt);
        match default {
            Some(default) => write!(
                f,
                " {} [{}]",
                style(full_prompt).blue().bold(),
                style(default).blue().dim()
            ),
            None => write!(f, " {}", style(full_prompt).blue().bold()),
        }
    }
    fn format_input_prompt_selection(
        &self,
        f: &mut dyn Write,
        prompt: &str,
        sel: &str,
    ) -> std::fmt::Result {
        let full_prompt = format!("{}: ", prompt);
        write!(
            f,
            "{}{}",
            style(full_prompt).blue().bold(),
            (style(sel).blue().bold())
        )
    }
}

pub fn i_term_settings(config_manager: &mut ConfigManager) {
    let items = &[
        "Work",
        "Short-break",
        "Long-break",
        "Notifications",
        "Cycles per Long-break",
    ];
    let selection_result = Select::with_theme(&MyTheme)
        .with_prompt("Please select the promo setting to change")
        .items(items)
        .default(0)
        .interact();
    clear_terminal(1);

    match selection_result {
        Ok(index) => match items[index] {
            "Long-break" => change_time_settings(config_manager, "Long-break"),
            "Short-break" => change_time_settings(config_manager, "Short-break"),
            "Work" => change_time_settings(config_manager, "Work"),
            "Notifications" => change_notify_settings(config_manager),
            "Cycles per Long-break" => {
                change_time_settings(config_manager, "Cycles per Long-break")
            }
            _ => println!("There was a problem getting the promo setting."),
        },
        Err(_) => {
            println!("There was a problem getting the promo setting.");
        }
    }
}

fn change_time_settings(config_manager: &mut ConfigManager, setting: &str) {
    let prompt: String = if setting != "Cycles per Long-break" {
        format!("Please enter the desired {} time", setting)
    } else {
        "Please enter the desired cycles per long break".to_owned()
    };
    let time: i32 = Input::with_theme(&MyTheme)
        .with_prompt(prompt)
        .interact_text()
        .expect("Please enter a number!");
    clear_terminal(1);
    match setting {
        "Work" => config_manager.change_settings_worktime(&time.to_string()),
        "Short-break" => config_manager.change_settings_short_break(&time.to_string()),
        "Long-break" => config_manager.change_settings_long_break(&time.to_string()),
        "Cycles per Long-break" => config_manager.change_settings_cycles(time.clone()),
        _ => panic!(
            "There was a problem getting the promo setting. Setting: {}",
            setting
        ),
    }
}

fn change_notify_settings(config_manager: &mut ConfigManager) {
    let items = &["Enable", "Disable"];
    let selection_result = Select::with_theme(&MyTheme)
        .with_prompt("Please select to enable or disable notifications")
        .items(items)
        .interact();
    clear_terminal(1);
    match selection_result {
        Ok(index) => match items[index] {
            "Enable" => config_manager.change_settings_notifications(true),
            "Disable" => config_manager.change_settings_notifications(false),
            _ => panic!(
                "There was a problem getting the promo setting. Setting: {}",
                items[index]
            ),
        },
        Err(_) => {
            println!("There was a problem getting the promo setting.");
        }
    }
}
