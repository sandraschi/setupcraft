//! SetupCraft command line. JSON on stdout, errors on stderr.
//! With no command, `wizard`, or only window options (`--lang en`, `--skin X`,
//! `--screenshot F`, `--smoke` ...), the window opens on the craft-biz-ui suite
//! shell. `mcp` serves the tools over stdio.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz::bus::Bus;
use craft_biz_ui::app;
use setupcraft::app::{settings_file, SetupApp};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("mcp") => {
            return match craft_biz::mcp::serve_stdio(&mut setupcraft::tools::Host) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("mcp: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("wizard") => {
            args.remove(0);
        }
        Some(cmd) if !cmd.starts_with('-') => {
            return match setupcraft::run(args) {
                Ok(text) => {
                    println!("{text}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(1)
                }
            };
        }
        _ => {}
    }
    window(args)
}

fn window(args: Vec<String>) -> ExitCode {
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
        if let Err(e) = setupcraft::wizard::smoke() {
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
