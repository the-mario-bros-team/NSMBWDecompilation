use crate::world::{CourseUnlockGraph, ProgressEvent, WorldProgress};
use game_files::save::{Completion, CourseFlags, Save, Slot};
use std::{fs, path::Path};

const LEGACY_HEADER: &[u8; 8] = b"NSAV\x01\0\0\0";
const ARCHIVE_HEADER: &[u8; 8] = b"NSAV\x02\0\0\0";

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
    assist_used: u8,
}

impl crate::snapshot::State for SaveSession {
    fn write(&self, output: &mut Vec<u8>) {
        if self.assist_used == legacy_assist_mask(&self.save) {
            self.to_bytes().write(output);
        } else {
            self.archive_bytes().write(output);
        }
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
        let mut assist = None;
        let raw = if bytes.starts_with(b"NSAV") {
            let has_metadata = bytes.starts_with(ARCHIVE_HEADER);
            if !has_metadata && !bytes.starts_with(LEGACY_HEADER) {
                return Err(game_files::Error(
                    "native save: unsupported archive version".into(),
                ));
            }
            let raw_end = ARCHIVE_HEADER.len() + game_files::save::SIZE;
            if bytes.len() != raw_end + 4 + usize::from(has_metadata) {
                return Err(game_files::Error(
                    "native save: invalid archive length".into(),
                ));
            }
            let end = bytes.len() - 4;
            if checksum(&bytes[..end]).to_be_bytes() != bytes[end..] {
                return Err(game_files::Error(
                    "native save: archive checksum mismatch".into(),
                ));
            }
            if has_metadata {
                let flags = bytes[raw_end];
                if flags & !7 != 0 {
                    return Err(game_files::Error(
                        "native save: invalid assist flags".into(),
                    ));
                }
                assist = Some(flags);
            }
            &bytes[ARCHIVE_HEADER.len()..raw_end]
        } else {
            bytes
        };
        let save = Save::parse(raw)?;
        let selected = usize::try_from(save.header.selected_file)
            .unwrap_or(0)
            .min(2);
        let assist_used = assist.unwrap_or_else(|| legacy_assist_mask(&save));
        Ok(Self {
            save,
            assist_used,
            selected,
            selected_kind: SlotKind::Regular,
        })
    }

