use ratatui::widgets::List;

use crate::{
    settings::Settings, ui::screen::{Screen, ScreenReturn},
};

pub(crate) struct SettingsScreen<'a> {
    setting_list: List<'a>,
    selected: u16,
}

impl Screen for SettingsScreen<'_> {
    fn draw(&self, frame: &mut ratatui::prelude::Frame, settings: &Settings) {}

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        match key.code {

            _ => {}
        }

        ScreenReturn::None
    }
}