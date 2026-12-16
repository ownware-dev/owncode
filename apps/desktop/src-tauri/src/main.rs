#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = owncode_desktop_lib::run() {
        eprintln!("failed to start OwnCode: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
