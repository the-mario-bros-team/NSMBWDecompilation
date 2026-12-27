#![forbid(unsafe_code)]

//! Native PCM and DSP-ADPCM playback primitives with no guest RAM dependency.

pub mod adpcm;
pub mod mixer;
pub mod sound_bank;
pub mod stream;
mod wav;

pub use mixer::{
    MixRate, MixerSnapshot, MusicState, NativeAudioMixer, PcmVoice, SpatialSource, VoiceHandle,
};
pub use stream::{BrstmStreamPlayer, ChannelConfig, StreamError};
