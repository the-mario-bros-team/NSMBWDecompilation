use native_audio::{BrstmStreamPlayer, MixRate, NativeAudioMixer, PcmVoice, SpatialSource};

fn voice(samples: Vec<i16>, priority: u8, looping: bool) -> PcmVoice {
    PcmVoice::new(samples, 48_000, looping, priority, 64)
}

fn constant(sample: i16, priority: u8) -> PcmVoice {
    voice(vec![sample], priority, true)
}

fn source(x: i32, range: u32) -> SpatialSource {
    SpatialSource { x, range }
}

fn mixer(capacity: usize) -> NativeAudioMixer {
    NativeAudioMixer::new(MixRate::Hz48000, capacity)
}

fn block<const N: usize>(mixer: &mut NativeAudioMixer) -> [[i16; 2]; N] {
    let mut output = [[0; 2]; N];
    mixer.mix(&mut output);
    output
}

fn music() -> BrstmStreamPlayer {
    let mut wav = b"RIFF".to_vec();
    wav.extend((36_u32 + 256).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16_u32.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(48_000_u32.to_le_bytes());
    wav.extend(96_000_u32.to_le_bytes());
    wav.extend(2_u16.to_le_bytes());
    wav.extend(16_u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(256_u32.to_le_bytes());
    for index in 0_i16..128 {
        wav.extend((600 + 88 * index).to_le_bytes());
    }
    let mut stream = BrstmStreamPlayer::from_wav(&wav).unwrap();
    stream.set_loop(Some(0), 0).unwrap();
    stream
}

#[test]
fn sixteen_spatial_voices_mix_at_once() {
    let mut m = mixer(16);
    let ids: Vec<_> = (0..16)
        .map(|i| {
            m.play_spatial(constant(320, 1), source(i * 8 - 60, 160))
                .unwrap()
        })
        .collect();
    assert!(ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id)));
    assert_eq!(m.active_voices(), 16);
    let sample = block::<1>(&mut m)[0];
    assert!(sample[0] > 1200 && sample[1] > 1200);
}

#[test]
fn priority_steals_the_oldest_of_equal_low_voices_even_after_swap() {
    let mut m = mixer(4);
    let temporary = m.play(constant(200, 0)).unwrap();
    let oldest = m.play(constant(1000, 3)).unwrap();
    let surviving = m.play(constant(2000, 3)).unwrap();
    let newest = m.play(constant(2000, 3)).unwrap();
    assert!(m.stop(temporary));
    let loud = m.play(constant(2000, 4)).unwrap();
    assert!(m.play(constant(1000, 5)).is_some());
    assert!(!m.stop(oldest));
    assert!(m.stop(surviving) && m.stop(newest) && m.stop(loud));
}

#[test]
fn reprioritized_voice_is_preserved_over_previously_stronger_voice() {
    let mut m = mixer(2);
    let a = m.play(constant(200, 0)).unwrap();
    let b = m.play(constant(200, 4)).unwrap();
    assert!(m.set_voice_priority(a, 10));
    assert!(m.play(constant(400, 6)).is_some());
    assert!(!m.set_voice_priority(b, 11));
    assert!(m.stop(a));
}

#[test]
fn completed_voice_releases_capacity_before_the_next_mix() {
    let mut m = mixer(1);
    let ended = m.play(voice(vec![100], 200, false)).unwrap();
    block::<1>(&mut m);
    assert!(m.play(constant(400, 1)).is_some());
    assert!(!m.stop(ended));
}

#[test]
fn empty_sample_cannot_evict_a_live_voice() {
    let mut m = mixer(1);
    let live = m.play(constant(400, 1)).unwrap();
    assert!(m.play(voice(Vec::new(), 255, false)).is_none());
    assert!(m.stop(live));
}

#[test]
fn zero_capacity_disallows_spatial_and_fixed_voices() {
    let mut m = mixer(0);
    assert!(m.play(constant(400, 1)).is_none());
    assert!(m.play_spatial(constant(400, 1), source(0, 100)).is_none());
}

#[test]
fn opposite_emitters_favor_opposite_channels() {
    let mut m = mixer(1);
    let id = m.play_spatial(constant(8000, 1), source(-50, 100)).unwrap();
    let left = block::<1>(&mut m)[0];
    assert!(m.move_voice(id, source(50, 100)));
    let right = block::<1>(&mut m)[0];
    assert!(left[0] > left[1] && right[1] > right[0]);
    assert!((i32::from(left[0]) - i32::from(right[1])).abs() < 40);
}

#[test]
fn distance_reduces_total_amplitude_and_has_a_silent_boundary() {
    let mut m = mixer(1);
    let id = m.play_spatial(constant(8000, 1), source(0, 100)).unwrap();
    let near = block::<1>(&mut m)[0];
    m.move_voice(id, source(75, 100));
    let far = block::<1>(&mut m)[0];
    m.move_voice(id, source(100, 100));
    assert!(near[0] + near[1] > 3 * (far[0] + far[1]));
    assert_eq!(block::<1>(&mut m), [[0; 2]]);
}

