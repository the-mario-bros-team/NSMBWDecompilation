//! Group individual Replay/*.bin streams into synchronized recordings.
//! The course in the filename is one-based. The first two header bytes
//! contain the same world and course numbers minus one.

use crate::{replay::Replay, Error};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    SuperGuide,
    SuperGuideB,
    HintS,
    HintU,
    HintC,
    HintG,
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id {
    /// Zero-based values as stored in the replay header.
    pub world: u8,
    pub course: u8,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub struct Recording {
    pub id: Id,
    /// Player 1 first. All tracks have the same number of records.
    pub tracks: Vec<Replay>,
}

fn number(s: &str) -> Option<u8> {
    if s.len() != 2 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u8>().ok()?.checked_sub(1)
}

fn identify(path: &str) -> Option<(Id, u8)> {
    let (folder, file) = path.strip_suffix(".bin")?.split_once('/')?;
    let (stem, player) = file.rsplit_once('_')?;
    let [track] = player.as_bytes() else {
        return None;
    };
    if !(b'1'..=b'4').contains(track) {
        return None;
    }
    let (course, tag) = stem.split_once('_').unwrap_or((stem, ""));
    let kind = match (folder, tag) {
        ("otehon", "N") => Kind::SuperGuide,
        ("otehon", "B") => Kind::SuperGuideB,
        ("otakara", "S") => Kind::HintS,
        ("otakara", "U") => Kind::HintU,
        ("otakara", "C") => Kind::HintC,
        ("otakara", "G") => Kind::HintG,
        ("title", "") if stem == course => Kind::Title,
        _ => return None,
    };
    let (world, course) = course.split_once('-')?;
    let id = Id {
        world: number(world)?,
        course: number(course)?,
        kind,
    };
    Some((id, *track - b'1'))
}

/// Paths are relative to Replay, e.g. otehon/01-01_N_1.bin. Files can be
/// supplied in any order, but each recording must start at player one.
pub fn parse<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<Vec<Recording>, Error> {
    let mut groups = BTreeMap::new();
    for (path, data) in files {
        let (id, track) =
            identify(path).ok_or_else(|| Error(format!("bad replay path: {path}")))?;
        let tracks = groups.entry(id).or_insert_with(BTreeMap::new);
        if tracks.insert(track, (path, data)).is_some() {
            return Err(Error(format!("duplicate replay: {path}")));
        }
    }
    let mut result = Vec::new();
    for (id, files) in groups {
        let mut tracks: Vec<Replay> = Vec::with_capacity(files.len());
        for (index, (path, data)) in files {
            if usize::from(index) != tracks.len() {
                return Err(Error(format!("{path}: missing earlier player")));
            }
            let replay = Replay::parse(data).map_err(|e| Error(format!("{path}: {e}")))?;
            if replay.header.unk_0[..2] != [id.world, id.course] {
                return Err(Error(format!("{path}: course differs from header")));
            }
            if replay.records.is_empty()
                || tracks
                    .first()
                    .is_some_and(|t| t.records.len() != replay.records.len())
            {
                return Err(Error(format!(
                    "{path}: empty or mismatched recording length"
                )));
            }
            tracks.push(replay);
        }
        result.push(Recording { id, tracks });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(steps: u32) -> Vec<u8> {
        let mut bytes = vec![0; crate::replay::HEADER_SIZE];
        bytes[..2].copy_from_slice(&[2, 3]);
        for step in 0..steps {
            bytes.extend([0; 8]);
            bytes.extend(step.to_be_bytes());
        }
        bytes.extend(u32::MAX.to_be_bytes());
        bytes
    }

    #[test]
    fn groups_by_variant_and_sorts_players() {
        let first = stream(2);
        let mut second = first.clone();
        second[2] = 7;
        let sets = parse([
            ("title/03-04_2.bin", second.as_slice()),
            ("otehon/03-04_B_1.bin", first.as_slice()),
            ("otakara/03-04_U_1.bin", first.as_slice()),
            ("title/03-04_1.bin", first.as_slice()),
            ("otehon/03-04_N_1.bin", first.as_slice()),
        ])
        .unwrap();
        assert_eq!(sets.len(), 4);
        assert_eq!(
            sets[0].id,
            Id {
                world: 2,
                course: 3,
                kind: Kind::SuperGuide
            }
        );
        assert_eq!(sets[1].id.kind, Kind::SuperGuideB);
        assert_eq!(sets[2].id.kind, Kind::HintU);
        assert_eq!(sets[3].tracks[0].header.unk_0[2], 0);
        assert_eq!(sets[3].tracks[1].header.unk_0[2], 7);
        assert_eq!(sets[3].tracks[1].records[1].to_6c, 1);
    }

    #[test]
    fn rejects_bad_names_headers_and_inconsistent_tracks() {
        let data = stream(2);
        let first = ("title/03-04_1.bin", data.as_slice());
        for path in [
            "title/03-04_0.bin",
            "title/03-04_5.bin",
            "title/00-04_1.bin",
            "title/03-05_1.bin",
            "otakara/03-04_N_1.bin",
            "otehon/03-04_1.bin",
        ] {
            assert!(parse([(path, data.as_slice())]).is_err(), "{path}");
        }
        assert!(parse([first, first]).is_err());
        assert!(parse([first, ("title/03-04_3.bin", data.as_slice())]).is_err());
        for other in [stream(0), stream(1), vec![0; 9]] {
            assert!(parse([first, ("title/03-04_2.bin", other.as_slice())]).is_err());
        }
    }

    #[test]
    fn retail_recordings() {
        let Some(root) = std::env::var_os("NSMBW_EXTRACT") else {
            return;
        };
        let root = std::path::PathBuf::from(root);
        let Some(dir) = [root.join("DATA/files"), root.join("files"), root]
            .into_iter()
            .map(|p| p.join("Replay"))
            .find(|p| p.is_dir())
        else {
            return;
        };
        for (folder, count, groups, records) in [
            ("otehon", 70, 70, 741515),
            ("otakara", 82, 68, 327398),
            ("title", 60, 15, 154260),
        ] {
            let mut files = Vec::new();
            for entry in std::fs::read_dir(dir.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|ext| ext == "bin") {
                    let name = path.file_name().unwrap().to_str().unwrap();
                    files.push((format!("{folder}/{name}"), std::fs::read(&path).unwrap()));
                }
            }
            assert_eq!(files.len(), count);
            let sets = parse(files.iter().map(|(p, b)| (p.as_str(), b.as_slice()))).unwrap();
            assert_eq!(sets.len(), groups);
            assert_eq!(
                sets.iter()
                    .flat_map(|s| &s.tracks)
                    .map(|t| t.records.len())
                    .sum::<usize>(),
                records
            );
        }
    }
}
