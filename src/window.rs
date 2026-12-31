//! Opens the wizard window. Shared by `setupcraft` (command line) and `setupcraft-app` (no console).

use crate::app::{settings_file, SetupApp};
use craft_biz::bus::Bus;
use craft_biz_ui::app;
use std::process::ExitCode;

pub fn run(args: Vec<String>) -> ExitCode {
    let args = match app::Args::parse_from(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return if e == app::HELP {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
    };
    if args.smoke {
        if let Err(e) = crate::wizard::smoke() {
            eprintln!("smoke: {e}");
            return ExitCode::FAILURE;
        }
    }
    let settings = settings_file();
    if let Some(parent) = settings.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut sh = app::Shell::new(SetupApp::new(Bus::new(Bus::default_root())), Some(settings))
        .with_args(&args);
    if args.smoke {
        return match sh.smoke() {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("smoke: {e}");
                ExitCode::FAILURE
            }
        };
    }
    match sh.run(args.size) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
