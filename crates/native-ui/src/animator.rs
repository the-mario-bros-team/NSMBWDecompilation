use std::collections::{BTreeMap, BTreeSet};

use game_files::brlan::{Animation, Target};
use game_files::brlyt::Layout;

pub type TrackTarget = Target;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackMode {
    Loop,
    Once,
    ReverseLoop,
    ReverseOnce,
}

impl PlaybackMode {
    fn direction(self) -> f32 {
        if matches!(self, Self::ReverseLoop | Self::ReverseOnce) {
            -1.0
        } else {
            1.0
        }
    }

    fn loops(self) -> bool {
        matches!(self, Self::Loop | Self::ReverseLoop)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimationSample {
    pub panes: BTreeMap<String, BTreeMap<TrackTarget, f32>>,
    pub materials: BTreeMap<String, BTreeMap<TrackTarget, f32>>,
}

#[derive(Clone, Debug)]
pub struct AnimationPlayer {
    animation: Animation,
    frame: f32,
    mode: PlaybackMode,
    playing: bool,
    weight: f32,
    allowed_names: Option<BTreeSet<String>>,
}

impl AnimationPlayer {
    pub fn new(animation: Animation, mode: PlaybackMode) -> Self {
        let last = animation.frame_count.saturating_sub(1) as f32;
        Self {
            animation,
            frame: if mode.direction() < 0.0 { last } else { 0.0 },
            mode,
            playing: true,
            weight: 1.0,
            allowed_names: None,
        }
    }

    pub fn with_weight(mut self, weight: f32) -> Self {
        self.weight = weight.max(0.0);
        self
    }

    /// Restrict this layer to pane names directly listed in the BRLYT group.
    pub fn for_group(mut self, layout: &Layout, name: &str) -> Self {
        self.allowed_names = layout
            .groups
            .iter()
            .position(|group| group.name == name)
            .map(|selected| {
                let is_descendant_group = |mut parent: Option<usize>| {
                    while let Some(index) = parent {
                        if index == selected {
                            return true;
                        }
                        parent = layout.groups.get(index).and_then(|group| group.parent);
                    }
                    false
                };
                let group_panes: BTreeSet<_> = layout
                    .groups
                    .iter()
                    .enumerate()
                    .filter(|(index, group)| {
                        *index == selected || is_descendant_group(group.parent)
                    })
                    .flat_map(|(_, group)| group.panes.iter().cloned())
                    .collect();
                let descending = self
                    .animation
                    .tag
                    .as_ref()
                    .is_some_and(|tag| tag.descending);
                if !descending {
                    return group_panes;
                }
                let mut names = group_panes.clone();
                for pane in &layout.panes {
                    if pane
                        .parent
                        .is_some_and(|parent| names.contains(&layout.panes[parent].name))
                    {
                        names.insert(pane.name.clone());
                    }
                }
                names
            });
        self
    }

    pub fn frame(&self) -> f32 {
        self.frame
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn seek(&mut self, frame: f32) {
        let last = self.animation.frame_count.saturating_sub(1) as f32;
        self.frame = frame.clamp(0.0, last);
    }

    /// Advance exact 60 Hz ticks. Calling this with the same tick count always
    /// yields the same frame, without wall-clock or floating-time dependence.
    pub fn advance_ticks(&mut self, ticks: u32) {
        if !self.playing || self.animation.frame_count == 0 {
            return;
        }
        let last = self.animation.frame_count.saturating_sub(1) as f32;
        for _ in 0..ticks {
            self.frame += self.mode.direction();
            if self.frame > last || self.frame < 0.0 {
                if self.mode.loops() {
                    self.frame = if self.frame < 0.0 { last } else { 0.0 };
                } else {
                    self.frame = self.frame.clamp(0.0, last);
                    self.playing = false;
                    break;
                }
            }
        }
    }

    fn sampled_tracks(&self) -> Vec<(bool, String, TrackTarget, f32, f32)> {
        self.animation
            .contents
            .iter()
            .filter(|content| {
                self.allowed_names
                    .as_ref()
                    .is_none_or(|names| names.contains(&content.name))
            })
            .flat_map(|content| {
                content.tracks.iter().map(move |(target, curve)| {
                    (
                        content.is_material,
                        content.name.clone(),
                        *target,
                        curve.sample(self.frame),
                        self.weight,
                    )
                })
            })
            .collect()
    }
}

/// Blend animation groups by weight. Properties with no contributing track
/// remain absent so the layout keeps its BRLYT value.
#[derive(Clone, Debug, Default)]
pub struct AnimationMixer;

impl AnimationMixer {
    pub fn sample(players: &[AnimationPlayer]) -> AnimationSample {
        let mut sum: BTreeMap<(bool, String, TrackTarget), (f32, f32)> = BTreeMap::new();
        for player in players.iter().filter(|player| player.weight > 0.0) {
            for (material, name, target, value, weight) in player.sampled_tracks() {
                let entry = sum.entry((material, name, target)).or_default();
                entry.0 += value * weight;
                entry.1 += weight;
            }
        }
        let mut result = AnimationSample::default();
        for ((material, name, target), (weighted, weights)) in sum {
            if weights <= 0.0 {
                continue;
            }
            let target_map = if material {
                &mut result.materials
            } else {
                &mut result.panes
            };
            target_map
                .entry(name)
                .or_default()
                .insert(target, weighted / weights);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_files::brlan::{Content, Curve, HermiteKey, Tag};
    use game_files::brlyt::{Group, Layout};

    fn animation(
        frame_count: u16,
        looped: bool,
        name: &str,
        target: Target,
        curve: Curve,
    ) -> Animation {
        Animation {
            tag: Some(Tag {
                name: "test".into(),
                order: 0,
                groups: Vec::new(),
                start_frame: 0,
                end_frame: frame_count.saturating_sub(1),
                descending: false,
            }),
            frame_count,
            looped,
            textures: Vec::new(),
            contents: vec![Content {
                name: name.into(),
                is_material: false,
                tracks: vec![(target, curve)],
            }],
        }
    }

    fn line() -> Curve {
        Curve::Hermite(vec![
            HermiteKey {
                frame: 0.0,
                value: 0.0,
                slope: 1.0,
            },
            HermiteKey {
                frame: 10.0,
                value: 10.0,
                slope: 1.0,
            },
        ])
    }

    #[test]
    fn hermite_curve_interpolates_at_midpoint() {
        assert!((line().sample(5.0) - 5.0).abs() < 0.001);
    }

    #[test]
    fn step_curve_holds_until_next_key() {
        let curve = Curve::Step(vec![(0.0, 1), (3.0, 0)]);
        assert_eq!(curve.sample(2.0), 1.0);
        assert_eq!(curve.sample(3.0), 0.0);
    }

    #[test]
    fn one_shot_stops_on_last_frame() {
        let mut player = AnimationPlayer::new(
            animation(4, false, "pane", Target::Pane(0), line()),
            PlaybackMode::Once,
        );
        player.advance_ticks(10);
        assert_eq!(player.frame(), 3.0);
        assert!(!player.is_playing());
    }

    #[test]
    fn loop_wraps_to_first_frame() {
        let mut player = AnimationPlayer::new(
            animation(3, true, "pane", Target::Pane(0), line()),
            PlaybackMode::Loop,
        );
        player.advance_ticks(3);
        assert_eq!(player.frame(), 0.0);
    }

    #[test]
    fn reverse_one_shot_starts_at_last_and_stops_at_zero() {
        let mut player = AnimationPlayer::new(
            animation(4, false, "pane", Target::Pane(0), line()),
            PlaybackMode::ReverseOnce,
        );
        assert_eq!(player.frame(), 3.0);
        player.advance_ticks(8);
        assert_eq!(player.frame(), 0.0);
        assert!(!player.is_playing());
    }

    #[test]
    fn reverse_loop_wraps_to_last_frame() {
        let mut player = AnimationPlayer::new(
            animation(3, true, "pane", Target::Pane(0), line()),
            PlaybackMode::ReverseLoop,
        );
        player.advance_ticks(3);
        assert_eq!(player.frame(), 2.0);
    }

    #[test]
    fn tick_updates_are_deterministic() {
        let a = animation(20, true, "pane", Target::Pane(0), line());
        let mut first = AnimationPlayer::new(a.clone(), PlaybackMode::Loop);
        let mut second = AnimationPlayer::new(a, PlaybackMode::Loop);
        first.advance_ticks(17);
        second.advance_ticks(7);
        second.advance_ticks(10);
        assert_eq!(first.frame(), second.frame());
    }

    #[test]
    fn group_filter_keeps_only_named_panes() {
        let mut layout = Layout {
            centered: false,
            size: [100.0; 2],
            textures: Vec::new(),
            fonts: Vec::new(),
            materials: Vec::new(),
            panes: Vec::new(),
            groups: vec![Group {
                name: "group".into(),
                parent: None,
                panes: vec!["keep".into()],
            }],
        };
        let mut anim = animation(4, true, "keep", Target::Pane(0), line());
        anim.contents.push(Content {
            name: "skip".into(),
            is_material: false,
            tracks: vec![(Target::Pane(0), Curve::Step(vec![(0.0, 7)]))],
        });
        let player = AnimationPlayer::new(anim, PlaybackMode::Loop).for_group(&layout, "group");
        let sample = AnimationMixer::sample(&[player]);
        assert!(sample.panes.contains_key("keep"));
        assert!(!sample.panes.contains_key("skip"));
        layout.groups.clear();
    }

    #[test]
    fn mixer_blends_numeric_tracks_by_weight() {
        let a = animation(
            4,
            true,
            "pane",
            Target::Pane(0),
            Curve::Step(vec![(0.0, 2)]),
        );
        let b = animation(
            4,
            true,
            "pane",
            Target::Pane(0),
            Curve::Step(vec![(0.0, 10)]),
        );
        let sample = AnimationMixer::sample(&[
            AnimationPlayer::new(a, PlaybackMode::Loop).with_weight(1.0),
            AnimationPlayer::new(b, PlaybackMode::Loop).with_weight(3.0),
        ]);
        assert_eq!(sample.panes["pane"][&Target::Pane(0)], 8.0);
    }

    #[test]
    fn mixer_keeps_material_tracks_separate() {
        let mut anim = animation(
            4,
            true,
            "material",
            Target::MaterialColor(0),
            Curve::Step(vec![(0.0, 9)]),
        );
        anim.contents[0].is_material = true;
        let sample = AnimationMixer::sample(&[AnimationPlayer::new(anim, PlaybackMode::Loop)]);
        assert!(sample.panes.is_empty());
        assert_eq!(sample.materials["material"][&Target::MaterialColor(0)], 9.0);
    }

    #[test]
    fn mixer_samples_all_common_brlan_track_kinds() {
        let mut anim = animation(4, true, "pane", Target::Pane(0), line());
        anim.contents[0].tracks.extend([
            (Target::PaneColor(16), Curve::Step(vec![(0.0, 128)])),
            (Target::Visibility, Curve::Step(vec![(0.0, 1)])),
            (
                Target::TexturePattern { map: 0 },
                Curve::Step(vec![(0.0, 2)]),
            ),
        ]);
        anim.contents.push(Content {
            name: "mat".into(),
            is_material: true,
            tracks: vec![(Target::MaterialColor(0), Curve::Step(vec![(0.0, 200)]))],
        });
        let sample = AnimationMixer::sample(&[AnimationPlayer::new(anim, PlaybackMode::Loop)]);
        assert_eq!(sample.panes["pane"][&Target::Pane(0)], 0.0);
        assert_eq!(sample.panes["pane"][&Target::PaneColor(16)], 128.0);
        assert_eq!(sample.panes["pane"][&Target::Visibility], 1.0);
        assert_eq!(
            sample.panes["pane"][&Target::TexturePattern { map: 0 }],
            2.0
        );
        assert_eq!(sample.materials["mat"][&Target::MaterialColor(0)], 200.0);
    }

    #[test]
    fn zero_weight_layer_does_not_contribute() {
        let player = AnimationPlayer::new(
            animation(4, true, "pane", Target::Pane(0), line()),
            PlaybackMode::Loop,
        )
        .with_weight(0.0);
        assert!(AnimationMixer::sample(&[player]).panes.is_empty());
    }
}
