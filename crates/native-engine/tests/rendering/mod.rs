use super::support::*;
use native_engine::{
    rasterizer::{Framebuffer, Resolution, TileVisual},
    EngineFrame, SAMPLES_PER_TICK,
};
use native_runtime::{
    render_list::Marker, ActorId, EffectCue, HudOverlay, Quad, RenderFrame, Spotlight, Sprite,
    Viewport,
};
use native_ui::{
    layout_tree::{Point, Rect, UiQuad, UiText},
    screens::Screen,
    UiFrame,
};

fn scene() -> EngineFrame {
    EngineFrame {
        tick: 1,
        screen: Screen::Stage,
        world: Some(RenderFrame {
            tick: 1,
            camera: point(0.0, 0.0),
            viewport: Viewport {
                x: 0.0,
                y: 0.0,
                width: 640.0,
                height: 360.0,
            },
            tiles: Vec::new(),
            sprites: Vec::new(),
            hud: HudOverlay {
                timer: 300,
                score: 0,
                lives: 4,
                coins: 0,
            },
            effects: Vec::new(),
        }),
        ui: UiFrame::default(),
        spotlights: Vec::new(),
        scenery: None,
        pcm: [[0, 0]; SAMPLES_PER_TICK],
        audio_stems: None,
        cues: Vec::new(),
        committed_save: None,
    }
}

fn render(frame: &EngineFrame) -> Framebuffer {
    let mut pixels = Framebuffer::new(Resolution::R640x360);
    pixels.render(frame);
    pixels
}

fn tile(visual: TileVisual) -> Quad {
    Quad {
        position: point(-10.0, -10.0),
        size: point(20.0, 20.0),
        material: visual as u32,
    }
}

fn sprite(id: u64, marker: Marker, x: f32, layer: i16) -> Sprite {
    Sprite {
        actor: ActorId(id),
        position: point(x, 0.0),
        resource: marker as u32,
        layer,
    }
}

fn ui_quad(colors: [[u8; 4]; 4]) -> UiQuad {
    UiQuad {
        pane: "panel".into(),
        points: [
            Point { x: 30.0, y: 20.0 },
            Point { x: 70.0, y: 20.0 },
            Point { x: 30.0, y: 60.0 },
            Point { x: 70.0, y: 60.0 },
        ],
        colors,
        material: None,
        alpha: 255,
        clip: None,
    }
}

fn ui_text(text: &str) -> UiText {
    UiText {
        pane: "glyphs".into(),
        text: text.into(),
        bounds: Rect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 50.0,
        },
        colors: [[255; 4]; 2],
        font: 0,
        font_size: [18.0, 24.0],
        alignment: 0,
        alpha: 255,
        clip: None,
    }
}

#[test]
fn repeated_rendering_reuses_stable_sprite_light_and_pixel_buffers() {
    let mut frame = scene();
    for i in 0..70 {
        frame
            .world
            .as_mut()
            .unwrap()
            .sprites
            .push(sprite(i, Marker::Item, i as f32, 1));
    }
    frame.spotlights.push(Spotlight {
        center: point(0.0, 0.0),
        radius: 55.0,
    });
    let mut pixels = render(&frame);
    let original = pixels.rgba().as_ptr();
    let capacity = pixels.scene_capacity();
    assert!(capacity.0 >= 70 && capacity.1 >= 1);
    for _ in 0..5 {
        pixels.render(&frame);
        assert_eq!(pixels.scene_capacity(), capacity);
        assert_eq!(pixels.rgba().as_ptr(), original);
    }
}

#[test]
fn target_resolutions_produce_tightly_packed_opaque_rgba8() {
    for (mode, expected) in [
        (Resolution::R640x360, (640, 360)),
        (Resolution::R854x480, (854, 480)),
        (Resolution::R1280x720, (1280, 720)),
    ] {
        let mut output = Framebuffer::new(mode);
        output.render(&scene());
        assert_eq!(output.dimensions(), expected);
        assert_eq!(output.rgba().len(), (expected.0 * expected.1 * 4) as usize);
        assert_eq!(
            output.pixel(expected.0 - 1, expected.1 - 1).unwrap()[3],
            255
        );
        assert_eq!(output.pixel(expected.0, 0), None);
    }
}

#[test]
fn repeated_draws_are_deterministic_and_replace_old_pixels() {
    let mut scene = scene();
    let empty = render(&scene);
    scene
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::Question));
    let mut reused = render(&scene);
    assert_eq!(reused, render(&scene));
    assert_ne!(reused.pixel_digest(), empty.pixel_digest());
    scene.world.as_mut().unwrap().tiles.clear();
    reused.render(&scene);
    assert_eq!(reused, empty);
}

