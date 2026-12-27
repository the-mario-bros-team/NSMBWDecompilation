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

#[derive(Clone)]
pub(super) struct ActorBindings {
    aliases: Option<BTreeMap<u16, ProfileId>>,
    names: BTreeMap<ProfileId, String>,
    pub rules: ActorRules,
}

impl ActorBindings {
    pub fn load(aliases: Option<&Path>, rules: Option<&Path>) -> io::Result<Self> {
        let mut names = BTreeMap::new();
        let mut profile_names = BTreeMap::new();
        let mut categories = BTreeMap::new();
        let aliases = aliases
            .map(|path| {
                read_table(path, "alias", |fields| {
                    let (sprite, id, name, category) = match fields {
                        [sprite, id] => (sprite, id, None, None),
                        [sprite, id, name] if valid_name(name) => (sprite, id, Some(*name), None),
                        [sprite, id, name, category]
                            if valid_name(name) && valid_name(category) =>
                        {
                            (sprite, id, Some(*name), Some(*category))
                        }
                        _ => return None,
                    };
                    let sprite = sprite.parse::<u16>().ok()?;
                    let id = ProfileId(id.parse().ok()?);
                    if let Some(name) = name {
                        if names.get(name).is_some_and(|profile| *profile != id)
                            || profile_names
                                .get(&id)
                                .is_some_and(|existing| existing != name)
                        {
                            return None;
                        }
                        names.insert(name.to_owned(), id);
                        profile_names.insert(id, name.to_owned());
                    }
                    if let Some(category) = category {
                        if categories
                            .get(&id)
                            .is_some_and(|existing| existing != category)
                        {
                            return None;
                        }
                        categories.insert(id, category.to_owned());
                    }
                    Some(Some((sprite, id)))
                })
            })
            .transpose()?;
        let mut category_rules = BTreeMap::new();
        let mut rules = rules
            .map(|path| {
                read_table(path, "rule", |fields| {
                    let [key, behavior] = fields else { return None };
                    let behavior = ActorBehavior::from_name(behavior)?;
                    if let Some(category) = key.strip_prefix('@') {
                        return (valid_name(category)
                            && categories.values().any(|value| value == category)
                            && category_rules
                                .insert(category.to_owned(), behavior)
                                .is_none())
                        .then_some(None);
                    }
                    let profile = key
                        .parse()
                        .ok()
                        .map(ProfileId)
                        .or_else(|| names.get(*key).copied())?;
                    Some(Some((profile, behavior)))
                })
            })
            .transpose()?
            .unwrap_or_default();
        for (id, category) in categories {
            if let Some(behavior) = category_rules.get(&category) {
                rules.entry(id).or_insert(*behavior);
            }
        }
        Ok(Self {
            aliases,
            names: profile_names,
            rules,
        })
    }

    pub fn uses_explicit_aliases(&self) -> bool {
        self.aliases.is_some()
    }

    pub fn profile(&self, sprite: u16) -> Option<ProfileId> {
        match &self.aliases {
            Some(aliases) => aliases.get(&sprite).copied(),
            None => Some(ProfileId(sprite)),
        }
    }

    fn explicit_profile(&self, sprite: u16) -> Option<ProfileId> {
        self.aliases.as_ref()?.get(&sprite).copied()
    }

    fn explicit_name(&self, sprite: u16) -> Option<&str> {
        self.names
            .get(&self.explicit_profile(sprite)?)
            .map(String::as_str)
    }

    pub(super) fn has_rule(&self, sprite: u16) -> bool {
        self.profile(sprite)
            .is_some_and(|id| self.rules.contains_key(&id))
    }
}

