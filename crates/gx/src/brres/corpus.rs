//! Loads and samples every animation clip of an extracted game. Run with
//! `NSMBW_EXTRACT=<folder holding DATA> cargo test -p gx corpus -- --ignored`.

use super::Archive;
use crate::{nintendo_lz, u8_archive};
use std::path::Path;

#[derive(Default)]
struct Seen {
    archives: usize,
    clips: [usize; 6],
    failures: Vec<String>,
}

/// Calls `found` with every BRRES archive in `data`, unpacking LZ and U8.
fn visit(label: &str, data: &[u8], depth: usize, found: &mut dyn FnMut(&str, &[u8])) {
    if data.starts_with(b"bres") {
        found(label, data);
    } else if matches!(data.first(), Some(0x10 | 0x11)) && depth < 3 {
        if let Ok(data) = nintendo_lz::decode(data, 1 << 27) {
            visit(label, &data, depth + 1, found);
        }
    } else if let Ok(archive) = u8_archive::Archive::parse(data) {
        for (path, start, len) in archive.files() {
            let label = format!("{label}!{}", String::from_utf8_lossy(&path));
            let file = &data[start as usize..(start + len) as usize];
            visit(&label, file, depth + 1, found);
        }
    }
}

fn check(label: &str, data: &[u8], seen: &mut Seen) {
    seen.archives += 1;
    let archive = match Archive::parse(data) {
        Ok(archive) => archive,
        Err(error) => {
            seen.failures.push(format!("{label}: {error:?}"));
            return;
        }
    };
    macro_rules! each {
        ($kind:expr, $names:ident, $load:ident, $sample:expr) => {
            for name in archive.$names() {
                seen.clips[$kind] += 1;
                match archive.$load(name) {
                    Ok(Some(clip)) => {
                        let end = f32::from(clip.frame_count);
                        for frame in [0.0, 0.5, end / 2.0, end] {
                            #[allow(clippy::redundant_closure_call)]
                            ($sample)(&clip, frame);
                        }
                    }
                    other => seen.failures.push(format!(
                        "{label}: {} {}: {:?}",
                        stringify!($load),
                        String::from_utf8_lossy(name),
                        other.err()
                    )),
                }
            }
        };
    }
    each!(0, chr0_names, load_chr0, |clip: &super::Chr0, frame| {
        for node in &clip.nodes {
            node.sample(frame);
        }
    });
    each!(1, clr0_names, load_clr0, |clip: &super::Clr0, frame| {
        for target in clip.materials.iter().flat_map(|m| m.targets.iter().flatten()) {
            target.color.sample(frame);
        }
    });
    each!(2, pat0_names, load_pat0, |clip: &super::Pat0, frame| {
        for slot in clip.materials.iter().flat_map(|m| m.slots.iter().flatten()) {
            slot.sample(frame);
        }
    });
    each!(3, srt0_names, load_srt0, |clip: &super::Srt0, frame| {
        for material in &clip.materials {
            for matrix in material.textures.iter().chain(&material.indirect).flatten() {
                matrix.sample(frame);
            }
        }
    });
    each!(4, vis0_names, load_vis0, |clip: &super::Vis0, frame| {
        for node in &clip.nodes {
            node.visible.sample(frame);
        }
    });
    each!(5, scn0_names, load_scn0, |clip: &super::Scn0, frame| {
        // Every light a set names must exist in the same scene.
        for set in &clip.light_sets {
            assert!(set.lights.iter().all(|name| clip.lights.iter().any(|l| &l.name == name)));
            assert!(set.ambient.iter().all(|name| clip.ambients.iter().any(|a| &a.name == name)));
        }
        for light in &clip.lights {
            light.enabled.sample(frame);
        }
    });
}

fn walk(folder: &Path, found: &mut dyn FnMut(&str, &[u8])) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, found);
        } else {
            let label = path.file_name().unwrap().to_string_lossy().into_owned();
            visit(&label, &std::fs::read(&path).unwrap(), 0, found);
        }
    }
}

/// Every BRRES archive of the game at `NSMBW_EXTRACT`.
pub(super) fn each_brres(found: &mut dyn FnMut(&str, &[u8])) {
    let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
    walk(&Path::new(&root).join("DATA").join("files"), found);
}

