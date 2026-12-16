use std::{
    fs::{DirEntry, ReadDir, read_dir},
    io,
    path::{Path, PathBuf},
};

use crate::{
    library::{
        artist_store::ArtistStore,
        error::{ScanError, TrackParseError},
        release_store::ReleaseStore,
        track_store::TrackStore,
    },
    metadata::Metadata,
    model::{
        artist::{Artist, ArtistID},
        release::{Release, ReleaseID},
        track::{Track, TrackID},
    },
};

mod artist_store;
mod release_store;
mod track_store;

pub mod error;

/// A music library, generally corresponding to a root folder.
///
/// # Fields
///
/// - `tracks` (`Vec<Track>`) - Tracks contained in this library.
/// - `releases` (`Vec<Release>`) - Releases (e.g. albums, singles, etc) in this library.
/// - `artists` (`Vec<Artist>`) - Artists in this library.
pub struct Library {
    tracks: TrackStore,
    releases: ReleaseStore,
    artists: ArtistStore,
}

impl Library {
    /// Constructor for library.
    ///
    /// # Returns
    ///
    /// - `Self` - Returns an empty library.
    pub fn new() -> Self {
        Library {
            tracks: TrackStore::new(),
            releases: ReleaseStore::new(),
            artists: ArtistStore::new(),
        }
    }
}

impl Default for Library {
    fn default() -> Self {
        Self::new()
    }
}

impl Library {
    pub fn scan(&mut self, path: impl AsRef<Path>) -> Result<(), ScanError> {
        let mut track_files: Vec<DirEntry> = Vec::new();

        let start_dir = read_dir(path)?;
        Self::scan_folder_recursive(start_dir, &mut track_files)?;

        let mut parsed_tracks: Vec<(Track, Vec<Release>, Vec<Artist>)> = Vec::new();

        for track_file in track_files {
            parsed_tracks.push(Self::parse_track_metadata(track_file.path())?);
        }

        for parsed_track in parsed_tracks {
            let track_id = self.add_track(parsed_track.0);

            let release_ids: Vec<ReleaseID> = parsed_track
                .1
                .into_iter()
                .map(|release| match self.match_release(&release) {
                    Some(id) => id,
                    None => self.add_release(release),
                })
                .collect();

            let artist_ids: Vec<ArtistID> = parsed_track
                .2
                .into_iter()
                .map(|artist| match self.match_artist(&artist) {
                    Some(id) => id,
                    None => self.add_artist(artist),
                })
                .collect();

            for id in &release_ids {
                self.releases.get_mut(*id).add_track(track_id);
            }

            for id in &artist_ids {
                for release_id in &release_ids {
                    self.artists.get_mut(*id).add_release(*release_id);
                }
            }
        }

        Ok(())
    }

    fn scan_folder_recursive(dir: ReadDir, acc: &mut Vec<DirEntry>) -> Result<(), io::Error> {
        for entry in dir {
            let entry = entry?;

            if entry.file_type()?.is_dir() {
                Self::scan_folder_recursive(read_dir(entry.path())?, acc)?;
            } else if entry.file_type()?.is_file()
                && entry.path().extension().is_some_and(|ext| ext == "mp3")
            {
                acc.push(entry);
            }
        }

        Ok(())
    }
}

impl Library {
    pub fn tracks(&self) -> impl Iterator<Item = (TrackID, &Track)> {
        self.tracks.iter()
    }

    pub fn releases(&self) -> impl Iterator<Item = (ReleaseID, &Release)> {
        self.releases.iter()
    }

    pub fn artists(&self) -> impl Iterator<Item = (ArtistID, &Artist)> {
        self.artists.iter()
    }
}

impl Library {
    pub fn get_track(&self, id: TrackID) -> &Track {
        self.tracks.get(id)
    }

    pub fn get_tracks(
        &self,
        ids: impl IntoIterator<Item = TrackID>,
    ) -> impl Iterator<Item = (TrackID, &Track)> {
        ids.into_iter().map(|id| (id, self.get_track(id)))
    }

    pub fn add_track(&mut self, track: Track) -> TrackID {
        self.tracks.add(track)
    }

