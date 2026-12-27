use super::{
    demo, finite_frame,
    options::{Mode, Options},
    write_new,
};
use native_engine::{CourseSpec, NativeEngine};
use native_runtime::{
    blueprint::{Blueprint, MAX_BLUEPRINT_BYTES},
    CourseId, CourseUnlockGraph, Environment, ProfileId,
};
use std::{
    error::Error,
    fs::File,
    io::{self, Read},
    path::Path,
};

fn read_limit(source: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    source
        .take(MAX_BLUEPRINT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BLUEPRINT_BYTES {
        return Err(io::Error::other("course input is too large"));
    }
    Ok(bytes)
}

fn load(path: &Path) -> io::Result<Vec<u8>> {
    read_limit(File::open(path)?)
}

fn engine(course: Blueprint) -> Result<NativeEngine, Box<dyn Error>> {
    let mut engine = NativeEngine::boot(&demo::blank_save(), CourseUnlockGraph::default(), None)?;
    let id = CourseId {
        world: 0,
        course: 0,
    };
    let spawn = course.start().ok_or("authored start entrance is missing")?;
    let profiles = course
        .rules
        .keys()
        .map(|&ProfileId(id)| (id, ProfileId(id)))
        .collect();
    engine.register_course(
        id,
        CourseSpec {
            stage: course.stage,
            profiles,
            grid: course.grid,
            spawn,
            time_limit: course.time_limit,
            environment: Environment::default(),
            normal_goal: course.goal,
            secret_goal: None,
            star_coins: [None; 3],
        },
    )?;
    engine.register_actor_rules(id, course.rules)?;
    engine.register_area_links(id, course.links)?;
    engine.register_zone_modifiers(id, course.modifiers)?;
    demo::add_effects(&mut engine);
    demo::enter_first_course(&mut engine)?;
    Ok(engine)
}

pub(super) fn run(args: &Options) -> Result<String, Box<dyn Error>> {
    let path = args
        .blueprint
        .as_deref()
        .ok_or("missing course blueprint path")?;
    let author = args.mode == Mode::AuthorCourse;
    let course = if author {
        let source = match args.blueprint_source.as_deref() {
            Some(path) => load(path)?,
            None => read_limit(io::stdin().lock())?,
        };
        Blueprint::compile(std::str::from_utf8(&source)?)?
    } else {
        Blueprint::from_bytes(&load(path)?)?
    };
    let bytes = course.to_bytes()?;
    let (zones, actors) = (
        course.stage.course.areas.len(),
        course.stage.course.objects.len(),
    );
    let decoded = Blueprint::from_bytes(&bytes)?;
    if decoded.to_bytes()? != bytes {
        return Err("course image round trip is not canonical".into());
    }
    let mut a = engine(course)?;
    let mut b = engine(decoded)?;
    let ticks = args.ticks.unwrap_or(120).min(6000);
    if args.ticks.is_some_and(|requested| requested != ticks) {
        return Err("blueprint verification accepts at most 6000 ticks".into());
    }
    let mut visited: std::collections::BTreeSet<_> = a
        .session()
        .active_stage()
        .map(|stage| stage.current_area())
        .into_iter()
        .collect();
    for tick in 0..ticks {
        let input = args
            .inputs
            .as_ref()
            .map_or_else(|| demo::default_input(tick), |script| script.input_at(tick));
        let before = a.tick(None, &[input])?;
        let after = b.tick(None, &[input])?;
        if before.digests() != after.digests()
            || a.session().snapshot_digest() != b.session().snapshot_digest()
            || !finite_frame(&a, &before)
            || !finite_frame(&b, &after)
        {
            return Err(format!("authored course replay diverged at tick {tick}").into());
        }
        if let Some(stage) = a.session().active_stage() {
            visited.insert(stage.current_area());
        }
    }
    if author {
        write_new(path, &bytes)?;
    }
    Ok(format!("{{\"mode\":\"{}\",\"zones\":{zones},\"actors\":{actors},\"zones_visited\":{},\"ticks\":{ticks},\"digest_verified\":true,\"state_digest\":\"{:016x}\"}}",
        if author { "author-course" } else { "validate-authored-course" }, visited.len(), a.session().snapshot_digest()))
}
