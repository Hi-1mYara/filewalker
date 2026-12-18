use std::fs;

use ratatui::{
    crossterm::event::KeyCode,
    layout::{Constraint, Layout},
    widgets::{Block, Clear, List, ListItem},
};
use strum::IntoEnumIterator;

use crate::{
    settings::{SETTINGS_FILE, Setting, Settings},
    ui::{
        screen::{Screen, ScreenReturn, SubScreen},
        settings::editor::{EditorReturn, ListEditor},
    },
};

pub(crate) struct SettingsScreen {
    selected: usize,
    selected_setting: Setting,
    list: Vec<Setting>,
    submenu: Option<Box<dyn SubScreen<EditorReturn>>>,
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

        let selected_setting = match self.selected_setting {
            Setting::ForbiddenPaths => {
                let mut first = vec![String::from(
                    " A list of paths that filewalker is not allowed to access",
                )];

                let paths = settings
                    .filesystem
                    .forbidden_paths
                    .iter()
                    .map(|val| format!(" - {}", val.display()))
                    .collect::<Vec<String>>();

                first.extend(paths);
                first.iter().map(String::to_string).collect::<List>()
            }
            Setting::IsStupidSetting => List::new(vec![format!("{}", settings.other.is_stupid_setting)]),
            _ => List::default(),
        }
        .block(Block::bordered());

        frame.render_widget(selected_setting, settings_split[1]);

        if let Some(sub_screen) = &self.submenu {
            sub_screen.draw(frame);
        }
    }

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        if let Some(sub_screen) = &mut self.submenu {
            match sub_screen.handle_input(key) {
                EditorReturn::Exit => self.submenu = None,
                EditorReturn::SaveAndExit(vec) => {
                    settings.filesystem.forbidden_paths = vec;
                    self.submenu = None;
                }
                EditorReturn::None => {}
            }
        } else {
            match key.code {
                KeyCode::Esc => return ScreenReturn::PopScreen,

                KeyCode::Char('s') => self.save(settings),
                KeyCode::Char('r') => self.reload(settings),

                KeyCode::Down => self.select_next(),
                KeyCode::Up => self.select_previous(),

                KeyCode::Right | KeyCode::Enter => self.edit_setting(settings),
                _ => {}
            }
        }

        ScreenReturn::None
    }
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            selected: 0,
            list: Setting::iter().collect(),
            selected_setting: Setting::ForbiddenPaths,
            submenu: None,
        }
    }

    fn save(&self, settings: &Settings) {
        let settings_str = match toml::to_string(settings) {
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

        *settings = match toml::from_str::<Settings>(&read_str) {
            Ok(set) => set,
            Err(_) => return,
        }
    }

    fn select_next(&mut self) {
        if self.list.len() - 1 > self.selected && !self.list.is_empty() {
            self.selected += 1;
            self.selected_setting =
                Setting::from_repr(self.selected).expect("There should be a setting here")
        }
    }

    fn select_previous(&mut self) {
        if self.selected != 0 && !self.list.is_empty() {
            self.selected -= 1;
            self.selected_setting =
                Setting::from_repr(self.selected).expect("There should be a setting here")
        }
    }

    fn edit_setting(&mut self, settings: &mut Settings) {
        match self.selected_setting {
            Setting::IsStupidSetting => settings.other.is_stupid_setting.toggle(),
            Setting::ForbiddenPaths => {
                self.submenu = Some(Box::new(ListEditor::new(&settings.filesystem.forbidden_paths)))
            }
            _ => {}
        }
    }
}
