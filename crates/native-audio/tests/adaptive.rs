use native_audio::{
    BrstmStreamPlayer, MixRate, MusicState, NativeAudioMixer, PcmVoice, StreamError,
};

fn chunk(wav: &mut Vec<u8>, name: &[u8; 4], bytes: &[u8]) {
    wav.extend(name);
    wav.extend((bytes.len() as u32).to_le_bytes());
    wav.extend(bytes);
    if bytes.len() % 2 == 1 {
        wav.push(0);
    }
}

fn wave(rate: u32, channels: u16, samples: &[i16], metadata: bool) -> Vec<u8> {
    let mut v = b"RIFF\0\0\0\0WAVE".to_vec();
    let mut fmt = Vec::new();
    fmt.extend(1_u16.to_le_bytes());
    fmt.extend(channels.to_le_bytes());
    fmt.extend(rate.to_le_bytes());
    fmt.extend((rate * u32::from(channels) * 2).to_le_bytes());
    fmt.extend((channels * 2).to_le_bytes());
    fmt.extend(16_u16.to_le_bytes());
    chunk(&mut v, b"fmt ", &fmt);
    if metadata {
        chunk(&mut v, b"JUNK", &[1, 2, 3]);
    }
    let data = samples
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .collect::<Vec<_>>();
    chunk(&mut v, b"data", &data);
    let size = (v.len() - 8) as u32;
    v[4..8].copy_from_slice(&size.to_le_bytes());
    v
}

fn looped(samples: &[i16]) -> BrstmStreamPlayer {
    let mut stream = BrstmStreamPlayer::from_wav(&wave(48000, 1, samples, false)).unwrap();
    stream.set_loop(Some(0), 0).unwrap();
    stream
}

fn mix(mixer: &mut NativeAudioMixer, ticks: usize) -> Vec<[i16; 2]> {
    let mut out = vec![[0; 2]; ticks];
    mixer.mix(&mut out);
    out
}

fn magnitude(out: &[[i16; 2]]) -> i64 {
    out.iter()
        .flat_map(|s| s.iter())
        .map(|&v| i64::from(v).abs())
        .sum()
}

#[test]
fn wav_stereo_preserves_channel_order() {
    let mut s = BrstmStreamPlayer::decode(&wave(32000, 2, &[-3000, 5000], false), 0).unwrap();
    assert_eq!(s.channels(), 2);
    assert_eq!(s.sample_rate(), 32000);
    let [l, r] = s.next_stereo().unwrap();
    assert!(l < 0 && r > 0);
    assert!(s.next_stereo().is_none());
}

#[test]
fn wav_mono_can_be_panned_without_mutating_the_sample() {
    let mut s = looped(&[3200]);
    s.set_pan(127);
    assert_eq!(s.next_stereo(), Some([0, 3200]));
    s.set_pan(0);
    assert_eq!(s.next_stereo(), Some([3200, 0]));
}

#[test]
fn odd_metadata_chunk_is_skipped_with_padding() {
    let mut s = BrstmStreamPlayer::from_wav(&wave(48000, 1, &[2200], true)).unwrap();
    s.set_pan(0);
    assert_eq!(s.next_stereo(), Some([2200, 0]));
}

#[test]
fn truncated_riff_is_rejected() {
    let mut v = wave(48000, 1, &[3, 5], false);
    v.pop();
    assert_eq!(
        BrstmStreamPlayer::from_wav(&v).unwrap_err(),
        StreamError::InvalidWav
    );
}

#[test]
fn inconsistent_wav_block_alignment_is_rejected() {
    let mut v = wave(48000, 2, &[2, 3], false);
    v[32] = 2;
    assert_eq!(
        BrstmStreamPlayer::from_wav(&v).unwrap_err(),
        StreamError::InvalidWav
    );
}

#[test]
fn wav_rejects_non_pcm_header() {
    let mut v = wave(48000, 1, &[3], false);
    v[20] = 3;
    assert!(BrstmStreamPlayer::decode(&v, 0).is_err());
}

#[test]
fn invalid_wav_track_is_rejected() {
    assert_eq!(
        BrstmStreamPlayer::decode(&wave(48000, 1, &[5], false), 1).unwrap_err(),
        StreamError::BadTrack
    );
}

#[test]
fn invalid_loop_does_not_corrupt_previous_settings() {
    let mut s = looped(&[2, 3, 4]);
    s.set_pan(0);
    assert_eq!(s.set_loop(Some(3), 0), Err(StreamError::InvalidLoop));
    assert_eq!(s.set_loop(Some(1), 2), Err(StreamError::InvalidLoop));
    assert_eq!(
        std::iter::from_fn(|| s.next_stereo())
            .take(5)
            .map(|s| s[0])
            .collect::<Vec<_>>(),
        [2, 3, 4, 2, 3]
    );
}

