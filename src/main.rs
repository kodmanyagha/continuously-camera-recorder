mod app;
mod controllers;
mod models;
mod services;
mod views;

use services::single_app;

fn main() {
    let (events, received) = async_channel::unbounded();
    if single_app::show_running_app() {
        return;
    }
    single_app::listen(events.clone());
    let hidden = std::env::args().any(|arg| arg == "--hidden");
    app::run(events, received, hidden);
}
