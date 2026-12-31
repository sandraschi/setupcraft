//! SetupCraft window without a console beside it. The command line is `setupcraft`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::ExitCode;

fn main() -> ExitCode {
    setupcraft::window::run(std::env::args().skip(1).collect())
}
