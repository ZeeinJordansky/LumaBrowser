#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod importer;
mod instance;
mod instance;
mod model;
mod startup;
mod updater;
mod utils;
mod window_icon;

fn main() {
    app::run();
}
