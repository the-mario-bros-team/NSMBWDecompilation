//! Case-sensitive disc catalog. Indexing paths does not load any file data.
//! An archive can be opened separately to index its local member names.

use crate::{archive_files, audio, save::CourseId, Error};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Id {
    Course(CourseId),
    Tileset(String),
    Object(String),
    /// Scope before Layout/, e.g. "", "US", or "US/EngUS".
    Layout {
        scope: String,
        name: String,
    },
    Effect(String),
    EffectTextures(String),
    SoundArchive,
    Stream(String),
    WorldMap(String),
    /// Other disc files retain their complete relative path.
    File(String),
}

fn normalize(path: &str) -> Result<String, Error> {
    let path = path.replace('\\', "/");
    if path.contains(':')
        || path.contains('\0')
        || path.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return Err(Error("expected a disc-relative asset path".into()));
    }
    Ok(path)
}

fn classify(path: &str) -> Result<Id, Error> {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    if let Some(name) = file.strip_suffix(".arc") {
        match dir {
            "Stage" => {
                let invalid = || Error(format!("invalid course path {path}"));
                let (w, s) = name.split_once('-').ok_or_else(invalid)?;
                let index = |n: &str| {
                    if n.len() != 2 || !n.bytes().all(|b| b.is_ascii_digit()) {
                        return None;
                    }
                    n.parse::<u8>().ok()?.checked_sub(1)
                };
                return Ok(Id::Course(CourseId::new(
                    index(w).ok_or_else(invalid)?,
                    index(s).ok_or_else(invalid)?,
                )?));
            }
            "Stage/Texture" => return Ok(Id::Tileset(name.into())),
            "Object" => return Ok(Id::Object(name.into())),
            "WorldMap" => return Ok(Id::WorldMap(name.into())),
            _ => {}
        }
        let mut parts = dir.split('/').collect::<Vec<_>>();
        if let Some(i) = parts.iter().position(|&part| part == "Layout") {
            parts.truncate(i);
            return Ok(Id::Layout {
                scope: parts.join("/"),
                name: name.into(),
            });
        }
    }
    if dir == "Effect" {
        if let Some(name) = file.strip_suffix(".breff") {
            return Ok(Id::Effect(name.into()));
        }
        if let Some(name) = file.strip_suffix(".breft") {
            return Ok(Id::EffectTextures(name.into()));
        }
    }
    if path == "Sound/wii_mj2d_sound.brsar" {
        return Ok(Id::SoundArchive);
    }
    if dir == "Sound/stream" {
        if let Some(name) = file.strip_suffix(".brstm") {
            return Ok(Id::Stream(name.into()));
        }
    }
    Ok(Id::File(path.into()))
}

#[derive(Clone, Copy, Debug)]
pub struct Asset<'a> {
    pub id: &'a Id,
    pub path: &'a str,
}

#[derive(Default)]
pub struct Index {
    paths: BTreeMap<Id, String>,
}

impl Index {
    fn insert(&mut self, path: &str) -> Result<(), Error> {
        let path = normalize(path)?;
        let id = classify(&path)?;
        if let Some(previous) = self.paths.get(&id) {
            return Err(Error(format!("duplicate asset ID: {previous} and {path}")));
        }
        self.paths.insert(id, path);
        Ok(())
    }

    /// Paths from a virtual disc reader or file manifest.
    pub fn from_paths(paths: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, Error> {
        let mut index = Self::default();
        for path in paths {
            index.insert(path.as_ref())?;
        }
        Ok(index)
    }

    /// Walk the extraction's files directory without following symlinks.
    pub fn scan(root: &Path) -> Result<Self, Error> {
        fn io(e: std::io::Error) -> Error {
            Error(format!("disc directory: {e}"))
        }
        fn visit(index: &mut Index, root: &Path, dir: &Path) -> Result<(), Error> {
            for entry in std::fs::read_dir(dir).map_err(io)? {
                let entry = entry.map_err(io)?;
                let kind = entry.file_type().map_err(io)?;
                let path = entry.path();
                if kind.is_dir() {
                    visit(index, root, &path)?;
                } else if kind.is_file() {
                    let relative = path
                        .strip_prefix(root)
                        .ok()
                        .and_then(|p| p.to_str())
                        .ok_or_else(|| Error("invalid disc path".into()))?;
                    index.insert(relative)?;
                }
            }
            Ok(())
        }
        let mut index = Self::default();
        visit(&mut index, root, root)?;
        Ok(index)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = Asset<'_>> {
        self.paths.iter().map(|(id, path)| Asset { id, path })
    }

    pub fn get(&self, id: &Id) -> Option<Asset<'_>> {
        let (id, path) = self.paths.get_key_value(id)?;
        Some(Asset { id, path })
    }

    pub fn by_path(&self, path: &str) -> Option<Asset<'_>> {
        let path = normalize(path).ok()?;
        let asset = self.get(&classify(&path).ok()?)?;
        (asset.path == path).then_some(asset)
    }

    /// External BRSTM backing a sound resolved by numeric ID or label.
    pub fn stream(&self, sound: &audio::Resolved<'_>) -> Option<Asset<'_>> {
        let audio::Source::Stream(relative) = &sound.source else {
            return None;
        };
        self.by_path(&format!("Sound/{relative}"))
    }

    /// Reader for scene::Loader::load using an extracted disc.
    pub fn read(&self, root: &Path, path: &str) -> Result<Vec<u8>, Error> {
        let asset = self
            .by_path(path)
            .ok_or_else(|| Error(format!("unknown asset {path}")))?;
        std::fs::read(root.join(asset.path)).map_err(|e| Error(format!("{}: {e}", asset.path)))
    }
}

