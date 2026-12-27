use super::*;

fn put(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_be_bytes());
}

// A single group, one resource, and a shared string pool after it.
fn archive(magic: &[u8; 4], version: u32, size: usize) -> Vec<u8> {
    let pool = 128 + size;
    let mut b = vec![0; pool + 24];
    b[..8].copy_from_slice(b"bres\xfe\xff\0\0");
    b[12..20].copy_from_slice(b"\0\x10\0\x02root");
    for (at, v) in [
        (8, pool + 24),
        (20, 88),
        (24, 40),
        (28, 1),
        (56, pool + 4 - 24),
        (60, 40),
        (64, 40),
        (68, 1),
        (96, pool + 12 - 64),
        (100, 64),
        (132, size),
        (pool, 3),
        (pool + 8, 3),
        (pool + 16, 3),
    ] {
        put(&mut b, at, v as u32);
    }
    b[128..132].copy_from_slice(magic);
    put(&mut b, 136, version);
    put(&mut b, 140, 0u32.wrapping_sub(128));
    b[pool + 4..pool + 7].copy_from_slice(b"grp");
    b[pool + 12..pool + 15].copy_from_slice(b"res");
    b[pool + 20..pool + 23].copy_from_slice(b"key");
    b
}
fn table(s: &mut [u8], at: usize, record: usize, size: usize) {
    put(s, at, 40);
    put(s, at + 4, 1);
    put(s, at + 32, (size + 20 - at) as u32);
    put(s, at + 36, (record - at) as u32);
    put(s, record, (size + 20 - record) as u32);
}
fn track(magic: &[u8; 4], version: u32, flags: u32) -> Vec<u8> {
    let mut b = archive(magic, version, 192);
    let s = &mut b[128..];
    put(s, 16, 64);
    table(s, 64, 104, 192);
    put(s, if magic == b"PAT0" { 48 } else { 32 }, 0x0007_0001);
    put(s, 108, flags);
    b
}

