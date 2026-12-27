//! Resolve course sprite kinds through the player's main.dol. Sprite and
//! profile numbers are separate namespaces, and several sprites can share
//! a profile. Only the two tables and their strings are needed at load time.
//!
//! The addresses below were verified on SMNE01 (disc version byte 1).
//! The DOL section directory also resolves short names in small data.
//! Reject other layouts to avoid silently assigning the wrong actors.

use crate::{be16, be32, course, scene, Error};

const SPRITES: u32 = 0x8030_a040;
const NAMES: u32 = 0x8032_0840;
const SPRITE_COUNT: usize = 483;
const PROFILE_COUNT: usize = 750;
const ROW_SIZE: usize = 40;

/// Return only the part of the containing file-backed section starting here.
pub(crate) fn section_tail(dol: &[u8], address: u32) -> Result<&[u8], Error> {
    if dol.len() < 0x100 {
        return Err(Error("short DOL header".into()));
    }
    for i in (0..18 * 4).step_by(4) {
        let base = be32(dol, 0x48 + i);
        let size = be32(dol, 0x90 + i);
        let Some(delta) = address.checked_sub(base).filter(|&v| v < size) else {
            continue;
        };
        let start = be32(dol, i) as usize;
        if start >= 0x100 {
            if let Some(section) = dol.get(start..).and_then(|s| s.get(..size as usize)) {
                return Ok(&section[delta as usize..]);
            }
        }
        break;
    }
    Err(Error(format!("unmapped DOL address {address:#010x}")))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProfileId(pub u16);

/// Spawn bounds relative to the actor position in dActorData_c.
/// Keep the four asymmetric margins in their native units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnRange {
    pub center: [i32; 2],
    pub half_size: [i32; 2],
    pub top: u16,
    pub bottom: u16,
    pub left: u16,
    pub right: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub profile: ProfileId,
    pub offset: [i32; 2],
    pub range: SpawnRange,
    pub flags: u16,
}

impl Sprite {
    pub fn always_spawn(self) -> bool {
        self.flags & 2 != 0
    }

    pub fn is_map_object(self) -> bool {
        self.flags & 8 != 0
    }

    pub fn is_groupable(self) -> bool {
        self.flags & 16 != 0
    }
}

/// Resolved placement. Preserve the original coordinates and settings, since
/// profiles can interpret the same settings bits in different ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawn<'a> {
    pub object: course::Object,
    pub sprite: Sprite,
    pub name: &'a str,
}

#[derive(Clone, Debug)]
pub struct Profiles {
    sprites: Vec<Sprite>,
    names: Vec<String>,
}

impl Profiles {
    pub fn parse(dol: &[u8]) -> Result<Self, Error> {
        let pointers = section_tail(dol, NAMES)?
            .get(..PROFILE_COUNT * 4)
            .ok_or_else(|| Error("short profile pointer table".into()))?;
        let mut names = Vec::with_capacity(PROFILE_COUNT);
        for (id, ptr) in pointers.as_chunks::<4>().0.iter().enumerate() {
            let bytes = section_tail(dol, be32(ptr, 0))?;
            let len = bytes
                .iter()
                .take(64)
                .position(|&b| b == 0)
                .ok_or_else(|| Error(format!("unterminated profile name {id}")))?;
            let name = &bytes[..len];
            if name.is_empty() || !name.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') {
                return Err(Error(format!("invalid profile name {id}")));
            }
            names.push(String::from_utf8_lossy(name).into_owned());
        }

