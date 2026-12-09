use ratatui::Frame;

use crate::libs::app::App;

pub fn draw(frame: &mut Frame, app: &mut App) {
    frame.render_stateful_widget(&app.list, frame.area(), &mut app.list_state);
}