#[test]
fn world_projection_moves_tiles_with_the_camera() {
    let mut scene = scene();
    let world = scene.world.as_mut().unwrap();
    world.tiles.push(tile(TileVisual::Solid));
    world.camera.x = 40.0;
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(280, 180), Some([60, 109, 83, 255]));
    assert_ne!(pixels.pixel(320, 180), pixels.pixel(280, 180));
}

#[test]
fn right_rising_floor_slope_fills_below_its_diagonal() {
    let mut scene = scene();
    let background = render(&scene);
    scene
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::SlopeRight));
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(312, 172), background.pixel(312, 172));
    assert_eq!(pixels.pixel(327, 185), Some([69, 129, 98, 255]));
}

#[test]
fn left_rising_ceiling_slope_fills_above_its_diagonal() {
    let mut scene = scene();
    let background = render(&scene);
    scene
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::CeilingLeft));
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(327, 172), Some([106, 177, 126, 255]));
    assert_eq!(pixels.pixel(312, 185), background.pixel(312, 185));
}

#[test]
fn question_and_breakable_blocks_have_distinct_pixels() {
    let mut scene = scene();
    let mut other = tile(TileVisual::Breakable);
    other.position.x = 12.0;
    scene
        .world
        .as_mut()
        .unwrap()
        .tiles
        .extend([tile(TileVisual::Question), other]);
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(320, 180), Some([202, 142, 47, 255]));
    assert_eq!(pixels.pixel(340, 180), Some([155, 81, 55, 255]));
}

#[test]
fn sprite_kinds_have_distinct_marker_colors() {
    let mut scene = scene();
    let kinds = [
        Marker::Player,
        Marker::Enemy,
        Marker::Item,
        Marker::Companion,
        Marker::Boss,
        Marker::Particle,
    ];
    let world = scene.world.as_mut().unwrap();
    for (i, kind) in kinds.into_iter().enumerate() {
        world
            .sprites
            .push(sprite(i as u64, kind, i as f32 * 40.0, 0));
    }
    let pixels = render(&scene);
    let colors: std::collections::BTreeSet<_> = (0..kinds.len() as u32)
        .map(|i| pixels.pixel(320 + i * 40, 180).unwrap())
        .collect();
    assert_eq!(colors.len(), kinds.len());
}

#[test]
fn sprite_layer_and_actor_id_determine_order_independent_of_input_order() {
    let mut scene = scene();
    let world = scene.world.as_mut().unwrap();
    world.sprites.push(sprite(0, Marker::Player, 0.0, 2));
    world.sprites.push(sprite(6, Marker::Boss, 0.0, 1));
    let expected = render(&scene);
    scene.world.as_mut().unwrap().sprites.reverse();
    assert_eq!(expected, render(&scene));
    scene.world.as_mut().unwrap().sprites[0].layer = 2;
    assert_ne!(expected.pixel(320, 181), render(&scene).pixel(320, 181));
}

#[test]
fn foreground_placement_is_drawn_over_sprites() {
    let mut scene = scene();
    scene
        .world
        .as_mut()
        .unwrap()
        .sprites
        .push(sprite(0, Marker::Player, 0.0, 2));
    let player = render(&scene);
    scene
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::Foreground));
    assert_ne!(player.pixel(320, 180), render(&scene).pixel(320, 180));
}

#[test]
fn effects_draw_deterministic_fixed_tick_particles() {
    let mut scene = scene();
    let initial = render(&scene);
    scene.world.as_mut().unwrap().effects.push(EffectCue::Goal);
    let sparks = render(&scene);
    assert_ne!(sparks.pixel_digest(), initial.pixel_digest());
    scene.world.as_mut().unwrap().tick += 1;
    assert_ne!(sparks.pixel_digest(), render(&scene).pixel_digest());
}

#[test]
fn spotlights_dim_world_pixels_without_dimming_the_ui_layer() {
    let mut scene = scene();
    scene.ui.quads.push(ui_quad([[255, 10, 20, 255]; 4]));
    let initial = render(&scene);
    scene.spotlights.push(Spotlight {
        center: point(0.0, 0.0),
        radius: 20.0,
    });
    let dimmed = render(&scene);
    assert_eq!(dimmed.pixel(320, 180), initial.pixel(320, 180));
    assert_ne!(dimmed.pixel(300, 60), initial.pixel(300, 60));
    assert_eq!(dimmed.pixel(40, 25), Some([255, 10, 20, 255]));
}

