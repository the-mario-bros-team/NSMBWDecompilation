//! Reads every tileset of an extracted disc's `DATA/files`, then checks each
//! course's tile records against the objects of the tilesets it names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use game_files::course::Stage;
use game_files::tileset::Tileset;

/// Name and bytes of every `.arc` directly in a folder.
fn archives(dir: PathBuf) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .expect("folder")
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "arc"))
        .map(|e| {
            let name = e.path().file_stem().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read(e.path()).expect("read"))
        })
        .collect()
}

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("usage: check_tilesets <DATA/files>"));
    let mut t = BTreeMap::<&str, usize>::new();
    let mut failures = Vec::new();
    let mut sets = BTreeMap::new();
    for (name, data) in archives(root.join("Stage/Texture")) {
        *t.entry("tileset archives").or_default() += 1;
        match Tileset::parse(&name, data) {
            Ok(set) => {
                *t.entry("tileset archives parsed").or_default() += 1;
                *t.entry("objects").or_default() += set.objects.len();
                *t.entry("animations").or_default() += set.animations.len();
                *t.entry("unread members").or_default() += set.other.len();
                for o in &set.objects {
                    *t.entry("slope objects").or_default() += usize::from(o.is_slope());
                    *t.entry("odd: rows differ from height").or_default() +=
                        usize::from(o.rows.len() != usize::from(o.height));
                    let widest = o.rows.iter().map(|r| r.tiles.len()).max().unwrap_or(0);
                    if !o.is_slope() {
                        *t.entry("odd: plain object wider than its width").or_default() +=
                            usize::from(widest > usize::from(o.width));
                    }
                    // `Pa<slot>_...`: a drawn tile comes from the archive's own slot.
                    let slot = name.as_bytes()[2] - b'0';
                    let tiles = o.rows.iter().flat_map(|r| &r.tiles);
                    *t.entry("odd: tile of another slot").or_default() += tiles
                        .filter(|x| (x.tile, x.unk_2) != (0, 0) && x.slot() != slot)
                        .count();
                }
                sets.insert(name, set);
            }
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }
    let mut missing = BTreeSet::new();
    for (name, data) in archives(root.join("Stage")) {
        let stage = match Stage::parse(data) {
            Ok(stage) => stage,
            Err(e) => {
                failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        for file in &stage.files {
            for tile in file.layers.iter().flatten().flatten() {
                let set = String::from_utf8_lossy(file.course.tileset(tile.tileset())).into_owned();
                *t.entry("course tile records").or_default() += 1;
                let known = sets.get(&set).is_some_and(|s| usize::from(tile.object()) < s.objects.len());
                *t.entry("odd: record names a missing object").or_default() += usize::from(!known);
                if !known {
                    missing.insert(format!("{name}: {set} object {}", tile.object()));
                }
            }
        }
    }
    for (what, n) in &t {
        println!("{n:>8}  {what}");
    }
    println!("{:>8}  failures", failures.len());
    failures.iter().chain(&missing).take(20).for_each(|f| println!("  {f}"));
}
