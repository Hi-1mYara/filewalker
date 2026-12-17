use std::{fs, path::PathBuf};

use ratatui::{
    crossterm::event::KeyCode,
    layout::{Constraint, Layout},
    widgets::{Block, Clear, List, ListItem},
};

use crate::{
    app::{SETTINGS_FILE, Settings}, ui::screen::{Screen, ScreenReturn},
};

#[derive(Debug)]
pub(crate) struct SettingsScreen {
    selected: usize,
    list: Vec<String>,
}

impl Screen for SettingsScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame, settings: &Settings) {
        let cons =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(4)]).split(frame.area());

        let settings_split =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(2)]).split(cons[0]);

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
        frame.render_widget(list, settings_split[0]);

        let selected_setting = match self.selected {
            0 => {
                let mut first = vec![String::from(
                    " A list of paths that filewalker is not allowed to access",
                )];

                let paths = settings
                    .forbidden_paths
                    .iter()
                    .map(|val| format!(" - {}", val.display()))
                    .collect::<Vec<String>>();

                first.extend(paths);
                first.iter().map(String::to_string).collect::<List>()
            }
            _ => List::default(),
        }
        .block(Block::bordered());

        frame.render_widget(selected_setting, settings_split[1]);
    }

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        match key.code {
            KeyCode::Esc => return ScreenReturn::PopScreen,

            KeyCode::Char('s') => self.save(settings),
            KeyCode::Char('r') => self.reload(settings),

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

    fn save(&self, settings: &Settings) {
        let settings_str = match yaml_serde::to_string(settings) {
            Ok(str) => str,
            Err(_) => return,
        };

        let _ = fs::write(SETTINGS_FILE, settings_str);
    }

    fn reload(&self, settings: &mut Settings) {
        let read_str = match fs::read_to_string(SETTINGS_FILE) {
            Ok(str) => str,
            Err(_) => return,
        };

        *settings = match yaml_serde::from_str::<Settings>(&read_str) {
            Ok(set) => set,
            Err(_) => return,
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
