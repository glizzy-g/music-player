use slotmap::new_key_type;

use crate::model::release::ReleaseID;

new_key_type! {pub struct ArtistID;}

pub struct Artist {
    name: String,
    mbid: Option<String>,
    releases: Vec<ReleaseID>,
}

impl Artist {
    pub fn new(name: impl Into<String>, mbid: impl Into<Option<String>>) -> Self {
        Artist {
            name: name.into(),
            mbid: mbid.into(),
            releases: Vec::new(),
        }
    }
}

impl Artist {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn mbid(&self) -> Option<&str> {
        self.mbid.as_deref()
    }
}

impl Artist {
    pub fn add_release(&mut self, release_id: ReleaseID) {
        self.releases.push(release_id);
    }
}
