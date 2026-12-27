//! An extracted disc with lazy, native catalogs. Opening scans paths only.
//! Cached resources (including parse errors) describe one immutable extraction.
//! Reopen after replacing files. Saves are external and never written here.

use crate::assets::{Id, Index, Members};
use crate::audio::Resolver;
use crate::course_package::{CoursePackage, Loader};
use crate::profiles::Profiles;
use crate::recordings::{self, Recording};
use crate::save::{CourseId, Save};
use crate::tileset::Tileset;
use crate::worldmap_package::{Language, Profile, WorldMapPackage};
use crate::{bmg, brlan, brlyt, effect_catalog, tpl, Error};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod integrity;
#[cfg(test)]
mod tests;
pub use integrity::Integrity;

const LANGUAGES: [Language; 3] = [Language::English, Language::French, Language::Spanish];
type Cache<T> = OnceLock<Result<T, Error>>;

fn cached<T>(cell: &Cache<T>, load: impl FnOnce() -> Result<T, Error>) -> Result<&T, Error> {
    cell.get_or_init(load).as_ref().map_err(Clone::clone)
}

/// Multiple layouts may share an archive, and some archives contain only
/// textures. Keys are complete member paths relative to the archive root.
#[derive(Default)]
pub struct LayoutArchive {
    pub layouts: BTreeMap<String, brlyt::Layout>,
    pub animations: BTreeMap<String, brlan::Animation>,
    pub textures: BTreeMap<String, Vec<tpl::Image>>,
}

impl LayoutArchive {
    pub fn parse(bytes: Vec<u8>) -> Result<Self, Error> {
        let members = Members::parse(bytes)?;
        let mut out = Self::default();
        for path in members.paths() {
            let data = members
                .get(path)
                .ok_or_else(|| Error(format!("missing {path}")))?;
            let error = |e: Error| Error(format!("{path}: {e}"));
            if path.ends_with(".brlyt") {
                out.layouts
                    .insert(path.into(), brlyt::parse(data).map_err(error)?);
            } else if path.ends_with(".brlan") {
                out.animations
                    .insert(path.into(), brlan::parse(data).map_err(error)?);
            } else if path.ends_with(".tpl") {
                out.textures
                    .insert(path.into(), tpl::parse(data).map_err(error)?);
            } else {
                return Err(Error(format!("unknown layout member {path}")));
            }
        }
        Ok(out)
    }
}

pub struct LayoutCatalog {
    entries: BTreeMap<Id, (PathBuf, Cache<LayoutArchive>)>,
}

impl LayoutCatalog {
    fn new(files: &Path, index: &Index) -> Self {
        let entries = index
            .iter()
            .filter(|a| matches!(a.id, Id::Layout { .. }))
            .map(|a| (a.id.clone(), (files.join(a.path), Cache::new())))
            .collect();
        Self { entries }
    }

    /// Exact scope, e.g. "", "US" or "US/FraUS". No implicit fallback.
    pub fn get(&self, scope: &str, name: &str) -> Result<&LayoutArchive, Error> {
        let key = Id::Layout {
            scope: scope.into(),
            name: name.into(),
        };
        let (path, cell) = self
            .entries
            .get(&key)
            .ok_or_else(|| Error(format!("unknown layout {scope}/{name}")))?;
        cached(cell, || {
            let bytes = std::fs::read(path).map_err(|e| Error(format!("{name}: {e}")))?;
            LayoutArchive::parse(bytes).map_err(|e| Error(format!("{name}: {e}")))
        })
    }
}

/// A multiplayer recording has one track file per player.
pub type RecordingCatalog = BTreeMap<recordings::Id, Recording>;

pub struct GameBundle {
    files: PathBuf,
    assets: Index,
    layouts: LayoutCatalog,
    profiles: Cache<Profiles>,
    sound_data: Cache<Vec<u8>>,
    effects: Cache<effect_catalog::Catalog>,
    messages: [Cache<bmg::Catalog>; 3],
    recordings: Cache<RecordingCatalog>,
    save: Option<Save>,
}

