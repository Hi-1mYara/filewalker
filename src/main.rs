#![warn(clippy::unwrap_used)]
#![warn(clippy::clone_on_copy)]
#![allow(dead_code)]

use color_eyre::Result;

use crate::app::App;

mod app;
mod filesystem;
mod ui;

fn main() -> Result<()> {
    let _ = env_logger::builder().build();

    let terminal = ratatui::init();

    let app = App::new().run(terminal);

    ratatui::restore();

    app?;

    Ok(())
}
