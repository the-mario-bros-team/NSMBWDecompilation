//! Optional complete extraction check. Counts are for the US revision 2
//! extraction. Unknown files must fail rather than silently reducing coverage.

use super::*;
use std::path::Path;

fn sound_archive(data: &[u8]) -> Result<(), Error> {
    let index = sound_index::Index::parse(data)?;
    let mut counts = [0usize; 5];
    let mut empty = std::collections::BTreeSet::new();
    for group in &index.archive.groups {
        for item in &group.items {
            let Some((file, waves)) = index.group_file(group, item)? else {
                if group.items.last() != Some(item) || !empty.insert(item.file_id) {
                    return Err(Error(format!(
                        "misplaced BRSAR placeholder {}",
                        item.file_id
                    )));
                }
                continue;
            };
            match file.get(..4).unwrap_or_default() {
                b"RWSD" => {
                    brsar::wave_sounds(file)?;
                    counts[0] += 1;
                }
                b"RBNK" => {
                    brsar::instruments(file)?;
                    counts[1] += 1;
                }
                b"RSEQ" => {
                    brsar::sequence(file)?;
                    counts[2] += 1;
                }
                _ => return Err(Error(format!("unknown BRSAR file {}", item.file_id))),
            }
            if !waves.is_empty() {
                counts[3] += 1;
                counts[4] += brsar::waves(waves)?.len();
            }
        }
    }
    // The 87 remaining placements split into real banks and empty group tails.
    // Validate each class before checking the original placement totals.
    assert_eq!((counts[1], empty.len()), (76, 11));
    counts[1] += empty.len();
    assert_eq!(counts, [1, 87, 109, 77, 44519]);
    Ok(())
}

fn asset(name: &str, data: &[u8]) -> Result<(), Error> {
    match name.rsplit('.').next().unwrap_or_default() {
        "brres" | "brtex" => {
            brres::read(data)?;
        }
        "brlan" => {
            brlan::parse(data)?;
        }
        "brlyt" => {
            brlyt::parse(data)?;
        }
        "brfnt" => {
            brfnt::Font::parse(data)?;
        }
        "tpl" => {
            tpl::parse(data)?;
        }
        "bti" => {
            bti::Bti::parse(data)?;
        }
        "bmg" => {
            bmg::Bmg::parse(data)?;
        }
        "bdof" | "bfog" | "blight" | "blmap" => {
            environment::parse(data)?;
        }
        "bwav" => {
            home::speaker(data)?;
        }
        "mid" => {
            home::Sequence::parse(data)?;
        }
        "bin" if name.starts_with("moviedata/") || name.starts_with("moviesound/") => {
            demo::parse(data)?;
        }
        "bin" if name.starts_with("Replay/") => {
            replay::Replay::parse(data)?;
        }
        "bin" if name.ends_with("/staffroll.bin") => {
            staffroll::parse(data)?;
        }
        "breff" => {
            breff::Breff::parse(data)?;
        }
        "breft" => {
            breft::Breft::parse(data)?;
        }
        "brstm" => {
            brstm::parse(data)?;
        }
        "brsar" => sound_archive(data)?,
        "LZ" if name.ends_with(".rel.LZ") => {
            let bytes = gx::nintendo_lz::decode(data, EXPANSION_LIMIT)
                .map_err(|e| Error(format!("REL compression: {e:?}")))?;
            rel::Rel::parse(&bytes)?;
        }
        "csv" if name.starts_with("HomeButton2/") => {
            home::messages(data)?;
        }
        "txt" if name == "HomeButton2/config.txt" => {
            home::Config::parse(data)?;
        }
        "str" if name == "WIIMJ2DNP.str" => {
            rel_names::parse(data)?;
        }
        _ if name.starts_with("COPYDATE_") || name.starts_with("REV_INFO_") => {
            build_marker::parse(name, data)?;
        }
        _ => return Err(Error(format!("unhandled file {name}"))),
    }
    Ok(())
}

fn archive(name: &str, data: Vec<u8>) -> Result<usize, Error> {
    let members = archive_files(data.clone())?;
    let count = members.len();
    if let Some(file) = name.strip_prefix("Stage/Texture/") {
        let set = tileset::Tileset::from_members(file.trim_end_matches(".arc"), members)?;
        assert!(set.other.is_empty(), "{name}: {:?}", set.other);
    } else if name.starts_with("Stage/") {
        let stage = course::Stage::parse(data)?;
        assert!(stage.other.is_empty(), "{name}: {:?}", stage.other);
    } else if name == "WorldMap/RouteInfo.arc" {
        assert_eq!(worldmap::route_info(data)?.len() * 2, count);
    } else if name == "WorldMap/CollectionCoinCourseSort.arc" {
        worldmap::coin_order(data)?;
        assert_eq!(count, 1);
    } else {
        let pcm = members.iter().find(|(path, _)| path.ends_with(".pcm"));
        let mut bank_read = false;
        for (path, bytes) in &members {
            let path = path.trim_start_matches("./");
            if path.ends_with(".wt") {
                let bank = home::Bank::parse(bytes)?;
                let (_, samples) = pcm.ok_or_else(|| Error("missing PCM".into()))?;
                assert!(bank.samples.iter().all(|s| s.data(samples).is_some()));
                bank_read = true;
            } else if !path.ends_with(".pcm") {
                asset(path, bytes).map_err(|e| Error(format!("{path}: {e}")))?;
            }
        }
        assert_eq!(bank_read, pcm.is_some());
    }
    Ok(count)
}

#[test]
fn every_disc_file_and_member_has_a_reader() {
    fn visit(root: &Path, dir: &Path, totals: &mut [usize; 4]) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, totals);
                continue;
            }
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = std::fs::read(&path).unwrap();
            totals[0] += 1;
            if name.ends_with(".arc") {
                totals[1] += 1;
                totals[2] += archive(&name, bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            } else if name == "opening.bnr" {
                let opening = banner::parse(&bytes).unwrap();
                for (path, data) in opening.banner.iter().chain(&opening.icon) {
                    asset(path, data).unwrap_or_else(|e| panic!("{path}: {e}"));
                    totals[3] += 1;
                }
            } else {
                asset(&name, &bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            }
        }
    }
    let Some(root) = retail_files() else { return };
    let mut totals = [0; 4];
    visit(&root, &root, &mut totals);
    assert_eq!(totals, [1184, 820, 2933, 51]);
}
