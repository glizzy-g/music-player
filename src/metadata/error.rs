use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] ErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ErrorEnum {
    #[error("Failed to parse id3 tags: {0}")]
    Id3(#[from] id3::Error),
    #[error("Failed to find mp3 file duration: {0}")]
    Mp3Duration(#[from] mp3_duration::MP3DurationError),
    #[error("path is not valid UTF-8: {0}")]
    PathNotUtf8(PathBuf),
}

impl From<id3::Error> for Error {
    fn from(value: id3::Error) -> Self {
        Self(ErrorEnum::Id3(value))
    }
}

impl From<mp3_duration::MP3DurationError> for Error {
    fn from(value: mp3_duration::MP3DurationError) -> Self {
        Self(ErrorEnum::Mp3Duration(value))
    }
}

impl From<PathBuf> for Error {
    fn from(value: PathBuf) -> Self {
        Self(ErrorEnum::PathNotUtf8(value))
    }
}
