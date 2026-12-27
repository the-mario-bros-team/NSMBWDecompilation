//! Reads every sound archive and font under an extracted disc's `DATA/files`,
//! loose or inside an archive, and reports what does not fit.
//! `cargo run -p game-files --example check_sound_font -- <DATA/files>`

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use game_files::brfnt::Font;
use game_files::brsar::{self, SoundArchive, SoundKind};

#[derive(Default)]
struct Report {
    totals: BTreeMap<String, usize>,
    problems: Vec<String>,
}

impl Report {
    fn add(&mut self, what: &str, n: usize) {
        *self.totals.entry(what.to_string()).or_default() += n;
    }
    fn expect(&mut self, ok: bool, what: impl FnOnce() -> String) {
        if !ok {
            self.problems.push(what());
        }
    }
}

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

fn check_font(name: &str, data: &[u8], r: &mut Report) {
    let font = match Font::parse(data) {
        Ok(f) => f,
        Err(e) => return r.problems.push(format!("{name}: {e}")),
    };
    r.add("fonts", 1);
    r.add("font sheets", font.sheets.len());
    r.add("mapped characters", font.map.len());
    let beyond = font
        .map
        .values()
        .filter(|&&g| font.cell(g).is_none())
        .count();
    r.expect(beyond == 0, || {
        format!("{name}: {beyond} characters map past the sheets")
    });
    let (w, h) = (u32::from(font.sheet_width), u32::from(font.sheet_height));
    let fits = u32::from(font.cells_per_row) * (u32::from(font.cell_width) + 1) <= w
        && u32::from(font.rows_per_sheet) * (u32::from(font.cell_height) + 1) <= h;
    r.expect(fits, || format!("{name}: cells do not fit a {w}x{h} sheet"));
    // I4 and CMPR hold half a byte per texel, RGBA8 four.
    let bits = [4, 8, 8, 16, 16, 16, 32];
    let size = bits
        .get(usize::from(font.sheet_format))
        .map(|b| w as usize * h as usize * b / 8);
    let odd = font.sheets.iter().filter(|s| Some(s.len()) != size).count();
    r.expect(odd == 0, || {
        format!(
            "{name}: {odd} sheets of format {} have another size",
            font.sheet_format
        )
    });
}

