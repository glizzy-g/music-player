use std::{fs::read_dir, path::PathBuf};

use slotmap::SlotMap;

use crate::{
    library::{
        artist::{Artist, ArtistID},
        error::Error,
        release::{Release, ReleaseID},
        track::{Track, TrackID},
    },
    metadata::Metadata,
};

pub mod artist;
pub mod error;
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
        let metadata = Metadata::new(&path)?;

        let title = match metadata.title() {
            Some(title) => title.join("/"),
            None => "Unknown Track".to_string(),
        };

        let duration = metadata.duration();

        let track = Track::new(path, title, duration);
        let track_id = self.tracks.insert(track);

        // Find release, or create if needed.
        let release_ids = self.get_release_by_tag(&metadata);
        let artist_ids = self.get_artist_by_tag(&metadata);

        if let Some(r_ids) = &release_ids {
            for release_id in r_ids {
                self.releases[*release_id].add_track(track_id);
            }
        }

        if let (Some(a_ids), Some(r_ids)) = (&artist_ids, &release_ids) {
            for artist_id in a_ids {
                for release_id in r_ids {
                    self.artists[*artist_id].add_release(*release_id);
                }
            }
        }

        // Match Artist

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
    fn get_artist_by_tag(&self, tag: &Metadata) -> Option<Vec<ArtistID>> {
        let mut artists: Vec<ArtistID> = Vec::new();

        // Match musicbrainz id
        let musicbrainz_ids = tag.get("MusicBrainz Album Artist Id");
        if let Some(musicbrainz_ids) = &musicbrainz_ids {
            for mbid in musicbrainz_ids {
                for artist in self.artists.iter() {
                    if let Some(artist_mbid) = artist.1.mbid()
                        && artist_mbid == mbid
                    {
                        artists.push(artist.0);
                    }
                }
            }
            return Some(artists);
        }

        // Match artist tag
        let artist_names = tag.album_artist().or_else(|| tag.artist());
        if let Some(artist_names) = artist_names {
            for artist_name in artist_names {
                for artist in self.artists.iter() {
                    if artist_name == artist.1.name() {
                        artists.push(artist.0);
                    }
                }
            }
            return Some(artists);
        }

        None
    }

    /// Finds a release from an id3v2 tag.
    ///
    /// # Returns
    ///
    /// - `Option<ArtistID>` - Some(ReleaseID) of the tag's release, or None if no match could be found.
    fn get_release_by_tag(&self, tag: &Metadata) -> Option<Vec<ReleaseID>> {
        let mut releases: Vec<ReleaseID> = Vec::new();

        // Match musicbrainz id
        let musicbrainz_ids = tag.get("MusicBrainz Album Id");
        if let Some(musicbrainz_ids) = musicbrainz_ids {
            for mbid in musicbrainz_ids {
                for release in self.releases.iter() {
                    if let Some(release_mbid) = release.1.mbid()
                        && release_mbid == mbid
                    {
                        releases.push(release.0);
                    }
                }
            }
            return Some(releases);
        }

        // Match album tag
        let release_names = tag.album();
        if let Some(release_names) = release_names {
            for release_name in release_names {
                for release in self.releases.iter() {
                    if release_name == release.1.name() {
                        releases.push(release.0);
                    }
                }
            }
            return Some(releases);
        }

        None
    }
}
