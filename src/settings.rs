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
    pub(crate) forbidden_paths: Vec<PathBuf>,
    pub(crate) show_hidden_files: bool,
    pub(crate) obey_ignore: bool,
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct OtherSettings {
    pub(crate) is_stupid_setting: bool,
}

impl Settings {
    pub fn new() -> Result<Self> {
        let path = PathBuf::from(SETTINGS_FILE);

        let str = fs::read_to_string(&path)
            .wrap_err(format!("Could not read from {}", path.display()))?;

        Ok(toml::from_str(&str)?)
    }

    pub fn save(&self) -> Result {
        let settings_str = toml::to_string_pretty(self)?;

        fs::write(SETTINGS_FILE, settings_str)?;

        Ok(())
    }
}
