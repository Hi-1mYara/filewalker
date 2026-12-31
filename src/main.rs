#![warn(clippy::unwrap_used)]
#![allow(dead_code, unused_variables)]

use color_eyre::Result;

use crate::app::App;

mod app;
mod filesystem;
mod settings;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut app = App::new()?;
    let terminal = ratatui::init();

    let res = app.run(terminal);

    ratatui::restore();

    if cfg!(debug_assertions) {
        println!("{:#?}\n", app.settings);
        println!("{:#?}", app.cli);
    }

    res?;

    Ok(())
}
