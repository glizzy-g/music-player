use std::path::Path;

use mutagen_rs::mp3::MP3File;

use crate::metadata::error::Error;

pub mod error;

pub struct Metadata {
    file: AudioFile,
}

impl Metadata {
    pub fn new(path: impl AsRef<Path>) -> Result<Metadata, Error> {
        let metadata = Metadata {
            file: AudioFile::MP3(MP3File::open(
                path.as_ref()
                    .to_str()
                    .ok_or(Error::from(path.as_ref().to_path_buf()))?,
            )?),
        };

        Ok(metadata)
    }
}

impl Metadata {
    pub fn get(&self, tag: &str) -> Option<Vec<String>> {
        self.file.get(tag)
    }

    pub fn duration(&self) -> Option<f32> {
        self.file.duration()
    }

    pub fn title(&self) -> Option<Vec<String>> {
        self.file.title()
    }

    pub fn artist(&self) -> Option<Vec<String>> {
        self.file.artist()
    }

    pub fn album_artist(&self) -> Option<Vec<String>> {
        self.file.album_artist()
    }

    pub fn album(&self) -> Option<Vec<String>> {
        self.file.album()
    }
}

enum AudioFile {
    MP3(MP3File),
}

impl AudioFile {
    pub fn duration(&self) -> Option<f32> {
        match self {
            AudioFile::MP3(f) => Some(f.info.length as f32),
        }
    }

    pub fn get(&self, tag: &str) -> Option<Vec<String>> {
        match self {
            AudioFile::MP3(f) => {
                let tag = "TXXX:".to_string() + tag;
                let frame = f.tags.get(&tag);
                frame.map(|fr| fr.text_values())
            }
        }
    }

    pub fn title(&self) -> Option<Vec<String>> {
        match self {
            AudioFile::MP3(f) => {
                let frame = f.tags.get("TIT2");
                frame.map(|f| f.text_values())
            }
        }
    }

    pub fn artist(&self) -> Option<Vec<String>> {
        match self {
            AudioFile::MP3(f) => {
                let frame = f.tags.get("TPE1");
                frame.map(|f| f.text_values())
            }
        }
    }

    pub fn album_artist(&self) -> Option<Vec<String>> {
        match self {
            AudioFile::MP3(f) => {
                let frame = f.tags.get("TPE2");
                frame.map(|f| f.text_values())
            }
        }
    }

    pub fn album(&self) -> Option<Vec<String>> {
        match self {
            AudioFile::MP3(f) => {
                let frame = f.tags.get("TALB");
                frame.map(|f| f.text_values())
            }
        }
    }
}
