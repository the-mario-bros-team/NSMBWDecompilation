//! Fixed-tick behaviors for explicitly authored stage actor profiles.
use crate::{
    actor::{Actor, ActorId, ActorKind, ActorRegistry, Lifecycle, ProfileId, Vec3},
    player::{Motion, Player},
    render_list::Marker,
    AudioCue, AudioCueQueue, CollisionGrid, HudState,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorBehavior {
    Pickup,
    Patrol,
    LaunchPad,
    RewardBlock,
    BreakableBlock,
    RollingHazard,
    RisingHazard,
    TransitGate,
    MovingPlatform,
    Checkpoint,
    Exit,
}

impl ActorBehavior {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "pickup" => Self::Pickup,
            "patrol" => Self::Patrol,
            "launch-pad" => Self::LaunchPad,
            "reward-block" => Self::RewardBlock,
            "breakable-block" => Self::BreakableBlock,
            "rolling-hazard" => Self::RollingHazard,
            "rising-hazard" => Self::RisingHazard,
            "transit-gate" => Self::TransitGate,
            "moving-platform" => Self::MovingPlatform,
            "checkpoint" => Self::Checkpoint,
            "exit" => Self::Exit,
            _ => return None,
        })
    }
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
    pub(crate) activated: BTreeSet<ActorId>,
}

pub(crate) struct Contacts<'a> {
    pub players: &'a mut [Player],
    pub before: [Vec3; 4],
    pub before_feet: [f32; 4],
    pub interact: [bool; 4],
    pub checkpoint_available: bool,
    pub active: [bool; 4],
    pub hud: &'a mut HudState,
    pub audio: &'a mut AudioCueQueue,
}

#[derive(Default)]
pub(crate) struct ActorEvents {
    pub deleted: bool,
    pub bumped: bool,
    pub checkpoint: Option<crate::course_play::CheckpointSpec>,
}

