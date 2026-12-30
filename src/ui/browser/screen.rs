use std::{io, path::PathBuf, time::SystemTime};

use byte_unit::Byte;
use ignore::WalkBuilder;
use ratatui::{
    crossterm::event::{self, KeyCode},
    layout::{Alignment, Constraint, Layout},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListState, Paragraph, Wrap},
};

use crate::{
    filesystem::file::{Entry, TypeOption},
    settings::Settings,
    ui::{
        browser::search::{SearchScreen, SearchScreenReturn},
        screen::{Screen, ScreenReturn, SubScreen},
    },
};

pub(crate) struct BrowserScreen {
    pub(crate) dir: PathBuf,
    pub(crate) entries: Vec<Entry>,
    pub(crate) selected: usize,
    pub(crate) submenu: Option<Box<dyn SubScreen<SearchScreenReturn>>>,
}

impl Screen for BrowserScreen {
    fn draw(&self, frame: &mut ratatui::prelude::Frame, settings: &Settings) {
        let theme = settings.theme.get_theme();

        let cons = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(4),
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
            Constraint::Fill(3),
            Constraint::Fill(1),
            Constraint::Fill(2),
        ])
        .split(cons[1]);

        let list = if !self.entries.is_empty() {
            self.entries
                .iter()
                .map(|entry| Span::raw(entry.to_string()))
                .collect::<List>()
                .highlight_style(theme.highlight_style.style)
                .highlight_symbol(theme.highlight_style.symbol)
        } else {
            List::new([" This directory is empty"])
        }
        .block(Block::default().borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM));

        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, list_parts[0], &mut state);

        let type_list = &self
            .entries
            .iter()
            .map(|entry| {
                Line::raw(if entry.is_dir() {
                    String::from("")
                } else {
                    format!("{:.2}", entry.size)
                })
                .alignment(Alignment::Right)
            })
            .collect::<List>()
            .highlight_style(theme.highlight_style.style)
            .block(Block::default().borders(Borders::RIGHT | Borders::TOP | Borders::BOTTOM));

        frame.render_stateful_widget(type_list, list_parts[1], &mut state);

        let instructions = Paragraph::new(vec![
            Line::from(vec![
                Span::raw("  [ Esc / q ] Quit   |   "),
                Span::raw("[ \u{f0054} ] Move to selected   |   "),
                Span::raw("[ \u{f004d} ] Move to parent     |   "),
                Span::raw("[ s ] Search         |   "),
                Span::raw("[ h ] Toggle hidden files "),
            ]),
            Line::from(vec![
                Span::raw("  [ f ] Open         |   "),
                Span::raw("[ g ] Toggle .gitignore  |   "),
                Span::raw("[ \u{f005d} \u{f0045} ] Move in list     |   "),
                Span::raw("[ w ] Move to HOME "),
            ]),
        ])
        .block(Block::bordered());

        frame.render_widget(instructions, cons[2]);

        // feels kinda meandering, but the following code is what I am doing
        {
            let metadata = match self.entries.get(self.selected) {
                Some(entry) => entry.dir.metadata().ok(),
                None => None,
            };

            let (created, modified) = if let Some(metadata) = metadata {
                (
                    prettify_system_time(metadata.created()),
                    prettify_system_time(metadata.modified()),
                )
            } else {
                ("Unknown".into(), "Unknown".into())
            };

            let name = match self.entries.get(self.selected) {
                Some(entry) => match entry.file_name() {
                    Some(n) => n.display().to_string(),
                    None => "Unknown".to_string(),
                },
                None => "Unknown".to_string(),
            };

            let file_type = match self.entries.get(self.selected) {
                Some(entry) => entry.file_type().to_string(),
                None => "Unknown".to_string(),
            };

            let size = match self.entries.get(self.selected) {
                Some(e) => e.size,
                None => Byte::get_appropriate_unit(&Byte::from_u64(0), byte_unit::UnitType::Binary),
            };

            // Display of metadata
            let metadata_layout = Layout::vertical([
                Constraint::Length(5),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
            ])
            .split(list_parts[2]);

            let name_block = Paragraph::new(name)
                .block(Block::bordered().title("Name"))
                .wrap(Wrap { trim: false });
            frame.render_widget(name_block, metadata_layout[0]);

            let type_block = Paragraph::new(file_type).block(Block::bordered().title("Type"));
            frame.render_widget(type_block, metadata_layout[1]);

            let modified_block =
                Paragraph::new(modified).block(Block::bordered().title("Modified"));
            frame.render_widget(modified_block, metadata_layout[2]);

            let created_block = Paragraph::new(created).block(Block::bordered().title("Created"));
            frame.render_widget(created_block, metadata_layout[3]);

            let size_block =
                Paragraph::new(format!("{size:.2}",)).block(Block::bordered().title("Size"));
            frame.render_widget(size_block, metadata_layout[4]);
        }

        if let Some(sub_screen) = &self.submenu {
            sub_screen.draw(frame, settings);
        }
    }

    fn handle_input(&mut self, key: event::KeyEvent, settings: &mut Settings) -> ScreenReturn {
        let mut result = ScreenReturn::None;

        if let Some(sub_screen) = &mut self.submenu {
            match sub_screen.handle_input(key) {
                SearchScreenReturn::Stop => self.submenu = None,
                SearchScreenReturn::Path(p) => {
                    self.dir = p.clone();
                    self.dir.pop();
                    self.submenu = None;
                    self.entries = Self::get_dirs(&self.dir, settings);
                    self.selected = self
                        .entries
                        .iter()
                        .position(|x| x.dir == p)
                        .expect("This path should exist");
                }
                SearchScreenReturn::None => {}
            }
        } else {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => result = ScreenReturn::Exit,
                KeyCode::Left => self.move_to_parent(settings),
                KeyCode::Right => self.move_to_child(settings),
                KeyCode::Up => self.select_previous(),
                KeyCode::Down => self.select_next(),
                KeyCode::Char('h') => self.toggle_hidden(settings),
                KeyCode::Char('g') => self.toggle_git_ignore(settings),
                KeyCode::Char('w') => self.go_home(settings),
                KeyCode::Char('s') => self.search(),
                KeyCode::Char('f') => self.open_file(),
                _ => result = ScreenReturn::None,
            }
        }

        result
    }
}

