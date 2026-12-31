use std::{io::Stdout, path::PathBuf};

use clap::Parser;
use color_eyre::{
    Result,
    eyre::{Context, ContextCompat},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::event::{self, Event, KeyEventKind},
};

use crate::{
    settings::Settings,
    ui::{
        browser::BrowserScreen,
        screen::{Screen, ScreenReturn},
    },
};

pub struct App {
    pub(crate) cli: Cli,
    pub(crate) screen: Vec<Box<dyn Screen>>,
    pub(crate) settings: Settings,
}

#[derive(clap::Parser, Debug)]
#[clap(version)]
pub(crate) struct Cli {
    #[arg()]
    path: Option<PathBuf>,
    #[arg(long)]
    settings_path: Option<PathBuf>,
}

impl App {
    pub fn new() -> Result<Self> {
        let mut cli = Cli::parse();

        // using .canonicalize() to get a full path, otherwise path selection freaks tf out 
        if let Some(path_buf) = cli.path {
            cli.path = Some(path_buf.canonicalize()?)
        }

        if let Some(path_buf) = cli.settings_path {
            cli.settings_path = Some(path_buf.canonicalize()?)
        }

        let settings = Settings::load(&cli.settings_path).wrap_err("Failed to load settings")?;

        let starting_path = match &cli.path {
            Some(p) => p,
            None => {
                if let Some(p) = &settings.filesystem.starting_path {
                    p
                } else {
                    &dirs::home_dir()
                        .wrap_err("You should have a configured $HOME or $HOME/.config directory")?
                }
            }
        };

        Ok(Self {
            screen: vec![Box::new(BrowserScreen::new(&settings, starting_path))],
            settings,
            cli,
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
                self.settings.save()?;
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
