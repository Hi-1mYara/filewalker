use std::path::PathBuf;

use ignore::WalkBuilder;
use ratatui::{
    crossterm::event::KeyCode,
    layout::{Constraint, Layout},
    text::Line,
    widgets::{Block, Clear, List, ListState, Paragraph},
};

use crate::{
    filesystem::file::Entry,
    ui::{
        browser::{HIGHLIGHT_STYLE, HIGHLIGHT_SYMBOL},
        screen::SubScreen,
    },
};

#[derive(Debug, Default)]
pub(crate) struct SearchScreen {
    path: String,
    list: Vec<Entry>,
    selected: usize,
    selected_field: SelectedField,
    hide_hidden: bool,
}

#[derive(Debug, Default)]
enum SelectedField {
    #[default]
    Path,
    Hidden,
    Location,
}

impl SubScreen<Option<()>> for SearchScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame) {
        let cons = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3),
        ])
        .split(frame.area());

        let middle_block =
            Layout::horizontal([Constraint::Fill(2), Constraint::Fill(4)]).split(cons[1]);

        let block = Block::bordered().title("Search");

        let input = Paragraph::new(format!("{}_", self.path))
            .block(Block::bordered().title("Input the path here"));

        let search_block_divs = Layout::vertical([Constraint::Length(3), Constraint::Fill(1)])
            .margin(1)
            .split(middle_block[0]);

        frame.render_widget(Clear, cons[1]);
        frame.render_widget(block, middle_block[0]);
        frame.render_widget(input, search_block_divs[0]);

        let searched_list = self
            .list
            .iter()
            .map(|x| Line::raw(x.to_string()))
            .collect::<List>()
            .highlight_style(HIGHLIGHT_STYLE)
            .highlight_symbol(HIGHLIGHT_SYMBOL)
            .block(Block::bordered());

        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(searched_list, middle_block[1], &mut state);
    }

    fn handle_input(&mut self, key: ratatui::crossterm::event::KeyEvent) -> Option<()> {
        match key.code {
            KeyCode::Char(c) => self.path.push(c),
            KeyCode::Backspace => {
                self.path.pop();
            }
            KeyCode::Enter => self.search(),
            KeyCode::Esc => return Some(()),

            KeyCode::Up => self.select_previous(),
            KeyCode::Down => self.select_next(),
            _ => {}
        }

        None
    }
}

impl SearchScreen {
    fn search(&mut self) {
        let path = PathBuf::from(self.path.clone());

        let walker = WalkBuilder::new(&path)
            .hidden(false)
            .max_depth(Some(1))
            .build();

        self.list = walker
            .flatten()
            .map(|x| Entry::from(x.path()))
            .collect::<Vec<Entry>>();

        self.list.sort_by_key(|x| (!x.is_dir(), x.dir.clone()));
        // removes the current directory
        if let Some(position) = self.list.iter().position(|x| x.dir() == &path) {
            self.list.remove(position);
        }
    }

    // Select the next entry, with loopback from the last entry
    fn select_next(&mut self) {
        if self.list.len() <= 1 {
            return;
        }
        // loop to the first entry when going forward from the last
        if self.selected == self.list.len() - 1 {
            self.selected = 0;
        } else {
            self.selected += 1;
        }
    }

    // Select the previous entry, with loopback from the first entry
    fn select_previous(&mut self) {
        if self.list.len() <= 1 {
            return;
        }
        // loop to the last entry when going back from the first
        if self.selected == 0 {
            self.selected = self.list.len() - 1;
        } else {
            self.selected -= 1;
        }
    }
}
