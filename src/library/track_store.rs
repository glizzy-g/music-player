use slotmap::SlotMap;

use crate::{Track, TrackID};

pub struct TrackStore {
    tracks: SlotMap<TrackID, Track>,
    // TODO: BTreeMap with duration key
}

impl TrackStore {
    pub fn new() -> Self {
        Self {
            tracks: SlotMap::<TrackID, Track>::with_key(),
        }
    }
}

impl TrackStore {
    pub fn iter(&self) -> impl Iterator<Item = (TrackID, &Track)> {
        self.tracks.iter()
    }
}

impl TrackStore {
    pub fn get(&self, id: TrackID) -> &Track {
        &self.tracks[id]
    }

    pub fn add(&mut self, track: Track) -> TrackID {
        self.tracks.insert(track)
    }
}
