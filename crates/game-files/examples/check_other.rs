//! Reads every staff roll, environment, `.bti`, demo and `.csv` file of an
//! extracted disc's `DATA/files`, loose or inside an archive.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use game_files::{bti::Bti, csv, demo, egg, staffroll};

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
struct Totals {
    counts: BTreeMap<String, usize>,
    failures: Vec<String>,
}

impl Totals {
    fn add(&mut self, what: &str, n: usize) {
        *self.counts.entry(what.to_string()).or_default() += n;
    }

    fn file(&mut self, name: &str, data: &[u8]) {
        let lower = name.to_ascii_lowercase();
        let ext = lower.rsplit('.').next().unwrap_or("");
        let kind = match ext {
            "csv" if lower.contains("homebutton2/") => return, // `home::messages`
            "blight" | "blmap" | "bfog" | "bdof" | "bti" | "csv" => ext,
            "bin" if lower.ends_with("/staffroll.bin") => "staff roll",
            "bin" if lower.contains("demodata") || lower.contains("demosound") => "demo table",
            _ => return,
        };
        let read = match kind {
            "staff roll" => staffroll::parse(data).map(|lines| {
                self.add("staff roll lines", lines.len());
            }),
            "demo table" => demo::parse(data).map(|_| ()),
            "bti" => Bti::parse(data).map(|t| {
                let spare = t.data.len() - t.image_size();
                self.add("odd: bytes after a bti image", usize::from(spare != 0));
                self.add(
                    "odd: bti decode size",
                    usize::from(t.rgba().len() != usize::from(t.width) * usize::from(t.height) * 4),
                );
            }),
            "csv" => {
                self.add("csv rows", csv::parse(data).len());
                Ok(())
            }
            _ => egg::parse(data).map(|f| {
                let records = match &f.content {
                    egg::Content::LightMap(textures) => textures.len(),
                    egg::Content::LightSet(set) => set.lights.len(),
                    egg::Content::Fog(fogs) => fogs.len(),
                    egg::Content::DepthOfField(_) => 1,
                };
                self.add("environment records", records);
                self.add(
                    "environment files with bytes past their length",
                    usize::from(!f.rest.is_empty()),
                );
                if !f.rest.is_empty() {
                    let next = egg::parse(&f.rest).is_ok_and(|n| n.rest.is_empty());
                    self.add("odd: those bytes are not a second file", usize::from(!next));
                }
            }),
        };
        self.add(&format!("{kind} files"), 1);
        if let Err(e) = read {
            self.failures.push(format!("{name}: {e}"));
        }
    }
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: check_other <DATA/files>"),
    );
    let mut paths = Vec::new();
    walk(&root, &mut paths);
    paths.sort();
    let mut t = Totals::default();
    for path in paths {
        let name = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let data = std::fs::read(&path).expect("read");
        if name.ends_with(".arc") {
            match game_files::archive_files(data) {
                Ok(members) => members
                    .iter()
                    .for_each(|(m, d)| t.file(&format!("{name}:{m}"), d)),
                Err(e) => t.failures.push(format!("{name}: {e}")),
            }
        } else {
            t.file(&name, &data);
        }
    }
    for (what, n) in &t.counts {
        println!("{n:>8}  {what}");
    }
    println!("{:>8}  failures", t.failures.len());
    t.failures.iter().take(10).for_each(|f| println!("  {f}"));
}
