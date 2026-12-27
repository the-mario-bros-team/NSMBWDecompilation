//! Read-only retail disc inventory and completeness checks.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use nod::{Disc, Fst, Node, PartitionKind};

use super::{identify, Found, Identity, Level, Report};

pub fn check_health(path: &Path) -> Report {
    let mut report = Report::default();
    let result = if disc_image::is_image(path) {
        image_health(path, &mut report)
    } else {
        extracted_health(path, &mut report)
    };
    report.error = result.err();
    report.passed =
        report.error.is_none() && report.lines.iter().all(|(level, _)| *level == Level::Ok);
    report
}

pub fn is_retail(found: &Found) -> bool {
    match found.id.as_str() {
        "SMNE01" | "SMNP01" | "SMNJ01" => matches!(found.revision, 1 | 2),
        "SMNK01" | "SMNW01" => true,
        _ => false,
    }
}

fn check_retail(found: &Found, report: &mut Report) -> Result<(), String> {
    report.identity = Some(Identity {
        id: found.id.clone(),
        region: found.region(),
        revision: found.revision,
    });
    let title = found.describe();
    if !is_retail(found) {
        return Err(format!(
            "{title} is an unsupported retail game or revision."
        ));
    }
    report.lines.push((Level::Ok, title));
    Ok(())
}

fn extracted_health(path: &Path, report: &mut Report) -> Result<(), String> {
    let found = identify(path)?;
    check_retail(&found, report)?;
    let sys = found.root.join("sys");
    for (name, minimum) in [
        ("main.dol", 0x100),
        ("bi2.bin", nod::BI2_SIZE as u64),
        ("apploader.img", 32),
    ] {
        let path = sys.join(name);
        let result = fs::metadata(path);
        let line = match result {
            Ok(meta) if meta.is_file() && meta.len() >= minimum => {
                (Level::Ok, format!("sys/{name}"))
            }
            Ok(_) => (Level::Fail, format!("sys/{name} is incomplete")),
            Err(error) => (Level::Fail, format!("sys/{name}: {error}")),
        };
        report.lines.push(line);
    }
    let bytes = fs::read(sys.join("fst.bin")).map_err(|e| format!("sys/fst.bin: {e}"))?;
    let fst = Fst::new(&bytes).map_err(|e| format!("sys/fst.bin: {e}"))?;
    let root = found.root.join("files");
    inspect_fst(&fst, report, |relative, node| {
        let meta = fs::symlink_metadata(root.join(relative)).map_err(|e| e.to_string())?;
        if meta.is_file() && meta.len() == node.length() {
            Ok(())
        } else {
            Err(format!(
                "expected a {}-byte file, found {} bytes",
                node.length(),
                meta.len()
            ))
        }
    })
}

fn image_health(path: &Path, report: &mut Report) -> Result<(), String> {
    let disc = Disc::new(path).map_err(|e| format!("The image cannot be read: {e}"))?;
    let header = disc.header();
    if !header.is_wii() {
        return Err("The image needs a Wii disc header.".into());
    }
    let found = Found {
        root: path.to_path_buf(),
        id: header.game_id_str().to_string(),
        revision: header.disc_version,
    };
    check_retail(&found, report)?;
    let mut partition = disc
        .open_partition_kind(PartitionKind::Data)
        .map_err(|e| format!("Game partition: {e}"))?;
    let meta = partition
        .meta()
        .map_err(|e| format!("Game partition metadata: {e}"))?;
    if meta.header().game_id_str() != found.id || meta.header().disc_version != found.revision {
        return Err("The disc and game partition headers disagree.".into());
    }
    if meta.raw_dol.len() < 0x100 || meta.raw_apploader.len() < 32 {
        return Err("The game partition has incomplete system files.".into());
    }
    let fst = meta.fst().map_err(|e| format!("Image file table: {e}"))?;
    inspect_fst(&fst, report, |_, node| {
        if node.length() == 0 {
            return Ok(());
        }
        let mut file = partition.open_file(node).map_err(|e| e.to_string())?;
        // Check the tail is readable from the image, without extracting it.
        file.seek(SeekFrom::End(-1))
            .and_then(|_| file.read_exact(&mut [0]))
            .map_err(|e| e.to_string())
    })
}

