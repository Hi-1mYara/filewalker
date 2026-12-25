use std::fs;

use color_eyre::Result;
use dirs;

/// Copy the contents of `data/settings.toml` to the appropriate location
fn main() -> Result {
    color_eyre::install()?;

    let settings_file = include_str!("data/settings.toml");
    
    let target_path = {
        let mut p = 
        dirs::config_dir().expect("Could not get location of the config directory");
        p.push("filewalker/settings.toml");
        p
    };

    let target_folder = {
        let mut p = target_path.clone();
        p.pop();
        p
    };
    
    fs::create_dir_all(target_folder)?;
    fs::write(target_path, settings_file)?;

    Ok(())
}