//! Fixed-capacity deterministic stereo mixer.

use crate::stream::BrstmStreamPlayer;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixRate {
    Hz32000,
    Hz48000,
}
impl MixRate {
    pub const fn hz(self) -> u32 {
        match self {
            Self::Hz32000 => 32_000,
            Self::Hz48000 => 48_000,
        }
    }
}

type StemBuffers<'a> = (&'a mut [[i16; 2]], &'a mut [[i16; 2]]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VoiceHandle(u64);

/// Horizontal world-space emitter. Gain reaches zero at `range` units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpatialSource {
    pub x: i32,
    pub range: u32,
}

impl SpatialSource {
    fn gains(self, listener_x: i32) -> (u32, u32) {
        let range = i64::from(self.range.max(1));
        let dx = (i64::from(self.x) - i64::from(listener_x)).clamp(-range, range);
        let pan = (64 + dx * 64 / range).clamp(0, 127) as u8;
        let gain = ((range - dx.abs()) * 32768 / range) as u32;
        let (left, right) = pan_gains(pan);
        (left * gain / 32768, right * gain / 32768)
    }
}

#[derive(Clone, Debug)]
pub struct PcmVoice {
    samples: Arc<[i16]>,
    source_rate: u32,
    cursor_q16: u64,
    step_q16: u32,
    looping: bool,
    volume: Ramp,
    muted: bool,
    gains: (u32, u32),
    spatial: Option<SpatialSource>,
    priority: u8,
    id: VoiceHandle,
}

#[derive(Clone, Copy, Debug)]
struct Ramp {
    current: i32,
    target: i32,
    left: u32,
}
impl Ramp {
    fn set(&mut self, target: i32, frames: u32) {
        self.target = target;
        self.left = frames;
        if frames == 0 {
            self.current = target;
        }
    }
    fn step(&mut self) -> i32 {
        if self.left != 0 {
            let d = self.target - self.current;
            let n = i64::from(self.left);
            self.current += (i64::from(d) / n) as i32;
            self.left -= 1;
            if self.left == 0 {
                self.current = self.target;
            }
        }
        self.current
    }
}

impl PcmVoice {
    pub fn new(samples: Vec<i16>, source_rate: u32, looping: bool, priority: u8, pan: u8) -> Self {
        Self {
            samples: samples.into(),
            source_rate: source_rate.max(1),
            cursor_q16: 0,
            step_q16: 1 << 16,
            looping,
            volume: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            muted: false,
            gains: pan_gains(pan),
            spatial: None,
            priority,
            id: VoiceHandle(0),
        }
    }
    pub fn set_pitch_q16(&mut self, ratio: u32, output_rate: MixRate) {
        self.step_q16 = ((u64::from(self.source_rate) * u64::from(ratio.max(1)))
            / u64::from(output_rate.hz()))
        .clamp(1, u64::from(u32::MAX)) as u32;
    }
    pub fn ramp_volume_q15(&mut self, target: u16, frames: u32) {
        self.volume.set(i32::from(target.min(32768)), frames);
    }
    pub fn handle(&self) -> VoiceHandle {
        self.id
    }
    pub fn priority(&self) -> u8 {
        self.priority
    }
    fn update_emitter(&mut self, listener_x: i32) {
        if let Some(source) = self.spatial {
            self.gains = source.gains(listener_x);
        }
    }
    fn has_audio(&self) -> bool {
        !self.samples.is_empty()
            && (self.looping || self.cursor_q16 >> 16 < self.samples.len() as u64)
    }
    fn next(&mut self) -> Option<i16> {
        if self.samples.is_empty() {
            return None;
        }
        let end = (self.samples.len() as u64) << 16;
        if self.cursor_q16 >= end {
            if !self.looping {
                return None;
            }
            self.cursor_q16 %= end;
        }
        let at = (self.cursor_q16 >> 16) as usize;
        let next = if at + 1 == self.samples.len() {
            if self.looping {
                0
            } else {
                at
            }
        } else {
            at + 1
        };
        let frac = (self.cursor_q16 & 0xffff) as i64;
        let s = (i64::from(self.samples[at])
            + (((i64::from(self.samples[next]) - i64::from(self.samples[at])) * frac) >> 16))
            as i32;
        let volume = self.volume.step();
        self.cursor_q16 = self.cursor_q16.saturating_add(u64::from(self.step_q16));
        Some((s * volume / 32768) as i16)
    }
}

