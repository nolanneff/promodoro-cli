
use std::env;
use std::path::PathBuf;
use once_cell::sync::Lazy; // Import Lazy here

pub static EXECUTABLE_DIR: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = env::current_exe()
        .expect("Failed to get current executable path");
    path.pop(); // Remove the executable filename
    path
});

pub static CONFIG_DIR: Lazy<PathBuf> = Lazy::new(|| {
    EXECUTABLE_DIR.join("promodoro_config")
});

// TODO should refactor to use this func instead of doing the work myself
pub fn _ensure_config_dir_exists() -> Result<(), std::io::Error> {
    std::fs::create_dir_all(&*CONFIG_DIR)?;
    Ok(())
}

pub static CONFIG_FILE_PATH: Lazy<PathBuf> = Lazy::new(|| {
    CONFIG_DIR.join("config.toml")
});