#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod beside;
mod blocker;
mod boards;
mod calendar;
mod cli;
mod commands;
mod companion;
mod crashes;
mod discreet;
mod dock;
mod downloads;
mod error;
mod files;
mod games;
mod gone;
mod guests;
mod hotkeys;
mod island;
mod log;
mod media;
mod messages;
mod mute;
mod pick;
mod quick;
mod restore;
mod rewards;
mod screenshot;
mod screentext;
mod services;
mod state;
mod sync;
mod tray;
mod update;
mod userfile;
mod watchdog;
mod web;
mod windows;
mod worker;
mod workspaces;

use cli::Request;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(match cli::parse(&args) {
        Ok(Request::Help) => print(cli::HELP),
        Ok(Request::Version) => print(concat!("NobleDesktop ", env!("CARGO_PKG_VERSION"))),
        // Elsewhere the second process hands this over like all the other requests.
        Ok(Request::Quit) if cfg!(windows) => i32::from(!app::end_running()),
        Ok(Request::Restore { keep_settings }) => restore::run_headless(app::data_dir(), keep_settings),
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
