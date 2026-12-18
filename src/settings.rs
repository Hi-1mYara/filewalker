use std::{fs, path::PathBuf};

use color_eyre::eyre::{Context, Result};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, FromRepr};

pub const SETTINGS_FILE: &str = "/home/yara/Projects/rust/hobby/filewalker/settings.yml";

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) struct Settings {
    pub(crate) forbidden_paths: Vec<PathBuf>,
    pub(crate) is_stupid_setting: bool,
}

impl Settings {
    pub fn new() -> Result<Self> {
        let path = PathBuf::from(SETTINGS_FILE);

        let str = fs::read_to_string(&path)
            .wrap_err(format!("Could not read from {}", path.display()))?;

        Ok(yaml_serde::from_str(&str)?)
    }
}

#[derive(FromRepr, Debug, Display, EnumIter)]
pub enum Setting {
    #[strum(to_string = "Forbidden paths")]
    ForbiddenPaths,
    IsStupidSetting,
    Other2,
}
