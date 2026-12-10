use std::path::PathBuf;

use ignore::WalkBuilder;
use ratatui::{
    style::{Color, Modifier},
    text::Span,
    widgets::{List, ListState},
};

pub struct App<'a> {
    pub(crate) dir: PathBuf,
    pub(crate) list: List<'a>,
    pub(crate) list_state: ListState,
    pub(crate) show_hidden: bool,
}

impl App<'_> {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            list: List::default(),
            dir,
            list_state: ListState::default().with_selected(Some(0)),
            show_hidden: true,
        }
    }

    pub fn update_list(&mut self) {
        let w = self.get_dirs();

        if !w.is_empty() {
            let list = w
                .iter()
                .map(|x| {
                    let last_bit = match x.file_name() {
                        Some(name) => name.display().to_string(),
                        None => String::from(".."),
                    };

                    if x.is_dir() {
                        format!("{}/", last_bit)
                    } else {
                        last_bit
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

    pub fn move_to_parent(&mut self) {
        self.dir.pop();

        self.list_state.select_first();
    }

    pub fn move_to_child(&mut self) {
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

    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }

    pub fn is_showing_hidden(&self) -> bool {
        self.show_hidden
    }

    /// Gets a vector containing all the files and directories in 
    /// the current directory
    fn get_dirs(&self) -> Vec<PathBuf> {
        let mut w = WalkBuilder::new(&self.dir)
            .max_depth(Some(1))
            .hidden(self.show_hidden)
            .build()
            .flatten()
            .map(|x| x.path().to_path_buf())
            .collect::<Vec<PathBuf>>();

        w.sort();
        // removes the first directory in the list, which is just
        // the current directory
        w.remove(0);

        w
    }

    pub fn go_home(&mut self) {
        if let Some(home_dir) = dirs::home_dir() {
            self.dir = home_dir
        }
    }

    pub fn select_next(&mut self) {
        // loop to the first entry when going forward from the last
        if let Some(selected) = self.list_state.selected() {
            if selected == self.list.len() - 1 {
                self.list_state.select_first();
            } else {
                self.list_state.select_next();
            }
        }
    }

    pub fn select_previous(&mut self) {
        // loop to the last entry when going back from the first
        if let Some(selected) = self.list_state.selected() {
            if selected == 0 {
                self.list_state.select_last();
            } else {
                self.list_state.select_previous();
            }
        }
    }
}
