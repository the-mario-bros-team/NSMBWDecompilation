//! A course and the native resources needed to run it. Use
//! [`CoursePackage::load`] for a single extracted course, or keep a [`Loader`]
//! per disc to share decoded tables and scene resources across courses.
//! Packages own their handles and outlive the DOL, BRSAR and loader.

use crate::audio::{Resolver, Source};
use crate::course::Object;
use crate::profiles::{Profiles, Sprite};
use crate::scene::{self, Preset, Scene};
use crate::tileset::{Collision, TILES};
use crate::tileset_behavior::Behavior;
use crate::Error;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

const SOUND_ARCHIVE: &str = "Sound/wii_mj2d_sound.brsar";

/// A placement with its sprite definition and resolved profile name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Actor {
    pub object: Object,
    pub sprite: Sprite,
    pub name: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    /// Sound ID in the BRSAR, suitable for [`Resolver::by_id`].
    pub id: u32,
    pub label: &'static str,
    /// Relative to Sound/. Stream samples are loaded on demand by the player.
    pub path: String,
}

pub struct ZoneAssets {
    pub environment: Arc<Preset>,
    /// Same order and settings as the source zone's placements.
    pub actors: Vec<Actor>,
    /// None for BGM code zero.
    pub music: Option<Track>,
}

pub type BehaviorTable = [Behavior; TILES];

pub struct AreaAssets {
    /// Indexed by Pa slot. A missing slot stays empty.
    pub tables: [Option<Arc<BehaviorTable>>; 4],
    /// Keyed by the authored zone ID, which need not equal its ordinal.
    pub zones: BTreeMap<u8, ZoneAssets>,
}

impl AreaAssets {
    /// A ten-bit cell ID, for example [`crate::tileset::ObjectTile::id`].
    pub fn behavior(&self, id: u16) -> Option<Behavior> {
        let table = self.tables.get(usize::from(id >> 8))?.as_ref()?;
        Some(table[usize::from(id & 0xff)])
    }
}

pub struct CoursePackage {
    pub world: u8,
    pub level: u8,
    scene: Scene,
    assets: BTreeMap<u8, AreaAssets>,
}

impl CoursePackage {
    /// `files` is the extracted files directory alongside sys/main.dol.
    pub fn load(files: &Path, world: u8, level: u8) -> Result<Self, Error> {
        let read =
            |name: &str| std::fs::read(files.join(name)).map_err(|e| Error(format!("{name}: {e}")));
        let profiles = Profiles::parse(&read("../sys/main.dol")?)?;
        let archive = read(SOUND_ARCHIVE)?;
        let sounds = Resolver::parse(&archive)?;
        Loader::new(&profiles, &sounds).load(world, level, read)
    }

    /// Original areas, geometry, paths, layers and entrance links.
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Lookup by one-based course file number.
    pub fn area(&self, number: u8) -> Option<&AreaAssets> {
        self.assets.get(&number)
    }

    pub fn zone(&self, area: u8, id: u8) -> Option<&ZoneAssets> {
        self.area(area)?.zones.get(&id)
    }
}

pub struct Loader<'a> {
    scenes: scene::Loader,
    profiles: &'a Profiles,
    sounds: &'a Resolver<'a>,
    tables: BTreeMap<String, Arc<BehaviorTable>>,
    names: BTreeMap<u16, Arc<str>>,
}

fn table(rows: &[Collision]) -> Result<BehaviorTable, Error> {
    let rows: &[Collision; TILES] = rows
        .try_into()
        .map_err(|_| Error(format!("expected {TILES} tile records, got {}", rows.len())))?;
    Ok(std::array::from_fn(|i| rows[i].behavior()))
}

impl<'a> Loader<'a> {
    pub fn new(profiles: &'a Profiles, sounds: &'a Resolver<'a>) -> Self {
        Self {
            scenes: scene::Loader::default(),
            profiles,
            sounds,
            tables: BTreeMap::new(),
            names: BTreeMap::new(),
        }
    }

