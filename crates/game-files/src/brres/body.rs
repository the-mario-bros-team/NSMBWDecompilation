//! Offsets within nested dictionaries are relative to the dictionary, but
//! names can live in the string pool after the end of the resource.
use super::{bad, be16, be32, dictionary, parse, Error, Resource};

mod animation;
mod model;
mod texture;
pub use animation::*;
pub use model::*;
pub use texture::*;

#[derive(Debug)]
pub struct Entry<'a> {
    pub group: &'a [u8],
    pub resource: Resource<'a>,
    pub body: Body<'a>,
}

#[derive(Debug)]
pub enum Body<'a> {
    Texture(Texture<'a>),
    Palette(Palette<'a>),
    Model(Box<Model<'a>>),
    Animation(Animation<'a>),
    Scene(Scene<'a>),
}

fn slice(b: &[u8], at: usize, len: usize) -> Result<&[u8], Error> {
    b.get(at..).and_then(|r| r.get(..len)).ok_or_else(bad)
}

fn word(b: &[u8], at: usize) -> Result<usize, Error> {
    Ok(be32(slice(b, at, 4)?, 0) as usize)
}

fn target(b: &[u8], base: usize, field: usize) -> Result<usize, Error> {
    base.checked_add(word(b, field)?)
        .filter(|&v| v < b.len())
        .ok_or_else(bad)
}

fn string(b: &[u8], at: usize) -> Result<&[u8], Error> {
    let size = word(b, at.checked_sub(4).ok_or_else(bad)?)?;
    let tail = b.get(at..).ok_or_else(bad)?;
    if tail.get(size) != Some(&0) {
        return Err(bad());
    }
    Ok(&tail[..size])
}

struct Section<'a> {
    archive: &'a [u8],
    base: usize,
    data: &'a [u8],
    // Bound repeated references to large dictionaries within one section.
    remaining: usize,
}

impl<'a> Section<'a> {
    fn entries(&mut self, at: usize) -> Result<Vec<(&'a [u8], usize)>, Error> {
        let len = word(self.data, at)?;
        slice(self.data, at, len)?;
        self.remaining = self.remaining.checked_sub(len).ok_or_else(bad)?;
        let abs = self.base + at;
        dictionary(self.archive, abs + len, abs)?
            .map(|row| {
                let (name, addr) = row?;
                let offset = addr
                    .checked_sub(self.base)
                    .filter(|&v| v < self.data.len())
                    .ok_or_else(bad)?;
                Ok((name, offset))
            })
            .collect()
    }

    fn name(&self, base: usize, field: usize) -> Result<&'a [u8], Error> {
        let offset = target(self.archive, self.base + base, self.base + field)?;
        string(self.archive, offset)
    }

    fn record(&self, at: usize) -> Result<&'a [u8], Error> {
        let r = slice(self.data, at, word(self.data, at)?)?;
        if r.len() < 8 || be32(r, 4).wrapping_add(at as u32) != 0 {
            return Err(bad());
        }
        Ok(r)
    }
}

/// Read all nine section types in the retail archives. The returned slices
/// borrow the original file. Unknown types or versions are errors here, while
/// [`super::parse`] still exposes their raw directory entries.
pub fn read(data: &[u8]) -> Result<Vec<Entry<'_>>, Error> {
    let mut result = Vec::new();
    let mut budget = data.len();
    for group in parse(data)? {
        for resource in group.resources {
            let b = resource.data;
            budget = budget.checked_sub(b.len()).ok_or_else(bad)?;
            let mut section = Section {
                archive: data,
                base: resource.offset,
                data: b,
                remaining: b.len(),
            };
            let body = match (&resource.magic, resource.version) {
                (b"TEX0", 3) => Body::Texture(Texture::parse(b)?),
                (b"PLT0", 3) => Body::Palette(Palette::parse(b)?),
                (b"MDL0", 11) => Body::Model(Box::new(Model::parse(&mut section)?)),
                (b"SCN0", 5) => Body::Scene(Scene::parse(&mut section)?),
                (b"CHR0" | b"SRT0", 5) | (b"PAT0" | b"VIS0" | b"CLR0", 4) => {
                    Body::Animation(Animation::parse(&mut section, resource.magic)?)
                }
                _ => {
                    return Err(Error(format!(
                        "unknown BRRES section {:?} v{}",
                        resource.magic, resource.version
                    )))
                }
            };
            result.push(Entry {
                group: group.name,
                resource,
                body,
            });
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
