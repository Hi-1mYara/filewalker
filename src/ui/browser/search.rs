use std::path::PathBuf;

use ratatui::{
    crossterm::event::KeyCode,
    layout::{Constraint, Layout},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Clear, List, ListState, Paragraph},
};

use crate::{settings::Settings, ui::{
    screen::SubScreen,
}};

#[derive(Debug)]
pub(crate) struct SearchScreen {
    target: String,
    location: String,
    depth: usize,
    list: Vec<String>,
    selected: usize,
    selected_field: SelectedField,
    show_hidden: bool,
}

#[derive(Debug, Default)]
enum SelectedField {
    #[default]
    Target,
    Hidden,
    Location,
    Depth,
}

pub(crate) enum SearchScreenReturn {
    None,
    Stop,
    Path(PathBuf),
}

impl SubScreen<SearchScreenReturn> for SearchScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame, settings: &Settings) {
        let theme = settings.theme.get_theme();

        let cons = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(4),
        ])
        .split(frame.area());

        let middle_block =
            Layout::horizontal([Constraint::Fill(2), Constraint::Fill(4)]).split(cons[1]);

        let block = Block::bordered().title("Search");

        let mut search_input = Paragraph::new(self.target.as_str())
            .block(Block::bordered().title("File to search for"));

        let mut location_input =
            Paragraph::new(self.location.as_str()).block(Block::bordered().title("Location"));

        let mut show_hidden = Paragraph::new(if self.show_hidden {
            "  \u{25a0}"
        } else {
            "  \u{25a1}"
        })
        .block(Block::bordered().title("Show Hidden"));

        let mut depth = Paragraph::new(format!("< {} >", self.depth))
            .block(Block::bordered().title("Search depth"));

        let search_block_divs = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Fill(1),
        ])
        .margin(1)
        .split(middle_block[0]);

        let minor_blocks = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .split(search_block_divs[2]);

        match self.selected_field {
            SelectedField::Target => search_input = search_input.style(Modifier::REVERSED),
            SelectedField::Location => location_input = location_input.style(Modifier::REVERSED),
            SelectedField::Hidden => show_hidden = show_hidden.style(Modifier::REVERSED),
            SelectedField::Depth => depth = depth.style(Modifier::REVERSED),
        }

        frame.render_widget(Clear, cons[1]);
        frame.render_widget(block, middle_block[0]);
        frame.render_widget(search_input, search_block_divs[0]);
        frame.render_widget(location_input, search_block_divs[1]);
        frame.render_widget(show_hidden, minor_blocks[0]);
        frame.render_widget(depth, minor_blocks[1]);

        let searched_list: List = self
            .list
            .iter()
            .map(Line::raw)
            .collect::<List>()
            .highlight_style(theme.highlight_style.style)
            .highlight_symbol(theme.highlight_style.symbol)
            .block(Block::bordered());

        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(searched_list, middle_block[1], &mut state);

        let instructions = Paragraph::new(vec![
            Line::from(vec![
                Span::raw("  [ Tab ] Cycle search fields   |   "),
                Span::raw("[ Enter ] Search       |   "),
                Span::raw("[ Space ] Toggle boxes    |   "),
                Span::raw("[ r ] Reset"),
            ]),
            Line::from(vec![
                Span::raw("  [ \u{f004d} \u{f0054} ] Increase/Decrease     |   "),
                Span::raw("[ \u{f005d} \u{f0045} ] Move in list   |   "),
                Span::raw("[ Esc ] Back to browser   |   "),
                Span::raw("[ f ] Move to selected"),
            ]),
        ])
        .block(Block::bordered());

        frame.render_widget(Clear, cons[2]);
        frame.render_widget(instructions, cons[2]);
    }

    fn handle_input(&mut self, key: ratatui::crossterm::event::KeyEvent) -> SearchScreenReturn {
        match key.code {
            KeyCode::Char(' ') => {
                if let SelectedField::Hidden = self.selected_field {
                    self.show_hidden = !self.show_hidden
                }
            }
            KeyCode::Char(c) => {
                if self.list.is_empty() {
                    if c != ' ' {
                        match self.selected_field {
                            SelectedField::Target => self.target.push(c),
                            SelectedField::Location => self.location.push(c),
                            _ => {}
                        }
                    }
                } else if c == 'f' {
                    return SearchScreenReturn::Path(
                        self.list
                            .get(self.selected)
                            .expect("There should be a path here")
                            .into(),
                    );
                } else if c == 'r' {
                    self.reset_search();
                } else if c == 'q' {
                    return SearchScreenReturn::Stop;
                }
            }
            KeyCode::Backspace => {
                if self.list.is_empty() {
                    match self.selected_field {
                        SelectedField::Target => {
                            self.target.pop();
                        }
                        SelectedField::Location => {
                            self.location.pop();
                        }
                        _ => {}
                    }
                }
            }

            KeyCode::Enter => self.search(),
            KeyCode::Esc => return SearchScreenReturn::Stop,
            KeyCode::Tab => self.cycle_fields(),

            KeyCode::Up => self.select_previous(),
            KeyCode::Down => self.select_next(),

            KeyCode::Left => {
                if let SelectedField::Depth = self.selected_field
                    && self.depth > 1
                {
                    self.depth -= 1;
                }
            }
            KeyCode::Right => {
                if let SelectedField::Depth = self.selected_field
                    && self.depth < 255
                {
                    self.depth += 1;
                }
            }
            _ => {}
        }

        SearchScreenReturn::None
    }
}

impl Default for SearchScreen {
    fn default() -> Self {
        Self {
            target: String::new(),
            location: String::new(),
            depth: 1,
            list: vec![],
            selected: 0,
            selected_field: SelectedField::Target,
            show_hidden: false,
        }
    }
}

impl SearchScreen {
    fn search(&mut self) {
        self.list = vec![];

        let path = if !self.location.is_empty() {
            PathBuf::from(
                &self.location.replace(
                    '~',
                    &dirs::home_dir()
                        .expect("You should have a home directory")
                        .display()
                        .to_string(),
                ),
            )
        } else {
            PathBuf::from("/")
        };

        let mut search = rust_search::SearchBuilder::default()
            .location(path)
            .search_input(&self.target)
            .depth(self.depth)
            .limit(2000)
            .ignore_case();

        if self.show_hidden {
            search = search.hidden();
        }

        self.list = search.build().collect();
        self.list.sort();
    }

    fn reset_search(&mut self) {
        self.depth = 1;
        self.target = String::new();
        self.location = String::new();
        self.show_hidden = false;
        self.selected_field = SelectedField::Target;
        self.list = vec![]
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

    fn cycle_fields(&mut self) {
        self.selected_field = match self.selected_field {
            SelectedField::Target => SelectedField::Location,
            SelectedField::Location => SelectedField::Hidden,
            SelectedField::Hidden => SelectedField::Depth,
            SelectedField::Depth => SelectedField::Target,
        }
    }
}