#[test]
fn ui_quad_obeys_scissor_without_affecting_other_pixels() {
    let mut scene = scene();
    let initial = render(&scene);
    let mut quad = ui_quad([[240, 50, 12, 255]; 4]);
    quad.clip = Some(Rect {
        x: 45.0,
        y: 0.0,
        width: 8.0,
        height: 480.0,
    });
    scene.ui.quads.push(quad);
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(49, 25), Some([240, 50, 12, 255]));
    assert_eq!(pixels.pixel(41, 25), initial.pixel(41, 25));
}

#[test]
fn ui_quad_interpolates_corner_color_and_applies_opacity_once() {
    let mut scene = scene();
    let background = render(&scene);
    let mut quad = ui_quad([
        [255, 0, 0, 255],
        [0, 0, 255, 255],
        [255, 0, 0, 255],
        [0, 0, 255, 255],
    ]);
    quad.alpha = 128;
    scene.ui.quads.push(quad);
    let pixels = render(&scene);
    let left = pixels.pixel(32, 25).unwrap();
    let right = pixels.pixel(67, 25).unwrap();
    assert!(left[0] > right[0] && left[2] < right[2]);
    let mid = pixels.pixel(50, 30).unwrap();
    assert!(mid[0] > background.pixel(50, 30).unwrap()[0] && mid[0] < 128);
}

#[test]
fn text_digits_and_filled_star_change_the_pixel_digest() {
    let mut scene = scene();
    scene.ui.texts.push(ui_text("TIME 299 ☆"));
    let first = render(&scene);
    scene.ui.texts[0].text = "TIME 298 ☆".into();
    assert_ne!(first.pixel_digest(), render(&scene).pixel_digest());
    scene.ui.texts[0].text = "TIME 299 ★".into();
    assert_ne!(first.pixel_digest(), render(&scene).pixel_digest());
}

#[test]
fn glyph_clipping_rejects_outside_pixels() {
    let mut scene = scene();
    let initial = render(&scene);
    let mut text = ui_text("A");
    text.clip = Some(Rect {
        x: 10.0,
        y: 10.0,
        width: 6.0,
        height: 24.0,
    });
    scene.ui.texts.push(text);
    let pixels = render(&scene);
    assert_eq!(pixels.pixel(14, 9), Some([255; 4]));
    assert_eq!(pixels.pixel(18, 9), initial.pixel(18, 9));
}

#[test]
fn non_finite_geometry_is_ignored_safely() {
    let mut scene = scene();
    let initial = render(&scene);
    let mut quad = ui_quad([[255; 4]; 4]);
    quad.points[0].x = f32::NAN;
    scene.ui.quads.push(quad);
    let mut tile = tile(TileVisual::Solid);
    tile.position.x = f32::INFINITY;
    scene.world.as_mut().unwrap().tiles.push(tile);
    assert_eq!(render(&scene), initial);
}

#[test]
fn ppm_contains_header_and_rgb_bytes_in_scan_order() {
    let pixels = render(&scene());
    let mut ppm = Vec::new();
    pixels.write_ppm(&mut ppm).unwrap();
    let header = b"P6\n640 360\n255\n";
    assert!(ppm.starts_with(header));
    let rgb = &ppm[header.len()..];
    assert_eq!(rgb.len(), 640 * 360 * 3);
    for (actual, expected) in rgb
        .as_chunks::<3>()
        .0
        .iter()
        .zip(pixels.rgba().as_chunks::<4>().0)
    {
        assert_eq!(actual, &expected[..3]);
    }
}

#[test]
fn png_stored_blocks_decode_to_exact_rgba_scanlines() {
    let pixels = render(&scene());
    let mut png = Vec::new();
    pixels.write_png(&mut png).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&png[12..29], b"IHDR\0\0\x02\x80\0\0\x01\x68\x08\x06\0\0\0");
    let len = u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
    assert_eq!(&png[37..41], b"IDAT");
    let zlib = &png[41..41 + len];
    assert_eq!(&zlib[..2], &[0x78, 0x01]);
    let mut remaining = &zlib[2..];
    let mut image = Vec::new();
    loop {
        let last = remaining[0];
        let len = u16::from_le_bytes(remaining[1..3].try_into().unwrap());
        let inverse = u16::from_le_bytes(remaining[3..5].try_into().unwrap());
        assert_eq!(!len, inverse);
        image.extend_from_slice(&remaining[5..5 + usize::from(len)]);
        remaining = &remaining[5 + usize::from(len)..];
        if last == 1 {
            break;
        }
        assert_eq!(last, 0);
    }
    assert_eq!(remaining.len(), 4);
    assert_eq!(image.len(), (640 * 4 + 1) * 360);
    for (png_row, pixels) in image
        .as_chunks::<{ 640 * 4 + 1 }>()
        .0
        .iter()
        .zip(pixels.rgba().as_chunks::<{ 640 * 4 }>().0)
    {
        assert_eq!(png_row[0], 0);
        assert_eq!(&png_row[1..], pixels);
    }
    assert_eq!(&png[png.len() - 8..], b"IEND\xaeB\x60\x82");
}

