//! Stateful combat, props, moving obstacles and goals for authored actors.
use super::{ActorBehavior, ActorEvents, ActorRules, Contacts};
use crate::{
    render_list::{Marker, Sprite},
    Aabb, Actor, ActorId, ActorKind, ActorRegistry, AudioCue, AudioCueQueue, CollisionGrid,
    HudState, Lifecycle, Player, PowerUp, Projectile, ProjectileKind, Vec3,
};
use std::collections::BTreeMap;

const PROP_SIZE: Vec3 = Vec3 {
    x: 4.0,
    y: 4.0,
    z: 4.0,
};
const SHOT_SIZE: Vec3 = Vec3 {
    x: 3.0,
    y: 3.0,
    z: 3.0,
};

#[derive(Clone, Copy, Default)]
struct Prop {
    carrier: Option<u8>,
    velocity: Vec3,
}

#[derive(Clone, Copy)]
struct Shot {
    projectile: Projectile,
    ttl: u8,
}

#[derive(Clone, Copy)]
struct Finish {
    seat: u8,
    base_y: f32,
    remaining: u8,
    bonus: u32,
}

#[derive(Default)]
pub(crate) struct AdvancedActors {
    origins: BTreeMap<ActorId, Vec3>,
    props: BTreeMap<ActorId, Prop>,
    frozen: BTreeMap<ActorId, u8>,
    shots: [Option<Shot>; 4],
    spin_held: [bool; 4],
    shield: [u8; 4],
    pub(crate) medals: u8,
    finish: Option<Finish>,
}

impl ActorBehavior {
    pub(super) fn hostile(self) -> bool {
        use ActorBehavior::*;
        matches!(self, Patrol | RollingHazard | RisingHazard | FallingMass)
    }
}

fn is_target(actor: &Actor, rules: &ActorRules) -> bool {
    matches!(actor.kind, ActorKind::Profile(profile)
        if rules.get(&profile).is_some_and(|behavior| behavior.hostile()))
        && actor.lifecycle != Lifecycle::PendingDelete
}

impl AdvancedActors {
    pub(super) fn valid(&self) -> bool {
        let finite = |p: Vec3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
        self.medals <= 7
            && self.origins.values().copied().all(finite)
            && self
                .props
                .values()
                .all(|p| p.carrier.is_none_or(|seat| seat < 4) && finite(p.velocity))
            && self.shots.iter().flatten().all(|s| {
                s.ttl > 0 && finite(s.projectile.position) && finite(s.projectile.velocity)
            })
            && self.finish.is_none_or(|finish| {
                finish.seat < 4 && finish.remaining <= 18 && finish.base_y.is_finite()
            })
    }

    pub(super) fn leave_area(&mut self) {
        self.shots.fill(None);
        for prop in self.props.values_mut() {
            prop.carrier = None;
        }
    }

