# native-audio

Standalone safe Rust audio primitives. The crate is a separate Cargo workspace;
test it with `cargo test --manifest-path crates/native-audio/Cargo.toml -j 4`.

`BrstmStreamPlayer::from_bytes` reads the track map and DSP ADPCM channel
coefficients, initial histories, and loop histories from a BRSTM. It decodes a
selected track into owned channel PCM once, then streams from those buffers
with fixed-point pitch and exact sample loop points. The one-time decode and
the track buffers are allocated during construction; playback does not
allocate. `PcmReader` handles signed PCM8 and big-endian PCM16 input.

`NativeAudioMixer` mixes caller-owned stereo output frames at 32 kHz or 48 kHz.
It uses a fixed-capacity voice vector, integer ramps and pan, priority-based
voice stealing, BGM resampling/crossfades, SFX ducking, a soft limiter, and an
FNV-1a digest helper. `SoundBank` maps logical cues to labels supplied by the
host and resolves them through `game-files`' BRSAR sound index.

No Wii guest memory or unsafe code is used. The retail smoke test is ignored
unless explicitly run with an extracted disc in `NSMBW_EXTRACT`.
