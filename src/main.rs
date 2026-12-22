mod cli;
mod commands;
mod guard;
mod model;
mod store;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();

    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<u8> {
    let store = store::Store::current()?;

    match cli.command {
        Command::Log {
            tag,
            summary,
            source,
        } => commands::log(&store, &tag, &summary, source.as_deref()).map(|()| 0),
        Command::Check => commands::check(&store),
        Command::RegisterRule {
            id,
            tag,
            enforced_by,
            description,
        } => commands::register_rule(&store, &id, &tag, &enforced_by, &description).map(|()| 0),
        Command::List => commands::list(&store).map(|()| 0),
    }
}
