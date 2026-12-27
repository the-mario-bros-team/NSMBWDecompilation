use super::*;
use crate::brres::{read, Body, Track};
use gx::brres::{Clr0Material, Clr0Target, ColorCurve, Pat0Key, Pat0Material, Pat0Slot};

fn sampler(map: u32) -> Sampler<'static> {
    Sampler {
        texture: b"base",
        palette: Some(b"original"),
        map,
        tlut: 3,
        wrap: [1, 2],
        min_filter: 5,
        mag_filter: 1,
        lod_bias: -0.5,
    }
}

fn pattern(texture: bool, palette: bool) -> Clip {
    let mut slots = std::array::from_fn(|_| None);
    slots[7] = Some(Pat0Slot {
        swaps_texture: texture,
        swaps_palette: palette,
        keys: vec![
            Pat0Key {
                frame: 0.,
                texture: 0,
                palette: 1,
            },
            Pat0Key {
                frame: 2.,
                texture: 1,
                palette: 0,
            },
        ],
    });
    Clip {
        patterns: Some(Pat0 {
            name: b"clip".as_slice().into(),
            frame_count: 4,
            looped: true,
            textures: vec![b"A".as_slice().into(), b"B".as_slice().into()],
            palettes: vec![b"X".as_slice().into(), b"Y".as_slice().into()],
            materials: vec![Pat0Material {
                name: b"mat".as_slice().into(),
                slots,
            }],
        }),
        ..Clip::default()
    }
}

#[test]
fn loops_include_negative_fractional_time() {
    assert_eq!(frame(-0.25, 4, true), Some(3.75));
    assert_eq!(frame(12., 4, true), Some(0.));
}

#[test]
fn non_looping_clips_keep_the_endpoint() {
    assert_eq!(frame(7., 4, false), Some(4.));
    assert_eq!(frame(-1., 4, false), Some(0.));
    assert_eq!(frame(4., 0, true), Some(0.));
}

#[test]
fn invalid_clocks_cannot_reach_curve_indices() {
    for t in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(pattern(true, true).pattern(b"mat", sampler(7), t).is_none());
    }
}

#[test]
fn patterns_switch_on_the_key_and_wrap() {
    let clip = pattern(true, true);
    for (time, tex, pal) in [(1.99, b"A", b"Y"), (2., b"B", b"X"), (4., b"A", b"Y")] {
        let s = clip.pattern(b"mat", sampler(7), time).unwrap();
        assert_eq!(s.texture, tex);
        assert_eq!(s.palette.unwrap(), pal);
    }
}

#[test]
fn palette_only_swap_keeps_the_image() {
    let clip = pattern(false, true);
    let s = clip.pattern(b"mat", sampler(7), -1.).unwrap();
    assert_eq!(s.texture, b"base");
    assert_eq!(s.palette.unwrap(), b"X");
    assert_eq!(s.tlut, 3);
}

#[test]
fn texture_only_swap_keeps_palette_and_filters() {
    let clip = pattern(true, false);
    let s = clip.pattern(b"mat", sampler(7), 1.).unwrap();
    assert_eq!(s.texture, b"A");
    assert_eq!(s.palette.unwrap(), b"original");
    assert_eq!(
        (s.wrap, s.min_filter, s.mag_filter, s.lod_bias),
        ([1, 2], 5, 1, -0.5)
    );
}

#[test]
fn missing_material_and_sparse_slots_do_not_alias() {
    let clip = pattern(true, true);
    assert!(clip.pattern(b"other", sampler(7), 0.).is_none());
    for map in [0, 6, 8, u32::MAX] {
        assert!(clip.pattern(b"mat", sampler(map), 0.).is_none());
    }
}

