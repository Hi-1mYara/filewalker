use ratatui::{Frame, layout::{Constraint, Layout}, widgets::Block};

use crate::libs::app::App;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let cons = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3)
    ])
    .split(frame.area());

    let list = app.list.clone().block(Block::bordered());
    frame.render_stateful_widget(list, cons[1], &mut app.list_state);
}
