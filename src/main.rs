//! SetupCraft command line. JSON on stdout, errors on stderr.
//! With no command, `wizard`, or only window options (`--lang en`, `--skin X`,
//! `--screenshot F`, `--smoke` ...), the window opens on the craft-biz-ui suite
//! shell. `mcp` serves the tools over stdio.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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
    setupcraft::window::run(args)
}
