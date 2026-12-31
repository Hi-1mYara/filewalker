use std::{fs, path::PathBuf};

use color_eyre::eyre::{Context, Result};
use serde::{Deserialize, Serialize};

pub const SETTINGS_FILE: &str = "data/settings.toml";

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct Settings {
    pub(crate) filesystem: FileSystemSettings,
    pub(crate) other: OtherSettings,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct FileSystemSettings {
    pub(crate) starting_path: Option<PathBuf>,
    pub(crate) forbidden_paths: Vec<PathBuf>,
    pub(crate) show_hidden_files: bool,
    pub(crate) obey_git_ignore: bool,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct OtherSettings {
    pub(crate) is_stupid_setting: Option<bool>,
}

impl Settings {
    pub fn load(path: Option<PathBuf>) -> Result<Self> {
        let path = match path {
            Some(p) => p,
            None => Self::settings_path(),
        };

        let str = fs::read_to_string(&path)
            .wrap_err(format!("Could not read from {}", path.display()))?;

        Ok(toml::from_str(&str)?)
    }

    pub fn save(&self) -> Result {
        let settings_str = toml::to_string_pretty(self)?;

        fs::write(Self::settings_path(), settings_str)?;

        Ok(())
    }

    pub fn settings_path() -> PathBuf {
        if cfg!(debug_assertions) {
            PathBuf::from("data/settings.toml")
        } else {
            let mut p = dirs::config_dir().expect("You should have a home directory");
            p.push("filewalker/settings.toml");
            p
        }
    }
}
