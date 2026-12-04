use std::path::PathBuf;

use slotmap::new_key_type;

new_key_type! { pub struct TrackID; }

pub struct Track{
    path: PathBuf
}

impl Track {
    pub fn new(path: PathBuf) -> Self {
        Track {
            path
        }
    }
}

impl Track {
    pub fn path(&self) -> &PathBuf {
        &self.path
    }
}