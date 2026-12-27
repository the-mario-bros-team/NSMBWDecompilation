//! Native overworld resources. World numbers in this API are one-based.
//! CourseId and save file indices keep their zero-based save representation.
//! The graph reads the selected profile on each query so edits take effect
//! immediately. Loading and editing never write to the player's save file.

use crate::assets::Members;
use crate::bmg::{Catalog, Message};
use crate::save::{CourseId, Save, Slot};
use crate::worldmap::{Group, Section};
use crate::worldmap_graph::{Graph, Vertex};
use crate::{brlan, brlyt, brres, tpl, Error};
use std::collections::BTreeMap;
use std::path::Path;

mod geometry;
pub use geometry::MapLayout;

const SCREENS: [&str; 9] = [
    "corseSelectMenu",
    "corseSelectUIGuide",
    "worldSelectMap",
    "worldSelectMapGuide",
    "worldCollectionCoin",
    "worldCollectionCoinBase",
    "worldCollectionCoinDate",
    "stockItem",
    "stockItemShadow",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    French,
    Spanish,
}

impl Language {
    pub(crate) fn folder(self) -> &'static str {
        match self {
            Self::English => "EngUS",
            Self::French => "FraUS",
            Self::Spanish => "SpaUS",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Regular(usize),
    Quick(usize),
}

impl Profile {
    fn check(self, save: &Save) -> Result<(), Error> {
        match self {
            Self::Regular(i) if i < save.regular.len() => Ok(()),
            Self::Quick(i) if save.quick_active(i)? => Ok(()),
            _ => Err(Error("invalid or inactive map profile".into())),
        }
    }
}

/// Texture and animation keys are member filenames including extensions.
pub struct Screen {
    pub layout: brlyt::Layout,
    pub animations: BTreeMap<String, brlan::Animation>,
    pub textures: BTreeMap<String, Vec<tpl::Image>>,
}

impl Screen {
    pub fn parse(archive: Vec<u8>) -> Result<Self, Error> {
        let mut layout = None;
        let mut animations = BTreeMap::new();
        let mut textures = BTreeMap::new();
        for (path, data) in crate::archive_files(archive)? {
            let name = path.rsplit('/').next().unwrap_or(&path);
            let duplicate = if name.ends_with(".brlyt") {
                layout.replace(brlyt::parse(&data)?).is_some()
            } else if name.ends_with(".brlan") {
                animations
                    .insert(name.to_owned(), brlan::parse(&data)?)
                    .is_some()
            } else if name.ends_with(".tpl") {
                textures
                    .insert(name.to_owned(), tpl::parse(&data)?)
                    .is_some()
            } else {
                continue;
            };
            if duplicate {
                return Err(Error(format!("ambiguous map layout member {name}")));
            }
        }
        Ok(Self {
            layout: layout.ok_or_else(|| Error("map screen has no layout".into()))?,
            animations,
            textures,
        })
    }
}

/// The retail UI composes labels from BMG fragments and a number or icon.
/// Special stages use their authored node categories, not save stage numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseMark {
    Number(u8),
    GhostHouse,
    Tower,
    Castle,
    Airship,
}

impl CourseMark {
    fn for_course(id: CourseId) -> Option<Self> {
        Some(match id.stage() {
            n @ 0..=8 => Self::Number(n + 1),
            20 => Self::GhostHouse,
            21 => Self::Tower,
            23 => Self::Castle,
            37 => Self::Airship,
            _ => return None,
        })
    }
}

pub struct CourseTitle<'a> {
    /// Includes the retail styling tags and world number substitution.
    pub world_template: &'a Message,
    pub world: u8,
    pub separator: &'a Message,
    pub course: CourseMark,
}

pub struct World<'a> {
    pub number: u8,
    pub sections: Vec<&'a Section>,
    pub course_model: &'a [u8],
    pub select_model: &'a [u8],
    pub palm_model: Option<&'a [u8]>,
    pub unlocked: bool,
    pub star_coins: (u16, u16),
}

pub struct WorldMapPackage {
    pub graph: Graph,
    pub messages: Catalog,
    pub screens: BTreeMap<String, Screen>,
    archives: BTreeMap<String, Members>,
    save: Save,
    profile: Profile,
}

fn world_index(number: u8) -> Option<u8> {
    number.checked_sub(1).filter(|&n| n < 9)
}

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    std::fs::read(path).map_err(|e| Error(format!("{}: {e}", path.display())))
}