/// Fixed-tick mix controls. All streams are supplied by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MusicState {
    pub percussion: bool,
    pub hurry: bool,
    pub underwater: bool,
    pub priority: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioBus {
    Music,
    Effects,
}

/// Presets for authored acoustic zones. Room processing applies to the effects bus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoomReverb {
    #[default]
    Dry,
    Cavern,
    StoneHall,
    HauntedRoom,
}

/// Mix targets for a zone, expressed in Q15 so snapshots remain bit-exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneAcoustics {
    pub room: RoomReverb,
    pub low_pass_q15: u16,
    pub duck_q15: u16,
}

impl ZoneAcoustics {
    pub const fn for_room(room: RoomReverb) -> Self {
        let (low_pass_q15, duck_q15) = match room {
            RoomReverb::Dry => (0, 32768),
            RoomReverb::Cavern => (12288, 24576),
            RoomReverb::StoneHall => (8192, 28672),
            RoomReverb::HauntedRoom => (20480, 20480),
        };
        Self {
            room,
            low_pass_q15,
            duck_q15,
        }
    }
}

#[derive(Clone)]
struct Echo {
    ring: Vec<[i64; 2]>,
    cursor: usize,
    wet: i64,
    feedback: i64,
}

impl Echo {
    fn new(room: RoomReverb, rate: MixRate) -> Option<Self> {
        let (milliseconds, wet, feedback) = match room {
            RoomReverb::Dry => return None,
            RoomReverb::Cavern => (120, 12288, 14336),
            RoomReverb::StoneHall => (76, 8192, 10240),
            RoomReverb::HauntedRoom => (180, 10240, 17408),
        };
        Some(Self {
            ring: vec![[0; 2]; (rate.hz() * milliseconds / 1000) as usize],
            cursor: 0,
            wet,
            feedback,
        })
    }

    fn mix(&mut self, dry: &mut [i64; 2]) {
        let delayed = self.ring[self.cursor];
        for channel in 0..2 {
            // Mix mostly same-side reflection with some cross-room energy.
            let reflected = (delayed[channel] * 3 + delayed[1 - channel]) / 4;
            self.ring[self.cursor][channel] =
                (dry[channel] + reflected * self.feedback / 32768).clamp(-(1 << 26), 1 << 26);
            dry[channel] += reflected * self.wet / 32768;
        }
        self.cursor = (self.cursor + 1) % self.ring.len();
    }
}

#[derive(Clone)]
pub struct NativeAudioMixer {
    rate: MixRate,
    voices: Vec<PcmVoice>,
    max_voices: usize,
    next_id: u64,
    listener_x: i32,
    bgm: Option<BrstmStreamPlayer>,
    old_bgm: Option<BrstmStreamPlayer>,
    fanfare: Option<(BrstmStreamPlayer, u32, u32)>,
    percussion: Option<BrstmStreamPlayer>,
    priority: Option<BrstmStreamPlayer>,
    music: MusicState,
    percussion_gain: Ramp,
    priority_gain: Ramp,
    filtered: [i64; 2],
    crossfade_total: u32,
    loop_crossfade_ms: Option<u16>,
    crossfade_left: u32,
    bgm_duck: Ramp,
    duck_target_q15: u16,
    muted: bool,
    paused: bool,
    pause_gain_q15: Option<u16>,
    pause_preview: Option<BrstmStreamPlayer>,
    pause_filtered: [i64; 2],
    master: Ramp,
    music_bus: Ramp,
    effects_bus: Ramp,
    music_muted: bool,
    effects_muted: bool,
    room: RoomReverb,
    echo: Option<Echo>,
    previous_echo: Option<Echo>,
    room_blend: Ramp,
    zone_low_pass: Ramp,
    zone_duck: Ramp,
}

/// Opaque in-process snapshot. Sample data is shared and playback state is owned.
#[derive(Clone)]
pub struct MixerSnapshot(NativeAudioMixer);

impl NativeAudioMixer {
    pub fn snapshot(&self) -> MixerSnapshot {
        MixerSnapshot(self.clone())
    }

    pub fn from_snapshot(snapshot: &MixerSnapshot) -> Self {
        snapshot.0.clone()
    }

