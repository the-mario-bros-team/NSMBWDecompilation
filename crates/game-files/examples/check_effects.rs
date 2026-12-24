//! Reads every effect file of an extracted disc (`DATA/files/Effect`) and
//! reports what did not parse or does not fit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use game_files::breff::Breff;
use game_files::breft::Breft;

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("usage: check_effects <DATA/files>"));
    let mut paths: Vec<PathBuf> =
        std::fs::read_dir(root.join("Effect")).expect("Effect").map(|e| e.expect("entry").path()).collect();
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
                            .map(|l| gx::texture::level_size(u32::from(x.format), (w >> l).max(1), (h >> l).max(1)))
                            .sum();
                        *t.entry("odd: image size does not fit the format").or_default() +=
                            usize::from(size != x.image.len());
                        textures.insert(x.name);
                    }
                }
                Err(e) => failures.push(format!("{name}: {e}")),
            },
            _ => *t.entry("other files").or_default() += 1,
        }
    }
    let emitters: BTreeSet<&str> = projects.iter().flat_map(|p| &p.emitters).map(|e| e.name.as_str()).collect();
    for p in &projects {
        *t.entry("breff files parsed").or_default() += 1;
        for e in &p.emitters {
            *t.entry("emitters").or_default() += 1;
            *t.entry("curves").or_default() += e.particle_curves.len() + e.emitter_curves.len();
            for layer in &e.particle.layers {
                if !layer.texture.is_empty() {
                    *t.entry("texture references").or_default() += 1;
                    *t.entry("odd: particle texture not in any breft").or_default() +=
                        usize::from(!textures.contains(&layer.texture));
                }
            }
            for c in e.particle_curves.iter().chain(&e.emitter_curves) {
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
