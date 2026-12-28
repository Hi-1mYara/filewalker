use std::{
    error::Error,
    fmt::Display,
    io::ErrorKind,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use byte_unit::AdjustedByte;
use infer::Type;

const NO_ICON: &str = " ";

/// Collection of data for an entry in the filesystem,
/// containing its path and file type
#[derive(Debug)]
pub(crate) struct Entry {
    pub(crate) dir: PathBuf,
    file_type: TypeOption,
    pub(crate) size: AdjustedByte,
}

impl Entry {
    pub fn get_file_icon(&self) -> &str {
        match &self.file_type {
            TypeOption::Directory => "\u{f114}",
            TypeOption::NotDetected => NO_ICON,
            TypeOption::Type(t) => get_icon(t.extension()),
            TypeOption::Custom(t) => match t {
                Some(str) => get_icon(str),
                None => NO_ICON,
            },
            TypeOption::Err(_) => "\u{e654}",
        }
    }

    pub fn file_type(&self) -> &TypeOption {
        &self.file_type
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
    Err(Box<dyn Error>),
}

impl Display for TypeOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            TypeOption::Directory => "dir",
            TypeOption::Type(t) => t.extension(),
            TypeOption::NotDetected => " ",
            TypeOption::Custom(c) => match c {
                Some(ext) => ext,
                None => "text",
            },
            TypeOption::Err(err) => &err.to_string(),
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
            size: {
                byte_unit::Byte::from_u64(if let Ok(metadata) = value.metadata() {
                    metadata.size()
                } else {
                    0
                })
                .get_appropriate_unit(byte_unit::UnitType::Binary)
            },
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
            if let Some(extension) = path.extension()
                && extension
                    .to_str()
                    .expect("file extention should convert cleanly")
                    .parse::<u32>()
                    .is_err()
            {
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
                TypeOption::Err(Box::new(err))
            }
        }
    }
}

/// Uses nerd_fonts: https://www.nerdfonts.com/cheat-sheet
fn get_icon(ext: &str) -> &str {
    const EXECUTABLE_ICON: &str = "\u{f0675}";

    // convert to lowercase to avoid having to check
    // for "JPG" vs "jpg" and the like
    let ext = ext.to_lowercase();
    let ext = ext.as_str();

    match ext {
        "iso" => "\u{ede9}",
        "sig" => "\u{ee7f}",
        "blend" => NO_ICON,

        "html" | "htm" => "\u{e919}",
        "sqlite" | "sql" => "\u{e8b0}",
        "c" => "\u{e61e}",
        "cpp" => "\u{e61d}",
        "cs" => "\u{e7b2}",
        "h" => "\u{e61e}",
        "rs" => "\u{e7a8}",
        "csproj" => "\u{e70c}",
        "py" => "\u{ec39}",
        "gd" => "\u{e7ee}",
        "jar" => "\u{e738}",

        "dat" => NO_ICON,
        "xml" => "\u{f05c0}",
        "json" => NO_ICON,
        "config" => NO_ICON,
        "info" => "\u{e66a}",
        "txt" | "text" => "\u{f09a8}",
        "toml" => "\u{e6b2}",

        "odt" => NO_ICON,
        "pdf" => "\u{f1c1}",
        "docx" => "\u{e6a5}",
        "pptx" => "\u{f1390}",
        "xlsx" => "\u{f138f}",

        "3ds" => NO_ICON,
        "godot" => NO_ICON,

        "jpeg" | "jpg" | "png" | "avif" => "\u{f03e}",
        "svg" => "\u{e698}",
        "gif" => "\u{f0d78}",

        "zip" => "\u{f410}",

        "exe" => EXECUTABLE_ICON,
        "AppImage" => EXECUTABLE_ICON,
        "com" => EXECUTABLE_ICON,
        "bat" => EXECUTABLE_ICON,
        "msi" => EXECUTABLE_ICON,
        "elf" => EXECUTABLE_ICON,
        _ => NO_ICON,
    }
}