#[test]
fn directory_compatible_unknown_version() {
    let b = archive(b"TEX0", 99, 64);
    assert!(parse(&b).is_ok());
    assert!(read(&b).is_err());
}
#[test]
fn tiled_mips_are_borrowed_and_bounded() {
    let mut b = archive(b"TEX0", 3, 128);
    for (a, v) in [(16, 64), (28, 0x00080008), (36, 2), (44, 1.0f32.to_bits())] {
        put(&mut b, 128 + a, v);
    }
    let entries = read(&b).unwrap();
    let Body::Texture(t) = &entries[0].body else {
        panic!()
    };
    assert_eq!(t.levels[0].data, &b[192..224]);
    assert_eq!(t.levels[1].width, 4);
    assert_eq!(t.rgba(1, None).unwrap().len(), 64);
    assert!(t.rgba(2, None).is_none());
    for (a, v) in [
        (16, 65),
        (28, 1),
        (32, 7),
        (36, u32::MAX),
        (40, f32::NAN.to_bits()),
        (44, 2.0f32.to_bits()),
    ] {
        let mut invalid = b.clone();
        put(&mut invalid, 128 + a, v);
        assert!(read(&invalid).is_err());
    }
}
#[test]
fn indexed_texture_requires_palette() {
    let mut b = archive(b"TEX0", 3, 96);
    for (a, v) in [(16, 64), (24, 1), (28, 0x00080004), (32, 9), (36, 1)] {
        put(&mut b, 128 + a, v);
    }
    let mut p = archive(b"PLT0", 3, 66);
    put(&mut p, 144, 64);
    put(&mut p, 152, 1);
    put(&mut p, 156, 1 << 16);
    p[192..194].copy_from_slice(&0xf800u16.to_be_bytes());
    let t = read(&b).unwrap();
    let colors = read(&p).unwrap();
    let (Body::Texture(t), Body::Palette(pal)) = (&t[0].body, &colors[0].body) else {
        panic!()
    };
    assert!(t.rgba(0, None).is_none());
    assert_eq!(&t.rgba(0, Some(pal)).unwrap()[..4], &[255, 0, 0, 255]);
    put(&mut p, 156, 2 << 16);
    assert!(read(&p).is_err());
}
#[test]
fn shape_counts_and_display_list_ranges() {
    let mut b = archive(b"MDL0", 11, 300);
    let s = &mut b[128..];
    put(s, 56, 144);
    table(s, 144, 184, 300);
    put(s, 184, 116);
    put(s, 188, 0u32.wrapping_sub(184));
    put(s, 92, 3);
    put(s, 96, 1);
    put(s, 248, 3);
    put(s, 252, 1);
    put(s, 220, 8);
    put(s, 224, 4);
    put(s, 228, 72);
    s[292..296].copy_from_slice(b"data");
    let entries = read(&b).unwrap();
    let Body::Model(m) = &entries[0].body else {
        panic!()
    };
    assert_eq!(m.shapes[0].value.primitives, b"data");
    for (at, v) in [(92, 2), (188, 0), (224, 9), (228, u32::MAX)] {
        let mut bad = b.clone();
        put(&mut bad, 128 + at, v);
        assert!(read(&bad).is_err());
    }
}
#[test]
fn attribute_stride_is_checked() {
    let mut b = archive(b"MDL0", 11, 224);
    let s = &mut b[128..];
    put(s, 24, 144);
    table(s, 144, 184, 224);
    put(s, 184, 40);
    put(s, 188, 0u32.wrapping_sub(184));
    put(s, 192, 32);
    put(s, 212, 0x0004_0002);
    let a = read(&b).unwrap();
    let Body::Model(m) = &a[0].body else { panic!() };
    assert_eq!(m.positions[0].value.data.len(), 8);
    put(&mut b, 128 + 212, 0x0004_0003);
    assert!(read(&b).is_err());
}
#[test]
fn scene_references_are_section_relative() {
    let mut b = archive(b"SCN0", 5, 184);
    let s = &mut b[128..];
    put(s, 16, 72);
    table(s, 72, 112, 184);
    table(s, 112, 152, 184);
    put(s, 152, 32);
    put(s, 156, 0u32.wrapping_sub(152));
    let a = read(&b).unwrap();
    let Body::Scene(scene) = &a[0].body else {
        panic!()
    };
    assert_eq!(scene.groups[0].value[0].value.len(), 32);
    put(&mut b, 128 + 152, 33);
    assert!(read(&b).is_err());
}
#[test]
fn constant_and_indexed_bone_channels() {
    let mut b = track(b"CHR0", 5, (1 << 22) | (1 << 25) | (1 << 13));
    let s = &mut b[128..];
    put(s, 112, 2.0f32.to_bits());
    put(s, 116, 24);
    put(s, 120, 24);
    put(s, 128, 3 << 16);
    let a = read(&b).unwrap();
    let Body::Animation(a) = &a[0].body else {
        panic!()
    };
    let Track::Bone { channels, .. } = &a.tracks[0].value else {
        panic!()
    };
    assert!(matches!(channels[0].values, Values::Constant(2.0)));
    assert!(matches!(
        channels[1].values,
        Values::Indexed {
            count: 3,
            stride: 4,
            ..
        }
    ));
    put(&mut b, 256, u32::MAX);
    assert!(read(&b).is_err());
}
#[test]
fn baked_rotation_counts_last_frame() {
    let mut b = track(b"CHR0", 5, (1 << 23) | (6 << 27));
    for off in [112, 116, 120] {
        put(&mut b, 128 + off, 56);
    }
    assert!(read(&b).is_ok());
    put(&mut b, 160, 0x00080001);
    assert!(read(&b).is_err());
}
#[test]
fn transform_pointer_is_relative_to_its_field() {
    let mut b = track(b"SRT0", 5, 1);
    put(&mut b, 244, 20);
    put(&mut b, 252, 10);
    put(&mut b, 256, 44);
    put(&mut b, 300, 1 << 16);
    assert!(read(&b).is_ok());
    put(&mut b, 300, 2 << 16);
    assert!(read(&b).is_err());
}
#[test]
fn visibility_uses_packed_words() {
    let mut b = track(b"VIS0", 4, 0);
    let a = read(&b).unwrap();
    let Body::Animation(a) = &a[0].body else {
        panic!()
    };
    assert!(matches!(&a.tracks[0].value,Track::Visibility{constant:None,bits} if bits.len()==4));
    put(&mut b, 160, 0xffff0001);
    assert!(read(&b).is_err());
    put(&mut b, 236, 3);
    assert!(read(&b).is_ok());
}
#[test]
fn animated_colors_and_constant_patterns() {
    let mut b = track(b"CLR0", 4, 1);
    put(&mut b, 244, 44);
    assert!(read(&b).is_ok());
    put(&mut b, 244, 45);
    assert!(read(&b).is_err());
    let mut b = track(b"PAT0", 4, 7);
    put(&mut b, 180, 1 << 16);
    put(&mut b, 148, 140);
    put(&mut b, 268, 72);
    let a = read(&b).unwrap();
    let Body::Animation(a) = &a[0].body else {
        panic!()
    };
    assert_eq!(a.textures, [b"key".as_slice()]);
    put(&mut b, 268, u32::MAX);
    assert!(read(&b).is_err());
}
#[test]
fn short_bodies_are_rejected() {
    for (m, v) in [
        (b"MDL0", 11),
        (b"SCN0", 5),
        (b"TEX0", 3),
        (b"PLT0", 3),
        (b"CHR0", 5),
        (b"SRT0", 5),
        (b"VIS0", 4),
        (b"CLR0", 4),
        (b"PAT0", 4),
    ] {
        for n in 16..32 {
            assert!(read(&archive(m, v, n)).is_err());
        }
    }
}
#[test]
fn nested_pointers_never_cross_into_the_pool() {
    for off in [0, 88, 191, 192, u32::MAX] {
        let mut b = track(b"CHR0", 5, 0);
        put(&mut b, 144, off);
        assert!(read(&b).is_err());
    }
}
#[test]
fn retail_body_census() {
    let Some(root) = crate::retail_files() else {
        return;
    };
    let mut n = [0usize; 9];
    let mut count = |b: &[u8]| {
        for entry in read(b).unwrap() {
            match entry.body {
                Body::Texture(t) => {
                    n[0] += 1;
                    n[1] += t.levels.len();
                }
                Body::Palette(_) => n[2] += 1,
                Body::Model(m) => {
                    n[3] += 1;
                    n[4] += m.shapes.len();
                }
                Body::Animation(a) => {
                    n[5] += 1;
                    n[6] += a.tracks.len();
                }
                Body::Scene(s) => {
                    n[7] += 1;
                    n[8] += s.groups.iter().map(|r| r.value.len()).sum::<usize>();
                }
            }
        }
    };
    count(&std::fs::read(root.join("HomeButton2/HomeBtnIcon.brtex")).unwrap());
    for dir in ["Object", "MovieDemo", "WorldMap", "Env"] {
        for file in std::fs::read_dir(root.join(dir)).unwrap() {
            let p = file.unwrap().path();
            if p.extension().is_some_and(|e| e == "arc") {
                for (name, b) in crate::archive_files(std::fs::read(p).unwrap()).unwrap() {
                    if name.ends_with(".brres") {
                        count(&b);
                    }
                }
            }
        }
    }
    assert_eq!(n, [3427, 3527, 5, 918, 4582, 1943, 24004, 3, 115]);
}
