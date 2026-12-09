use std::{path::PathBuf, time::Duration};

use slotmap::new_key_type;

new_key_type! { pub struct TrackID; }

pub struct Track {
    path: PathBuf,
    title: String,
    duration: Duration,
}

impl Track {
    pub fn new(path: PathBuf, title: impl Into<String>, duration: impl Into<Duration>) -> Self {
        Track {
            path,
            title: title.into(),
            duration: duration.into(),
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

    pub fn duration(&self) -> Duration {
        self.duration
    }
}
