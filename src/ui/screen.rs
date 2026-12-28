use ratatui::{Frame, crossterm::event::KeyEvent};

use crate::settings::Settings;

// This code was made by PlatonNovikov for his project `wastelander` (GNU GPL v3 License),
// (slightly modified  code)
// ====+#+====
pub enum ScreenReturn {
    None,
    PushScreen(Box<dyn Screen>),
    ReplaceScreen(Box<dyn Screen>),
    PopScreen,
    Exit,
}

pub(crate) trait Screen {
    fn draw(&self, frame: &mut Frame, settings: &Settings);
    fn handle_input(&mut self, key: KeyEvent, settings: &mut Settings) -> ScreenReturn;
}

pub trait SubScreen<T> {
    fn draw(&self, frame: &mut Frame, settings: &Settings);
    fn handle_input(&mut self, key: KeyEvent) -> T;
}

// ====-#-====
