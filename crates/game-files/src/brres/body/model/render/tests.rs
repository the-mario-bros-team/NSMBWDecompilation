use super::*;
use crate::brres::read;

#[test]
fn vectors_and_packed_colors() {
    let mut attr = Attribute {
        components: 0,
        format: 3,
        shift: 2,
        stride: 4,
        count: 1,
        data: &[0xff, 0xfc, 0, 6],
    };
    assert_eq!(attr.vector(0), Some([-1.0, 1.5, 0.0]));
    assert_eq!(attr.vector(1), None);
    attr.format = 0;
    attr.stride = 2;
    attr.data = &[0xf8, 0x1f];
    assert_eq!(attr.color(0), Some([255, 0, 255, 255]));
    attr.format = 4;
    attr.stride = 3;
    attr.data = &[0xfc, 0, 0x3f];
    assert_eq!(attr.color(0), Some([255, 0, 0, 255]));
    assert_eq!(attr.vector(0), None);
}

#[test]
fn malformed_relative_records() {
    let mut b = [0; 208];
    b[92..96].copy_from_slice(&(-1i32).to_be_bytes());
    assert!(Joint::read(&b, 0, &b).is_err());
    assert!(Joint::read(&b, 0, &b[..207]).is_err());
    b[44..48].copy_from_slice(&1u32.to_be_bytes());
    b[48..52].fill(255);
    let s = Section {
        archive: &b,
        base: 0,
        data: &b,
        remaining: b.len(),
    };
    assert!(Material::read(&s, 0, &b).is_err());
}

#[test]
fn retail_model_bindings_and_pixels() {
    let Some(root) = crate::retail_files() else {
        return;
    };
    let mut counts = [0; 6];
    let mut mips = 0;
    let mut decode = |entries: &[Entry<'_>]| {
        for entry in entries {
            let Body::Texture(texture) = &entry.body else {
                continue;
            };
            let binding = entries.iter().find_map(|e| {
                let Body::Model(model) = &e.body else {
                    return None;
                };
                model
                    .surfaces
                    .iter()
                    .flat_map(|m| &m.samplers)
                    .find(|s| s.texture == entry.resource.name && s.palette.is_some())
            });
            for (i, level) in texture.levels.iter().enumerate() {
                let pixels = match binding {
                    Some(s) => s.rgba(entries, i),
                    None => texture.rgba(i, None),
                }
                .unwrap();
                assert_eq!(pixels.len(), 4 * level.width * level.height);
                mips += 1;
            }
        }
    };
    decode(&read(&std::fs::read(root.join("HomeButton2/HomeBtnIcon.brtex")).unwrap()).unwrap());
    for dir in ["Object", "WorldMap", "MovieDemo", "Env"] {
        for path in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = path.unwrap().path();
            if path.extension().is_none_or(|e| e != "arc") {
                continue;
            }
            for (name, b) in crate::archive_files(std::fs::read(path).unwrap()).unwrap() {
                if !name.ends_with(".brres") {
                    continue;
                }
                let entries = read(&b).unwrap();
                decode(&entries);
                for entry in &entries {
                    let Body::Model(m) = &entry.body else {
                        continue;
                    };
                    counts[0] += 1;
                    counts[1] += m.joints.len();
                    counts[2] += m.surfaces.len();
                    counts[3] += m.draws.len();
                    for j in &m.joints {
                        assert!(j.position().iter().all(|x| x.is_finite()));
                        assert!(j
                            .parent
                            .is_none_or(|v| (v as usize) < m.joints.len() && v != j.id));
                    }
                    for s in &m.surfaces {
                        for sampler in &s.samplers {
                            counts[4] += 1;
                            if sampler.palette.is_some() {
                                counts[5] += 1;
                                assert!(!sampler.rgba(&entries, 0).unwrap().is_empty());
                            }
                            assert!(entries.iter().any(|e| e.resource.name == sampler.texture
                                && matches!(e.body, Body::Texture(_))));
                        }
                    }
                    for a in m.positions.iter().chain(&m.normals).chain(&m.texcoords) {
                        for i in 0..usize::from(a.value.count) {
                            assert!(a.value.vector(i).unwrap().iter().all(|x| x.is_finite()));
                        }
                    }
                    for a in &m.colors {
                        for i in 0..usize::from(a.value.count) {
                            assert!(a.value.color(i).is_some());
                        }
                    }
                    for shape in &m.shapes {
                        let a = &shape.value.arrays;
                        assert!(a
                            .position
                            .is_some_and(|v| usize::from(v) < m.positions.len()));
                        assert!(a.normal.is_none_or(|v| usize::from(v) < m.normals.len()));
                        assert!(a
                            .colors
                            .iter()
                            .flatten()
                            .all(|&v| usize::from(v) < m.colors.len()));
                        assert!(a
                            .texcoords
                            .iter()
                            .flatten()
                            .all(|&v| usize::from(v) < m.texcoords.len()));
                    }
                }
            }
        }
    }
    assert_eq!(counts, [918, 5636, 2473, 4582, 6627, 13]);
    assert_eq!(mips, 3527);
}
