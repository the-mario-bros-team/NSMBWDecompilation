use crate::world::{CourseUnlockGraph, ProgressEvent, WorldProgress};
use game_files::save::{Save, Slot};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Regular,
    Quick,
}

/// Validated native save state. `game-files` retains opaque bytes for every
/// header/slot and recomputes the original CRCs when serialized.
#[derive(Clone, Debug)]
pub struct SaveSession {
    save: Save,
    selected: usize,
    selected_kind: SlotKind,
}

impl crate::snapshot::State for SaveSession {
    fn write(&self, output: &mut Vec<u8>) {
        self.to_bytes().write(output);
        self.selected.write(output);
        (self.selected_kind == SlotKind::Quick).write(output);
    }

    fn read(
        input: &mut crate::snapshot::Reader<'_>,
    ) -> Result<Self, crate::snapshot::SnapshotError> {
        use crate::snapshot::SnapshotError::InvalidState;
        let bytes = Vec::<u8>::read(input)?;
        let selected = usize::read(input)?;
        let kind = if bool::read(input)? {
            SlotKind::Quick
        } else {
            SlotKind::Regular
        };
        let mut save = Self::parse(&bytes).map_err(|_| InvalidState("invalid slot data"))?;
        save.select(kind, selected).map_err(InvalidState)?;
        Ok(save)
    }
}

impl SaveSession {
    /// Create a sealed save image with three empty regular and quick slots.
    pub fn empty_image() -> Vec<u8> {
        // The v14 save codec reads a header followed by six slot records.
        const HEADER: usize = 0x6a0;
        const SLOT: usize = 0x980;
        let mut bytes = vec![0; game_files::save::SIZE];
        bytes[..5].copy_from_slice(b"SMNE\x0e");
        bytes[6] = u8::MAX;
        seal(&mut bytes[4..HEADER]);
        for slot in bytes[HEADER..].as_chunks_mut::<SLOT>().0 {
            slot[0] = 14;
            slot[2] = game_files::save::Completion::EMPTY;
            slot[0x22..0x26].fill(5);
            slot[0x2a..0x2e].copy_from_slice(&[0, 1, 2, 3]);
            seal(slot);
        }
        bytes
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, game_files::Error> {
        let save = Save::parse(bytes)?;
        let selected = usize::try_from(save.header.selected_file)
            .unwrap_or(0)
            .min(2);
        Ok(Self {
            save,
            selected,
            selected_kind: SlotKind::Regular,
        })
    }

    pub fn read(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::parse(&fs::read(path)?)?)
    }

    pub fn select(&mut self, kind: SlotKind, index: usize) -> Result<(), &'static str> {
        if index >= 3 {
            return Err("save slot index must be 0..3");
        }
        self.selected = index;
        self.selected_kind = kind;
        Ok(())
    }

    pub(crate) fn select_file(&mut self, index: usize) -> Result<(), &'static str> {
        self.select(SlotKind::Regular, index)?;
        self.save.header.selected_file = index as i8;
        Ok(())
    }

    pub fn selected_slot(&self) -> &Slot {
        self.slot(self.selected_kind, self.selected)
    }

    pub fn slot(&self, kind: SlotKind, index: usize) -> &Slot {
        match kind {
            SlotKind::Regular => &self.save.regular[index],
            SlotKind::Quick => &self.save.quick[index],
        }
    }

    pub fn slot_mut(&mut self, kind: SlotKind, index: usize) -> Result<&mut Slot, &'static str> {
        if index >= 3 {
            return Err("save slot index must be 0..3");
        }
        Ok(match kind {
            SlotKind::Regular => &mut self.save.regular[index],
            SlotKind::Quick => &mut self.save.quick[index],
        })
    }

    pub fn progress(
        &self,
        kind: SlotKind,
        index: usize,
        graph: CourseUnlockGraph,
    ) -> Result<WorldProgress, &'static str> {
        if index >= 3 {
            return Err("save slot index must be 0..3");
        }
        Ok(WorldProgress::new(self.slot(kind, index).clone(), graph))
    }

    pub fn commit_progress(
        &mut self,
        kind: SlotKind,
        index: usize,
        progress: WorldProgress,
    ) -> Result<(), &'static str> {
        *self.slot_mut(kind, index)? = progress.slot;
        Ok(())
    }

    pub fn record_completion(
        &mut self,
        kind: SlotKind,
        index: usize,
        graph: CourseUnlockGraph,
        event: ProgressEvent,
    ) -> Result<(), &'static str> {
        let mut progress = self.progress(kind, index, graph)?;
        progress.complete(event)?;
        self.commit_progress(kind, index, progress)
    }

    pub fn copy_file(&mut self, source: usize, destination: usize) -> Result<(), &'static str> {
        if source >= 3 || destination >= 3 || source == destination {
            return Err("choose two different save slots");
        }
        if self.save.regular[source].is_empty() {
            return Err("source save slot is empty");
        }
        self.save.regular[destination] = self.save.regular[source].clone();
        self.save.quick[destination] = self.save.quick[source].clone();
        Ok(())
    }

    pub fn erase_file(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= 3 {
            return Err("save slot index must be 0..3");
        }
        let blank = Save::parse(&Self::empty_image()).map_err(|_| "invalid empty save template")?;
        self.save.regular[index] = blank.regular[0].clone();
        self.save.quick[index] = blank.quick[0].clone();
        Ok(())
    }

    pub fn quick_save(&mut self, regular_index: usize) -> Result<(), &'static str> {
        if regular_index >= 3 {
            return Err("save slot index must be 0..3");
        }
        self.save.quick[regular_index] = self.save.regular[regular_index].clone();
        self.save
            .set_quick_active(regular_index, true)
            .map_err(|_| "invalid quick save slot")
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.save.to_bytes()
    }

    pub fn write(&self, path: impl AsRef<Path>) -> Result<(), std::io::Error> {
        fs::write(path, self.to_bytes())
    }
}

