#![allow(unused)]

use std::{fs::File, io::Write, path::PathBuf};

use anyhow::Result;

use crate::app::App;

mod app;
mod filesystem;
mod ui;

fn main() -> Result<()> {
    env_logger::builder().build();

    let terminal = ratatui::init();

    let app = App::new().run(terminal);

    ratatui::restore();

    app?;

    Ok(())
}