fn check_sounds(
    name: &str,
    data: &[u8],
    folder: &Path,
    r: &mut Report,
) -> Result<(), game_files::Error> {
    let a = SoundArchive::parse(data)?;
    r.add("sound archives", 1);
    r.add("names", a.names.len());
    r.add("sounds", a.sounds.len());
    r.add("banks", a.banks.len());
    r.add("players", a.players.len());
    r.add("files", a.files.len());
    r.add("groups", a.groups.len());

    // Every group item: the file's size and the file's own header.
    let mut seen = BTreeSet::new();
    // Banks share wave archives: count each once.
    let mut archives = BTreeSet::new();
    let mut sequences = BTreeMap::new();
    let mut wave_sounds = BTreeMap::new();
    let mut banks = BTreeMap::new();
    for (group_index, group) in a.groups.iter().enumerate() {
        for item in &group.items {
            let id = item.file_id;
            r.add("group items", 1);
            let Some(entry) = a.files.get(id as usize) else {
                r.problems.push(format!("group item names file {id}"));
                continue;
            };
            if item.size == 0 {
                r.add("empty group items", 1);
                r.expect(entry.size == 0, || {
                    format!("file {id}: empty in group {group_index} only")
                });
                continue;
            }
            // A later group may hold the same file with fewer waves.
            let listed = entry
                .positions
                .first()
                .is_some_and(|p| p.group as usize == group_index);
            r.expect(
                entry.size == item.size && (!listed || entry.wave_size == item.wave_size),
                || format!("file {id}: sizes differ between the file and group tables"),
            );
            let (file, wave_data) = a.item_data(group, item)?;
            let found = if wave_data.is_empty() {
                Vec::new()
            } else {
                brsar::waves(wave_data)?
            };
            let first = seen.insert(id);
            let magic = file.get(..4).unwrap_or(&[]);
            let mut used = Vec::new();
            match magic {
                b"RWSD" => {
                    let list = brsar::wave_sounds(file)?;
                    for w in &list {
                        used.extend(w.notes.iter().map(|n| n.wave));
                        let bad = w
                            .tracks
                            .iter()
                            .flatten()
                            .filter(|e| e.note as usize >= w.notes.len())
                            .count();
                        r.expect(bad == 0, || {
                            format!("file {id}: {bad} note events name no note")
                        });
                    }
                    wave_sounds.insert(id, list.len());
                    if first {
                        r.add("RWSD files", 1);
                        r.add("wave sounds", list.len());
                    }
                }
                b"RBNK" => {
                    let list = brsar::instruments(file)?;
                    let mut notes = Vec::new();
                    list.iter().for_each(|i| i.notes(&mut notes));
                    used.extend(notes.iter().map(|n| n.wave));
                    banks.insert(id, ());
                    if first {
                        r.add("RBNK files", 1);
                        r.add("instrument notes", notes.len());
                    }
                }
                b"RSEQ" => {
                    let s = brsar::sequence(file)?;
                    let bad = s
                        .labels
                        .iter()
                        .filter(|l| l.1 as usize >= s.commands.len())
                        .count();
                    r.expect(bad == 0, || {
                        format!("file {id}: {bad} labels past the commands")
                    });
                    if first {
                        r.add("RSEQ files", 1);
                        r.add("sequence labels", s.labels.len());
                    }
                    sequences.insert(id, s.commands.len());
                }
                other => r
                    .problems
                    .push(format!("file {id}: unknown kind {other:x?}")),
            }
            let bad = used
                .iter()
                .filter(|&&w| w >= 0 && w as usize >= found.len())
                .count();
            r.expect(bad == 0, || {
                format!("file {id}: {bad} notes past its {} waves", found.len())
            });
            if !wave_data.is_empty() && archives.insert((wave_data.as_ptr(), wave_data.len())) {
                r.add("wave archives", 1);
                r.add("waves", found.len());
                for w in &found {
                    r.add(
                        ["waves PCM8", "waves PCM16", "waves ADPCM"][usize::from(w.format)],
                        1,
                    );
                }
            }
        }
    }

    let mut streams = BTreeSet::new();
    for (i, s) in a.sounds.iter().enumerate() {
        let Some(file) = a.files.get(s.file_id as usize) else {
            r.problems.push(format!("sound {i}: file {}", s.file_id));
            continue;
        };
        r.expect((s.player_id as usize) < a.players.len(), || {
            format!("sound {i}: player {}", s.player_id)
        });
        match s.kind {
            SoundKind::Stream => {
                r.add("stream sounds", 1);
                match &file.external_path {
                    Some(p) => {
                        streams.insert(p.clone());
                    }
                    None => r.problems.push(format!("sound {i}: stream without a path")),
                }
            }
            SoundKind::Wave { index, .. } => {
                r.add("wave-kind sounds", 1);
                let n = wave_sounds.get(&s.file_id).copied().unwrap_or(0);
                r.expect((index as usize) < n, || {
                    format!("sound {i}: wave sound {index} of {n}")
                });
            }
            SoundKind::Sequence {
                data_offset,
                bank_id,
                ..
            } => {
                r.add("sequence sounds", 1);
                let n = sequences.get(&s.file_id).copied().unwrap_or(0);
                r.expect((data_offset as usize) < n, || {
                    format!("sound {i}: offset {data_offset} of {n}")
                });
                let bank = a.banks.get(bank_id as usize);
                r.expect(bank.is_some_and(|b| banks.contains_key(&b.file_id)), || {
                    format!("sound {i}: bank {bank_id}")
                });
            }
        }
    }
    r.add("stream paths", streams.len());
    for path in streams {
        r.expect(folder.join(&path).is_file(), || {
            format!("{name}: stream {path} is missing")
        });
    }
    Ok(())
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: check_sound_font <DATA/files>"),
    );
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    paths.sort();
    let mut r = Report::default();
    let mut distinct = BTreeSet::new();
    for path in paths {
        let name = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let lower = name.to_ascii_lowercase();
        if !(lower.ends_with(".arc") || lower.ends_with(".brfnt") || lower.ends_with(".brsar")) {
            continue;
        }
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(e) => {
                r.problems.push(format!("{name}: {e}"));
                continue;
            }
        };
        let files = if lower.ends_with(".arc") {
            match game_files::archive_files(data) {
                Ok(f) => f
                    .into_iter()
                    .map(|(inner, d)| (format!("{name}:{inner}"), d))
                    .collect(),
                Err(e) => {
                    r.add(&format!("archives not read ({e})"), 1);
                    continue;
                }
            }
        } else {
            vec![(name, data)]
        };
        for (name, data) in files {
            if data.starts_with(b"RFNT") {
                distinct.insert(data.clone());
                check_font(&name, &data, &mut r);
            } else if data.starts_with(b"RSAR") {
                if let Err(e) = check_sounds(&name, &data, path.parent().unwrap_or(&root), &mut r) {
                    r.problems.push(format!("{name}: {e}"));
                }
            }
        }
    }
    r.add("fonts with distinct contents", distinct.len());
    for (what, n) in &r.totals {
        println!("{what}: {n}");
    }
    println!("problems: {}", r.problems.len());
    for p in r.problems.iter().take(40) {
        println!("  {p}");
    }
}
