#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(err) = floatkey::win32::run() {
        eprintln!("FloatKey error: {err}");
    }
}
