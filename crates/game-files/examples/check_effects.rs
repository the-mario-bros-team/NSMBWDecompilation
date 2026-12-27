//! Reads every effect file of an extracted disc (`DATA/files/Effect`) and
//! reports what did not parse or does not fit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use game_files::breff::curve::{Sampled, Source};
use game_files::breff::{Breff, Curve, CurveData};
use game_files::breft::Breft;

/// Counts what a curve holds and what in it points past its tables.
fn check_curve(c: &Curve, t: &mut BTreeMap<&str, usize>) {
    fn count<T>(s: &Source<T>, ranges: usize, randoms: usize, t: &mut BTreeMap<&str, usize>) {
        match s {
            Source::Fixed(_) => *t.entry("keys: fixed").or_default() += 1,
            Source::Range(i) => {
                *t.entry("keys: range").or_default() += 1;
                *t.entry("odd: range index past the table").or_default() +=
                    usize::from(usize::from(*i) >= ranges);
            }
            Source::Random(_) => {
                *t.entry("keys: random").or_default() += 1;
                *t.entry("odd: random key without a random table")
                    .or_default() += usize::from(randoms == 0);
            }
        }
    }
    fn sampled<T>(s: &Sampled<T>, frames: u16, t: &mut BTreeMap<&str, usize>) {
        s.keys
            .iter()
            .for_each(|k| count(&k.value, s.ranges.len(), s.randoms.len(), t));
        *t.entry("odd: key frames out of order").or_default() +=
            usize::from(!s.keys.windows(2).all(|w| w[0].frame < w[1].frame));
        *t.entry("odd: key past the curve's frames").or_default() +=
            usize::from(s.keys.iter().any(|k| k.frame > frames));
    }
    let names = c.names.len();
    let name = |i: u16, t: &mut BTreeMap<&str, usize>| {
        *t.entry("odd: name index past the names").or_default() +=
            usize::from(usize::from(i) >= names);
    };
    match &c.data {
        CurveData::Bytes(s) => sampled(s, c.frames, t),
        CurveData::Floats(s) => sampled(s, c.frames, t),
        CurveData::Texture {
            keys,
            ranges,
            randoms,
        } => {
            for k in keys {
                count(&k.value, ranges.len(), randoms.len(), t);
                if let Source::Fixed(v) = k.value {
                    name(v.name, t);
                }
            }
            ranges.iter().for_each(|r| name(r.value.name, t));
            randoms.iter().for_each(|r| name(r.name, t));
        }
        CurveData::Child { keys, randoms } => {
            for k in keys {
                count(&k.value, 0, randoms.len(), t);
                if let Source::Fixed(v) = k.value {
                    name(v.name, t);
                }
            }
            randoms.iter().for_each(|r| name(r.name, t));
        }
        CurveData::Field { curve, .. } => {
            *t.entry("field curves").or_default() += 1;
            *t.entry("animated field curves").or_default() += usize::from(!curve.keys.is_empty());
        }
        CurveData::BakedBytes(rows) => *t.entry("baked frames").or_default() += rows.len(),
        CurveData::BakedFloats(rows) => *t.entry("baked frames").or_default() += rows.len(),
    }
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: check_effects <DATA/files>"),
    );
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root.join("Effect"))
        .expect("Effect")
        .map(|e| e.expect("entry").path())
        .collect();
    paths.sort();
    let mut t: BTreeMap<&str, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    let mut textures = BTreeSet::new();
    let mut projects = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = std::fs::read(&path).expect("read");
        match path.extension().and_then(|e| e.to_str()) {
            Some("breff") => match Breff::parse(&data) {
                Ok(b) => projects.push(b),
                Err(e) => failures.push(format!("{name}: {e}")),
            },
            Some("breft") => match Breft::parse(&data) {
                Ok(b) => {
                    *t.entry("breft files parsed").or_default() += 1;
                    for x in b.textures {
                        *t.entry("textures").or_default() += 1;
                        let (w, h) = (usize::from(x.width), usize::from(x.height));
                        let size: usize = (0..=x.mipmaps)
                            .map(|l| {
                                gx::texture::level_size(
                                    u32::from(x.format),
                                    (w >> l).max(1),
                                    (h >> l).max(1),
                                )
                            })
                            .sum();
                        *t.entry("odd: image size does not fit the format")
                            .or_default() += usize::from(size != x.image.len());
                        textures.insert(x.name);
                    }
                }
                Err(e) => failures.push(format!("{name}: {e}")),
            },
            _ => *t.entry("other files").or_default() += 1,
        }
    }
    let emitters: BTreeSet<&str> = projects
        .iter()
        .flat_map(|p| &p.emitters)
        .map(|e| e.name.as_str())
        .collect();
    for p in &projects {
        *t.entry("breff files parsed").or_default() += 1;
        for e in &p.emitters {
            *t.entry("emitters").or_default() += 1;
            *t.entry("curves").or_default() += e.particle_curves.len() + e.emitter_curves.len();
            for layer in &e.particle.layers {
                if !layer.texture.is_empty() {
                    *t.entry("texture references").or_default() += 1;
                    *t.entry("odd: particle texture not in any breft")
                        .or_default() += usize::from(!textures.contains(&layer.texture));
                }
            }
            for c in e.particle_curves.iter().chain(&e.emitter_curves) {
                check_curve(c, &mut t);
                // Kind 4 switches textures, kind 5 spawns child emitters.
                for n in &c.names {
                    match c.kind {
                        4 => {
                            *t.entry("curve texture names").or_default() += 1;
                            *t.entry("odd: curve texture not in any breft").or_default() +=
                                usize::from(!textures.contains(n));
                        }
                        5 => {
                            *t.entry("curve child names").or_default() += 1;
                            *t.entry("odd: child emitter not in any breff").or_default() +=
                                usize::from(!emitters.contains(n.as_str()));
                        }
                        _ => *t.entry("names in other curve kinds").or_default() += 1,
                    }
                }
            }
        }
    }
    for (what, n) in &t {
        println!("{n:>8}  {what}");
    }
    println!("{:>8}  failures", failures.len());
    failures.iter().take(10).for_each(|f| println!("  {f}"));
}
