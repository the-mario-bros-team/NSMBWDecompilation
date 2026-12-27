//! Fixed-tick behaviors for explicitly authored stage actor profiles.
pub(crate) mod advanced;

use self::advanced::AdvancedActors;
use crate::{
    actor::{Actor, ActorId, ActorKind, ActorRegistry, Lifecycle, ProfileId, Vec3},
    player::{Motion, Player},
    render_list::Marker,
    AudioCue, AudioCueQueue, CollisionGrid, HudState, Input, PowerUp, Sprite,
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
    PowerPickup(PowerUp),
    ShieldPickup,
    KickableProp,
    FallingMass,
    OrbitPlatform,
    SwingPlatform,
    BalancePlatform,
    Medal(u8),
    ScoringExit,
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
            "flare-pickup" => Self::PowerPickup(PowerUp::Fire),
            "frost-pickup" => Self::PowerPickup(PowerUp::Ice),
            "rotor-pickup" => Self::PowerPickup(PowerUp::Propeller),
            "current-pickup" => Self::PowerPickup(PowerUp::Penguin),
            "compact-pickup" => Self::PowerPickup(PowerUp::Mini),
            "shield-pickup" => Self::ShieldPickup,
            "kickable-prop" => Self::KickableProp,
            "falling-mass" => Self::FallingMass,
            "orbit-platform" => Self::OrbitPlatform,
            "swing-platform" => Self::SwingPlatform,
            "balance-platform" => Self::BalancePlatform,
            "medal-1" => Self::Medal(0),
            "medal-2" => Self::Medal(1),
            "medal-3" => Self::Medal(2),
            "scoring-exit" => Self::ScoringExit,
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
    pub(crate) advanced: AdvancedActors,
}

pub(crate) struct Contacts<'a> {
    pub players: &'a mut [Player],
    pub inputs: &'a [Input],
    pub before: [Vec3; 4],
    pub before_feet: [f32; 4],
    pub interact: [bool; 4],
    pub checkpoint_available: bool,
    pub active: [bool; 4],
    pub mounted: [bool; 4],
    pub parked: &'a BTreeMap<u8, crate::stage::ParkedArea>,
    pub hud: &'a mut HudState,
    pub audio: &'a mut AudioCueQueue,
}

#[derive(Default)]
pub(crate) struct ActorEvents {
    pub deleted: bool,
    pub bumped: bool,
    pub brick_shattered: bool,
    pub ice_shattered: bool,
    pub carry: [Vec3; 4],
    pub checkpoint: Option<crate::course_play::CheckpointSpec>,
}

impl AuthoredActors {
    pub(crate) fn shield_active(&self, seat: usize) -> bool {
        self.advanced.shield_active(seat)
    }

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
            Some(
                ActorBehavior::Pickup
                | ActorBehavior::PowerPickup(_)
                | ActorBehavior::ShieldPickup
                | ActorBehavior::Medal(_),
            ) => Marker::Item as u32,
            Some(
                ActorBehavior::Patrol
                | ActorBehavior::RollingHazard
                | ActorBehavior::RisingHazard
                | ActorBehavior::FallingMass,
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

    pub(crate) fn has_advanced_rules(&self) -> bool {
        self.rules.values().any(|behavior| {
            matches!(
                behavior,
                ActorBehavior::PowerPickup(_)
                    | ActorBehavior::ShieldPickup
                    | ActorBehavior::KickableProp
                    | ActorBehavior::FallingMass
                    | ActorBehavior::OrbitPlatform
                    | ActorBehavior::SwingPlatform
                    | ActorBehavior::BalancePlatform
                    | ActorBehavior::Medal(_)
                    | ActorBehavior::ScoringExit
            )
        })
    }

    pub(crate) fn allows_medals(rules: &ActorRules, allowed: u8) -> bool {
        rules.values().all(|behavior| match *behavior {
            ActorBehavior::Medal(index) => index < 3 && allowed & (1 << index) != 0,
            _ => true,
        })
    }

    pub(crate) fn advance_scoring_exit(
        &mut self,
        registry: &ActorRegistry,
        players: &mut [Player],
        active: [bool; 4],
        hud: &mut HudState,
        audio: &mut AudioCueQueue,
    ) -> Option<bool> {
        if self
            .rules
            .values()
            .any(|rule| *rule == ActorBehavior::ScoringExit)
        {
            self.advanced
                .scoring_exit(registry, &self.rules, players, active, hud, audio)
        } else {
            None
        }
    }

    pub(crate) fn leave_area(&mut self) {
        self.advanced.leave_area();
    }

    pub(crate) fn combat_sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        self.advanced.sprites()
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
            && Self::allows_medals(&self.rules, 7)
            && self.advanced.valid()
    }