// Very modified version of steffahn's code from the Rust forums
// https://users.rust-lang.org/t/how-to-get-year-month-day-etc-from-systemtime/84588/2

/// Function to get a prettier version of a SystemTime, returns `"Unknown"` on any error
fn prettify_system_time(t: io::Result<SystemTime>) -> String {
    const UNKNOWN_STR: &str = "Unknown";

    let t = match t {
        Ok(ok) => ok,
        Err(_) => return UNKNOWN_STR.to_string(),
    };

    let utc = time::OffsetDateTime::UNIX_EPOCH
        + match time::Duration::try_from(match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(ok) => ok,
            Err(_) => return UNKNOWN_STR.to_string(),
        }) {
            Ok(ok) => ok,
            Err(_) => return UNKNOWN_STR.to_string(),
        };
    if utc == std::time::UNIX_EPOCH {
        return UNKNOWN_STR.to_string();
    }

    let local = utc.to_offset(match time::UtcOffset::local_offset_at(utc) {
        Ok(ok) => ok,
        Err(_) => return UNKNOWN_STR.to_string(),
    });

    match local.format(time::macros::format_description!(
        "[hour]:[minute]:[second] [day] [month repr:long] [year]"
    )) {
        Ok(str) => str,
        Err(_) => UNKNOWN_STR.to_string(),
    }
}

