use anyhow::Result;

use crate::app::App;

mod filesystem;
mod app;
mod ui;

fn main() -> Result<()> {
    let terminal = ratatui::init();

    let app = App::new().run(terminal);

    ratatui::restore();

    app?;

    Ok(())
}