    pub fn tick(
        &mut self,
        registry: &mut ActorRegistry,
        grid: &CollisionGrid,
        mut contacts: Contacts<'_>,
    ) -> ActorEvents {
        use ActorBehavior::*;
        let spatial_party = contacts.players.len() > 1;
        let mut events = ActorEvents::default();
        if self.has_advanced_rules() {
            self.advanced
                .advance(registry, &self.rules, grid, &mut contacts, &mut events);
        }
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

        for (id, profile, behavior) in actors {
            let Some(actor) = registry.get_mut(id) else {
                continue;
            };
            let old = actor.position;
            let frozen = self.advanced.frozen(id);
            if !frozen {
                self.advanced.move_actor(actor, behavior, grid, &contacts);
            }
            if !frozen
                && (matches!(behavior, Patrol | MovingPlatform)
                    || (behavior == RollingHazard && self.activated.contains(&id)))
            {
                let patrol = self.patrols.entry(id).or_insert(self::Patrol {
                    home: old.x,
                    direction: 1,
                });
                let speed = match behavior {
                    MovingPlatform => 1.0,
                    RollingHazard => 3.25,
                    _ => 1.25,
                };
                step_patrol(actor, patrol, grid, speed);
            }
            if !frozen && behavior == RisingHazard {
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
                let audio_start = contacts.audio.events().len();
                let bounds = actor.bounds();
                let top = bounds.max.y;
                let mut previous_bounds = bounds;
                previous_bounds.min.x += old.x - actor.position.x;
                previous_bounds.max.x += old.x - actor.position.x;
                let previous_top = top + old.y - actor.position.y;
                let near = |point: Vec3| {
                    point.x >= previous_bounds.min.x - 6.0
                        && point.x <= previous_bounds.max.x + 6.0
                        && point.z >= bounds.min.z
                        && point.z <= bounds.max.z
                };
                let landed = near(player.position)
                    && contacts.before_feet[index] >= previous_top
                    && player.feet().y <= previous_top.max(top)
                    && player.velocity.y <= 0.0;
                if frozen {
                    if landed {
                        stand_on(player, top);
                    }
                    continue;
                }
                let body_touch = touching(player, actor);
                let input = contacts.inputs.get(index).copied().unwrap_or_default();
                if body_touch
                    && behavior.hostile()
                    && self.advanced.melee(index, player, grid, &input)
                {
                    contacts.hud.score = contacts.hud.score.saturating_add(150);
                    contacts.audio.emit(AudioCue::Stomp);
                    consumed = true;
                    break;
                }
                match behavior {
                    Pickup if body_touch => {
                        award_coin(player, contacts.hud, contacts.audio);
                        consumed = true;
                    }
                    PowerPickup(power) if body_touch => {
                        player.take_power_up(power, contacts.audio);
                        consumed = true;
                    }
                    ShieldPickup if body_touch => {
                        self.advanced.grant_shield(index, player, contacts.audio);
                        consumed = true;
                    }
                    Medal(bit) if body_touch => {
                        let mask = 1 << bit;
                        if self.advanced.medals & mask == 0 {
                            self.advanced.medals |= mask;
                            player.collect_star_coin(contacts.hud, contacts.audio);
                        }
                        consumed = true;
                    }
                    KickableProp if landed && self.advanced.kick_prop(actor, player.facing) => {
                        stand_on(player, top);
                        player.stomp_bounce(false, contacts.audio);
                    }
                    KickableProp
                        if (body_touch
                            || (contacts.mounted[index] && in_capture_reach(player, actor)))
                            && contacts.interact[index]
                            && self.advanced.take_prop(actor, index) =>
                    {
                        contacts.interact[index] = false;
                    }
                    Patrol | RollingHazard if landed => {
                        player.position.y = top + 12.0;
                        player.stomp_bounce(false, contacts.audio);
                        if player.power == PowerUp::Mini && !input.ground_pound {
                            continue;
                        }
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
                                    home: old.x,
                                    direction,
                                })
                                .direction = direction;
                        } else {
                            consumed = true;
                        }
                    }
                    Patrol | RollingHazard | RisingHazard | FallingMass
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
                    MovingPlatform | OrbitPlatform | SwingPlatform | BalancePlatform if landed => {
                        stand_on(player, previous_top);
                        let start = player.position;
                        let mut carry = Vec3 {
                            x: actor.position.x - old.x,
                            y: actor.position.y - old.y,
                            z: 0.0,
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
                        events.carry[index] = Vec3 {
                            x: player.position.x - start.x,
                            y: player.position.y - start.y,
                            z: 0.0,
                        };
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
                                events.brick_shattered = true;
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
                if spatial_party {
                    contacts.audio.tag_since(audio_start, player.position.x);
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
        let present = |id| {
            registry.get(id).is_some() || contacts.parked.values().any(|area| area.contains(id))
        };
        self.patrols.retain(|id, _| present(*id));
        self.activated.retain(|id| present(*id));
        events
    }
}

fn in_capture_reach(player: &Player, actor: &Actor) -> bool {
    let distance = (actor.position.x - player.position.x) * f32::from(player.facing);
    (0.0..=28.0).contains(&distance)
        && (actor.position.y - player.position.y).abs() <= 14.0
        && (actor.position.z - player.position.z).abs() <= 8.0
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
crate::snapshot::state_fields!(AuthoredActors { rules, patrols; default activated, advanced });

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: ProfileId = ProfileId(1001);

    struct Scene {
        actors: AuthoredActors,
        registry: ActorRegistry,
        grid: CollisionGrid,
        player: Player,
        input: Input,
        mounted: bool,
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
                input: Input::default(),
                mounted: false,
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
                    inputs: std::slice::from_ref(&self.input),
                    before: [from; 4],
                    before_feet: [from.y - 12.0; 4],
                    interact: [interact; 4],
                    checkpoint_available: true,
                    active: [true, false, false, false],
                    mounted: [self.mounted, false, false, false],
                    parked: &BTreeMap::new(),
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
        let events = scene.tick(point(64.0, 55.0), false);
        assert_eq!(
            events.carry,
            [point(1.0, 0.0), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO]
        );
        assert_eq!(scene.player.position, point(65.0, 52.0));
        assert_eq!(scene.player.motion, Motion::Grounded);
        assert_eq!(scene.registry.get(id).unwrap().position.x, 65.0);
    }
    #[test]
    fn authored_elemental_shots_freeze_or_defeat_a_patrol() {
        for power in [PowerUp::Ice, PowerUp::Fire] {
            let (mut scene, id) = Scene::new(ActorBehavior::Patrol, 66.0, 32.0);
            scene
                .actors
                .rules
                .insert(ProfileId(1002), ActorBehavior::ShieldPickup);
            scene.player.position = point(40.0, 32.0);
            scene.player.power = power;
            scene.input.spin = true;
            for _ in 0..12 {
                scene.tick(scene.player.position, false);
            }
            if power == PowerUp::Ice {
                assert!(scene.actors.advanced.frozen(id));
                let position = scene.registry.get(id).unwrap().position;
                scene.tick(scene.player.position, false);
                assert_eq!(scene.registry.get(id).unwrap().position, position);
            } else {
                assert!(scene.registry.get(id).is_none());
                assert_eq!(scene.hud.score, 150);
            }
        }
    }

    #[test]
    fn authored_prop_can_be_carried_and_launched_once_on_interact() {
        let (mut scene, prop) = Scene::new(ActorBehavior::KickableProp, 64.0, 32.0);
        scene.player.position = point(64.0, 32.0);
        scene.tick(scene.player.position, true);
        scene.player.position.x = 80.0;
        scene.tick(scene.player.position, false);
        assert_eq!(
            scene.registry.get(prop).unwrap().position,
            point(92.0, 36.0)
        );
        scene.tick(scene.player.position, true);
        let released = scene.registry.get(prop).unwrap().position;
        scene.tick(scene.player.position, false);
        assert!(scene.registry.get(prop).unwrap().position.x > released.x);
    }

    #[test]
    fn mounted_capture_can_carry_a_prop_beyond_body_contact_in_front() {
        let (mut scene, prop) = Scene::new(ActorBehavior::KickableProp, 66.0, 32.0);
        scene.player.position = point(42.0, 32.0);
        scene.tick(scene.player.position, true);
        assert_eq!(
            scene.registry.get(prop).unwrap().position,
            point(66.0, 32.0)
        );
        scene.mounted = true;
        scene.player.facing = -1;
        scene.tick(scene.player.position, true);
        assert_eq!(
            scene.registry.get(prop).unwrap().position,
            point(66.0, 32.0)
        );
        scene.player.facing = 1;
        scene.tick(scene.player.position, true);
        scene.tick(scene.player.position, false);
        assert_eq!(
            scene.registry.get(prop).unwrap().position,
            point(54.0, 36.0)
        );
    }

    #[test]
    fn authored_orbit_swing_and_falling_mass_run_bounded_cycles() {
        for (behavior, period) in [
            (ActorBehavior::OrbitPlatform, 96),
            (ActorBehavior::SwingPlatform, 128),
            (ActorBehavior::FallingMass, 96),
        ] {
            let (mut scene, id) = Scene::new(behavior, 96.0, 96.0);
            let start = scene.registry.get(id).unwrap().position;
            let mut changed = false;
            for _ in 0..=period {
                scene.tick(scene.player.position, false);
                let position = scene.registry.get(id).unwrap().position;
                changed |= position != start;
                assert!((position.x - start.x).abs() <= 32.0);
                assert!((position.y - start.y).abs() <= 48.0);
            }
            assert!(changed);
            assert_eq!(scene.registry.get(id).unwrap().position, start);
        }
    }

    #[test]
    fn authored_balance_platform_lowers_with_a_rider_and_recovers_without_one() {
        let (mut scene, id) = Scene::new(ActorBehavior::BalancePlatform, 64.0, 48.0);
        scene.player.position = point(64.0, 68.0);
        scene.tick(scene.player.position, false);
        assert_eq!(scene.player.position, point(64.0, 67.25));
        assert_eq!(scene.registry.get(id).unwrap().position.y, 47.25);
        scene.player.position.x = 192.0;
        scene.tick(scene.player.position, false);
        assert_eq!(scene.registry.get(id).unwrap().position.y, 48.0);
    }

    #[test]
    fn authored_shield_defeats_on_contact_and_stays_separate_from_invincibility() {
        let (mut scene, _) = Scene::new(ActorBehavior::ShieldPickup, 64.0, 32.0);
        scene.player.position = point(64.0, 32.0);
        assert!(scene.tick(scene.player.position, false).deleted);
        let patrol = scene.registry.spawn(
            ActorKind::Profile(ProfileId(1002)),
            point(64.0, 32.0),
            point(8.0, 8.0),
            None,
        );
        scene
            .actors
            .rules
            .insert(ProfileId(1002), ActorBehavior::Patrol);
        assert!(scene.tick(scene.player.position, false).deleted);
        assert!(scene.registry.get(patrol).is_none());
        assert_eq!(scene.hud.score, 150);
    }
}