    pub fn new(rate: MixRate, max_voices: usize) -> Self {
        Self {
            rate,
            voices: Vec::with_capacity(max_voices),
            max_voices,
            next_id: 1,
            listener_x: 0,
            bgm: None,
            old_bgm: None,
            fanfare: None,
            percussion: None,
            priority: None,
            music: MusicState::default(),
            percussion_gain: Ramp {
                current: 0,
                target: 0,
                left: 0,
            },
            priority_gain: Ramp {
                current: 0,
                target: 0,
                left: 0,
            },
            filtered: [0; 2],
            crossfade_total: 0,
            loop_crossfade_ms: None,
            crossfade_left: 0,
            bgm_duck: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            duck_target_q15: 16384,
            muted: false,
            paused: false,
            pause_gain_q15: None,
            pause_preview: None,
            pause_filtered: [0; 2],
            music_muted: false,
            effects_muted: false,
            room: RoomReverb::Dry,
            echo: None,
            previous_echo: None,
            room_blend: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            zone_low_pass: Ramp {
                current: 0,
                target: 0,
                left: 0,
            },
            zone_duck: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            master: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            music_bus: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
            effects_bus: Ramp {
                current: 32768,
                target: 32768,
                left: 0,
            },
        }
    }
    pub fn rate(&self) -> MixRate {
        self.rate
    }
    pub fn active_voices(&self) -> usize {
        self.voices.len()
    }
    pub fn bgm_position(&self) -> Option<usize> {
        self.bgm.as_ref().map(BrstmStreamPlayer::position)
    }
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.paused = paused;
            self.refresh_pause_preview();
        }
    }
    /// Opt into a ducked copy of the base music while paused. The stage
    /// cursor, SFX, ramps and adaptive layers remain frozen.
    pub fn set_pause_duck_q15(&mut self, gain: Option<u16>) {
        let was_enabled = self.pause_gain_q15.is_some();
        self.pause_gain_q15 = gain.map(|gain| gain.min(32768));
        if was_enabled != gain.is_some() {
            self.refresh_pause_preview();
        }
    }
    fn refresh_pause_preview(&mut self) {
        self.pause_filtered = self.filtered;
        self.pause_preview = if self.paused && self.pause_gain_q15.is_some() {
            self.bgm.clone()
        } else {
            None
        };
    }
    pub fn set_listener_x(&mut self, x: i32) {
        if self.listener_x != x {
            self.listener_x = x;
            for voice in &mut self.voices {
                voice.update_emitter(x);
            }
        }
    }
    pub fn ramp_master_q15(&mut self, target: u16, frames: u32) {
        self.master.set(i32::from(target.min(32768)), frames);
    }
    /// Set a bus level or ramp it over the given number of output frames.
    pub fn ramp_bus_q15(&mut self, bus: AudioBus, target: u16, frames: u32) {
        let ramp = match bus {
            AudioBus::Music => &mut self.music_bus,
            AudioBus::Effects => &mut self.effects_bus,
        };
        ramp.set(i32::from(target.min(32768)), frames);
    }

    pub fn set_room(&mut self, room: RoomReverb) {
        if self.room != room {
            self.echo = Echo::new(room, self.rate);
            self.previous_echo = None;
            self.room_blend.set(32768, 0);
            self.room = room;
        }
    }

    pub fn set_zone_acoustics(&mut self, zone: ZoneAcoustics, frames: u32) {
        if self.room != zone.room {
            self.previous_echo = if frames == 0 { None } else { self.echo.take() };
            self.echo = Echo::new(zone.room, self.rate);
            self.room = zone.room;
            self.room_blend.set(0, 0);
            self.room_blend.set(32768, frames);
        }
        let low_pass = i32::from(zone.low_pass_q15.min(32768));
        if self.zone_low_pass.target != low_pass {
            self.zone_low_pass.set(low_pass, frames);
        }
        let duck = i32::from(zone.duck_q15.min(32768));
        if self.zone_duck.target != duck {
            self.zone_duck.set(duck, frames);
        }
    }

    pub fn set_bus_muted(&mut self, bus: AudioBus, muted: bool) {
        match bus {
            AudioBus::Music => self.music_muted = muted,
            AudioBus::Effects => self.effects_muted = muted,
        }
    }

    pub fn set_duck_q15(&mut self, target: u16) {
        self.duck_target_q15 = target.min(32768);
    }
    pub fn music_state(&self) -> MusicState {
        self.music
    }

    pub fn stem_positions(&self) -> (Option<usize>, Option<usize>) {
        (
            self.percussion.as_ref().map(BrstmStreamPlayer::position),
            self.priority.as_ref().map(BrstmStreamPlayer::position),
        )
    }

    /// Install an aligned percussion stem and a separate priority track.
    /// Percussion advances alongside the base track, even while inaudible.
    pub fn set_music_stems(
        &mut self,
        percussion: Option<BrstmStreamPlayer>,
        priority: Option<BrstmStreamPlayer>,
    ) {
        self.percussion = percussion;
        self.priority = priority;
        self.apply_loop_crossfade();
        self.percussion_gain
            .set(if self.music.percussion { 32768 } else { 0 }, 0);
        self.priority_gain
            .set(if self.music.priority { 32768 } else { 0 }, 0);
        self.retune();
    }

    pub fn set_music_state(&mut self, state: MusicState) {
        const FADE: u32 = 64;
        if self.music.percussion != state.percussion {
            self.percussion_gain
                .set(if state.percussion { 32768 } else { 0 }, FADE);
        }
        if self.music.priority != state.priority {
            if state.priority {
                if let Some(stream) = &mut self.priority {
                    stream.rewind();
                }
            }
            self.priority_gain
                .set(if state.priority { 32768 } else { 0 }, FADE);
        }
        let retune = self.music.hurry != state.hurry;
        self.music = state;
        if retune {
            self.retune();
            if let Some(track) = &mut self.pause_preview {
                track.set_pitch_q16(music_step(self.rate, track.sample_rate(), state.hurry));
            }
        }
    }

    fn retune(&mut self) {
        for track in [&mut self.bgm, &mut self.old_bgm, &mut self.percussion]
            .into_iter()
            .flatten()
        {
            track.set_pitch_q16(music_step(self.rate, track.sample_rate(), self.music.hurry));
        }
        if let Some(track) = &mut self.priority {
            track.set_pitch_q16(music_step(self.rate, track.sample_rate(), false));
        }
    }

    /// Apply a source-time crossfade to looping music and all adaptive stems.
    /// Current cursors and the pause preview's independent cursor are preserved.
    pub fn set_loop_crossfade_ms(&mut self, milliseconds: u16) {
        self.loop_crossfade_ms = Some(milliseconds);
        self.apply_loop_crossfade();
    }

    fn apply_loop_crossfade(&mut self) {
        if let Some(milliseconds) = self.loop_crossfade_ms {
            for stream in [
                &mut self.bgm,
                &mut self.old_bgm,
                &mut self.percussion,
                &mut self.priority,
                &mut self.pause_preview,
            ]
            .into_iter()
            .flatten()
            {
                stream.set_loop_crossfade_ms(milliseconds);
            }
        }
    }

    pub fn set_bgm(&mut self, next: Option<BrstmStreamPlayer>, crossfade_frames: u32) {
        self.old_bgm = if crossfade_frames > 0 {
            self.bgm.take()
        } else {
            None
        };
        self.bgm = next;
        self.apply_loop_crossfade();
        self.crossfade_total = crossfade_frames;
        self.crossfade_left = crossfade_frames;
        if let Some(track) = &mut self.percussion {
            track.rewind();
        }
        self.retune();
        if crossfade_frames == 0 {
            self.old_bgm = None;
        }
        self.refresh_pause_preview();
    }
    pub fn play_spatial(
        &mut self,
        mut voice: PcmVoice,
        source: SpatialSource,
    ) -> Option<VoiceHandle> {
        voice.spatial = Some(source);
        voice.update_emitter(self.listener_x);
        self.play(voice)
    }
    /// Change an active emitter without disturbing its playback cursor.
    pub fn move_voice(&mut self, handle: VoiceHandle, source: SpatialSource) -> bool {
        let Some(voice) = self.voices.iter_mut().find(|voice| voice.id == handle) else {
            return false;
        };
        voice.spatial = Some(source);
        voice.update_emitter(self.listener_x);
        true
    }
    pub fn set_voice_muted(&mut self, handle: VoiceHandle, muted: bool) -> bool {
        let Some(voice) = self.voices.iter_mut().find(|voice| voice.id == handle) else {
            return false;
        };
        voice.muted = muted;
        true
    }

    pub fn ramp_voice_q15(&mut self, handle: VoiceHandle, target: u16, frames: u32) -> bool {
        let Some(voice) = self.voices.iter_mut().find(|voice| voice.id == handle) else {
            return false;
        };
        voice.ramp_volume_q15(target, frames);
        true
    }

    pub fn set_voice_priority(&mut self, handle: VoiceHandle, priority: u8) -> bool {
        let Some(voice) = self.voices.iter_mut().find(|voice| voice.id == handle) else {
            return false;
        };
        voice.priority = priority;
        true
    }
    pub fn play(&mut self, mut voice: PcmVoice) -> Option<VoiceHandle> {
        if self.max_voices == 0 || !voice.has_audio() {
            return None;
        }
        self.voices.retain(PcmVoice::has_audio);
        if self.voices.len() == self.max_voices {
            let (i, lowest) = self
                .voices
                .iter()
                .enumerate()
                .min_by_key(|(_, v)| (v.priority, v.id.0))?;
            if voice.priority <= lowest.priority {
                return None;
            }
            self.voices.swap_remove(i);
        }
        let handle = VoiceHandle(self.next_id);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        voice.id = handle;
        self.voices.push(voice);
        Some(handle)
    }
    pub fn stop(&mut self, handle: VoiceHandle) -> bool {
        if let Some(i) = self.voices.iter().position(|v| v.id == handle) {
            self.voices.swap_remove(i);
            true
        } else {
            false
        }
    }
    /// Mix into caller-owned stereo frames. This method performs no allocation.
    /// Play a user-supplied one-shot on the music bus. Base music keeps
    /// its position and blends back in before the fanfare ends.
    pub fn play_fanfare(&mut self, mut player: BrstmStreamPlayer, fade_frames: u32) {
        let _ = player.set_loop(None, 0);
        player.rewind();
        player.set_pitch_q16(music_step(self.rate, player.sample_rate(), false));
        self.fanfare = Some((player, fade_frames, 0));
    }

    pub fn mix(&mut self, output: &mut [[i16; 2]]) {
        self.mix_inner(output, None);
    }

    /// Capture post-bus, post-master stems in the same pass as the master.
    /// Each stem is limited independently for WAV export. Master limiting
    /// applies to the sum of the unbounded bus signals.
    pub fn mix_stems(
        &mut self,
        master: &mut [[i16; 2]],
        music: &mut [[i16; 2]],
        effects: &mut [[i16; 2]],
    ) {
        assert_eq!(master.len(), music.len());
        assert_eq!(master.len(), effects.len());
        self.mix_inner(master, Some((music, effects)));
    }

    fn mix_inner(&mut self, output: &mut [[i16; 2]], mut stems: Option<StemBuffers<'_>>) {
        if self.paused {
            if let (Some(preview), Some(gain)) = (&mut self.pause_preview, self.pause_gain_q15) {
                let gain = i64::from(gain) * i64::from(self.master.current) / 32768
                    * i64::from(self.music_bus.current)
                    / 32768;
                for frame in output.iter_mut() {
                    let mut sample = preview.next_stereo().unwrap_or([0, 0]).map(i64::from);
                    filter_music(&mut sample, &mut self.pause_filtered, self.music.underwater);
                    *frame = if self.muted || self.music_muted {
                        [0, 0]
                    } else {
                        sample.map(|channel| soft_limit(channel * gain / 32768))
                    };
                }
            } else {
                output.fill([0, 0]);
            }
            if let Some((music, effects)) = stems {
                music.copy_from_slice(output);
                effects.fill([0, 0]);
            }
            return;
        }
        for (frame_index, frame) in output.iter_mut().enumerate() {
            let effects_gain = i64::from(self.effects_bus.step());
            let music_gain = i64::from(self.music_bus.step());
            let effects_gain = if self.effects_muted { 0 } else { effects_gain };
            let music_gain = if self.music_muted { 0 } else { music_gain };
            let sfx_active = effects_gain != 0
                && self
                    .voices
                    .iter()
                    .any(|voice| !voice.muted && voice.gains != (0, 0) && voice.has_audio());
            let zone_duck = self.zone_duck.step();
            let duck_target = if sfx_active {
                i32::from(self.duck_target_q15) * zone_duck / 32768
            } else {
                32768
            };
            if self.bgm_duck.target != duck_target {
                self.bgm_duck.set(duck_target, 64);
            }
            let duck = self.bgm_duck.step();
            let mut sum = [0i64; 2];
            if let Some(bgm) = &mut self.bgm {
                if let Some(s) = bgm.next_stereo() {
                    let gain = if self.crossfade_total == 0 {
                        32768
                    } else {
                        (32768u64 * u64::from(self.crossfade_total - self.crossfade_left)
                            / u64::from(self.crossfade_total)) as i64
                    };
                    sum[0] += i64::from(s[0]) * gain / 32768 * i64::from(duck) / 32768;
                    sum[1] += i64::from(s[1]) * gain / 32768 * i64::from(duck) / 32768;
                }
            }
            if let Some(old) = &mut self.old_bgm {
                if let Some(s) = old.next_stereo() {
                    let gain = if self.crossfade_total == 0 {
                        0
                    } else {
                        (32768u64 * u64::from(self.crossfade_left)
                            / u64::from(self.crossfade_total)) as i64
                    };
                    sum[0] += i64::from(s[0]) * gain / 32768 * i64::from(duck) / 32768;
                    sum[1] += i64::from(s[1]) * gain / 32768 * i64::from(duck) / 32768;
                }
            }
            let percussion = i64::from(self.percussion_gain.step());
            if let Some(sample) = self
                .percussion
                .as_mut()
                .and_then(BrstmStreamPlayer::next_stereo)
            {
                for (sum, sample) in sum.iter_mut().zip(sample) {
                    *sum += i64::from(sample) * percussion / 32768 * i64::from(duck) / 32768;
                }
            }
            let priority = i64::from(self.priority_gain.step());
            if let Some(sample) = self
                .priority
                .as_mut()
                .filter(|_| priority != 0)
                .and_then(BrstmStreamPlayer::next_stereo)
            {
                for (sum, sample) in sum.iter_mut().zip(sample) {
                    let sample = i64::from(sample) * i64::from(duck) / 32768;
                    *sum = (*sum * (32768 - priority) + sample * priority) / 32768;
                }
            }
            let tone = self.zone_low_pass.step();
            if self.music.underwater || tone == 0 {
                filter_music(&mut sum, &mut self.filtered, self.music.underwater);
            } else {
                let dry = sum;
                filter_music(&mut sum, &mut self.filtered, true);
                for (wet, raw) in sum.iter_mut().zip(dry) {
                    *wet = raw + (*wet - raw) * i64::from(tone) / 32768;
                }
            }
            if let Some((player, fade, age)) = &mut self.fanfare {
                let remaining = player.remaining_frames();
                if let Some(sample) = player.next_stereo() {
                    let gain = if *fade == 0 {
                        32768
                    } else {
                        let span = u64::from(*fade);
                        let edge = u64::from(*age).min(remaining.saturating_sub(1)).min(span);
                        (edge * 32768 / span) as i64
                    };
                    for (base, new) in sum.iter_mut().zip(sample) {
                        *base = (*base * (32768 - gain) + i64::from(new) * gain) / 32768;
                    }
                    *age = age.saturating_add(1);
                }
                if remaining <= 1 {
                    self.fanfare = None;
                }
            }
            let mut effects = [0_i64; 2];
            let mut i = 0;
            while i < self.voices.len() {
                let voice = &mut self.voices[i];
                let (l, r) = voice.gains;
                if let Some(sample) = voice.next() {
                    if !voice.muted {
                        effects[0] += i64::from(sample) * i64::from(l) / 32768;
                        effects[1] += i64::from(sample) * i64::from(r) / 32768;
                    }
                    i += 1;
                } else {
                    self.voices.swap_remove(i);
                }
            }
            let mut previous = effects;
            if let Some(echo) = &mut self.echo {
                echo.mix(&mut effects);
            }
            if self.room_blend.left != 0 {
                if let Some(echo) = &mut self.previous_echo {
                    echo.mix(&mut previous);
                }
                let blend = i64::from(self.room_blend.step());
                for (current, old) in effects.iter_mut().zip(previous) {
                    *current = old + (*current - old) * blend / 32768;
                }
                if self.room_blend.left == 0 {
                    self.previous_echo = None;
                }
            }
            let music = sum.map(|value| value * music_gain / 32768);
            let effects = effects.map(|value| value * effects_gain / 32768);
            if self.crossfade_left > 0 {
                self.crossfade_left -= 1;
                if self.crossfade_left == 0 {
                    self.old_bgm = None;
                }
            }
            let master = i64::from(self.master.step());
            let limit = |value| {
                if self.muted {
                    0
                } else {
                    soft_limit(value * master / 32768)
                }
            };
            *frame = [limit(music[0] + effects[0]), limit(music[1] + effects[1])];
            if let Some((music_out, effects_out)) = &mut stems {
                music_out[frame_index] = music.map(limit);
                effects_out[frame_index] = effects.map(limit);
            }
        }
    }
}

