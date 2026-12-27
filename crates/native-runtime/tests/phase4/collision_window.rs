use super::*;
use game_files::{
    course::Tile,
    tileset::{flag, Collision, Object, ObjectTile, Row, Tileset},
};
use native_runtime::{
    tile_collision::{GridWindow, CELL_SIZE, MAX_COURSE_CELLS},
    Aabb, Input, TileCell, TileKind,
};

const ORIGIN: (usize, usize) = (4000, 3000);

fn window() -> CollisionGrid {
    CollisionGrid::with_window(GridWindow::new(ORIGIN, (48, 32)).unwrap())
}

fn solid() -> TileCell {
    TileCell {
        flags: flag::SOLID_MASK,
        kind: TileKind::Solid,
        ..TileCell::default()
    }
}

fn cell_point(x: usize, y: usize) -> Vec3 {
    point(x as f32 * CELL_SIZE, y as f32 * CELL_SIZE)
}

#[test]
fn window_rejects_empty_dimensions() {
    assert!(GridWindow::new(ORIGIN, (0, 10)).is_none());
    assert!(GridWindow::new(ORIGIN, (10, 0)).is_none());
}

#[test]
fn window_has_a_checked_cell_budget() {
    assert!(GridWindow::new(ORIGIN, (1024, MAX_COURSE_CELLS / 1024)).is_some());
    assert!(GridWindow::new(ORIGIN, (1024, MAX_COURSE_CELLS / 1024 + 1)).is_none());
    assert!(GridWindow::new(ORIGIN, (usize::MAX, 2)).is_none());
}

#[test]
fn window_rejects_wrapping_and_unaddressable_origins() {
    assert!(GridWindow::new((usize::MAX, 0), (2, 1)).is_none());
    assert!(GridWindow::new((0, i32::MAX as usize), (1, 2)).is_none());
}

#[test]
fn focus_keeps_a_small_zone_at_its_original_origin() {
    let bounds =
        GridWindow::focused((7000, 7000), (4000, 3000), (4320, 3048), (4010, 3004)).unwrap();
    assert_eq!(bounds.origin(), ORIGIN);
    assert_eq!(bounds.dimensions(), (320, 48));
}

#[test]
fn focus_rejects_an_entrance_outside_the_extent() {
    assert!(GridWindow::focused((100, 100), (10, 10), (90, 90), (100, 30)).is_none());
    assert!(GridWindow::focused((100, 100), (10, 10), (90, 90), (80, 100)).is_none());
}

#[test]
fn focus_rejects_reversed_zone_bounds() {
    assert!(GridWindow::focused((100, 100), (80, 12), (79, 99), (82, 20)).is_none());
}

#[test]
fn focus_includes_an_entrance_on_a_zone_edge() {
    let bounds = GridWindow::focused((100, 100), (10, 10), (20, 20), (20, 20)).unwrap();
    assert_eq!(bounds.origin(), (10, 10));
    assert_eq!(bounds.dimensions(), (11, 11));
}

#[test]
fn oversized_focus_centers_on_the_entrance() {
    let bounds = GridWindow::focused((10_000, 10_000), (100, 200), (8000, 9000), ORIGIN).unwrap();
    assert_eq!(bounds.origin(), (ORIGIN.0 - 128, ORIGIN.1 - 128));
    assert_eq!(bounds.dimensions(), (256, 256));
}

#[test]
fn oversized_focus_clamps_to_the_extent_edges() {
    let near = GridWindow::focused((5000, 6000), (0, 0), (5000, 6000), (1, 2)).unwrap();
    let far = GridWindow::focused((5000, 6000), (0, 0), (5000, 6000), (4999, 5999)).unwrap();
    assert_eq!(near.origin(), (0, 0));
    assert_eq!(far.origin(), (4744, 5744));
}

#[test]
fn translated_grid_accepts_only_world_coordinate_writes() {
    let mut grid = window();
    grid.set(
        ORIGIN.0 + 3,
        ORIGIN.1 + 2,
        TileCell {
            kind: TileKind::Coin,
            ..TileCell::default()
        },
    );
    grid.set(
        3,
        2,
        TileCell {
            kind: TileKind::Question,
            ..TileCell::default()
        },
    );
    assert!(grid.contains(ORIGIN.0 + 3, ORIGIN.1 + 2));
    assert!(!grid.contains(3, 2));
    assert_eq!(grid.cell(4003, 3002).kind, TileKind::Coin);
    assert_eq!(grid.cell(3, 2).kind, TileKind::Solid);
}

