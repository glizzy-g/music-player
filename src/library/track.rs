use std::path::PathBuf;

use slotmap::new_key_type;

new_key_type! { pub struct TrackID; }

pub struct Track {
    path: PathBuf,
    title: String,
    duration: Option<f32>,
}

impl Track {
    pub fn new(path: PathBuf, title: impl Into<String>, duration: Option<f32>) -> Self {
        Track {
            path,
            title: title.into(),
            duration,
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

    pub fn duration(&self) -> Option<f32> {
        self.duration
    }
}
