//! Named particle resources from the paired Effect/*.breff and *.breft
//! projects. Names are local to a project, including child emitter and
//! texture animation references. Preserve the original record order.

use crate::breff::{Breff, Emitter};
use crate::breft::{Breft, Texture};
use crate::Error;
use std::collections::BTreeMap;
use std::path::Path;

pub struct Project {
    effects: Breff,
    images: Breft,
    emitters: BTreeMap<String, usize>,
    textures: BTreeMap<String, usize>,
}

fn index<'a>(names: impl Iterator<Item = &'a str>) -> Result<BTreeMap<String, usize>, Error> {
    let mut out = BTreeMap::new();
    for (i, name) in names.enumerate() {
        if name.is_empty() || out.insert(name.to_owned(), i).is_some() {
            return Err(Error(format!(
                "empty or duplicate effect resource {name:?}"
            )));
        }
    }
    Ok(out)
}

fn references(emitter: &Emitter, kind: u8) -> impl Iterator<Item = &str> {
    emitter
        .particle_curves
        .iter()
        .chain(&emitter.emitter_curves)
        .filter(move |curve| curve.kind == kind)
        .flat_map(|curve| curve.names.iter().map(String::as_str))
}

impl Project {
    pub fn parse(breff: &[u8], breft: &[u8]) -> Result<Self, Error> {
        let effects = Breff::parse(breff)?;
        let images = Breft::parse(breft)?;
        if effects.name != images.name {
            return Err(Error(format!(
                "effect project mismatch: {} / {}",
                effects.name, images.name
            )));
        }
        let emitters = index(effects.emitters.iter().map(|e| e.name.as_str()))?;
        let textures = index(images.textures.iter().map(|t| t.name.as_str()))?;
        for e in &effects.emitters {
            let layers = e
                .particle
                .layers
                .iter()
                .map(|l| l.texture.as_str())
                .filter(|s| !s.is_empty());
            for name in layers.chain(references(e, 4)) {
                if !textures.contains_key(name) {
                    return Err(Error(format!("{}: missing texture {name}", e.name)));
                }
            }
            for name in references(e, 5) {
                if !emitters.contains_key(name) {
                    return Err(Error(format!("{}: missing child emitter {name}", e.name)));
                }
            }
        }
        Ok(Self {
            effects,
            images,
            emitters,
            textures,
        })
    }

    pub fn name(&self) -> &str {
        &self.effects.name
    }

    pub fn emitters(&self) -> &[Emitter] {
        &self.effects.emitters
    }

    pub fn textures(&self) -> &[Texture] {
        &self.images.textures
    }

    pub fn texture(&self, name: &str) -> Option<&Texture> {
        self.textures().get(*self.textures.get(name)?)
    }

    pub fn effect(&self, name: &str) -> Option<Effect<'_>> {
        let emitter = self.emitters().get(*self.emitters.get(name)?)?;
        Some(Effect {
            project: self,
            emitter,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Effect<'a> {
    project: &'a Project,
    pub emitter: &'a Emitter,
}

impl<'a> Effect<'a> {
    pub fn project(self) -> &'a Project {
        self.project
    }

    /// Two color layers and the indirect layer. Empty slots stay empty.
    pub fn layers(self) -> [Option<&'a Texture>; 3] {
        self.emitter
            .particle
            .layers
            .each_ref()
            .map(|l| self.project.texture(&l.texture))
    }

    /// In curve and name-table order, including repeated entries.
    pub fn animated_textures(self) -> impl Iterator<Item = &'a Texture> {
        references(self.emitter, 4).filter_map(move |n| self.project.texture(n))
    }

    /// Direct child references only. No recursion through the effect graph.
    pub fn children(self) -> impl Iterator<Item = Self> {
        references(self.emitter, 5).filter_map(move |n| self.project.effect(n))
    }
}

#[derive(Default)]
pub struct Catalog {
    projects: BTreeMap<String, Project>,
}