        let rows = section_tail(dol, SPRITES)?
            .get(..SPRITE_COUNT * ROW_SIZE)
            .ok_or_else(|| Error("short sprite table".into()))?;
        let mut sprites = Vec::with_capacity(SPRITE_COUNT);
        for (kind, row) in rows.as_chunks::<ROW_SIZE>().0.iter().enumerate() {
            let profile = ProfileId(be16(row, 0));
            let signed = |at| be32(row, at) as i32;
            let half_size = [signed(20), signed(24)];
            if usize::from(profile.0) >= names.len() || half_size.iter().any(|&n| n < 0) {
                return Err(Error(format!("invalid sprite record {kind}")));
            }
            sprites.push(Sprite {
                profile,
                offset: [signed(4), signed(8)],
                range: SpawnRange {
                    center: [signed(12), signed(16)],
                    half_size,
                    top: be16(row, 28),
                    bottom: be16(row, 30),
                    left: be16(row, 32),
                    right: be16(row, 34),
                },
                flags: be16(row, 36),
            });
        }
        let table = Self { sprites, names };
        if table.names[0] != "BOOT"
            || table.names[749] != "LASTACTOR"
            || table.name(table.sprites[20].profile) != Some("EN_KURIBO")
            || table.name(table.sprites[147].profile) != Some("EN_COIN")
        {
            return Err(Error("unsupported actor table layout".into()));
        }
        Ok(table)
    }

    pub fn sprite(&self, kind: u16) -> Option<Sprite> {
        self.sprites.get(usize::from(kind)).copied()
    }

    pub fn name(&self, profile: ProfileId) -> Option<&str> {
        self.names.get(usize::from(profile.0)).map(String::as_str)
    }

    pub fn resolve(&self, object: course::Object) -> Result<Spawn<'_>, Error> {
        let sprite = self
            .sprite(object.kind)
            .ok_or_else(|| Error(format!("unknown sprite kind {}", object.kind)))?;
        // Every profile index was checked when the table was loaded.
        let name = &self.names[usize::from(sprite.profile.0)];
        Ok(Spawn {
            object,
            sprite,
            name,
        })
    }

    /// Resolve a zone in course order, failing on the first unknown kind.
    pub fn zone_spawns(&self, zone: &scene::Zone) -> Result<Vec<Spawn<'_>>, Error> {
        zone.spawns.iter().map(|&obj| self.resolve(obj)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: usize = 0x100;
    const PTRS: usize = ROWS + SPRITE_COUNT * ROW_SIZE;
    const STRINGS: usize = PTRS + PROFILE_COUNT * 4;

    fn fixture() -> Vec<u8> {
        let strings = b"BOOT\0LASTACTOR\0EN_KURIBO\0EN_COIN\0";
        let mut dol = vec![0; STRINGS];
        dol.extend_from_slice(strings);
        let sections = [
            (ROWS, SPRITES, PTRS - ROWS),
            (PTRS, NAMES, STRINGS - PTRS),
            (STRINGS, 0x8040_0000, strings.len()),
        ];
        for (i, (start, base, size)) in sections.into_iter().enumerate() {
            let i = (7 + i) * 4;
            dol[i..i + 4].copy_from_slice(&(start as u32).to_be_bytes());
            dol[i + 0x48..i + 0x4c].copy_from_slice(&base.to_be_bytes());
            dol[i + 0x90..i + 0x94].copy_from_slice(&(size as u32).to_be_bytes());
        }
        for id in 0..PROFILE_COUNT {
            let offset = match id {
                749 => 5,
                51 => 15,
                401 => 25,
                _ => 0,
            };
            let pos = PTRS + id * 4;
            dol[pos..pos + 4].copy_from_slice(&(0x8040_0000u32 + offset).to_be_bytes());
        }
        for (kind, id) in [(20, 51u16), (147, 401), (482, 401)] {
            let pos = ROWS + kind * ROW_SIZE;
            dol[pos..pos + 2].copy_from_slice(&id.to_be_bytes());
            dol[pos + 8..pos + 12].copy_from_slice(&(-16i32).to_be_bytes());
            dol[pos + 34..pos + 38].copy_from_slice(&[0, 5, 0, 10]);
        }
        dol
    }

    fn placement(kind: u16) -> course::Object {
        course::Object {
            kind,
            x: 12,
            y: 34,
            unk_6: [7; 6],
            area: 2,
            unk_d: [3; 3],
        }
    }

    #[test]
    fn preserves_settings_and_distinguishes_sprite_and_profile_ids() {
        let table = Profiles::parse(&fixture()).unwrap();
        let spawn = table.resolve(placement(482)).unwrap();
        assert_eq!(spawn.object, placement(482));
        assert_eq!(spawn.name, "EN_COIN");
        assert_eq!(spawn.sprite.profile, ProfileId(401));
        assert_eq!(spawn.sprite, table.sprite(147).unwrap());
        assert_eq!(spawn.sprite.offset, [0, -16]);
        assert_eq!(spawn.sprite.range.right, 5);
        assert!(spawn.sprite.always_spawn() && spawn.sprite.is_map_object());
        assert!(!spawn.sprite.is_groupable());
        assert!(table.resolve(placement(483)).is_err());
        assert_eq!(table.name(ProfileId(750)), None);
    }

    #[test]
    fn rejects_short_sections_bad_pointers_and_invalid_profiles() {
        let mut dol = fixture();
        for n in [0, 255, PTRS, STRINGS, dol.len() - 1] {
            assert!(Profiles::parse(&dol[..n]).is_err());
        }
        dol[ROWS..ROWS + 2].copy_from_slice(&750u16.to_be_bytes());
        assert!(Profiles::parse(&dol).is_err());
        let mut dol = fixture();
        dol[PTRS..PTRS + 4].fill(0xff);
        assert!(Profiles::parse(&dol).is_err());
        let mut dol = fixture();
        *dol.last_mut().unwrap() = b'X';
        assert!(Profiles::parse(&dol).is_err());
    }

    fn retail_profiles() -> Option<(std::path::PathBuf, Profiles)> {
        let root = crate::retail_files()?;
        let path = root.join("../sys/main.dol");
        if !path.is_file() {
            return None;
        }
        let table = Profiles::parse(&std::fs::read(path).unwrap()).unwrap();
        Some((root, table))
    }

    #[test]
    fn retail_zone_keeps_course_order() {
        let Some((root, table)) = retail_profiles() else {
            return;
        };
        let scene = scene::Loader::default()
            .load(1, 1, |path| {
                std::fs::read(root.join(path)).map_err(|e| Error(e.to_string()))
            })
            .unwrap();
        let mut sizes = Vec::new();
        for area in &scene.areas {
            for zone in &area.zones {
                let spawns = table.zone_spawns(zone).unwrap();
                sizes.push(spawns.len());
                assert!(spawns.iter().map(|s| &s.object).eq(zone.spawns.iter()));
                for spawn in spawns {
                    assert_eq!(table.name(spawn.sprite.profile), Some(spawn.name));
                }
            }
        }
        assert_eq!(sizes, [77, 2, 2]);
    }

    #[test]
    fn retail_course_placements() {
        let Some((root, profiles)) = retail_profiles() else {
            return;
        };
        let mut kinds = std::collections::BTreeSet::new();
        let mut count = 0;
        let mut coins = 0;
        for entry in std::fs::read_dir(root.join("Stage")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "arc") {
                continue;
            }
            let stage = course::Stage::parse(std::fs::read(path).unwrap()).unwrap();
            for file in stage.files {
                for object in file.course.objects {
                    let spawn = profiles.resolve(object).unwrap();
                    assert_ne!(spawn.name, "DUMMY_ACTOR");
                    kinds.insert(object.kind);
                    count += 1;
                    if spawn.name == "EN_COIN" {
                        coins += 1;
                    }
                }
            }
        }
        assert_eq!((count, kinds.len(), coins), (14592, 359, 3313));
        assert_eq!(
            profiles.resolve(placement(32)).unwrap().name,
            "EN_STAR_COIN"
        );
        assert_eq!(
            profiles.resolve(placement(482)).unwrap().name,
            "AC_BOSS_KOOPA_BG_EFFECT"
        );
    }
}
