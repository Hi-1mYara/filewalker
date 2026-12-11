use std::path::PathBuf;

use ignore::WalkBuilder;
use ratatui::{
    crossterm::event::{self, KeyCode}, layout::{Alignment, Constraint, Layout}, style::Modifier, text::{Line, Span, ToSpan}, widgets::{Block, List, ListState, Paragraph},
};

use crate::{filesystem::file::Entry, ui::screen::{Screen, ScreenReturn}};

pub(crate) struct BrowserScreen {
    pub(crate) dir: PathBuf,
    pub(crate) hide_hidden: bool,
    pub(crate) selected: usize,
}

impl Screen for BrowserScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        let cons = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3),
        ])
        .split(frame.area());

        let dir_string = self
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

        let list_parts = Layout::horizontal([
            Constraint::Fill(2),
            Constraint::Length(7),
            Constraint::Fill(2)
        ])
        .split(cons[1]);

        let list = &self
            .get_dirs()
            .iter()
            .map(|entry| {
                Span::raw(entry.to_string())
            })
            .collect::<List>()
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ")
            .block(Block::bordered());

        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, list_parts[0], &mut state);

        let type_list = &self
            .get_dirs()
            .iter()
            .map(|entry| {
                Line::raw(entry.file_type()).alignment(Alignment::Center)
            })
            .collect::<List>()
            .block(Block::bordered());

        frame.render_stateful_widget(type_list, list_parts[1], &mut state);
    }

    fn handle_input(&mut self, key: event::KeyEvent) -> ScreenReturn {
        match key.code {
            KeyCode::Char('q') => return ScreenReturn::Exit,
            KeyCode::Left => self.move_to_parent(),
            KeyCode::Right => self.move_to_child(),
            KeyCode::Up => self.select_previous(),
            KeyCode::Down => self.select_next(),
            KeyCode::Char('h') => self.toggle_hidden(),
            KeyCode::Char('w') => self.go_home(),
            _ => return ScreenReturn::None,
        }

        ScreenReturn::None
    }
}

impl BrowserScreen {
    pub(crate) fn new() -> Self {
        let home_dir = if let Some(home_dir) = dirs::home_dir() {
            home_dir
        } else {
            PathBuf::from("/")
        };

        Self {
            dir: home_dir,
            selected: 0,
            hide_hidden: true,
        }
    }

    fn move_to_parent(&mut self) {
        self.dir.pop();

        self.selected = 0;
    }

    fn move_to_child(&mut self) {
        let w = self.get_dirs();

        let selected = match w.get(self.selected) {
            Some(e) => e,
            None => return,
        };

        if selected.is_dir() {
            self.dir = selected.dir().to_owned()
        }

        self.selected = 0;
    }

    fn toggle_hidden(&mut self) {
        self.hide_hidden = !self.hide_hidden;

        self.selected = 0;
    }

    fn dir(&self) -> &PathBuf {
        &self.dir
    }

    fn is_showing_hidden(&self) -> bool {
        self.hide_hidden
    }

    /// Gets a vector containing all the files and directories in
    /// the current directory
    fn get_dirs(&self) -> Vec<Entry> {
        let mut w = WalkBuilder::new(&self.dir)
            .max_depth(Some(1))
            .hidden(self.hide_hidden)
            .ignore(false)
            .build()
            .flatten()
            .map(|x| Entry::from(x.path()))
            .collect::<Vec<Entry>>();

        w.sort_by_key(|x| x.dir.clone());
        // removes the first directory in the list, which is just
        // the current directory
        w.remove(0);

        w
    }

    fn go_home(&mut self) {
        if let Some(home_dir) = dirs::home_dir() {
            self.dir = home_dir
        }
    }

    fn select_next(&mut self) {
        // loop to the first entry when going forward from the last
        if self.selected == self.get_dirs().len() - 1 {
            self.selected = 0;
        } else {
            self.selected += 1;
        }
    }

    fn select_previous(&mut self) {
        // loop to the last entry when going back from the first
        if self.selected == 0 {
            self.selected = self.get_dirs().len() - 1;
        } else {
            self.selected -= 1;
        }
    }
}
