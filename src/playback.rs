use rodio::{Decoder, MixerDeviceSink, Player};
use std::time::Duration;
use std::{fs::File, path::Path};
use thiserror::Error;

pub struct Playback {
    player: Player,
    _audio_sink: MixerDeviceSink,
}
#[derive(Debug, Error)]
pub enum PlaybackError {
    #[error("failed to open audio sink: {0}")]
    OpenSink(#[source] rodio::DeviceSinkError),
    #[error("failed to open audio file: {0}")]
    OpenAudio(#[source] std::io::Error),
    #[error("failed to decode audio: {0}")]
    DecodeAudio(#[source] rodio::decoder::DecoderError),
    #[error("failed to seek audio: {0}")]
    Seek(#[source] rodio::source::SeekError),
}

impl Playback {
    pub fn new() -> Result<Self, PlaybackError> {
        let sink_handle =
            rodio::DeviceSinkBuilder::open_default_sink().map_err(PlaybackError::OpenSink)?;

        let player = Player::connect_new(sink_handle.mixer());
        Ok(Playback {
            player,
            _audio_sink: sink_handle,
        })
    }
    pub fn load(&self, path: &Path) -> Result<(), PlaybackError> {
        let file = File::open(path).map_err(PlaybackError::OpenAudio)?;
        let decoder = Decoder::try_from(file).map_err(PlaybackError::DecodeAudio)?;
        self.player.append(decoder);
        Ok(())
    }

    pub fn play(&self) {
        self.player.play();
    }
    pub fn pause(&self) {
        self.player.pause();
    }
    pub fn clear(&self) {
        self.player.clear();
    }
    pub fn seek(&self, position: Duration) -> Result<(), PlaybackError> {
        self.player.try_seek(position).map_err(PlaybackError::Seek)
    }
    pub fn position(&self) -> std::time::Duration {
        self.player.get_pos()
    }
    pub fn is_empty(&self) -> bool {
        self.player.empty()
    }
}
