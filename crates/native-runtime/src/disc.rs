//! Read-only paths and format metadata for a caller-supplied game extraction.
use game_files::{
    brsar::SoundArchive,
    worldmap::{route_info, Section},
};
use std::{
    ffi::OsStr,
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
};

const MAX_ASSET: u64 = 256 * 1024 * 1024;

#[derive(Clone)]
pub struct DiscLayout {
    files: PathBuf,
}

impl DiscLayout {
    pub fn open(root: &Path) -> io::Result<Self> {
        let root = root.canonicalize()?;
        let files = if root.join("files").join("Stage").is_dir() {
            root.join("files").canonicalize()?
        } else {
            root.clone()
        };
        if !files.starts_with(&root) || !files.join("Stage").is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "expected a Stage directory in the extraction",
            ));
        }
        let stage = files.join("Stage").canonicalize()?;
        if !stage.starts_with(&files) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Stage escapes the extraction",
            ));
        }
        Ok(Self { files })
    }

    pub fn stage_names(&self) -> io::Result<Vec<String>> {
        let mut stages = Vec::new();
        for entry in fs::read_dir(self.files.join("Stage"))? {
            let entry = entry?;
            let Some(name) = entry.file_name().into_string().ok() else {
                continue;
            };
            if name.ends_with(".arc") && valid_archive_name(&name) && entry.file_type()?.is_file() {
                stages.push(name);
            }
        }
        stages.sort_unstable();
        Ok(stages)
    }

    pub fn stage_path(&self, name: &str) -> io::Result<PathBuf> {
        if !valid_archive_name(name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid stage archive name",
            ));
        }
        let filename = if name.ends_with(".arc") {
            name.to_owned()
        } else {
            format!("{name}.arc")
        };
        self.asset_path(&Path::new("Stage").join(filename))
    }

    pub fn tileset_path(&self, name: &str) -> io::Result<PathBuf> {
        if !valid_stem(name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid tileset name",
            ));
        }
        let filename = format!("{name}.arc");
        let primary = self.asset_path(&Path::new("Object").join(&filename));
        match primary {
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                self.asset_path(&Path::new("Stage/Texture").join(filename))
            }
            other => other,
        }
    }

    pub fn routes(&self) -> io::Result<Option<Vec<Section>>> {
        self.read_optional("WorldMap/RouteInfo.arc")?
            .map(|bytes| route_info(bytes).map_err(io::Error::other))
            .transpose()
    }

    pub fn sound_count(&self) -> io::Result<Option<usize>> {
        self.read_optional("Sound/wii_mj2d_sound.brsar")?
            .map(|bytes| {
                SoundArchive::parse(&bytes)
                    .map(|archive| archive.sounds.len())
                    .map_err(io::Error::other)
            })
            .transpose()
    }

    pub fn read_asset(&self, path: &Path) -> io::Result<Vec<u8>> {
        let absolute = path.canonicalize()?;
        if !absolute.starts_with(&self.files) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "asset escapes the extraction",
            ));
        }
        let file = fs::File::open(absolute)?;
        let size = file.metadata()?.len();
        if size > MAX_ASSET {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "asset exceeds the read limit",
            ));
        }
        let mut bytes = Vec::with_capacity(size as usize);
        file.take(MAX_ASSET + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_ASSET {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "asset exceeds the read limit",
            ));
        }
        Ok(bytes)
    }

    fn asset_path(&self, relative: &Path) -> io::Result<PathBuf> {
        if relative
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "asset path must be relative",
            ));
        }
        let candidate = self.files.join(relative).canonicalize()?;
        if !candidate.starts_with(&self.files) || !candidate.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "asset escapes the extraction or is not a file",
            ));
        }
        Ok(candidate)
    }

    fn read_optional(&self, relative: &str) -> io::Result<Option<Vec<u8>>> {
        match self.asset_path(Path::new(relative)) {
            Ok(path) => self.read_asset(&path).map(Some),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }
}

fn valid_stem(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn valid_archive_name(name: &str) -> bool {
    let path = Path::new(name);
    if path.extension() == Some(OsStr::new("arc")) {
        return name.strip_suffix(".arc").is_some_and(valid_stem);
    }
    valid_stem(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = std::env::temp_dir().join(format!(
                "native-disc-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
        fn write(&self, name: &str, bytes: &[u8]) {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reads_extracted_files_tree_in_stable_order() {
        let tmp = Scratch::new();
        tmp.write("files/Stage/z.arc", b"Z");
        tmp.write("files/Stage/a.arc", b"A");
        tmp.write("files/Stage/readme.txt", b"metadata");
        let disc = DiscLayout::open(&tmp.0).unwrap();
        assert_eq!(disc.stage_names().unwrap(), ["a.arc", "z.arc"]);
        assert_eq!(
            disc.read_asset(&disc.stage_path("a").unwrap()).unwrap(),
            b"A"
        );
    }

    #[test]
    fn accepts_files_directory_as_the_root() {
        let tmp = Scratch::new();
        tmp.write("Stage/cave.arc", b"C");
        assert!(DiscLayout::open(&tmp.0)
            .unwrap()
            .stage_path("cave.arc")
            .is_ok());
    }

    #[test]
    fn rejects_stage_traversal_and_non_archive_suffixes() {
        let tmp = Scratch::new();
        tmp.write("Stage/stage.arc", b"C");
        let disc = DiscLayout::open(&tmp.0).unwrap();
        for name in ["../x", "x/y.arc", "x\\y.arc", "x.u8", ""] {
            assert_eq!(
                disc.stage_path(name).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
    }

    #[test]
    fn optional_metadata_distinguishes_absent_and_corrupt_inputs() {
        let tmp = Scratch::new();
        tmp.write("Stage/stage.arc", b"X");
        let disc = DiscLayout::open(&tmp.0).unwrap();
        assert!(disc.routes().unwrap().is_none());
        assert!(disc.sound_count().unwrap().is_none());
        tmp.write("WorldMap/RouteInfo.arc", b"bad");
        tmp.write("Sound/wii_mj2d_sound.brsar", b"bad");
        assert!(disc.routes().is_err());
        assert!(disc.sound_count().is_err());
    }

    #[test]
    fn texture_fallback_is_used_only_when_the_object_archive_is_absent() {
        let tmp = Scratch::new();
        tmp.write("Stage/Texture/cave.arc", b"T");
        let disc = DiscLayout::open(&tmp.0).unwrap();
        assert_eq!(
            disc.read_asset(&disc.tileset_path("cave").unwrap())
                .unwrap(),
            b"T"
        );
        tmp.write("Object/cave.arc", b"O");
        assert_eq!(
            disc.read_asset(&disc.tileset_path("cave").unwrap())
                .unwrap(),
            b"O"
        );
    }

    #[test]
    fn assets_outside_the_resolved_root_are_rejected() {
        let tmp = Scratch::new();
        tmp.write("files/Stage/stage.arc", b"C");
        tmp.write("secret.txt", b"outside");
        let disc = DiscLayout::open(&tmp.0).unwrap();
        assert!(disc.read_asset(&tmp.0.join("secret.txt")).is_err());
    }
}
