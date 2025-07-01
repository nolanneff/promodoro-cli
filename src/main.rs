pub mod input;
pub mod promo_settings;
use humantime::parse_duration;
use input::init_commands;
use promo_settings::ConfigManager;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::os;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process;
use std::process::CommandEnvs;
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;
use thiserror::Error;
use toml;
use widestring::{U16CStr, U16CString, u16cstr};
use windows_sys60::Win32::Storage::FileSystem::CreateFileW;
use windows_sys60::Win32::System::Console::GetStdHandle;
use windows_sys60::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys60::Win32::System::Threading::DETACHED_PROCESS;
use windows_sys60::Win32::System::Threading::GetCurrentProcessId;
use windows_sys60::Win32::{
    Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
    Security::SECURITY_ATTRIBUTES, // just for the null-pointer cast};
    Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
    System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, FlushConsoleInputBuffer, FreeConsole,
        GetConsoleProcessList, INPUT_RECORD, KEY_EVENT, KEY_EVENT_RECORD, STD_ERROR_HANDLE,
        STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle, WriteConsoleInputW,
    },
    UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN},
};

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
    if commands.get_flag("timerchild") {
        let ownerpid = commands
            .get_one::<String>("ownerpid")
            .unwrap()
            .parse()
            .unwrap();
        let timer_handler = timer_start(&config_manager, ownerpid);
        timer_handler.join().unwrap();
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
            timer_spawn().expect("Failed to run timer_spawn()");
            // let owner = pick_console_owner().expect("Failed getting parent pid");
            // let _ = timer_start(&config_manager, owner);
            // println!("Timer started in bg")
        }
        _ => {}
    }
    //timer_handle;
    Ok(())
}

fn timer_spawn() -> std::io::Result<()> {
    let owner_pid = pick_console_owner().unwrap();
    println!("Console PID: {owner_pid}");
    std::process::Command::new(std::env::current_exe().expect("Failed to start exe"))
        .args(["--timerchild", "--ownerpid", &owner_pid.to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .expect("failed to spawn child");
    Ok(())
}

fn timer_start(config_manager: &ConfigManager, ownerpid: u32) -> JoinHandle<()> {
    let work_time = &config_manager.settings.durations.work_time;
    let minutes = parse_duration(work_time).unwrap();
    // unsafe { press_key(VK_ESCAPE, 0x01).expect("Error inserting esc key");
        
    std::thread::spawn(move || {
        unsafe {
            windows_sys60::Win32::System::Console::FreeConsole();
        }
        std::thread::sleep(minutes);
        unsafe {
            if windows_sys60::Win32::System::Console::AttachConsole(ownerpid) == 0 {
                windows_sys60::Win32::System::Console::AllocConsole();
            };
        }    if let Err(e) = reopen_conin() {
        eprint!("reopen_conin failed: {e}")
    }
    if let Err(e) = reopen_conout() {
        eprint!("reopen_conout failed: {e}");
    }
        unsafe {press_key(VK_ESCAPE, SC_ESC).expect("failed to insert esc key");}
        println!("\nTimer finished!");
        
    })
// press_key(VK_RETURN, 0x1C).expect("Error inserting enter key");
//         //FreeConsole()
//         };
            
//     thread::sleep(minutes);
//     unsafe { AttachConsole(ownerpid) };
// unsafe { press_key(VK_ESCAPE, 0x01).expect("Error inserting esc key");}
//         print!("Timer finished!");
//         std::process::exit(0);
}

pub fn test_attatchment_console() {
    let console = ATTACH_PARENT_PROCESS;
    unsafe { FreeConsole() };
    println!("should not work");
    unsafe { AttachConsole(console) };
    if let Err(e) = reopen_conout() {
        eprint!("Error attatching {e}");
        return;
    }
    println!("Should work")
}
const CONOUT: &widestring::U16CStr = u16cstr!("CONOUT$");

pub fn reopen_conout() -> io::Result<()> {
    let h: HANDLE = unsafe {
        CreateFileW(
            CONOUT.as_ptr(),                             // lpFileName
            GENERIC_READ | GENERIC_WRITE,                // dwDesiredAccess
            FILE_SHARE_READ | FILE_SHARE_WRITE,          // dwShareMode
            std::ptr::null_mut::<SECURITY_ATTRIBUTES>(), // lpSecurityAttributes
            OPEN_EXISTING,                               // dwCreationDisposition
            0,                                           // dwFlagsAndAttributes
            0 as HANDLE,                                 // hTemplateFile
        )
    };

    if h == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }

    // Re-wire Rust’s stdout/stderr to the newly opened screen buffer
    unsafe {
        SetStdHandle(STD_OUTPUT_HANDLE, h);
        SetStdHandle(STD_ERROR_HANDLE, h);
    }
    Ok(())
}
const CONIN: &widestring::U16CStr = u16cstr!("CONIN$");

/// Re-opens CONIN$ and makes `std::io::stdin()` work again.
/// Call this **after** `AttachConsole` / `AllocConsole`.
pub fn reopen_conin() -> std::io::Result<()> {
    let h: HANDLE = unsafe {
        CreateFileW(
            CONIN.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
            OPEN_EXISTING,
            0,
            0 as HANDLE,
        )
    };

    if h == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }

    // Tell the CRT / Rust runtime to use the new input handle
    unsafe { SetStdHandle(STD_INPUT_HANDLE, h) };
    Ok(())
}