impl Catalog {
    /// Load all pairs beneath an extracted files directory.
    pub fn load(files: &Path) -> Result<Self, Error> {
        let dir = files.join("Effect");
        let mut catalog = Self::default();
        let io = |e: std::io::Error| Error(format!("Effect: {e}"));
        for entry in std::fs::read_dir(&dir).map_err(io)? {
            let path = entry.map_err(io)?.path();
            if path.extension().is_none_or(|x| x != "breff") {
                continue;
            }
            let project = Project::parse(
                &std::fs::read(&path).map_err(io)?,
                &std::fs::read(path.with_extension("breft")).map_err(io)?,
            )
            .map_err(|e| Error(format!("{}: {e}", path.display())))?;
            catalog.insert(project)?;
        }
        if catalog.projects.is_empty() {
            return Err(Error("no effect projects".into()));
        }
        Ok(catalog)
    }

    pub fn insert(&mut self, project: Project) -> Result<(), Error> {
        let name = project.name().to_owned();
        if self.projects.contains_key(&name) {
            return Err(Error(format!("duplicate effect project {name}")));
        }
        self.projects.insert(name, project);
        Ok(())
    }

    pub fn projects(&self) -> impl ExactSizeIterator<Item = &Project> {
        self.projects.values()
    }

    pub fn project(&self, name: &str) -> Option<&Project> {
        self.projects.get(name)
    }

    pub fn emitter_count(&self) -> usize {
        self.projects().map(|p| p.emitters().len()).sum()
    }

    /// Return all matches in project-name order. Even the original disc
    /// contains the same emitter name in more than one project.
    pub fn find<'a>(&'a self, name: &'a str) -> impl Iterator<Item = Effect<'a>> {
        self.projects().filter_map(move |p| p.effect(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breff::tests::file;

    fn pair() -> (Vec<u8>, Vec<u8>) {
        let mut emitter = vec![0; 8 + 0x14c];
        emitter[4..8].copy_from_slice(&0x14cu32.to_be_bytes());
        emitter[18..20].copy_from_slice(&25u16.to_be_bytes());
        let mut particle = vec![0; 0x88];
        particle.extend([0, 1, 0, 0, 4, b'f', b'o', b'g', 0, 0, 1, 0]);
        emitter.extend((particle.len() as u32).to_be_bytes());
        emitter.extend(particle);
        emitter.extend([0; 8]);
        let mut texture = vec![0; 0x40 + 32];
        texture[4..12].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 32]);
        (
            file(b"REFF", &[("mist", emitter.len(), emitter)]),
            file(b"REFT", &[("fog", 32, texture)]),
        )
    }

    #[test]
    fn paired_lookup_keeps_layer_slots_and_parameters() {
        let (eff, tex) = pair();
        let mut catalog = Catalog::default();
        catalog.insert(Project::parse(&eff, &tex).unwrap()).unwrap();
        assert!(catalog.insert(Project::parse(&eff, &tex).unwrap()).is_err());
        let effect = catalog.find("mist").next().unwrap();
        assert_eq!(effect.project().name(), "test");
        assert_eq!(effect.emitter.desc.particle_life, 25);
        let [None, Some(texture), None] = effect.layers() else {
            panic!()
        };
        assert_eq!(texture.name, "fog");
        assert_eq!(texture.image.len(), 32);
        assert_eq!(effect.children().count(), 0);
        assert_eq!(catalog.find("missing").count(), 0);
    }

    #[test]
    fn rejects_broken_pairs() {
        let (eff, mut tex) = pair();
        assert!(Project::parse(&eff, &file(b"REFT", &[])).is_err());
        tex[40] = b'b';
        assert!(Project::parse(&eff, &tex).is_err());
        assert!(index(["mist", "mist"].into_iter()).is_err());
        assert!(index([""].into_iter()).is_err());
    }

    #[test]
    fn retail_effect_links() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let catalog = Catalog::load(&root).unwrap();
        assert_eq!(catalog.projects().len(), 15);
        assert_eq!(catalog.emitter_count(), 1810);
        assert_eq!(catalog.find("Wm_mr_quakewait").count(), 2);
        let mut totals = [0usize; 4];
        for project in catalog.projects() {
            totals[0] += project.textures().len();
            for e in project.emitters() {
                let effect = project.effect(&e.name).unwrap();
                assert!(std::ptr::eq(effect.emitter, e));
                totals[1] += effect.layers().iter().flatten().count();
                totals[2] += effect.animated_textures().count();
                totals[3] += effect.children().count();
            }
        }
        assert_eq!(totals, [749, 2021, 5164, 998]);
    }
}
