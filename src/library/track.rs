use std::path::PathBuf;

use slotmap::new_key_type;

new_key_type! { pub struct TrackID; }

pub struct Track{
    path: PathBuf,
    title: String
}

impl Track {
    pub fn new(path: PathBuf, title: impl Into<String>) -> Self {
        Track {
            path,
            title: title.into()
        }
    }
}

impl Track {
    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn title(&self) -> &str {
        &self.title
    }
}