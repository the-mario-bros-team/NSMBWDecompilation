//! Versioned little-endian save states for a complete native session.
//!
//! The format stores floats as IEEE-754 bit patterns, uses fixed-width lengths,
//! and writes ordered collections in key order. A snapshot includes stage data
//! so restoring it does not require reloading an archive or reinitializing actors.

use crate::{
    actor::{Aabb, Actor, ActorId, ActorKind, Lifecycle, ProfileId, Vec3},
    audio_cues::AudioCue,
    bosses::{Boss, BossKind, BossState},
    campaign::{Campaign, CampaignCourse, CourseRole},
    hud_state::HudState,
    multiplayer::{CameraFrame, MultiPlayer, Multiplayer, MultiplayerMode},
    player::{Motion, Player, PowerUp},
    session::{GameSession, SessionPhase},
    tile_collision::{Slope, TileCell, TileKind},
    water_ice::{Environment, Hazard, Tide, Wind},
    world::{CourseId, UnlockEdge},
    yoshi::{TongueState, Yoshi, YoshiFood},
};
use game_files::course::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, mem,
};

const MAGIC: &[u8; 4] = b"NRTS";
const VERSION: u16 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    InvalidMagic,
    UnsupportedVersion(u16),
    Truncated,
    InvalidState(&'static str),
    TrailingBytes,
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => f.write_str("invalid native runtime snapshot signature"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported snapshot version {version}")
            }
            Self::Truncated => f.write_str("truncated native runtime snapshot"),
            Self::InvalidState(reason) => write!(f, "invalid snapshot state: {reason}"),
            Self::TrailingBytes => f.write_str("trailing snapshot bytes"),
        }
    }
}

impl std::error::Error for SnapshotError {}

impl GameSession {
    pub fn snapshot(&self) -> Vec<u8> {
        let mut output = MAGIC.to_vec();
        let version = if !self.zone_modifiers.is_empty() {
            VERSION
        } else if self.disconnected != 0 || self.ironman {
            9
        } else if self.dynamics.enabled() {
            8
        } else if !self.area_links.is_empty()
            || !self.area_checkpoints.is_empty()
            || !self.audio.origins.is_empty()
            || self
                .stage
                .as_ref()
                .is_some_and(|stage| !stage.parked.is_empty())
        {
            7
        } else if self.authored_actors.has_advanced_rules() {
            6
        } else if self.course_events.enabled() || self.collision_grid().extended_tiles() {
            5
        } else if self.authored_actors.extended() {
            4
        } else if self.authored_actors.enabled() {
            3
        } else {
            2
        };
        version.write(&mut output);
        self.write(&mut output);
        self.course_play.write(&mut output);
        if version >= 3 {
            self.authored_actors.write(&mut output);
        }
        if version >= 4 {
            self.authored_actors.activated.write(&mut output);
        }
        if version >= 5 {
            self.course_events.write(&mut output);
        }
        if version >= 6 {
            self.authored_actors.advanced.write(&mut output);
        }
        if version >= 7 {
            self.area_links.write(&mut output);
            self.area_checkpoints.write(&mut output);
            self.audio.origins.write(&mut output);
            if let Some(stage) = &self.stage {
                stage.parked.write(&mut output);
            }
        }
        if version >= 8 {
            self.dynamics.write(&mut output);
        }
        if version >= 9 {
            self.disconnected.write(&mut output);
            self.ironman.write(&mut output);
        }
        if version >= 10 {
            self.zone_modifiers.write(&mut output);
        }
        output
    }

    pub fn from_snapshot(bytes: &[u8]) -> Result<Self, SnapshotError> {
        let mut input = Reader(bytes);
        if input.take(MAGIC.len())? != MAGIC {
            return Err(SnapshotError::InvalidMagic);
        }
        let version = u16::read(&mut input)?;
        if !(1..=VERSION).contains(&version) {
            return Err(SnapshotError::UnsupportedVersion(version));
        }
        let mut session = Self::read(&mut input)?;
        if version >= 2 {
            session.course_play = State::read(&mut input)?;
        }
        if version >= 3 {
            session.authored_actors = State::read(&mut input)?;
            if version >= 4 {
                session.authored_actors.activated = State::read(&mut input)?;
            } else if session.authored_actors.extended() {
                return Err(SnapshotError::InvalidState(
                    "extended actor rules require version 4",
                ));
            }
        }
        if version >= 5 {
            session.course_events = State::read(&mut input)?;
        }
        if version >= 6 {
            session.authored_actors.advanced = State::read(&mut input)?;
        } else if session.authored_actors.has_advanced_rules() {
            return Err(SnapshotError::InvalidState(
                "advanced actor rules require version 6",
            ));
        }
        if version >= 7 {
            session.area_links = State::read(&mut input)?;
            session.area_checkpoints = State::read(&mut input)?;
            session.audio.origins = State::read(&mut input)?;
            if let Some(stage) = &mut session.stage {
                stage.parked = State::read(&mut input)?;
            }
        }
        if version >= 8 {
            session.dynamics = State::read(&mut input)?;
        }
        if version >= 9 {
            session.disconnected = State::read(&mut input)?;
            session.ironman = State::read(&mut input)?;
        }
        if version >= 10 {
            session.zone_modifiers = State::read(&mut input)?;
        }
        if !input.0.is_empty() {
            return Err(SnapshotError::TrailingBytes);
        }
        session.validate_snapshot()?;
        Ok(session)
    }

