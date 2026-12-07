use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] ErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ErrorEnum {
    #[error("Failed to read ID3 tags: {0}")]
    Id3(#[from] mutagen_rs::common::error::MutagenError),
    #[error("path is not valid UTF-8: {0}")]
    PathNotUtf8(PathBuf),
}

impl From<mutagen_rs::common::error::MutagenError> for Error {
    fn from(value: mutagen_rs::common::error::MutagenError) -> Self {
        Self(ErrorEnum::Id3(value))
    }
}

impl From<PathBuf> for Error {
    fn from(value: PathBuf) -> Self {
        Self(ErrorEnum::PathNotUtf8(value))
    }
}
