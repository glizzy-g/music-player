use crate::metadata;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct ScanError(#[from] ScanErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ScanErrorEnum {
    #[error("Error reading file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error parsing track: {0}")]
    TrackParse(#[from] TrackParseError),
}

impl From<std::io::Error> for ScanError {
    fn from(value: std::io::Error) -> Self {
        Self(ScanErrorEnum::Io(value))
    }
}

impl From<TrackParseError> for ScanError {
    fn from(value: TrackParseError) -> Self {
        Self(ScanErrorEnum::TrackParse(value))
    }
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct TrackParseError(#[from] TrackParseErrorEnum);

#[derive(Debug, thiserror::Error)]
enum TrackParseErrorEnum {
    #[error("Error reading file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error reading metadata: {0}")]
    Metadata(#[from] metadata::error::Error),
}

impl From<std::io::Error> for TrackParseError {
    fn from(value: std::io::Error) -> Self {
        Self(TrackParseErrorEnum::Io(value))
    }
}

impl From<metadata::error::Error> for TrackParseError {
    fn from(value: metadata::error::Error) -> Self {
        Self(TrackParseErrorEnum::Metadata(value))
    }
}
