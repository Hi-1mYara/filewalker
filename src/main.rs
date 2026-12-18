#![warn(clippy::unwrap_used)]
#![warn(clippy::clone_on_copy)]
#![allow(dead_code)]

use color_eyre::Result;

use crate::app::App;

mod app;
mod filesystem;
mod settings;
mod ui;

fn main() -> Result<()> {
    let _ = env_logger::builder().build();
    color_eyre::install()?;

    let mut app = App::new()?;
    let terminal = ratatui::init();

    let app = app.run(terminal);

    ratatui::restore();

    app?;

    Ok(())
}