#[test]
fn translated_exterior_is_solid_at_all_four_edges() {
    let grid = window();
    for (x, y) in [(3999, 3000), (4048, 3000), (4000, 2999), (4000, 3032)] {
        assert_eq!(grid.cell(x, y).kind, TileKind::Solid);
    }
    assert_eq!(grid.cell(4000, 3000).kind, TileKind::Empty);
}

#[test]
fn translated_floor_resolves_in_world_coordinates() {
    let mut grid = window();
    grid.set(4002, 3001, solid());
    let origin = cell_point(4002, 3002);
    let mut position = origin.translated(point(8.0, 4.0));
    let mut velocity = point(0.0, -5.0);
    let contact = grid.resolve(&mut position, &mut velocity, point(3.0, 3.0));
    assert!(contact.grounded);
    assert_eq!(position, origin.translated(point(8.0, 3.0)));
}

#[test]
fn translated_solid_wall_resolves_in_world_coordinates() {
    let mut grid = window();
    grid.set(4003, 3002, solid());
    let wall = cell_point(4003, 3002);
    let mut position = wall.translated(point(-5.0, 8.0));
    let mut velocity = point(6.0, 0.0);
    assert!(
        grid.resolve(&mut position, &mut velocity, point(3.0, 3.0))
            .wall_right
    );
    assert_eq!(position.x, wall.x - 3.0);
}

#[test]
fn translated_coin_overlap_reports_world_tile_indices() {
    let mut grid = window();
    grid.set(
        4004,
        3004,
        TileCell {
            kind: TileKind::Coin,
            ..TileCell::default()
        },
    );
    let min = cell_point(4004, 3004);
    let aabb = Aabb {
        min,
        max: min.translated(point(15.0, 15.0)),
    };
    assert_eq!(grid.overlaps_kind(aabb, TileKind::Coin), [(4004, 3004)]);
}

#[test]
fn authored_camera_stays_inside_the_offset_window() {
    let grid = window();
    assert_eq!(grid.clamp_camera(point(5.0, 8.0)), cell_point(4000, 3000));
    assert_eq!(
        grid.clamp_camera(point(99_999.0, 99_999.0)),
        cell_point(4048, 3032)
    );
}

#[test]
fn nonwindowed_grid_preserves_unbounded_camera_behavior() {
    let grid = CollisionGrid::new(10, 10);
    let point = point(-90.0, 230.0);
    assert_eq!(grid.clamp_camera(point), point);
}

#[test]
fn session_bridge_clears_the_requested_world_tiles_only() {
    let mut game = session(CourseUnlockGraph::default());
    let mut grid = window();
    for x in 4002..4006 {
        grid.set(x, 3003, solid());
    }
    game.set_collision_grid(grid);
    game.open_bridge(3003, 3999, 4003);
    assert_eq!(game.collision_grid().cell(4002, 3003).kind, TileKind::Solid);
    game.open_bridge(3003, 4003, 4004);
    assert_eq!(game.collision_grid().cell(4003, 3003).kind, TileKind::Empty);
    assert_eq!(game.collision_grid().cell(4004, 3003).kind, TileKind::Empty);
    assert_eq!(game.collision_grid().cell(4005, 3003).kind, TileKind::Solid);
}

#[test]
fn offset_window_restores_and_replays_identical_contact_and_camera() {
    let mut game = session(CourseUnlockGraph::default());
    let mut grid = window();
    for x in 4000..4048 {
        grid.set(x, 3000, solid());
    }
    enter(&mut game, course(0, 0), 1);
    game.set_collision_grid(grid);
    game.players[0].position = cell_point(4005, 3001).translated(point(8.0, 12.0));
    let snapshot = game.snapshot();
    let mut clone = GameSession::from_snapshot(&snapshot).unwrap();
    assert_eq!(clone.collision_grid().origin(), ORIGIN);
    assert_eq!(clone.snapshot(), snapshot);
    let input = Input {
        right: true,
        ..Input::default()
    };
    for _ in 0..20 {
        assert_eq!(game.tick(&[input]).unwrap(), clone.tick(&[input]).unwrap());
    }
    assert_eq!(game.snapshot(), clone.snapshot());
}

#[test]
fn explicit_origin_zero_windows_keep_their_camera_limit_on_restore() {
    let mut game = session(CourseUnlockGraph::default());
    game.set_collision_grid(CollisionGrid::with_window(
        GridWindow::new((0, 0), (22, 13)).unwrap(),
    ));
    let restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        restored
            .collision_grid()
            .clamp_camera(point(2000.0, 3000.0)),
        point(352.0, 208.0)
    );
}

