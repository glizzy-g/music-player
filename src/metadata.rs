use mutagen_rs::id3::{self, load_id3};

use crate::metadata::error::Error;

pub mod error;

pub struct Metadata {
    tags: id3::tags::ID3Tags,
}

impl Metadata {
    pub fn new(path: &str) -> Result<Metadata, Error> {
        let metadata = Metadata {
            tags: load_id3(path)?.0,
        };

        Ok(metadata)
    }
}
