use std::io::Stdout;

use anyhow::Result;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::event::{self, Event, KeyEventKind},
};

use crate::ui::{
    browser::BrowserScreen,
    screen::{Screen, ScreenReturn},
};

pub struct App {
    pub(crate) screen: Vec<Box<dyn Screen>>,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: vec![Box::new(BrowserScreen::new())],
        }
    }

    pub fn run(&mut self, mut terminal: Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
        loop {
            terminal.draw(|frame| {
                self.screen
                    .last()
                    .expect("there should be a screen to draw")
                    .draw(frame)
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
                    .handle_input(key_event)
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