#[test]
fn masked_color_blends_signed_deltas_in_fixed_point() {
    let mut targets = std::array::from_fn(|_| None);
    targets[10] = Some(Clr0Target {
        keep: 0xff00_00ff,
        color: ColorCurve::Frames(vec![0x00ff_0000, 0x0000_ff00]),
    });
    let clip = Clip {
        colors: Some(Clr0 {
            name: b"clip".as_slice().into(),
            frame_count: 1,
            looped: false,
            materials: vec![Clr0Material {
                name: b"mat".as_slice().into(),
                targets,
            }],
        }),
        ..Clip::default()
    };
    let sample = |reg, t| clip.color(b"mat", reg, [9, 8, 7, 6], t);
    assert_eq!(sample(10, 0.5), Some([9, 127, 127, 6]));
    assert_eq!(sample(10, 2.), Some([9, 0, 255, 6]));
    assert_eq!(sample(9, 0.), None);
    assert_eq!(sample(usize::MAX, 0.), None);
}

#[test]
fn retail_playback_matches_every_borrowed_track() {
    let Some(root) = crate::retail_files() else {
        return;
    };
    let mut totals = [0; 5];
    for dir in ["Object", "MovieDemo", "WorldMap", "Env"] {
        for file in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = file.unwrap().path();
            if !path.extension().is_some_and(|e| e == "arc") {
                continue;
            }
            for (name, data) in crate::archive_files(std::fs::read(path).unwrap()).unwrap() {
                if !name.ends_with(".brres") {
                    continue;
                }
                let archive = Archive::parse(&data).unwrap();
                assert!(Clip::load(&archive, b"").unwrap().is_none());
                for entry in read(&data).unwrap() {
                    let Body::Animation(anim) = entry.body else {
                        continue;
                    };
                    let clip = Clip::load(&archive, entry.resource.name).unwrap().unwrap();
                    for track in anim.tracks {
                        let id = track.name;
                        for time in [0., f32::from(anim.frames) * 0.5, f32::from(anim.frames)] {
                            match &track.value {
                                Track::Bone { .. } => {
                                    let pose = clip.bone(id, time).unwrap();
                                    assert!(pose
                                        .scale
                                        .into_iter()
                                        .chain(pose.rotation)
                                        .chain(pose.translation)
                                        .all(f32::is_finite));
                                }
                                Track::TextureTransforms(transforms) => {
                                    for m in transforms {
                                        let v = clip.transform(id, m.slot.into(), time).unwrap();
                                        assert!(
                                            v.rotation.is_finite()
                                                && v.scale
                                                    .into_iter()
                                                    .chain(v.translation)
                                                    .all(f32::is_finite)
                                        );
                                    }
                                }
                                Track::Patterns(patterns) => {
                                    for p in patterns {
                                        let s =
                                            clip.pattern(id, sampler(p.slot.into()), time).unwrap();
                                        if p.flags & 4 != 0 {
                                            assert!(anim.textures.contains(&s.texture));
                                        }
                                        if p.flags & 8 != 0 {
                                            assert!(anim.palettes.contains(&s.palette.unwrap()));
                                        }
                                    }
                                }
                                Track::Colors(colors) => {
                                    for c in colors {
                                        let rgba = clip
                                            .color(id, c.register.into(), [0; 4], time)
                                            .unwrap();
                                        if time == 0. {
                                            assert_eq!(rgba, c.rgba[0]);
                                        }
                                    }
                                }
                                Track::Visibility { constant, bits } => {
                                    let visible = clip.visible(id, time).unwrap();
                                    if time == 0. {
                                        assert_eq!(
                                            visible,
                                            constant.unwrap_or_else(|| bits[0] & 128 != 0)
                                        );
                                    }
                                }
                            }
                        }
                        totals[match track.value {
                            Track::Bone { .. } => 0,
                            Track::TextureTransforms(_) => 1,
                            Track::Patterns(_) => 2,
                            Track::Colors(_) => 3,
                            Track::Visibility { .. } => 4,
                        }] += 1;
                    }
                }
            }
        }
    }
    assert_eq!(totals, [22784, 531, 326, 267, 96]);
}
