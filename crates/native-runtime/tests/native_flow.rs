use game_files::{
    course::{Area, Course, Entrance, Object, Settings, StageFile},
    save,
};
use native_runtime::{
    Aabb, CourseId, CourseUnlockGraph, ProfileId, ProgressEvent, SaveSession, SlotKind,
    StageRuntime, ToadHouseVisit, UnlockEdge, Vec3,
};
use std::collections::BTreeMap;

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
    let mut bytes = vec![0; save::SIZE];
    bytes[..5].copy_from_slice(b"SMNE\x0e");
    seal(&mut bytes[4..HEADER]);
    for slot in bytes[HEADER..].chunks_exact_mut(SLOT) {
        slot[0] = 14;
        seal(slot);
    }
    bytes
}

fn stage_file() -> StageFile {
    StageFile {
        number: 1,
        course: Course {
            tilesets: [[0; 0x20]; 4],
            settings: Settings {
                unk_0: [0; 16],
                start_entrance: 1,
                unk_11: [0; 3],
            },
            scroll_limits: vec![],
            block3: vec![],
            backgrounds_a: vec![],
            backgrounds_b: vec![],
            entrances: vec![
                Entrance {
                    x: 1,
                    y: 2,
                    unk_4: [0; 4],
                    id: 1,
                    dest_file: 0,
                    dest_entrance: 0xff,
                    kind: 0,
                    unk_c: 0,
                    area: 1,
                    unk_e: 0,
                    unk_f: 0,
                    flags: 0,
                    unk_12: [0; 2],
                },
                Entrance {
                    x: 0,
                    y: 0,
                    unk_4: [0; 4],
                    id: 2,
                    dest_file: 2,
                    dest_entrance: 0xff,
                    kind: 0,
                    unk_c: 0,
                    area: 2,
                    unk_e: 0,
                    unk_f: 0,
                    flags: 0,
                    unk_12: [0; 2],
                },
            ],
            objects: vec![Object {
                kind: 7,
                x: 2,
                y: 3,
                unk_6: [0; 6],
                area: 1,
                unk_d: [0; 3],
            }],
            object_kinds: vec![],
            areas: vec![Area {
                x: 0,
                y: 0,
                width: 128,
                height: 96,
                color_obj: 0,
                unk_a: 0,
                id: 1,
                unk_d: 0,
                zoom_type: 0,
                zoom_id: 0,
                zoom_change: 0,
                mask_no: 0,
                background_a: 0,
                background_b: 0,
                direction: 0,
                unk_15: 0,
                bgm: 0,
                bgm_mode: 0,
            }],
            block10: vec![],
            scroll_areas: vec![],
            runs: vec![],
            nodes: vec![],
        },
        layers: [None, None, None],
    }
}

#[test]
fn native_save_progression_and_course_runtime_flow() {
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
    let mut progress = session.progress(SlotKind::Regular, 0, graph).unwrap();
    assert!(!progress.can_enter(CourseId {
        world: 1,
        course: 0,
    }));
    progress
        .complete(ProgressEvent {
            course: CourseId {
                world: 0,
                course: 0,
            },
            player: 1,
            normal_exit: false,
            secret_exit: true,
            star_coins: 0b101,
            award_lives: 1,
            award_score: 5000,
        })
        .unwrap();
    let mut house = ToadHouseVisit::default();
    house.open().unwrap();
    house.claim(&mut progress, 3).unwrap();
    assert!(progress.can_enter(CourseId {
        world: 1,
        course: 0,
    }));
    session
        .commit_progress(SlotKind::Regular, 0, progress)
        .unwrap();
    session.quick_save(0).unwrap();
    let session = SaveSession::parse(&session.to_bytes()).unwrap();
    assert_eq!(session.slot(SlotKind::Quick, 0).lives[1], 1);
    assert_eq!(session.slot(SlotKind::Quick, 0).stock[3], 1);
    assert_eq!(session.slot(SlotKind::Quick, 0).score, 5000);

    let mut profiles = BTreeMap::new();
    profiles.insert(7, ProfileId(0x123));
    let mut stage = StageRuntime::boot(stage_file(), profiles).unwrap();
    assert_eq!(stage.current_area(), 1);
    assert_eq!(stage.actors.len(), 1);
    assert_eq!(stage.tick().phases.len(), 2);
    assert_eq!(
        stage
            .actors
            .contacts(Aabb::around(
                Vec3 {
                    x: 32.0,
                    y: 48.0,
                    z: 0.0
                },
                Vec3 {
                    x: 16.0,
                    y: 16.0,
                    z: 16.0
                },
            ))
            .len(),
        1
    );
    assert!(matches!(
        stage.enter(2).unwrap(),
        native_runtime::EntranceResult::LoadFile {
            file_number: 2,
            entrance: None
        }
    ));
    let mut next_file = stage_file();
    next_file.number = 2;
    assert!(matches!(
        stage.load_destination_file(next_file, None).unwrap(),
        native_runtime::EntranceResult::SpawnHere {
            entrance: 1,
            area: 1,
            ..
        }
    ));
    assert_eq!(stage.file_number, 2);
}
