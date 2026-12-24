#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod importer;
mod instance;
mod memory;
mod model;
mod startup;
mod updater;
mod utils;
mod window_icon;

fn main() {
    if std::env::args_os().any(|arg| arg == "--restart-delay") {
        std::thread::sleep(std::time::Duration::from_millis(1200));
    }
    app::run();
}
