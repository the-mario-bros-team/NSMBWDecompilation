//! Native scene assembly over [crate::course]. A Loader belongs to one
//! disc. Provide a reader for disc-relative paths, e.g. a filesystem or
//! an in-memory archive. Scenes retain their assets even after it is dropped.

use crate::audio::{Resolved, Resolver};
use crate::course::{self, Background, Entrance, Object, ScrollLimit, Tile};
use crate::environment::{self, Environment};
use crate::tileset::Tileset;
use crate::{archive_files, be16, be32, Error};
use std::collections::BTreeMap;
use std::sync::Arc;

// US revision 2: three parallel filename arrays in d_basesNP.rel at
// file offsets 0x1d0828, 0x1d0884 and 0x1d08e0, indexed by color_obj.
const PRESETS: [&str; 23] = [
    "MainScene",
    "ChikaScene",
    "WaterScene",
    "FireScene",
    "SabakuScene",
    "KaiganScene",
    "DaishizenScene",
    "YukiDayScene",
    "SoraScene",
    "IwabaScene",
    "TorideScene",
    "ShiroScene",
    "ObakeScene",
    "KurayamiChikaScene",
    "ObakeOutScene",
    "ShinkaiScene",
    "SabakuChikaScene",
    "KoriChikaScene",
    "Fire2Scene",
    "KoopaScene",
    "Fire3Scene",
    "KumoriSoraScene",
    "Toride2Scene",
];

// Course BGM codes 1..=24, from the eight-byte table at main.dol file
// offset 0x2f27f0. Resolve the labels in the active archive instead of
// treating a zone code as a sound ID. Zero has no authored stream.
const MUSIC: [&str; 24] = [
    "STRM_BGM_CHIJOU",
    "STRM_BGM_CHIKA",
    "STRM_BGM_WATER",
    "STRM_BGM_ATHLETIC",
    "STRM_BGM_OBAKE",
    "STRM_BGM_SABAKU",
    "STRM_BGM_YUKI",
    "STRM_BGM_KAZAN",
    "STRM_BGM_TORIDE",
    "STRM_BGM_SHIRO",
    "STRM_BGM_HIKOUSEN",
    "STRM_BGM_BONUS",
    "STRM_BGM_ROAD_TO_LAST",
    "STRM_BGM_TORIDE_BOSS",
    "STRM_BGM_SHIRO_BOSS",
    "STRM_BGM_MINIGAME",
    "STRM_BGM_HIKOUSEN_BOSS",
    "STRM_BGM_MORI",
    "STRM_BGM_MG_BTL",
    "STRM_BGM_SANBASHI",
    "STRM_BGM_KAZAN_TIKA",
    "STRM_BGM_PEACH_CASTLE",
    "STRM_BGM_STAFF_CREDIT",
    "STRM_BGM_HIKOUSEN_ROUKA",
];

pub struct Preset {
    pub name: &'static str,
    /// WaterScene has two consecutive lighting blocks.
    pub lighting: Vec<Environment>,
    pub light_maps: Vec<Environment>,
    pub fog: Vec<Environment>,
}

pub struct Zone {
    pub bounds: course::Area,
    pub camera: ScrollLimit,
    pub backgrounds: [Background; 2],
    pub environment: Arc<Preset>,
    pub music_label: Option<&'static str>,
    pub entrances: Vec<Entrance>,
    /// Block 7 order is preserved, including repeated actor kinds.
    pub spawns: Vec<Object>,
}

