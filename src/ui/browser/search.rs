use std::path::PathBuf;

use crate::ui::screen::{Screen, SubScreen};

#[derive(Debug, Default)]
pub(crate) struct SearchScreen {
    path: PathBuf,
}

impl SubScreen<()> for SearchScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        todo!()
    }

    fn handle_input(&mut self, key: ratatui::crossterm::event::KeyEvent) {
        todo!()
    }
}
