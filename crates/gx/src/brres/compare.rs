//! Compares the owned readers with the older model-bound samplers on every
//! clip of an extracted game, at every half frame. Run with
//! `NSMBW_EXTRACT=<folder holding DATA> cargo test -p gx compare -- --ignored`.

use super::srt0::{matrix_from_axes, MatrixMode};
use super::{corpus, Archive};
use std::collections::BTreeMap;

#[derive(Default)]
struct Tally {
    /// (kind, what) to count.
    counts: BTreeMap<(&'static str, String), usize>,
    examples: BTreeMap<(&'static str, &'static str), String>,
}

impl Tally {
    fn add(&mut self, kind: &'static str, what: impl Into<String>) {
        *self.counts.entry((kind, what.into())).or_default() += 1;
    }

    fn differs(&mut self, kind: &'static str, at: impl FnOnce() -> String) {
        self.add(kind, "samples that differ");
        self.examples.entry((kind, "differs")).or_insert_with(at);
    }
}

fn halves(frame_count: u16) -> impl Iterator<Item = f32> {
    (0..=u32::from(frame_count) * 2).map(|i| i as f32 * 0.5)
}

fn text(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

fn clr0(label: &str, archive: &Archive<'_>, tally: &mut Tally) {
    for name in archive.clr0_names() {
        let clip = archive.load_clr0(name).unwrap().unwrap();
        tally.add("CLR0", "clips");
        for material in &clip.materials {
            for frame in halves(clip.frame_count) {
                let old = match archive.sample_clr0::<11>(name, &material.name, frame, 0) {
                    Ok(old) => old.unwrap(),
                    Err(error) => {
                        tally.add("CLR0", format!("old refused: {error:?}"));
                        break;
                    }
                };
                for (slot, (old, new)) in old.iter().zip(&material.targets).enumerate() {
                    let old = old.map(|patch| (patch.preserve, patch.rgba.to_be_bytes()));
                    let new = new.as_ref().map(|t| (t.keep, t.color.sample(frame)));
                    tally.add("CLR0", "samples compared");
                    if old != new {
                        tally.differs("CLR0", || {
                            format!("{label} {} slot {slot} frame {frame}: {old:?} {new:?}", text(name))
                        });
                    }
                }
            }
        }
    }
}

fn pat0(label: &str, archive: &Archive<'_>, tally: &mut Tally) {
    for name in archive.pat0_names() {
        let clip = archive.load_pat0(name).unwrap().unwrap();
        tally.add("PAT0", "clips");
        for material in &clip.materials {
            for frame in halves(clip.frame_count) {
                let old = match archive.sample_pat0(name, &material.name, frame, archive) {
                    Ok(old) => old.unwrap(),
                    Err(error) => {
                        tally.add("PAT0", format!("old refused: {error:?}"));
                        break;
                    }
                };
                for (slot, new) in material.slots.iter().enumerate() {
                    let old = old
                        .get(slot)
                        .copied()
                        .flatten()
                        .map(|names| (names.texture.map(text), names.palette.map(text)));
                    let new = new.as_ref().map(|s| {
                        let key = s.sample(frame);
                        (
                            s.swaps_texture.then(|| text(&clip.textures[usize::from(key.texture)])),
                            s.swaps_palette.then(|| text(&clip.palettes[usize::from(key.palette)])),
                        )
                    });
                    if old.is_none() && new.is_none() {
                        continue;
                    }
                    tally.add("PAT0", "samples compared");
                    if old != new {
                        tally.differs("PAT0", || {
                            format!("{label} {} slot {slot} frame {frame}: {old:?} {new:?}", text(name))
                        });
                    }
                }
            }
        }
    }
}

fn srt0(label: &str, archive: &Archive<'_>, tally: &mut Tally) {
    for name in archive.srt0_names() {
        let clip = archive.load_srt0(name).unwrap().unwrap();
        tally.add("SRT0", "clips");
        let mode = MatrixMode::from_word(clip.matrix_mode).unwrap();
        for material in &clip.materials {
            for frame in halves(clip.frame_count) {
                let old = match archive.sample_srt0(name, &material.name, frame, 3) {
                    Ok(old) => old.unwrap().1,
                    Err(error) => {
                        tally.add("SRT0", format!("old refused: {error:?}"));
                        break;
                    }
                };
                for (slot, (old, new)) in old.iter().zip(&material.textures).enumerate() {
                    let new = new.as_ref().map(|matrix| {
                        let v = matrix.sample(frame);
                        let rotation = (matrix.flags & 4 == 0).then_some(v.rotation);
                        matrix_from_axes(matrix.flags, mode, v.scale, rotation, v.translation)
                    });
                    if old.is_none() && new.is_none() {
                        continue;
                    }
                    tally.add("SRT0", "samples compared");
                    let bits = |m: &[[f32; 4]; 3]| m.map(|row| row.map(f32::to_bits));
                    let new = new.map(|m| m.unwrap());
                    if old.as_ref().map(bits) != new.as_ref().map(bits) {
                        let error = match (old, &new) {
                            (Some(a), Some(b)) => a
                                .as_flattened()
                                .iter()
                                .zip(b.as_flattened())
                                .map(|(a, b)| (a - b).abs())
                                .fold(0.0, f32::max),
                            _ => f32::INFINITY,
                        };
                        if error > 1e-4 {
                            tally.add("SRT0", "samples that differ by over 1e-4");
                        }
                        tally.differs("SRT0", || {
                            format!("{label} {} slot {slot} frame {frame}: {old:?} {new:?}", text(name))
                        });
                    }
                }
            }
        }
    }
}

fn vis0(label: &str, archive: &Archive<'_>, tally: &mut Tally) {
    for name in archive.vis0_names() {
        let clip = archive.load_vis0(name).unwrap().unwrap();
        tally.add("VIS0", "clips");
        let mut bound_once = false;
        for model in &archive.models {
            let bound = match archive.bind_mdl0_visibility(name, archive, model.name) {
                Ok(Some(bound)) if !bound.tracks.is_empty() => bound,
                Ok(_) => continue,
                Err(error) => {
                    tally.add("VIS0", format!("old refused: {error:?}"));
                    continue;
                }
            };
            bound_once = true;
            let bones = archive.model_records(model, 0x14, 0xd0).unwrap();
            for frame in 0..bound.frame_count {
                // Two opposite starting states show which nodes are written.
                let mut low = vec![false; bound.node_count];
                let mut high = vec![true; bound.node_count];
                bound.apply(frame, &mut low).unwrap();
                bound.apply(frame, &mut high).unwrap();
                for (id, bone) in bones.iter().enumerate() {
                    let old = (low[id] == high[id]).then_some(low[id]);
                    let new = clip
                        .nodes
                        .iter()
                        .find(|node| *node.name == *bone.name)
                        .map(|node| node.visible.sample(f32::from(frame)));
                    if old.is_none() && new.is_none() {
                        continue;
                    }
                    tally.add("VIS0", "samples compared");
                    if old != new {
                        tally.differs("VIS0", || {
                            format!("{label} {} node {id} frame {frame}: {old:?} {new:?}", text(name))
                        });
                    }
                }
            }
        }
        if !bound_once {
            tally.add("VIS0", "clips no model could bind");
        }
    }
}

#[test]
#[ignore = "needs an extracted game in NSMBW_EXTRACT"]
fn old_and_new_samplers_agree_on_every_clip() {
    let mut tally = Tally::default();
    corpus::each_brres(&mut |label, data| {
        let archive = Archive::parse(data).unwrap();
        clr0(label, &archive, &mut tally);
        pat0(label, &archive, &mut tally);
        srt0(label, &archive, &mut tally);
        vis0(label, &archive, &mut tally);
    });
    for ((kind, what), count) in &tally.counts {
        println!("{kind}: {what}: {count}");
    }
    for example in tally.examples.values() {
        println!("{example}");
    }
    assert!(tally.examples.is_empty(), "the samplers differ");
}