impl AuthoredActors {
    pub fn new(rules: ActorRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    pub fn enabled(&self) -> bool {
        !self.rules.is_empty()
    }

    pub fn marker(&self, profile: ProfileId) -> u32 {
        match self.rules.get(&profile) {
            Some(ActorBehavior::Pickup) => Marker::Item as u32,
            Some(
                ActorBehavior::Patrol | ActorBehavior::RollingHazard | ActorBehavior::RisingHazard,
            ) => Marker::Enemy as u32,
            Some(ActorBehavior::Checkpoint) => Marker::Checkpoint as u32,
            Some(_) => Marker::Object as u32,
            None => u32::from(profile.0),
        }
    }

    pub fn extended(&self) -> bool {
        self.rules.values().any(|behavior| {
            !matches!(
                behavior,
                ActorBehavior::Pickup | ActorBehavior::Patrol | ActorBehavior::LaunchPad
            )
        })
    }

    pub fn at_exit(&self, registry: &ActorRegistry, player: &Player) -> bool {
        registry.iter().any(|actor| {
            matches!(actor.kind, ActorKind::Profile(profile)
                if self.rules.get(&profile) == Some(&ActorBehavior::Exit))
                && actor.lifecycle == Lifecycle::Active
                && touching(player, actor)
        })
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
        mut contacts: Contacts<'_>,
    ) -> ActorEvents {
        use ActorBehavior::*;
        let mut gates = BTreeMap::<ProfileId, Vec<Vec3>>::new();
        let actors: Vec<_> = registry
            .iter()
            .filter_map(|actor| {
                let ActorKind::Profile(profile) = actor.kind else {
                    return None;
                };
                if actor.lifecycle == Lifecycle::PendingDelete {
                    return None;
                }
                let behavior = *self.rules.get(&profile)?;
                if behavior == TransitGate {
                    gates.entry(profile).or_default().push(actor.position);
                }
                Some((actor.id, profile, behavior))
            })
            .collect();

        let mut events = ActorEvents::default();
        for (id, profile, behavior) in actors {
            let Some(actor) = registry.get_mut(id) else {
                continue;
            };
            let old_x = actor.position.x;
            if matches!(behavior, Patrol | MovingPlatform)
                || (behavior == RollingHazard && self.activated.contains(&id))
            {
                let patrol = self.patrols.entry(id).or_insert(self::Patrol {
                    home: old_x,
                    direction: 1,
                });
                let speed = match behavior {
                    MovingPlatform => 1.0,
                    RollingHazard => 3.25,
                    _ => 1.25,
                };
                step_patrol(actor, patrol, grid, speed);
            }
            if behavior == RisingHazard {
                let tick = actor.execute_count % 120;
                let rise = |time: u64| {
                    time.saturating_sub(40)
                        .min(16)
                        .min(96u64.saturating_sub(time))
                };
                actor.position.y += rise(tick) as f32 - rise((tick + 119) % 120) as f32;
                if rise(tick) == 0 {
                    continue;
                }
            }

            let mut consumed = false;
            for (index, player) in contacts.players.iter_mut().enumerate() {
                if !contacts.active[index] {
                    continue;
                }
                let bounds = actor.bounds();
                let top = bounds.max.y;
                let mut previous_bounds = bounds;
                previous_bounds.min.x += old_x - actor.position.x;
                previous_bounds.max.x += old_x - actor.position.x;
                let near = |point: Vec3| {
                    point.x >= previous_bounds.min.x - 6.0
                        && point.x <= previous_bounds.max.x + 6.0
                        && point.z >= bounds.min.z
                        && point.z <= bounds.max.z
                };
                let landed = near(player.position)
                    && contacts.before_feet[index] >= top
                    && player.feet().y <= top
                    && player.velocity.y <= 0.0;
                let body_touch = touching(player, actor);
                match behavior {
                    Pickup if body_touch => {
                        award_coin(player, contacts.hud, contacts.audio);
                        consumed = true;
                    }
                    Patrol | RollingHazard if landed => {
                        player.position.y = top + 12.0;
                        player.stomp_bounce(false, contacts.audio);
                        if behavior == Patrol || self.activated.insert(id) {
                            contacts.hud.score = contacts.hud.score.saturating_add(100);
                        }
                        if behavior == RollingHazard {
                            let direction = if player.position.x < actor.position.x {
                                1
                            } else {
                                -1
                            };
                            self.patrols
                                .entry(id)
                                .or_insert(self::Patrol {
                                    home: old_x,
                                    direction,
                                })
                                .direction = direction;
                        } else {
                            consumed = true;
                        }
                    }
                    Patrol | RollingHazard | RisingHazard
                        if body_touch && player.invincibility == 0 =>
                    {
                        player.invincibility = 30;
                        player.velocity.x = if player.position.x < actor.position.x {
                            -3.0
                        } else {
                            3.0
                        };
                        player.velocity.y = 3.0;
                        player.motion = Motion::Airborne;
                    }
                    LaunchPad if landed => {
                        player.position.y = top + 12.0;
                        player.velocity.y = 9.0;
                        player.jump_hold = 0;
                        player.motion = Motion::Airborne;
                        contacts.audio.emit(AudioCue::Jump);
                    }
                    MovingPlatform if landed => {
                        stand_on(player, top);
                        let mut carry = Vec3 {
                            x: actor.position.x - old_x,
                            ..Vec3::ZERO
                        };
                        grid.resolve(
                            &mut player.position,
                            &mut carry,
                            Vec3 {
                                x: 7.0,
                                y: 12.0,
                                z: 4.0,
                            },
                        );
                    }
                    RewardBlock | BreakableBlock if landed => stand_on(player, top),
                    RewardBlock | BreakableBlock => {
                        if bump_block(
                            player,
                            contacts.before[index],
                            bounds,
                            near(player.position),
                        ) {
                            if behavior == BreakableBlock {
                                contacts.hud.score = contacts.hud.score.saturating_add(50);
                                contacts.audio.emit(AudioCue::Stomp);
                                events.bumped = true;
                                consumed = true;
                            } else if self.activated.insert(id) {
                                award_coin(player, contacts.hud, contacts.audio);
                                events.bumped = true;
                            }
                        }
                    }
                    TransitGate if body_touch && contacts.interact[index] => {
                        if let [first, second] = gates[&profile].as_slice() {
                            let target = if actor.position == *first {
                                *second
                            } else {
                                *first
                            };
                            player.position = target.translated(Vec3 {
                                y: 4.0,
                                ..Vec3::ZERO
                            });
                            player.velocity = Vec3::ZERO;
                            player.motion = Motion::Airborne;
                            player.jump_hold = 0;
                            contacts.audio.emit(AudioCue::AreaChange);
                            contacts.active[index] = false;
                        }
                    }
                    Checkpoint
                        if body_touch
                            && contacts.checkpoint_available
                            && events.checkpoint.is_none() =>
                    {
                        events.checkpoint = Some(crate::course_play::CheckpointSpec {
                            trigger: bounds,
                            respawn: actor.position.translated(Vec3 {
                                y: 4.0,
                                ..Vec3::ZERO
                            }),
                        });
                        consumed = true;
                    }
                    _ => {}
                }
                if consumed {
                    break;
                }
            }
            if consumed {
                events.deleted |= registry.request_delete(id);
                self.patrols.remove(&id);
                self.activated.remove(&id);
            }
        }
        self.patrols.retain(|id, _| registry.get(*id).is_some());
        self.activated.retain(|id| registry.get(*id).is_some());
        events
    }
}

fn touching(player: &Player, actor: &Actor) -> bool {
    let bounds = actor.bounds();
    player.position.x >= bounds.min.x - 6.0
        && player.position.x <= bounds.max.x + 6.0
        && player.position.z >= bounds.min.z
        && player.position.z <= bounds.max.z
        && player.feet().y <= bounds.max.y
        && player.position.y + 10.0 >= bounds.min.y
}

fn award_coin(player: &mut Player, hud: &mut HudState, audio: &mut AudioCueQueue) {
    player.coins = player.coins.saturating_add(1);
    hud.collect_coin();
    audio.emit(AudioCue::Coin);
}

fn stand_on(player: &mut Player, top: f32) {
    player.position.y = top + 12.0;
    player.velocity.y = 0.0;
    player.jump_hold = 0;
    player.wall_jump_ready = false;
    player.motion = Motion::Grounded;
}

fn bump_block(player: &mut Player, before: Vec3, bounds: crate::Aabb, near: bool) -> bool {
    if near
        && before.y + 12.0 <= bounds.min.y
        && player.position.y + 12.0 >= bounds.min.y
        && player.velocity.y > 0.0
    {
        player.position.y = bounds.min.y - 12.0;
        player.velocity.y = 0.0;
        player.jump_hold = 0;
        return true;
    }
    if near && player.feet().y < bounds.max.y && player.position.y + 12.0 > bounds.min.y {
        if before.x + 7.0 <= bounds.min.x && player.velocity.x > 0.0 {
            player.position.x = bounds.min.x - 7.0;
            player.velocity.x = 0.0;
        } else if before.x - 7.0 >= bounds.max.x && player.velocity.x < 0.0 {
            player.position.x = bounds.max.x + 7.0;
            player.velocity.x = 0.0;
        }
    }
    false
}

fn step_patrol(actor: &mut Actor, patrol: &mut Patrol, grid: &CollisionGrid, speed: f32) {
    let x = actor.position.x;
    let left = patrol.home - 32.0;
    let right = patrol.home + 32.0;
    let next = x + speed * f32::from(patrol.direction);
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
crate::snapshot::state_fields!(AuthoredActors { rules, patrols; default activated });

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: ProfileId = ProfileId(1001);

    struct Scene {
        actors: AuthoredActors,
        registry: ActorRegistry,
        grid: CollisionGrid,
        player: Player,
        hud: HudState,
        audio: AudioCueQueue,
    }

    fn point(x: f32, y: f32) -> Vec3 {
        Vec3 { x, y, ..Vec3::ZERO }
    }

    impl Scene {
        fn new(behavior: ActorBehavior, x: f32, y: f32) -> (Self, ActorId) {
            let mut scene = Self {
                actors: AuthoredActors::new(BTreeMap::from([(PROFILE, behavior)])),
                registry: ActorRegistry::default(),
                grid: CollisionGrid::new(32, 16),
                player: Player::default(),
                hud: HudState::default(),
                audio: AudioCueQueue::default(),
            };
            let id = scene.spawn(x, y);
            (scene, id)
        }

        fn spawn(&mut self, x: f32, y: f32) -> ActorId {
            self.registry.spawn(
                ActorKind::Profile(PROFILE),
                point(x, y),
                Vec3 {
                    x: 8.0,
                    y: 8.0,
                    z: 8.0,
                },
                None,
            )
        }

        fn tick(&mut self, from: Vec3, interact: bool) -> ActorEvents {
            let events = self.actors.tick(
                &mut self.registry,
                &self.grid,
                Contacts {
                    players: std::slice::from_mut(&mut self.player),
                    before: [from; 4],
                    before_feet: [from.y - 12.0; 4],
                    interact: [interact; 4],
                    checkpoint_available: true,
                    active: [true, false, false, false],
                    hud: &mut self.hud,
                    audio: &mut self.audio,
                },
            );
            self.registry.flush_deletes();
            self.registry.tick(1.0 / 60.0);
            events
        }

        fn jump_into_block(&mut self) -> ActorEvents {
            self.player.position = point(64.0, 47.0);
            self.player.velocity = point(0.0, 6.0);
            self.tick(point(64.0, 41.0), false)
        }
    }

    #[test]
    fn reward_block_is_solid_and_awards_once_on_an_upward_bump() {
        let (mut scene, block) = Scene::new(ActorBehavior::RewardBlock, 64.0, 64.0);
        assert!(scene.jump_into_block().bumped);
        assert_eq!(scene.player.position.y, 44.0);
        assert_eq!(scene.player.velocity.y, 0.0);
        assert_eq!(scene.hud.coins, 1);
        assert!(!scene.jump_into_block().bumped);
        assert_eq!(scene.hud.coins, 1);
        scene.player.position = point(64.0, 82.0);
        scene.player.velocity.y = -5.0;
        scene.tick(point(64.0, 87.0), false);
        assert_eq!(scene.player.feet().y, 72.0);
        assert_eq!(scene.player.motion, Motion::Grounded);
        assert!(scene.registry.get(block).is_some());
    }

    #[test]
    fn breakable_block_needs_an_upward_hit_and_is_removed() {
        let (mut scene, block) = Scene::new(ActorBehavior::BreakableBlock, 64.0, 64.0);
        scene.player.position = point(52.0, 61.0);
        scene.player.velocity.x = 5.0;
        assert!(!scene.tick(point(47.0, 61.0), false).deleted);
        assert_eq!(scene.player.position.x, 49.0);
        assert!(scene.jump_into_block().deleted);
        assert!(scene.registry.get(block).is_none());
        assert_eq!(scene.hud.coins, 0);
        assert_eq!(scene.hud.score, 50);
    }

    #[test]
    fn rolling_hazard_remains_and_moves_after_a_stomp() {
        let (mut scene, id) = Scene::new(ActorBehavior::RollingHazard, 64.0, 32.0);
        scene.player.position = point(60.0, 50.0);
        scene.player.velocity.y = -5.0;
        assert!(!scene.tick(point(60.0, 55.0), false).deleted);
        assert!(scene.player.velocity.y > 0.0);
        scene.player.position = point(150.0, 24.0);
        scene.tick(scene.player.position, false);
        assert!(scene.registry.get(id).unwrap().position.x > 64.0);
        assert_eq!(scene.hud.score, 100);
    }

    #[test]
    fn rising_hazard_only_hits_when_extended() {
        let (mut scene, id) = Scene::new(ActorBehavior::RisingHazard, 64.0, 32.0);
        scene.player.position = point(64.0, 42.0);
        for _ in 0..41 {
            scene.tick(scene.player.position, false);
            assert_eq!(scene.player.invincibility, 0);
        }
        scene.tick(scene.player.position, false);
        assert_eq!(scene.player.invincibility, 30);
        assert!(scene.registry.get(id).unwrap().position.y > 32.0);
    }

    #[test]
    fn paired_transit_gates_only_travel_on_interact() {
        let (mut scene, _) = Scene::new(ActorBehavior::TransitGate, 64.0, 32.0);
        scene.player.position = point(64.0, 32.0);
        scene.tick(scene.player.position, true);
        assert_eq!(scene.player.position.x, 64.0);
        scene.spawn(160.0, 32.0);
        scene.tick(scene.player.position, false);
        assert_eq!(scene.player.position.x, 64.0);
        scene.tick(scene.player.position, true);
        assert_eq!(scene.player.position, point(160.0, 36.0));
        assert_eq!(scene.audio.events().len(), 1);
    }

    #[test]
    fn moving_platform_carries_a_rider_after_a_swept_landing() {
        let (mut scene, id) = Scene::new(ActorBehavior::MovingPlatform, 64.0, 32.0);
        scene.player.position = point(64.0, 50.0);
        scene.player.velocity.y = -5.0;
        scene.tick(point(64.0, 55.0), false);
        assert_eq!(scene.player.position, point(65.0, 52.0));
        assert_eq!(scene.player.motion, Motion::Grounded);
        assert_eq!(scene.registry.get(id).unwrap().position.x, 65.0);
    }
}
