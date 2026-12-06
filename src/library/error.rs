#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] ErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ErrorEnum {
    #[error("Error reading file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error reading metadata: {0}")]
    Metadata(#[from] id3::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self(ErrorEnum::Io(value))
    }
}

impl From<id3::Error> for Error {
    fn from(value: id3::Error) -> Self {
        Self(ErrorEnum::Metadata(value))
    }
}
