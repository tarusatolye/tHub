#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|a| a == "--probe") {
        tarus_hub::probe_cli();
        return;
    }
    tarus_hub::run();
}
