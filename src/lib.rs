mod library;
mod metadata;
mod player;

mod music_player;
pub use music_player::MusicPlayer;
pub use music_player::error;

mod model;
pub use model::artist::{Artist, ArtistID};
pub use model::release::{Release, ReleaseID};
pub use model::track::{Track, TrackID};
