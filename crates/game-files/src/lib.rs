#![forbid(unsafe_code)]

//! Native readers for the game's own data files, working on bytes from the
//! player's extracted disc (no guest memory):
//!
//! * [`assets`]: typed asset IDs, disc paths and archive member lookup.
//! * [`GameBundle`]: open a disc extraction, load native resources and check their links.
//! * [`audio`]: native sound, instrument bank, wave and stream lookup.
//! * [`scene`]: native course areas, zone spawns, paths and shared assets.
//! * [`course_package`]: scenes with resolved actors, tile tables, lighting and music.
//! * [`profiles`]: sprite IDs, named actor profiles and spawn geometry from main.dol.
//! * [`tileset_behavior`]: per-tile collision, slope geometry and interaction flags.
//! * [`banner`]: the opening banner, icon and sound metadata.
//! * [`brres`]: textures, models and animation tracks in BRRES and HOME's BRTEX.
//! * [`build_marker`]: revision and timestamp records in disc filenames.
//! * [`sound_index`] and [`brstm`]: sound archive lookups and stream track maps.
//! * [`rel_names`]: the separate REL module name table.
//! * [`course`]: `Stage/<w>-<l>.arc`, its `course/course<n>.bin` blocks and
//!   `course<n>_bgdatL<0-2>.bin` tile layers.
//! * [`recordings`]: Super Guide, hint and title recordings grouped by player track.
//! * [`environment`]: lights, light maps, fog and depth of field from Env archives.
//! * [`effect_catalog`]: project-scoped particle emitters, children and textures.
//! * [`worldmap`]: map points, routes and collection coin course order.
//! * [`worldmap_graph`]: section-aware paths and save-based progression.
//! * [`worldmap_package`]: map models, layouts, localized labels and live progression.
//! * [`save`]: read and write the player's `wiimj2d.sav` with block CRCs.
//! * [`bmg`]: message files (`wii_mj2d.bmg` in `Message/Message.arc`).
//! * [`brlyt`] and [`brlan`]: the 2D screens of `Layout/` and their animations.
//! * [`tpl`]: `.tpl` textures of the layout archives and the HOME menu.
//! * [`rel`]: the code modules `rels/*.rel.LZ`, unpacked: sections and relocations.
//!
//! Field names come from this repository's own loading code; a field nothing
//! there explains is `unk_<offset>`. All numbers in the files are big-endian.
//! `cargo run -p game-files --example check -- <extracted game>/DATA/files`
//! reads every such file of a disc and reports what does not fit.

pub mod assets;
pub mod audio;
pub mod banner;
pub mod bmg;
pub mod breff;
pub mod breft;
pub mod brfnt;
pub mod brlan;
pub mod brlyt;
pub mod brres;
pub mod brsar;
pub mod brstm;
pub mod bti;
pub mod build_marker;
pub mod course;
pub mod course_package;
pub mod csv;
pub mod demo;
pub mod effect_catalog;
pub mod egg;
pub mod environment;
pub mod game_bundle;
pub mod home;
pub mod profiles;
pub mod recordings;
pub mod rel;
pub mod rel_names;
pub mod replay;
#[cfg(test)]
mod retail;
pub mod save;
pub mod scene;
pub mod sound_index;
pub mod staffroll;
pub mod tileset;
pub mod tileset_behavior;
pub mod tpl;
pub mod worldmap;
pub mod worldmap_graph;
pub mod worldmap_package;

pub use game_bundle::GameBundle;

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Largest size an LZ-compressed archive may expand to.
const EXPANSION_LIMIT: usize = 64 << 20;

/// The files of a U8 archive, LZ-compressed or not: path and contents.
pub fn archive_files(data: Vec<u8>) -> Result<Vec<(String, Vec<u8>)>, Error> {
    let bad = |e| Error(format!("archive: {e:?}"));
    let data = gx::u8_archive::unpack(data, EXPANSION_LIMIT).map_err(bad)?;
    let archive = gx::u8_archive::Archive::parse(&data).map_err(bad)?;
    Ok(archive
        .files()
        .map(|(path, start, size)| {
            let bytes = data[start as usize..][..size as usize].to_vec();
            (String::from_utf8_lossy(&path).into_owned(), bytes)
        })
        .collect())
}

fn be16(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn array<const N: usize>(b: &[u8], at: usize) -> [u8; N] {
    std::array::from_fn(|i| b[at + i])
}

#[cfg(test)]
fn retail_files() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("NSMBW_EXTRACT")?);
    [root.join("DATA/files"), root.join("files"), root]
        .into_iter()
        .find(|dir| dir.join("opening.bnr").is_file())
}