#[test]
fn moving_listener_repositions_a_live_emitter() {
    let mut m = mixer(1);
    m.play_spatial(constant(8000, 1), source(0, 100)).unwrap();
    m.set_listener_x(-35);
    let right = block::<1>(&mut m)[0];
    m.set_listener_x(35);
    let left = block::<1>(&mut m)[0];
    assert!(right[1] > right[0] && left[0] > left[1]);
}

#[test]
fn position_extremes_and_zero_range_are_bounded() {
    let mut m = mixer(1);
    let id = m
        .play_spatial(constant(8000, 1), source(i32::MIN, 100))
        .unwrap();
    m.set_listener_x(i32::MAX);
    assert_eq!(block::<2>(&mut m), [[0; 2]; 2]);
    assert!(m.move_voice(id, source(i32::MAX, 0)));
    assert!(block::<1>(&mut m)[0].iter().all(|sample| *sample > 0));
}

#[test]
fn inaudible_spatial_voice_does_not_duck_music() {
    let mut m = mixer(1);
    m.set_bgm(Some(music()), 0);
    let mut reference = NativeAudioMixer::from_snapshot(&m.snapshot());
    m.play_spatial(constant(8000, 1), source(400, 20)).unwrap();
    assert_eq!(block::<80>(&mut m), block::<80>(&mut reference));
}

#[test]
fn default_hard_pause_freezes_voice_and_music() {
    let mut m = mixer(1);
    m.set_bgm(Some(music()), 0);
    m.play(voice(vec![400, 600, 800, 1000], 3, true)).unwrap();
    block::<5>(&mut m);
    let mut reference = NativeAudioMixer::from_snapshot(&m.snapshot());
    let cursor = m.bgm_position();
    m.set_paused(true);
    assert_eq!(block::<24>(&mut m), [[0; 2]; 24]);
    assert_eq!(m.bgm_position(), cursor);
    m.set_paused(false);
    assert_eq!(block::<24>(&mut m), block::<24>(&mut reference));
}

#[test]
fn pause_preview_is_ducked_and_stage_cursor_does_not_move() {
    let mut m = mixer(1);
    m.set_bgm(Some(music()), 0);
    block::<8>(&mut m);
    let mut reference = NativeAudioMixer::from_snapshot(&m.snapshot());
    let cursor = m.bgm_position();
    m.set_pause_duck_q15(Some(8192));
    m.set_paused(true);
    let preview = block::<12>(&mut m);
    assert_eq!(m.bgm_position(), cursor);
    let original = block::<12>(&mut reference);
    assert_eq!(
        preview,
        original.map(|frame| frame.map(|sample| sample / 4))
    );
    m.set_paused(false);
    assert_eq!(block::<12>(&mut m), original);
}

#[test]
fn preview_never_emits_gameplay_voices() {
    let mut m = mixer(2);
    m.set_bgm(Some(music()), 0);
    let mut without_sfx = NativeAudioMixer::from_snapshot(&m.snapshot());
    m.play(constant(30_000, 250)).unwrap();
    for candidate in [&mut m, &mut without_sfx] {
        candidate.set_pause_duck_q15(Some(18_000));
        candidate.set_paused(true);
    }
    assert_eq!(block::<12>(&mut m), block::<12>(&mut without_sfx));
}

#[test]
fn pause_preview_snapshot_keeps_preview_and_stage_cursors() {
    let mut m = mixer(2);
    m.set_bgm(Some(music()), 0);
    m.set_pause_duck_q15(Some(8192));
    m.set_paused(true);
    block::<15>(&mut m);
    let mut restored = NativeAudioMixer::from_snapshot(&m.snapshot());
    assert_eq!(block::<31>(&mut m), block::<31>(&mut restored));
    m.set_paused(false);
    restored.set_paused(false);
    assert_eq!(block::<31>(&mut m), block::<31>(&mut restored));
}

#[test]
fn spatial_snapshot_preserves_voice_cursors_priority_and_handle_sequence() {
    let mut m = mixer(2);
    m.set_listener_x(15);
    let low = m
        .play_spatial(voice(vec![210, 490, 820], 1, true), source(-10, 90))
        .unwrap();
    let high = m
        .play_spatial(voice(vec![1200, 1400, 600], 5, true), source(60, 90))
        .unwrap();
    block::<7>(&mut m);
    let mut restored = NativeAudioMixer::from_snapshot(&m.snapshot());
    for candidate in [&mut m, &mut restored] {
        candidate.set_listener_x(40);
    }
    assert_eq!(block::<11>(&mut m), block::<11>(&mut restored));
    assert_eq!(m.play(constant(1200, 2)), restored.play(constant(1200, 2)));
    assert!(!m.stop(low) && !restored.stop(low));
    assert!(m.stop(high) && restored.stop(high));
    assert_eq!(block::<8>(&mut m), block::<8>(&mut restored));
}
