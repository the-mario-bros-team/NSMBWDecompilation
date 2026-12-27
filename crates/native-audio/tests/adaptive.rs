use native_audio::{
    AudioBus, BrstmStreamPlayer, MixRate, MusicState, NativeAudioMixer, PcmVoice, RoomReverb,
    SpatialSource, StreamError, ZoneAcoustics,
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

fn bus_voice(samples: Vec<i16>, looping: bool, priority: u8) -> PcmVoice {
    PcmVoice::new(samples, 48_000, looping, priority, 0)
}

fn bus_mix() -> NativeAudioMixer {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 4);
    mixer.set_duck_q15(32768);
    mixer
}

fn stereo_wav(samples: &[i16]) -> BrstmStreamPlayer {
    let mut track = BrstmStreamPlayer::from_wav(&wave(48_000, 2, samples, false)).unwrap();
    track.set_loop(Some(0), 0).unwrap();
    track
}

#[test]
fn bus_music_gain_leaves_effects_at_full_level() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[1000, 800])), 0);
    mixer.play(bus_voice(vec![800], true, 1));
    mixer.ramp_bus_q15(AudioBus::Music, 8192, 0);
    assert_eq!(mix(&mut mixer, 1), [[924, 100]]);
}

#[test]
fn bus_effects_gain_leaves_stereo_music_intact() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[1000, 800])), 0);
    mixer.play(bus_voice(vec![800], true, 1));
    mixer.ramp_bus_q15(AudioBus::Effects, 16384, 0);
    assert_eq!(mix(&mut mixer, 1), [[896, 403]]);
}

#[test]
fn bus_wav_and_pcm_mix_matches_golden_stereo_frames() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[2000, -1000, -2000, 1000])), 0);
    mixer.play(bus_voice(vec![400], true, 1));
    mixer.ramp_bus_q15(AudioBus::Music, 16384, 0);
    mixer.ramp_bus_q15(AudioBus::Effects, 8192, 0);
    let output = mix(&mut mixer, 4);
    assert_eq!(output, [[596, -251], [-396, 251], [596, -251], [-396, 251]]);
    assert_eq!(native_audio::mixer::pcm_digest(&output), 0x3998b8ad70c591a9);
}

#[test]
fn muted_effects_release_music_duck() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 4);
    mixer.set_bgm(Some(stereo_wav(&[2000, 2000])), 0);
    mixer.play(bus_voice(vec![800], true, 1));
    assert_eq!(mix(&mut mixer, 64)[63], [1296, 503]);
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 0);
    assert_eq!(mix(&mut mixer, 64)[63], [992, 1007]);
}

#[test]
fn unmuting_live_effects_restores_music_duck() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 4);
    mixer.set_bgm(Some(stereo_wav(&[2000, 2000])), 0);
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 0);
    mixer.play(bus_voice(vec![800], true, 1));
    assert_eq!(mix(&mut mixer, 128)[127], [992, 1007]);
    mixer.ramp_bus_q15(AudioBus::Effects, 32768, 0);
    assert_eq!(mix(&mut mixer, 64)[63], [1296, 503]);
}

#[test]
fn bus_ramps_are_independent_of_output_block_boundaries() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[2200, -1800])), 0);
    mixer.play(bus_voice(vec![320, 160, -240], true, 1));
    mixer.ramp_bus_q15(AudioBus::Music, 4096, 37);
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 56);
    let mut split = mixer.clone();
    let whole = mix(&mut mixer, 80);
    assert_eq!(
        whole,
        [
            mix(&mut split, 11),
            mix(&mut split, 49),
            mix(&mut split, 20)
        ]
        .concat()
    );
}

#[test]
fn bus_snapshot_captures_partially_completed_independent_ramps() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[900, -400, 100, 200])), 0);
    mixer.play(bus_voice(vec![1600], true, 1));
    mixer.ramp_bus_q15(AudioBus::Music, 0, 22);
    mixer.ramp_bus_q15(AudioBus::Effects, 4000, 31);
    mix(&mut mixer, 7);
    let mut restored = NativeAudioMixer::from_snapshot(&mixer.snapshot());
    assert_eq!(mix(&mut mixer, 80), mix(&mut restored, 80));
}

