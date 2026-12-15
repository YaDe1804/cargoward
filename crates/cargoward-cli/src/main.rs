// Copyright (c) 2026 The cargoward Contributors
// SPDX-License-Identifier: AGPL-3.0-only

//! `cargo-ward` command-line interface.
//!
//! Cargo runs this binary as `cargo ward` and inserts `ward` as the first
//! argument. A direct `cargo-ward` invocation is accepted as well.
//! Exit codes are defined in ADR-0009.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process::ExitCode;

use clap::Parser;
use clap::Subcommand;

const LONG_ABOUT: &str = "\
Supply-chain firewall for Rust and Cargo dependencies.

Exit codes match Lockward and bomward:
  0  success
  1  policy violation
  2  error
";

#[derive(Debug, Parser)]
#[command(
    name = "cargo-ward",
    bin_name = "cargo ward",
    version,
    about = "Supply-chain firewall for Rust and Cargo dependencies.",
    long_about = LONG_ABOUT
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Scan a Cargo project for supply-chain risk.
    Scan,
    /// Print version information.
    Version,
}

fn main() -> ExitCode {
    let args = strip_cargo_subcommand_marker(std::env::args_os().collect());
    match Cli::try_parse_from(args) {
        Ok(cli) => match execute(cli) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error:#}");
                ExitCode::from(2)
            }
        },
        Err(error) => {
            if let Err(io_error) = error.print() {
                eprintln!("error: failed to write command-line diagnostics: {io_error}");
                return ExitCode::from(2);
            }
            exit_code_from_clap(error.exit_code())
        }
    }
}

fn execute(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Scan => {
            Err(cargoward_core::Error::NotImplemented { operation: "scan" }.into())
        }
        Command::Version => {
            println!("cargo-ward {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}

/// Drop the `ward` token Cargo inserts when the user runs `cargo ward`.
#[must_use]
fn strip_cargo_subcommand_marker(mut args: Vec<OsString>) -> Vec<OsString> {
    if args.get(1).and_then(|arg| arg.to_str()) == Some("ward") {
        args.remove(1);
    }
    args
}

fn exit_code_from_clap(code: i32) -> ExitCode {
    match u8::try_from(code) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(2),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::strip_cargo_subcommand_marker;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().copied().map(OsString::from).collect()
    }

    #[test]
    fn cargo_invocation_drops_the_leading_ward_token() {
        let args = os(&["cargo-ward", "ward", "version"]);
        assert_eq!(
            strip_cargo_subcommand_marker(args),
            os(&["cargo-ward", "version"])
        );
    }

    #[test]
    fn direct_invocation_keeps_its_arguments() {
        let args = os(&["cargo-ward", "version"]);
        assert_eq!(strip_cargo_subcommand_marker(args.clone()), args);
    }
}
