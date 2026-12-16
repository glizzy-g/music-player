use std::collections::{BTreeMap, HashMap};

use slotmap::SlotMap;

use crate::{Release, ReleaseID};

pub struct ReleaseStore {
    releases: SlotMap<ReleaseID, Release>,

    musicbrainz_id_index: HashMap<String, ReleaseID>,
    name_index: BTreeMap<String, ReleaseID>,
}

impl ReleaseStore {
    pub fn new() -> Self {
        Self {
            releases: SlotMap::<ReleaseID, Release>::with_key(),

            musicbrainz_id_index: HashMap::new(),
            name_index: BTreeMap::new(),
        }
    }
}

impl ReleaseStore {
    pub fn iter(&self) -> impl Iterator<Item = (ReleaseID, &Release)> {
        self.releases.iter()
    }
}

impl ReleaseStore {
    pub fn get(&self, id: ReleaseID) -> &Release {
        &self.releases[id]
    }

    pub fn get_mut(&mut self, id: ReleaseID) -> &mut Release {
        &mut self.releases[id]
    }

    pub fn add(&mut self, release: Release) -> ReleaseID {
        let mbid = release.mbid().map(|m| m.to_string());

        let name = release.name().to_string();

        let id = self.releases.insert(release);

        if let Some(mbid) = mbid {
            self.musicbrainz_id_index.insert(mbid, id);
        }

        self.name_index.insert(name, id);

        id
    }
}

impl ReleaseStore {
    pub fn by_mbid(&self, mbid: &str) -> Option<ReleaseID> {
        self.musicbrainz_id_index.get(mbid).copied()
    }

    pub fn by_name(&self, name: &str) -> Option<ReleaseID> {
        self.name_index.get(name).copied()
    }
}
