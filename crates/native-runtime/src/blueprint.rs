//! Editable native course source and bounded binary round trips.
use crate::{
    authored_actors::{ActorBehavior, ActorRules},
    snapshot::{Reader, State},
    stage::{validate_area_links, AreaLink, COURSE_CELL},
    tile_collision::{GridWindow, Slope},
    water_ice::ZoneModifiers,
    Aabb, CollisionGrid, ProfileId, TileCell, TileKind, TransitionKind, Vec3, Wind,
};
use game_files::course::{Area, Course, Entrance, Object, Settings, StageFile};
use std::collections::{BTreeMap, BTreeSet};

const MAGIC: &[u8] = b"NCRS\x01";
pub const MAX_BLUEPRINT_BYTES: usize = 16 * 1024 * 1024;

pub struct Blueprint {
    pub stage: StageFile,
    pub grid: CollisionGrid,
    pub goal: Aabb,
    pub time_limit: u32,
    pub rules: ActorRules,
    pub links: Vec<AreaLink>,
    pub modifiers: BTreeMap<u8, ZoneModifiers>,
}

crate::snapshot::state_fields!(Blueprint {
    stage,
    grid,
    goal,
    time_limit,
    rules,
    links,
    modifiers
});

impl Blueprint {
    pub fn compile(text: &str) -> Result<Self, String> {
        let mut course = None;
        for (line, command) in text.lines().enumerate() {
            let command = command.split('#').next().unwrap_or_default();
            let fields: Vec<_> = command.split_ascii_whitespace().collect();
            let error = |reason| format!("course source line {}: {reason}", line + 1);
            match fields.as_slice() {
                [] => {}
                ["course", width, height, time] if course.is_none() => {
                    course = Some(
                        Self::new(
                            read(width).map_err(error)?,
                            read(height).map_err(error)?,
                            read(time).map_err(error)?,
                        )
                        .map_err(error)?,
                    );
                }
                _ => course
                    .as_mut()
                    .ok_or_else(|| error("start with course WIDTH HEIGHT TIME"))?
                    .apply(&fields)
                    .map_err(error)?,
            }
        }
        let result = course.ok_or("course source has no header")?;
        result.validate()?;
        Ok(result)
    }

