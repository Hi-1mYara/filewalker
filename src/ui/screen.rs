use ratatui::{Frame, crossterm::event::KeyEvent};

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
    fn draw(&self, frame: &mut Frame);
    fn handle_input(&mut self, key: KeyEvent) -> ScreenReturn;
}

pub trait SubScreen<T> {
    fn draw(&self, frame: &mut Frame);
    fn handle_input(&mut self, key: KeyEvent) -> T;
}

// ====-#-====
