use std::collections::HashSet;

use slotmap::new_key_type;

use crate::model::{artist::ArtistID, track::TrackID};

new_key_type! {pub struct ReleaseID;}

pub struct Release {
    name: String,
    mbid: Option<String>,
    artists: HashSet<ArtistID>,
    tracks: HashSet<TrackID>,
}

impl Release {
    pub fn new(name: impl Into<String>, mbid: impl Into<Option<String>>) -> Self {
        Release {
            name: name.into(),
            mbid: mbid.into(),
            artists: HashSet::new(),
            tracks: HashSet::new(),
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

    pub fn tracks(&self) -> impl Iterator<Item = TrackID> {
        self.tracks.iter().copied()
    }
}

impl Release {
    pub fn add_artist(&mut self, artist_id: ArtistID) -> bool {
        self.artists.insert(artist_id)
    }

    pub fn add_track(&mut self, track_id: TrackID) -> bool {
        self.tracks.insert(track_id)
    }
}