    pub fn new(width: usize, height: usize, time_limit: u32) -> Result<Self, &'static str> {
        if width > 4095 || height > 4095 || time_limit == 0 {
            return Err("course dimensions or time are invalid");
        }
        let grid = CollisionGrid::with_window(
            GridWindow::new((0, 0), (width, height)).ok_or("invalid collision grid size")?,
        );
        Ok(Self {
            stage: StageFile {
                number: 1,
                course: Course {
                    tilesets: [[0; 32]; 4],
                    settings: Settings {
                        unk_0: [0; 16],
                        start_entrance: 0,
                        unk_11: [0; 3],
                    },
                    scroll_limits: vec![],
                    block3: vec![],
                    backgrounds_a: vec![],
                    backgrounds_b: vec![],
                    entrances: vec![],
                    objects: vec![],
                    object_kinds: vec![],
                    areas: vec![],
                    block10: vec![],
                    scroll_areas: vec![],
                    runs: vec![],
                    nodes: vec![],
                },
                layers: [None, None, None],
            },
            grid,
            goal: Aabb {
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            },
            time_limit,
            rules: BTreeMap::new(),
            links: Vec::new(),
            modifiers: BTreeMap::new(),
        })
    }

    fn apply(&mut self, fields: &[&str]) -> Result<(), &'static str> {
        match fields {
            ["zone", id, x, y, width, height] => {
                self.stage.course.areas.push(Area {
                    id: read(id)?,
                    x: read(x)?,
                    y: read(y)?,
                    width: read(width)?,
                    height: read(height)?,
                    color_obj: 0,
                    unk_a: 0,
                    unk_d: 0,
                    zoom_type: 0,
                    zoom_id: 0,
                    zoom_change: 0,
                    mask_no: 0,
                    background_a: 0,
                    background_b: 0,
                    direction: 0,
                    unk_15: 0,
                    bgm: 0,
                    bgm_mode: 0,
                });
            }
            ["entry", id, area, x, y] => {
                self.stage.course.entrances.push(Entrance {
                    id: read(id)?,
                    area: read(area)?,
                    x: read(x)?,
                    y: read(y)?,
                    unk_4: [0; 4],
                    dest_file: 0,
                    dest_entrance: u8::MAX,
                    kind: 0,
                    unk_c: 0,
                    unk_e: 0,
                    unk_f: 0,
                    flags: 0,
                    unk_12: [0; 2],
                });
            }
            ["start", id] => self.stage.course.settings.start_entrance = read(id)?,
            ["goal", x, y, width, height] => self.goal = rect([x, y, width, height])?,
            ["link", kind, from, to, x, y, width, height] => {
                self.links.push(AreaLink {
                    source_area: read(from)?,
                    entrance: read(to)?,
                    trigger: rect([x, y, width, height])?,
                    kind: match *kind {
                        "door" => TransitionKind::Door,
                        "pipe" => TransitionKind::Pipe,
                        _ => return Err("unknown link kind"),
                    },
                });
            }
            ["tile", x, y, kind] | ["tile", x, y, kind, _] => {
                let x = read(x)?;
                let y = read(y)?;
                if !self.grid.contains(x, y) {
                    return Err("tile is outside the collision grid");
                }
                let kind = match *kind {
                    "empty" => TileKind::Empty,
                    "solid" => TileKind::Solid,
                    "thin" => TileKind::Semisolid,
                    "damage" => TileKind::Damage,
                    "pipe" => TileKind::Pipe,
                    "breakable" => TileKind::Breakable,
                    "question" => TileKind::Question,
                    "coin" => TileKind::Coin,
                    "ice" => TileKind::Ice,
                    "water" => TileKind::Water,
                    _ => return Err("unknown tile kind"),
                };
                let slope = match fields.get(4).copied().unwrap_or("flat") {
                    "flat" => Slope::Flat,
                    "right" => Slope::RisingRight,
                    "left" => Slope::RisingLeft,
                    "ceiling-right" => Slope::CeilingRisingRight,
                    "ceiling-left" => Slope::CeilingRisingLeft,
                    _ => return Err("unknown tile slope"),
                };
                self.grid
                    .set(x, y, TileCell::for_kind(kind).on_slope(slope));
            }
            ["actor", zone, name, x, y] => {
                let kind = u16::try_from(self.stage.course.objects.len() + 1)
                    .map_err(|_| "too many actors")?;
                let behavior = ActorBehavior::from_name(name).ok_or("unknown actor behavior")?;
                self.stage.course.objects.push(Object {
                    kind,
                    x: read(x)?,
                    y: read(y)?,
                    area: read(zone)?,
                    unk_6: [0; 6],
                    unk_d: [0; 3],
                });
                self.rules.insert(ProfileId(kind), behavior);
            }
            ["modifiers", zone, wind, belt, drag, light] => {
                let optional = |value| {
                    if value == "-" {
                        Ok(None)
                    } else {
                        read(value).map(Some)
                    }
                };
                let wind = optional(wind)?.map(|acceleration| Wind {
                    acceleration,
                    period: 0,
                    active_ticks: 0,
                });
                let modifier = ZoneModifiers {
                    wind,
                    conveyor: read(belt)?,
                    quicksand: optional(drag)?,
                    spotlight: optional(light)?,
                };
                if self.modifiers.insert(read(zone)?, modifier).is_some() {
                    return Err("duplicate zone modifiers");
                }
            }
            _ => return Err("unknown or incomplete course command"),
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let file = &self.stage;
        let course = &file.course;
        let (width, height) = self.grid.dimensions();
        let point_valid = |x: u16, y: u16| self.grid.contains(usize::from(x), usize::from(y));
        if width > 4095
            || height > 4095
            || width == 0
            || height == 0
            || self.grid.origin() != (0, 0)
            || self.time_limit == 0
            || !valid_rect(self.goal)
        {
            return Err("invalid course dimensions, time or goal");
        }
        let mut zones = BTreeSet::new();
        if course.areas.is_empty()
            || course.areas.iter().any(|area| {
                !zones.insert(area.id)
                    || area.width == 0
                    || area.height == 0
                    || usize::from(area.x) + usize::from(area.width) > width * 16
                    || usize::from(area.y) + usize::from(area.height) > height * 16
            })
        {
            return Err("invalid or duplicate zone");
        }

        let mut entrances = BTreeSet::new();
        if course.entrances.iter().any(|entry| {
            !entrances.insert(entry.id)
                || !zones.contains(&entry.area)
                || entry.dest_file != 0
                || !point_valid(entry.x, entry.y)
        }) || !entrances.contains(&course.settings.start_entrance)
        {
            return Err("invalid, duplicate or missing start entrance");
        }
        let mut actors = BTreeSet::new();
        if course.objects.iter().any(|actor| {
            !actors.insert(actor.kind)
                || !zones.contains(&actor.area)
                || !point_valid(actor.x, actor.y)
                || !self.rules.contains_key(&ProfileId(actor.kind))
        }) || actors.len() != self.rules.len()
        {
            return Err("invalid or unbound authored actor");
        }
        if self
            .modifiers
            .iter()
            .any(|(zone, modifiers)| !zones.contains(zone) || !modifiers.valid())
        {
            return Err("invalid zone modifiers");
        }
        validate_area_links(file, &self.links)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut bytes = MAGIC.to_vec();
        self.write(&mut bytes);
        let seal = digest(&bytes);
        bytes.extend(seal.to_le_bytes());
        Ok(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < MAGIC.len() + 8
            || bytes.len() > MAX_BLUEPRINT_BYTES
            || !bytes.starts_with(MAGIC)
        {
            return Err("invalid course image header or size");
        }
        let (data, seal) = bytes.split_at(bytes.len() - 8);
        if digest(data).to_le_bytes() != seal {
            return Err("course image checksum mismatch");
        }
        let mut reader = Reader(&data[MAGIC.len()..]);
        let course = Self::read(&mut reader).map_err(|_| "malformed course image")?;
        if !reader.0.is_empty() {
            return Err("trailing course image data");
        }
        course.validate()?;
        Ok(course)
    }

    pub fn start(&self) -> Option<Vec3> {
        let entrance = self
            .stage
            .course
            .entrances
            .iter()
            .find(|entry| entry.id == self.stage.course.settings.start_entrance)?;
        Some(Vec3 {
            x: f32::from(entrance.x) * COURSE_CELL,
            y: f32::from(entrance.y) * COURSE_CELL,
            z: 0.0,
        })
    }
}