#[test]
fn hard_pause_freezes_both_bus_ramps_and_effect_cursor() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[1000, 800])), 0);
    mixer.play(bus_voice(vec![200, 400, 500, 800], true, 1));
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 21);
    mixer.ramp_bus_q15(AudioBus::Music, 6000, 13);
    let mut uninterrupted = mixer.clone();
    mixer.set_paused(true);
    assert_eq!(mix(&mut mixer, 32), [[0, 0]; 32]);
    mixer.set_paused(false);
    assert_eq!(mix(&mut mixer, 32), mix(&mut uninterrupted, 32));
}

#[test]
fn pause_preview_uses_current_music_bus_level() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[4000, 2000])), 0);
    mixer.set_pause_duck_q15(Some(16384));
    mixer.ramp_bus_q15(AudioBus::Music, 16384, 0);
    mixer.set_paused(true);
    assert_eq!(mix(&mut mixer, 1), [[496, 251]]);
    mixer.ramp_bus_q15(AudioBus::Music, 0, 0);
    assert_eq!(mix(&mut mixer, 1), [[0, 0]]);
}

#[test]
fn zero_gain_effects_still_reach_the_end_of_the_sample() {
    let mut mixer = bus_mix();
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 0);
    mixer.play(bus_voice(vec![1200, 1000], false, 1));
    assert_eq!(mix(&mut mixer, 3), [[0, 0]; 3]);
    assert_eq!(mixer.active_voices(), 0);
    mixer.ramp_bus_q15(AudioBus::Effects, 32768, 0);
    assert_eq!(mix(&mut mixer, 1), [[0, 0]]);
}

#[test]
fn zero_gain_music_advances_at_the_hurry_rate() {
    let mut mixer = bus_mix();
    let signal = [1200_i16; 128];
    mixer.set_bgm(Some(looped(&signal)), 0);
    mixer.set_music_stems(Some(looped(&signal)), None);
    mixer.set_music_state(MusicState {
        hurry: true,
        ..MusicState::default()
    });
    mixer.ramp_bus_q15(AudioBus::Music, 0, 0);
    assert_eq!(mix(&mut mixer, 16), [[0, 0]; 16]);
    assert_eq!(mixer.bgm_position(), Some(20));
    assert_eq!(mixer.stem_positions().0, Some(20));
}

#[test]
fn underwater_music_filter_keeps_effects_dry_under_their_own_gain() {
    let mut mixer = bus_mix();
    mixer.set_bgm(Some(stereo_wav(&[8000, 4000])), 0);
    mixer.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    mixer.ramp_bus_q15(AudioBus::Effects, 16384, 0);
    mixer.play(bus_voice(vec![1200], true, 1));
    assert_eq!(mix(&mut mixer, 1), [[1096, 251]]);
}

#[test]
fn four_spatial_effects_attenuate_independently_with_bus_gain() {
    let mut mixer = bus_mix();
    mixer.ramp_bus_q15(AudioBus::Effects, 16384, 0);
    for (x, sample) in [(-80, 800), (-20, 2000), (20, 3000), (80, 500)] {
        mixer.play_spatial(
            bus_voice(vec![sample], true, 1),
            SpatialSource { x, range: 100 },
        );
    }
    let mut moved = NativeAudioMixer::from_snapshot(&mixer.snapshot());
    let center = mix(&mut mixer, 1)[0];
    moved.set_listener_x(105);
    let right = mix(&mut moved, 1)[0];
    assert!(center[0] > right[0] && center[1] > right[1]);
    assert_ne!(center[0], center[1]);
}

