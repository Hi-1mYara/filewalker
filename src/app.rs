use std::{fs, io::Stdout, path::PathBuf};

use color_eyre::{Result, eyre::Context};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::event::{self, Event, KeyEventKind},
};
use serde::{Deserialize, Serialize};

use crate::ui::{
    browser::BrowserScreen,
    screen::{Screen, ScreenReturn},
};

pub const SETTINGS_FILE: &str = "/home/yara/Projects/rust/hobby/filewalker/settings.yml";

pub struct App {
    pub(crate) screen: Vec<Box<dyn Screen>>,
    pub(crate) settings: Settings,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct Settings {
    pub(crate) forbidden_paths: Vec<PathBuf>,
}

impl Settings {
    fn new() -> Result<Self> {
        let path = PathBuf::from(SETTINGS_FILE);

        let str = fs::read_to_string(&path)
            .wrap_err(format!("Could not read from {}", path.display()))?;

        Ok(yaml_serde::from_str(&str)?)
    }
}

impl App {
    pub fn new() -> Result<Self> {
        let settings = Settings::new().wrap_err("Failed to load settings")?;

        Ok(Self {
            screen: vec![Box::new(BrowserScreen::new())],
            settings,
        })
    }

    pub fn run(&mut self, mut terminal: Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
        loop {
            terminal.draw(|frame| {
                self.screen
                    .last()
                    .expect("there should be a screen to draw")
                    .draw(frame, &self.settings)
            })?;
            if self.handle_events()? {
                break;
            };
        }

        Ok(())
    }

    /// This code was made by PlatonNovikov for his project `wastelander` (GNU GPL v3 License),
    /// including the definition of the `Screen` trait
    pub fn handle_events(&mut self) -> Result<bool> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self
                    .screen
                    .last_mut()
                    .expect("there should be a screen to draw")
                    .handle_input(key_event, &mut self.settings)
                {
                    ScreenReturn::PushScreen(screen) => self.screen.push(screen),
                    ScreenReturn::ReplaceScreen(screen) => {
                        let _ = self.screen.pop();
                        self.screen.push(screen);
                    }
                    ScreenReturn::PopScreen => {
                        self.screen.pop();
                    }
                    ScreenReturn::Exit => return Ok(true),
                    ScreenReturn::None => {}
                }
            }
            _ => {}
        };
        Ok(false)
    }
}