fn seal(bytes: &mut [u8]) {
    let end = bytes.len() - 4;
    let mut crc = u32::MAX;
    for &byte in &bytes[..end] {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    bytes[end..].copy_from_slice(&(!crc).to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{CourseId, CourseUnlockGraph, ToadHouseVisit, UnlockEdge};
    use game_files::save::{Completion, CourseFlags};

    const HEADER: usize = 0x6a0;
    const SLOT: usize = 0x980;

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = u32::MAX;
        for &byte in data {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb8_8320 } else { 0 };
            }
        }
        !crc
    }

    fn seal(bytes: &mut [u8]) {
        let end = bytes.len() - 4;
        let crc = crc32(&bytes[..end]);
        bytes[end..].copy_from_slice(&crc.to_be_bytes());
    }

    fn valid_save() -> Vec<u8> {
        let mut bytes = vec![0; game_files::save::SIZE];
        bytes[..5].copy_from_slice(b"SMNE\x0e");
        bytes[0x100] = 0x4a;
        seal(&mut bytes[4..HEADER]);
        for slot in bytes[HEADER..].as_chunks_mut::<SLOT>().0 {
            slot[0] = 14;
            slot[0x500] = 0xb7;
            seal(slot);
        }
        bytes
    }

    #[test]
    fn completion_quick_save_and_crc_round_trip() {
        let mut session = SaveSession::parse(&valid_save()).unwrap();
        let mut graph = CourseUnlockGraph::default();
        graph.add(UnlockEdge {
            from: CourseId {
                world: 0,
                course: 0,
            },
            to: CourseId {
                world: 1,
                course: 0,
            },
            requires_secret: true,
        });
        let mut progress = session
            .progress(SlotKind::Regular, 0, graph.clone())
            .unwrap();
        assert!(!progress.can_enter(CourseId {
            world: 1,
            course: 0
        }));
        progress
            .complete(ProgressEvent {
                course: CourseId {
                    world: 0,
                    course: 0,
                },
                player: 0,
                normal_exit: false,
                secret_exit: true,
                star_coins: 5,
                award_lives: 1,
                award_score: 1000,
            })
            .unwrap();
        assert!(progress.can_enter(CourseId {
            world: 1,
            course: 0
        }));
        let mut visit = ToadHouseVisit::default();
        visit.open().unwrap();
        visit.claim(&mut progress, 2).unwrap();
        assert!(visit.claim(&mut progress, 2).is_err());
        session
            .commit_progress(SlotKind::Regular, 0, progress)
            .unwrap();
        session.slot_mut(SlotKind::Regular, 0).unwrap().stock[0] = 2;
        assert_eq!(session.selected_slot().lives[0], 1);
        assert_eq!(session.selected_slot().stock[2], 1);
        assert_eq!(session.selected_slot().courses[0][0].star_coins(), 5);
        assert!(session.selected_slot().courses[0][0].0 & CourseFlags::SECRET_EXIT != 0);
        assert!(session.selected_slot().completion.0 & Completion::COMPLETE != 0);
        session.quick_save(0).unwrap();
        let encoded = session.to_bytes();
        let decoded = SaveSession::parse(&encoded).unwrap();
        assert_eq!(decoded.slot(SlotKind::Quick, 0).score, 1000);
        assert_eq!(
            decoded.slot(SlotKind::Quick, 0).courses[0][0].star_coins(),
            5
        );
        assert_eq!(decoded.to_bytes(), encoded);
        assert_eq!(encoded[0x100], 0x4a);
        assert_eq!(encoded[HEADER + 0x500], 0xb7);
    }
}
