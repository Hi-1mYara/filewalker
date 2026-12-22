use crate::{
    settings::Settings,
    ui::screen::{Screen, ScreenReturn},
};
use ratatui::{
    crossterm::event::KeyCode,
    style::Modifier,
    widgets::{Block, Tabs},
};
use strum::IntoEnumIterator;

#[derive(strum::EnumIter, strum::Display)]
enum CurrentCategory {
    Filesystem(CategoryState),
    Other(CategoryState),
}

/// Inner state of a settings category, which is the same for all
/// categories, `list` is just a list of settings in that category.
///
/// I should probably assign an ID for each setting to make selecting easier.
#[derive(Default)]
struct CategoryState {
    list: Vec<String>,
    selected: usize,
}

// A screen for showing and editing the program's settings
/// Inner state of the settings screen
pub(crate) struct SettingsScreen {
    current_category: CurrentCategory,
}

impl Screen for SettingsScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame, settings: &Settings) {
        let tabs = CurrentCategory::iter()
            .map(|x| x.to_string())
            .collect::<Tabs>()
            .block(Block::bordered())
            .highlight_style(Modifier::REVERSED)
            .select(self.get_selected_category());

        let (list, selected): (Vec<_>, usize) = match &self.current_category {
            CurrentCategory::Filesystem(f) => (f.list.clone(), f.selected),
            CurrentCategory::Other(o) => (o.list.clone(), o.selected),
        };

        frame.render_widget(tabs, frame.area());
    }

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        match key.code {
            KeyCode::Tab => self.cycle_categories(),
            _ => return ScreenReturn::PopScreen,
        }

        ScreenReturn::None
    }
}

impl SettingsScreen {
    fn get_selected_category(&self) -> usize {
        match self.current_category {
            CurrentCategory::Filesystem(_) => 0,
            CurrentCategory::Other(_) => 1,
        }
    }

    fn cycle_categories(&mut self) {
        match self.current_category {
            CurrentCategory::Filesystem(_) => {
                self.current_category = CurrentCategory::Other(CategoryState::default());
            }
            CurrentCategory::Other(_) => {
                self.current_category = CurrentCategory::Filesystem(CategoryState::default());
            }
        }
    }
}

impl Default for SettingsScreen {
    fn default() -> Self {
        Self {
            current_category: CurrentCategory::Filesystem(CategoryState::default()),
        }
    }
}
