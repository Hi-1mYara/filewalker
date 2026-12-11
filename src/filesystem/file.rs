use std::{fs::{FileType, Metadata}, path::PathBuf};

use pure_magic::{MagicDb, MagicSource};

#[derive(Debug, Default)]
pub (crate) struct Entry {
    pub dir: PathBuf,
    pub file_type: Option<String>
}

impl Entry {
    pub fn get_file_icon(&self) -> String {
        if let Some(file) = &self.file_type {
            file.to_owned()
        } else {
            String::new()
        }
    }
}

impl From<&PathBuf> for Entry {
    fn from(value: &PathBuf) -> Self {
        let mut db = MagicDb::new();
        // Create a MagicSource from a file
        let rust_magic = if let Ok(open) = MagicSource::open(value) {
            open
        } else {
            return Entry::default();
        };
        db.load(rust_magic);

        // Detect file type
        let magic = db.first_magic_file("src/lib.rs").unwrap();
        
        Self { dir: value.clone(), file_type: Some(magic.message()) }
    }
}