use super::*;
use std::fs;
use std::path::PathBuf;

#[test]
fn direct_source_reads_only_indexed_paths_and_caches_layouts() {
    use std::sync::Mutex;
    let requests = Arc::new(Mutex::new(Vec::new()));
    let calls = Arc::clone(&requests);
    let paths = vec![
        "opening.bnr".into(),
        "Layout/test/test.arc".into(),
        "Effect/demo.breff".into(),
    ];
    let bundle = GameBundle::from_source((paths, move |p: &str| {
        calls.lock().unwrap().push(p.to_owned());
        match p {
            "files/Layout/test/test.arc" => Ok(archive()),
            _ => Err(format!("missing {p}")),
        }
    }))
    .unwrap();
    assert!(requests.lock().unwrap().is_empty());
    for _ in 0..2 {
        assert_eq!(bundle.layouts().get("", "test").unwrap().layouts.len(), 2);
        assert!(bundle.profiles().is_err());
    }
    assert!(bundle.read(&Id::File("../sys/main.dol".into())).is_err());
    assert!(bundle.effects().is_err());
    assert_eq!(
        *requests.lock().unwrap(),
        [
            "files/Layout/test/test.arc",
            "sys/main.dol",
            "files/Effect/demo.breff"
        ]
    );
    for bad in [
        vec![],
        vec!["opening.bnr".into(), "../x".into()],
        vec!["opening.bnr".into(); 2],
    ] {
        assert!(GameBundle::from_source((bad, |_: &str| unreachable!())).is_err());
    }
}

