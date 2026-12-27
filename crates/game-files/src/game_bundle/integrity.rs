//! Explicit full scan. Keep this work out of the fast open path.
use super::{GameBundle, Id, LANGUAGES};
use crate::audio::Source;
use crate::worldmap_graph::{Graph, Kind, Vertex};
use crate::{brres, brstm, Error};
use std::collections::BTreeSet;

/// Counts are measured, including shared resources only once per disc
/// path. Layout counts exclude the separate HOME menu archives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Integrity {
    pub files: usize,
    pub archives: usize,
    pub archive_members: usize,
    pub courses: usize,
    pub areas: usize,
    pub zones: usize,
    pub spawns: usize,
    pub tilesets: usize,
    pub world_map_archives: usize,
    pub worlds: usize,
    pub map_courses: usize,
    pub effect_pairs: usize,
    pub emitters: usize,
    pub effect_textures: usize,
    pub sound_archives: usize,
    pub sounds: usize,
    pub streams: usize,
    pub referenced_streams: usize,
    pub layout_archives: usize,
    pub layouts: usize,
    pub animations: usize,
    pub message_archives: usize,
    pub messages: usize,
    pub replay_files: usize,
    pub recordings: usize,
}

impl GameBundle {
    /// Validate archive directories, native packages and their cross-file
    /// references. No player save is required. Returns the first broken link
    /// or parse error. Counts describe what was found, not a revision check.
    pub fn integrity(&self) -> Result<Integrity, Error> {
        let sounds = self.sounds()?;
        let mut report = Integrity {
            files: self.assets.iter().len(),
            sounds: sounds.sound_count(),
            ..Integrity::default()
        };
        let mut referenced = BTreeSet::new();
        for id in 0..sounds.bank_count() {
            sounds
                .bank(id as u32)
                .ok_or_else(|| Error(format!("missing bank {id}")))?
                .validate()
                .map_err(|e| Error(format!("bank {id}: {e}")))?;
        }
        let mut sequences = BTreeSet::new();
        for id in 0..report.sounds {
            let sound = sounds
                .by_id(id as u32)
                .ok_or_else(|| Error(format!("invalid sound {id}")))?;
            if sounds.player(sound.info.player_id).is_none() {
                return Err(Error(format!("missing player for sound {id}")));
            }
            match &sound.source {
                Source::Sequence {
                    sequence, offset, ..
                } => {
                    if sequences.insert(sound.info.file_id) {
                        for (label, at) in &sequence.labels {
                            sequence
                                .events(*at as usize)
                                .map_err(|e| Error(format!("sound {id} label {label}: {e}")))?;
                        }
                    }
                    sequence
                        .events(*offset)
                        .map_err(|e| Error(format!("sound {id}: {e}")))?;
                }
                Source::Wave { sound: ws, waves } => {
                    if ws
                        .notes
                        .iter()
                        .any(|n| n.wave >= 0 && n.wave as usize >= waves.len())
                        || ws
                            .tracks
                            .iter()
                            .flatten()
                            .any(|e| e.note as usize >= ws.notes.len())
                    {
                        return Err(Error(format!("invalid wave or note for sound {id}")));
                    }
                }
                Source::Stream(_) => {
                    let stream = self
                        .assets
                        .stream(&sound)
                        .ok_or_else(|| Error(format!("missing stream for sound {id}")))?;
                    referenced.insert(stream.path);
                }
            }
        }
        report.referenced_streams = referenced.len();
        let mut courses = self.courses(&sounds)?;
        for asset in self.assets.iter() {
            let mut check = || -> Result<(), Error> {
                if asset.path.ends_with(".arc") {
                    let members = crate::archive_files(self.read(asset.id)?)?;
                    report.archives += 1;
                    report.archive_members += members.len();
                    if let Id::WorldMap(stem) = asset.id {
                        if !matches!(
                            stem.as_str(),
                            "RouteInfo" | "CollectionCoinCourseSort" | "WorldSelect"
                        ) && !members
                            .iter()
                            .any(|(path, _)| path.trim_start_matches("./") == "g3d/model.brres")
                        {
                            return Err(Error("missing g3d/model.brres".into()));
                        }
                    }
                    if matches!(asset.id, Id::WorldMap(_) | Id::Object(_)) {
                        for (name, data) in &members {
                            if name.ends_with(".brres") {
                                brres::read(data)?;
                            }
                        }
                    }
                }
                match asset.id {
                    Id::Course(id) => {
                        let package = courses.load(*id)?;
                        report.courses += 1;
                        for area in &package.scene().areas {
                            report.areas += 1;
                            for zone in &area.zones {
                                let resolved = package
                                    .zone(area.number, zone.bounds.id)
                                    .ok_or_else(|| Error("missing resolved zone".into()))?;
                                report.zones += 1;
                                report.spawns += resolved.actors.len();
                            }
                        }
                    }
                    Id::Tileset(name) => {
                        self.tileset(name)?;
                        report.tilesets += 1;
                    }
                    Id::SoundArchive => report.sound_archives += 1,
                    Id::Stream(_) => {
                        let raw = self.read(asset.id)?;
                        let stream = brstm::parse(&raw)?;
                        let end = u64::from(stream.samples);
                        if stream.position(end - 1).is_none()
                            || stream.loop_start.is_some() && stream.position(end).is_none()
                        {
                            return Err(Error("invalid stream endpoint or loop".into()));
                        }
                        report.streams += 1;
                    }
                    Id::Layout { scope, name } => {
                        let archive = self.layouts.get(scope, name)?;
                        report.layout_archives += 1;
                        report.layouts += archive.layouts.len();
                        report.animations += archive.animations.len();
                    }
                    Id::WorldMap(_) => report.world_map_archives += 1,
                    Id::Effect(name) => {
                        if self.assets.get(&Id::EffectTextures(name.clone())).is_none()
                            || self.effects()?.project(name).is_none()
                        {
                            return Err(Error(format!("unpaired emitter project {name}")));
                        }
                        report.effect_pairs += 1;
                    }
                    Id::EffectTextures(name)
                        if self.assets.get(&Id::Effect(name.clone())).is_none() =>
                    {
                        return Err(Error(format!("orphan effect textures {name}")));
                    }
                    _ => {}
                }
                Ok(())
            };
            check().map_err(|e| Error(format!("{}: {e}", asset.path)))?;
        }

        let effects = self.effects()?;
        report.emitters = effects.emitter_count();
        report.effect_textures = effects.projects().map(|p| p.textures().len()).sum();
        let recordings = self.recordings()?;
        report.recordings = recordings.len();
        report.replay_files = recordings.values().map(|r| r.tracks.len()).sum();
        self.check_map(&mut report)?;

        let mut keys = None;
        for language in LANGUAGES {
            let messages = self.messages(language)?.messages();
            let ids: Vec<_> = messages.iter().map(|m| m.id).collect();
            if keys.as_ref().is_some_and(|previous| previous != &ids) {
                return Err(Error(format!("different message IDs for {language:?}")));
            }
            keys = Some(ids);
            report.messages += messages.len();
            report.message_archives += 1;
        }
        Ok(report)
    }

