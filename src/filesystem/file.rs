use std::{
    fmt::Display,
    fs::{self, File},
    io::{self, ErrorKind, Read, read_to_string},
    path::{Path, PathBuf},
};

use infer::Type;

#[derive(Debug)]
pub(crate) struct Entry {
    pub(crate) dir: PathBuf,
    file_type: TypeOption,
}

impl Entry {
    pub fn file_type(&self) -> String {
        self.file_type.to_string()
    }

    pub fn is_dir(&self) -> bool {
        self.dir.is_dir()
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }

    pub fn file_name(&self) -> Option<&std::ffi::OsStr> {
        self.dir.file_name()
    }
}

#[derive(Debug)]
pub enum TypeOption {
    Directory,
    Type(Type),
    NotDetected,
    Custom(String),
}

impl Display for TypeOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            TypeOption::Directory => "dir",
            TypeOption::Type(t) => t.extension(),
            TypeOption::NotDetected => "",
            TypeOption::Custom(c) => c,
        };
        write!(f, "{}", string)
    }
}

impl Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let last_bit = match self.file_name() {
            Some(name) => name.display().to_string(),
            None => String::from(".."),
        };

        let str = if self.is_dir() {
            format!("{}/", last_bit)
        } else {
            last_bit
        };

        write!(f, "{}", str)
    }
}

impl From<&PathBuf> for Entry {
    fn from(value: &PathBuf) -> Self {
        Self {
            dir: value.to_owned(),
            file_type: get_file_type(value),
        }
    }
}

impl From<&Path> for Entry {
    fn from(value: &Path) -> Self {
        Self::from(&value.to_path_buf())
    }
}

fn get_file_type(path: &PathBuf) -> TypeOption {
    match infer::get_from_path(path) {
        Ok(opt) => {
            if let Some(t) = opt {
                TypeOption::Type(t)
            } else {
                if let Some(extension) = path.extension() {
                    TypeOption::Custom(extension.display().to_string())
                } else if is_text_file(path) {
                    TypeOption::Custom(String::from("text"))
                } else {
                    TypeOption::NotDetected
                }
            }
        }
        Err(err) => {
            if let ErrorKind::IsADirectory = err.kind() {
                TypeOption::Directory
            } else {
                TypeOption::Custom("load err".to_string())
            }
        }
    }
}

fn is_text_file(path: &PathBuf) -> bool {
    let mut buf: &[u8] = &[0, 32];

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };

    read_to_string(buf).is_ok()
}
