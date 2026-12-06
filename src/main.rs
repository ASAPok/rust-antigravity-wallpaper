#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod asar;
mod config;
mod ui;
mod wallpaper;
mod wallpaper_engine;

use config::{Reporter, ScaleMode, WallpaperConfig};
use wallpaper::{collect_status, install_ffmpeg_auto, install_wallpaper, restore_original};

fn print_usage() {
    println!(
        "Antigravity Wallpaper v{}\n\
         \n\
         USAGE:\n\
           rust-antigravity-wallpaper                             Launch desktop GUI with live preview\n\
           rust-antigravity-wallpaper --set <FILE|WE_DIR> [OPTS]  Install media or Wallpaper Engine folder\n\
           rust-antigravity-wallpaper --install-deps              Auto-install FFmpeg via system package manager\n\
           rust-antigravity-wallpaper --restore [--asar PATH]     Restore original app.asar backup\n\
           rust-antigravity-wallpaper --status [--asar PATH]      Inspect app.asar, FFmpeg, and backups (JSON)\n\
           rust-antigravity-wallpaper --version                   Print version\n\
           rust-antigravity-wallpaper --help                      Print this help\n\
         \n\
         OPTIONS:\n\
           --dim <0..0.92 | 0..92>          Background dimming (default: 0.60)\n\
           --mode <stretch|contain|center>  Fit mode (default: stretch)\n\
           --asar <PATH>                    Override path to Antigravity app.asar\n\
           --no-restart                     Do not restart Antigravity after patching\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn apply_global_asar_flag(args: &[String]) {
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--asar" {
            if let Some(val) = args.get(i + 1) {
                // SAFETY: called once on the main thread before spawning worker threads.
                unsafe {
                    std::env::set_var("AGY_ASAR_OVERRIDE", val);
                }
            }
            break;
        }
        i += 1;
    }
}

fn run_cli(args: &[String]) -> bool {
    let Some(cmd) = args.get(1).map(String::as_str) else {
        return false;
    };

    apply_global_asar_flag(args);

    match cmd {
        "--help" | "-h" => {
            print_usage();
            true
        }
        "--version" | "-V" => {
            println!("rust-antigravity-wallpaper {}", env!("CARGO_PKG_VERSION"));
            true
        }
        "--status" => {
            let status = collect_status();
            println!(
                "{}",
                serde_json::to_string_pretty(&status).unwrap_or_else(|_| "{}".into())
            );
            true
        }
        "--install-deps" => {
            let reporter = Reporter::cli();
            if let Err(err) = install_ffmpeg_auto(&reporter) {
                reporter.error(&err);
                std::process::exit(1);
            }
            true
        }
        "--restore" => {
            let reporter = Reporter::cli();
            if let Err(err) = restore_original(&reporter) {
                reporter.error(&err);
                std::process::exit(1);
            }
            true
        }
        "--set" => {
            let mut file = args.get(2).cloned();
            if file.as_deref() == Some("") {
                file = None;
            }
            let mut dim = 0.6f64;
            let mut mode = ScaleMode::Stretch;
            let mut restart = true;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--dim" => {
                        if let Some(value) = args.get(i + 1).and_then(|v| v.parse::<f64>().ok()) {
                            dim = if value > 1.0 { value / 100.0 } else { value };
                        }
                        i += 2;
                    }
                    "--mode" => {
                        if let Some(value) = args.get(i + 1) {
                            mode = ScaleMode::from_str_lossy(value);
                        }
                        i += 2;
                    }
                    "--asar" => {
                        i += 2;
                    }
                    "--no-restart" => {
                        restart = false;
                        i += 1;
                    }
                    _ => i += 1,
                }
            }

            let cfg = WallpaperConfig {
                dim,
                mode,
                custom_asar_path: None,
            }
            .clamped();
            let reporter = Reporter::cli();
            match install_wallpaper(file.as_deref(), &cfg, restart, &reporter) {
                Ok(()) => reporter.success("Done."),
                Err(err) => {
                    reporter.error(&err);
                    std::process::exit(1);
                }
            }
            true
        }
        other => {
            eprintln!("Unknown argument: {other}\n");
            print_usage();
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if run_cli(&args) {
        return;
    }
    ui::run_gui();
}
