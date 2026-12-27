//! Logical gameplay cue routing over the native BRSAR symbol index.

use game_files::sound_index::{Index, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundCue {
    Jump,
    Coin,
    Stomp,
    PowerUp,
    StarCoin,
    OneUp,
    Checkpoint,
    Goal,
    HurryUp,
    BgmSwitch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueKind {
    Effect,
    Bgm,
    Tempo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CueEvent {
    pub cue: SoundCue,
    pub sound_id: u32,
    pub kind: CueKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CueError {
    MissingLabel(SoundCue),
    Index(String),
}

pub trait SoundLookup {
    fn lookup_sound(&self, label: &str) -> Result<Option<u32>, String>;
}
impl SoundLookup for Index<'_> {
    fn lookup_sound(&self, label: &str) -> Result<Option<u32>, String> {
        self.lookup(Kind::Sound, label).map_err(|e| e.to_string())
    }
}

/// Labels are supplied by the host's game-specific cue table, keeping this
/// crate independent of guessed archive names while resolving through BRSAR.
pub struct SoundBank<I> {
    index: I,
    labels: Vec<(SoundCue, String)>,
}
impl<I: SoundLookup> SoundBank<I> {
    pub fn new(index: I, labels: &[(SoundCue, &str)]) -> Self {
        Self {
            index,
            labels: labels.iter().map(|(c, l)| (*c, (*l).to_owned())).collect(),
        }
    }
    pub fn resolve(&self, cue: SoundCue) -> Result<Option<CueEvent>, CueError> {
        let label = self
            .labels
            .iter()
            .find(|(c, _)| *c == cue)
            .map(|(_, l)| l.as_str())
            .ok_or(CueError::MissingLabel(cue))?;
        let Some(sound_id) = self.index.lookup_sound(label).map_err(CueError::Index)? else {
            return Ok(None);
        };
        let kind = match cue {
            SoundCue::BgmSwitch => CueKind::Bgm,
            SoundCue::HurryUp => CueKind::Tempo,
            _ => CueKind::Effect,
        };
        Ok(Some(CueEvent {
            cue,
            sound_id,
            kind,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    struct Fake(HashMap<String, u32>);
    impl SoundLookup for Fake {
        fn lookup_sound(&self, l: &str) -> Result<Option<u32>, String> {
            Ok(self.0.get(l).copied())
        }
    }
    fn bank() -> SoundBank<Fake> {
        SoundBank::new(
            Fake(HashMap::from([
                ("SND_JUMP".into(), 4),
                ("BGM_HURRY".into(), 19),
            ])),
            &[
                (SoundCue::Jump, "SND_JUMP"),
                (SoundCue::HurryUp, "BGM_HURRY"),
            ],
        )
    }
    #[test]
    fn resolves_logical_cue_to_brsar_sound_id() {
        assert_eq!(
            bank().resolve(SoundCue::Jump).unwrap(),
            Some(CueEvent {
                cue: SoundCue::Jump,
                sound_id: 4,
                kind: CueKind::Effect
            })
        );
    }
    #[test]
    fn missing_catalog_entry_is_reported() {
        assert_eq!(
            bank().resolve(SoundCue::Coin),
            Err(CueError::MissingLabel(SoundCue::Coin))
        );
    }
    #[test]
    fn missing_archive_label_is_none() {
        let b = SoundBank::new(Fake(HashMap::new()), &[(SoundCue::Coin, "NO_COIN")]);
        assert_eq!(b.resolve(SoundCue::Coin).unwrap(), None);
    }
    #[test]
    fn hurry_up_is_tempo_event() {
        assert_eq!(
            bank().resolve(SoundCue::HurryUp).unwrap().unwrap().kind,
            CueKind::Tempo
        );
    }
    #[test]
    fn bgm_switch_is_bgm_event() {
        let b = SoundBank::new(
            Fake(HashMap::from([("BGM".into(), 8)])),
            &[(SoundCue::BgmSwitch, "BGM")],
        );
        assert_eq!(
            b.resolve(SoundCue::BgmSwitch).unwrap().unwrap().kind,
            CueKind::Bgm
        );
    }
    #[test]
    fn jump_and_hurry_have_distinct_logical_cues() {
        assert_ne!(SoundCue::Jump, SoundCue::HurryUp);
    }
    #[test]
    fn cue_events_are_copyable() {
        let e = CueEvent {
            cue: SoundCue::Coin,
            sound_id: 2,
            kind: CueKind::Effect,
        };
        let x = e;
        assert_eq!(e, x);
    }
    #[test]
    fn all_gameplay_cue_variants_are_distinct() {
        let c = [
            SoundCue::Jump,
            SoundCue::Coin,
            SoundCue::Stomp,
            SoundCue::PowerUp,
            SoundCue::StarCoin,
            SoundCue::OneUp,
            SoundCue::Checkpoint,
            SoundCue::Goal,
            SoundCue::HurryUp,
            SoundCue::BgmSwitch,
        ];
        for i in 0..c.len() {
            assert!(!c[..i].contains(&c[i]));
        }
    }
}
