use std::{fs::read_dir, path::PathBuf};

use id3::{Tag, TagLike};
use slotmap::SlotMap;

use crate::library::{
    artist::{Artist, ArtistID},
    release::{Release, ReleaseID},
    track::{Track, TrackID},
};

pub mod artist;
pub mod release;
pub mod track;

/// A music library, generally corresponding to a root folder.
///
/// # Fields
///
/// - `tracks` (`Vec<Track>`) - Tracks contained in this library.
/// - `releases` (`Vec<Release>`) - Releases (e.g. albums, singles, etc) in this library.
/// - `artists` (`Vec<Artist>`) - Artists in this library.
pub struct Library {
    tracks: SlotMap<TrackID, Track>,
    releases: SlotMap<ReleaseID, Release>,
    artists: SlotMap<ArtistID, Artist>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Id3(#[from] id3::Error),
}

impl Library {
    /// Constructor for library.
    ///
    /// # Returns
    ///
    /// - `Self` - Returns an empty library.
    pub fn new() -> Self {
        Library {
            tracks: SlotMap::<TrackID, Track>::with_key(),
            releases: SlotMap::<ReleaseID, Release>::with_key(),
            artists: SlotMap::<ArtistID, Artist>::with_key(),
        }
    }
}

impl Default for Library {
    fn default() -> Self {
        Self::new()
    }
}

impl Library {
    pub fn scan(&mut self, path: &PathBuf) -> Result<(), Error> {
        let dir_entries = read_dir(path)?;
        for entry in dir_entries {
            let entry = entry?;

            if entry.file_type()?.is_dir() {
                self.scan(&entry.path())?;
            } else if entry.file_type()?.is_file()
                && entry.path().extension().is_some_and(|ext| ext == "mp3")
            {
                self.add_track(entry.path())?;
            }
        }

        Ok(())
    }
}

impl Library {
    /// Get a Track by ID.
    ///
    /// # Returns
    ///
    /// - `&Track` - An immutable reference to the Track associated with the given ID.
    pub fn get_track(&self, track_id: TrackID) -> &Track {
        &self.tracks[track_id]
    }

    /// Gets a list of tracks in this library.
    ///
    /// # Returns
    ///
    /// - `Vec<&Track>` - The tracks associated with this library.
    pub fn get_tracks(&self) -> Vec<(TrackID, &Track)> {
        self.tracks.iter().collect()
    }

    /// Adds a track to the library from disk, matching to release, artist, etc.
    ///
    /// # Returns
    ///
    /// - `Result<TrackID, std::io::Error>` - The ID of the added track, or an error.
    ///
    /// # Errors
    ///
    /// Propagates errors from PathBuf::canonicalize() (i.e. path does not exist or other such errors).
    ///
    pub fn add_track(&mut self, path: PathBuf) -> Result<TrackID, Error> {
        let tag = Tag::read_from_path(&path)?;

        let title = tag.title().unwrap_or("Unknown Track");

        let track = Track::new(path, title);
        let track_id = self.tracks.insert(track);

        // Find release, or create if needed.
        let release_id = match Library::get_release_by_tag(self, &tag) {
            Some(id) => id,
            None => self.add_release(tag.album().unwrap_or("Unknown Album")),
        };
        self.releases[release_id].add_track(track_id);

        // Match Artist
        let artist_id = match Library::get_artist_by_tag(self, &tag) {
            Some(id) => id,
            None => self.add_artist(
                tag.album_artist()
                    .unwrap_or_else(|| tag.artist().unwrap_or("Unknown Artist")),
            ),
        };
        self.artists[artist_id].add_release(release_id);

        Ok(track_id)
    }

    pub fn get_releases(&self) -> Vec<(ReleaseID, &Release)> {
        self.releases.iter().collect()
    }

    pub fn get_release(&self, release_id: ReleaseID) -> &Release {
        &self.releases[release_id]
    }

    pub fn add_release(&mut self, name: impl Into<String>) -> ReleaseID {
        let release = Release::new(name);
        self.releases.insert(release)
    }

    pub fn get_artists(&self) -> Vec<(ArtistID, &Artist)> {
        self.artists.iter().collect()
    }

    pub fn get_artist(&self, artist_id: ArtistID) -> &Artist {
        &self.artists[artist_id]
    }

    pub fn add_artist(&mut self, name: impl Into<String>) -> ArtistID {
        let artist = Artist::new(name);
        self.artists.insert(artist)
    }
}

impl Library {
    /// Finds an artist from an id3v2 tag.
    ///
    /// # Returns
    ///
    /// - `Option<ArtistID>` - Some(ArtistID) of the tag's artist, or None if no match could be found.
    fn get_artist_by_tag(&self, tag: &Tag) -> Option<ArtistID> {
        // Match MusicBrainz Artist Id
        if let Some(mbid) = tag.get("TXXX:MusicBrainz Album Artist Id") {
            for artist in self.artists.iter() {
                if Some(mbid.content().text()) == Some(artist.1.mbid()) {
                    return Some(artist.0);
                }
            }
        }

        // Match artist tag
        if let Some(album_artist) = tag.album_artist().or_else(|| tag.artist()) {
            for artist in self.artists.iter() {
                if album_artist == artist.1.name() {
                    return Some(artist.0);
                }
            }
        }

        None
    }

    /// Finds a release from an id3v2 tag.
    ///
    /// # Returns
    ///
    /// - `Option<ArtistID>` - Some(ReleaseID) of the tag's release, or None if no match could be found.
    fn get_release_by_tag(&self, tag: &Tag) -> Option<ReleaseID> {
        // Match MusicBrainz Album Id
        if let Some(mbid) = tag.get("TXXX:MusicBrainz Album Id") {
            for release in self.releases.iter() {
                if Some(mbid.content().text()) == Some(release.1.mbid()) {
                    return Some(release.0);
                }
            }
        };

        // Match album tag
        if let Some(album) = tag.album() {
            for release in self.releases.iter() {
                if album == release.1.name() {
                    return Some(release.0);
                }
            }
        }

        None
    }
}