#[test]
fn highest_priority_effect_can_steal_a_voice_while_bus_is_muted() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 2);
    mixer.ramp_bus_q15(AudioBus::Effects, 0, 0);
    let low = mixer.play(bus_voice(vec![100], true, 2)).unwrap();
    let high = mixer.play(bus_voice(vec![200], true, 4)).unwrap();
    assert!(mixer.play(bus_voice(vec![300], true, 9)).is_some());
    assert!(!mixer.stop(low));
    assert!(mixer.stop(high));
    mixer.ramp_bus_q15(AudioBus::Effects, 32768, 0);
    assert_eq!(mix(&mut mixer, 1), [[300, 0]]);
}

#[test]
fn long_bus_ramps_accept_unsigned_frame_counts() {
    let mut mixer = bus_mix();
    mixer.play(bus_voice(vec![600], true, 1));
    mixer.ramp_bus_q15(AudioBus::Effects, 0, u32::MAX);
    assert_eq!(mix(&mut mixer, 1), [[600, 0]]);
}

fn preview_mixer() -> NativeAudioMixer {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 4);
    mixer.set_bgm(Some(looped(&[8000, -6500, 7200, 400, -9000, -450])), 0);
    mixer.set_pause_duck_q15(Some(16384));
    mixer
}

#[test]
fn underwater_pause_preview_damps_alternating_samples() {
    let mut dry = preview_mixer();
    let mut wet = dry.clone();
    wet.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    dry.set_paused(true);
    wet.set_paused(true);
    assert!(magnitude(&mix(&mut wet, 48)) * 2 < magnitude(&mix(&mut dry, 48)));
}

#[test]
fn preview_filter_history_is_included_in_mixer_snapshots() {
    let mut mixer = preview_mixer();
    mixer.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    mixer.set_paused(true);
    mix(&mut mixer, 11);
    let mut restored = NativeAudioMixer::from_snapshot(&mixer.snapshot());
    assert_eq!(mix(&mut restored, 77), mix(&mut mixer, 77));
}

#[test]
fn underwater_pause_keeps_stage_filter_history_frozen() {
    let mut mixer = preview_mixer();
    mixer.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    mix(&mut mixer, 11);
    let mut expected = mixer.clone();
    mixer.set_paused(true);
    mix(&mut mixer, 65);
    mixer.set_paused(false);
    assert_eq!(mix(&mut mixer, 72), mix(&mut expected, 72));
}

#[test]
fn hurry_change_retunes_the_existing_preview_without_resetting_cursor() {
    let mut mixer = preview_mixer();
    mixer.set_paused(true);
    mix(&mut mixer, 3);
    let mut late = mixer.clone();
    mixer.set_music_state(MusicState {
        hurry: true,
        ..MusicState::default()
    });
    let hurried = mix(&mut mixer, 17);
    let dry = mix(&mut late, 17);
    assert_eq!(hurried[0], dry[0]);
    assert_ne!(hurried, dry);
    assert_eq!(mixer.bgm_position(), Some(0));
}

#[test]
fn preview_volume_change_preserves_filtered_cursor() {
    let mut mixer = preview_mixer();
    mixer.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    mixer.set_paused(true);
    mix(&mut mixer, 7);
    let mut half = mixer.clone();
    half.set_pause_duck_q15(Some(8192));
    for (full, attenuated) in mix(&mut mixer, 31).into_iter().zip(mix(&mut half, 31)) {
        for i in 0..2 {
            assert!((full[i] - attenuated[i] * 2).abs() <= 1);
        }
    }
}

#[test]
fn muted_underwater_preview_advances_silently() {
    let mut mixer = preview_mixer();
    mixer.set_music_state(MusicState {
        underwater: true,
        ..MusicState::default()
    });
    mixer.set_paused(true);
    let mut visible = mixer.clone();
    mixer.set_muted(true);
    assert_eq!(magnitude(&mix(&mut mixer, 11)), 0);
    mix(&mut visible, 11);
    mixer.set_muted(false);
    assert_eq!(mix(&mut mixer, 31), mix(&mut visible, 31));
}

