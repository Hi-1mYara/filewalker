use std::path::PathBuf;

use anyhow::Result;
use ignore::WalkBuilder;
use ratatui::{
    Frame, crossterm::event::{self, Event, KeyCode, KeyEventKind}, style::{Color, Modifier}, text::Span, widgets::{List, ListState},
};

struct App<'a> {
    dir: PathBuf,
    list: List<'a>,
    list_state: ListState,
    show_hidden: bool,
}

impl App<'_> {
    fn update_list(&mut self) {
        let w = self.get_dirs();

        if !w.is_empty() {
            let list = w.iter().map(|x| {
                if x.is_dir() {
                    format!("{}/", x.display().to_string())
                } else {
                    x.display().to_string()
                }
            })
            .collect::<List>()
                .style(Color::White)
                .highlight_symbol("> ")
                .highlight_style(Modifier::REVERSED);

            self.list = list;
        } else {
            self.list = List::new([Span::from("This directory is empty")])
        }
    }

    fn move_to_parent(&mut self) {
        self.dir.pop();

        self.list_state.select_first();
    }

    fn move_to_child(&mut self) {
        let w = self.get_dirs();

        if let Some(index) = self.list_state.selected() {
            let selected = match w.get(index) {
                Some(e) => e,
                None => return,
            };

            if selected.is_dir() {
                self.dir = selected.to_owned()
            }
        }

        self.list_state.select_first();
    }

    fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden
    }

    fn get_dirs(&self) -> Vec<PathBuf> {
        let w = WalkBuilder::new(&self.dir)
            .max_depth(Some(1))
            .hidden(self.show_hidden)
            .build();

        let mut wa = vec![];

        for dir in w {
            if let Ok(entry) = dir {
                wa.push(entry.path().to_path_buf());
            }
        }

        wa.sort();
        wa.remove(0);

        wa
    }

    fn go_home(&mut self) {
        self.dir = dirs::home_dir().unwrap();
    }

    fn select_next(&mut self) {
        if let Some(selected) = self.list_state.selected() {
            if selected == self.list.len() - 1 {
                self.list_state.select_first();
            } else {
                self.list_state.select_next();
            }
        }
    }

    fn select_previous(&mut self) {
        if let Some(selected) = self.list_state.selected() {
            if selected == 0 {
                self.list_state.select_last();
            } else {
                self.list_state.select_previous();
            }
        }
    }
}

fn main() -> Result<()> {
    let dir = PathBuf::from("/home/yara");

    let mut terminal = ratatui::init();

    let mut app = App {
        list: List::default(),
        dir,
        list_state: ListState::default().with_selected(Some(0)),
        show_hidden: true,
    };

    loop {
        app.update_list();

        terminal.draw(|f| ui(f, &mut app))?;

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

fn ui(frame: &mut Frame, app: &mut App) {
    frame.render_stateful_widget(&app.list, frame.area(), &mut app.list_state);
}
