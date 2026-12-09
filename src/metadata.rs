use std::{path::Path, time::Duration};

use id3::TagLike;

use crate::metadata::error::Error;

pub mod error;

pub struct Metadata {
    file: AudioFile,
}

impl Metadata {
    pub fn new(path: impl AsRef<Path>) -> Result<Metadata, Error> {
        let metadata = Metadata {
            file: AudioFile::MP3(MP3File {
                tag: id3::Tag::read_from_path(&path)?,
                duration: mp3_duration::from_path(&path)?,
            }),
        };

        Ok(metadata)
    }
}

impl Metadata {
    pub fn get(&self, tag: &str) -> Option<impl Iterator<Item = &str>> {
        self.file.get(tag)
    }

    pub fn duration(&self) -> Option<Duration> {
        self.file.duration()
    }
}

enum AudioFile {
    MP3(MP3File),
}

impl AudioFile {
    pub fn duration(&self) -> Option<Duration> {
        match self {
            AudioFile::MP3(f) => Some(f.duration),
        }
    }

    pub fn get(&self, tag: &str) -> Option<impl Iterator<Item = &str>> {
        match self {
            AudioFile::MP3(f) => {
                let frame = f.tag.get(tag)?;
                frame.content().text_values()
            }
        }
    }
}

struct MP3File {
    pub tag: id3::Tag,
    pub duration: Duration,
}
