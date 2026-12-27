//! Replay steps use the recording's own clock. No wall-clock rate is assumed.
use super::{recordings, Error, GameBundle, Recording};
use crate::replay::Record;

/// Input for one player at one step. Keep the source record available for
/// the optional controller fields and flags that have no known interpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent<'a> {
    pub frame: usize,
    /// One-based player number as in the filename.
    pub player: u8,
    pub held: u32,
    pub pressed: u32,
    pub released: u32,
    pub record: &'a Record,
}

#[derive(Clone, Copy)]
pub struct Timeline<'a>(&'a Recording);

impl GameBundle {
    pub fn timeline(&self, id: recordings::Id) -> Result<Timeline<'_>, Error> {
        self.recordings()?
            .get(&id)
            .map(Timeline)
            .ok_or_else(|| Error(format!("unknown recording {id:?}")))
    }
}

impl<'a> Timeline<'a> {
    pub fn players(self) -> usize {
        self.0.tracks.len()
    }

    pub fn frames(self) -> usize {
        self.0.tracks.first().map_or(0, |t| t.records.len())
    }

    /// Random access compares against the same player's previous step.
    /// The initial state is neutral. No release is invented at the end.
    pub fn input(self, frame: usize, player: u8) -> Option<InputEvent<'a>> {
        let track = self.0.tracks.get(usize::from(player.checked_sub(1)?))?;
        let record = track.records.get(frame)?;
        let held = record.to_6c;
        let previous = if frame == 0 {
            0
        } else {
            track.records[frame - 1].to_6c
        };
        Some(InputEvent {
            frame,
            player,
            held,
            pressed: held & !previous,
            released: previous & !held,
            record,
        })
    }

    /// All samples in frame order, player one first, without a second buffer.
    pub fn samples(self) -> impl Iterator<Item = InputEvent<'a>> {
        (0..self.frames()).flat_map(move |frame| {
            (1..=self.players() as u8).filter_map(move |player| self.input(frame, player))
        })
    }

    pub fn transitions(self) -> impl Iterator<Item = InputEvent<'a>> {
        self.samples().filter(|s| s.pressed | s.released != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (GameBundle, recordings::Id) {
        let paths = [
            "opening.bnr",
            "Stage/01-01.arc",
            "Replay/otehon/01-01_N_1.bin",
            "Replay/otehon/01-01_N_2.bin",
        ];
        let bundle = GameBundle::from_source((paths.map(str::to_owned).to_vec(), |path: &str| {
            let mut b = vec![0u8; 64];
            let masks = if path.ends_with("1.bin") {
                [0x204, 0x204, 0x108, 0]
            } else {
                [4, 0, 0, 4]
            };
            for mask in masks {
                for word in [0x10400000u32, 17, mask, 5, 21] {
                    b.extend(word.to_be_bytes());
                }
            }
            b.extend(u32::MAX.to_be_bytes());
            Ok(b)
        }))
        .unwrap();
        (
            bundle,
            recordings::Id {
                world: 0,
                course: 0,
                kind: recordings::Kind::SuperGuide,
            },
        )
    }

    #[test]
    fn first_frame_starts_neutral() {
        let (b, id) = fixture();
        let e = b.timeline(id).unwrap().input(0, 1).unwrap();
        assert_eq!((e.held, e.pressed, e.released), (0x204, 0x204, 0));
    }

    #[test]
    fn seek_reconstructs_simultaneous_press_and_release() {
        let (b, id) = fixture();
        let e = b.timeline(id).unwrap().input(2, 1).unwrap();
        assert_eq!((e.pressed, e.released), (0x108, 0x204));
        assert_eq!((e.record.to_70, e.record.to_a4), (Some(5), Some(21)));
    }

    #[test]
    fn transition_filter_keeps_players_independent() {
        let (b, id) = fixture();
        let t = b.timeline(id).unwrap();
        assert_eq!(t.samples().count(), 8);
        assert_eq!(
            t.transitions()
                .map(|e| (e.frame, e.player))
                .collect::<Vec<_>>(),
            [(0, 1), (0, 2), (1, 2), (2, 1), (3, 1), (3, 2)]
        );
    }

    #[test]
    fn out_of_range_and_unknown_recordings_are_absent() {
        let (b, mut id) = fixture();
        let t = b.timeline(id).unwrap();
        for (frame, p) in [(4, 1), (usize::MAX, 2), (0, 0), (0, 3)] {
            assert!(t.input(frame, p).is_none());
        }
        id.course = 2;
        assert!(b.timeline(id).is_err());
    }

    #[test]
    fn final_step_has_no_extra_release() {
        let (b, id) = fixture();
        let last = b.timeline(id).unwrap().samples().last().unwrap();
        assert_eq!((last.frame, last.player, last.pressed), (3, 2, 4));
    }
}
