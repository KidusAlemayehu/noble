//! Noble CLI entrypoint.

#![forbid(unsafe_code)]

mod cli;
mod commands;
mod config;
mod output;

use std::process::ExitCode;

use cli::{Command, help_text, parse_args};
use config::AppConfig;

fn main() -> ExitCode {
    let args = match parse_args(std::env::args_os()) {
        Ok(args) => args,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    match args.command {
        Command::Help => {
            println!("{}", help_text());
            return ExitCode::SUCCESS;
        }
        Command::Version => {
            println!("noble {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let cfg = match AppConfig::load(&args.overrides) {
        Ok(cfg) => cfg,
        Err(errs) => {
            eprintln!("configuration error:\n{errs}");
            return ExitCode::from(1);
        }
    };

    match commands::execute(&args, &cfg) {
        Ok(rendered) => {
            println!("{rendered}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
