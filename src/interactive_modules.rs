use crate::promo_settings::ConfigManager;
use crate::timer::clear_terminal;
use console::style;
use dialoguer::theme::Theme;
use dialoguer::Select;
use std::fmt::Write;

struct MyTheme;

impl Theme for MyTheme {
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

    fn format_select_prompt(&self, f: &mut dyn Write, prompt: &str) -> std::fmt::Result {
        let bordercount = prompt.len();
        let border = String::from("|") + "-".repeat(bordercount).as_str() + "|";
        write!(
            f,
            " {}\n{}",
            style(prompt).blue().bold(),
            style(border).blue().bold(),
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
}

pub fn i_term_settings(config_manager: &mut ConfigManager) {
    loop {
        let items = &[
            "Work",
            "Short-break",
            "Long-break",
            "Notifications",
            "Cycles per Long-break",
        ];

        let selection_result = Select::with_theme(&MyTheme)
            .with_prompt("Please select the promo setting to change (Press Esc to exit)")
            .items(items)
            .default(0)
            .interact_opt(); // <-- Keep interact_opt() for Select


        let should_exit_main_loop: bool = match selection_result { // Match the Result<Option<usize>, Error> directly
            Ok(Some(index)) => {
                clear_terminal(1); // User made a selection
                match items[index] {
                    "Long-break" => change_time_settings(config_manager, "Long-break"),
                    "Short-break" => change_time_settings(config_manager, "Short-break"),
                    "Work" => change_time_settings(config_manager, "Work"),
                    "Notifications" => change_notify_settings(config_manager),
                    "Cycles per Long-break" => change_cycle_settings(config_manager),
                    _ => panic!("There was a problem getting the promo setting."),
                }
            },
            Ok(None) => { // User pressed Esc (or similar cancel)
                break; // Break the main loop, exiting the settings
            },
            Err(err) => { // An actual error occurred (not just a cancel)
                // This 'Err' here would be for other underlying IO errors from dialoguer,
                // not for Esc key presses, as Esc results in Ok(None).
                // We'll just print the error and break, as it's an unexpected issue.
                eprintln!("Error in main selection: {}", err);
                break;
            }
        };
        if should_exit_main_loop {
            return;
        }
    }
}


fn change_time_settings(config_manager: &mut ConfigManager, setting: &str) -> bool {
    // Get the current value based on the setting being changed
    let current_value_str = match setting {
        "Work" => &config_manager.settings.durations.work_time,
        "Short-break" => &config_manager.settings.durations.short_break_time,
        "Long-break" => &config_manager.settings.durations.long_break_time,
        _ => {
            // This should ideally not happen if calling code is correct
            eprintln!("Error: Attempted to change unknown time setting: {}", setting);
            return false;
        }
    };

    let prompt_text = format!("Please enter the desired {} time (Press Esc to go back)", setting);
    let items = &["5m", "10m", "15m", "25m", "30m", "60m", "90m"];

    // Determine the default index
    let default_index = items.iter()
        // Here's the fix: Directly compare the item with the stored value
        .position(|&item| item == current_value_str.as_str())
        .unwrap_or(2); // Default to "25m" (index 2) if current value not found
    loop {
        
        // 1. Interact and handle potential dialoguer errors
        let selected_option_result = Select::with_theme(&MyTheme)
            .with_prompt(&prompt_text)
            .items(items)
            .default(default_index)
            .interact_opt();


        // 2. Unpack the Result<Option<usize>, Error>
        let selected_index_opt = match selected_option_result {
            Ok(opt_idx) => opt_idx, // This is Option<usize>
            Err(err) => {
                eprintln!("Error during selection: {}", err);
                return true;
            }
        };

        // 3. Handle the Option<usize>
        let selected_index = match selected_index_opt {
            Some(idx) => idx, // User made a selection
            None => { // User pressed Esc (or otherwise cancelled)
                return false; // Return from the function, effectively going back
            }
        };

        // 4. Now that we have a valid index, proceed with processing
        let selected_item = items[selected_index];

        let time_value = match selected_item {
            "5m" => 5,
            "10m" => 10,
            "15m" => 15,
            "25m" => 25,
            "30m" => 30,
            "60m" => 60,
            "90m" => 90,
            _ => {
                // This case should ideally not be hit if `items` are hardcoded and correct
                println!("Unexpected selection: {}", selected_item);
                continue; // Loop and re-prompt if something unexpected happened
            }
        };

  
            match setting {
                "Work" => config_manager.change_settings_worktime(&time_value.to_string()),
                "Short-break" => config_manager.change_settings_short_break(&time_value.to_string()),
                "Long-break" => config_manager.change_settings_long_break(&time_value.to_string()),
                _ => println!("Error: Unrecognized setting '{}'", setting), // Fallback
            }
            return true; // Setting applied successfully, exit the loop
        
    } 
}
    


fn change_notify_settings(config_manager: &mut ConfigManager) -> bool {
    let items = &["Enable", "Disable"];
    // Determine the default index based on the current notification setting
    let default_index = if config_manager.settings.notifications == true { 0 } else { 1 }; // 0 for "Enable", 1 for "Disable"
    loop {
        let selection_result = Select::with_theme(&MyTheme)
            .with_prompt("Please select to enable or disable notifications (Press Esc to go back)")
            .items(items)
            .default(default_index)
            .interact_opt();
        match selection_result {
            Ok(Some(index)) => {
                match items[index] {
                "Enable" => config_manager.change_settings_notifications(true),
                "Disable" => config_manager.change_settings_notifications(false),
                _ => panic!(
                    "There was a problem getting the promo setting. Setting: {}",
                    items[index]
                ),
            }
                return true;
            },
            Ok(None) => { return false }
            Err(_) => {
                println!("There was a problem getting the promo setting.");
            }
        }
    }
}

fn change_cycle_settings(config_manager: &mut ConfigManager) -> bool {
    let items = &["2", "4", "6", "8", "10"];
    let prompt_text = "Please enter the desired number of cycles per long break (Press Esc to go back)";

    // Determine the default index based on the current cycle value
    let current_cycles_str = config_manager.settings.cycles_per_long_break.to_string(); // Convert i32 to String for comparison
    let default_index = items.iter()
        .position(|&item| item == current_cycles_str.as_str()) // Find the position of the current cycle in items
        .unwrap_or(1); // Default to "4" (index 1) if current value not found in `items`

    loop {
        let selected_option_result = Select::with_theme(&MyTheme)
            .with_prompt(prompt_text)
            .items(items)
            .default(default_index)
            .interact_opt();

        // Handle the Result<Option<usize>, Error>
        let selected_index_opt = match selected_option_result {
            Ok(opt_idx) => opt_idx, // This is Option<usize>
            Err(err) => {
                eprintln!("Error during cycle selection: {}", err);
                return false; // Error, don't exit main loop
            }
        };

        // Handle the Option<usize>
        let selected_index = match selected_index_opt {
            Some(idx) => {
                idx}, // User made a selection
            None => { // User pressed Esc (or otherwise cancelled)
                return false; // Don't exit main loop
            }
        };

        // Get the selected string and parse it
        let selected_item_str = items[selected_index];
        match selected_item_str.parse::<i32>() {
            Ok(cycles) => {
                config_manager.change_settings_cycles(cycles);
                break; // Successfully set, break the inner loop
            },
            Err(_) => {
                // This case should ideally not be hit if `items` contain valid numbers
                println!("Error parsing cycle value: {}", selected_item_str);
                continue; // Stay in loop, re-prompt
            }
        }
    }
    true // If we break the loop (meaning a setting was applied), return true
}
    


