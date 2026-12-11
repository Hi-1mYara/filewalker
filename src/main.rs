#![allow(unused)]

use anyhow::Result;

use crate::app::App;

mod app;
mod filesystem;
mod ui;

fn main() -> Result<()> {
    let terminal = ratatui::init();

    let app = App::new().run(terminal);

    ratatui::restore();

    app?;

    Ok(())
}
