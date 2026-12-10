use ratatui::{
    Frame, crossterm::event::KeyEvent
};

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
