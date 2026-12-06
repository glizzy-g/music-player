#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(#[from] ErrorEnum);

#[derive(Debug, thiserror::Error)]
enum ErrorEnum {
    #[error("Failed to read ID3 tags: {0}")]
    Id3(#[from] mutagen_rs::common::error::MutagenError),
}

impl From<mutagen_rs::common::error::MutagenError> for Error {
    fn from(value: mutagen_rs::common::error::MutagenError) -> Self {
        Self(ErrorEnum::Id3(value))
    }
}
