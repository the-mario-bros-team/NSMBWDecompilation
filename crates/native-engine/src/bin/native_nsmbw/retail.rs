//! Read-only extraction census and native compatibility diagnostics.
use super::{
    actor_audit::ActorBindings,
    authored, finite_frame,
    options::{ArchiveOptions, Options},
};
use game_files::course::StageFile;
use native_engine::{
    rasterizer::{Framebuffer, Resolution},
    retail_bridge::CourseArchive,
    SAMPLES_PER_TICK,
};
use native_runtime::{disc::DiscLayout, Input};
use std::{collections::BTreeSet, error::Error};

#[derive(Default)]
struct Census {
    archives: usize,
    unreadable: usize,
    files: usize,
    zones: usize,
    entrances: usize,
    actors: usize,
    bound: usize,
    scenery: usize,
    tile_objects: usize,
    bgm: BTreeSet<u8>,
}

impl Census {
    fn add(&mut self, file: &StageFile, bindings: &ActorBindings) {
        self.files += 1;
        self.zones += file.course.areas.len();
        self.entrances += file.course.entrances.len();
        self.actors += file.course.objects.len();
        self.bound += file
            .course
            .objects
            .iter()
            .filter(|object| bindings.has_rule(object.kind))
            .count();
        self.tile_objects += file.layers.iter().flatten().map(Vec::len).sum::<usize>();
        for zone in &file.course.areas {
            self.bgm.insert(zone.bgm);
            if file
                .course
                .backgrounds_a
                .iter()
                .any(|entry| entry.id == u16::from(zone.background_a))
                || file
                    .course
                    .backgrounds_b
                    .iter()
                    .any(|entry| entry.id == u16::from(zone.background_b))
            {
                self.scenery += 1;
            }
        }
    }

    fn summary(&self, disc: &DiscLayout) -> String {
        let routes = disc.routes();
        let route_count = routes
            .as_ref()
            .ok()
            .and_then(Option::as_ref)
            .map(|sections| {
                sections
                    .iter()
                    .map(|section| section.routes.len())
                    .sum::<usize>()
            });
        let worlds = routes
            .as_ref()
            .ok()
            .and_then(Option::as_ref)
            .map(|sections| {
                sections
                    .iter()
                    .filter_map(|section| section.name.as_bytes().get(1).copied())
                    .collect::<BTreeSet<_>>()
                    .len()
            });
        let sound = disc.sound_count();
        let number = |value: Option<usize>| value.map_or_else(|| "null".into(), |v| v.to_string());
        format!(
            "\"archives\":{},\"unreadable_archives\":{},\"course_files\":{},\"zones\":{},\"entrances\":{},\"actors\":{},\"actors_bound\":{},\"scenery_zones\":{},\"tile_objects\":{},\"zone_bgm_ids\":{:?},\"map_routes\":{},\"world_maps\":{},\"sound_cue_ids\":{},\"metadata_errors\":{}",
            self.archives, self.unreadable, self.files, self.zones, self.entrances, self.actors,
            self.bound, self.scenery, self.tile_objects, self.bgm.iter().copied().collect::<Vec<_>>(),
            number(route_count), number(worlds), number(sound.as_ref().ok().copied().flatten()),
            u8::from(routes.is_err()) + u8::from(sound.is_err()),
        )
    }
}

fn bindings(args: &Options) -> std::io::Result<ActorBindings> {
    ActorBindings::load(args.actor_profiles.as_deref(), args.actor_rules.as_deref())
}

pub(super) fn audit(args: &Options) -> Result<String, Box<dyn Error>> {
    let disc = args.extraction.as_ref().ok_or("missing extraction path")?;
    let names = disc.stage_names()?;
    if names.is_empty() {
        return Err("extraction has no stage archives".into());
    }
    let ticks = args.ticks.unwrap_or(1);
    if ticks > 600 {
        return Err("retail audit accepts at most 600 ticks per file".into());
    }

    let bindings = bindings(args)?;
    let mut summary = Census {
        archives: names.len(),
        ..Census::default()
    };
    let mut pixels = Framebuffer::new(Resolution::R640x360);
    let (mut simulated, mut failed, mut stepped) = (0usize, 0usize, 0usize);
    let mut archive_successes = 0;
    let mut previews = 0;
    for name in names {
        let attempt = || {
            let path = disc.stage_path(&name).ok()?;
            let archive = CourseArchive::parse(disc.read_asset(&path).ok()?).ok()?;
            Some((path, archive))
        };
        let Some((path, archive)) = attempt() else {
            summary.unreadable += 1;
            continue;
        };
        let rejected_before = failed;
        for course in archive.files() {
            summary.add(course, &bindings);
            let entry = ArchiveOptions {
                path: path.clone(),
                goal: None,
                tilesets: [None, None, None, None],
                file: Some(course.number),
                entrance: None,
                save_in: None,
                area_links: None,
                extraction: Some(disc.clone()),
            };
            let preview = match archive.arrival_preview(course.number) {
                Ok(value) => value,
                Err(_) => {
                    failed += 1;
                    continue;
                }
            };
            previews += usize::from(preview.is_some());
            match authored::boot_archive(
                preview.as_ref().unwrap_or(&archive),
                &entry,
                None,
                1,
                bindings.clone(),
            ) {
                Ok(mut engine) => {
                    let mut complete = true;
                    for _ in 0..ticks {
                        let Ok(frame) = engine.tick(None, &[Input::default()]) else {
                            complete = false;
                            break;
                        };
                        if !finite_frame(&engine, &frame) {
                            complete = false;
                            break;
                        }
                        pixels.render(&frame);
                        stepped += 1;
                    }
                    if complete {
                        simulated += 1;
                    } else {
                        failed += 1;
                    }
                }
                Err(_) => failed += 1,
            }
        }
        if failed == rejected_before {
            archive_successes += 1;
        }
    }
    Ok(format!("{{\"mode\":\"audit-retail\",{},\"archives_simulated\":{archive_successes},\"arrival_previews\":{previews},\"course_files_simulated\":{simulated},\"course_files_rejected\":{failed},\"ticks_stepped\":{stepped},\"stereo_pcm_frames\":{},\"panics\":0}}",
        summary.summary(disc), stepped as u128 * SAMPLES_PER_TICK as u128))
}

pub(super) fn course_metadata(args: &Options) -> Result<String, Box<dyn Error>> {
    let disc = args.extraction.as_ref().ok_or("missing extraction path")?;
    let options = args.archive.as_ref().ok_or("missing extraction stage")?;
    let archive = CourseArchive::parse(disc.read_asset(&options.path)?)?;
    let bindings = bindings(args)?;
    let mut summary = Census {
        archives: 1,
        ..Census::default()
    };
    for file in archive.files() {
        summary.add(file, &bindings);
    }
    Ok(format!(
        ",\"compatibility\":{{{},\"panics\":0}}",
        summary.summary(disc)
    ))
}