fn music_step(output: MixRate, sample_rate: u32, hurry: bool) -> u32 {
    let speed = if hurry { 81920 } else { 65536 }; // 1.25 or 1.0 in Q16.
    (u64::from(sample_rate) * speed / u64::from(output.hz())).clamp(1, u64::from(u32::MAX)) as u32
}

fn pan_gains(pan: u8) -> (u32, u32) {
    let p = u32::from(pan.min(127));
    ((127 - p) * 32768 / 127, p * 32768 / 127)
}
fn filter_music(sample: &mut [i64; 2], history: &mut [i64; 2], underwater: bool) {
    for (channel, filtered) in sample.iter_mut().zip(history) {
        if underwater {
            *filtered += (*channel * 256 - *filtered) / 8;
            *channel = *filtered / 256;
        } else {
            *filtered = *channel * 256;
        }
    }
}

fn soft_limit(x: i64) -> i16 {
    let magnitude = u128::from(x.unsigned_abs());
    let y = if magnitude <= 24576 {
        magnitude
    } else {
        let excess = magnitude - 24576;
        24576 + excess * 8191 / (excess + 8191)
    };
    let y = y.min(32767) as i64;
    (if x < 0 { -y } else { y }).clamp(-32768, 32767) as i16
}
pub fn pcm_digest(samples: &[[i16; 2]]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for frame in samples {
        for s in frame {
            for b in s.to_le_bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    fn voice(data: &[i16], priority: u8, pan: u8) -> PcmVoice {
        PcmVoice::new(data.to_vec(), 32000, false, priority, pan)
    }
    fn bgm(sample: u8) -> BrstmStreamPlayer {
        let (mut bytes, configs) = crate::stream::tests::parsed();
        for (header, end) in [(400, 416), (416, 432), (432, 440), (440, 448)] {
            bytes[header] = 0;
            bytes[header + 1..end].fill(sample);
        }
        let parsed = game_files::brstm::parse(&bytes).unwrap();
        BrstmStreamPlayer::from_brstm(&parsed, 0, &configs).unwrap()
    }
    #[test]
    fn creates_both_mix_rates() {
        assert_eq!(
            NativeAudioMixer::new(MixRate::Hz32000, 2).rate(),
            MixRate::Hz32000
        );
        assert_eq!(MixRate::Hz48000.hz(), 48000);
    }
    #[test]
    fn plays_mono_voice_centered() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 4);
        m.play(voice(&[12000], 1, 64));
        let mut o = [[0; 2]; 1];
        m.mix(&mut o);
        assert!(o[0][0] > 0 && o[0][1] > 0);
    }
    #[test]
    fn hard_left_pan_silences_right() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[10000], 1, 0));
        let mut o = [[0; 2]; 1];
        m.mix(&mut o);
        assert_eq!(o[0][1], 0);
        assert!(o[0][0] > 0);
    }
    #[test]
    fn hard_right_pan_silences_left() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[10000], 1, 127));
        let mut o = [[0; 2]; 1];
        m.mix(&mut o);
        assert_eq!(o[0][0], 0);
        assert!(o[0][1] > 0);
    }
    #[test]
    fn volume_ramp_reaches_exact_target() {
        let mut v = voice(&[10000; 4], 1, 64);
        v.ramp_volume_q15(0, 2);
        assert!(v.next().unwrap() > 0);
        assert_eq!(v.next(), Some(0));
    }
    #[test]
    fn pitch_ratio_advances_source_cursor() {
        let mut v = voice(&[100, 200, 300, 400], 1, 64);
        v.set_pitch_q16(2 << 16, MixRate::Hz32000);
        assert_eq!(v.next(), Some(100));
        assert_eq!(v.next(), Some(300));
    }
    #[test]
    fn voice_ends_at_pcm_boundary() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[9], 1, 64));
        let mut o = [[0; 2]; 2];
        m.mix(&mut o);
        assert_eq!(o[1], [0, 0]);
        assert_eq!(m.active_voices(), 0);
    }
    #[test]
    fn looping_voice_wraps() {
        let mut v = PcmVoice::new(vec![1, 2], 32000, true, 1, 64);
        assert_eq!(v.next(), Some(1));
        assert_eq!(v.next(), Some(2));
        assert_eq!(v.next(), Some(1));
    }
    #[test]
    fn higher_priority_steals_low_priority_voice() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 1);
        let low = m.play(voice(&[1; 8], 2, 64)).unwrap();
        let high = m.play(voice(&[2; 8], 8, 64)).unwrap();
        assert_ne!(low, high);
        assert_eq!(m.active_voices(), 1);
    }
    #[test]
    fn equal_priority_does_not_steal() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 1);
        m.play(voice(&[1], 2, 64));
        assert!(m.play(voice(&[2], 2, 64)).is_none());
    }
    #[test]
    fn stop_uses_voice_handle() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        let h = m.play(voice(&[1; 4], 2, 64)).unwrap();
        assert!(m.stop(h));
        assert!(!m.stop(h));
    }
    #[test]
    fn mute_outputs_silence() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[12000], 1, 64));
        m.set_muted(true);
        let mut o = [[5, 5]];
        m.mix(&mut o);
        assert_eq!(o, [[0, 0]]);
    }
    #[test]
    fn pause_freezes_mix_as_silence() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[12000], 1, 64));
        m.set_paused(true);
        let mut o = [[5, 5]];
        m.mix(&mut o);
        assert_eq!(o, [[0, 0]]);
        assert_eq!(m.active_voices(), 1);
    }
    #[test]
    fn master_ramp_can_fade_to_silence() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.play(voice(&[12000; 4], 1, 64));
        m.ramp_master_q15(0, 2);
        let mut o = [[0; 2]; 2];
        m.mix(&mut o);
        assert_eq!(o[1], [0, 0]);
    }
    #[test]
    fn limiter_bounds_clipped_sum() {
        assert!(soft_limit(100000) < 32000);
        assert!(soft_limit(-100000) > -32000);
        assert_eq!(soft_limit(1000), 1000);
    }
    #[test]
    fn digest_is_repeatable_and_content_sensitive() {
        let a = [[1, -2], [300, -400]];
        assert_eq!(pcm_digest(&a), pcm_digest(&a));
        assert_ne!(pcm_digest(&a), pcm_digest(&[[1, -2], [300, -399]]));
    }
    #[test]
    fn two_second_loop_mix_is_repeatable_without_dropout() {
        let pcm = vec![8192; 32_000];
        let mut a = NativeAudioMixer::new(MixRate::Hz32000, 4);
        let mut b = NativeAudioMixer::new(MixRate::Hz32000, 4);
        a.play(PcmVoice::new(pcm.clone(), 32_000, true, 5, 48));
        b.play(PcmVoice::new(pcm, 32_000, true, 5, 48));
        let mut out_a = vec![[0; 2]; 64_000];
        let mut out_b = vec![[0; 2]; 64_000];
        a.mix(&mut out_a);
        b.mix(&mut out_b);
        assert!(out_a.iter().all(|frame| *frame != [0, 0]));
        assert_eq!(pcm_digest(&out_a), pcm_digest(&out_b));
    }
    #[test]
    fn zero_voice_capacity_rejects_trigger() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 0);
        assert!(m.play(voice(&[1], 1, 64)).is_none());
    }
    #[test]
    fn brstm_bgm_reaches_mix_output() {
        assert_ne!(bgm(0x77).next_stereo(), Some([0, 0]));
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 2);
        m.set_bgm(Some(bgm(0x77)), 0);
        let mut out = [[0; 2]; 1];
        m.mix(&mut out);
        assert!(out[0][0] > 0 && out[0][1] > 0, "{out:?}");
    }
    #[test]
    fn brstm_bgm_is_resampled_to_mixer_rate() {
        let mut m = NativeAudioMixer::new(MixRate::Hz48000, 2);
        m.set_bgm(Some(bgm(0x77)), 0);
        let mut output = [[0; 2]; 3];
        m.mix(&mut output);
        assert_ne!(output, [[0; 2]; 3]);
        assert_eq!(m.bgm_position(), Some(1));
    }
    #[test]
    fn bgm_switch_crossfades_old_into_new_stream() {
        let mut m = NativeAudioMixer::new(MixRate::Hz32000, 1);
        m.set_bgm(Some(bgm(0x77)), 0);
        let mut first = [[0; 2]; 1];
        m.mix(&mut first);
        m.set_bgm(Some(bgm(0x22)), 4);
        let mut fade = [[0; 2]; 5];
        m.mix(&mut fade);
        assert!(fade[0][0] > fade[4][0]);
    }
    #[test]
    fn sfx_activity_ducks_bgm_with_a_ramped_gain() {
        let mut normal = NativeAudioMixer::new(MixRate::Hz32000, 1);
        normal.set_bgm(Some(bgm(0x77)), 0);
        let mut expected = [[0; 2]; 1];
        normal.mix(&mut expected);
        let mut ducked = NativeAudioMixer::new(MixRate::Hz32000, 1);
        ducked.set_bgm(Some(bgm(0x77)), 0);
        ducked.set_duck_q15(0);
        ducked.play(voice(&[0; 16], 1, 64));
        let mut actual = [[0; 2]; 1];
        ducked.mix(&mut actual);
        assert!(actual[0][0] < expected[0][0]);
    }
}