    pub fn get_release(&self, id: ReleaseID) -> &Release {
        self.releases.get(id)
    }

    pub fn get_releases(
        &self,
        ids: impl IntoIterator<Item = ReleaseID>,
    ) -> impl Iterator<Item = (ReleaseID, &Release)> {
        ids.into_iter().map(|id| (id, self.get_release(id)))
    }

    pub fn add_release(&mut self, release: Release) -> ReleaseID {
        self.releases.add(release)
    }

    pub fn match_release(&self, release: &Release) -> Option<ReleaseID> {
        release
            .mbid()
            .and_then(|mbid| self.releases.by_mbid(mbid))
            .or_else(|| self.releases.by_name(release.name()))
    }

    pub fn get_artist(&self, id: ArtistID) -> &Artist {
        self.artists.get(id)
    }

    pub fn get_artists(
        &self,
        ids: impl IntoIterator<Item = ArtistID>,
    ) -> impl Iterator<Item = (ArtistID, &Artist)> {
        ids.into_iter().map(|id| (id, self.get_artist(id)))
    }

    pub fn add_artist(&mut self, artist: Artist) -> ArtistID {
        self.artists.add(artist)
    }

    pub fn match_artist(&self, artist: &Artist) -> Option<ArtistID> {
        artist
            .mbid()
            .and_then(|mbid| self.artists.by_mbid(mbid))
            .or_else(|| self.artists.by_name(artist.name()))
    }
}

impl Library {
    fn parse_track_metadata(
        path: PathBuf,
    ) -> Result<(Track, Vec<Release>, Vec<Artist>), TrackParseError> {
        let metadata = Metadata::new(&path)?;

        let title = match metadata.get("TIT2") {
            Some(titles) => titles.into_iter().collect::<Vec<&str>>().join("/"),
            None => "Unknown Track".to_string(),
        };

        let duration = metadata.duration().unwrap_or_default();

        let track = Track::new(path, title, duration);

        // Find release, or create if needed.
        let releases = Self::parse_release_from_track_metadata(&metadata);
        let artists = Self::parse_album_artist_from_track_metadata(&metadata);

        Ok((track, releases, artists))
    }

    /// Finds an artist from an id3v2 tag.
    ///
    /// # Returns
    ///
    /// - `Option<ArtistID>` - Some(ArtistID) of the tag's artist, or None if no match could be found.
    fn parse_album_artist_from_track_metadata(tag: &Metadata) -> Vec<Artist> {
        // Match musicbrainz id
        let musicbrainz_ids = match tag.get("TXXX:MusicBrainz Album Artist Id") {
            Some(it) => it.into_iter().collect(),
            None => Vec::new(),
        };
        let artist_names = match tag.get("TPE2") {
            Some(it) => it.into_iter().collect(),
            None => Vec::new(),
        };

        let length = musicbrainz_ids.len().max(artist_names.len());

        let artists: Vec<Artist> = (0..length)
            .map(|i| {
                Artist::new(
                    artist_names.get(i).cloned().unwrap_or("Unknown Artist"),
                    musicbrainz_ids.get(i).map(|id| id.to_string()),
                )
            })
            .collect();

        artists
    }

    /// Finds a release from an id3v2 tag.
    ///
    /// # Returns
    ///
    /// - `Option<ArtistID>` - Some(ReleaseID) of the tag's release, or None if no match could be found.
    fn parse_release_from_track_metadata(tag: &Metadata) -> Vec<Release> {
        let musicbrainz_ids = match tag.get("TXXX:MusicBrainz Album Id") {
            Some(ids) => ids.into_iter().collect(),
            None => Vec::new(),
        };
        let release_names = match tag.get("TALB") {
            Some(names) => names.into_iter().collect(),
            None => Vec::new(),
        };

        let length = musicbrainz_ids.len().max(release_names.len());

        let releases: Vec<Release> = (0..length)
            .map(|i| {
                Release::new(
                    release_names.get(i).cloned().unwrap_or("Unknown Release"),
                    musicbrainz_ids.get(i).map(|id| id.to_string()),
                )
            })
            .collect();

        releases
    }
}
