use game_files::course::{Area, Course, Entrance, Object, Settings, StageFile};
use native_audio::{stream::ChannelConfig, BrstmStreamPlayer, PcmVoice};
use native_engine::{Command, CourseSpec, EngineFrame, NativeEngine};
use native_runtime::{
    Aabb, AudioCue, CollisionGrid, CourseId, CourseUnlockGraph, Environment, Input, ProfileId,
    TileCell, TileKind, Vec3,
};
use native_ui::screens::{MenuAction, Screen};
use std::collections::BTreeMap;

pub fn valid_save() -> Vec<u8> {
    fn seal(data: &mut [u8]) {
        let end = data.len() - 4;
        let mut crc = u32::MAX;
        for &byte in &data[..end] {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb8_8320 } else { 0 };
            }
        }
        data[end..].copy_from_slice(&(!crc).to_be_bytes());
    }
    const HEADER: usize = 0x6a0;
    const SLOT: usize = 0x980;
    let mut data = vec![0; game_files::save::SIZE];
    data[..5].copy_from_slice(b"SMNE\x0e");
    seal(&mut data[4..HEADER]);
    for slot in data[HEADER..].as_chunks_mut::<SLOT>().0 {
        slot[0] = 14;
        seal(slot);
    }
    data
}

pub fn course(world: u8, stage: u8) -> CourseId {
    CourseId::new(world, stage).unwrap()
}

pub fn point(x: f32, y: f32) -> Vec3 {
    Vec3 { x, y, z: 0.0 }
}

pub fn region(left: f32, right: f32) -> Aabb {
    Aabb {
        min: point(left, -16.0),
        max: point(right, 160.0),
    }
}

pub fn spec(normal_goal: Aabb) -> CourseSpec {
    let stage = StageFile {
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
            entrances: vec![Entrance {
                x: 2,
                y: 2,
                unk_4: [0; 4],
                id: 1,
                dest_file: 0,
                dest_entrance: u8::MAX,
                kind: 0,
                unk_c: 0,
                area: 1,
                unk_e: 0,
                unk_f: 0,
                flags: 0,
                unk_12: [0; 2],
            }],
            objects: vec![Object {
                kind: 7,
                x: 2,
                y: 4,
                unk_6: [0; 6],
                area: 1,
                unk_d: [0; 3],
            }],
            object_kinds: vec![],
            areas: vec![Area {
                x: 0,
                y: 0,
                width: 512,
                height: 256,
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
    };
    let mut grid = CollisionGrid::new(32, 16);
    for x in 0..32 {
        grid.set(
            x,
            0,
            TileCell {
                flags: game_files::tileset::flag::SOLID_MASK,
                kind: TileKind::Solid,
                ..TileCell::default()
            },
        );
    }
    CourseSpec {
        stage,
        grid,
        profiles: BTreeMap::from([(7, ProfileId(19))]),
        spawn: point(34.0, 28.0),
        normal_goal,
        secret_goal: None,
        star_coins: [None; 3],
        environment: Environment::default(),
        time_limit: 300,
    }
}

pub fn engine() -> NativeEngine {
    native_engine::NativeEngine::boot(&valid_save(), CourseUnlockGraph::default(), None).unwrap()
}

pub fn configured() -> NativeEngine {
    let mut engine = engine();
    let mut stage = spec(region(92.0, 112.0));
    stage.star_coins[1] = Some(region(44.0, 61.0));
    engine.register_course(course(0, 0), stage).unwrap();
    engine.set_sound(AudioCue::Jump, effect(230, 2200));
    engine.set_sound(AudioCue::Coin, effect(570, 900));
    engine.set_sound(AudioCue::Goal, effect(-375, 1600));
    engine
}

pub fn effect(amplitude: i16, len: usize) -> PcmVoice {
    PcmVoice::new(vec![amplitude; len], 48_000, false, 6, 64)
}

pub fn frame(engine: &mut NativeEngine) -> EngineFrame {
    engine.tick(None, &[]).unwrap()
}

pub fn menu(engine: &mut NativeEngine, action: MenuAction) -> EngineFrame {
    engine.tick(Some(Command::Menu(action)), &[]).unwrap()
}

pub fn select(engine: &mut NativeEngine, id: CourseId) {
    let output = engine.tick(Some(Command::SelectCourse(id)), &[]).unwrap();
    assert_eq!(output.screen, Screen::WorldMap);
}

pub fn map(engine: &mut NativeEngine, players: u8) {
    assert_eq!(menu(engine, MenuAction::Confirm).screen, Screen::SaveSelect);
    assert_eq!(
        menu(engine, MenuAction::Confirm).screen,
        Screen::PlayerCount
    );
    for _ in 1..players {
        menu(engine, MenuAction::Next);
    }
    assert_eq!(menu(engine, MenuAction::Confirm).screen, Screen::ModeSelect);
    assert_eq!(menu(engine, MenuAction::Confirm).screen, Screen::WorldMap);
}

pub fn right(engine: &mut NativeEngine) -> EngineFrame {
    engine
        .tick(
            None,
            &[Input {
                right: true,
                ..Input::default()
            }],
        )
        .unwrap()
}

pub fn stream(pattern: u8) -> BrstmStreamPlayer {
    // Generated ADPCM test data. One channel, two blocks, with a loop.
    let mut bytes = vec![0; 0x100];
    bytes[..8].copy_from_slice(b"RSTM\xfe\xff\x01\x00");
    bytes[0x40..0x44].copy_from_slice(b"HEAD");
    bytes[0xc0..0xc4].copy_from_slice(b"DATA");
    for (at, word) in [
        (8, 0x100u32),
        (16, 0x40),
        (20, 0x80),
        (32, 0xc0),
        (36, 0x40),
        (0x44, 0x80),
        (0x48, 0x0100_0000),
        (0x4c, 24),
        (0x50, 0x0100_0000),
        (0x54, 68),
        (0x58, 0x0100_0000),
        (0x5c, 92),
        (0x68, 3),
        (0x6c, 28),
        (0x70, 0xd0),
        (0x74, 2),
        (0x78, 8),
        (0x7c, 14),
        (0x80, 8),
        (0x84, 14),
        (0x88, 8),
        (0x90, 0x0101_0000),
        (0x94, 80),
        (0xc4, 0x40),
    ] {
        bytes[at..at + 4].copy_from_slice(&word.to_be_bytes());
    }
    bytes[0x60..0x66].copy_from_slice(&[2, 1, 1, 0, 0xbb, 0x80]);
    bytes[0x8c..0x8e].copy_from_slice(&[1, 1]);
    bytes[0x98..0x9a].copy_from_slice(&[127, 64]);
    bytes[0xa0] = 1;
    bytes[0xa4] = 1;
    for (start, nibble) in [(0xd0, pattern), (0xd8, pattern.rotate_left(4))] {
        bytes[start] = 6;
        bytes[start + 1..start + 8].fill(nibble);
    }
    let parsed = game_files::brstm::parse(&bytes).unwrap();
    BrstmStreamPlayer::from_brstm(
        &parsed,
        0,
        &[ChannelConfig {
            coefficients: [0; 16],
            history_1: 0,
            history_2: 0,
            loop_predictor_scale: 6,
            loop_history_1: 0,
            loop_history_2: 0,
        }],
    )
    .unwrap()
}