#[test]
fn title_and_world_map_render_distinct_menu_pixels() {
    let mut engine = configured();
    let title = render(&frame(&mut engine));
    map(&mut engine, 1);
    assert_ne!(
        title.pixel_digest(),
        render(&frame(&mut engine)).pixel_digest()
    );
}

fn seeded_pixels(frame: &EngineFrame, seed: u64) -> Framebuffer {
    let mut pixels = Framebuffer::new(Resolution::R640x360);
    pixels.set_seed(seed);
    pixels.render(frame);
    pixels
}

#[test]
fn stage_background_parallax_changes_with_horizontal_camera_movement() {
    let mut frame = scene();
    let before = render(&frame);
    frame.world.as_mut().unwrap().camera.x = 97.0;
    let after = render(&frame);
    assert_ne!(before.pixel_digest(), after.pixel_digest());
    assert_eq!(before.pixel(64, 18), after.pixel(64, 18));
}

#[test]
fn procedural_background_seed_is_repeatable_and_changes_the_ridgelines() {
    let frame = scene();
    let first = seeded_pixels(&frame, 17);
    assert_eq!(first, seeded_pixels(&frame, 17));
    assert_ne!(first, seeded_pixels(&frame, 29));
}

#[test]
fn moving_the_camera_does_not_animate_a_ui_only_background() {
    let mut frame = scene();
    frame.screen = Screen::WorldMap;
    frame.world = None;
    assert_eq!(seeded_pixels(&frame, 1), seeded_pixels(&frame, 2));
}

#[test]
fn animated_coin_width_repeats_after_eight_fixed_phases() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::Coin));
    let start = render(&frame);
    frame.world.as_mut().unwrap().tick += 12;
    assert_ne!(start.pixel_digest(), render(&frame).pixel_digest());
    frame.world.as_mut().unwrap().tick += 20;
    assert_eq!(start.pixel_digest(), render(&frame).pixel_digest());
}

#[test]
fn animated_water_shimmer_cycles_without_advancing_the_world() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::Water));
    let start = render(&frame);
    frame.world.as_mut().unwrap().tick += 18;
    assert_ne!(start, render(&frame));
    frame.world.as_mut().unwrap().tick += 18;
    assert_eq!(start, render(&frame));
}

#[test]
fn bubble_sprite_animates_and_returns_to_the_original_marker_pixels() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .sprites
        .push(sprite(17, Marker::Bubble, 0.0, 2));
    let start = render(&frame);
    frame.world.as_mut().unwrap().tick += 12;
    assert_ne!(start, render(&frame));
    frame.world.as_mut().unwrap().tick += 20;
    assert_eq!(start, render(&frame));
}

#[test]
fn floor_slope_has_a_lit_top_and_a_darker_base() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::SlopeRight));
    let pixels = render(&frame);
    assert!(pixels.pixel(327, 175).unwrap()[1] > pixels.pixel(327, 188).unwrap()[1]);
}

#[test]
fn shatter_sparkle_stomp_and_ice_have_distinct_pixels() {
    let mut frame = scene();
    let mut digests = Vec::new();
    for effect in [
        EffectCue::BrickShatter,
        EffectCue::CoinSparkle,
        EffectCue::StompPuff,
        EffectCue::IceShatter,
    ] {
        frame.world.as_mut().unwrap().effects = vec![effect];
        let digest = render(&frame).pixel_digest();
        assert!(!digests.contains(&digest));
        digests.push(digest);
    }
}

#[test]
fn changing_particle_seed_preserves_frame_state_and_changes_raster_output() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .effects
        .push(EffectCue::IceShatter);
    let before = frame.digests();
    assert_ne!(seeded_pixels(&frame, 4), seeded_pixels(&frame, 5));
    assert_eq!(frame.digests(), before);
}