#[test]
fn loop_crossfade_plays_preview_once() {
    let mut s = looped(&[1000, 2000, 3000, 4000, 9000, 9000]);
    s.set_pan(0);
    s.set_loop(Some(0), 2).unwrap();
    let samples: Vec<_> = std::iter::from_fn(|| s.next_stereo())
        .take(8)
        .map(|s| s[0])
        .collect();
    assert_eq!(samples, [1000, 2000, 3000, 4000, 9000, 5500, 3000, 4000]);
}

#[test]
fn fractional_loop_blends_replay_bit_exactly() {
    let mut s = looped(&[20, 40, 60, 80, 100, 120]);
    s.set_loop(Some(1), 2).unwrap();
    s.set_pitch_q16(125000);
    for _ in 0..5 {
        s.next_stereo();
    }
    let mut replay = s.clone();
    for _ in 0..200 {
        assert_eq!(s.next_stereo(), replay.next_stereo());
    }
}

#[test]
fn rewind_restores_first_sample() {
    let mut s = looped(&[10, 300]);
    let first = s.next_stereo();
    assert_ne!(s.next_stereo(), first);
    s.rewind();
    assert_eq!(s.next_stereo(), first);
}

#[test]
fn hurry_advances_base_cursor_by_five_quarters() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 0);
    m.set_bgm(Some(looped(&[250; 512])), 0);
    mix(&mut m, 48);
    assert_eq!(m.bgm_position(), Some(48));
    m.set_music_state(MusicState {
        hurry: true,
        ..MusicState::default()
    });
    mix(&mut m, 48);
    assert_eq!(m.bgm_position(), Some(108));
    m.set_music_state(MusicState::default());
    mix(&mut m, 48);
    assert_eq!(m.bgm_position(), Some(156));
}

#[test]
fn percussion_is_phase_aligned_when_it_fades_in() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 0);
    m.set_bgm(Some(looped(&[1800; 512])), 0);
    m.set_music_stems(Some(looped(&[800; 512])), None);
    let dry = mix(&mut m, 64);
    assert_eq!(m.bgm_position(), m.stem_positions().0);
    m.set_music_state(MusicState {
        percussion: true,
        ..MusicState::default()
    });
    let wet = mix(&mut m, 128);
    assert!(magnitude(&wet[64..]) > magnitude(&dry));
    assert_eq!(m.bgm_position(), m.stem_positions().0);
}

#[test]
fn priority_override_replaces_base_and_keeps_base_clock_running() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 0);
    m.set_bgm(Some(looped(&[2400; 512])), 0);
    m.set_music_stems(None, Some(looped(&[-2000; 512])));
    m.set_music_state(MusicState {
        priority: true,
        ..MusicState::default()
    });
    assert!(mix(&mut m, 80)[79][0] < 0);
    assert_eq!(m.bgm_position(), Some(80));
    m.set_music_state(MusicState::default());
    assert!(mix(&mut m, 80)[79][0] > 0);
    m.set_music_state(MusicState {
        priority: true,
        ..MusicState::default()
    });
    assert_eq!(m.stem_positions().1, Some(0));
}

#[test]
fn underwater_low_pass_reduces_alternating_signal() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 0);
    m.set_bgm(Some(looped(&[3000, -3000])), 0);
    let mut underwater = m.clone();
    underwater.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    assert!(magnitude(&mix(&mut underwater, 128)) < magnitude(&mix(&mut m, 128)) / 2);
}

#[test]
fn underwater_filter_leaves_short_effects_unchanged() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 1);
    m.play(PcmVoice::new(vec![3000, -3000, 1800], 48000, false, 1, 64));
    let mut underwater = m.clone();
    underwater.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    assert_eq!(mix(&mut m, 16), mix(&mut underwater, 16));
}

#[test]
fn paused_mixer_retains_layer_cursors_and_ramps() {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 0);
    m.set_music_stems(Some(looped(&[1950; 256])), Some(looped(&[4000; 256])));
    m.set_music_state(MusicState {
        percussion: true,
        priority: true,
        ..MusicState::default()
    });
    mix(&mut m, 16);
    let mut saved = m.clone();
    m.set_paused(true);
    assert!(mix(&mut m, 300).iter().all(|s| *s == [0; 2]));
    assert_eq!(m.stem_positions(), saved.stem_positions());
    m.set_paused(false);
    assert_eq!(mix(&mut m, 128), mix(&mut saved, 128));
}
