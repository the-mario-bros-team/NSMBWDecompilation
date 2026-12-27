//! Fixed-tick environmental physics and presentation state.

use crate::actor::{Aabb, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    pub acceleration: f32,
    /// Ticks per gust cycle. Zero means steady wind.
    pub period: u32,
    pub active_ticks: u32,
}

impl Wind {
    pub fn at(self, tick: u64) -> f32 {
        if self.period == 0 || tick % u64::from(self.period) < u64::from(self.active_ticks) {
            self.acceleration
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    Lava,
    Poison,
    Tile,
    Scroll,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tide {
    pub hazard: Hazard,
    pub low: f32,
    pub high: f32,
    pub rise_ticks: u32,
    pub hold_ticks: u32,
    pub fall_ticks: u32,
    pub rest_ticks: u32,
}

impl Tide {
    /// The tide starts at its low point and repeats on integer tick boundaries.
    pub fn height(self, tick: u64) -> f32 {
        let rise = u64::from(self.rise_ticks);
        let hold = u64::from(self.hold_ticks);
        let fall = u64::from(self.fall_ticks);
        let rest = u64::from(self.rest_ticks);
        let period = rise + hold + fall + rest;
        if period == 0 {
            return self.low;
        }
        let local = tick % period;
        if local < rise {
            self.low + (self.high - self.low) * (local as f32 / self.rise_ticks as f32)
        } else if local < rise + hold {
            self.high
        } else if local < rise + hold + fall {
            self.high
                - (self.high - self.low) * ((local - rise - hold) as f32 / self.fall_ticks as f32)
        } else {
            self.low
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spotlight {
    pub center: Vec3,
    pub radius: f32,
}

impl Spotlight {
    pub fn illuminates(self, point: Vec3) -> bool {
        let x = point.x - self.center.x;
        let y = point.y - self.center.y;
        x * x + y * y <= self.radius * self.radius
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    pub water: Option<Aabb>,
    /// Optional slippery region. Collision geometry is supplied separately.
    pub ice: Option<Aabb>,
    pub wind: Option<Wind>,
    pub gravity_scale: f32,
    pub tide: Option<Tide>,
    pub spotlight_radius: Option<f32>,
}

/// Per-zone authored overrides. Ground effects apply only at contact.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneModifiers {
    pub wind: Option<Wind>,
    pub conveyor: f32,
    /// Retained horizontal momentum on quicksand (0 through 1).
    pub quicksand: Option<f32>,
    pub spotlight: Option<f32>,
}

impl ZoneModifiers {
    pub fn valid(self) -> bool {
        self.wind.is_none_or(|wind| {
            wind.acceleration.is_finite()
                && wind.acceleration.abs() <= 6.0
                && (wind.period == 0 || wind.active_ticks <= wind.period)
        }) && self.conveyor.is_finite()
            && self.conveyor.abs() <= 6.0
            && self
                .quicksand
                .is_none_or(|drag| (0.0..=1.0).contains(&drag))
            && self
                .spotlight
                .is_none_or(|radius| radius.is_finite() && radius > 0.0)
    }

    pub fn environment(self, mut base: Environment) -> Environment {
        base.wind = self.wind.or(base.wind);
        base.spotlight_radius = self.spotlight.or(base.spotlight_radius);
        base
    }

    pub(crate) fn ground(
        self,
        player: &mut crate::Player,
        mut input: crate::Input,
    ) -> crate::Input {
        use crate::player::Motion;
        if matches!(player.motion, Motion::Grounded | Motion::Crouching) {
            if let Some(retained) = self.quicksand {
                player.velocity.x *= retained;
                input.jump_held = false;
            }
            if self.conveyor != 0.0 {
                player.velocity.x = (player.velocity.x + self.conveyor).clamp(-6.0, 6.0);
            }
        }
        input
    }
}

crate::snapshot::state_fields!(ZoneModifiers {
    wind,
    conveyor,
    quicksand,
    spotlight
});

impl Default for Environment {
    fn default() -> Self {
        Self {
            water: None,
            ice: None,
            wind: None,
            gravity_scale: 1.0,
            tide: None,
            spotlight_radius: None,
        }
    }
}

impl Environment {
    pub fn bonus_room() -> Self {
        Self {
            gravity_scale: 0.35,
            ..Self::default()
        }
    }

    pub fn submerged(self, center: Vec3) -> bool {
        self.water.is_some_and(|region| contains(region, center))
    }

    pub fn slippery(self, feet: Vec3) -> bool {
        self.ice.is_some_and(|region| contains(region, feet))
    }

    pub fn hazard_at(self, feet: Vec3, tick: u64) -> Option<Hazard> {
        self.tide
            .filter(|tide| feet.y <= tide.height(tick))
            .map(|tide| tide.hazard)
    }

    pub fn spotlight(self, center: Vec3) -> Option<Spotlight> {
        self.spotlight_radius
            .filter(|r| r.is_finite() && *r > 0.0)
            .map(|radius| Spotlight { center, radius })
    }
}

fn contains(region: Aabb, point: Vec3) -> bool {
    (region.min.x..=region.max.x).contains(&point.x)
        && (region.min.y..=region.max.y).contains(&point.y)
        && (region.min.z..=region.max.z).contains(&point.z)
}
