use std::{fs, path::PathBuf};

use clap::CommandFactory;
use clap_complete::{Shell, generate};
use color_eyre::eyre::{ContextCompat, Result, eyre};

use crate::BIN_NAME;

#[derive(clap::Parser, Debug, Clone)]
#[clap(version)]
pub(crate) struct Cli {
    #[arg()]
    pub(crate) path: Option<PathBuf>,
    #[arg(long)]
    pub(crate) settings_path: Option<PathBuf>,
    #[arg(long)]
    pub(crate) generate_completions: Option<Vec<Shell>>
}

impl Cli {
    pub(crate) fn generate_completions(shells: &Vec<Shell>) -> Result {
        for shell in shells {
            let path = match shell {
                Shell::Bash => {
                    dirs::data_local_dir()
                        .wrap_err("Local data directory could not be found!")?
                        .join(format!("bash-completion/completions/{}.bash", BIN_NAME))
                }
                Shell::Fish => {
                    dirs::config_dir()
                        .wrap_err("User's config directory `~/.config/` could not be found!")?
                        .join(format!("fish/completions/{}.fish", BIN_NAME))
                }
                _ => {
                    return Err(eyre!("{} is not a supported shell", shell));
                },
            };
    
            let mut buf: Vec<u8> = vec![];
    
            generate(*shell, &mut Cli::command(), BIN_NAME, &mut buf);
    
            fs::write(path, buf)?;
        }
    
        Ok(())
    }
}

