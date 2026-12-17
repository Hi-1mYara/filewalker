use ratatui::{
    crossterm::event::KeyCode,
    widgets::{Block, Clear, List, ListItem},
};

use crate::{
    app::Settings,
    ui::screen::{Screen, ScreenReturn},
};

#[derive(Debug, Default)]
pub(crate) struct SettingsScreen {
    selected: usize,
    list: Vec<String>,
}

impl Screen for SettingsScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        let list = self
            .list
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let cursor = if index == self.selected { "> " } else { "  " };

                ListItem::new(format!("{cursor}{item}"))
            })
            .collect::<List>()
            .block(Block::bordered().title(" Settings "));

        frame.render_widget(Clear, frame.area());
        frame.render_widget(list, frame.area());
    }

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        match key.code {
            KeyCode::Esc => return ScreenReturn::PopScreen,

            KeyCode::Down => self.select_next(),
            KeyCode::Up => self.select_previous(),
            _ => {}
        }

        ScreenReturn::None
    }
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            selected: 0,
            list: vec![
                "Forbidden paths".to_string(),
                "Other 1".to_string(),
                "Other 2".to_string(),
            ],
        }
    }

    fn select_next(&mut self) {
        if self.list.len() - 1 > self.selected {
            self.selected += 1;
        }
    }

    fn select_previous(&mut self) {
        if self.selected != 0 {
            self.selected -= 1;
        }
    }
}