// Private extraction per test. Never reuse or clean an existing directory.
struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("game-bundle-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        fixture.write("opening.bnr", &[]);
        fixture
    }

    fn write(&self, path: &str, bytes: &[u8]) {
        let file = self.0.join("DATA/files").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn layout(width: f32) -> Vec<u8> {
    let mut bytes = b"RLYT\xfe\xff\0\x0a".to_vec();
    for word in [
        36u32,
        0x0010_0001,
        u32::from_be_bytes(*b"lyt1"),
        20,
        0,
        width.to_bits(),
        480f32.to_bits(),
    ] {
        bytes.extend(word.to_be_bytes());
    }
    bytes
}

fn archive() -> Vec<u8> {
    let names = b"\0a.brlyt\0b.brlyt\0";
    let mut bytes = Vec::new();
    for word in [
        0x55aa382du32,
        32,
        36 + names.len() as u32,
        96,
        0,
        0,
        0,
        0,
        0x01000000,
        0,
        3,
        1,
        96,
        36,
        9,
        160,
        36,
    ] {
        bytes.extend(word.to_be_bytes());
    }
    bytes.extend(names);
    bytes.resize(96, 0);
    bytes.extend(layout(640.0));
    bytes.resize(160, 0);
    bytes.extend(layout(720.0));
    bytes
}

fn save_bytes() -> Vec<u8> {
    let mut bytes = vec![0; crate::save::SIZE];
    bytes[..5].copy_from_slice(b"SMNE\x0e");
    bytes[0x69c..0x6a0].copy_from_slice(&0xbfb4_b64au32.to_be_bytes());
    for slot in bytes[0x6a0..].as_chunks_mut::<0x980>().0 {
        slot[0] = 14;
        slot[0x97c..].copy_from_slice(&0x58a0_e274u32.to_be_bytes());
    }
    bytes
}

#[test]
fn lazy_open_resolves_roots_scopes_and_multiple_members() {
    let fixture = Fixture::new();
    fixture.write("Layout/test/test.arc", &archive());
    fixture.write("US/EngUS/Layout/test/test.arc", b"broken");
    assert!(GameBundle::open(fixture.0.join("DATA/files/Layout")).is_err());
    for root in [
        fixture.0.clone(),
        fixture.0.join("DATA"),
        fixture.0.join("DATA/files"),
    ] {
        let bundle = GameBundle::open(root).unwrap();
        assert_eq!(bundle.assets().iter().len(), 3);
        let a = bundle.layouts().get("", "test").unwrap();
        assert_eq!(a.layouts["a.brlyt"].size, [640.0, 480.0]);
        assert_eq!(a.layouts["b.brlyt"].size, [720.0, 480.0]);
        assert!(std::ptr::eq(a, bundle.layouts().get("", "test").unwrap()));
        assert!(bundle.layouts().get("US/EngUS", "test").is_err());
        assert!(bundle.layouts().get("US/FraUS", "test").is_err());
        assert!(bundle.read(&Id::File("../sys/main.dol".into())).is_err());
        assert!(bundle.profiles().is_err());
        assert!(bundle.integrity().is_err());
    }
}

#[test]
fn replay_groups_require_an_indexed_stage() {
    let fixture = Fixture::new();
    let mut bytes = vec![0; crate::replay::HEADER_SIZE + 12];
    bytes.extend(u32::MAX.to_be_bytes());
    fixture.write("Replay/title/01-01_1.bin", &bytes);
    fixture.write("Replay/title/01-01_2.bin", &bytes);
    let original = GameBundle::open(&fixture.0).unwrap();
    assert!(original
        .recordings()
        .unwrap_err()
        .0
        .contains("Stage/01-01.arc"));
    fixture.write("Stage/01-01.arc", &[]);
    let bundle = GameBundle::open(&fixture.0).unwrap();
    let catalog = bundle.recordings().unwrap();
    assert_eq!(catalog.len(), 1);
    let id = recordings::Id {
        world: 0,
        course: 0,
        kind: recordings::Kind::Title,
    };
    assert_eq!(catalog[&id].tracks.len(), 2);
    assert!(original.recordings().is_err());
}

#[test]
fn invalid_save_never_replaces_the_attached_profile() {
    let fixture = Fixture::new();
    let mut bundle = GameBundle::open(&fixture.0).unwrap();
    assert!(bundle.save().is_none());
    assert!(bundle
        .world_map(Language::English, Profile::Regular(0))
        .is_err());
    let mut bytes = save_bytes();
    bundle.attach_save(&bytes).unwrap();
    bytes[1024] ^= 1;
    assert!(bundle.attach_save(&bytes).is_err());
    assert_eq!(bundle.save().unwrap().to_bytes(), save_bytes());
}

#[test]
fn retail_placements_link_tiles_cells_profiles_and_music() {
    let Some(files) = crate::retail_files() else {
        return;
    };
    let bundle = GameBundle::open(files).unwrap();
    let sounds = bundle.sounds().unwrap();
    let profiles = bundle.sprite_profiles().unwrap();
    let mut courses = bundle.courses(&sounds).unwrap();
    let mut counts = [0; 5];
    for asset in bundle.assets().iter() {
        let Id::Course(id) = asset.id else { continue };
        let package = courses.load(*id).unwrap();
        counts[0] += 1;
        for area in &package.scene().areas {
            let resolved = package.area(area.number).unwrap();
            for set in area.tilesets.iter().flatten() {
                assert!(bundle
                    .assets()
                    .get(&Id::Tileset(set.name.clone()))
                    .is_some());
            }
            for tile in area.layers.iter().flatten().flatten() {
                let object = area.tile_object(tile).unwrap();
                counts[1] += 1;
                for cell in object.rows.iter().flat_map(|r| &r.tiles) {
                    let expected = area.cell_behavior(*cell).unwrap();
                    assert_eq!(resolved.behavior(cell.id()), Some(expected));
                    counts[2] += 1;
                }
            }
            for zone in &area.zones {
                let z = package.zone(area.number, zone.bounds.id).unwrap();
                assert_eq!(zone.spawns.len(), z.actors.len());
                for (spawn, actor) in zone.spawns.iter().zip(&z.actors) {
                    assert_eq!(profiles.get(spawn.kind), Some(actor.sprite.profile));
                    counts[3] += 1;
                }
                assert_eq!(zone.music_label, z.music.as_ref().map(|m| m.label));
                if let Some(music) = &z.music {
                    let cue = sounds.by_id(music.id).unwrap();
                    assert_eq!(cue.label, Some(music.label));
                    assert_eq!(
                        bundle.assets().stream(&cue).unwrap().path,
                        format!("Sound/{}", music.path)
                    );
                }
                counts[4] += 1;
            }
        }
    }
    assert_eq!(counts, [147, 76743, 261018, 14592, 375]);
}

#[test]
fn retail_world_routes_and_coin_entries_link_stage_archives() {
    use crate::worldmap_graph::{Kind, Vertex};
    let Some(files) = crate::retail_files() else {
        return;
    };
    let mut bundle = GameBundle::open(files).unwrap();
    bundle.attach_save(&save_bytes()).unwrap();
    let map = bundle
        .world_map(Language::English, Profile::Regular(0))
        .unwrap();
    let mut worlds = std::collections::BTreeSet::new();
    let mut courses = std::collections::BTreeSet::new();
    for (section, data) in map.graph.sections().iter().enumerate() {
        for point in &data.points {
            let vertex = Vertex {
                section,
                node: point.name,
            };
            if let Some(Kind::Course(id)) = map.graph.kind(vertex) {
                assert!(bundle.assets().get(&Id::Course(id)).is_some());
                courses.insert(id);
                worlds.insert(id.world());
            }
        }
    }
    assert_eq!(courses.len(), 77);
    assert_eq!(worlds, (0..9).collect());
    let mut displayed = 0;
    for i in 0..map.graph.coins().len() {
        let Some(id) = map.graph.coin_course(i) else {
            continue;
        };
        assert!(courses.contains(&id));
        assert!(id.world() < 8);
        displayed += 1;
    }
    assert_eq!(displayed, 65);
}

#[test]
fn retail_bundle_cross_references() {
    let Some(files) = crate::retail_files() else {
        return;
    };
    if !files.join("../sys/main.dol").is_file() {
        return;
    }
    let mut bundle = GameBundle::open(&files).unwrap();
    let report = bundle.integrity().unwrap();
    assert_eq!(
        report,
        Integrity {
            files: 1184,
            archives: 820,
            archive_members: 2933,
            courses: 147,
            areas: 261,
            zones: 375,
            spawns: 14592,
            tilesets: 67,
            world_map_archives: 56,
            worlds: 9,
            map_courses: 77,
            effect_pairs: 15,
            emitters: 1810,
            effect_textures: 749,
            sound_archives: 1,
            sounds: 1978,
            streams: 88,
            referenced_streams: 85,
            layout_archives: 73,
            layouts: 79,
            animations: 328,
            message_archives: 3,
            messages: 1485,
            replay_files: 212,
            recordings: 153,
        }
    );
    bundle.attach_save(&save_bytes()).unwrap();
    let map = bundle
        .world_map(Language::English, Profile::Regular(0))
        .unwrap();
    for world in 1..=9 {
        assert_eq!(map.world(world).unwrap().number, world);
    }
    assert!(bundle
        .tileset("Pa0_jyotyu")
        .unwrap()
        .behavior(0x1e)
        .unwrap()
        .is_coin());
    let level = bundle.course(CourseId::new(0, 0).unwrap()).unwrap();
    assert_eq!(level.zone(1, 0).unwrap().actors.len(), 77);
}