impl Zone {
    pub fn music<'a>(&self, resolver: &'a Resolver<'_>) -> Result<Option<Resolved<'a>>, Error> {
        let Some(label) = self.music_label else {
            return Ok(None);
        };
        let sound = resolver
            .by_label(label)?
            .ok_or_else(|| Error(format!("missing zone sound {label}")))?;
        Ok(Some(sound))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathNode {
    pub x: u16,
    pub y: u16,
    pub speed: f32,
    pub acceleration: f32,
    pub delay: u16,
    pub unk_e: u16,
}

pub struct Path {
    pub id: u8,
    pub flags: u16,
    pub nodes: Vec<PathNode>,
}

impl PathNode {
    pub fn world_position(self) -> [f32; 2] {
        [f32::from(self.x), -f32::from(self.y)]
    }
}

impl Path {
    /// Uniform Catmull-Rom through the authored nodes in Y-up coordinates.
    /// This is a presentation curve. The caller controls timing and looping.
    pub fn sample(&self, segment: usize, t: f32) -> Option<[f32; 2]> {
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let nodes = self.nodes.get(segment..)?;
        let p = nodes.first()?.world_position();
        let q = nodes.get(1)?.world_position();
        let before = segment
            .checked_sub(1)
            .map(|i| self.nodes[i].world_position());
        let after = nodes.get(2).map(|n| n.world_position());
        Some(spline(before, p, q, after, t))
    }
}

pub(crate) fn spline<const N: usize>(
    before: Option<[f32; N]>,
    p: [f32; N],
    q: [f32; N],
    after: Option<[f32; N]>,
    t: f32,
) -> [f32; N] {
    if t == 0.0 {
        return p;
    }
    if t == 1.0 {
        return q;
    }
    std::array::from_fn(|k| {
        let delta = q[k] - p[k];
        let m = before.map_or(delta, |v| 0.5 * (q[k] - v[k]));
        let n = after.map_or(delta, |v| 0.5 * (v[k] - p[k]));
        p[k] + t * (m + t * (3.0 * delta - 2.0 * m - n + t * (m + n - 2.0 * delta)))
    })
}

fn path(run: &course::Run, nodes: &[course::Node]) -> Result<Path, Error> {
    let id = (run.unk_0 >> 8) as u8;
    let start = usize::from(run.first);
    let slice = nodes
        .get(start..start + usize::from(run.count))
        .ok_or_else(|| Error(format!("path {id} references missing nodes")))?;
    let nodes = slice
        .iter()
        .map(|n| PathNode {
            x: n.unk_0,
            y: n.unk_2,
            speed: f32::from_bits(be32(&n.unk_4, 0)),
            acceleration: f32::from_bits(be32(&n.unk_4, 4)),
            delay: be16(&n.unk_4, 8),
            unk_e: be16(&n.unk_4, 10),
        })
        .collect();
    Ok(Path {
        id,
        flags: run.unk_6,
        nodes,
    })
}

pub struct TileSetRef {
    pub name: String,
    pub data: Arc<Tileset>,
}

pub struct Area {
    pub number: u8,
    pub settings: course::Settings,
    pub zones: Vec<Zone>,
    pub paths: Vec<Path>,
    pub actor_kinds: Vec<course::ObjectKind>,
    pub tilesets: [Option<TileSetRef>; 4],
    pub layers: [Option<Vec<Tile>>; 3],
    pub block3: Vec<course::Block3>,
    pub locations: Vec<course::Block10>,
    pub scroll_areas: Vec<course::ScrollArea>,
}

impl Area {
    /// Preserve course order when multiple runs have the same ID.
    pub fn paths_by_id(&self, id: u8) -> impl Iterator<Item = &Path> {
        self.paths.iter().filter(move |path| path.id == id)
    }

    pub fn zone(&self, id: u8) -> Option<&Zone> {
        self.zones.iter().find(|z| z.bounds.id == id)
    }

    pub fn entrance(&self, id: u8) -> Option<&Entrance> {
        self.zones
            .iter()
            .flat_map(|z| &z.entrances)
            .find(|e| e.id == id)
    }

    pub fn tile_object(&self, tile: &Tile) -> Option<&crate::tileset::Object> {
        let set = self.tilesets.get(tile.tileset())?.as_ref()?;
        set.data.objects.get(usize::from(tile.object()))
    }
}

pub struct Scene {
    pub areas: Vec<Area>,
}

impl Scene {
    /// Course file numbers are one-based and need not be contiguous.
    pub fn area(&self, number: u8) -> Option<&Area> {
        self.areas.iter().find(|area| area.number == number)
    }

    /// Follow the encoded target, without applying gameplay restrictions.
    /// Some retail entrances have no corresponding destination.
    pub fn destination(&self, from: u8, entrance: &Entrance) -> Option<(&Area, &Entrance)> {
        let number = if entrance.dest_file == 0 {
            from
        } else {
            entrance.dest_file
        };
        let area = self.area(number)?;
        let id = if entrance.dest_entrance == 0xff {
            area.settings.start_entrance
        } else {
            entrance.dest_entrance
        };
        Some((area, area.entrance(id)?))
    }
}

/// Reuse a loader for stages on the same disc to share decoded assets.
#[derive(Default)]
pub struct Loader {
    tilesets: BTreeMap<String, Arc<Tileset>>,
    files: Option<BTreeMap<String, Vec<u8>>>,
    presets: BTreeMap<u16, Arc<Preset>>,
}

type Reader<'a> = dyn FnMut(&str) -> Result<Vec<u8>, Error> + 'a;

impl Loader {
    /// Load Stage/WW-LL.arc, Stage/Texture/*.arc and Env/Env_course.arc.
    /// The audio archive can be shared independently via [Resolver].
    pub fn load(
        &mut self,
        world: u8,
        level: u8,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, Error>,
    ) -> Result<Scene, Error> {
        let name = format!("Stage/{world:02}-{level:02}.arc");
        let stage = course::Stage::parse(read(&name)?)?;
        if stage.files.is_empty() {
            return Err(Error(format!("{name}: no course files")));
        }
        let mut areas = Vec::new();
        for file in stage.files {
            let n = file.number;
            let area = self
                .area(file, &mut read)
                .map_err(|e| Error(format!("{name} area {n}: {e}")))?;
            areas.push(area);
        }
        Ok(Scene { areas })
    }

    fn preset(&mut self, id: u16, read: &mut Reader<'_>) -> Result<Arc<Preset>, Error> {
        if let Some(preset) = self.presets.get(&id) {
            return Ok(Arc::clone(preset));
        }
        let name = *PRESETS
            .get(usize::from(id))
            .ok_or_else(|| Error(format!("unknown lighting preset {id}")))?;
        if self.files.is_none() {
            let files = archive_files(read("Env/Env_course.arc")?)?;
            self.files = Some(
                files
                    .into_iter()
                    .map(|(path, data)| (path.trim_start_matches("./").to_owned(), data))
                    .collect(),
            );
        }
        let blocks = |path: String| {
            let bytes = self
                .files
                .as_ref()
                .and_then(|f| f.get(&path))
                .ok_or_else(|| Error(format!("missing {path}")))?;
            environment::parse(bytes).map_err(|e| Error(format!("{path}: {e}")))
        };
        let preset = Arc::new(Preset {
            name,
            lighting: blocks(format!("light/{name}.blight"))?,
            light_maps: blocks(format!("light/{name}.blmap"))?,
            fog: blocks(format!("fog/{name}.bfog"))?,
        });
        if !preset
            .lighting
            .iter()
            .all(|v| matches!(v, Environment::Lighting { .. }))
            || !preset
                .light_maps
                .iter()
                .all(|v| matches!(v, Environment::LightMap(_)))
            || !preset.fog.iter().all(|v| matches!(v, Environment::Fog(_)))
        {
            return Err(Error(format!("unexpected environment block in {name}")));
        }
        self.presets.insert(id, Arc::clone(&preset));
        Ok(preset)
    }

    fn tileset(
        &mut self,
        bytes: &[u8],
        read: &mut Reader<'_>,
    ) -> Result<Option<TileSetRef>, Error> {
        if bytes.is_empty() {
            return Ok(None);
        }
        if !bytes
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(Error("invalid tileset name".into()));
        }
        let name = String::from_utf8_lossy(bytes).into_owned();
        let data = match self.tilesets.entry(name.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => Arc::clone(entry.get()),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let bytes = read(&format!("Stage/Texture/{name}.arc"))?;
                Arc::clone(entry.insert(Arc::new(Tileset::parse(&name, bytes)?)))
            }
        };
        Ok(Some(TileSetRef { name, data }))
    }

