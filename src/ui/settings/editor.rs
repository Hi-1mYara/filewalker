use std::{ops::Index, path::PathBuf};

use ratatui::{
    crossterm::event::KeyCode, layout::{Constraint, Layout}, widgets::{Block, Clear, List, ListState},
};

use crate::ui::screen::SubScreen;

#[derive(Debug, Default)]
pub(crate) struct ListEditor {
    selected: usize,
    list: Vec<String>,
    mode: EditorMode
}

#[derive(Debug, Default)]
enum EditorMode {
    #[default]
    Browsing,
    Editing,
}

pub(crate) enum EditorReturn {
    Exit,
    SaveAndExit(Vec<PathBuf>),
    None,
}

impl SubScreen<EditorReturn> for ListEditor {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        let cons =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(4)]).split(frame.area());

        let settings_split =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(2)]).split(cons[0]);

        let list: List = self
            .list
            .iter()
            .cloned()
            .collect::<List>()
            .highlight_symbol("> ")
            .block(Block::bordered().title(format!("Mode: {:?}", self.mode)));

        let mut state = ListState::default().with_selected(Some(self.selected));

        frame.render_widget(Clear, settings_split[1]);
        frame.render_stateful_widget(list, settings_split[1], &mut state);
    }

    fn handle_input(&mut self, key: ratatui::crossterm::event::KeyEvent) -> EditorReturn {
        match self.mode {
            EditorMode::Browsing => match key.code {
                KeyCode::Down => self.select_next(),
                KeyCode::Up => self.select_previous(),

                KeyCode::Enter => {
                    if self.list.is_empty() {
                        self.add_entry();
                    }
                    self.mode = EditorMode::Editing;
                },

                KeyCode::Delete => {
                    self.list.pop();
                },

                KeyCode::Esc => {
                    let list = self
                        .list
                        .iter()
                        .map(PathBuf::from)
                        .collect::<Vec<PathBuf>>();

                    return EditorReturn::SaveAndExit(list);
                }
                KeyCode::Char('a') => {
                    self.add_entry();
                    self.selected = self.list.len() - 1;
                    self.mode = EditorMode::Editing;
                },
                _ => {}
            },
            EditorMode::Editing => match key.code {
                KeyCode::Char(c) => self.push_char(c),
                KeyCode::Backspace => self.pop(),

                KeyCode::Enter => self.mode = EditorMode::Browsing,
                _ => {}
            }
        }
        

        EditorReturn::None
    }
}

impl ListEditor {
    pub(crate) fn new(path_list: &[PathBuf]) -> Self {
        Self {
            list: path_list
                .iter()
                .map(|x| ToString::to_string(&x.display()))
                .collect(),
            ..Default::default()
        }
    }

    fn push_char(&mut self, c: char) {
        self.list
            .get_mut(self.selected)
            .expect("The list should not be empty")
            .push(c)
    }

    fn pop(&mut self) {
        self.list
            .get_mut(self.selected)
            .expect("The list should not be empty")
            .pop();
    }

    fn add_entry(&mut self) {
        self.list.push(String::new());
    }

    fn select_next(&mut self) {
        if self.list.len() > self.selected && !self.list.is_empty() {
            self.selected += 1;
        }
    }

    fn select_previous(&mut self) {
        if self.selected != 0 && !self.list.is_empty() {
            self.selected -= 1;
        }
    }
}
