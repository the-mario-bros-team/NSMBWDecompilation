//! Aggregate counts for course sprite lists. This path never runs a course.
use native_engine::retail_bridge::CourseArchive;
use native_runtime::{
    authored_actors::{ActorBehavior, ActorRules},
    ProfileId,
};
use std::{
    collections::BTreeMap,
    error::Error,
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn load_rules(path: Option<&Path>) -> io::Result<ActorRules> {
    let Some(path) = path else {
        return Ok(ActorRules::new());
    };
    let script = fs::read_to_string(path)?;
    let mut rules = ActorRules::new();
    for (index, line) in script.lines().enumerate() {
        let text = line.split('#').next().unwrap_or_default();
        let mut fields = text.split_ascii_whitespace();
        let Some(id) = fields.next() else { continue };
        let fail = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid actor rule at line {}", index + 1),
            )
        };
        let id = id.parse::<u16>().map_err(|_| fail())?;
        let behavior = match fields.next() {
            Some("pickup") => ActorBehavior::Pickup,
            Some("patrol") => ActorBehavior::Patrol,
            Some("launch-pad") => ActorBehavior::LaunchPad,
            _ => return Err(fail()),
        };
        if fields.next().is_some() || rules.insert(ProfileId(id), behavior).is_some() {
            return Err(fail());
        }
    }
    Ok(rules)
}

pub(super) fn run(path: &Path, rules: &ActorRules) -> Result<String, Box<dyn Error>> {
    let paths = archives(path)?;
    let mut parsed = 0;
    let mut files = 0;
    let mut instances = 0;
    let mut covered = 0;
    let mut populated = 0;
    let mut all_ruled = 0;
    let mut frequency = BTreeMap::<u16, usize>::new();
    for path in &paths {
        let Ok(bytes) = fs::read(path) else { continue };
        let Ok(course) = CourseArchive::parse(bytes) else {
            continue;
        };
        parsed += 1;
        files += course.files().len();
        let mut stage_instances = 0;
        let mut stage_covered = 0;
        for object in course.files().iter().flat_map(|file| &file.course.objects) {
            *frequency.entry(object.kind).or_default() += 1;
            stage_instances += 1;
            stage_covered += usize::from(rules.contains_key(&ProfileId(object.kind)));
        }
        instances += stage_instances;
        covered += stage_covered;
        if stage_instances > 0 {
            populated += 1;
            all_ruled += usize::from(stage_instances == stage_covered);
        }
    }
    let mut ranked: Vec<_> = frequency.into_iter().collect();
    ranked.sort_unstable_by_key(|&(kind, count)| (std::cmp::Reverse(count), kind));
    let declared_kinds = ranked
        .iter()
        .filter(|&&(id, _)| rules.contains_key(&ProfileId(id)))
        .count();
    let mut out = format!(
        "{{\"mode\":\"actor-audit\",\"archives\":{},\"parsed_archives\":{parsed},\"unreadable_archives\":{},\"area_files\":{files},\"archives_with_actors\":{populated},\"actor_instances\":{instances},\"actor_types\":{},\"behavior_rule_instances\":{covered},\"behavior_rule_types\":{declared_kinds},\"marker_only_instances\":{},\"archives_with_all_actor_rules\":{all_ruled},\"types\":[",
        paths.len(), paths.len() - parsed, ranked.len(), instances - covered
    );
    for (index, (id, count)) in ranked.into_iter().enumerate() {
        let comma = if index == 0 { "" } else { "," };
        let rule = rules.contains_key(&ProfileId(id));
        write!(
            out,
            "{comma}{{\"id\":{id},\"instances\":{count},\"has_rule\":{rule}}}"
        )?;
    }
    out.push_str("]}");
    Ok(out)
}

fn archives(path: &Path) -> io::Result<Vec<PathBuf>> {
    if path.is_file() {
        return Ok(vec![path.to_owned()]);
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("arc"))
            && entry.file_type()?.is_file()
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}