fn impulse(room: RoomReverb) -> NativeAudioMixer {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 4);
    mixer.set_room(room);
    mixer.play(PcmVoice::new(vec![16000], 48000, false, 2, 0));
    mixer
}

#[test]
fn room_reflection_arrives_at_the_expected_delayed_stereo_sample() {
    let rendered = mix(&mut impulse(RoomReverb::Cavern), 5761);
    assert_eq!(rendered[0], [16000, 0]);
    assert!(rendered[1..5760].iter().all(|&frame| frame == [0, 0]));
    assert_eq!(rendered[5760], [4500, 1500]);
}

#[test]
fn room_presets_have_distinct_delay_and_digest() {
    for (room, first) in [
        (RoomReverb::StoneHall, 3648),
        (RoomReverb::HauntedRoom, 8640),
    ] {
        let wet = mix(&mut impulse(room), 9000);
        let dry = mix(&mut impulse(RoomReverb::Dry), 9000);
        assert_eq!(
            wet.iter()
                .enumerate()
                .skip(1)
                .find(|(_, frame)| **frame != [0, 0])
                .unwrap()
                .0,
            first
        );
        assert_ne!(
            native_audio::mixer::pcm_digest(&wet),
            native_audio::mixer::pcm_digest(&dry)
        );
    }
}

#[test]
fn snapshot_reproduces_echo_during_a_pause_and_resume() {
    let mut wet = impulse(RoomReverb::StoneHall);
    mix(&mut wet, 1200);
    let mut copy = NativeAudioMixer::from_snapshot(&wet.snapshot());
    copy.set_paused(true);
    assert_eq!(magnitude(&mix(&mut copy, 4200)), 0);
    copy.set_paused(false);
    assert_eq!(mix(&mut wet, 8000), mix(&mut copy, 8000));
}

#[test]
fn leaving_a_room_discards_its_tail() {
    let mut wet = impulse(RoomReverb::Cavern);
    mix(&mut wet, 200);
    wet.set_room(RoomReverb::Dry);
    assert_eq!(magnitude(&mix(&mut wet, 12000)), 0);
}

#[test]
fn selecting_the_same_room_keeps_spatial_tail() {
    let mut wet = impulse(RoomReverb::Cavern);
    mix(&mut wet, 1000);
    let mut expected = wet.clone();
    wet.set_room(RoomReverb::Cavern);
    assert_eq!(mix(&mut wet, 5000), mix(&mut expected, 5000));
}

#[test]
fn two_oppositely_panned_voices_reflect_independently() {
    let mut mixer = impulse(RoomReverb::Cavern);
    mixer.play(PcmVoice::new(vec![-8000], 48000, false, 2, 127));
    let stereo = mix(&mut mixer, 5761);
    assert_eq!(stereo[0], [16000, -8000]);
    assert_eq!(stereo[5760], [3750, -750]);
}

#[test]
fn bus_mute_does_not_freeze_music_or_voice_cursors() {
    let mut mixer = preview_mixer();
    mixer.play(PcmVoice::new(vec![6000, 400, -3000], 48000, true, 2, 0));
    let mut expected = mixer.clone();
    mixer.set_bus_muted(AudioBus::Music, true);
    mixer.set_bus_muted(AudioBus::Effects, true);
    assert_eq!(magnitude(&mix(&mut mixer, 3)), 0);
    mix(&mut expected, 3);
    mixer.set_bus_muted(AudioBus::Effects, false);
    mixer.set_bus_muted(AudioBus::Music, false);
    mix(&mut mixer, 64);
    mix(&mut expected, 64);
    assert_eq!(mix(&mut mixer, 16), mix(&mut expected, 16));
}