    pub(super) fn advance(
        &mut self,
        registry: &mut ActorRegistry,
        rules: &ActorRules,
        grid: &CollisionGrid,
        contacts: &mut Contacts<'_>,
        events: &mut ActorEvents,
    ) {
        let parked = |id| contacts.parked.values().any(|area| area.contains(id));
        let present = |id| registry.get(id).is_some() || parked(id);
        self.origins.retain(|id, _| present(*id));
        self.frozen.retain(|id, timer| {
            if registry.get(*id).is_some() {
                *timer = timer.saturating_sub(1);
                *timer != 0
            } else {
                parked(*id)
            }
        });
        self.props.retain(|id, _| present(*id));
        for (seat, player) in contacts.players.iter().enumerate() {
            self.shield[seat] = self.shield[seat].saturating_sub(1);
            let spin = contacts.inputs.get(seat).is_some_and(|input| input.spin);
            if spin && !self.spin_held[seat] && contacts.active[seat] && self.shots[seat].is_none()
            {
                let kind = match player.power {
                    PowerUp::Fire => Some(ProjectileKind::Fireball),
                    PowerUp::Ice => Some(ProjectileKind::Iceball),
                    _ => None,
                };
                if let Some(kind) = kind {
                    self.shots[seat] = Some(Shot {
                        projectile: Projectile {
                            kind,
                            position: player.position,
                            velocity: Vec3 {
                                x: f32::from(player.facing) * 6.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            active: true,
                        },
                        ttl: 32,
                    });
                }
            }
            self.spin_held[seat] = spin;
        }
        for slot in &mut self.shots {
            let Some(shot) = slot else { continue };
            let mut step = shot.projectile.velocity;
            let impact = grid.resolve(&mut shot.projectile.position, &mut step, SHOT_SIZE);
            shot.ttl -= 1;
            let target = registry
                .iter()
                .find(|actor| is_target(actor, rules) && shot.projectile.hits(actor.bounds()));
            if let Some(actor) = target {
                if shot.projectile.kind == ProjectileKind::Iceball {
                    self.frozen.insert(actor.id, 90);
                    events.ice_shattered = true;
                } else {
                    let id = actor.id;
                    events.ice_shattered |= self.frozen.contains_key(&id);
                    events.deleted |= registry.request_delete(id);
                    contacts.hud.score = contacts.hud.score.saturating_add(150);
                }
                contacts.audio.emit(AudioCue::Stomp);
                *slot = None;
            } else if shot.ttl == 0
                || impact.wall_left
                || impact.wall_right
                || impact.ceiling
                || impact.grounded
            {
                *slot = None;
            }
        }
        for (&id, prop) in &mut self.props {
            let Some(actor) = registry.get_mut(id) else {
                continue;
            };
            if let Some(seat) = prop.carrier {
                let seat = usize::from(seat);
                if let Some(player) = contacts.players.get(seat).filter(|_| contacts.active[seat]) {
                    let direction = f32::from(player.facing);
                    actor.position = player.position.translated(Vec3 {
                        x: 12.0 * direction,
                        y: 4.0,
                        z: 0.0,
                    });
                    if !contacts.interact[seat] {
                        continue;
                    }
                    contacts.interact[seat] = false;
                    prop.velocity = Vec3 {
                        x: 6.0 * direction,
                        y: 2.0,
                        z: 0.0,
                    };
                    contacts.audio.emit(AudioCue::Stomp);
                }
                prop.carrier = None;
            }
            prop.velocity.y = (prop.velocity.y - 0.35).max(-6.0);
            grid.resolve(&mut actor.position, &mut prop.velocity, PROP_SIZE);
            let area = Aabb::around(actor.position, PROP_SIZE);
            if prop.velocity.x.abs() >= 1.0 {
                let target = registry
                    .iter()
                    .find(|a| is_target(a, rules) && area.intersects(a.bounds()));
                if let Some(target) = target {
                    let id = target.id;
                    events.ice_shattered |= self.frozen.contains_key(&id);
                    events.deleted |= registry.request_delete(id);
                    prop.velocity.x = 0.0;
                    contacts.hud.score = contacts.hud.score.saturating_add(150);
                    contacts.audio.emit(AudioCue::Stomp);
                }
            }
        }
    }

    pub(super) fn kick_prop(&mut self, actor: &Actor, facing: i8) -> bool {
        let prop = self.props.entry(actor.id).or_default();
        if prop.carrier.is_some() {
            return false;
        }
        prop.velocity = Vec3 {
            x: f32::from(facing) * 6.0,
            y: 2.0,
            z: 0.0,
        };
        true
    }

    pub(super) fn take_prop(&mut self, actor: &Actor, seat: usize) -> bool {
        if self
            .props
            .values()
            .any(|prop| prop.carrier == Some(seat as u8))
        {
            return false;
        }
        let prop = self.props.entry(actor.id).or_default();
        if prop.carrier.is_some() {
            return false;
        }
        *prop = Prop {
            carrier: Some(seat as u8),
            velocity: Vec3::ZERO,
        };
        true
    }

    pub(crate) fn shield_active(&self, seat: usize) -> bool {
        self.shield.get(seat).is_some_and(|timer| *timer != 0)
    }

    pub(super) fn grant_shield(
        &mut self,
        seat: usize,
        player: &mut Player,
        audio: &mut AudioCueQueue,
    ) {
        self.shield[seat] = 150;
        player.invincibility = player.invincibility.max(150);
        audio.emit(AudioCue::PowerUp);
    }

    pub(super) fn melee(
        &self,
        seat: usize,
        player: &Player,
        grid: &CollisionGrid,
        contacts: &crate::Input,
    ) -> bool {
        self.shield[seat] != 0
            || (contacts.spin
                && ((player.power == PowerUp::Propeller && player.velocity.y > 1.0)
                    || (player.power == PowerUp::Penguin
                        && player.velocity.x.abs() > 2.0
                        && grid.kind_at(player.position) == crate::TileKind::Water)))
    }

    pub(super) fn frozen(&self, id: ActorId) -> bool {
        self.frozen.contains_key(&id)
    }

    pub(super) fn move_actor(
        &mut self,
        actor: &mut Actor,
        behavior: ActorBehavior,
        grid: &CollisionGrid,
        contacts: &Contacts<'_>,
    ) {
        use ActorBehavior::*;
        if !matches!(
            behavior,
            OrbitPlatform | SwingPlatform | BalancePlatform | FallingMass
        ) {
            return;
        }
        let home = *self.origins.entry(actor.id).or_insert(actor.position);
        let frame = actor.execute_count;
        let target = match behavior {
            OrbitPlatform => {
                let t = frame % 96;
                Vec3 {
                    x: triangle(t, 96, 24),
                    y: triangle(t + 24, 96, 12) - 12.0,
                    z: 0.0,
                }
                .translated(home)
            }
            SwingPlatform => {
                let x = triangle(frame, 128, 32);
                Vec3 {
                    x,
                    y: x.abs() * 0.5,
                    z: 0.0,
                }
                .translated(home)
            }
            BalancePlatform => {
                let top = actor.bounds().max.y;
                let loaded = contacts.players.iter().enumerate().any(|(seat, player)| {
                    contacts.active[seat]
                        && (contacts.before_feet[seat] - top).abs() < 0.1
                        && (player.position.x - actor.position.x).abs() <= actor.half_extent.x + 5.0
                        && (player.position.z - actor.position.z).abs() <= actor.half_extent.z
                });
                let y = if loaded {
                    (actor.position.y - 0.75).max(home.y - 20.0)
                } else {
                    (actor.position.y + 0.75).min(home.y)
                };
                Vec3 { y, ..home }
            }
            FallingMass => {
                let t = frame % 96;
                let depth = match t {
                    0..=31 => 0.0,
                    32..=44 => ((t - 32) * (t - 32)) as f32 / 3.0,
                    45..=56 => 48.0,
                    _ => 48.0 * (96 - t) as f32 / 40.0,
                };
                Vec3 {
                    y: home.y - depth,
                    ..home
                }
            }
            _ => return,
        };
        let mut step = Vec3 {
            x: target.x - actor.position.x,
            y: target.y - actor.position.y,
            z: 0.0,
        };
        grid.resolve(&mut actor.position, &mut step, actor.half_extent);
    }

    pub(super) fn scoring_exit(
        &mut self,
        actors: &ActorRegistry,
        rules: &ActorRules,
        players: &mut [Player],
        active: [bool; 4],
        hud: &mut HudState,
        audio: &mut AudioCueQueue,
    ) -> Option<bool> {
        if let Some(finish) = &mut self.finish {
            let player = players.get_mut(usize::from(finish.seat))?;
            if finish.remaining > 0 {
                finish.remaining -= 1;
                player.position.y += (finish.base_y - player.position.y).clamp(-1.5, 1.5);
                if finish.remaining == 0 {
                    hud.score = hud.score.saturating_add(finish.bonus);
                }
            }
            return Some(finish.remaining == 0);
        }
        for (seat, player) in players.iter_mut().enumerate() {
            if !active[seat] {
                continue;
            }
            let goal = actors.iter().find(|actor| {
                matches!(actor.kind, ActorKind::Profile(profile) if rules.get(&profile) == Some(&ActorBehavior::ScoringExit))
                    && actor.lifecycle == Lifecycle::Active && super::touching(player, actor)
            });
            if let Some(goal) = goal {
                let base_y = goal.bounds().min.y + 12.0;
                let bonus = 100 + ((player.position.y - base_y).clamp(0.0, 20.0) as u32) * 10;
                player.position.x = goal.position.x;
                player.capture_goal(audio);
                self.finish = Some(Finish {
                    seat: seat as u8,
                    base_y,
                    remaining: 18,
                    bonus,
                });
                return Some(false);
            }
        }
        None
    }

    pub(super) fn sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        self.shots.iter().enumerate().filter_map(|(seat, slot)| {
            slot.map(|shot| Sprite {
                actor: ActorId(u64::MAX - 64 - seat as u64),
                position: shot.projectile.position,
                resource: Marker::Particle as u32,
                layer: 3,
            })
        })
    }
}

/// A periodic, integer phase with linear motion between the turning points.
fn triangle(tick: u64, period: u64, amplitude: i32) -> f32 {
    let t = (tick % period + period / 4) % period;
    let leg = t.min(period - t) as f32;
    amplitude as f32 * (4.0 * leg / period as f32 - 1.0)
}

crate::snapshot::state_fields!(Prop { carrier, velocity });
crate::snapshot::state_fields!(Shot { projectile, ttl });
crate::snapshot::state_fields!(Finish {
    seat,
    base_y,
    remaining,
    bonus
});
crate::snapshot::state_fields!(crate::items::Projectile {
    kind,
    position,
    velocity,
    active
});
crate::snapshot::state_fields!(AdvancedActors {
    origins,
    props,
    frozen,
    shots,
    spin_held,
    shield,
    medals,
    finish
});