fn read<T: std::str::FromStr>(s: &str) -> Result<T, &'static str> {
    s.parse().map_err(|_| "invalid numeric value")
}
fn valid_rect(bounds: Aabb) -> bool {
    let Aabb { min, max } = bounds;
    [min.x, min.y, min.z, max.x, max.y, max.z]
        .into_iter()
        .all(f32::is_finite)
        && min.x < max.x
        && min.y < max.y
        && min.z <= max.z
}
fn rect([x, y, width, height]: [&str; 4]) -> Result<Aabb, &'static str> {
    let (x, y) = (read::<f32>(x)?, read::<f32>(y)?);
    let rect = Aabb {
        min: Vec3 { x, y, z: -1.0 },
        max: Vec3 {
            x: x + read::<f32>(width)?,
            y: y + read::<f32>(height)?,
            z: 1.0,
        },
    };
    if !valid_rect(rect) {
        return Err("invalid rectangle");
    }
    Ok(rect)
}
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CourseId, CourseUnlockGraph, GameSession, Input, MultiplayerMode, SaveSession, StageRuntime,
    };

    const SOURCE: &str = "course 32 12 90\nzone 1 0 0 256 192\nzone 2 256 0 256 192\nentry 1 1 3 2\nentry 2 2 18 2\nstart 1\ngoal 430 0 40 100\nlink door 1 2 30 0 75 100\nmodifiers 1 1 0.5 0.7 48\nmodifiers 2 - -0.5 - 64\n";

    fn verify_kind(kind: &str) {
        let course = Blueprint::compile(&format!(
            "{SOURCE}actor 1 {kind} 3 2\nactor 2 {kind} 18 2\n"
        ))
        .unwrap();
        let bytes = course.to_bytes().unwrap();
        let decoded = Blueprint::from_bytes(&bytes).unwrap();
        assert!(bytes == decoded.to_bytes().unwrap());
        let install = |course: Blueprint| {
            let profiles = course
                .rules
                .keys()
                .map(|&ProfileId(id)| (id, ProfileId(id)))
                .collect();
            let spawn = course.start().unwrap();
            let stage = StageRuntime::boot(course.stage, profiles).unwrap();
            let mut game = GameSession::new(
                &SaveSession::empty_image(),
                CourseUnlockGraph::default(),
                course.grid,
            )
            .unwrap();
            game.enter_stage(
                CourseId::new(0, 0).unwrap(),
                stage,
                2,
                MultiplayerMode::StoryCoop,
            )
            .unwrap();
            game.configure_actor_rules(course.rules).unwrap();
            game.configure_area_links(course.links).unwrap();
            game.configure_zone_modifiers(course.modifiers).unwrap();
            for player in &mut game.players {
                player.position = spawn;
            }
            game
        };
        let mut first = install(course);
        let mut second = install(decoded);
        for input in [
            Input {
                interact: true,
                ..Default::default()
            },
            Input::default(),
            Input {
                jump: true,
                ..Default::default()
            },
        ] {
            assert_eq!(
                first.tick(&[input]).unwrap(),
                second.tick(&[input]).unwrap()
            );
            assert_eq!(first.snapshot_digest(), second.snapshot_digest());
        }
        assert_eq!(first.active_stage().unwrap().current_area(), 2);
    }

    macro_rules! kinds {
        ($($test:ident => $kind:literal),+ $(,)?) => { $(#[test] fn $test() { verify_kind($kind); })+ };
    }
    kinds!(
        authored_pickup => "pickup",
        authored_patrol => "patrol",
        authored_launch_pad => "launch-pad",
        authored_reward_block => "reward-block",
        authored_breakable_block => "breakable-block",
        authored_rolling_hazard => "rolling-hazard",
        authored_rising_hazard => "rising-hazard",
        authored_transit_gate => "transit-gate",
        authored_moving_platform => "moving-platform",
        authored_checkpoint => "checkpoint",
        authored_exit => "exit",
        authored_flare_pickup => "flare-pickup",
        authored_frost_pickup => "frost-pickup",
        authored_rotor_pickup => "rotor-pickup",
        authored_current_pickup => "current-pickup",
        authored_compact_pickup => "compact-pickup",
        authored_shield_pickup => "shield-pickup",
        authored_kickable_prop => "kickable-prop",
        authored_falling_mass => "falling-mass",
        authored_orbit_platform => "orbit-platform",
        authored_swing_platform => "swing-platform",
        authored_balance_platform => "balance-platform",
        authored_medal_1 => "medal-1",
        authored_medal_2 => "medal-2",
        authored_medal_3 => "medal-3",
        authored_scoring_exit => "scoring-exit",
    );

    #[test]
    fn builder_rejects_unknown_actor_labels_at_the_source_line() {
        let result = Blueprint::compile(&format!("{SOURCE}actor 1 unknown 0 0\n"));
        assert_eq!(
            result.err().unwrap(),
            "course source line 11: unknown actor behavior"
        );
    }

    #[test]
    fn builder_rejects_tiles_outside_the_allocation() {
        assert!(Blueprint::compile(&format!("{SOURCE}tile 32 0 solid\n")).is_err());
    }

    #[test]
    fn builder_rejects_non_finite_goals() {
        assert!(Blueprint::compile(&format!("{SOURCE}goal NaN 0 8 30\n")).is_err());
    }

    #[test]
    fn builder_rejects_duplicate_zone_ids() {
        assert!(Blueprint::compile(&format!("{SOURCE}zone 1 0 0 1 1\n")).is_err());
    }

    #[test]
    fn builder_rejects_links_to_missing_entrances() {
        assert!(Blueprint::compile(&format!("{SOURCE}link pipe 2 43 0 0 20 20\n")).is_err());
    }

    #[test]
    fn builder_rejects_modifiers_for_an_unregistered_zone() {
        assert!(Blueprint::compile(&format!("{SOURCE}modifiers 8 - 0 - -\n")).is_err());
    }

    #[test]
    fn builder_rejects_bad_digest_before_decoding_structure() {
        let mut bytes = Blueprint::compile(SOURCE).unwrap().to_bytes().unwrap();
        bytes[17] ^= 1;
        assert_eq!(
            Blueprint::from_bytes(&bytes).err().unwrap(),
            "course image checksum mismatch"
        );
    }

    #[test]
    fn builder_rejects_empty_or_oversized_course_grids() {
        assert!(Blueprint::new(0, 32, 90).is_err());
        assert!(Blueprint::new(4095, 4095, 90).is_err());
    }

    #[test]
    fn builder_keeps_slope_ice_hazard_and_pipe_cells_after_encoding() {
        let course = Blueprint::compile(&format!(
            "{SOURCE}tile 0 0 solid right\ntile 1 0 ice\ntile 2 0 damage\ntile 3 0 pipe\n"
        ))
        .unwrap();
        let decoded = Blueprint::from_bytes(&course.to_bytes().unwrap()).unwrap();
        assert_eq!(decoded.grid.cell(0, 0).slope, Slope::RisingRight);
        assert_eq!(decoded.grid.cell(1, 0).kind, TileKind::Ice);
        assert_eq!(decoded.grid.cell(2, 0).kind, TileKind::Damage);
        assert_eq!(decoded.grid.cell(3, 0).kind, TileKind::Pipe);
    }
}