    fn area(&mut self, file: course::StageFile, read: &mut Reader<'_>) -> Result<Area, Error> {
        let c = file.course;
        let mut tilesets = [None, None, None, None];
        for (slot, target) in tilesets.iter_mut().enumerate() {
            *target = self.tileset(c.tileset(slot), read)?;
        }
        let paths = c
            .runs
            .iter()
            .map(|r| path(r, &c.nodes))
            .collect::<Result<_, _>>()?;
        let mut zones: Vec<Zone> = Vec::new();
        let background = |list: &[Background], id: u8| {
            list.iter()
                .find(|bg| bg.id as u8 == id)
                .copied()
                .ok_or_else(|| Error(format!("missing background {id}")))
        };
        for bounds in c.areas {
            if zones.iter().any(|z| z.bounds.id == bounds.id) {
                return Err(Error(format!("duplicate zone {}", bounds.id)));
            }
            let camera = c
                .scroll_limits
                .iter()
                .find(|l| l.id as u8 == bounds.unk_d)
                .copied()
                .ok_or_else(|| Error(format!("missing camera limits {}", bounds.unk_d)))?;
            let backgrounds = [
                background(&c.backgrounds_a, bounds.background_a)?,
                background(&c.backgrounds_b, bounds.background_b)?,
            ];
            let music_label = match bounds.bgm {
                0 => None,
                id => Some(
                    *MUSIC
                        .get(usize::from(id - 1))
                        .ok_or_else(|| Error(format!("unknown course BGM {id}")))?,
                ),
            };
            zones.push(Zone {
                bounds,
                camera,
                backgrounds,
                music_label,
                environment: self.preset(bounds.color_obj, read)?,
                entrances: Vec::new(),
                spawns: Vec::new(),
            });
        }
        for entrance in c.entrances {
            let zone = zones
                .iter_mut()
                .find(|z| z.bounds.id == entrance.area)
                .ok_or_else(|| Error(format!("entrance {} outside known zones", entrance.id)))?;
            zone.entrances.push(entrance);
        }
        for spawn in c.objects {
            let zone = zones
                .iter_mut()
                .find(|z| z.bounds.id == spawn.area)
                .ok_or_else(|| Error(format!("actor {} outside known zones", spawn.kind)))?;
            zone.spawns.push(spawn);
        }
        let area = Area {
            number: file.number,
            settings: c.settings,
            zones,
            paths,
            actor_kinds: c.object_kinds,
            tilesets,
            layers: file.layers,
            block3: c.block3,
            locations: c.block10,
            scroll_areas: c.scroll_areas,
        };
        for tile in area.layers.iter().flatten().flatten() {
            if area.tile_object(tile).is_none() {
                return Err(Error(format!(
                    "unknown object {} in tileset slot {}",
                    tile.object(),
                    tile.tileset()
                )));
            }
        }
        Ok(area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> course::StageFile {
        let mut blocks: [Vec<u8>; 14] = std::array::from_fn(|_| Vec::new());
        blocks[0] = vec![0; 128];
        blocks[0][64..68].copy_from_slice(b"test");
        blocks[1] = vec![0; 20];
        blocks[1][16] = 7;
        blocks[2] = vec![0; 24];
        blocks[2][17] = 4;
        blocks[4] = vec![0; 24];
        blocks[4][1] = 2;
        blocks[5] = vec![0; 24];
        blocks[5][1] = 3;
        blocks[6] = vec![0; 20];
        blocks[6][8..11].copy_from_slice(&[7, 3, 255]);
        blocks[6][13] = 5;
        blocks[7] = vec![0; 32];
        blocks[7][1] = 12;
        blocks[7][12] = 5;
        blocks[7][17] = 10;
        blocks[7][28] = 5;
        blocks[8] = vec![0, 12, 0, 0, 0, 10, 0, 0];
        blocks[9] = vec![0; 24];
        blocks[9][12..14].copy_from_slice(&[5, 4]);
        blocks[9][18..20].copy_from_slice(&[2, 3]);
        blocks[9][22] = 1;
        blocks[12] = vec![9, 0, 0, 1, 0, 1, 0, 2];
        blocks[13] = vec![0; 32];
        blocks[13][16..20].copy_from_slice(&[0, 40, 0, 80]);
        blocks[13][20..24].copy_from_slice(&1.5f32.to_be_bytes());
        blocks[13][24..28].copy_from_slice(&0.25f32.to_be_bytes());
        blocks[13][29] = 15;
        let mut bytes = vec![0; 14 * 8];
        for (i, block) in blocks.into_iter().enumerate() {
            let at = bytes.len() as u32;
            bytes[8 * i..8 * i + 4].copy_from_slice(&at.to_be_bytes());
            bytes[8 * i + 4..8 * i + 8].copy_from_slice(&(block.len() as u32).to_be_bytes());
            bytes.extend(block);
        }
        let tile = Tile {
            unk_0: 0x2000,
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        };
        course::StageFile {
            number: 1,
            course: course::Course::parse(&bytes).unwrap(),
            layers: [None, Some(vec![tile]), None],
        }
    }

    fn loader() -> Loader {
        let mut loader = Loader::default();
        let block = |magic: &[u8; 4], len: usize, version| {
            let mut data = vec![0; len];
            data[..4].copy_from_slice(magic);
            data[4..8].copy_from_slice(&(len as u32).to_be_bytes());
            data[8] = version;
            data
        };
        loader.files = Some(BTreeMap::from([
            ("light/MainScene.blight".into(), block(b"LGHT", 40, 2)),
            ("light/MainScene.blmap".into(), block(b"LMAP", 32, 0)),
            ("fog/MainScene.bfog".into(), block(b"FOGM", 20, 0)),
        ]));
        loader.tilesets.insert(
            "test".into(),
            Arc::new(Tileset {
                collision: vec![],
                texture: vec![],
                animations: vec![],
                other: vec![],
                objects: vec![crate::tileset::Object {
                    width: 1,
                    height: 1,
                    rows: vec![],
                }],
            }),
        );
        loader
    }

    fn no_read(path: &str) -> Result<Vec<u8>, Error> {
        panic!("unexpected read of {path}")
    }

    #[test]
    fn paths_keep_duplicate_ids_in_course_order() {
        let mut area = loader().area(fixture(), &mut no_read).unwrap();
        let id = area.paths[0].id;
        area.paths.push(Path {
            id,
            flags: 7,
            nodes: vec![],
        });
        let mut paths = area.paths_by_id(id);
        assert!(std::ptr::eq(paths.next().unwrap(), &area.paths[0]));
        assert_eq!(paths.next().unwrap().flags, 7);
        assert!(paths.next().is_none());
    }

    #[test]
    fn course_curve_uses_world_y_and_neighboring_tangents() {
        let mut area = loader().area(fixture(), &mut no_read).unwrap();
        let path = &mut area.paths[0];
        let node = path.nodes[0];
        path.nodes = [0, 4, 12]
            .map(|x| PathNode {
                x,
                y: x + 1,
                ..node
            })
            .into();
        assert_eq!(path.sample(0, 0.5), Some([1.75, -2.75]));
        assert_eq!(path.sample(1, 0.5), Some([7.75, -8.75]));
    }

    #[test]
    fn incomplete_paths_and_invalid_parameters_have_no_segment() {
        let mut area = loader().area(fixture(), &mut no_read).unwrap();
        let path = &mut area.paths[0];
        path.nodes.truncate(1);
        assert_eq!(path.sample(0, 0.), None);
        path.nodes.push(path.nodes[0]);
        for t in [-1., 1.01, f32::NAN, f32::INFINITY] {
            assert_eq!(path.sample(0, t), None);
        }
        assert_eq!(path.sample(usize::MAX, 0.), None);
        path.nodes.clear();
        assert_eq!(path.sample(0, 0.), None);
    }

    #[test]
    fn retail_course_segments_hit_both_anchors() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let bundle = crate::GameBundle::open(&root).unwrap();
        let mut loader = Loader::default();
        let mut counts = [0; 4];
        for asset in bundle.assets().iter() {
            let crate::assets::Id::Course(id) = asset.id else {
                continue;
            };
            let scene = loader
                .load(id.world() + 1, id.stage() + 1, |path| {
                    std::fs::read(root.join(path)).map_err(|e| Error(e.to_string()))
                })
                .unwrap();
            counts[0] += 1;
            for area in &scene.areas {
                counts[1] += 1;
                for path in &area.paths {
                    counts[2] += 1;
                    counts[3] += path.nodes.len();
                    assert!(area.paths_by_id(path.id).any(|p| std::ptr::eq(p, path)));
                    for (i, pair) in path.nodes.windows(2).enumerate() {
                        assert_eq!(path.sample(i, 0.), Some(pair[0].world_position()));
                        assert_eq!(path.sample(i, 1.), Some(pair[1].world_position()));
                        assert!(path.sample(i, 0.5).unwrap().into_iter().all(f32::is_finite));
                    }
                }
            }
        }
        assert_eq!(counts, [147, 261, 55, 424]);
    }

    #[test]
    fn sparse_ids_spawns_and_shared_assets_survive_the_loader() {
        let scene = {
            let mut loader = loader();
            let first = loader.area(fixture(), &mut no_read).unwrap();
            let mut next = fixture();
            next.number = 3;
            next.course.entrances[0].dest_file = 0;
            next.course.areas[0].bgm = 0;
            let third = loader.area(next, &mut no_read).unwrap();
            Scene {
                areas: vec![first, third],
            }
        };
        let area = scene.area(1).unwrap();
        let zone = area.zone(5).unwrap();
        assert_eq!(
            zone.spawns.iter().map(|o| o.kind).collect::<Vec<_>>(),
            [12, 10]
        );
        assert_eq!(zone.camera.id, 4);
        assert_eq!(zone.backgrounds.map(|b| b.id), [2, 3]);
        assert_eq!(zone.music_label, Some("STRM_BGM_CHIJOU"));
        let mut entry = *area.entrance(7).unwrap();
        let (target, dest) = scene.destination(1, &entry).unwrap();
        assert_eq!((target.number, dest.id), (3, 7));
        assert_eq!(scene.destination(3, dest).unwrap().0.number, 3);
        entry.dest_file = 2;
        assert!(scene.destination(1, &entry).is_none());
        entry.dest_file = 3;
        entry.dest_entrance = 6;
        assert!(scene.destination(1, &entry).is_none());
        let other = target.zone(5).unwrap();
        assert_eq!(other.music_label, None);
        assert!(Arc::ptr_eq(&zone.environment, &other.environment));
        assert!(Arc::ptr_eq(
            &area.tilesets[2].as_ref().unwrap().data,
            &target.tilesets[2].as_ref().unwrap().data
        ));
        let path = &area.paths[0];
        assert_eq!((path.id, path.flags), (9, 2));
        assert_eq!(
            path.nodes,
            [PathNode {
                x: 40,
                y: 80,
                speed: 1.5,
                acceleration: 0.25,
                delay: 15,
                unk_e: 0
            }]
        );
        let tile = &area.layers[1].as_ref().unwrap()[0];
        assert_eq!(area.tile_object(tile).unwrap().width, 1);
    }

    #[test]
    fn rejects_dangling_references_and_unsafe_names() {
        let mut loader = loader();
        for case in 0..9 {
            let mut file = fixture();
            let c = &mut file.course;
            match case {
                0 => c.runs[0].count = 2,
                1 => c.objects[0].area = 1,
                2 => c.entrances[0].area = 1,
                3 => c.areas[0].color_obj = 23,
                4 => c.areas[0].background_b = 8,
                5 => c.areas[0].bgm = 255,
                6 => file.layers[1].as_mut().unwrap()[0].unk_0 = 0x2001,
                7 => c.tilesets[2][..4].copy_from_slice(b"../x"),
                _ => c.scroll_limits.clear(),
            }
            assert!(loader.area(file, &mut no_read).is_err(), "case {case}");
        }
        assert!(Loader::default()
            .load(1, 1, |path| {
                assert_eq!(path, "Stage/01-01.arc");
                Ok(vec![])
            })
            .is_err());
    }

    #[test]
    fn a_mislabeled_environment_is_not_cached() {
        let mut loader = loader();
        let files = loader.files.as_mut().unwrap();
        let fog = files["fog/MainScene.bfog"].clone();
        files.insert("light/MainScene.blight".into(), fog);
        assert!(loader.area(fixture(), &mut no_read).is_err());
        assert!(loader.presets.is_empty());
    }

    #[test]
    fn every_retail_scene_and_sound_reference() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let audio = std::fs::read(root.join("Sound/wii_mj2d_sound.brsar")).unwrap();
        let resolver = Resolver::parse(&audio).unwrap();
        let mut loader = Loader::default();
        let mut reads = BTreeMap::new();
        let mut totals = [0usize; 10];
        for entry in std::fs::read_dir(root.join("Stage")).unwrap() {
            let file = entry.unwrap().path();
            if !file.extension().is_some_and(|ext| ext == "arc") {
                continue;
            }
            let (w, l) = file
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .split_once('-')
                .unwrap();
            let scene = loader
                .load(w.parse().unwrap(), l.parse().unwrap(), |path| {
                    *reads.entry(path.to_owned()).or_insert(0usize) += 1;
                    std::fs::read(root.join(path)).map_err(|e| Error(format!("{path}: {e}")))
                })
                .unwrap();
            totals[0] += 1;
            for area in &scene.areas {
                totals[1] += 1;
                totals[2] += area.zones.len();
                totals[3] += area.paths.len();
                totals[4] += area.paths.iter().map(|p| p.nodes.len()).sum::<usize>();
                for tiles in area.layers.iter().flatten() {
                    totals[5] += 1;
                    totals[6] += tiles.len();
                }
                for zone in &area.zones {
                    totals[7] += zone.spawns.len();
                    totals[8] += zone.entrances.len();
                    for e in &zone.entrances {
                        totals[9] += usize::from(scene.destination(area.number, e).is_none());
                    }
                    let music = zone.music(&resolver).unwrap();
                    assert_eq!(music.is_some(), zone.bounds.bgm != 0);
                    if let Some(sound) = music {
                        assert!(matches!(sound.source, crate::audio::Source::Stream(_)));
                    }
                }
            }
        }
        assert_eq!(totals, [147, 261, 375, 55, 424, 437, 76743, 14592, 825, 40]);
        assert_eq!((loader.tilesets.len(), loader.presets.len()), (65, 23));
        assert_eq!(reads.len(), 147 + 65 + 1);
        assert!(reads.values().all(|&n| n == 1));
    }
}