fn valid_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn read_table<K: Ord, T>(
    path: &Path,
    label: &str,
    mut parse_row: impl FnMut(&[&str]) -> Option<Option<(K, T)>>,
) -> io::Result<BTreeMap<K, T>> {
    let script = fs::read_to_string(path)?;
    let mut entries = BTreeMap::new();
    for (index, line) in script.lines().enumerate() {
        let text = line.split('#').next().unwrap_or_default();
        let fields: Vec<_> = text.split_ascii_whitespace().collect();
        if fields.is_empty() {
            continue;
        }
        let fail = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid actor {label} at line {}", index + 1),
            )
        };
        let Some((id, value)) = parse_row(&fields).ok_or_else(fail)? else {
            continue;
        };
        if entries.insert(id, value).is_some() {
            return Err(fail());
        }
    }
    Ok(entries)
}

pub(super) fn run(path: &Path, bindings: &ActorBindings) -> Result<String, Box<dyn Error>> {
    let paths = archives(path)?;
    let mut parsed = 0;
    let mut files = 0;
    let mut instances = 0;
    let mut covered = 0;
    let mut aliased = 0;
    let mut named = 0;
    let mut all_named = 0;
    let mut populated = 0;
    let mut all_ruled = 0;
    let mut all_aliased = 0;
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
        let mut stage_aliased = 0;
        let mut stage_named = 0;
        for object in course.files().iter().flat_map(|file| &file.course.objects) {
            *frequency.entry(object.kind).or_default() += 1;
            stage_instances += 1;
            stage_covered += usize::from(bindings.has_rule(object.kind));
            stage_aliased += usize::from(bindings.explicit_profile(object.kind).is_some());
            stage_named += usize::from(bindings.explicit_name(object.kind).is_some());
        }
        instances += stage_instances;
        covered += stage_covered;
        aliased += stage_aliased;
        named += stage_named;
        if stage_instances > 0 {
            populated += 1;
            all_ruled += usize::from(stage_instances == stage_covered);
            all_aliased += usize::from(stage_instances == stage_aliased);
            all_named += usize::from(stage_instances == stage_named);
        }
    }
    let mut ranked: Vec<_> = frequency.into_iter().collect();
    ranked.sort_unstable_by_key(|&(kind, count)| (std::cmp::Reverse(count), kind));
    let declared_kinds = ranked
        .iter()
        .filter(|&&(id, _)| bindings.has_rule(id))
        .count();
    let aliased_kinds = ranked
        .iter()
        .filter(|&&(id, _)| bindings.explicit_profile(id).is_some())
        .count();
    let named_kinds = ranked
        .iter()
        .filter(|&&(id, _)| bindings.explicit_name(id).is_some())
        .count();
    let mut out = format!(
        "{{\"mode\":\"actor-audit\",\"archives\":{},\"parsed_archives\":{parsed},\"unreadable_archives\":{},\"area_files\":{files},\"archives_with_actors\":{populated},\"actor_instances\":{instances},\"actor_types\":{},\"profile_alias_instances\":{aliased},\"profile_alias_types\":{aliased_kinds},\"archives_with_all_profile_aliases\":{all_aliased},\"profile_name_instances\":{named},\"profile_name_types\":{named_kinds},\"archives_with_all_profile_names\":{all_named},\"behavior_rule_instances\":{covered},\"behavior_rule_types\":{declared_kinds},\"marker_only_instances\":{},\"archives_with_all_actor_rules\":{all_ruled},\"types\":[",
        paths.len(), paths.len() - parsed, ranked.len(), instances - covered
    );
    for (index, (id, count)) in ranked.into_iter().enumerate() {
        let comma = if index == 0 { "" } else { "," };
        let rule = bindings.has_rule(id);
        let profile = bindings
            .explicit_profile(id)
            .map_or_else(|| "null".into(), |id| id.0.to_string());
        write!(out, "{comma}{{\"id\":{id},\"instances\":{count}")?;
        if let Some(name) = bindings.explicit_name(id) {
            // Manifest names are restricted to ASCII letters, digits, '_' or '-'.
            write!(out, ",\"profile_name\":\"{name}\"")?;
        }
        write!(out, ",\"profile_alias\":{profile},\"has_rule\":{rule}}}")?;
    }
    out.push_str("]}");
    Ok(out)
}

pub(super) fn archives(path: &Path) -> io::Result<Vec<PathBuf>> {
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