    /// Validate the primary image, or open an independently validated backup.
    /// The boolean is true only when the backup was used. This does not write either file.
    pub fn recover(primary: &[u8], backup: &[u8]) -> Result<(Self, bool), game_files::Error> {
        match Self::parse(primary) {
            Ok(save) => Ok((save, false)),
            Err(primary) => Self::parse(backup)
                .map(|save| (save, true))
                .map_err(|backup| {
                    game_files::Error(format!("primary save: {primary}; backup save: {backup}"))
                }),
        }
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn archive_bytes(&self) -> Vec<u8> {
        let mut bytes = ARCHIVE_HEADER.to_vec();
        bytes.extend(self.to_bytes());
        bytes.push(self.assist_used);
        bytes.extend(checksum(&bytes).to_be_bytes());
        bytes
    }

    pub(crate) fn guide_used(&self, slot: usize) -> bool {
        self.assist_used & (1 << slot) != 0
    }

    pub(crate) fn record_assist_used(&mut self, slot: usize) {
        self.assist_used |= 1 << slot;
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
        let used = u8::from(self.guide_used(source));
        self.assist_used = (self.assist_used & !(1 << destination)) | (used << destination);
        Ok(())
    }

    pub fn erase_file(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= 3 {
            return Err("save slot index must be 0..3");
        }
        let blank = Save::parse(&Self::empty_image()).map_err(|_| "invalid empty save template")?;
        self.save.regular[index] = blank.regular[0].clone();
        self.save.quick[index] = blank.quick[0].clone();
        self.assist_used &= !(1 << index);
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

fn legacy_assist_mask(save: &Save) -> u8 {
    save.regular
        .iter()
        .zip(&save.quick)
        .enumerate()
        .fold(0, |mask, (index, (regular, quick))| {
            let used = [regular, quick].into_iter().any(|slot| {
                slot.completion.0 & Completion::SUPER_GUIDE_TRIGGERED != 0
                    || slot.courses.iter().flatten().any(|flags| {
                        flags.0 & (CourseFlags::GUIDE_NORMAL_EXIT | CourseFlags::GUIDE_SECRET_EXIT)
                            != 0
                    })
            });
            mask | (u8::from(used) << index)
        })
}

fn seal(bytes: &mut [u8]) {
    let end = bytes.len() - 4;
    let crc = checksum(&bytes[..end]);
    bytes[end..].copy_from_slice(&crc.to_be_bytes());
}

fn checksum(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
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

#[cfg(test)]
mod archive_tests {
    use super::*;

    fn save() -> SaveSession {
        let mut save = SaveSession::parse(&SaveSession::empty_image()).unwrap();
        for slot in 0..3 {
            let profile = save.slot_mut(SlotKind::Regular, slot).unwrap();
            profile.completion.0 &= !game_files::save::Completion::EMPTY;
            profile.score = 3000 + slot as u32;
            save.quick_save(slot).unwrap();
        }
        save.select_file(2).unwrap();
        save
    }

    #[test]
    fn archive_migration_preserves_all_regular_quick_and_header_bytes() {
        let original = save();
        let reopened = SaveSession::parse(&original.archive_bytes()).unwrap();
        assert_eq!(reopened.to_bytes(), original.to_bytes());
        assert_eq!(reopened.selected_index(), 2);
        assert_eq!(reopened.archive_bytes(), original.archive_bytes());
    }

    #[test]
    fn a_new_archive_version_is_rejected_before_inner_decode() {
        let mut data = save().archive_bytes();
        data[4] += 1;
        assert!(SaveSession::parse(&data)
            .unwrap_err()
            .to_string()
            .contains("version"));
    }

    #[test]
    fn checksum_rejects_a_corrupted_game_id_outside_the_raw_header_crc() {
        let mut data = save().archive_bytes();
        data[ARCHIVE_HEADER.len() + 3] ^= 1;
        assert!(SaveSession::parse(&data)
            .unwrap_err()
            .to_string()
            .contains("checksum"));
    }

    #[test]
    fn trailing_and_truncated_data_are_rejected() {
        let mut bytes = save().archive_bytes();
        bytes.push(0);
        assert!(SaveSession::parse(&bytes).is_err());
        bytes.truncate(bytes.len() - 2);
        assert!(SaveSession::parse(&bytes).is_err());
    }

    #[test]
    fn corrupted_archive_recovers_only_from_a_valid_backup() {
        let original = save();
        let mut damaged = original.archive_bytes();
        damaged[1000] ^= 1;
        let (recovered, used_backup) =
            SaveSession::recover(&damaged, &original.to_bytes()).unwrap();
        assert!(used_backup);
        assert_eq!(recovered.to_bytes(), original.to_bytes());
        assert!(SaveSession::recover(&damaged, &damaged).is_err());
    }

    #[test]
    fn healthy_primary_takes_precedence_over_backup() {
        let original = save();
        let (loaded, used_backup) =
            SaveSession::recover(&original.to_bytes(), &SaveSession::empty_image()).unwrap();
        assert!(!used_backup);
        assert_eq!(loaded.archive_bytes(), original.archive_bytes());
    }

    #[test]
    fn copy_and_erase_preserve_the_other_profiles_through_migration() {
        let mut loaded = SaveSession::parse(&save().archive_bytes()).unwrap();
        loaded.copy_file(2, 1).unwrap();
        loaded.erase_file(2).unwrap();
        let reopened = SaveSession::parse(&loaded.archive_bytes()).unwrap();
        assert_eq!(reopened.slot(SlotKind::Regular, 0).score, 3000);
        assert_eq!(reopened.slot(SlotKind::Regular, 1).score, 3002);
        assert!(reopened.slot(SlotKind::Regular, 2).is_empty());
        assert!(reopened.slot(SlotKind::Quick, 2).is_empty());
    }
}

#[cfg(test)]
mod guide_archive_tests {
    use super::*;
    #[test]
    fn version_one_archives_keep_their_legacy_guide_interpretation() {
        let mut raw = Save::parse(&SaveSession::empty_image()).unwrap();
        raw.regular[0].completion.0 |= Completion::SUPER_GUIDE_TRIGGERED;
        let mut archive = LEGACY_HEADER.to_vec();
        archive.extend(raw.to_bytes());
        archive.extend(checksum(&archive).to_be_bytes());
        assert!(SaveSession::parse(&archive).unwrap().guide_used(0));
    }
    #[test]
    fn copy_and_erase_keep_native_guide_use_scoped_to_the_selected_profile() {
        let mut save = SaveSession::parse(&SaveSession::empty_image()).unwrap();
        save.slot_mut(SlotKind::Regular, 0).unwrap().completion.0 = 0;
        save.record_assist_used(0);
        save.copy_file(0, 2).unwrap();
        save.erase_file(0).unwrap();
        let reopened = SaveSession::parse(&save.archive_bytes()).unwrap();
        assert!(!reopened.guide_used(0));
        assert!(reopened.guide_used(2));
    }
}