    /// FNV-1a of the canonical snapshot, for fixed-tick replay comparisons.
    pub fn snapshot_digest(&self) -> u64 {
        self.snapshot()
            .into_iter()
            .fold(0xcbf29ce484222325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
            })
    }
}

pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8], SnapshotError> {
        if size > self.0.len() {
            return Err(SnapshotError::Truncated);
        }
        let (head, tail) = self.0.split_at(size);
        self.0 = tail;
        Ok(head)
    }

    fn count(&mut self) -> Result<usize, SnapshotError> {
        let count = usize::read(self)?;
        // Each collection element in this format consumes at least one byte.
        if count > self.0.len() {
            return Err(SnapshotError::Truncated);
        }
        Ok(count)
    }
}

pub(crate) trait State: Sized {
    fn write(&self, output: &mut Vec<u8>);
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError>;
}

macro_rules! integers {
    ($($ty:ty),+ $(,)?) => {$(
        impl State for $ty {
            fn write(&self, output: &mut Vec<u8>) {
                output.extend(self.to_le_bytes());
            }
            fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
                let mut bytes = [0; mem::size_of::<Self>()];
                bytes.copy_from_slice(input.take(mem::size_of::<Self>())?);
                Ok(Self::from_le_bytes(bytes))
            }
        }
    )+};
}
integers!(u8, i8, u16, u32, i32, u64);

impl State for usize {
    fn write(&self, output: &mut Vec<u8>) {
        (*self as u64).write(output);
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        Self::try_from(u64::read(input)?)
            .map_err(|_| SnapshotError::InvalidState("size out of range"))
    }
}

impl State for f32 {
    fn write(&self, output: &mut Vec<u8>) {
        self.to_bits().write(output);
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        Ok(Self::from_bits(u32::read(input)?))
    }
}

impl State for bool {
    fn write(&self, output: &mut Vec<u8>) {
        u8::from(*self).write(output);
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(SnapshotError::InvalidState("invalid boolean")),
        }
    }
}

