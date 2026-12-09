use rodio::{Decoder, MixerDeviceSink};
use std::{
    io::{Read, Seek},
    time::Duration,
};

/// An audio player.
///
/// # Fields
///
/// - `handle` (`MixerDeviceSink`) - rodio playback device.
/// - `player` (`rodio`) - rodio player.
pub struct Player {
    // Drop ends playback.
    #[allow(dead_code)]
    handle: MixerDeviceSink,
    player: rodio::Player,
}

/// Constructor
impl Player {
    /// Constructor for Player.
    ///
    /// # Returns
    ///
    /// - `Self` - An audio player.
    pub fn new() -> Self {
        let handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        let player = rodio::Player::connect_new(handle.mixer());

        Player { handle, player }
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}

/// Playback controls
impl Player {
    /// Resume playback.
    pub fn play(&mut self) {
        self.player.play();
    }

    /// Pause playback.
    pub fn pause(&mut self) {
        self.player.pause();
    }

    /// Get playback status.
    pub fn is_paused(&mut self) -> bool {
        self.player.is_paused()
    }

    /// Toggle playback.
    pub fn toggle_playback(&mut self) {
        if self.is_paused() {
            self.play();
        } else {
            self.pause();
        }
    }

    /*pub fn set_volume(&mut self, value: f32) {
        self.player.set_volume(value);
    }

    /// Set naive playback speed.
    ///
    /// This will play the track at value times speed.
    /// This is a naive process, i.e. the pitch will shift with speed.
    // TODO: Consider a paulstretch speed shift?
    pub fn set_speed(&mut self, value: f32) {
        self.player.set_speed(value);
    }

    /// Seek to the specified duration.
    pub fn seek(&mut self, pos: Duration) {
        let _ = self.player.try_seek(pos);
    }*/

    pub fn clear(&mut self) {
        self.player.clear();
    }

    pub fn get_pos(&self) -> Duration {
        self.player.get_pos()
    }
}

/// Data loading
impl Player {
    pub fn load<T: Read + Seek + Send + Sync + 'static>(&mut self, file: T) {
        let source = Decoder::new(file).expect("could not decode file");
        self.player.append(source);
    }
}