#[test]
fn voice_controls_change_gain_without_resurrecting_a_finished_voice() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 2);
    let id = mixer
        .play(PcmVoice::new(vec![6000; 2], 48000, false, 2, 0))
        .unwrap();
    assert!(mixer.ramp_voice_q15(id, 16384, 0));
    assert_eq!(mix(&mut mixer, 1), [[3000, 0]]);
    assert!(mixer.set_voice_muted(id, true));
    assert_eq!(mix(&mut mixer, 2), [[0, 0]; 2]);
    assert!(!mixer.set_voice_muted(id, false));
}

fn stepped_loop() -> BrstmStreamPlayer {
    let mut samples = vec![6000; 240];
    samples[120..].fill(-6000);
    looped(&samples)
}
#[test]
fn source_time_crossfade_reduces_the_loop_seam_discontinuity() {
    let mut plain = stepped_loop();
    let mut smooth = stepped_loop();
    assert_eq!(smooth.set_loop_crossfade_ms(2), 96);
    let dry: Vec<_> = (0..241).map(|_| plain.next_stereo().unwrap()[0]).collect();
    let fade: Vec<_> = (0..241).map(|_| smooth.next_stereo().unwrap()[0]).collect();
    assert!((fade[240] - fade[239]).abs() < (dry[240] - dry[239]).abs());
}

#[test]
fn source_time_blend_caps_at_half_of_the_loop_body() {
    let mut stream = stepped_loop();
    stream.set_loop(Some(200), 0).unwrap();
    assert_eq!(stream.set_loop_crossfade_ms(u16::MAX), 20);
    assert_eq!(stream.set_loop_crossfade_ms(0), 0);
    assert_eq!(stream.position(), 0);
}

#[test]
fn crossfade_does_not_create_a_loop_on_a_one_shot_stream() {
    let mut stream = BrstmStreamPlayer::from_wav(&wave(48000, 1, &[20, 30], false)).unwrap();
    assert_eq!(stream.set_loop_crossfade_ms(10), 0);
    assert!(stream.next_stereo().is_some());
    assert!(stream.next_stereo().is_some());
    assert!(stream.next_stereo().is_none());
}

#[test]
fn mixer_crossfade_applies_to_music_installed_after_configuration() {
    let mut preset = NativeAudioMixer::new(MixRate::Hz48000, 2);
    preset.set_loop_crossfade_ms(2);
    preset.set_bgm(Some(stepped_loop()), 0);
    let mut live = NativeAudioMixer::new(MixRate::Hz48000, 2);
    live.set_bgm(Some(stepped_loop()), 0);
    live.set_loop_crossfade_ms(2);
    assert_eq!(mix(&mut preset, 500), mix(&mut live, 500));
}

#[test]
fn fractional_hurry_loop_blend_resumes_identically_from_snapshot() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 2);
    mixer.set_music_state(MusicState {
        hurry: true,
        ..Default::default()
    });
    mixer.set_bgm(Some(stepped_loop()), 0);
    mixer.set_loop_crossfade_ms(2);
    mix(&mut mixer, 183);
    let mut replay = NativeAudioMixer::from_snapshot(&mixer.snapshot());
    assert_eq!(mix(&mut mixer, 460), mix(&mut replay, 460));
}

#[test]
fn changing_blend_keeps_the_main_cursor_frozen_while_paused() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 2);
    mixer.set_bgm(Some(stepped_loop()), 0);
    mix(&mut mixer, 152);
    let before = mixer.bgm_position();
    mixer.set_pause_duck_q15(Some(8192));
    mixer.set_paused(true);
    mixer.set_loop_crossfade_ms(2);
    mix(&mut mixer, 200);
    assert_eq!(mixer.bgm_position(), before);
}

#[test]
fn acoustics_fade_preserves_old_room_tail_during_door_crossing() {
    let mut mixer = impulse(RoomReverb::Cavern);
    mix(&mut mixer, 5500);
    mixer.set_zone_acoustics(ZoneAcoustics::for_room(RoomReverb::Dry), 1000);
    let blend = mix(&mut mixer, 600);
    assert_ne!(blend[260], [0, 0]);
    assert!(mix(&mut mixer, 800).iter().all(|sample| *sample == [0, 0]));
}