impl<T: State> State for Option<T> {
    fn write(&self, output: &mut Vec<u8>) {
        self.is_some().write(output);
        if let Some(value) = self {
            value.write(output);
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        bool::read(input)?.then(|| T::read(input)).transpose()
    }
}

impl<T: State> State for Vec<T> {
    fn write(&self, output: &mut Vec<u8>) {
        self.len().write(output);
        for value in self {
            value.write(output);
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        (0..input.count()?).map(|_| T::read(input)).collect()
    }
}

impl<T: State + Default, const N: usize> State for [T; N] {
    fn write(&self, output: &mut Vec<u8>) {
        for value in self {
            value.write(output);
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        let mut result = std::array::from_fn(|_| T::default());
        for value in &mut result {
            *value = T::read(input)?;
        }
        Ok(result)
    }
}

impl<A: State, B: State> State for (A, B) {
    fn write(&self, output: &mut Vec<u8>) {
        self.0.write(output);
        self.1.write(output);
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        Ok((A::read(input)?, B::read(input)?))
    }
}

impl<K: State + Ord, V: State> State for BTreeMap<K, V> {
    fn write(&self, output: &mut Vec<u8>) {
        self.len().write(output);
        for (key, value) in self {
            key.write(output);
            value.write(output);
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        let mut result = Self::new();
        for _ in 0..input.count()? {
            let key = K::read(input)?;
            if result
                .last_key_value()
                .is_some_and(|(last, _)| last >= &key)
            {
                return Err(SnapshotError::InvalidState("map keys out of order"));
            }
            result.insert(key, V::read(input)?);
        }
        Ok(result)
    }
}

impl<T: State + Ord> State for BTreeSet<T> {
    fn write(&self, output: &mut Vec<u8>) {
        self.len().write(output);
        for value in self {
            value.write(output);
        }
    }
    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        let mut result = Self::new();
        for _ in 0..input.count()? {
            let value = T::read(input)?;
            if result.last().is_some_and(|last| last >= &value) {
                return Err(SnapshotError::InvalidState("set elements out of order"));
            }
            result.insert(value);
        }
        Ok(result)
    }
}

macro_rules! state_fields {
    ($name:ty { $($field:tt),+ $(,)? $(; default $($extra:ident),+)? }) => {
        impl $crate::snapshot::State for $name {
            fn write(&self, output: &mut Vec<u8>) {
                $($crate::snapshot::State::write(&self.$field, output);)+
            }
            fn read(input: &mut $crate::snapshot::Reader<'_>) -> Result<Self, $crate::snapshot::SnapshotError> {
                Ok(Self {
                    $($field: $crate::snapshot::State::read(input)?,)+
                    $($($extra: Default::default(),)+)?
                })
            }
        }
    };
}
pub(crate) use state_fields;

macro_rules! state_enum {
    ($name:ty { $($id:literal => $variant:ident $(($value:ident))?),+ $(,)? }) => {
        impl State for $name {
            fn write(&self, output: &mut Vec<u8>) {
                match self {
                    $(Self::$variant $(($value))? => {
                        ($id as u8).write(output);
                        $($value.write(output);)?
                    })+
                }
            }
            fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
                match u8::read(input)? {
                    $($id => Ok(Self::$variant $(({ let $value = State::read(input)?; $value }))?),)+
                    _ => Err(SnapshotError::InvalidState(stringify!($name))),
                }
            }
        }
    };
}

state_enum!(crate::course_play::ForageKind { 0 => Fruit, 1 => Seed });
state_fields!(Vec3 { x, y, z });
state_fields!(Aabb { min, max });
state_fields!(ActorId { 0 });
state_fields!(ProfileId { 0 });
state_enum!(ActorKind { 0 => Player, 1 => Enemy, 2 => Object, 3 => Effect, 4 => Profile(id) });
state_enum!(Lifecycle { 0 => PendingCreate, 1 => Active, 2 => PendingDelete });
state_fields!(Actor {
    id,
    kind,
    position,
    velocity,
    half_extent,
    parent,
    children,
    lifecycle,
    execute_count
});
state_enum!(AudioCue {
    0 => Jump, 1 => Coin, 2 => Stomp, 3 => PowerUp, 4 => Checkpoint, 5 => Goal,
    6 => HurryUp, 7 => AreaChange, 8 => BattleCountdown, 9 => ArenaOpen, 10 => ArenaPhase, 11 => RushClear
});
state_enum!(BossKind { 0 => Koopaling, 1 => BowserJr, 2 => Bowser });
state_enum!(BossState {
    0 => Intro, 1 => Combat, 2 => ShellSpin, 3 => WandAttack, 4 => Chase, 5 => Bridge,
    6 => Defeated, 7 => WorldClear
});
state_fields!(Boss {
    kind,
    state,
    hits,
    position,
    projectile,
    axe_activated,
    demo_triggered
});
state_fields!(HudState {
    timer_seconds,
    lives,
    coins,
    score,
    star_coins,
    timer_frames,
    hurry_up
});
state_enum!(MultiplayerMode { 0 => StoryCoop, 1 => CoinBattle, 2 => FreeForAll });
state_fields!(MultiPlayer {
    id,
    position,
    bubble,
    carried_by,
    coins,
    stars,
    score,
    alive
});
state_fields!(CameraFrame {
    center,
    zoom,
    min,
    max
});
state_fields!(Multiplayer {
    mode,
    players,
    camera
});
state_enum!(PowerUp { 0 => Small, 1 => Super, 2 => Fire, 3 => Ice, 4 => Propeller, 5 => Penguin, 6 => Mini });
state_enum!(Motion { 0 => Grounded, 1 => Airborne, 2 => WallSlide, 3 => Crouching, 4 => GroundPound, 5 => Goal });
state_fields!(Player {
    position,
    velocity,
    power,
    motion,
    facing,
    invincibility,
    coins,
    star_coins,
    jump_hold,
    wall_jump_ready,
    goal_capture,
    collected_tiles
});
state_enum!(SessionPhase { 0 => Title, 1 => SaveSelect, 2 => WorldMap, 3 => Stage, 4 => CourseClear, 5 => GameOver });
state_enum!(TileKind { 0 => Empty, 1 => Solid, 2 => Breakable, 3 => Question, 4 => Coin, 5 => Damage, 6 => Semisolid, 7 => Pipe, 8 => Ice, 9 => Water });
state_enum!(crate::course_events::SwitchTrigger { 0 => Enter, 1 => Interact });
state_enum!(crate::course_events::ChannelChange { 0 => Set, 1 => Clear, 2 => Toggle });
state_enum!(Slope { 0 => Flat, 1 => RisingRight, 2 => RisingLeft, 3 => CeilingRisingRight, 4 => CeilingRisingLeft });
state_fields!(TileCell { flags, kind, slope });
state_fields!(CourseId { world, course });
state_fields!(UnlockEdge {
    from,
    to,
    requires_secret
});
state_enum!(TongueState { 0 => Retracted, 1 => Extending, 2 => Holding, 3 => Retracting });
state_enum!(YoshiFood { 0 => Enemy, 1 => Berry, 2 => Shell, 3 => Fireball });
state_fields!(Yoshi {
    mounted_player,
    position,
    tongue,
    stomach,
    berries,
    flutter_frames,
    velocity
});
state_enum!(CourseRole { 0 => Regular, 1 => Tower, 2 => Castle, 3 => Airship, 4 => StarRoad, 5 => Cannon, 6 => Ambush });
state_enum!(crate::authored_actors::ActorBehavior {
    0 => Pickup, 1 => Patrol, 2 => LaunchPad, 3 => RewardBlock, 4 => BreakableBlock,
    5 => RollingHazard, 6 => RisingHazard, 7 => TransitGate, 8 => MovingPlatform,
    9 => Checkpoint, 10 => Exit, 11 => PowerPickup(power), 12 => ShieldPickup,
    13 => KickableProp, 14 => FallingMass, 15 => OrbitPlatform, 16 => SwingPlatform,
    17 => BalancePlatform, 18 => Medal(slot), 19 => ScoringExit
});
state_enum!(crate::pipes::TransitionKind { 0 => Pipe, 1 => Door });
state_enum!(crate::items::ProjectileKind { 0 => Fireball, 1 => Iceball });
state_fields!(CampaignCourse {
    id,
    role,
    secret_exit,
    star_coins
});
state_fields!(Wind {
    acceleration,
    period,
    active_ticks
});
state_enum!(Hazard { 0 => Lava, 1 => Poison, 2 => Tile, 3 => Scroll });
state_fields!(Tide {
    hazard,
    low,
    high,
    rise_ticks,
    hold_ticks,
    fall_ticks,
    rest_ticks
});
state_fields!(Environment {
    water,
    ice,
    wind,
    gravity_scale,
    tide,
    spotlight_radius
});

impl State for Campaign {
    fn write(&self, output: &mut Vec<u8>) {
        self.courses.len().write(output);
        for course in self.courses.values() {
            course.write(output);
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, SnapshotError> {
        let courses = Vec::<CampaignCourse>::read(input)?;
        if !courses.windows(2).all(|pair| pair[0].id < pair[1].id) {
            return Err(SnapshotError::InvalidState("campaign courses out of order"));
        }
        Self::new(courses).map_err(SnapshotError::InvalidState)
    }
}

state_fields!(Settings {
    unk_0,
    start_entrance,
    unk_11
});
state_fields!(ScrollLimit {
    unk_0,
    unk_4,
    unk_8,
    unk_c,
    id,
    unk_12,
    unk_14,
    unk_16
});
state_fields!(Block3 { unk_0 });
state_fields!(Background { id, unk_2 });
state_fields!(Entrance {
    x,
    y,
    unk_4,
    id,
    dest_file,
    dest_entrance,
    kind,
    unk_c,
    area,
    unk_e,
    unk_f,
    flags,
    unk_12
});
state_fields!(Object {
    kind,
    x,
    y,
    unk_6,
    area,
    unk_d
});
state_fields!(ObjectKind { kind, unk_2 });
state_fields!(Area {
    x,
    y,
    width,
    height,
    color_obj,
    unk_a,
    id,
    unk_d,
    zoom_type,
    zoom_id,
    zoom_change,
    mask_no,
    background_a,
    background_b,
    direction,
    unk_15,
    bgm,
    bgm_mode
});
state_fields!(Block10 {
    unk_0,
    unk_2,
    unk_4,
    unk_6,
    unk_8,
    unk_9
});
state_fields!(ScrollArea { unk_0 });
state_fields!(Run {
    unk_0,
    first,
    count,
    unk_6
});
state_fields!(Node {
    unk_0,
    unk_2,
    unk_4
});
state_fields!(Tile {
    unk_0,
    x,
    y,
    width,
    height
});
state_fields!(Course {
    tilesets,
    settings,
    scroll_limits,
    block3,
    backgrounds_a,
    backgrounds_b,
    entrances,
    objects,
    object_kinds,
    areas,
    block10,
    scroll_areas,
    runs,
    nodes
});
state_fields!(StageFile {
    number,
    course,
    layers
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CollisionGrid, CourseUnlockGraph, SaveSession};

    #[test]
    fn version_one_snapshot_still_loads_without_course_features() {
        let game = GameSession::new(
            &SaveSession::empty_image(),
            CourseUnlockGraph::default(),
            CollisionGrid::default(),
        )
        .unwrap();
        let mut old = MAGIC.to_vec();
        1u16.write(&mut old);
        game.write(&mut old);
        let restored = GameSession::from_snapshot(&old).unwrap();
        assert_eq!(restored.snapshot(), game.snapshot());
    }
}