    /// The callback reads paths relative to files/ on the same disc as
    /// the profiles and sound archive. No stream sample data is read.
    pub fn load(
        &mut self,
        world: u8,
        level: u8,
        read: impl FnMut(&str) -> Result<Vec<u8>, Error>,
    ) -> Result<CoursePackage, Error> {
        let scene = self.scenes.load(world, level, read)?;
        let mut assets = BTreeMap::new();
        for area in &scene.areas {
            let resolved = self.resolve_area(area).map_err(|e| {
                Error(format!(
                    "course {world:02}-{level:02} area {}: {e}",
                    area.number
                ))
            })?;
            assets.insert(area.number, resolved);
        }
        Ok(CoursePackage {
            world,
            level,
            scene,
            assets,
        })
    }

    fn resolve_area(&mut self, area: &scene::Area) -> Result<AreaAssets, Error> {
        let mut tables = [None, None, None, None];
        for (slot, set) in tables.iter_mut().zip(&area.tilesets) {
            let Some(set) = set else { continue };
            let cached = match self.tables.entry(set.name.clone()) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(Arc::new(table(&set.data.collision)?))
                }
            };
            *slot = Some(Arc::clone(cached));
        }
        let mut zones = BTreeMap::new();
        for zone in &area.zones {
            let id = zone.bounds.id;
            let data = self
                .resolve_zone(zone)
                .map_err(|e| Error(format!("zone {id}: {e}")))?;
            zones.insert(id, data);
        }
        Ok(AreaAssets { tables, zones })
    }

    fn resolve_zone(&mut self, zone: &scene::Zone) -> Result<ZoneAssets, Error> {
        let mut actors = Vec::with_capacity(zone.spawns.len());
        for &object in &zone.spawns {
            let spawn = self.profiles.resolve(object)?;
            let name = self
                .names
                .entry(spawn.sprite.profile.0)
                .or_insert_with(|| Arc::from(spawn.name));
            actors.push(Actor {
                object,
                sprite: spawn.sprite,
                name: Arc::clone(name),
            });
        }
        let music = match (zone.music_label, zone.music(self.sounds)?) {
            (None, None) => None,
            (Some(label), Some(sound)) => {
                let Source::Stream(path) = sound.source else {
                    return Err(Error(format!("{label} is not a stream")));
                };
                Some(Track {
                    id: sound.id,
                    label,
                    path: path.to_owned(),
                })
            }
            _ => return Err(Error("inconsistent zone music".into())),
        };
        Ok(ZoneAssets {
            environment: Arc::clone(&zone.environment),
            actors,
            music,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_slots_and_shared_tables_do_not_alias_invalid_ids() {
        let mut rows = [Collision {
            flags: 0,
            unk_4: [0; 4],
        }; TILES];
        rows[0].flags = 2;
        rows[255].flags = 16;
        let data = Arc::new(table(&rows).unwrap());
        let area = AreaAssets {
            tables: [None, Some(Arc::clone(&data)), None, Some(data)],
            zones: BTreeMap::new(),
        };
        assert!(area.behavior(0x100).unwrap().is_coin());
        assert!(area.behavior(0x3ff).unwrap().is_brick());
        assert_eq!(area.behavior(0x1ff), area.behavior(0x3ff));
        for id in [0, 0x200, 0x400, u16::MAX] {
            assert!(area.behavior(id).is_none());
        }
        assert!(table(&rows[1..]).is_err());
        assert!(table(&[rows[0]; TILES + 1]).is_err());
    }

    #[test]
    fn package_uses_authored_area_and_zone_ids() {
        let environment = Arc::new(Preset {
            name: "test",
            lighting: Vec::new(),
            light_maps: Vec::new(),
            fog: Vec::new(),
        });
        let zone = ZoneAssets {
            environment,
            actors: Vec::new(),
            music: None,
        };
        let area = AreaAssets {
            tables: [None, None, None, None],
            zones: BTreeMap::from([(9, zone)]),
        };
        let package = CoursePackage {
            world: 1,
            level: 1,
            scene: Scene { areas: Vec::new() },
            assets: BTreeMap::from([(3, area)]),
        };
        assert!(package.area(1).is_none());
        assert!(package.zone(3, 0).is_none());
        assert!(package.zone(1, 9).is_none());
        let zone = package.zone(3, 9).unwrap();
        assert!(zone.music.is_none());
        assert_eq!(zone.environment.name, "test");
    }

    fn retail() -> Option<std::path::PathBuf> {
        crate::retail_files().filter(|root| root.join("../sys/main.dol").is_file())
    }

    #[test]
    fn retail_one_call_package_owns_its_resources() {
        let Some(root) = retail() else { return };
        let package = CoursePackage::load(&root, 1, 1).unwrap();
        let zone = package.zone(1, 0).unwrap();
        assert_eq!(zone.actors.len(), 77);
        assert!(!zone.environment.lighting.is_empty());
        assert!(package.area(1).unwrap().behavior(0x1e).unwrap().is_coin());
        let track = zone.music.as_ref().unwrap();
        assert_eq!(track.label, "STRM_BGM_CHIJOU");
        assert_eq!(track.id, 1850);
        assert_eq!(track.path, "stream/STRM_BGM_CHIJOU.brstm");
    }

    #[test]
    fn every_retail_course_resolves_with_one_shared_loader() {
        let Some(root) = retail() else { return };
        let profiles =
            Profiles::parse(&std::fs::read(root.join("../sys/main.dol")).unwrap()).unwrap();
        let archive = std::fs::read(root.join(SOUND_ARCHIVE)).unwrap();
        let sounds = Resolver::parse(&archive).unwrap();
        let mut loader = Loader::new(&profiles, &sounds);
        let mut totals = [0usize; 6];
        let mut slots = [0usize; 4];
        for entry in std::fs::read_dir(root.join("Stage")).unwrap() {
            let file = entry.unwrap().path();
            if file.extension().is_none_or(|ext| ext != "arc") {
                continue;
            }
            let (w, l) = file
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .split_once('-')
                .unwrap();
            let package = loader
                .load(w.parse().unwrap(), l.parse().unwrap(), |name| {
                    std::fs::read(root.join(name)).map_err(|e| Error(e.to_string()))
                })
                .unwrap();
            totals[0] += 1;
            for area in &package.scene().areas {
                totals[1] += 1;
                let assets = package.area(area.number).unwrap();
                for (slot, data) in assets.tables.iter().enumerate() {
                    assert_eq!(data.is_some(), area.tilesets[slot].is_some());
                    slots[slot] += usize::from(data.is_some());
                }
                for id in 0..1024 {
                    assert_eq!(assets.behavior(id), area.tile_behavior(id));
                }
                for zone in &area.zones {
                    let data = package.zone(area.number, zone.bounds.id).unwrap();
                    totals[2] += 1;
                    assert!(Arc::ptr_eq(&data.environment, &zone.environment));
                    assert_eq!(data.actors.len(), zone.spawns.len());
                    for (actor, &object) in data.actors.iter().zip(&zone.spawns) {
                        let expected = profiles.resolve(object).unwrap();
                        assert_eq!(actor.object, object);
                        assert_eq!(actor.sprite, expected.sprite);
                        assert_eq!(actor.name.as_ref(), expected.name);
                        totals[3] += 1;
                    }
                    if let Some(track) = &data.music {
                        let resolved = sounds.by_id(track.id).unwrap();
                        assert_eq!(resolved.label, Some(track.label));
                        assert_eq!(zone.music_label, Some(track.label));
                        assert!(root.join("Sound").join(&track.path).is_file());
                        totals[4] += 1;
                    } else {
                        assert_eq!(zone.bounds.bgm, 0);
                        totals[5] += 1;
                    }
                }
            }
        }
        assert_eq!(totals, [147, 261, 375, 14592, 366, 9]);
        assert_eq!(slots, [261, 253, 55, 57]);
        assert_eq!(loader.tables.len(), 65);
        assert_eq!(loader.names.len(), 359);
    }
}