    fn check_map(&self, report: &mut Integrity) -> Result<(), Error> {
        let graph = Graph::parse(
            self.read(&Id::WorldMap("RouteInfo".into()))?,
            self.read(&Id::WorldMap("CollectionCoinCourseSort".into()))?,
        )?;
        let mut worlds = BTreeSet::new();
        let mut courses = BTreeSet::new();
        for (section, data) in graph.sections().iter().enumerate() {
            // Graph::new validates the W1..W9 prefix, including split maps.
            let number = data.name.as_bytes()[1] - b'0';
            if worlds.insert(number) {
                for prefix in ["CS", "WS"] {
                    let name = format!("{prefix}_W{number}");
                    if self.assets.get(&Id::WorldMap(name.clone())).is_none() {
                        return Err(Error(format!("missing map model {name}")));
                    }
                }
            }
            for point in &data.points {
                let vertex = Vertex {
                    section,
                    node: point.name,
                };
                if let Some(Kind::Course(id)) = graph.kind(vertex) {
                    self.require_course(id)?;
                    courses.insert(id);
                }
            }
        }
        if worlds.len() != 9 {
            return Err(Error(format!("expected nine worlds, got {}", worlds.len())));
        }
        report.worlds = worlds.len();
        report.map_courses = courses.len();
        Ok(())
    }
}
