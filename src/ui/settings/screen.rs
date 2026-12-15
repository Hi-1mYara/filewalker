use crate::{
    app::{App, Settings},
    ui::{
        browser::BrowserScreen,
        screen::{Screen, ScreenReturn},
    },
};

pub(crate) struct SettingsScreen;

impl Screen for SettingsScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {}

    fn handle_input(
        &mut self,
        key: ratatui::crossterm::event::KeyEvent,
        settings: &mut Settings,
    ) -> crate::ui::screen::ScreenReturn {
        ScreenReturn::ReplaceScreen(Box::new(BrowserScreen::new()))
    }
}
