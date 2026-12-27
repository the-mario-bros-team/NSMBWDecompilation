//! Reads every tileset of an extracted disc's `DATA/files`, then checks each
//! course's tile records against the objects of the tilesets it names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use game_files::course::Stage;
use game_files::tileset::{flag, tile_rgba, Tileset, TILES, TILE_PIXELS};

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

/// Decodes every image. A tile's border repeats its edge pixels, so counting
/// how often it does checks that the cells are cut at the right places.
fn check_images(set: &Tileset, t: &mut BTreeMap<&str, usize>) {
    let image = set.rgba();
    for n in 0..TILES {
        let tile = tile_rgba(&image, n);
        if tile.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            continue;
        }
        *t.entry("visible tiles").or_default() += 1;
        let left = n % 32 * 32 + 4;
        let top = n / 32 * 32 + 4;
        for i in 0..TILE_PIXELS {
            let at = |x: usize, y: usize| &image[(y * 1024 + x) * 4..][..4];
            for (outside, inside) in [
                (at(left - 1, top + i), at(left, top + i)),
                (at(left + 24, top + i), at(left + 23, top + i)),
                (at(left + i, top - 1), at(left + i, top)),
                (at(left + i, top + 24), at(left + i, top + 23)),
            ] {
                *t.entry("edge pixels of visible tiles").or_default() += 1;
                *t.entry("edge pixels repeated in the border").or_default() +=
                    usize::from(outside == inside);
            }
        }
    }
    for animation in &set.animations {
        for i in 0..animation.frame_count() {
            *t.entry("animation frames decoded").or_default() +=
                usize::from(animation.frame_rgba(i).is_some());
        }
    }
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: check_tilesets <DATA/files>"),
    );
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
                        *t.entry("odd: plain object wider than its width")
                            .or_default() += usize::from(widest > usize::from(o.width));
                    }
                    // `Pa<slot>_...`: a drawn tile comes from the archive's own slot.
                    let slot = name.as_bytes()[2] - b'0';
                    let tiles = o.rows.iter().flat_map(|r| &r.tiles);
                    *t.entry("odd: tile of another slot").or_default() += tiles
                        .filter(|x| (x.tile, x.unk_2) != (0, 0) && x.slot() != slot)
                        .count();
                }
                check_images(&set, &mut t);
                for (what, bit) in [
                    ("flag: question block tiles", flag::QUESTION_BLOCK),
                    ("flag: breakable block tiles", flag::BREAKABLE_BLOCK),
                    ("flag: floor slope tiles", flag::FLOOR_SLOPE),
                    ("flag: ceiling slope tiles", flag::CEILING_SLOPE),
                    ("flag: climbable tiles", flag::CLIMBABLE),
                    ("flag: damage tiles", flag::DAMAGE),
                    ("flag: pipe tiles", flag::PIPE),
                ] {
                    *t.entry(what).or_default() +=
                        set.collision.iter().filter(|c| c.flags & bit != 0).count();
                }
                // Tiles 0x30 and 0x31 of slot 0 are the ones the game animates
                // as `block` and `hatena`.
                if name.starts_with("Pa0_") {
                    *t.entry("odd: tile 0x30 not breakable").or_default() +=
                        usize::from(set.collision[0x30].flags & flag::BREAKABLE_BLOCK == 0);
                    *t.entry("odd: tile 0x31 not a question block").or_default() +=
                        usize::from(set.collision[0x31].flags & flag::QUESTION_BLOCK == 0);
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
                let known = sets
                    .get(&set)
                    .is_some_and(|s| usize::from(tile.object()) < s.objects.len());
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
    failures
        .iter()
        .chain(&missing)
        .take(20)
        .for_each(|f| println!("  {f}"));
}