/// Member names are local to one U8. Repeated filenames in different
/// archives never shadow one another.
pub struct Members {
    files: BTreeMap<String, Vec<u8>>,
}

impl Members {
    pub fn parse(bytes: Vec<u8>) -> Result<Self, Error> {
        Self::from_files(archive_files(bytes)?)
    }

    fn from_files(files: Vec<(String, Vec<u8>)>) -> Result<Self, Error> {
        let mut map = BTreeMap::new();
        for (name, data) in files {
            let key = normalize(name.strip_prefix("./").unwrap_or(&name))?;
            if map.insert(key, data).is_some() {
                return Err(Error(format!("duplicate member {name}")));
            }
        }
        Ok(Self { files: map })
    }

    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.files.get(&normalize(path).ok()?).map(Vec::as_slice)
    }

    pub fn paths(&self) -> impl ExactSizeIterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_ids_preserve_scopes_and_extensions() {
        let index = Index::from_paths([
            "Stage/01-01.arc",
            "Stage/Texture/test.arc",
            "Object/test.arc",
            "Layout/test/test.arc",
            "US/EngUS/Layout/test/test.arc",
            "Effect/test.breff",
            "Effect/test.breft",
            "Sound/stream/theme.32.brstm",
            "WorldMap/test.arc",
        ])
        .unwrap();
        let course = CourseId::new(0, 0).unwrap();
        assert_eq!(
            index.get(&Id::Course(course)).unwrap().path,
            "Stage/01-01.arc"
        );
        assert_eq!(
            index.by_path("Object\\test.arc").unwrap().id,
            &Id::Object("test".into())
        );
        assert_eq!(
            index
                .get(&Id::Layout {
                    scope: "US/EngUS".into(),
                    name: "test".into()
                })
                .unwrap()
                .path,
            "US/EngUS/Layout/test/test.arc"
        );
        assert!(index.by_path("Layout/wrong/test.arc").is_none());
        assert!(index
            .get(&Id::Effect("test".into()))
            .unwrap()
            .path
            .ends_with(".breff"));
        assert!(index
            .get(&Id::EffectTextures("test".into()))
            .unwrap()
            .path
            .ends_with(".breft"));
        assert!(index.get(&Id::Stream("theme.32".into())).is_some());
        for asset in index.iter() {
            assert_eq!(index.by_path(asset.path).unwrap().id, asset.id);
        }
    }

    #[test]
    fn rejects_collisions_and_invalid_paths() {
        for name in [
            "",
            "/root",
            "folder/../x",
            "C:/archive",
            "x//y",
            "Stage/00-01.arc",
            "Stage/01-43.arc",
        ] {
            assert!(Index::from_paths([name]).is_err(), "{name}");
        }
        assert!(Index::from_paths(["Layout/x/t.arc", "Layout/y/t.arc"]).is_err());
        let file = ("./course/course1.bin".to_owned(), vec![1, 2]);
        let archive = Members::from_files(vec![file.clone()]).unwrap();
        assert_eq!(archive.get("course/course1.bin").unwrap(), &[1, 2]);
        assert!(archive.get("../course/course1.bin").is_none());
        assert!(Members::from_files(vec![file, ("course\\course1.bin".into(), vec![])]).is_err());
    }

    #[test]
    fn retail_asset_round_trips() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let index = Index::scan(&root).unwrap();
        assert_eq!(index.iter().len(), 1184);
        let mut counts = [0usize; 10];
        let mut archives = 0;
        let mut members = 0;
        for asset in index.iter() {
            assert_eq!(index.get(asset.id).unwrap().path, asset.path);
            assert_eq!(index.by_path(asset.path).unwrap().id, asset.id);
            let i = match asset.id {
                Id::Course(_) => 0,
                Id::Tileset(_) => 1,
                Id::Object(_) => 2,
                Id::Layout { .. } => 3,
                Id::Effect(_) => 4,
                Id::EffectTextures(_) => 5,
                Id::SoundArchive => 6,
                Id::Stream(_) => 7,
                Id::WorldMap(_) => 8,
                Id::File(_) => 9,
            };
            counts[i] += 1;
            if asset.path.ends_with(".arc") {
                archives += 1;
                let files = Members::parse(index.read(&root, asset.path).unwrap()).unwrap();
                for path in files.paths() {
                    assert!(files.get(path).is_some());
                    members += 1;
                }
            }
        }
        assert_eq!(counts, [147, 67, 432, 73, 15, 15, 1, 88, 56, 290]);
        assert_eq!((archives, members), (820, 2933));
        let archive = index.get(&Id::SoundArchive).unwrap();
        let data = index.read(&root, archive.path).unwrap();
        let audio = audio::Resolver::parse(&data).unwrap();
        let scene = crate::scene::Loader::default()
            .load(1, 1, |path| index.read(&root, path))
            .unwrap();
        let sound = scene
            .area(1)
            .unwrap()
            .zone(0)
            .unwrap()
            .music(&audio)
            .unwrap()
            .unwrap();
        assert_eq!(
            index.stream(&sound).unwrap().path,
            "Sound/stream/STRM_BGM_CHIJOU.brstm"
        );
    }
}
