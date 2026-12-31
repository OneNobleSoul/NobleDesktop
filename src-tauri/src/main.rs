#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod boards;
mod cli;
mod commands;
mod dock;
mod downloads;
mod error;
mod files;
mod hotkeys;
mod island;
mod log;
mod media;
mod messages;
mod mute;
mod quick;
mod restore;
mod services;
mod state;
mod sync;
mod tray;
mod watchdog;
mod web;
mod windows;
mod worker;

use cli::Request;

fn main() {
    // The copy with administrator rights writes the hosts file and does nothing else.
    if let Some(code) = noble_win::elevated::run_child(std::env::args_os().skip(1)) {
        std::process::exit(code);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(match cli::parse(&args) {
        Ok(Request::Help) => print(cli::HELP),
        Ok(Request::Version) => print(concat!("NobleDesktop ", env!("CARGO_PKG_VERSION"))),
        // Elsewhere the second process hands this over like all the other requests.
        Ok(Request::Quit) if cfg!(windows) => i32::from(!app::end_running()),
        Ok(Request::Restore) => restore::run_headless(app::data_dir()),
        Ok(Request::Watch(pid)) => watchdog::run(pid, &app::data_dir()),
        Ok(request) => match app::run(request) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("NobleDesktop could not start: {error}");
                1
            }
        },
        Err(error) => {
            eprintln!("{error}\n\n{}", cli::HELP);
            2
        }
    });
}

fn print(text: &str) -> i32 {
    println!("{text}");
    0
}
