#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct ScanError(#[from] ScanErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ScanErrorEnum {
    #[error("Error scanning directory: {0}")]
    Scan(#[from] crate::library::error::ScanError),
}

impl From<crate::library::error::ScanError> for ScanError {
    fn from(value: crate::library::error::ScanError) -> Self {
        Self(ScanErrorEnum::Scan(value))
    }
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct PlaybackError(#[from] PlaybackErrorEnum);

#[derive(Debug, thiserror::Error)]
enum PlaybackErrorEnum {
    #[error("Error loading file: {0}")]
    Io(#[from] std::io::Error),
}

impl From<std::io::Error> for PlaybackError {
    fn from(value: std::io::Error) -> Self {
        Self(PlaybackErrorEnum::Io(value))
    }
}
