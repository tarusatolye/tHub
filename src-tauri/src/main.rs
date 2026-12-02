#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(target_os = "windows", target_env = "gnu"))]
mod webview2_shim;

fn main() {
    if std::env::args().any(|a| a == "--probe") {
        tarus_hub::probe_cli();
        #[cfg(all(target_os = "windows", target_env = "gnu"))]
        match webview2_shim::verify_loader_version() {
            Ok(ver) => println!("WebView2 Runtime (embedded loader): {}", ver),
            Err(err) => {
                eprintln!("{}", err);
                std::process::exit(1);
            }
        }
        return;
    }
    tarus_hub::run();
}