#[test]
fn acoustics_pause_does_not_advance_a_room_fade() {
    let mut mixer = impulse(RoomReverb::Cavern);
    mix(&mut mixer, 5500);
    mixer.set_zone_acoustics(ZoneAcoustics::for_room(RoomReverb::StoneHall), 1200);
    let mut expected = mixer.clone();
    mixer.set_paused(true);
    mix(&mut mixer, 1800);
    mixer.set_paused(false);
    assert_eq!(mix(&mut mixer, 1300), mix(&mut expected, 1300));
}

#[test]
fn theme_changes_and_music_ramps_restore_exactly_mid_fade() {
    let mut mixer = impulse(RoomReverb::Cavern);
    mixer.set_bgm(Some(looped(&[10000, -4000, 4200, -900])), 0);
    mixer.set_zone_acoustics(ZoneAcoustics::for_room(RoomReverb::HauntedRoom), 500);
    mix(&mut mixer, 200);
    let mut replay = NativeAudioMixer::from_snapshot(&mixer.snapshot());
    assert_eq!(mix(&mut mixer, 5200), mix(&mut replay, 5200));
}

#[test]
fn theme_low_pass_reduces_alternating_waveform_energy() {
    let mut dry = NativeAudioMixer::new(MixRate::Hz48000, 0);
    dry.set_bgm(Some(looped(&[12000, -12000])), 0);
    let mut wet = dry.clone();
    wet.set_zone_acoustics(ZoneAcoustics::for_room(RoomReverb::HauntedRoom), 0);
    assert!(magnitude(&mix(&mut wet, 240)) < magnitude(&mix(&mut dry, 240)));
}

#[test]
fn theme_ducking_attenuates_music_under_an_effect() {
    let mut dry = NativeAudioMixer::new(MixRate::Hz48000, 2);
    dry.set_bgm(Some(looped(&[9000; 10])), 0);
    dry.play(PcmVoice::new(vec![0; 256], 48000, false, 2, 64));
    let mut damped = dry.clone();
    damped.set_zone_acoustics(
        ZoneAcoustics {
            room: RoomReverb::Dry,
            low_pass_q15: 0,
            duck_q15: 10000,
        },
        0,
    );
    assert!(magnitude(&mix(&mut damped, 128)[80..]) < magnitude(&mix(&mut dry, 128)[80..]));
}

#[test]
fn reasserting_the_same_theme_does_not_restart_its_ramps() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 1);
    mixer.set_bgm(Some(looped(&[2000, -3200])), 0);
    let zone = ZoneAcoustics::for_room(RoomReverb::Cavern);
    mixer.set_zone_acoustics(zone, 160);
    mix(&mut mixer, 72);
    let mut expected = mixer.clone();
    mixer.set_zone_acoustics(zone, 160);
    assert_eq!(mix(&mut mixer, 160), mix(&mut expected, 160));
}

#[test]
fn all_four_zone_presets_stay_in_range_for_a_loud_signal() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 1);
    mixer.set_bgm(Some(looped(&[i16::MAX, i16::MIN])), 0);
    for room in [
        RoomReverb::Dry,
        RoomReverb::StoneHall,
        RoomReverb::Cavern,
        RoomReverb::HauntedRoom,
    ] {
        mixer.set_zone_acoustics(ZoneAcoustics::for_room(room), 12);
        assert!(mix(&mut mixer, 300).iter().any(|frame| *frame != [0, 0]));
    }
}

#[test]
fn zone_switches_keep_music_cursor_progression() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 1);
    mixer.set_bgm(Some(looped(&[4000; 150])), 0);
    mix(&mut mixer, 15);
    mixer.set_zone_acoustics(ZoneAcoustics::for_room(RoomReverb::HauntedRoom), 40);
    assert_eq!(mixer.bgm_position(), Some(15));
    mix(&mut mixer, 8);
    assert_eq!(mixer.bgm_position(), Some(23));
}

