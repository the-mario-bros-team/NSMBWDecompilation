use super::*;
use crate::course::{Course, StageFile, BLOCKS};
use crate::tileset::{Collision, Row};

fn bounds(x: u16, y: u16, w: u16, h: u16) -> Area {
    Area {
        x,
        y,
        width: w,
        height: h,
        id: 7,
        ..Area::read(&[0; 24])
    }
}
fn grid() -> NormalizedZoneGrid {
    NormalizedZoneGrid::new(1, bounds(32, 48, 64, 32)).unwrap()
}
fn tile(x: u16, y: u16, w: u16, h: u16) -> Tile {
    Tile {
        x,
        y,
        width: w,
        height: h,
        unk_0: 0,
    }
}
fn row(ids: &[u8]) -> Row {
    Row {
        marker: None,
        tiles: ids
            .iter()
            .map(|&tile| ObjectTile {
                tile,
                control: 0,
                unk_2: 0,
            })
            .collect(),
    }
}
fn set() -> Tileset {
    Tileset {
        objects: vec![tileset::Object {
            width: 4,
            height: 1,
            rows: vec![row(&[1, 2, 3, 4])],
        }],
        collision: [0, 1, 2, 0x8000, 0x10001]
            .map(|flags| Collision {
                flags,
                unk_4: [0; 4],
            })
            .to_vec(),
        animations: vec![],
        texture: vec![],
        other: vec![],
    }
}
fn draw(layer: &[Tile], s: &Tileset) -> Result<NormalizedZoneGrid, Error> {
    grid().populate(layer, [Some(s), None, None, None], &[], &[], |_| None)
}
fn ids(g: &NormalizedZoneGrid) -> Vec<u16> {
    g.occupied().map(|(_, c)| c.id).collect()
}
fn course_bytes() -> Vec<u8> {
    let mut b = vec![0; BLOCKS * 8];
    for (j, n) in [(0, 128), (1, 20), (9, 24u32)] {
        let at = b.len();
        b[j * 8..j * 8 + 4].copy_from_slice(&(at as u32).to_be_bytes());
        b[j * 8 + 4..j * 8 + 8].copy_from_slice(&n.to_be_bytes());
        b.resize(at + n as usize, 0);
    }
    b
}
fn file(number: u8) -> StageFile {
    let mut course = Course::parse(&course_bytes()).unwrap();
    course.areas[0] = bounds(32, 48, 64, 32);
    course.settings.start_entrance = 9;
    course.entrances.push(Entrance {
        id: 9,
        x: 24,
        y: 97,
        kind: 3,
        area: 7,
        dest_entrance: 255,
        ..Entrance::read(&[0; 20])
    });
    StageFile {
        course,
        number,
        layers: [None, None, None],
    }
}