impl GameBundle {
    /// Accept an extraction root, its DATA partition, or files/ itself.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, Error> {
        let root = root.as_ref();
        let files = [root.join("DATA/files"), root.join("files"), root.to_owned()]
            .into_iter()
            .find(|p| p.join("opening.bnr").is_file())
            .ok_or_else(|| Error("missing extracted files/opening.bnr".into()))?;
        let files = files
            .canonicalize()
            .map_err(|e| Error(format!("files: {e}")))?;
        let assets = Index::scan(&files)?;
        let layouts = LayoutCatalog::new(&files, &assets);
        Ok(Self {
            files,
            assets,
            layouts,
            profiles: Cache::new(),
            sound_data: Cache::new(),
            effects: Cache::new(),
            messages: Default::default(),
            recordings: Cache::new(),
            save: None,
        })
    }

    pub fn assets(&self) -> &Index {
        &self.assets
    }

    pub fn read(&self, id: &Id) -> Result<Vec<u8>, Error> {
        let asset = self
            .assets
            .get(id)
            .ok_or_else(|| Error(format!("missing asset {id:?}")))?;
        self.assets.read(&self.files, asset.path)
    }

    pub fn profiles(&self) -> Result<&Profiles, Error> {
        cached(&self.profiles, || {
            let root = self
                .files
                .parent()
                .ok_or_else(|| Error("missing partition".into()))?;
            let bytes = std::fs::read(root.join("sys/main.dol"))
                .map_err(|e| Error(format!("sys/main.dol: {e}")))?;
            Profiles::parse(&bytes)
        })
    }

    /// The resolver borrows cached BRSAR bytes. Keep it for repeated lookups.
    pub fn sounds(&self) -> Result<Resolver<'_>, Error> {
        Resolver::parse(cached(&self.sound_data, || self.read(&Id::SoundArchive))?)
    }

    pub fn effects(&self) -> Result<&effect_catalog::Catalog, Error> {
        cached(&self.effects, || effect_catalog::Catalog::load(&self.files))
    }

    pub fn layouts(&self) -> &LayoutCatalog {
        &self.layouts
    }

    pub fn messages(&self, language: Language) -> Result<&bmg::Catalog, Error> {
        let i = match language {
            Language::English => 0,
            Language::French => 1,
            Language::Spanish => 2,
        };
        cached(&self.messages[i], || {
            let path = format!("US/{}/Message/Message.arc", language.folder());
            bmg::Catalog::from_archive(self.assets.read(&self.files, &path)?)
        })
    }

    pub fn recordings(&self) -> Result<&RecordingCatalog, Error> {
        cached(&self.recordings, || {
            let mut files = Vec::new();
            for asset in self.assets.iter() {
                if let Some(name) = asset.path.strip_prefix("Replay/") {
                    files.push((name, self.read(asset.id)?));
                }
            }
            let groups =
                recordings::parse(files.iter().map(|(name, bytes)| (*name, bytes.as_slice())))?;
            let mut catalog = BTreeMap::new();
            for recording in groups {
                let id = recording.id;
                self.require_course(CourseId::new(id.world, id.course)?)?;
                catalog.insert(id, recording);
            }
            Ok(catalog)
        })
    }

    /// Load a standalone tileset, including its 256 static behavior records
    /// accessible through [`Tileset::behavior`]. Course packages share tables.
    pub fn tileset(&self, name: &str) -> Result<Tileset, Error> {
        Tileset::parse(name, self.read(&Id::Tileset(name.into()))?)
    }

    fn require_course(&self, id: CourseId) -> Result<(), Error> {
        if self.assets.get(&Id::Course(id)).is_none() {
            return Err(Error(format!(
                "missing Stage/{:02}-{:02}.arc",
                id.world() + 1,
                id.stage() + 1
            )));
        }
        Ok(())
    }

    /// Single-course convenience. Use [`Self::courses`] to share resources
    /// when loading multiple stages.
    pub fn course(&self, id: CourseId) -> Result<CoursePackage, Error> {
        self.require_course(id)?;
        self.courses(&self.sounds()?)?.load(id)
    }

    pub fn courses<'a>(&'a self, sounds: &'a Resolver<'a>) -> Result<Courses<'a>, Error> {
        Ok(Courses {
            bundle: self,
            loader: Loader::new(self.profiles()?, sounds),
        })
    }

    /// A failed replacement leaves the previous save intact.
    pub fn attach_save(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let save = Save::parse(bytes)?;
        save.validate_profiles()?;
        self.save = Some(save);
        Ok(())
    }

    pub fn save(&self) -> Option<&Save> {
        self.save.as_ref()
    }

    /// The map owns a snapshot. To keep its edits, pass the serialized
    /// map.save().to_bytes() back to attach_save.
    pub fn world_map(
        &self,
        language: Language,
        profile: Profile,
    ) -> Result<WorldMapPackage, Error> {
        let save = self
            .save
            .as_ref()
            .ok_or_else(|| Error("attach a save before opening the map".into()))?;
        WorldMapPackage::load(&self.files, language, save.clone(), profile)
    }
}

pub struct Courses<'a> {
    bundle: &'a GameBundle,
    loader: Loader<'a>,
}

impl Courses<'_> {
    pub fn load(&mut self, id: CourseId) -> Result<CoursePackage, Error> {
        self.bundle.require_course(id)?;
        self.loader.load(id.world() + 1, id.stage() + 1, |path| {
            self.bundle.assets.read(&self.bundle.files, path)
        })
    }
}
