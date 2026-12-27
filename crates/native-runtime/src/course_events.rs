//! Events and conduit routes for caller-authored courses.
use crate::{player::Motion, Aabb, AudioCue, AudioCueQueue, CollisionGrid, Player, TileKind, Vec3};
use std::collections::BTreeSet;

/// Location IDs can describe a union of rectangles in native world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocationRect {
    pub id: u16,
    pub bounds: Aabb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchTrigger {
    Enter,
    Interact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelChange {
    Set,
    Clear,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventSwitch {
    pub location: u16,
    pub channel: u8,
    pub trigger: SwitchTrigger,
    pub change: ChannelChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConduitRoute {
    pub source: u16,
    pub destination: u16,
    /// If supplied, the channel must be set before the conduit can be used.
    pub channel: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CourseEvents {
    pub initial_channels: u64,
    pub locations: Vec<LocationRect>,
    pub switches: Vec<EventSwitch>,
    pub conduits: Vec<ConduitRoute>,
}

impl CourseEvents {
    pub fn validate(&self) -> Result<(), &'static str> {
        let mut ids = BTreeSet::new();
        let mut repeated = BTreeSet::new();
        for location in &self.locations {
            let Aabb { min, max } = location.bounds;
            if ![min.x, min.y, min.z, max.x, max.y, max.z]
                .into_iter()
                .all(f32::is_finite)
                || min.x >= max.x
                || min.y >= max.y
                || min.z > max.z
            {
                return Err("invalid event location bounds");
            }
            if !ids.insert(location.id) {
                repeated.insert(location.id);
            }
        }
        if self
            .switches
            .iter()
            .any(|switch| switch.channel >= 64 || !ids.contains(&switch.location))
        {
            return Err("invalid event switch");
        }
        let mut sources = BTreeSet::new();
        if self.conduits.iter().any(|route| {
            route.source == route.destination
                || !ids.contains(&route.source)
                || !ids.contains(&route.destination)
                || repeated.contains(&route.destination)
                || route.channel.is_some_and(|channel| channel >= 64)
                || !sources.insert(route.source)
        }) {
            return Err("invalid or ambiguous conduit route");
        }
        Ok(())
    }

    fn contains(&self, id: u16, position: Vec3) -> bool {
        let point = Aabb::around(position, Vec3::ZERO);
        self.locations
            .iter()
            .any(|loc| loc.id == id && loc.bounds.intersects(point))
    }
}

#[derive(Default)]
pub(crate) struct EventState {
    spec: CourseEvents,
    pub(crate) channels: u64,
    was_occupied: Vec<bool>,
}

impl EventState {
    pub(crate) fn new(spec: CourseEvents) -> Self {
        Self {
            channels: spec.initial_channels,
            was_occupied: vec![false; spec.switches.len()],
            spec,
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.spec != CourseEvents::default()
    }

    pub(crate) fn valid(&self) -> bool {
        self.was_occupied.len() == self.spec.switches.len() && self.spec.validate().is_ok()
    }

    pub(crate) fn tick(
        &mut self,
        players: &mut [Player],
        walking: [bool; 4],
        interact: &mut [bool; 4],
        grid: &CollisionGrid,
        audio: &mut AudioCueQueue,
    ) -> [bool; 4] {
        // Each switch fires at most once per tick for the whole party.
        for (switch, previous) in self.spec.switches.iter().zip(&mut self.was_occupied) {
            let inside = |(seat, player): (usize, &Player)| {
                walking[seat] && self.spec.contains(switch.location, player.position)
            };
            let occupied = players.iter().enumerate().any(inside);
            let triggered = match switch.trigger {
                SwitchTrigger::Enter => occupied && !*previous,
                SwitchTrigger::Interact => players
                    .iter()
                    .enumerate()
                    .any(|(seat, player)| interact[seat] && inside((seat, player))),
            };
            *previous = occupied;
            if triggered {
                let mask = 1_u64 << switch.channel;
                match switch.change {
                    ChannelChange::Set => self.channels |= mask,
                    ChannelChange::Clear => self.channels &= !mask,
                    ChannelChange::Toggle => self.channels ^= mask,
                }
            }
        }

        let mut moved = [false; 4];
        for (seat, player) in players.iter_mut().enumerate() {
            if !walking[seat] || !interact[seat] || grid.kind_at(player.position) != TileKind::Pipe
            {
                continue;
            }
            let Some(route) = self.spec.conduits.iter().find(|route| {
                route
                    .channel
                    .is_none_or(|c| self.channels & (1_u64 << c) != 0)
                    && self.spec.contains(route.source, player.position)
            }) else {
                continue;
            };
            let Some(rect) = self
                .spec
                .locations
                .iter()
                .find(|loc| loc.id == route.destination)
            else {
                continue;
            };
            let Aabb { min, max } = rect.bounds;
            player.position = Vec3 {
                x: min.x.midpoint(max.x),
                y: min.y.midpoint(max.y),
                z: min.z.midpoint(max.z),
            };
            player.velocity = Vec3::ZERO;
            player.motion = Motion::Airborne;
            player.jump_hold = 0;
            player.wall_jump_ready = false;
            interact[seat] = false;
            moved[seat] = true;
            audio.emit(AudioCue::AreaChange);
        }
        moved
    }
}

crate::snapshot::state_fields!(LocationRect { id, bounds });
crate::snapshot::state_fields!(EventSwitch {
    location,
    channel,
    trigger,
    change
});
crate::snapshot::state_fields!(ConduitRoute {
    source,
    destination,
    channel
});
crate::snapshot::state_fields!(CourseEvents {
    initial_channels,
    locations,
    switches,
    conduits
});
crate::snapshot::state_fields!(EventState {
    spec,
    channels,
    was_occupied
});