#[test]
fn nonzero_origin() {
    assert_eq!(grid().local(48, 64), [16, 16]);
}
#[test]
fn signed_outlying_positions() {
    assert_eq!(grid().local(0, 0), [-32, -48]);
}
#[test]
fn unaligned_edges_round_outward() {
    let g = NormalizedZoneGrid::new(1, bounds(31, 33, 2, 16)).unwrap();
    assert_eq!((g.origin, g.width, g.height), ([16, 32], 2, 2));
}
#[test]
fn large_origin_uses_wide_addition() {
    let g = NormalizedZoneGrid::new(1, bounds(65535, 65535, 33, 33)).unwrap();
    assert_eq!(g.local(65535, 65535), [15, 15]);
    assert_eq!(g.width, 3);
}
#[test]
fn zero_extent_is_invalid() {
    for (w, h) in [(0, 1), (1, 0), (0, 0)] {
        assert!(NormalizedZoneGrid::new(1, bounds(1, 1, w, h)).is_err());
    }
}
#[test]
fn grid_cap_is_inclusive() {
    assert!(NormalizedZoneGrid::new(1, bounds(0, 0, 4096, 2048)).is_ok());
    assert!(NormalizedZoneGrid::new(1, bounds(0, 0, 4097, 2048)).is_err());
    assert!(NormalizedZoneGrid::new(1, bounds(0, 0, u16::MAX, u16::MAX)).is_err());
}
#[test]
fn out_of_range_cell_is_empty() {
    let g = grid();
    for (x, y) in [(4, 0), (0, 2), (usize::MAX, usize::MAX)] {
        assert!(g.cell(x, y).is_none());
    }
}
#[test]
fn clipped_left_preserves_source_phase() {
    assert_eq!(ids(&draw(&[tile(0, 3, 4, 1)], &set()).unwrap()), [3, 4]);
}
#[test]
fn negative_bgdat_offsets() {
    let g = draw(&[tile(u16::MAX, 3, 4, 1)], &set()).unwrap();
    assert_eq!(ids(&g), [4]);
    assert_eq!(g.cell(0, 0).unwrap().id, 4);
}
#[test]
fn oversized_placement_clips_to_bottom_right() {
    let g = draw(&[tile(5, 4, 65535, 65535)], &set()).unwrap();
    assert_eq!(g.occupied().next().unwrap().0, [48, 16]);
    assert_eq!(ids(&g), [1]);
}
#[test]
fn offscreen_objects_do_not_require_assets() {
    let mut t = tile(6, 3, 1, 1);
    t.unk_0 = u16::MAX;
    assert_eq!(draw(&[t], &set()).unwrap(), grid());
}
#[test]
fn missing_visible_object_is_rejected() {
    let mut t = tile(2, 3, 1, 1);
    for id in [1, 0x1000, 0xffff] {
        t.unk_0 = id;
        assert!(draw(&[t], &set()).is_err());
    }
}
#[test]
fn missing_behavior_is_rejected() {
    let mut s = set();
    s.collision.truncate(4);
    assert!(draw(&[tile(2, 3, 4, 1)], &s).is_err());
}
#[test]
fn cross_slot_behavior() {
    let mut s = set();
    s.objects[0].rows[0].tiles[0].unk_2 = 2;
    let other = set();
    let g = grid()
        .populate(
            &[tile(2, 3, 1, 1)],
            [Some(&s), None, Some(&other), None],
            &[],
            &[],
            |_| None,
        )
        .unwrap();
    assert_eq!(ids(&g), [513]);
}
#[test]
fn repeated_middle_preserves_caps() {
    let rep = Some((1, 2));
    let v: Vec<_> = (0..7).map(|p| index(4, rep, p, 7)).collect();
    assert_eq!(v, [0, 1, 2, 1, 2, 1, 3]);
}
#[test]
fn repeat_row_retains_end_after_clipping() {
    let mut s = set();
    let mut r = row(&[2]);
    r.tiles[0].control = 2;
    s.objects[0].rows = vec![row(&[1]), r, row(&[3])];
    assert_eq!(ids(&draw(&[tile(2, 0, 1, 5)], &s).unwrap()), [2, 3]);
}
#[test]
fn final_summary_counts_flags_once() {
    let g = draw(&[tile(2, 3, 4, 1), tile(2, 3, 4, 1)], &set()).unwrap();
    assert_eq!(
        g.summary,
        ZoneSummary {
            solids: 3,
            coin_tiles: 1,
            pipes: 1,
            platforms: 1,
            ..Default::default()
        }
    );
}
#[test]
fn empty_tiles_preserve_previous_cells() {
    let mut s = set();
    s.objects[0].rows[0].tiles[0].tile = 0;
    assert_eq!(
        ids(&draw(&[tile(2, 3, 4, 1), tile(3, 3, 1, 1)], &s).unwrap()),
        [2, 3, 4]
    );
}
#[test]
fn slope_directions_have_opposite_diagonals() {
    let mut s = set();
    for (marker, xy) in [(0x90, [0, 16]), (0x91, [0, 0])] {
        let mut r = row(&[1]);
        r.marker = Some(marker);
        s.objects[0].rows = vec![r];
        let g = draw(&[tile(2, 3, 2, 2)], &s).unwrap();
        assert_eq!(g.cell(0, xy[1] / 16).unwrap().id, 1);
        assert_eq!(g.summary.slope_objects, 1);
    }
}
#[test]
fn backing_tiles_stay_on_the_solid_side_of_each_slope() {
    for (marker, expected) in [
        (0x90, [0, 1, 1, 2]),
        (0x91, [1, 0, 2, 1]),
        (0x92, [1, 2, 0, 1]),
        (0x93, [2, 1, 1, 0]),
    ] {
        let mut s = set();
        let mut face = row(&[1]);
        face.marker = Some(marker);
        let mut back = row(&[2]);
        back.marker = Some(0x84);
        s.objects[0].rows = vec![face, back];
        let g = draw(&[tile(2, 3, 2, 2)], &s).unwrap();
        let actual: [u16; 4] = std::array::from_fn(|n| g.cell(n % 2, n / 2).map_or(0, |c| c.id));
        assert_eq!(actual, expected);
    }
}
#[test]
fn work_limit_bounds_overdraw() {
    assert!(draw(&vec![tile(2, 3, 4, 2); 65536], &set()).is_err());
}
#[test]
fn sparse_files_and_start_entrance() {
    let mut a = file(1);
    a.course.entrances[0].dest_file = 4;
    let stage = Stage {
        files: vec![a, file(4)],
        other: vec![],
    };
    let g = stage.normalized_zone(1, 7, [None; 4]).unwrap();
    assert_eq!(g.entrances[0].target, Some((4, 7, 9)));
    assert_eq!(g.entrances[0].position, [-8, 49]);
    assert_eq!(g.entrances[0].source.kind, 3);
    assert_eq!(
        stage.normalized_zone(4, 7, [None; 4]).unwrap().entrances[0].target,
        Some((4, 7, 9))
    );
}
#[test]
fn unresolved_pipe_exit_is_preserved() {
    let mut f = file(1);
    f.course.entrances[0].dest_file = 3;
    let stage = Stage {
        files: vec![f],
        other: vec![],
    };
    let g = stage.normalized_zone(1, 7, [None; 4]).unwrap();
    assert_eq!(g.entrances[0].target, None);
    assert_eq!(g.entrances[0].source.dest_file, 3);
}
#[test]
fn unknown_file_or_zone_fails() {
    let stage = Stage {
        files: vec![file(2)],
        other: vec![],
    };
    for (n, z) in [(1, 7), (2, 0)] {
        assert!(stage.normalized_zone(n, z, [None; 4]).is_err());
    }
}
#[test]
fn zone_filters_spawns_by_id_in_source_order() {
    let mut a = file(1);
    for (area, kind) in [(7, 113), (0, 147), (7, 147), (7, 32)] {
        a.course.objects.push(Object {
            kind,
            area,
            x: 48,
            y: 48,
            ..Object::read(&[0; 16])
        });
    }
    let g = Stage {
        files: vec![a],
        other: vec![],
    }
    .normalized_zone(1, 7, [None; 4])
    .unwrap();
    assert_eq!(g.spawns.len(), 3);
    assert_eq!(g.spawns[0].position, [16, 0]);
    assert!(g.spawns[2].is_star_coin());
    assert_eq!((g.summary.flagpoles, g.summary.coin_spawns), (1, 1));
}
#[test]
fn decorative_layers_do_not_block() {
    let mut f = file(1);
    for n in [0, 2] {
        f.layers[n] = Some(vec![tile(2, 3, 4, 2)]);
    }
    assert_eq!(
        Stage {
            files: vec![f],
            other: vec![]
        }
        .normalized_zone(1, 7, [None; 4])
        .unwrap()
        .occupied()
        .count(),
        0
    );
}
#[test]
fn all_truncated_course_prefixes_fail() {
    let b = course_bytes();
    for n in 0..b.len() {
        assert!(Course::parse(&b[..n]).is_err());
    }
}
#[test]
fn header_overlap_fails() {
    let mut b = course_bytes();
    b[..4].fill(0);
    assert!(Course::parse(&b).is_err());
}
#[test]
fn overflowing_block_offsets_fail() {
    for j in 0..BLOCKS {
        let mut b = course_bytes();
        b[j * 8..j * 8 + 8].fill(255);
        assert!(Course::parse(&b).is_err());
    }
}
#[test]
fn malformed_u8_roots_fail() {
    for n in 0..32 {
        let mut b = [0; 32];
        b[..4].copy_from_slice(b"U\xaa8-");
        b[4..8].fill(255);
        assert!(Stage::parse(b[..n].to_vec()).is_err());
    }
}
#[test]
fn truncated_bgdat_fails() {
    for n in 0..10 {
        let mut b = vec![0; n];
        b.extend([0xff; 2]);
        assert_eq!(super::super::parse_tiles(&b).is_ok(), n == 0);
    }
}
#[test]
fn every_retail_zone() {
    let Some(root) = crate::retail_files() else {
        return;
    };
    let mut loader = crate::scene::Loader::default();
    let mut totals = [0usize; 11];
    for entry in std::fs::read_dir(root.join("Stage")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        let Some(stem) = name.strip_suffix(".arc") else {
            continue;
        };
        let (w, l) = stem.split_once('-').unwrap();
        let scene = loader
            .load(w.parse().unwrap(), l.parse().unwrap(), |path| {
                std::fs::read(root.join(path)).map_err(|e| Error(e.to_string()))
            })
            .unwrap();
        totals[0] += 1;
        for a in &scene.areas {
            totals[1] += 1;
            for z in &a.zones {
                let g = scene.normalized_zone(a.number, z.bounds.id).unwrap();
                let s = g.summary;
                for (n, value) in [
                    1,
                    g.width * g.height,
                    g.occupied().count(),
                    s.solids,
                    s.pipes,
                    s.platforms,
                    s.coin_tiles,
                    s.flagpoles,
                    s.entrances,
                ]
                .into_iter()
                .enumerate()
                {
                    totals[n + 2] += value;
                }
            }
        }
    }
    assert_eq!(
        totals,
        [147, 261, 375, 1073460, 312215, 257597, 9348, 7059, 5230, 77, 825]
    );
}
