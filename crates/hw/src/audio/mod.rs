//! Host audio sources and mixing.

pub(crate) mod mixer;
mod polyphony;
pub mod timeline;
mod voice;

pub use polyphony::{PcmMixer, VoiceId};
pub use voice::PcmVoice;
