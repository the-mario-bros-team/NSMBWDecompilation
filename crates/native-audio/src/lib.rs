#![forbid(unsafe_code)]

//! Native PCM and DSP-ADPCM playback primitives with no guest RAM dependency.

pub mod adpcm;
pub mod confirmed;
pub mod mixer;
pub mod sound_bank;
pub mod stream;
mod wav;

pub use mixer::{
    AudioBus, MixRate, MixerSnapshot, MusicState, NativeAudioMixer, PcmVoice, RoomReverb,
    SpatialSource, VoiceHandle, ZoneAcoustics,
};
pub use stream::{BrstmStreamPlayer, ChannelConfig, StreamError};