impl WorldMapPackage {
    /// Load an extracted files directory and a CRC-validated save. The
    /// original archive stems are retained for shared props and characters.
    pub fn load(
        files: &Path,
        language: Language,
        save: Save,
        profile: Profile,
    ) -> Result<Self, Error> {
        profile.check(&save)?;
        let dir = files.join("WorldMap");
        let mut names = Vec::new();
        let io = |e: std::io::Error| Error(format!("WorldMap: {e}"));
        for entry in std::fs::read_dir(dir).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.extension().is_none_or(|x| x != "arc") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|x| x.to_str())
                .ok_or_else(|| Error("invalid map archive name".into()))?;
            names.push(stem.to_owned());
        }
        Self::from_reader(
            names.iter().map(String::as_str),
            |name| read(&files.join(name)),
            language,
            save,
            profile,
        )
    }

    pub(crate) fn from_reader<'a>(
        names: impl IntoIterator<Item = &'a str>,
        read: impl Fn(&str) -> Result<Vec<u8>, Error>,
        language: Language,
        save: Save,
        profile: Profile,
    ) -> Result<Self, Error> {
        profile.check(&save)?;
        let graph = Graph::parse(
            read("WorldMap/RouteInfo.arc")?,
            read("WorldMap/CollectionCoinCourseSort.arc")?,
        )?;
        let mut archives = BTreeMap::new();
        for stem in names {
            if matches!(stem, "RouteInfo" | "CollectionCoinCourseSort") {
                continue;
            }
            let members = Members::parse(read(&format!("WorldMap/{stem}.arc"))?)?;
            // WorldSelect.arc on the US disc contains only the g3d directory.
            if let Some(model) = members.get("g3d/model.brres") {
                brres::parse(model).map_err(|e| Error(format!("{stem}: {e}")))?;
            } else if stem != "WorldSelect" {
                return Err(Error(format!("{stem}: missing g3d/model.brres")));
            }
            archives.insert(stem.to_owned(), members);
        }

        let mut screens = BTreeMap::new();
        for name in SCREENS {
            let path = format!("Layout/{name}/{name}.arc");
            let screen = Screen::parse(read(&path)?).map_err(|e| Error(format!("{name}: {e}")))?;
            screens.insert(name.to_owned(), screen);
        }
        let path = format!("US/{}/Message/Message.arc", language.folder());
        let messages = Catalog::from_archive(read(&path)?)?;
        for index in [60, 62] {
            if messages.get(2, index).is_none() {
                return Err(Error(format!("missing map title fragment 2/{index}")));
            }
        }
        let package = Self {
            graph,
            messages,
            screens,
            archives,
            save,
            profile,
        };
        for number in 1..=9 {
            if package.world(number).is_none() {
                return Err(Error(format!("incomplete map world {number}")));
            }
        }
        Ok(package)
    }

    pub fn archive(&self, stem: &str) -> Option<&Members> {
        self.archives.get(stem)
    }

    pub fn model(&self, stem: &str) -> Option<&[u8]> {
        self.archive(stem)?.get("g3d/model.brres")
    }

    pub fn world(&self, number: u8) -> Option<World<'_>> {
        let index = world_index(number)?;
        let sections: Vec<_> = self
            .graph
            .sections()
            .iter()
            .filter(|s| s.name.as_bytes().get(1) == Some(&(b'0' + number)))
            .collect();
        if sections.is_empty() {
            return None;
        }
        let slot = self.slot();
        Some(World {
            number,
            sections,
            course_model: self.model(&format!("CS_W{number}"))?,
            select_model: self.model(&format!("WS_W{number}"))?,
            palm_model: self.model(&format!("CS_W{number}_Palm")),
            unlocked: !slot.is_empty() && slot.worlds[usize::from(index)].unlocked(),
            star_coins: self.graph.star_coins(slot, Some(index)),
        })
    }

    pub fn course_title(&self, id: CourseId) -> Option<CourseTitle<'_>> {
        Some(CourseTitle {
            world_template: self.messages.get(2, 60)?,
            world: id.world() + 1,
            separator: self.messages.get(2, 62)?,
            course: CourseMark::for_course(id)?,
        })
    }

    pub fn select(&mut self, profile: Profile) -> Result<(), Error> {
        profile.check(&self.save)?;
        self.profile = profile;
        Ok(())
    }

    pub fn slot(&self) -> &Slot {
        match self.profile {
            Profile::Regular(i) => &self.save.regular[i],
            Profile::Quick(i) => &self.save.quick[i],
        }
    }

    pub fn slot_mut(&mut self) -> &mut Slot {
        match self.profile {
            Profile::Regular(i) => &mut self.save.regular[i],
            Profile::Quick(i) => &mut self.save.quick[i],
        }
    }

    pub fn save(&self) -> &Save {
        &self.save
    }

    pub fn path(&self, start: Vertex, goal: Vertex, group: Option<Group>) -> Option<Vec<Vertex>> {
        self.graph.path(start, goal, self.slot(), group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retail_route_geometry() {
        let Some(files) = crate::retail_files() else {
            return;
        };
        let map =
            WorldMapPackage::load(&files, Language::English, save(), Profile::Regular(0)).unwrap();
        let layout = map.map_layout().unwrap();
        let mut nodes = std::collections::BTreeSet::new();
        let mut count = 0;
        for edge in map.graph.edges().iter().filter(|edge| edge.route.is_some()) {
            let path = [edge.from, edge.to];
            nodes.extend(path);
            assert_eq!(layout.sample(&path, 0, 0.), layout.position(edge.from));
            assert_eq!(layout.sample(&path, 0, 1.), layout.position(edge.to));
            assert!(layout
                .sample(&path, 0, 0.5)
                .unwrap()
                .iter()
                .all(|f| f.is_finite()));
            count += 1;
        }
        assert_eq!((count, nodes.len()), (646, 628));
        let start = map.graph.vertex("W1", *b"W1S0").unwrap();
        let first = map.graph.vertex("W1", *b"W101").unwrap();
        assert_eq!(layout.position(start), Some([0., 1.5, 0.]));
        assert_eq!(layout.position(first), Some([180., 1.5, 0.]));
    }

    fn save() -> Save {
        let mut data = vec![0; crate::save::SIZE];
        data[..5].copy_from_slice(b"SMNE\x0e");
        data[0x69c..0x6a0].copy_from_slice(&0xbfb4_b64au32.to_be_bytes());
        for block in data[0x6a0..].as_chunks_mut::<0x980>().0 {
            block[0] = 14;
            block[0x97c..].copy_from_slice(&0x58a0_e274u32.to_be_bytes());
        }
        Save::parse(&data).unwrap()
    }

    #[test]
    fn validates_profiles_before_reading_assets() {
        let mut save = save();
        assert!(Profile::Regular(2).check(&save).is_ok());
        assert!(Profile::Regular(3).check(&save).is_err());
        assert!(Profile::Quick(3).check(&save).is_err());
        save.set_quick_active(1, false).unwrap();
        assert!(Profile::Quick(1).check(&save).is_err());
        save.set_quick_active(1, true).unwrap();
        assert!(Profile::Quick(1).check(&save).is_ok());
    }

    #[test]
    fn numbering_and_special_marks() {
        assert_eq!(world_index(0), None);
        assert_eq!(world_index(1), Some(0));
        assert_eq!(world_index(9), Some(8));
        assert_eq!(world_index(10), None);
        let mark = |n| CourseMark::for_course(CourseId::new(1, n).unwrap());
        assert_eq!(mark(8), Some(CourseMark::Number(9)));
        assert_eq!(mark(20), Some(CourseMark::GhostHouse));
        assert_eq!(mark(21), Some(CourseMark::Tower));
        assert_eq!(mark(23), Some(CourseMark::Castle));
        assert_eq!(mark(37), Some(CourseMark::Airship));
        assert_eq!(mark(41), None);
    }

    #[test]
    fn retail_worlds_screens_and_live_progress() {
        let Some(files) = crate::retail_files() else {
            return;
        };
        let mut map =
            WorldMapPackage::load(&files, Language::English, save(), Profile::Regular(0)).unwrap();
        assert_eq!(map.archives.len(), 54);
        assert_eq!(map.archive("WorldSelect").unwrap().paths().len(), 0);
        assert_eq!(map.graph.sections().len(), 10);
        assert_eq!(map.screens.len(), 9);
        assert_eq!(
            map.screens
                .values()
                .map(|s| s.animations.len())
                .sum::<usize>(),
            30
        );
        assert_eq!(
            map.screens
                .values()
                .map(|s| s.textures.len())
                .sum::<usize>(),
            58
        );
        assert_eq!(map.world(3).unwrap().sections.len(), 2);
        assert!(map.world(0).is_none());
        for n in 1..=9 {
            let world = map.world(n).unwrap();
            assert_eq!(world.palm_model.is_some(), matches!(n, 3 | 4));
        }
        let course = CourseId::new(0, 0).unwrap();
        let title = map.course_title(course).unwrap();
        assert_eq!(title.world, 1);
        assert_eq!(title.course, CourseMark::Number(1));
        assert_eq!(
            title
                .separator
                .format_with(|_, _, _, _| unreachable!())
                .unwrap(),
            "-"
        );
        map.slot_mut().worlds[0].set_unlocked(true);
        map.slot_mut().set_star_coins(course, 5).unwrap();
        let world = map.world(1).unwrap();
        assert!(world.unlocked);
        assert_eq!(world.star_coins.0, 2);
        map.select(Profile::Regular(1)).unwrap();
        assert_eq!(map.world(1).unwrap().star_coins.0, 0);
        assert!(map.select(Profile::Regular(3)).is_err());
        assert_eq!(map.world(1).unwrap().star_coins.0, 0);
        assert!(Save::parse(&map.save().to_bytes()).is_ok());
    }
}
