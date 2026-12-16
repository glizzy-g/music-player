use std::collections::{BTreeMap, HashMap};

use slotmap::SlotMap;

use crate::{Artist, ArtistID};

pub struct ArtistStore {
    artists: SlotMap<ArtistID, Artist>,

    musicbrainz_id_index: HashMap<String, ArtistID>,
    name_index: BTreeMap<String, ArtistID>,
}

impl ArtistStore {
    pub fn new() -> Self {
        Self {
            artists: SlotMap::<ArtistID, Artist>::with_key(),

            musicbrainz_id_index: HashMap::new(),
            name_index: BTreeMap::new(),
        }
    }
}

impl ArtistStore {
    pub fn iter(&self) -> impl Iterator<Item = (ArtistID, &Artist)> {
        self.artists.iter()
    }
}

impl ArtistStore {
    pub fn get(&self, id: ArtistID) -> &Artist {
        &self.artists[id]
    }

    pub fn get_mut(&mut self, id: ArtistID) -> &mut Artist {
        &mut self.artists[id]
    }

    pub fn add(&mut self, artist: Artist) -> ArtistID {
        let mbid = artist.mbid().map(|m| m.to_string());

        let name = artist.name().to_string();

        let id = self.artists.insert(artist);

        if let Some(mbid) = mbid {
            self.musicbrainz_id_index.insert(mbid, id);
        }

        self.name_index.insert(name, id);

        id
    }
}

impl ArtistStore {
    pub fn by_mbid(&self, mbid: &str) -> Option<ArtistID> {
        self.musicbrainz_id_index.get(mbid).copied()
    }

    pub fn by_name(&self, name: &str) -> Option<ArtistID> {
        self.name_index.get(name).copied()
    }
}
