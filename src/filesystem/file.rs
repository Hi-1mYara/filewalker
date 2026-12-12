use std::{
    fmt::Display,
    fs::{self, File},
    io::{self, ErrorKind, Read, read_to_string},
    path::{Path, PathBuf},
};

use infer::Type;

const NO_ICON: &str = " ";

#[derive(Debug)]
pub(crate) struct Entry {
    pub(crate) dir: PathBuf,
    file_type: TypeOption,
}

impl Entry {
    pub fn get_file_icon(&self) -> &str {
        match &self.file_type {
            TypeOption::Directory => "\u{f114}",
            TypeOption::NotDetected => NO_ICON,
            TypeOption::Type(t) => get_icon(t.extension()),
            TypeOption::Custom(t) => {
                match t {
                    Some(str) => get_icon(str),
                    None => NO_ICON,
                }
            },
            TypeOption::Err(err) => "\u{e654}",
        }
    }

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
    Custom(Option<String>),
    Err(String)
}

impl Display for TypeOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            TypeOption::Directory => "dir",
            TypeOption::Type(t) => t.extension(),
            TypeOption::NotDetected => " ",
            TypeOption::Custom(c) => {
                match c {
                    Some(ext) => ext,
                    None => "text",
                }
            },
            TypeOption::Err(err) => err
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

        write!(f, "{} {}", self.get_file_icon(), str)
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
            if let Some(extension) = path.extension() && extension.to_str().unwrap().parse::<u32>().is_err() {
                TypeOption::Custom(Some(extension.display().to_string()))
            } else {
                if let Some(t) = opt {
                    TypeOption::Type(t)
                } else {
                    TypeOption::NotDetected
                }
            }
        }
        Err(err) => {
            if let ErrorKind::IsADirectory = err.kind() {
                TypeOption::Directory
            } else {
                TypeOption::Err("load err".to_string())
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

fn get_icon(ext: &str) -> &str {
    match ext {
        "iso" => NO_ICON,
        "sig" => NO_ICON,
        "blend" => NO_ICON,
        
        "html" | "htm" => NO_ICON,
        "sqlite" | "sql" => NO_ICON,
        "h" => NO_ICON,
        "rs" => "\u{e7a8}",
        "csproj" => NO_ICON,
        "py" => NO_ICON,
        "gd" => NO_ICON,
        "jar" => NO_ICON,
        
        "dat" => NO_ICON,
        "xml" => NO_ICON,
        "json" => NO_ICON,
        "config" => NO_ICON,
        "info" => NO_ICON,
        
        "odt" => NO_ICON,
        "pdf" | "Pdf" => NO_ICON,
        "docx" => "\u{e6a5}",
        "pptx" => NO_ICON,
        "xlsx" => NO_ICON,

        "3ds" => NO_ICON,
        "godot" => NO_ICON,
        
        "jpeg" => NO_ICON,
        "png" => NO_ICON,
        "avif" => NO_ICON,

        "zip" => NO_ICON,

        "exe" => NO_ICON,
        "AppImage" => NO_ICON,
        "com" => NO_ICON,
        "bat" => NO_ICON,
        "msi" => NO_ICON,
        _ => NO_ICON,
    }
}