#[test]
fn clipping_preserves_repeating_tile_and_row_phase() {
    let set = Tileset {
        collision: [1, flag::QUESTION_BLOCK, flag::DAMAGE]
            .map(|flags| Collision {
                flags,
                unk_4: [0; 4],
            })
            .to_vec(),
        objects: vec![Object {
            width: 2,
            height: 2,
            rows: vec![
                Row {
                    marker: None,
                    tiles: vec![
                        ObjectTile {
                            control: 3,
                            tile: 0,
                            unk_2: 0,
                        },
                        ObjectTile {
                            control: 3,
                            tile: 1,
                            unk_2: 0,
                        },
                    ],
                },
                Row {
                    marker: None,
                    tiles: vec![ObjectTile {
                        control: 3,
                        tile: 2,
                        unk_2: 0,
                    }],
                },
            ],
        }],
        texture: Vec::new(),
        animations: Vec::new(),
        other: Vec::new(),
    };
    let bases = [Some(set), None, None, None];
    let tile = Tile {
        unk_0: 0,
        x: 3999,
        y: 2999,
        width: u16::MAX,
        height: u16::MAX,
    };
    let bounds = GridWindow::new(ORIGIN, (3, 3)).unwrap();
    let grid = CollisionGrid::from_layer_in(&[tile], &bases, bounds);
    assert_eq!(grid.cell(4000, 3000).kind, TileKind::Damage);
    assert_eq!(grid.cell(4000, 3001).kind, TileKind::Question);
    assert_eq!(grid.cell(4001, 3001).kind, TileKind::Solid);
}

#[test]
fn seeded_edge_motion_is_finite_for_all_authored_collision_materials() {
    use native_runtime::tile_collision::Slope;
    let kinds = [
        TileKind::Empty,
        TileKind::Solid,
        TileKind::Breakable,
        TileKind::Question,
        TileKind::Coin,
        TileKind::Damage,
        TileKind::Semisolid,
        TileKind::Pipe,
        TileKind::Ice,
        TileKind::Water,
    ];
    let slopes = [
        Slope::Flat,
        Slope::RisingRight,
        Slope::RisingLeft,
        Slope::CeilingRisingRight,
        Slope::CeilingRisingLeft,
    ];
    let mut grid = window();
    for (i, kind) in kinds.into_iter().enumerate() {
        for (j, slope) in slopes.into_iter().enumerate() {
            grid.set(
                ORIGIN.0 + i + 4,
                ORIGIN.1 + j + 1,
                TileCell::for_kind(kind).on_slope(slope),
            );
        }
    }
    for i in 0..128_u32 {
        let packed = i.wrapping_mul(0x9e37_79b9);
        let start = cell_point(
            ORIGIN.0 + 3 + (packed as usize % 11),
            ORIGIN.1 + ((packed >> 8) as usize % 7),
        );
        let mut first = (
            start,
            point(
                (packed as u8 as i8) as f32 / 4.0,
                ((packed >> 24) as i8) as f32 / 4.0,
            ),
        );
        let mut second = first;
        let a = grid.resolve(&mut first.0, &mut first.1, point(7.0, 12.0));
        let b = grid.resolve(&mut second.0, &mut second.1, point(7.0, 12.0));
        assert_eq!(first, second);
        assert_eq!(a.grounded, b.grounded);
        assert!([first.0.x, first.0.y, first.1.x, first.1.y]
            .into_iter()
            .all(f32::is_finite));
    }
}

#[test]
fn repeated_restore_keeps_far_hazards_pipes_and_slope_tiles_exact() {
    use native_runtime::tile_collision::Slope;
    let mut grid = window();
    let (x, y) = ORIGIN;
    for (offset, tile) in [
        TileCell::for_kind(TileKind::Solid).on_slope(Slope::RisingRight),
        TileCell::for_kind(TileKind::Pipe),
        TileCell::for_kind(TileKind::Damage),
        TileCell::for_kind(TileKind::Ice),
        TileCell::for_kind(TileKind::Water),
    ]
    .into_iter()
    .enumerate()
    {
        grid.set(x + offset, y, tile);
    }
    let mut game = session(CourseUnlockGraph::default());
    enter(&mut game, course(0, 0), 4);
    game.set_collision_grid(grid);
    let baseline = game.snapshot();
    for _ in 0..48 {
        game = GameSession::from_snapshot(&game.snapshot()).unwrap();
        assert!(baseline == game.snapshot());
    }
}
