//! SetupCraft command line. JSON on stdout, errors on stderr.
//! With no command, or with `wizard`, the window opens.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let wizard = args.is_empty() || args.first().map(String::as_str) == Some("wizard");
    if wizard {
        if args.iter().any(|arg| arg == "--smoke") {
            return match setupcraft::wizard::smoke() {
                Ok(fp) => {
                    println!("smoke: ok (setupcraft wizard) {fp}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(1)
                }
            };
        }
        return match setupcraft::wizard::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{err}");
                ExitCode::from(1)
            }
        };
    }
    match setupcraft::run(args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}