#[test]
fn world_particles_do_not_change_the_last_drawn_hud_pixels() {
    let mut frame = scene();
    let mut panel = ui_quad([[245, 60, 70, 255]; 4]);
    for point in &mut panel.points {
        point.x += 267.0;
        point.y += 215.0;
    }
    frame.ui.quads.push(panel);
    frame
        .world
        .as_mut()
        .unwrap()
        .effects
        .push(EffectCue::BrickShatter);
    assert_eq!(render(&frame).pixel(320, 180), Some([245, 60, 70, 255]));
}

#[test]
fn solid_tile_shading_does_not_depend_on_animation_tick() {
    let mut frame = scene();
    frame
        .world
        .as_mut()
        .unwrap()
        .tiles
        .push(tile(TileVisual::Solid));
    let first = render(&frame);
    frame.world.as_mut().unwrap().tick += 21;
    assert_eq!(first, render(&frame));
}

#[test]
fn parallax_accepts_negative_camera_positions_at_all_resolutions() {
    let mut frame = scene();
    frame.world.as_mut().unwrap().camera.x = -137.0;
    for mode in [
        Resolution::R640x360,
        Resolution::R854x480,
        Resolution::R1280x720,
    ] {
        let mut pixels = Framebuffer::new(mode);
        pixels.render(&frame);
        let capacity = pixels.scene_capacity();
        assert!(pixels
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|rgba| rgba[3] == 255));
        pixels.render(&frame);
        assert_eq!(pixels.scene_capacity(), capacity);
    }
}

#[test]
fn zone_metadata_projects_procedural_layers_and_survives_snapshot() {
    use game_files::course::Background;
    let mut game = engine();
    let mut definition = spec(region(430.0, 480.0));
    definition.stage.course.areas[0].background_a = 7;
    definition.stage.course.areas[0].background_b = 9;
    definition.stage.course.areas[0].color_obj = 14;
    definition.stage.course.backgrounds_a.push(Background {
        id: 7,
        unk_2: [0; 0x16],
    });
    game.register_course(course(0, 0), definition).unwrap();
    map(&mut game, 1);
    let frame = menu(&mut game, native_ui::screens::MenuAction::Confirm);
    assert_eq!(frame.scenery.unwrap().layers, [Some(7), None]);
    let mut plain = frame.clone();
    plain.scenery = None;
    assert_ne!(frame.digests().world, plain.digests().world);
    assert_ne!(render(&frame).pixel_digest(), render(&plain).pixel_digest());
    let mut restored = native_engine::NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let actual = super::support::frame(&mut game);
    let expected = super::support::frame(&mut restored);
    assert_eq!(
        render(&actual).pixel_digest(),
        render(&expected).pixel_digest()
    );
}

#[test]
fn a_single_layer_descriptor_changes_parallax_without_changing_ui() {
    let mut world = scene();
    let plain = render(&world).pixel_digest();
    let original_ui = world.digests().ui;
    world.scenery = Some(native_runtime::stage::ZoneScenery {
        color: 0,
        layers: [None, Some(426)],
    });
    assert_ne!(render(&world).pixel_digest(), plain);
    assert_eq!(world.digests().ui, original_ui);
}

#[test]
fn hd_uses_exact_two_by_two_logical_pixel_blocks() {
    let source = scene();
    let low = render(&source);
    let mut hd = Framebuffer::new(Resolution::R1280x720);
    hd.render(&source);
    for (x, y) in [(0, 0), (639, 359), (329, 111), (27, 149)] {
        let source = low.pixel(x, y);
        assert_eq!(hd.pixel(x * 2, y * 2), source);
        assert_eq!(hd.pixel(x * 2 + 1, y * 2 + 1), source);
    }
}

#[test]
fn full_hd_preserves_every_source_pixel_and_aspect_ratio() {
    let source = scene();
    let low = render(&source);
    let mut hd = Framebuffer::new(Resolution::R1920x1080);
    hd.render(&source);
    for y in 0..360 {
        for x in 0..640 {
            let source = low.pixel(x, y);
            assert!((0..3).all(|dy| (0..3).all(|dx| hd.pixel(x * 3 + dx, y * 3 + dy) == source)));
        }
    }
}

#[test]
fn high_resolution_seed_and_scratch_capacity_survive_repeated_draws() {
    let source = scene();
    let mut hd = Framebuffer::new(Resolution::R1920x1080);
    hd.set_seed(2);
    hd.render(&source);
    let digest = hd.pixel_digest();
    let scratch = hd.scene_capacity();
    hd.render(&source);
    assert_eq!(hd.pixel_digest(), digest);
    assert_eq!(hd.scene_capacity(), scratch);
    hd.set_seed(80);
    hd.render(&source);
    assert_ne!(hd.pixel_digest(), digest);
}