/// Pushes an <Enter> key (down + up) into the console input buffer.
/// Use when you want the shell to redraw its prompt *now*.
pub fn press_enter() -> std::io::Result<()> {
    let mut written = 0;
    let recs = [
        INPUT_RECORD {
            EventType: (KEY_EVENT as u16),
            Event: unsafe {
                std::mem::transmute(KEY_EVENT_RECORD {
                    bKeyDown: 1,
                    wRepeatCount: 1,
                    wVirtualKeyCode: VK_ESCAPE as u16,
                    wVirtualScanCode: SC_ESC,
                    uChar: windows_sys60::Win32::System::Console::KEY_EVENT_RECORD_0 {
                        UnicodeChar: 0x000D,
                    },
                    dwControlKeyState: 0,
                })
            },
        },
        INPUT_RECORD {
            EventType: (KEY_EVENT as u16),
            Event: unsafe {
                std::mem::transmute(KEY_EVENT_RECORD {
                    bKeyDown: 0,
                    wRepeatCount: 1,
                    wVirtualKeyCode: VK_ESCAPE as u16,
                    wVirtualScanCode: SC_ESC,
                    uChar: windows_sys60::Win32::System::Console::KEY_EVENT_RECORD_0 {
                        UnicodeChar: 0x000D,
                    },
                    dwControlKeyState: 0,
                })
            },
        },
    ];

    // STD_INPUT_HANDLE is already fixed by `reopen_conin`.
    let h_in = unsafe { windows_sys60::Win32::System::Console::GetStdHandle(STD_INPUT_HANDLE) };
    if h_in == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }

    let ok = unsafe { WriteConsoleInputW(h_in, recs.as_ptr(), recs.len() as u32, &mut written) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn pick_console_owner() -> Option<u32> {
    let mut buf = [0u32; 16];
    let n = unsafe { GetConsoleProcessList(buf.as_mut_ptr(), buf.len() as u32) }; // :contentReference[oaicite:4]{index=4}
    if n == 0 {
        return None;
    }
    let me = unsafe { GetCurrentProcessId() };
    buf[..n as usize].iter().copied().find(|&pid| pid != me)
}
const SC_ESC: u16 = 0x01;
const SC_ENTER: u16 = 0x1C;

/// Inject a single key (DOWN + UP) into the current console’s input buffer.
unsafe fn press_key(vk: u16, scan: u16) -> std::io::Result<()> {
    let h_in = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    if h_in == windows_sys60::Win32::Foundation::INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }

    let make = INPUT_RECORD {
        EventType: KEY_EVENT as u16,
        Event: unsafe {
            std::mem::transmute(KEY_EVENT_RECORD {
                bKeyDown: 1,
                wRepeatCount: 1,
                wVirtualKeyCode: vk,
                wVirtualScanCode: scan,
                uChar: windows_sys60::Win32::System::Console::KEY_EVENT_RECORD_0 {
                    UnicodeChar: 0x000D,
                }, // no visible char
                dwControlKeyState: 0,
            })
        },
    };
    let break_ = INPUT_RECORD {
        EventType: KEY_EVENT as u16,
        Event: unsafe {
            std::mem::transmute(KEY_EVENT_RECORD {
                bKeyDown: 0, // key-up
                wRepeatCount: 1,
                wVirtualKeyCode: vk,
                wVirtualScanCode: scan,
                uChar: windows_sys60::Win32::System::Console::KEY_EVENT_RECORD_0 {
                    UnicodeChar: 0x000D,
                },
                dwControlKeyState: 0,
            })
        },
    };

    let mut written = 0;
    let records = [make, break_];
    let ok =
        unsafe { WriteConsoleInputW(h_in, records.as_ptr(), records.len() as u32, &mut written) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
