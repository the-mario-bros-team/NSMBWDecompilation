//! Fixed-tick behaviors for explicitly authored stage actor profiles.
use crate::{
    actor::{Actor, ActorId, ActorKind, ActorRegistry, Lifecycle, ProfileId, Vec3},
    player::{Motion, Player},
    render_list::Marker,
    AudioCue, AudioCueQueue, CollisionGrid, HudState,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorBehavior {
    Pickup,
    Patrol,
    LaunchPad,
}

pub type ActorRules = BTreeMap<ProfileId, ActorBehavior>;

#[derive(Clone, Copy, Debug)]
struct Patrol {
    home: f32,
    direction: i8,
}

#[derive(Default)]
pub(crate) struct AuthoredActors {
    rules: ActorRules,
    patrols: BTreeMap<ActorId, Patrol>,
}

pub(crate) struct Contacts<'a> {
    pub players: &'a mut [Player],
    pub before_feet: [f32; 4],
    pub active: [bool; 4],
    pub hud: &'a mut HudState,
    pub audio: &'a mut AudioCueQueue,
}

impl AuthoredActors {
    pub fn new(rules: ActorRules) -> Self {
        Self {
            rules,
            patrols: BTreeMap::new(),
        }
    }

    pub fn enabled(&self) -> bool {
        !self.rules.is_empty()
    }

    pub fn marker(&self, profile: ProfileId) -> u32 {
        match self.rules.get(&profile) {
            Some(ActorBehavior::Pickup) => Marker::Item as u32,
            Some(ActorBehavior::Patrol) => Marker::Enemy as u32,
            Some(ActorBehavior::LaunchPad) => Marker::Object as u32,
            None => u32::from(profile.0),
        }
    }

    pub fn valid(&self) -> bool {
        self.patrols
            .values()
            .all(|patrol| patrol.home.is_finite() && matches!(patrol.direction, -1 | 1))
    }

    pub fn tick(
        &mut self,
        registry: &mut ActorRegistry,
        grid: &CollisionGrid,
        contacts: Contacts<'_>,
    ) -> bool {
        let actors: Vec<_> = registry
            .iter()
            .filter_map(|actor| {
                let ActorKind::Profile(profile) = actor.kind else {
                    return None;
                };
                let behavior = *self.rules.get(&profile)?;
                (actor.lifecycle != Lifecycle::PendingDelete).then_some((actor.id, behavior))
            })
            .collect();
        let mut pending_deletes = false;
        for (id, behavior) in actors {
            let Some(actor) = registry.get_mut(id) else {
                continue;
            };
            if behavior == ActorBehavior::Patrol {
                let patrol = self.patrols.entry(id).or_insert(Patrol {
                    home: actor.position.x,
                    direction: 1,
                });
                step_patrol(actor, patrol, grid);
            }
            let mut consumed = false;
            for ((player, before), active) in contacts
                .players
                .iter_mut()
                .zip(contacts.before_feet)
                .zip(contacts.active)
            {
                if !active {
                    continue;
                }
                let bounds = actor.bounds();
                let top = bounds.max.y;
                let near = player.position.x >= bounds.min.x - 6.0
                    && player.position.x <= bounds.max.x + 6.0
                    && player.position.z >= bounds.min.z
                    && player.position.z <= bounds.max.z;
                // A vertical sweep catches top contacts even when the player
                // crosses the surface between fixed updates.
                let landed =
                    near && before >= top && player.feet().y <= top && player.velocity.y <= 0.0;
                let body_touch =
                    near && player.feet().y <= top && player.position.y + 10.0 >= bounds.min.y;
                match behavior {
                    ActorBehavior::Pickup if body_touch => {
                        player.coins = player.coins.saturating_add(1);
                        contacts.hud.collect_coin();
                        contacts.audio.emit(AudioCue::Coin);
                        consumed = true;
                    }
                    ActorBehavior::Patrol if landed => {
                        player.position.y = top + 12.0;
                        player.stomp_bounce(false, contacts.audio);
                        contacts.hud.score = contacts.hud.score.saturating_add(100);
                        consumed = true;
                    }
                    ActorBehavior::Patrol if body_touch && player.invincibility == 0 => {
                        player.invincibility = 30;
                        player.velocity.x = if player.position.x < actor.position.x {
                            -3.0
                        } else {
                            3.0
                        };
                        player.velocity.y = 3.0;
                        player.motion = Motion::Airborne;
                    }
                    ActorBehavior::LaunchPad if landed => {
                        player.position.y = top + 12.0;
                        player.velocity.y = 9.0;
                        player.jump_hold = 0;
                        player.motion = Motion::Airborne;
                        contacts.audio.emit(AudioCue::Jump);
                    }
                    _ => {}
                }
                if consumed {
                    break;
                }
            }
            if consumed {
                pending_deletes |= registry.request_delete(id);
                self.patrols.remove(&id);
            }
        }
        self.patrols.retain(|id, _| registry.get(*id).is_some());
        pending_deletes
    }
}

fn step_patrol(actor: &mut Actor, patrol: &mut Patrol, grid: &CollisionGrid) {
    let x = actor.position.x;
    let left = patrol.home - 32.0;
    let right = patrol.home + 32.0;
    let next = x + 1.25 * f32::from(patrol.direction);
    let mut motion = Vec3 {
        x: next.clamp(left, right) - x,
        ..Vec3::ZERO
    };
    let contact = grid.resolve(&mut actor.position, &mut motion, actor.half_extent);
    if next <= left || next >= right || contact.wall_left || contact.wall_right {
        patrol.direction = -patrol.direction;
    }
}

crate::snapshot::state_fields!(Patrol { home, direction });
crate::snapshot::state_fields!(AuthoredActors { rules, patrols });
