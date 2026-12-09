use slotmap::new_key_type;

use crate::model::{artist::ArtistID, track::TrackID};

new_key_type! {pub struct ReleaseID;}

pub struct Release {
    name: String,
    mbid: Option<String>,
    artists: Vec<ArtistID>,
    tracks: Vec<TrackID>,
}

impl Release {
    pub fn new(name: impl Into<String>, mbid: impl Into<Option<String>>) -> Self {
        Release {
            name: name.into(),
            mbid: mbid.into(),
            artists: Vec::new(),
            tracks: Vec::new(),
        }
    }
}

impl Release {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn mbid(&self) -> Option<&str> {
        self.mbid.as_deref()
    }
}

impl Release {
    pub fn add_artist(&mut self, artist_id: ArtistID) {
        self.artists.push(artist_id);
    }

    pub fn get_tracks(&self) -> &Vec<TrackID> {
        &self.tracks
    }

    pub fn add_track(&mut self, track_id: TrackID) {
        self.tracks.push(track_id);
    }
}
