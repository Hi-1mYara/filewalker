use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::libs::app::App;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let cons = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .split(frame.area());

    let dir_string = app
        .dir
        .clone()
        .iter()
        .map(|x| {
            if x == "/" {
                format!("{} ", x.display())
            } else {
                format!("> {} ", x.display())
            }
        })
        .collect::<String>();

    let current_dir = Paragraph::new(Line::from(dir_string)).block(Block::bordered());
    frame.render_widget(current_dir, cons[0]);

    let list = app.list.clone().block(Block::bordered());
    frame.render_stateful_widget(list, cons[1], &mut app.list_state);
}
