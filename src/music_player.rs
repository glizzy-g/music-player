use std::{fs::File, path::Path, time::Duration};

use crate::{
    Artist, ArtistID,
    error::{PlaybackError, ScanError},
    library::Library,
    model::{
        release::{Release, ReleaseID},
        track::{Track, TrackID},
    },
    player::Player,
};

pub mod error;

pub struct MusicPlayer {
    player: Player,
    library: Library,

    currently_playing: Option<TrackID>,
}

impl MusicPlayer {
    pub fn new() -> Self {
        Self {
            player: Player::new(),
            library: Library::new(),
            currently_playing: None,
        }
    }
}

impl Default for MusicPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl MusicPlayer {
    pub fn is_playback_paused(&mut self) -> bool {
        self.player.is_paused()
    }

    pub fn toggle_playback(&mut self) {
        self.player.toggle_playback();
    }
}

impl MusicPlayer {
    pub fn tracks(&self) -> impl Iterator<Item = (TrackID, &Track)> {
        self.library.tracks()
    }

    pub fn releases(&self) -> impl Iterator<Item = (ReleaseID, &Release)> {
        self.library.releases()
    }

    pub fn artists(&self) -> impl Iterator<Item = (ArtistID, &Artist)> {
        self.library.artists()
    }
}

impl MusicPlayer {
    pub fn get_track(&self, id: TrackID) -> &Track {
        self.library.get_track(id)
    }

    pub fn get_tracks(
        &self,
        ids: impl IntoIterator<Item = TrackID>,
    ) -> impl Iterator<Item = (TrackID, &Track)> {
        self.library.get_tracks(ids)
    }

    pub fn get_release(&self, id: ReleaseID) -> &Release {
        self.library.get_release(id)
    }

    pub fn get_releases(
        &self,
        ids: impl IntoIterator<Item = ReleaseID>,
    ) -> impl Iterator<Item = (ReleaseID, &Release)> {
        self.library.get_releases(ids)
    }

    pub fn get_artist(&self, id: ArtistID) -> &Artist {
        self.library.get_artist(id)
    }

    pub fn get_artists(
        &self,
        ids: impl IntoIterator<Item = ArtistID>,
    ) -> impl Iterator<Item = (ArtistID, &Artist)> {
        self.library.get_artists(ids)
    }
}

impl MusicPlayer {
    pub fn currently_playing(&self) -> Option<TrackID> {
        self.currently_playing
    }

    pub fn position(&self) -> Duration {
        self.player.get_pos()
    }
}

impl MusicPlayer {
    pub fn scan(&mut self, path: impl AsRef<Path>) -> Result<(), ScanError> {
        self.library.scan(path)?;
        Ok(())
    }

    pub fn play_track(&mut self, track_id: TrackID) -> Result<(), PlaybackError> {
        let track = self.get_track(track_id);

        let file = File::open(track.path())?;

        self.player.clear();
        self.currently_playing = Some(track_id);
        self.player.load(file);
        self.player.play();

        Ok(())
    }
}
