//! Reads every stage archive and message file under an extracted disc's
//! `DATA/files` and reports what did not parse or is not explained.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use game_files::bmg::{Bmg, Piece};
use game_files::course::{Stage, StageFile};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[derive(Default)]
struct Totals(BTreeMap<String, u64>);

impl Totals {
    fn add(&mut self, what: &str, n: usize) {
        *self.0.entry(what.to_string()).or_default() += n as u64;
    }
}

/// Cross-checks between blocks: each counts what does not hold.
fn check_file(file: &StageFile, t: &mut Totals) {
    let c = &file.course;
    t.add("course files", 1);
    t.add("objects", c.objects.len());
    t.add("entrances", c.entrances.len());
    t.add("areas", c.areas.len());
    t.add("records in block 10", c.block10.len());
    t.add(
        "records in block 11 (never seen filled if 0)",
        c.scroll_areas.len(),
    );
    t.add("records in blocks 12 / 13", c.runs.len() + c.nodes.len());
    let inside = |id: u8, x: u16, y: u16| {
        c.areas.iter().any(|a| {
            let near = |v: u16, lo: u16, len: u16| {
                i32::from(v) >= i32::from(lo) - 256
                    && i32::from(v) < i32::from(lo) + i32::from(len) + 256
            };
            a.id == id && near(x, a.x, a.width) && near(y, a.y, a.height)
        })
    };
    t.add(
        "odd: object outside its area",
        c.objects
            .iter()
            .filter(|o| !inside(o.area, o.x, o.y))
            .count(),
    );
    t.add(
        "odd: entrance outside its area",
        c.entrances
            .iter()
            .filter(|e| !inside(e.area, e.x, e.y))
            .count(),
    );
    let used: BTreeSet<u16> = c.objects.iter().map(|o| o.kind).collect();
    let listed: BTreeSet<u16> = c.object_kinds.iter().map(|k| k.kind).collect();
    t.add(
        "odd: object kind list differs from the objects",
        usize::from(used != listed),
    );
    let mut covered: Vec<usize> = c
        .runs
        .iter()
        .flat_map(|r| usize::from(r.first)..usize::from(r.first) + usize::from(r.count))
        .collect();
    covered.sort_unstable();
    t.add(
        "odd: runs do not tile block 13",
        usize::from(!covered.into_iter().eq(0..c.nodes.len())),
    );
    for (limit, list) in [(true, &c.backgrounds_a), (false, &c.backgrounds_b)] {
        for area in &c.areas {
            let id = if limit {
                area.background_a
            } else {
                area.background_b
            };
            t.add(
                "odd: area names a missing background",
                usize::from(!list.iter().any(|b| b.id == u16::from(id))),
            );
        }
    }
    for tile in file.layers.iter().flatten().flatten() {
        t.add("tile records", 1);
        t.add(
            "odd: tile bits 10-11 set",
            usize::from(tile.unk_0 & 0x0c00 != 0),
        );
        t.add(
            "odd: tile from an empty tileset slot",
            usize::from(tile.tileset() > 3 || c.tileset(tile.tileset()).is_empty()),
        );
        let cell = |v: u16| v.saturating_mul(16);
        let placed = c.areas.iter().any(|a| {
            cell(tile.x) < a.x.saturating_add(a.width)
                && cell(tile.x.saturating_add(tile.width)) > a.x
                && cell(tile.y) < a.y.saturating_add(a.height)
                && cell(tile.y.saturating_add(tile.height)) > a.y
        });
        t.add("tile records outside every area", usize::from(!placed));
    }
    t.add("tile layer files", file.layers.iter().flatten().count());
}

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("usage: check <DATA/files>"));
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    paths.sort();
    let mut t = Totals::default();
    let mut failures = Vec::new();
    for path in paths {
        let name = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let stage = name.starts_with("Stage/")
            && !name.starts_with("Stage/Texture/")
            && name.ends_with(".arc");
        let message = name.ends_with("Message.arc") || name.ends_with(".bmg");
        if !stage && !message {
            continue;
        }
        let data = std::fs::read(&path).expect("read");
        if stage {
            t.add("stage archives", 1);
            match Stage::parse(data) {
                Ok(stage) => {
                    t.add("stage archives parsed", 1);
                    t.add("unread members of stage archives", stage.other.len());
                    stage.files.iter().for_each(|f| check_file(f, &mut t));
                }
                Err(e) => failures.push(format!("{name}: {e}")),
            }
            continue;
        }
        let members = if name.ends_with(".bmg") {
            Ok(vec![(String::new(), data)])
        } else {
            game_files::archive_files(data)
        };
        match members {
            Ok(members) => {
                for (member, data) in members {
                    if !(member.is_empty() || member.ends_with(".bmg")) {
                        t.add("unread members of message archives", 1);
                        continue;
                    }
                    t.add("message files", 1);
                    match Bmg::parse(&data) {
                        Ok(bmg) => {
                            t.add("message files parsed", 1);
                            t.add("messages", bmg.messages.len());
                            t.add("unread message sections", bmg.other.len());
                            let ids: BTreeSet<u32> = bmg.messages.iter().map(|m| m.id).collect();
                            t.add("odd: duplicate message ids", bmg.messages.len() - ids.len());
                            let tags = bmg.messages.iter().flat_map(|m| &m.text);
                            t.add(
                                "message tags",
                                tags.filter(|p| matches!(p, Piece::Tag { .. })).count(),
                            );
                        }
                        Err(e) => failures.push(format!("{name}:{member}: {e}")),
                    }
                }
            }
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }
    for (what, n) in &t.0 {
        println!("{n:>8}  {what}");
    }
    println!("{:>8}  failures", failures.len());
    failures.iter().take(10).for_each(|f| println!("  {f}"));
}