impl BrowserScreen {
    pub(crate) fn new(settings: &Settings) -> Self {
        let home_dir = if let Some(home_dir) = dirs::home_dir() {
            home_dir
        } else {
            PathBuf::from("/")
        };

        Self {
            dir: home_dir.clone(),
            selected: 0,
            entries: Self::get_dirs(&home_dir, settings),
            submenu: None,
        }
    }

    fn move_to_parent(&mut self, settings: &Settings) {
        self.dir.pop();
        self.entries = Self::get_dirs(&self.dir, settings);

        self.selected = 0;
    }

    fn move_to_child(&mut self, settings: &Settings) {
        let selected = match self.entries.get(self.selected) {
            Some(e) => e,
            None => return,
        };

        if let TypeOption::Err(_) = selected.file_type() {
            return;
        }

        if self.can_move(selected, settings) {
            self.dir = selected.dir().to_owned();
            self.entries = Self::get_dirs(&self.dir, settings);
            self.selected = 0;
        }
    }

    /// toggles the showing of hidden files
    fn toggle_hidden(&mut self, settings: &mut Settings) {
        settings.filesystem.show_hidden_files = !settings.filesystem.show_hidden_files;

        self.selected = 0;
        self.entries = Self::get_dirs(&self.dir, settings);
    }

    /// toggles obeying of `.gitignore` filess
    fn toggle_git_ignore(&mut self, settings: &mut Settings) {
        settings.filesystem.obey_git_ignore = !settings.filesystem.obey_git_ignore;

        self.selected = 0;
        self.entries = Self::get_dirs(&self.dir, settings);
    }

    /// Gets a vector containing all the files and directories in
    /// the current directory
    fn get_dirs(dir: &PathBuf, settings: &Settings) -> Vec<Entry> {
        let mut w = WalkBuilder::new(dir)
            .max_depth(Some(1))
            // Have to invert here because `.hidden()`
            // enables ignoring of hidden files, it does not enable
            // the showing of hidden files. It's really
            // counterintuitive man who tf wrote that
            .hidden(!settings.filesystem.show_hidden_files)
            .git_ignore(settings.filesystem.obey_git_ignore)
            .build()
            .flatten()
            .map(|x| Entry::from(x.path()))
            .collect::<Vec<Entry>>();

        // Sorting by directory, directory first, then files and such
        w.sort_by_key(|x| (!x.is_dir(), x.dir.clone()));
        // removes the current directory
        if let Some(position) = w.iter().position(|x| x.dir() == dir) {
            w.remove(position);
        }

        w
    }

    // Checks if the selected entry can be moved to, including the
    fn can_move(&self, dir: &Entry, settings: &Settings) -> bool {
        dir.is_dir() &&
            // no clue how this one works but it does
            !settings.filesystem.forbidden_paths.contains(dir.dir())
    }

    /// Attemps to set the current directory to the user's
    /// home directory
    fn go_home(&mut self, settings: &Settings) {
        if let Some(home_dir) = dirs::home_dir() {
            self.dir = home_dir;
            self.selected = 0;
            self.entries = Self::get_dirs(&self.dir, settings)
        }
    }

    // Select the next entry, with loopback from the last entry
    fn select_next(&mut self) {
        if self.entries.len() <= 1 {
            return;
        }
        // loop to the first entry when going forward from the last
        if self.selected == self.entries.len() - 1 {
            self.selected = 0;
        } else {
            self.selected += 1;
        }
    }

    // Select the previous entry, with loopback from the first entry
    fn select_previous(&mut self) {
        if self.entries.len() <= 1 {
            return;
        }
        // loop to the last entry when going back from the first
        if self.selected == 0 {
            self.selected = self.entries.len() - 1;
        } else {
            self.selected -= 1;
        }
    }

    fn search(&mut self) {
        self.submenu = Some(Box::new(SearchScreen::default()))
    }

    fn open_file(&self) {
        let path = match self.entries.get(self.selected) {
            Some(p) => &p.dir,
            None => return,
        };

        let _ = opener::open(path);
    }
}
