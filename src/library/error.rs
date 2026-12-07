use crate::metadata;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] ErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ErrorEnum {
    #[error("Error reading file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error reading metadata: {0}")]
    Metadata(#[from] metadata::error::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self(ErrorEnum::Io(value))
    }
}

impl From<metadata::error::Error> for Error {
    fn from(value: metadata::error::Error) -> Self {
        Self(ErrorEnum::Metadata(value))
    }
}
