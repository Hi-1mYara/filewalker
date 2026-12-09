use std::path::PathBuf;

use anyhow::Result;
use dirwalk::app::{app::App, ui};
use ignore::WalkBuilder;
use ratatui::{
    Frame, crossterm::event::{self, Event, KeyCode, KeyEventKind}, style::{Color, Modifier}, text::Span, widgets::{List, ListState},
};

fn main() -> Result<()> {
    let dir = PathBuf::from("/home/yara");

    let mut terminal = ratatui::init();

    let mut app = App::new(dir);

    loop {
        app.update_list();

        terminal.draw(|f| ui::draw(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            if let KeyEventKind::Release = key.kind {
                continue;
            }

            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Left => app.move_to_parent(),
                KeyCode::Right => app.move_to_child(),
                KeyCode::Up => app.select_previous(),
                KeyCode::Down => app.select_next(),
                KeyCode::Char('h') => app.toggle_hidden(),
                KeyCode::Char('w') => app.go_home(),
                _ => {}
            }
        }
    }

    ratatui::restore();

    Ok(())
}