#[test]
#[ignore = "needs an extracted game in NSMBW_EXTRACT"]
fn every_animation_clip_of_the_game_loads() {
    let mut seen = Seen::default();
    each_brres(&mut |label, data| check(label, data, &mut seen));
    println!(
        "archives {}, CHR0/CLR0/PAT0/SRT0/VIS0/SCN0 {:?}, failures {}",
        seen.archives,
        seen.clips,
        seen.failures.len()
    );
    for failure in seen.failures.iter().take(30) {
        println!("{failure}");
    }
    assert!(seen.archives > 0 && seen.failures.is_empty());
}

#[test]
#[ignore = "needs an extracted game in NSMBW_EXTRACT"]
fn every_model_of_the_game_loads() {
    let (mut models, mut failures) = (0, Vec::new());
    each_brres(&mut |label, data| {
        let Ok(archive) = Archive::parse(data) else {
            failures.push(format!("{label}: archive"));
            return;
        };
        for name in archive.model_names() {
            models += 1;
            let posed = archive.load_skinned_model(name).and_then(|model| {
                let model = model.ok_or(super::Error::Malformed)?;
                let matrices = model.skin_matrices(&model.bone_matrices(|_| None)?)?;
                for shape in &model.shapes {
                    shape.positions(&matrices)?;
                }
                Ok(())
            });
            if let Err(error) = posed {
                failures.push(format!("{label}: {}: {error:?}", String::from_utf8_lossy(name)));
            }
        }
    });
    println!("models {models}, failures {}", failures.len());
    for failure in failures.iter().take(30) {
        println!("{failure}");
    }
    assert!(models > 0 && failures.is_empty());
}

#[test]
#[ignore = "needs an extracted game in NSMBW_EXTRACT"]
fn every_material_of_the_game_loads() {
    let (mut models, mut failures) = (0, Vec::new());
    let (mut materials, mut textures, mut coordinates, mut stages) = (0, 0, 0, 0);
    let (mut elsewhere, mut indirect, mut old_programs) = (0, 0, 0);
    each_brres(&mut |label, data| {
        let archive = Archive::parse(data).unwrap();
        for name in archive.model_names() {
            models += 1;
            let label = format!("{label}: {}", String::from_utf8_lossy(name));
            let loaded = match archive.load_materials(name) {
                Ok(loaded) => loaded.unwrap(),
                Err(error) => {
                    failures.push(format!("{label}: {error:?}"));
                    continue;
                }
            };
            let model = archive.load_skinned_model(name).unwrap().unwrap();
            assert!(
                model.draws.iter().all(|draw| usize::from(draw.material) < loaded.len()),
                "{label}: draw without a material"
            );
            let member = archive.mdl0_v11(name).unwrap().unwrap();
            for (record, material) in
                archive.model_records(member, 0x30, 0x40).unwrap().iter().zip(&loaded)
            {
                let label = format!("{label}: {}", String::from_utf8_lossy(&material.name));
                assert_eq!(record.name, &*material.name);
                materials += 1;
                textures += material.textures.len();
                coordinates += material.coordinates.len();
                stages += material.stages.len();
                indirect += usize::from(!material.indirect_stages.is_empty());
                for texture in &material.textures {
                    let here = |all: &[super::Member], name: &[u8]| all.iter().any(|m| m.name == name);
                    if !here(&archive.textures, &texture.texture) {
                        elsewhere += 1;
                    }
                }
                // The shader also lists the map each coordinate is used with:
                // the stages must say the same.
                let link = record.start - member.start + super::word(record.bytes, 0x28) as usize;
                let shader = &member.bytes[link..];
                let mut maps = [0xff; 8];
                let direct = material.stages.iter().filter_map(|stage| stage.texture);
                let bumps = material.indirect_stages.iter().map(|s| (s.map, s.coordinate));
                for (map, coordinate) in direct.chain(bumps) {
                    maps[usize::from(coordinate)] = map;
                    assert!(
                        material.textures.iter().any(|texture| texture.map == map),
                        "{label}: no texture for map {map}"
                    );
                    assert!(usize::from(coordinate) < material.coordinates.len(), "{label}");
                }
                assert_eq!(maps, shader[0x10..0x18], "{label}");
                old_programs +=
                    usize::from(matches!(archive.mdl0_tev_program(name, &material.name), Ok(Some(_))));
            }
        }
    });
    println!(
        "models {models}, materials {materials} ({indirect} with indirect stages), textures \
         {textures} ({elsewhere} not in the same archive), coordinates {coordinates}, stages \
         {stages}, failures {}; the older combiner reader takes {old_programs}",
        failures.len()
    );
    for failure in failures.iter().take(30) {
        println!("{failure}");
    }
    assert!(models > 0 && failures.is_empty());
}
