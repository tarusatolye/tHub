#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(target_os = "windows", target_env = "gnu"))]
mod webview2_shim;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--uninstall") {
        let code = match args.get(pos + 1) {
            Some(id) => tarus_hub::uninstall_cli(id),
            None => 2,
        };
        std::process::exit(code);
    }
    if std::env::args().any(|a| a == "--updates") {
        tarus_hub::updates_cli();
        return;
    }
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
