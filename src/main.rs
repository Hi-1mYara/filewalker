#![warn(clippy::unwrap_used)]
#![allow(dead_code, unused_variables)]

pub const BIN_NAME: &str = env!("CARGO_BIN_NAME");

use clap::Parser;
use color_eyre::Result;

use crate::{app::App, cli::Cli};

mod app;
mod cli;
mod filesystem;
mod settings;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut cli = Cli::parse();

    if let Some(shells) = &cli.generate_completions {
        Cli::generate_completions(shells)?;
        return Ok(());
    }

    let mut app = App::new(&mut cli)?;
    let terminal = ratatui::init();

    let res = app.run(terminal);

    ratatui::restore();

    if cfg!(debug_assertions) {
        println!("{:?}\n", app.settings);
        println!("{:?}", app.cli);
    }

    res?;

    Ok(())
}