fn captured(mixer: &mut NativeAudioMixer, frames: usize) -> [Vec<[i16; 2]>; 3] {
    let [mut master, mut music, mut effects] = std::array::from_fn(|_| vec![[0, 0]; frames]);
    mixer.mix_stems(&mut master, &mut music, &mut effects);
    [master, music, effects]
}

fn two_buses() -> NativeAudioMixer {
    let mut m = NativeAudioMixer::new(MixRate::Hz48000, 4);
    m.set_bgm(Some(looped(&[1300, -2000, 750])), 0);
    m.play(PcmVoice::new(vec![777, -500], 48000, true, 1, 35));
    m
}

#[test]
fn stem_capture_does_not_advance_twice() {
    let mut a = two_buses();
    let mut b = NativeAudioMixer::from_snapshot(&a.snapshot());
    let [master, music, effects] = captured(&mut a, 51);
    assert_eq!(master, mix(&mut b, 51));
    assert_eq!(mix(&mut a, 19), mix(&mut b, 19));
    assert!(magnitude(&music) > 0 && magnitude(&effects) > 0);
}

#[test]
fn quiet_stems_sum_to_master() {
    let [master, music, effects] = captured(&mut two_buses(), 70);
    for ((master, music), effects) in master.into_iter().zip(music).zip(effects) {
        assert_eq!(master, [music[0] + effects[0], music[1] + effects[1]]);
    }
}

#[test]
fn muted_music_stem_is_silent() {
    let mut m = two_buses();
    m.set_bus_muted(AudioBus::Music, true);
    let [master, music, effects] = captured(&mut m, 81);
    assert_eq!(magnitude(&music), 0);
    assert_eq!(master, effects);
}

#[test]
fn muted_effects_stem_is_silent() {
    let mut m = two_buses();
    m.set_bus_muted(AudioBus::Effects, true);
    let [master, music, effects] = captured(&mut m, 81);
    assert_eq!(magnitude(&effects), 0);
    assert_eq!(master, music);
}

#[test]
fn hard_pause_silences_every_stem() {
    let mut m = two_buses();
    m.set_paused(true);
    for bus in captured(&mut m, 12) {
        assert_eq!(magnitude(&bus), 0);
    }
}

#[test]
fn ducked_pause_only_renders_music_stem() {
    let mut m = two_buses();
    m.set_pause_duck_q15(Some(8192));
    m.set_paused(true);
    let [master, music, effects] = captured(&mut m, 90);
    assert_eq!(master, music);
    assert!(magnitude(&music) > 0);
    assert_eq!(magnitude(&effects), 0);
    assert_eq!(m.bgm_position(), Some(0));
}

#[test]
fn fanfare_brackets_one_shot_with_base_music() {
    let mut mixer = NativeAudioMixer::new(MixRate::Hz48000, 1);
    mixer.set_bgm(Some(looped(&[1600])), 0);
    mixer.play_fanfare(looped(&[10000; 12]), 3);
    let [master, music, effects] = captured(&mut mixer, 14);
    assert_eq!(master, music);
    assert_eq!(magnitude(&effects), 0);
    assert_eq!(music[0], music[11]);
    assert_eq!(music[11], music[13]);
    assert!(music[1][0] > music[0][0]);
    assert!(music[3][0] > music[1][0]);
    assert_eq!(music[3], music[8]);
}

#[test]
fn fanfare_crossfade_is_snapshot_and_chunk_exact() {
    let mut a = two_buses();
    a.play_fanfare(looped(&[10000; 30]), 8);
    mix(&mut a, 6);
    let mut b = NativeAudioMixer::from_snapshot(&a.snapshot());
    let expected = captured(&mut a, 51);
    let first = captured(&mut b, 9);
    let second = captured(&mut b, 42);
    for ((expected, mut first), second) in expected.into_iter().zip(first).zip(second) {
        first.extend(second);
        assert_eq!(expected, first);
    }
}
