use std::path::PathBuf;

use ratatui::{
    crossterm::event::KeyCode,
    layout::{Constraint, Layout},
    widgets::{Block, Clear, ListState, Paragraph},
};

use crate::ui::screen::SubScreen;

#[derive(Debug, Default)]
pub(crate) struct SearchScreen {
    path: String,
    list: Vec<PathBuf>,
    state: ListState,
}

impl SubScreen<Option<()>> for SearchScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        let layout = Layout::horizontal([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(frame.area());

        let layout = Layout::vertical([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(layout[1]);

        let block = Paragraph::new(format!("{}_", self.path)).block(Block::bordered().title("WAWAWAWAWA"));

        frame.render_widget(Clear, layout[1]);
        frame.render_widget(block, layout[1]);
    }

    fn handle_input(&mut self, key: ratatui::crossterm::event::KeyEvent) -> Option<()> {
        match key.code {
            KeyCode::Char(c) => self.path.push(c),
            KeyCode::Backspace => {
                self.path.pop();
            }
            KeyCode::Enter => self.search(),
            KeyCode::Esc => return Some(()),
            _ => {}
        }

        None
    }
}

impl SearchScreen {
    fn search(&mut self) {
        todo!("Searching is for the future")
    }
}
