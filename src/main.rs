#![deny(clippy::unwrap_used, clippy::expect_used)]

mod actions;
mod app;
mod controllers;
mod language;
mod models;
mod services;
mod views;

use services::{logs, single_app};

fn main() {
    let _log_guard = logs::start();
    let (events, received) = async_channel::unbounded();
    if single_app::show_running_app() {
        return;
    }
    single_app::listen(events.clone());
    let hidden = std::env::args().any(|arg| arg == "--hidden");
    app::run(events, received, hidden);
}