const GROUPS: [&str; 5] = [
    "stage archives",
    "BRSAR sound archives",
    "BRSTM streams",
    "layout assets",
    "message archives",
];

fn asset_group(path: &Path) -> Option<usize> {
    let ext = path.extension()?.as_encoded_bytes();
    let in_dir = |name: &str| {
        path.parent().is_some_and(|parent| {
            parent
                .components()
                .any(|part| part.as_os_str().eq_ignore_ascii_case(name))
        })
    };
    if ext.eq_ignore_ascii_case(b"arc") && in_dir("Stage") && !in_dir("Texture") {
        Some(0)
    } else if ext.eq_ignore_ascii_case(b"brsar") && in_dir("Sound") {
        Some(1)
    } else if ext.eq_ignore_ascii_case(b"brstm") && in_dir("Sound") {
        Some(2)
    } else if ext.eq_ignore_ascii_case(b"brlyt")
        || ext.eq_ignore_ascii_case(b"arc") && in_dir("Layout")
    {
        Some(3)
    } else if ext.eq_ignore_ascii_case(b"bmg")
        || ext.eq_ignore_ascii_case(b"arc") && in_dir("Message")
    {
        Some(4)
    } else {
        None
    }
}

fn inspect_fst(
    fst: &Fst<'_>,
    report: &mut Report,
    mut check: impl FnMut(&Path, Node) -> Result<(), String>,
) -> Result<(), String> {
    if !fst
        .nodes
        .first()
        .is_some_and(|root| root.is_dir() && root.offset(true) == 0)
    {
        return Err("The file table has an invalid root.".into());
    }
    let mut folders = vec![(0usize, fst.nodes.len(), PathBuf::new())];
    let mut groups = [0usize; GROUPS.len()];
    let mut checked = 0;
    let mut bad = 0;
    for (index, node, name) in fst.iter() {
        while folders.len() > 1 && index == folders.last().unwrap().1 {
            folders.pop();
        }
        let (parent_index, end, parent) = folders.last().unwrap();
        let name = name?;
        if name.is_empty() || matches!(name.as_ref(), "." | "..") || name.contains(['/', '\\', ':'])
        {
            return Err(format!("Invalid name in file table entry {index}."));
        }
        let path = parent.join(name.as_ref());
        if node.is_dir() {
            let child_end = node.length() as usize;
            if child_end <= index || child_end > *end || node.offset(true) != *parent_index as u64 {
                return Err(format!("Invalid directory extent for {}.", path.display()));
            }
            folders.push((index, child_end, path));
        } else if node.is_file() {
            checked += 1;
            match check(&path, node) {
                Ok(()) => {
                    if let Some(group) = asset_group(&path).filter(|_| node.length() != 0) {
                        groups[group] += 1;
                    }
                }
                Err(error) => {
                    bad += 1;
                    if bad <= 5 {
                        report
                            .lines
                            .push((Level::Fail, format!("{}: {error}", path.display())));
                    }
                }
            }
        } else {
            return Err(format!("Invalid node type in file table entry {index}."));
        }
    }
    report.lines.push((
        if bad == 0 { Level::Ok } else { Level::Fail },
        format!("File table: {checked} files checked, {bad} incomplete"),
    ));
    for (name, count) in GROUPS.into_iter().zip(groups) {
        report.asset_counts.insert(name, count);
        report.lines.push((
            if count == 0 { Level::Fail } else { Level::Ok },
            format!("{name}: {count}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [&str; 5] = [
        "Stage/01-01.arc",
        "Sound/game.brsar",
        "Sound/stream/track.brstm",
        "Layout/menu.arc",
        "Message/Message.arc",
    ];

    fn table() -> Vec<u8> {
        let nodes = [
            (true, "", 0, 11),
            (true, "Stage", 0, 3),
            (false, "01-01.arc", 0, 8),
            (true, "Sound", 0, 7),
            (false, "game.brsar", 0, 8),
            (true, "stream", 3, 7),
            (false, "track.brstm", 0, 8),
            (true, "Layout", 0, 9),
            (false, "menu.arc", 0, 8),
            (true, "Message", 0, 11),
            (false, "Message.arc", 0, 8),
        ];
        let mut table = Vec::new();
        let mut names = Vec::new();
        for (dir, name, offset, end) in nodes {
            let tag = (u32::from(dir) << 24) | names.len() as u32;
            table.extend(tag.to_be_bytes());
            table.extend(u32::to_be_bytes(offset));
            table.extend(u32::to_be_bytes(end));
            names.extend(name.bytes().chain([0]));
        }
        table.extend(names);
        table
    }

    #[test]
    fn retail_extraction_checks_identity_asset_groups_and_missing_files() {
        let root = std::env::temp_dir().join(format!("nsmbw-disc-health-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let sys = root.join("sys");
        fs::create_dir(&sys).unwrap();
        let mut boot = [0; 0x440];
        boot[..6].copy_from_slice(b"SMNP01");
        boot[7] = 2;
        boot[0x18..0x1c].copy_from_slice(&nod::WII_MAGIC);
        fs::write(sys.join("boot.bin"), boot).unwrap();
        fs::write(sys.join("fst.bin"), table()).unwrap();
        fs::write(sys.join("main.dol"), [0; 0x100]).unwrap();
        fs::write(sys.join("bi2.bin"), [0; nod::BI2_SIZE]).unwrap();
        fs::write(sys.join("apploader.img"), [0; 32]).unwrap();
        for name in FILES {
            let path = root.join("files").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, [0; 8]).unwrap();
        }
        let clean = check_health(&root);
        let selected = super::super::check_selection(&identify(&root).unwrap(), || None);
        assert!(selected.verdict.is_ok());
        assert!(selected.report.unwrap().lines[0]
            .1
            .starts_with("Disc health passed"));
        let message = root.join("files").join(FILES[4]);
        fs::remove_file(&message).unwrap();
        let missing = check_health(&root);
        let selected = super::super::check_selection(&identify(&root).unwrap(), || {
            panic!("unhealthy disc must stop selection")
        });
        assert!(selected.verdict.is_err());
        assert_eq!(selected.report.unwrap(), missing);
        let stream = root.join("files").join(FILES[2]);
        fs::write(&message, [0; 8]).unwrap();
        fs::write(&stream, [0; 4]).unwrap();
        let truncated = check_health(&root);
        for name in FILES {
            fs::remove_file(root.join("files").join(name)).unwrap();
        }
        for name in ["Stage", "Sound/stream", "Sound", "Layout", "Message"] {
            fs::remove_dir(root.join("files").join(name)).unwrap();
        }
        fs::remove_dir(root.join("files")).unwrap();
        for name in [
            "boot.bin",
            "fst.bin",
            "main.dol",
            "bi2.bin",
            "apploader.img",
        ] {
            fs::remove_file(sys.join(name)).unwrap();
        }
        fs::remove_dir(sys).unwrap();
        fs::remove_dir(root).unwrap();
        assert!(clean.passed, "{clean:?}");
        assert!(clean
            .lines
            .iter()
            .any(|(_, text)| text == "SMNP01, Europe, revision 2"));
        assert!(!missing.passed);
        assert!(missing
            .lines
            .contains(&(Level::Fail, "message archives: 0".into())));
        assert!(!truncated.passed);
        assert!(truncated
            .lines
            .contains(&(Level::Fail, "BRSTM streams: 0".into())));
    }

    #[test]
    fn image_inventory_rejects_bad_directory_bounds_and_failed_extent_reads() {
        let clean = table();
        let fst = Fst::new(&clean).unwrap();
        let mut report = Report::default();
        inspect_fst(&fst, &mut report, |path, _| {
            if path.ends_with("track.brstm") {
                Err("unreadable image extent".into())
            } else {
                Ok(())
            }
        })
        .unwrap();
        assert!(
            report
                .lines
                .iter()
                .any(|(level, text)| *level == Level::Fail
                    && text.contains("unreadable image extent"))
        );
        let mut bad = clean;
        bad[20..24].copy_from_slice(&12u32.to_be_bytes()); // Stage cannot extend past the root.
        let fst = Fst::new(&bad).unwrap();
        assert!(inspect_fst(&fst, &mut Report::default(), |_, _| Ok(()))
            .unwrap_err()
            .contains("Invalid directory extent"));
    }
}
