use std::{fmt::Display, io::ErrorKind, path::PathBuf};

use infer::Type;

pub (crate) struct Entry<'a> {
    pub dir: PathBuf,
    pub file_type: TypeOption<'a>
}

impl Entry<'_> {
    pub fn get_file_type(&self) -> String {
        self.file_type.to_string()
    }
}

pub enum TypeOption<'a> {
    Directory,
    Type(Type),
    NotDetected,
    Custom(&'a str)
}

impl Display for TypeOption<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            TypeOption::Directory => "",
            TypeOption::Type(t) => t.mime_type(),
            TypeOption::NotDetected => "",
            TypeOption::Custom(c) => *c
        };
        write!(f, "{}", string)
    }
}

impl From<&PathBuf> for Entry<'_> {
    fn from(value: &PathBuf) -> Self {        
        Self { 
            dir: value.to_owned(), 
            file_type: {
                match infer::get_from_path(value) {
                    Ok(opt) => {
                        if let Some(t) = opt {
                            TypeOption::Type(t)
                        } else {
                            TypeOption::NotDetected
                        }
                    },
                    Err(err) => {
                        if let ErrorKind::IsADirectory = err.kind() {
                            TypeOption::Directory
                        } else {
                            TypeOption::Custom("could not load file type")
                        }
                    },
                }
            }
        }
    }
}