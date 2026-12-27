//! Rank course sprite types across a disc or a selection of Stage archives.

use game_files::course::Stage;
use game_files::profiles::{Profiles, SpriteProfiles};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let files = PathBuf::from(
        args.next()
            .ok_or("usage: check_profiles <DATA/files> [01-01.arc ...]")?,
    );
    let dol = fs::read(files.join("../sys/main.dol"))?;
    let ids = SpriteProfiles::parse(&dol)?;
    let profiles = Profiles::parse(&dol)?;
    let stage = files.join("Stage");
    let mut paths: Vec<_> = args.map(|name| stage.join(name)).collect();
    if paths.is_empty() {
        for entry in fs::read_dir(stage)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "arc") {
                paths.push(path);
            }
        }
        paths.sort();
    }
    if paths.is_empty() {
        return Err("no stage archives found".into());
    }

    let mut counts = BTreeMap::new();
    let mut areas = 0;
    for path in &paths {
        for area in Stage::parse(fs::read(path)?)?.files {
            areas += 1;
            for object in area.course.objects {
                let id = ids
                    .get(object.kind)
                    .ok_or_else(|| format!("{} unknown sprite {}", path.display(), object.kind))?;
                let spawn = profiles.resolve(object)?;
                if id != spawn.sprite.profile || id.is_dummy() {
                    return Err(format!(
                        "{} invalid profile for sprite {}",
                        path.display(),
                        object.kind
                    )
                    .into());
                }
                *counts.entry(object.kind).or_insert(0usize) += 1;
            }
        }
    }
    println!(
        "{} stages, {areas} areas, {} placements, {} kinds",
        paths.len(),
        counts.values().sum::<usize>(),
        counts.len()
    );
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(kind, n)| (std::cmp::Reverse(n), kind));
    println!("sprite\tcount\tprofile\tname");
    for (kind, n) in ranked.into_iter().take(40) {
        let id = ids.get(kind).ok_or("unknown sprite")?;
        let name = profiles.name(id).ok_or("unknown profile")?;
        println!("{kind}\t{n}\t{}\t{name}", id.0);
    }
    Ok(())
}
