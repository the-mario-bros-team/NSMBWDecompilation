//! Top-level native game session joining saves, world progression and stage play.
use crate::{
    actor::{Aabb, Vec3},
    audio_cues::{AudioCue, AudioCueQueue},
    authored_actors::{ActorRules, AuthoredActors, Contacts},
    bosses::Boss,
    campaign::Campaign,
    course_events::{CourseEvents, EventState},
    course_play::{within, AssistStatus, CheckpointSpec, CourseFeatures, CoursePlay},
    hud_state::HudState,
    inventory::{StockItem, StockUse},
    multiplayer::{Multiplayer, MultiplayerMode},
    player::{Input, Motion, Player, PowerUp},
    render_list::{EffectCue, HudOverlay, RenderFrame, Viewport},
    save_session::{SaveSession, SlotKind},
    stage::{AreaLink, StageRuntime},
    stage_dynamics::{StageDynamics, StageDynamicsState},
    tile_collision::{CollisionGrid, TileKind},
    water_ice::{Environment, Hazard, Spotlight, ZoneModifiers},
    world::{CourseId, CourseUnlockGraph, ProgressEvent, ToadHouseVisit},
    yoshi::Yoshi,
};
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionPhase {
    Title,
    SaveSelect,
    WorldMap,
    Stage,
    CourseClear,
    GameOver,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SessionTick {
    pub tick: u64,
    pub frame: RenderFrame,
    pub phase: SessionPhase,
    pub hazard_hits: Vec<(usize, Hazard)>,
    pub spotlights: Vec<Spotlight>,
}
pub struct GameSession {
    save: SaveSession,
    graph: CourseUnlockGraph,
    slot: usize,
    phase: SessionPhase,
    pub(crate) stage: Option<StageRuntime>,
    course: Option<CourseId>,
    pub players: Vec<Player>,
    pub multiplayer: Option<Multiplayer>,
    pub yoshi: Option<Yoshi>,
    pub boss: Option<Boss>,
    pub hud: HudState,
    pub audio: AudioCueQueue,
    grid: CollisionGrid,
    tick: u64,
    zone_min: Vec3,
    zone_max: Vec3,
    campaign: Option<Campaign>,
    environment: Environment,
    environment_start: u64,
    pub(crate) course_play: CoursePlay,
    pub(crate) authored_actors: AuthoredActors,
    pub(crate) course_events: EventState,
    pub(crate) area_links: Vec<AreaLink>,
    pub(crate) dynamics: StageDynamicsState,
    pub(crate) disconnected: u8,
    pub(crate) ironman: bool,
    pub(crate) zone_modifiers: BTreeMap<u8, ZoneModifiers>,
    pub(crate) area_checkpoints: BTreeMap<u8, (Option<CheckpointSpec>, bool)>,
}
crate::snapshot::state_fields!(GameSession {
    save,
    graph,
    slot,
    phase,
    stage,
    course,
    players,
    multiplayer,
    yoshi,
    boss,
    hud,
    audio,
    grid,
    tick,
    zone_min,
    zone_max,
    campaign,
    environment,
    environment_start;
    default course_play, authored_actors, course_events, area_links, area_checkpoints, dynamics, disconnected, ironman, zone_modifiers
});

impl GameSession {
    pub(crate) fn validate_snapshot(&self) -> Result<(), crate::snapshot::SnapshotError> {
        use crate::snapshot::SnapshotError::InvalidState;
        if !self.valid_zone_modifiers(&self.zone_modifiers) {
            return Err(InvalidState("invalid zone modifiers"));
        }
        if self.disconnected != 0
            && self.multiplayer.as_ref().is_none_or(|team| {
                team.is_competitive()
                    || self
                        .disconnected
                        .checked_shr(team.players.len() as u32)
                        .unwrap_or(0)
                        != 0
                    || team.players.len() > 4
                    || (0..team.players.len()).all(|seat| self.disconnected & (1 << seat) != 0)
                    || team.players.iter().enumerate().any(|(seat, player)| {
                        self.disconnected & (1 << seat) != 0 && (player.alive || player.bubble)
                    })
            })
        {
            return Err(InvalidState("invalid disconnected party seats"));
        }
        if !self.area_links.is_empty()
            && self
                .stage
                .as_ref()
                .is_none_or(|stage| stage.validate_links(&self.area_links).is_err())
        {
            return Err(InvalidState("invalid stage area links"));
        }
        if !self.dynamics.valid() {
            return Err(InvalidState("invalid authored stage dynamics"));
        }
        if !self.course_events.valid() {
            return Err(InvalidState("invalid course event state"));
        }
        if !self.authored_actors.valid() {
            return Err(InvalidState("invalid authored actor state"));
        }
        if self.slot >= 3 {
            return Err(InvalidState("invalid session save slot"));
        }
        if matches!(self.phase, SessionPhase::Stage | SessionPhase::CourseClear)
            && (self.stage.is_none() || self.course.is_none())
        {
            return Err(InvalidState("active stage missing"));
        }
        if !self.course_play.validate_state() {
            return Err(InvalidState("invalid course features state"));
        }
        if self.hud.timer_frames >= 60 {
            return Err(InvalidState("invalid HUD timer frame"));
        }
        if let Some(mp) = &self.multiplayer {
            let (min, max) = (mp.camera.min, mp.camera.max);
            if !(min.x <= max.x && min.y <= max.y) {
                return Err(InvalidState("invalid camera bounds"));
            }
        }
        Ok(())
    }

    pub fn new(
        save_bytes: &[u8],
        graph: CourseUnlockGraph,
        grid: CollisionGrid,
    ) -> Result<Self, game_files::Error> {
        Ok(Self {
            save: SaveSession::parse(save_bytes)?,
            graph,
            slot: 0,
            phase: SessionPhase::Title,
            stage: None,
            course: None,
            players: vec![Player::default()],
            multiplayer: None,
            yoshi: None,
            boss: None,
            hud: HudState::default(),
            audio: AudioCueQueue::default(),
            grid,
            tick: 0,
            campaign: None,
            environment: Environment::default(),
            environment_start: 0,
            course_play: CoursePlay::default(),
            authored_actors: AuthoredActors::default(),
            course_events: EventState::default(),
            area_links: Vec::new(),
            dynamics: StageDynamicsState::default(),
            disconnected: 0,
            ironman: false,
            zone_modifiers: BTreeMap::new(),
            area_checkpoints: BTreeMap::new(),
            zone_min: Vec3 {
                x: -1000.,
                y: -500.,
                z: 0.,
            },
            zone_max: Vec3 {
                x: 1000.,
                y: 500.,
                z: 0.,
            },
        })
    }
    pub fn with_campaign(mut self, campaign: Campaign) -> Self {
        self.campaign = Some(campaign);
        self
    }
    pub fn completion_rank(&self) -> Option<u8> {
        self.campaign
            .as_ref()
            .map(|campaign| campaign.completion_rank(self.save_slot()))
    }
    pub fn super_guide_available(&self, course: CourseId) -> bool {
        self.campaign
            .as_ref()
            .is_some_and(|campaign| campaign.super_guide_available(self.save_slot(), course))
    }
    pub fn record_death(&mut self) -> Result<bool, &'static str> {
        if self.phase != SessionPhase::Stage {
            return Err("death requires an active stage");
        }
        let course = self.course.ok_or("course id missing")?;
        let Some(campaign) = &self.campaign else {
            return Ok(false);
        };
        let slot = self.save.slot_mut(SlotKind::Regular, self.slot)?;
        campaign.record_death(slot, course)
    }
    pub fn set_environment(&mut self, environment: Environment) {
        self.environment = environment;
        self.environment_start = self.tick;
    }
    pub fn phase(&self) -> SessionPhase {
        self.phase
    }
    pub fn active_stage(&self) -> Option<&StageRuntime> {
        self.stage.as_ref()
    }
    fn valid_zone_modifiers(&self, modifiers: &BTreeMap<u8, ZoneModifiers>) -> bool {
        modifiers.iter().all(|(&zone, modifier)| {
            modifier.valid()
                && self
                    .stage
                    .as_ref()
                    .is_some_and(|stage| stage.has_area(zone))
        })
    }

    pub fn configure_zone_modifiers(
        &mut self,
        modifiers: BTreeMap<u8, ZoneModifiers>,
    ) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage || !self.valid_zone_modifiers(&modifiers) {
            return Err("zone modifiers require valid zones and finite ranges");
        }
        self.zone_modifiers = modifiers;
        Ok(())
    }

    fn zone_modifier(&self) -> ZoneModifiers {
        self.stage
            .as_ref()
            .and_then(|stage| self.zone_modifiers.get(&stage.current_area()))
            .copied()
            .unwrap_or_default()
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }
    pub fn save_archive_bytes(&self) -> Vec<u8> {
        self.save.archive_bytes()
    }

    pub fn save_bytes(&self) -> Vec<u8> {
        self.save.to_bytes()
    }
    pub fn show_title(&mut self) {
        self.leave_stage(SessionPhase::Title);
    }
    pub fn show_save_select(&mut self) {
        self.leave_stage(SessionPhase::SaveSelect);
    }
    pub fn leave_for_world_map(&mut self) {
        self.leave_stage(SessionPhase::WorldMap);
    }
    fn leave_stage(&mut self, phase: SessionPhase) {
        self.stage = None;
        self.course = None;
        self.multiplayer = None;
        self.yoshi = None;
        self.boss = None;
        self.course_play = CoursePlay::default();
        self.authored_actors = AuthoredActors::default();
        self.course_events = EventState::default();
        self.area_links.clear();
        self.zone_modifiers.clear();
        self.dynamics = StageDynamicsState::default();
        self.disconnected = 0;
        self.ironman = false;
        self.area_checkpoints.clear();
        self.phase = phase;
    }
    pub fn set_collision_grid(&mut self, grid: CollisionGrid) {
        self.grid = grid;
    }
    pub fn collision_grid(&self) -> &CollisionGrid {
        &self.grid
    }
    pub fn quick_save(&mut self) -> Result<(), &'static str> {
        self.save.quick_save(self.slot)
    }
    pub fn campaign_course(&self, course: CourseId) -> Option<&crate::campaign::CampaignCourse> {
        self.campaign.as_ref()?.course(course)
    }
    pub fn select_slot(&mut self, slot: usize) -> Result<(), &'static str> {
        self.save.select_file(slot)?;
        self.slot = slot;
        self.phase = SessionPhase::WorldMap;
        Ok(())
    }
    pub fn save_profile(&self, slot: usize) -> Option<(&game_files::save::Slot, bool)> {
        (slot < 3).then(|| {
            (
                self.save.slot(SlotKind::Regular, slot),
                !self.save.slot(SlotKind::Quick, slot).is_empty(),
            )
        })
    }

    pub fn copy_save_file(
        &mut self,
        source: usize,
        destination: usize,
    ) -> Result<(), &'static str> {
        if self.phase != SessionPhase::SaveSelect {
            return Err("copy is only available in save select");
        }
        self.save.copy_file(source, destination)
    }

    pub fn erase_save_file(&mut self, slot: usize) -> Result<(), &'static str> {
        if self.phase != SessionPhase::SaveSelect {
            return Err("erase is only available in save select");
        }
        self.save.erase_file(slot)
    }

    pub fn star_road_mask(&self) -> u8 {
        let Some(campaign) = &self.campaign else {
            return 0;
        };
        (0..8).fold(0, |mask, world| {
            mask | (u8::from(campaign.star_road_unlocked(self.save_slot(), world)) << world)
        })
    }

    pub fn profile_badges_for(&self, slot: usize) -> Option<crate::ProfileBadges> {
        let (profile, _) = self.save_profile(slot)?;
        let campaign = self.campaign.as_ref()?;
        let mut badges = campaign.badges(profile);
        badges.shiny = campaign.completion_rank(profile) == 5 && !self.save.guide_used(slot);
        Some(badges)
    }

    pub fn profile_badges(&self) -> Option<crate::ProfileBadges> {
        self.profile_badges_for(self.slot)
    }

    pub fn campaign_cannons(&self) -> impl Iterator<Item = CourseId> + '_ {
        self.campaign.iter().flat_map(Campaign::cannons)
    }

    /// Record the cannon map node and return the authored landing node.
    pub fn activate_cannon(&mut self, id: CourseId) -> Result<CourseId, &'static str> {
        if self.phase != SessionPhase::WorldMap || !self.can_enter(id)? {
            return Err("cannon requires an accessible world map node");
        }
        let campaign = self.campaign.as_ref().ok_or("campaign is missing")?;
        let target = campaign
            .cannon_destination(&self.graph, id)
            .ok_or("cannon route is invalid")?;
        self.save.record_completion(
            SlotKind::Regular,
            self.slot,
            self.graph.clone(),
            ProgressEvent {
                course: id,
                player: 0,
                normal_exit: true,
                secret_exit: false,
                star_coins: 0,
                award_lives: 0,
                award_score: 0,
            },
        )?;
        campaign.update_completion(self.save.slot_mut(SlotKind::Regular, self.slot)?);
        self.save.quick_save(self.slot)?;
        Ok(target)
    }

    /// A house is an authored map node with its own progress record.
    pub fn claim_gift(&mut self, course: CourseId, item: StockItem) -> Result<(), &'static str> {
        if self.phase != SessionPhase::WorldMap || !self.can_enter(course)? {
            return Err("gift house requires an accessible world map node");
        }
        use game_files::save::CourseFlags;
        let mut progress = self
            .save
            .progress(SlotKind::Regular, self.slot, self.graph.clone())?;
        if progress.slot.courses[usize::from(course.world)][usize::from(course.course)].0
            & CourseFlags::NORMAL_EXIT
            != 0
        {
            return Err("gift house reward already claimed");
        }
        if progress.slot.stock[item.index()] == u8::MAX {
            return Err("stock item is full");
        }
        let mut visit = ToadHouseVisit::default();
        visit.open()?;
        visit.claim(&mut progress, item.index())?;
        progress.complete(ProgressEvent {
            course,
            player: 0,
            normal_exit: true,
            secret_exit: false,
            star_coins: 0,
            award_lives: 0,
            award_score: 0,
        })?;
        if let Some(campaign) = &self.campaign {
            campaign.update_completion(&mut progress.slot);
        }
        self.save
            .commit_progress(SlotKind::Regular, self.slot, progress)?;
        self.save.quick_save(self.slot)
    }

    pub fn use_stock(&mut self, player: usize, item: StockItem) -> Result<StockUse, &'static str> {
        if self.phase != SessionPhase::WorldMap {
            return Err("stock can only be used on the world map");
        }
        let slot = self.save.slot_mut(SlotKind::Regular, self.slot)?;
        let mode = slot
            .player_modes
            .get_mut(player)
            .ok_or("invalid stock recipient")?;
        let quantity = &mut slot.stock[item.index()];
        if *quantity == 0 {
            return Err("stock item is empty");
        }
        let used = match item.equipment() {
            Some(power) if *mode == power as u8 => return Err("player already has this equipment"),
            Some(power) => {
                *mode = power as u8;
                StockUse::Equipped
            }
            None => StockUse::StarReady,
        };
        *quantity -= 1;
        Ok(used)
    }

    pub fn enter_stage(
        &mut self,
        course: CourseId,
        stage: StageRuntime,
        players: u8,
        mode: MultiplayerMode,
    ) -> Result<(), &'static str> {
        if !(1..=4).contains(&players) {
            return Err("stage session supports 1..=4 players");
        }
        if self.campaign.is_some() && !self.can_enter(course)? {
            return Err("campaign course is locked");
        }
        if self
            .campaign_course(course)
            .is_some_and(|course| course.role == crate::CourseRole::Cannon)
        {
            return Err("cannons activate on the map");
        }
        let modes = self.save_slot().player_modes;
        self.players = (0..usize::from(players))
            .map(|index| {
                use game_files::save::Powerup;
                let power = match Powerup::try_from(modes[index]) {
                    Ok(Powerup::Super) => PowerUp::Super,
                    Ok(Powerup::Fire) => PowerUp::Fire,
                    Ok(Powerup::Mini) => PowerUp::Mini,
                    Ok(Powerup::Propeller) => PowerUp::Propeller,
                    Ok(Powerup::Penguin) => PowerUp::Penguin,
                    Ok(Powerup::Ice) => PowerUp::Ice,
                    _ => PowerUp::Small,
                };
                Player {
                    power,
                    ..Player::default()
                }
            })
            .collect();
        self.multiplayer = if players > 1 {
            let (min, max) = stage.area().map_or((self.zone_min, self.zone_max), |area| {
                let x = f32::from(area.x);
                let y = f32::from(area.y);
                (
                    Vec3 { x, y, z: 0.0 },
                    Vec3 {
                        x: x + f32::from(area.width),
                        y: y + f32::from(area.height),
                        z: 0.0,
                    },
                )
            });
            Some(Multiplayer::new(mode, players, min, max)?)
        } else {
            None
        };
        self.course = Some(course);
        self.stage = Some(stage);
        self.phase = SessionPhase::Stage;
        self.course_play = CoursePlay::default();
        self.authored_actors = AuthoredActors::default();
        self.course_events = EventState::default();
        self.area_links.clear();
        self.zone_modifiers.clear();
        self.dynamics = StageDynamicsState::default();
        self.disconnected = 0;
        self.ironman = false;
        self.area_checkpoints.clear();
        self.set_environment(Environment::default());
        Ok(())
    }
    pub fn attach_yoshi(&mut self, yoshi: Yoshi) {
        self.yoshi = Some(yoshi)
    }
    pub fn attach_boss(&mut self, boss: Boss) {
        self.boss = Some(boss)
    }
    /// Bind explicitly authored behavior to the active story stage profiles.
    pub fn configure_actor_rules(&mut self, rules: ActorRules) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage
            || self
                .multiplayer
                .as_ref()
                .is_some_and(Multiplayer::is_competitive)
        {
            return Err("actor rules require active story play");
        }
        self.validate_actor_rules(self.course.ok_or("course id missing")?, &rules)?;
        self.authored_actors = AuthoredActors::new(rules);
        Ok(())
    }

    /// Install event channels and location rules for an active story course.
    pub fn configure_course_events(&mut self, events: CourseEvents) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage
            || self
                .multiplayer
                .as_ref()
                .is_some_and(Multiplayer::is_competitive)
        {
            return Err("course events require active story play");
        }
        events.validate()?;
        self.course_events = EventState::new(events);
        Ok(())
    }

    pub fn configure_stage_dynamics(&mut self, spec: StageDynamics) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage
            || self
                .multiplayer
                .as_ref()
                .is_some_and(Multiplayer::is_competitive)
        {
            return Err("stage dynamics require active story play");
        }
        spec.validate()?;
        self.dynamics = StageDynamicsState::new(spec, self.tick);
        Ok(())
    }

    pub fn companion_mounted(&self) -> bool {
        self.yoshi
            .as_ref()
            .is_some_and(|mount| mount.mounted_player.is_some())
            || self.course_play.glider.as_ref().is_some_and(|glider| {
                (0..self.players.len()).any(|seat| glider.carries(seat as u8))
            })
    }

    pub fn authored_shield_active(&self) -> bool {
        (0..self.players.len()).any(|seat| {
            self.multiplayer
                .as_ref()
                .is_none_or(|party| party.players[seat].alive && !party.players[seat].bubble)
                && self.authored_actors.shield_active(seat)
        })
    }

    pub fn configure_area_links(&mut self, links: Vec<AreaLink>) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage
            || self
                .multiplayer
                .as_ref()
                .is_some_and(Multiplayer::is_competitive)
        {
            return Err("area links require active story play");
        }
        self.stage
            .as_ref()
            .ok_or("stage runtime missing")?
            .validate_links(&links)?;
        self.area_links = links;
        Ok(())
    }

    fn follow_party_link(
        &mut self,
        active: [bool; 4],
        interact: [bool; 4],
    ) -> Result<bool, &'static str> {
        if self.area_links.is_empty() || self.players.iter().any(|player| player.goal_capture) {
            return Ok(false);
        }
        let stage = self.stage.as_mut().ok_or("stage runtime missing")?;
        let current = stage.current_area();
        let link = self.area_links.iter().find(|link| {
            link.source_area == current
                && self.players.iter().enumerate().any(|(seat, player)| {
                    active[seat]
                        && interact[seat]
                        && link
                            .trigger
                            .intersects(Aabb::around(player.position, Vec3::ZERO))
                })
        });
        let Some(&link) = link else { return Ok(false) };
        let spawn = stage.follow_link(link)?;
        if current != stage.current_area() {
            self.area_checkpoints.insert(
                current,
                (
                    self.course_play.spec.checkpoint.take(),
                    self.course_play.checkpoint,
                ),
            );
            let (spec, checked) = self
                .area_checkpoints
                .remove(&stage.current_area())
                .unwrap_or_default();
            self.course_play.spec.checkpoint = spec;
            self.course_play.checkpoint = checked;
        }
        self.authored_actors.leave_area();
        let area = stage.area().ok_or("linked area missing")?;
        let min = Vec3 {
            x: f32::from(area.x),
            y: f32::from(area.y),
            z: 0.0,
        };
        let max = min.translated(Vec3 {
            x: f32::from(area.width),
            y: f32::from(area.height),
            z: 0.0,
        });
        if let Some(team) = &mut self.multiplayer {
            team.camera.min = min;
            team.camera.max = max;
            team.camera.center = spawn;
        }
        for (index, player) in self.players.iter_mut().enumerate() {
            if let Some(glider) = &mut self.course_play.glider {
                glider.release(index as u8);
            }
            player.position = spawn;
            player.velocity = Vec3::ZERO;
            player.motion = Motion::Airborne;
            player.jump_hold = 0;
            player.wall_jump_ready = false;
            if let Some(mate) = self
                .multiplayer
                .as_mut()
                .and_then(|team| team.players.get_mut(index))
            {
                mate.carried_by = None;
                if mate.bubble {
                    player.position.y += 20.0;
                    self.course_play.bubble_wait[index] = 12;
                }
            }
        }
        self.audio.emit(AudioCue::AreaChange);
        Ok(true)
    }

    /// A story party shares one clear while each active teammate enters the goal pose.
    pub fn capture_party_goal(&mut self) {
        if let Some(team) = self
            .multiplayer
            .as_ref()
            .filter(|team| !team.is_competitive())
        {
            for (player, mate) in self.players.iter_mut().zip(&team.players) {
                if Multiplayer::walking(mate) {
                    player.goal_capture = true;
                    player.motion = Motion::Goal;
                    player.velocity = Vec3::ZERO;
                }
            }
        }
    }

    pub fn event_channels(&self) -> u64 {
        self.course_events.channels
    }

    /// Install stage-local mechanics before the first gameplay tick.
    pub fn configure_course_features(
        &mut self,
        features: CourseFeatures,
    ) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage
            || self
                .multiplayer
                .as_ref()
                .is_some_and(Multiplayer::is_competitive)
        {
            return Err("course features require active story play");
        }
        features.validate()?;
        self.course_play = CoursePlay::new(features);
        Ok(())
    }

    pub fn checkpoint_active(&self) -> bool {
        self.course_play.checkpoint
    }

    pub fn validate_actor_rules(
        &self,
        course: CourseId,
        rules: &ActorRules,
    ) -> Result<(), &'static str> {
        let allowed = self
            .campaign_course(course)
            .map_or(7, |metadata| metadata.star_coins);
        if !AuthoredActors::allows_medals(rules, allowed) {
            return Err("actor medal is outside the course's medal slots");
        }
        Ok(())
    }

    pub fn authored_medals(&self) -> u8 {
        self.authored_actors.advanced.medals
    }

    /// Keep geometric and actor medals in the same three per-course slots.
    pub fn sync_authored_medals(&mut self, mask: u8) {
        if self.authored_actors.has_advanced_rules() {
            self.authored_actors.advanced.medals |= mask & 7;
        }
    }

    /// Advance a scoring exit by one fixed tick once the course allows a clear.
    /// Returns `None` for no timed exit, or whether the animation is complete.
    pub fn advance_scoring_exit(&mut self) -> Option<bool> {
        if self.phase != SessionPhase::Stage {
            return None;
        }
        let walking = std::array::from_fn(|i| {
            self.multiplayer
                .as_ref()
                .and_then(|team| team.players.get(i))
                .is_none_or(Multiplayer::walking)
        });
        self.authored_actors.advance_scoring_exit(
            &self.stage.as_ref()?.actors,
            &mut self.players,
            walking,
            &mut self.hud,
            &mut self.audio,
        )
    }

    /// Authored normal exits feed the same save and clear path as goal bounds.
    pub fn at_authored_exit(&self) -> bool {
        self.phase == SessionPhase::Stage
            && self.authored_actors.enabled()
            && self.stage.as_ref().is_some_and(|stage| {
                self.players.iter().enumerate().any(|(index, player)| {
                    self.multiplayer
                        .as_ref()
                        .and_then(|team| team.players.get(index))
                        .is_none_or(Multiplayer::walking)
                        && self.authored_actors.at_exit(&stage.actors, player)
                })
            })
    }

    pub fn assist_status(&self) -> Option<AssistStatus> {
        if self.phase != SessionPhase::Stage {
            return None;
        }
        if self.course_play.assist.is_some() {
            Some(AssistStatus::Active)
        } else if self.players.len() == 1
            && !self.course_play.spec.assist.is_empty()
            && self
                .course
                .is_some_and(|course| self.super_guide_available(course))
        {
            Some(AssistStatus::Ready)
        } else {
            None
        }
    }

    pub fn start_assist(&mut self) -> Result<(), &'static str> {
        if self.assist_status() != Some(AssistStatus::Ready) {
            return Err("course assist is unavailable");
        }
        self.course_play.assist = Some((0, self.course_play.spec.assist[0].frames));
        self.save.record_assist_used(self.slot);
        self.audio.emit(AudioCue::AreaChange);
        Ok(())
    }

    pub fn stop_assist(&mut self) -> bool {
        self.course_play.assist.take().is_some()
    }

    pub fn ironman_enabled(&self) -> bool {
        self.ironman
    }

    pub fn configure_ironman(&mut self, enabled: bool) {
        if self.ironman == enabled {
            return;
        }
        self.ironman = enabled;
        self.hud.lives = if enabled {
            1
        } else {
            self.save_slot().lives[0]
        };
    }

    /// Update the connectivity of reserved Story Co-op seats at a tick boundary.
    /// Rejoining with a remaining life creates a rescue bubble beside the party.
    pub fn configure_connected_seats(&mut self, connected: u8) -> Result<(), &'static str> {
        if !(1..=4).contains(&self.players.len()) {
            return Err("invalid party size");
        }
        let all = (1 << self.players.len()) - 1;
        if connected == 0 || connected & !all != 0 {
            return Err("invalid connected seats");
        }
        let next = all ^ connected;
        let changed = next ^ self.disconnected;
        if changed == 0 {
            return Ok(());
        }
        if self.phase != SessionPhase::Stage {
            return Err("seat changes require active play");
        }
        let lives = self.save_slot().lives;
        let team = self
            .multiplayer
            .as_mut()
            .filter(|team| !team.is_competitive())
            .ok_or("seat changes require story co-op")?;
        let mut anchor = team
            .players
            .iter()
            .enumerate()
            .find(|(seat, mate)| connected & (1 << seat) != 0 && Multiplayer::walking(mate))
            .map(|(seat, _)| self.players[seat].position);

        for (seat, mate) in team.players.iter_mut().enumerate() {
            let bit = 1 << seat;
            if mate
                .carried_by
                .is_some_and(|carrier| next & (1 << carrier) != 0)
            {
                mate.carried_by = None;
            }
            if changed & bit == 0 {
                continue;
            }
            let joined = connected & bit != 0 && lives[seat] != 0;
            mate.alive = joined;
            mate.bubble = joined && anchor.is_some();
            mate.carried_by = None;
            let player = &mut self.players[seat];
            if joined {
                if let Some(position) = anchor {
                    player.position = position.translated(Vec3 {
                        y: 20.0,
                        ..Vec3::ZERO
                    });
                } else {
                    // A simultaneous handoff with no surviving walker needs a rescuer.
                    anchor = Some(player.position);
                }
                mate.position = player.position;
            }
            player.motion = Motion::Airborne;
            player.velocity = Vec3::ZERO;
            player.jump_hold = 0;
            player.wall_jump_ready = false;
            player.goal_capture = false;
            self.course_play.bubble_wait[seat] = if mate.bubble { 12 } else { 0 };
            self.course_play.bubble_held &= !bit;
            self.course_play.interact_held &= !bit;
            self.dynamics.seats[seat] = Default::default();
            if let Some(glider) = &mut self.course_play.glider {
                glider.release(seat as u8);
            }
        }
        self.disconnected = next;
        Ok(())
    }

    pub fn connected_seats(&self) -> u8 {
        ((1 << self.players.len()) - 1) & !self.disconnected
    }

    pub fn bubble_player(&mut self, id: u8) -> bool {
        if self.phase != SessionPhase::Stage {
            return false;
        }
        let Some(team) = &mut self.multiplayer else {
            return false;
        };
        let index = usize::from(id);
        if index >= self.players.len() || !team.bubble(id) {
            return false;
        }
        if !team.is_competitive() {
            self.course_play.bubble_wait[index] = 12;
            let player = &mut self.players[index];
            player.position.y += 22.0;
            player.velocity = Vec3::ZERO;
            if let Some(glider) = &mut self.course_play.glider {
                glider.release(id);
            }
        }
        true
    }

    fn apply_bubble_inputs(&mut self, inputs: &[Input]) {
        for index in 0..self.players.len() {
            let delay = &mut self.course_play.bubble_wait[index];
            *delay = delay.saturating_sub(1);
            let bit = 1 << index;
            if !inputs.get(index).is_some_and(|input| input.bubble) {
                self.course_play.bubble_held &= !bit;
                continue;
            }
            let pressed = self.course_play.bubble_held & bit == 0;
            self.course_play.bubble_held |= bit;
            if pressed {
                self.bubble_player(index as u8);
            }
        }
    }

    fn handle_story_deaths(&mut self, hazard_hits: &[(usize, Hazard)]) -> Result<(), &'static str> {
        if self.ironman && !hazard_hits.is_empty() {
            self.hud.lives = 0;
            self.game_over();
            return Ok(());
        }
        let slot = self.save.slot_mut(SlotKind::Regular, self.slot)?;
        for &(index, _) in hazard_hits {
            slot.lives[index] = slot.lives[index].saturating_sub(1);
            if let Some(glider) = &mut self.course_play.glider {
                glider.release(index as u8);
            }
            if let Some(multi) = &mut self.multiplayer {
                for other in &mut multi.players {
                    if other.carried_by == Some(index as u8) {
                        other.carried_by = None;
                    }
                }
                let player = &mut multi.players[index];
                player.alive = slot.lives[index] != 0;
                player.bubble = player.alive;
                if let Some(helper) = multi.players.iter().position(Multiplayer::walking) {
                    let mut anchor = self.players[helper].position;
                    anchor.x += 20.0 * f32::from(self.players[helper].facing);
                    anchor.y += 10.0;
                    self.players[index].position = anchor;
                    self.players[index].velocity = Vec3::ZERO;
                    self.course_play.bubble_wait[index] = 12;
                }
            }
        }
        if hazard_hits.iter().any(|&(index, _)| index == 0) {
            self.hud.lives = slot.lives[0];
        }
        let wiped = self
            .multiplayer
            .as_ref()
            .map_or(!hazard_hits.is_empty(), |multi| {
                multi
                    .players
                    .iter()
                    .all(|player| !Multiplayer::walking(player))
            });
        if wiped {
            let lives = slot.lives;
            if let Some(checkpoint) = self.course_play.spec.checkpoint.filter(|_| {
                !hazard_hits.is_empty()
                    && self.course_play.checkpoint
                    && lives[..self.players.len()].iter().any(|&count| count > 0)
            }) {
                for (index, player) in self.players.iter_mut().enumerate() {
                    player.position = checkpoint.respawn;
                    player.velocity = Vec3::ZERO;
                    player.motion = Motion::Airborne;
                    player.jump_hold = 0;
                    player.invincibility = 60;
                    if let Some(multi) = &mut self.multiplayer {
                        multi.players[index].alive =
                            lives[index] != 0 && self.disconnected & (1 << index) == 0;
                        multi.players[index].bubble = false;
                        multi.players[index].carried_by = None;
                    }
                }
                self.course_play.assist = None;
                self.audio.emit(AudioCue::Checkpoint);
            } else {
                self.game_over();
            }
        }
        Ok(())
    }

    fn rescue_bubbles(&mut self, held: &[Input]) {
        if let Some(multi) = &mut self.multiplayer {
            for index in 0..self.players.len() {
                if !multi.players[index].bubble || self.course_play.bubble_wait[index] != 0 {
                    continue;
                }
                let pos = self.players[index].position;
                if let Some(helper) =
                    multi
                        .players
                        .iter()
                        .enumerate()
                        .position(|(other, player)| {
                            other != index
                                && Multiplayer::walking(player)
                                && within(pos, self.players[other].position, 13.0, 18.0)
                        })
                {
                    if multi.pop_bubble(index as u8, helper as u8) {
                        let position = self.players[helper].position;
                        let player = &mut self.players[index];
                        player.position = position;
                        player.motion = Motion::Airborne;
                        player.velocity = Vec3::ZERO;
                        player.invincibility = player.invincibility.max(35);
                        // The button must be released before this player can bubble again.
                        if held.get(index).is_some_and(|input| input.bubble) {
                            self.course_play.bubble_held |= 1 << index;
                        }
                        let audio_start = self.audio.events().len();
                        self.audio.emit(AudioCue::PowerUp);
                        self.audio.tag_since(audio_start, position.x);
                    }
                }
            }
        }
    }

    fn check_checkpoint(&mut self) {
        if let Some(checkpoint) = self.course_play.spec.checkpoint {
            if !self.course_play.checkpoint
                && self.players.iter().enumerate().any(|(index, player)| {
                    self.multiplayer.as_ref().is_none_or(|multi| {
                        multi.players.get(index).is_some_and(Multiplayer::walking)
                    }) && checkpoint
                        .trigger
                        .intersects(Aabb::around(player.position, Vec3::ZERO))
                })
            {
                self.course_play.checkpoint = true;
                self.audio.emit(AudioCue::Checkpoint);
            }
        }
    }
    pub fn tick(&mut self, inputs: &[Input]) -> Result<SessionTick, &'static str> {
        if self.phase != SessionPhase::Stage {
            return Err("gameplay tick requires an active stage");
        }
        let cue_start = self.audio.events().len();
        let previous_timer = self.hud.timer_seconds;
        let second_elapsed = self.hud.tick();
        if previous_timer > 100 && self.hud.timer_seconds == 100 {
            self.audio.emit(AudioCue::HurryUp);
        }
        let elapsed = self.tick.wrapping_sub(self.environment_start);
        let competitive = self
            .multiplayer
            .as_ref()
            .is_some_and(Multiplayer::is_competitive);
        if competitive && second_elapsed && self.hud.timer_seconds <= 3 {
            self.audio.emit(AudioCue::BattleCountdown);
        }
        let free_for_all = self
            .multiplayer
            .as_ref()
            .is_some_and(|m| m.mode == MultiplayerMode::FreeForAll);
        let assisted = self.course_play.assist.is_some();
        let guided = self.course_play.assist_frame().map(|input| [input]);
        let inputs = guided.as_ref().map_or(inputs, |input| input.as_slice());
        if !competitive {
            self.apply_bubble_inputs(inputs);
        }
        let mut before: [Vec3; 4] =
            std::array::from_fn(|i| self.players.get(i).map_or(Vec3::ZERO, |p| p.position));
        let mut before_feet =
            std::array::from_fn(|i| self.players.get(i).map_or(0.0, |p| p.feet().y));
        let mut hazard_hits = Vec::new();
        let mut interact_pressed = [false; 4];
        let spatial_party = self.players.len() > 1;
        let advanced = self.dynamics.spec.advanced_movement;
        let modifier = self.zone_modifier();
        let environment = modifier.environment(self.environment);
        for ((i, p), pressed) in self
            .players
            .iter_mut()
            .enumerate()
            .zip(&mut interact_pressed)
        {
            let mut multiplayer_player =
                self.multiplayer.as_mut().and_then(|m| m.players.get_mut(i));
            if p.motion == Motion::Goal
                || multiplayer_player
                    .as_ref()
                    .is_some_and(|mp| !mp.alive || mp.bubble || mp.carried_by.is_some())
            {
                continue;
            }
            let input = inputs.get(i).copied().unwrap_or_default();
            let audio_start = self.audio.events().len();
            let bit = 1 << i;
            let interact = input.interact && self.course_play.interact_held & bit == 0;
            *pressed = interact;
            if input.interact {
                self.course_play.interact_held |= bit;
            } else {
                self.course_play.interact_held &= !bit;
            }
            if let Some(glider) = &mut self.course_play.glider {
                if advanced && input.crouch && interact && glider.carries(i as u8) {
                    glider.release(i as u8);
                    *pressed = false;
                } else {
                    glider.pre_move(p, i as u8, input, interact);
                }
            }
            let input = modifier.ground(p, input);
            let previous_coins = p.coins;
            let pound = input.ground_pound || p.motion == Motion::GroundPound;
            let (physics, airborne) = if advanced {
                let submerged = environment.submerged(p.position)
                    || self.grid.kind_at(p.position) == TileKind::Water;
                self.dynamics.seats[i].prepare(p, input, submerged, &mut self.audio)
            } else {
                (input, false)
            };
            p.tick_in_environment(
                physics,
                &self.grid,
                &mut self.hud,
                &mut self.audio,
                environment,
                elapsed,
            );
            if advanced {
                self.dynamics.seats[i].after_step(p, airborne, pound, &mut self.audio);
            }
            if let Some(glider) = &mut self.course_play.glider {
                let used = glider.after_move(
                    i as u8,
                    p,
                    *pressed,
                    &mut self.course_play.forage,
                    &mut self.audio,
                );
                if advanced && used {
                    *pressed = false;
                }
            }
            if competitive {
                if let Some(mp) = &mut multiplayer_player {
                    let coins = p.coins.saturating_sub(previous_coins);
                    mp.coins = mp.coins.saturating_add(coins);
                    mp.score = mp.score.saturating_add(u32::from(coins) * 100);
                }
                // Iteration order breaks ties when several players reach a coin
                // on the same tick. The consumed cell stays gone on replay.
                for (x, y) in std::mem::take(&mut p.collected_tiles) {
                    let mut cell = self.grid.cell(x, y);
                    cell.kind = crate::tile_collision::TileKind::Empty;
                    self.grid.set(x as usize, y as usize, cell);
                }
            }
            if spatial_party {
                self.audio.tag_since(audio_start, p.position.x);
            }
            let feet = p.feet();
            let hazard = self
                .environment
                .hazard_at(feet, elapsed)
                .or_else(|| {
                    let bounds = Aabb::around(
                        p.position,
                        Vec3 {
                            x: 7.0,
                            y: p.position.y - feet.y,
                            z: 4.0,
                        },
                    );
                    let below = feet.translated(Vec3 {
                        y: -0.1,
                        ..Vec3::ZERO
                    });
                    (self.grid.touches_kind(bounds, TileKind::Damage)
                        || self.grid.kind_at(below) == TileKind::Damage)
                        .then_some(Hazard::Tile)
                })
                .or_else(|| {
                    self.dynamics
                        .behind(p.position.x, self.tick)
                        .then_some(Hazard::Scroll)
                });
            if let Some(hazard) = hazard {
                hazard_hits.push((i, hazard));
                if competitive {
                    if let Some(mp) = multiplayer_player {
                        mp.alive = false;
                    }
                }
            }
        }
        if competitive {
            if !hazard_hits.is_empty()
                && self
                    .multiplayer
                    .as_ref()
                    .is_some_and(|m| m.players.iter().all(|p| !p.alive))
            {
                self.game_over();
            }
        } else {
            self.handle_story_deaths(&hazard_hits)?;
            if self.phase == SessionPhase::Stage {
                self.rescue_bubbles(inputs);
                self.check_checkpoint();
            }
        }
        if let Some(glider) = &mut self.course_play.glider {
            glider.tick_seed(&self.grid);
        }
        let walking = std::array::from_fn(|i| {
            self.multiplayer
                .as_ref()
                .and_then(|multi| multi.players.get(i))
                .is_none_or(Multiplayer::walking)
        });
        for &(seat, _) in &hazard_hits {
            interact_pressed[seat] = false;
        }
        if self.phase == SessionPhase::Stage && self.course_events.enabled() {
            let moved = self.course_events.tick(
                &mut self.players,
                walking,
                &mut interact_pressed,
                &self.grid,
                &mut self.audio,
            );
            for (seat, moved) in moved.into_iter().enumerate() {
                if moved {
                    before[seat] = self.players[seat].position;
                    before_feet[seat] = self.players[seat].feet().y;
                }
            }
        }
        let linked = self.phase == SessionPhase::Stage
            && self.follow_party_link(walking, interact_pressed)?;
        if linked {
            self.dynamics.seats = Default::default();
            interact_pressed.fill(false);
            for (seat, player) in self.players.iter().enumerate() {
                before[seat] = player.position;
                before_feet[seat] = player.feet().y;
            }
        } else if self.phase == SessionPhase::Stage && (free_for_all || !competitive) {
            self.party_bounces(before, !competitive);
        }
        if let Some(yoshi) = &mut self.yoshi {
            if inputs.first().is_some_and(|input| input.jump_held) {
                yoshi.flutter(true);
            }
        }
        if let Some(boss) = &mut self.boss {
            boss.tick();
        }
        self.tick = self.tick.wrapping_add(1);
        let stage = self.stage.as_mut().ok_or("stage runtime missing")?;
        let mut effects = Vec::new();
        if self.phase == SessionPhase::Stage && self.authored_actors.enabled() {
            let events = self.authored_actors.tick(
                &mut stage.actors,
                &self.grid,
                Contacts {
                    players: &mut self.players,
                    inputs,
                    before,
                    before_feet,
                    interact: interact_pressed,
                    checkpoint_available: !self.course_play.checkpoint,
                    active: walking,
                    mounted: std::array::from_fn(|seat| {
                        advanced
                            && self
                                .course_play
                                .glider
                                .as_ref()
                                .is_some_and(|glider| glider.carries(seat as u8))
                    }),
                    parked: &stage.parked,
                    hud: &mut self.hud,
                    audio: &mut self.audio,
                },
            );
            if advanced {
                for (seat, velocity) in self.dynamics.seats.iter_mut().zip(events.carry) {
                    seat.set_carry(velocity);
                }
            }
            if events.deleted {
                stage.flush_actor_deletes();
            }
            if events.brick_shattered {
                effects.push(EffectCue::BrickShatter);
            } else if events.bumped {
                effects.push(EffectCue::BlockBump);
            }
            if events.ice_shattered {
                effects.push(EffectCue::IceShatter);
            }
            if let Some(checkpoint) = events.checkpoint {
                self.course_play.spec.checkpoint = Some(checkpoint);
                self.course_play.checkpoint = true;
                self.audio.emit(AudioCue::Checkpoint);
            }
        }
        if self.multiplayer.is_none() {
            if let Some(player) = self.players.first() {
                stage.set_camera_target(player.position);
            }
        }
        let report = stage.tick();
        let mut camera = if let Some(m) = &mut self.multiplayer {
            for (i, p) in self.players.iter().enumerate() {
                if let Some(mp) = m.players.get_mut(i) {
                    mp.position = p.position;
                }
            }
            m.update_camera();
            m.camera.center
        } else {
            report.camera
        };
        if let Some(x) = self.dynamics.camera_x(self.tick) {
            camera.x = x;
        }
        let mut sprites: Vec<_> = self
            .stage
            .as_ref()
            .unwrap()
            .actors
            .iter()
            .map(|actor| crate::render_list::Sprite {
                actor: actor.id,
                position: actor.position,
                resource: match actor.kind {
                    crate::actor::ActorKind::Profile(id) => self.authored_actors.marker(id),
                    crate::actor::ActorKind::Player => crate::render_list::Marker::Player as u32,
                    crate::actor::ActorKind::Enemy => crate::render_list::Marker::Enemy as u32,
                    crate::actor::ActorKind::Object => crate::render_list::Marker::Object as u32,
                    crate::actor::ActorKind::Effect => crate::render_list::Marker::Particle as u32,
                },
                layer: 0,
            })
            .collect();
        use crate::{
            actor::ActorId,
            render_list::{Marker, Sprite},
        };
        let marker = |id, position, kind, layer| Sprite {
            actor: ActorId(u64::MAX - id),
            position,
            resource: kind as u32,
            layer,
        };
        for (i, player) in self.players.iter().enumerate() {
            let state = self.multiplayer.as_ref().and_then(|mp| mp.players.get(i));
            if state.is_none_or(|p| p.alive) {
                let kind = if state.is_some_and(|p| p.bubble) {
                    Marker::Bubble
                } else {
                    Marker::Player
                };
                sprites.push(marker(i as u64, player.position, kind, 2));
            }
        }
        if let Some(yoshi) = &self.yoshi {
            sprites.push(marker(4, yoshi.position, Marker::Companion, 1));
        }
        if let Some(boss) = &self.boss {
            sprites.push(marker(5, boss.position, Marker::Boss, 1));
            if let Some(projectile) = boss.projectile {
                sprites.push(marker(6, projectile, Marker::Particle, 3));
            }
        }
        if self.assist_status() == Some(AssistStatus::Ready) && !assisted {
            let mut position = self.players[0].position;
            position.x += 30.0;
            position.y += 28.0;
            sprites.push(marker(7, position, Marker::Assist, 3));
        }
        sprites.extend(self.authored_actors.combat_sprites());
        for (i, (position, kind)) in self.course_play.markers().enumerate() {
            sprites.push(marker(16 + i as u64, position, kind, 1));
        }
        for &(_, cue) in &self.audio.events()[cue_start..] {
            let effect = match cue {
                AudioCue::Coin => EffectCue::CoinSparkle,
                AudioCue::Stomp
                    if !effects.contains(&EffectCue::BrickShatter)
                        && !effects.contains(&EffectCue::IceShatter) =>
                {
                    EffectCue::StompPuff
                }
                _ => continue,
            };
            if !effects.contains(&effect) {
                effects.push(effect);
            }
        }
        if self.ironman {
            self.hud.lives = self.hud.lives.min(1);
        }
        let frame = RenderFrame {
            tick: self.tick,
            camera: self.grid.clamp_camera(camera),
            viewport: Viewport {
                x: 0.,
                y: 0.,
                width: 640.,
                height: 480.,
            },
            tiles: Vec::new(),
            sprites,
            hud: HudOverlay {
                timer: self.hud.timer_seconds,
                score: self.hud.score,
                lives: self.hud.lives,
                coins: self.hud.coins,
            },
            effects,
        };
        Ok(SessionTick {
            tick: self.tick,
            frame,
            phase: self.phase,
            hazard_hits,
            spotlights: self
                .players
                .iter()
                .enumerate()
                .filter(|(i, _)| {
                    self.multiplayer
                        .as_ref()
                        .and_then(|m| m.players.get(*i))
                        .is_none_or(|mp| mp.alive)
                })
                .filter_map(|(_, p)| {
                    self.zone_modifier()
                        .environment(self.environment)
                        .spotlight(p.position)
                })
                .collect(),
        })
    }
    pub fn clear_course(
        &mut self,
        secret_exit: bool,
        star_coins: u8,
        score: u32,
    ) -> Result<(), &'static str> {
        if self.phase != SessionPhase::Stage {
            return Err("course clear requires an active stage");
        }
        let course = self.course.ok_or("course id missing")?;
        if let Some(campaign) = &self.campaign {
            let metadata = campaign
                .course(course)
                .ok_or("course is outside the campaign")?;
            if (secret_exit && !metadata.secret_exit) || star_coins & !metadata.star_coins != 0 {
                return Err("exit or Star Coins are not present in this course");
            }
        }
        self.save.record_completion(
            SlotKind::Regular,
            self.slot,
            self.graph.clone(),
            ProgressEvent {
                course,
                player: 0,
                normal_exit: !secret_exit,
                secret_exit,
                star_coins,
                award_lives: 0,
                award_score: score,
            },
        )?;
        if let Some(campaign) = &self.campaign {
            campaign.update_completion(self.save.slot_mut(SlotKind::Regular, self.slot)?);
        }
        self.save.quick_save(self.slot)?;
        self.phase = SessionPhase::CourseClear;
        self.audio.emit(AudioCue::Goal);
        Ok(())
    }
    pub fn return_to_map(&mut self) {
        if self.phase == SessionPhase::CourseClear {
            self.stage = None;
            self.zone_modifiers.clear();
            self.phase = SessionPhase::WorldMap;
        }
    }
    /// A competitive result cannot mark a campaign exit or award a save clear.
    pub fn finish_match(&mut self) -> Result<crate::multiplayer::MatchResult, &'static str> {
        if !matches!(self.phase, SessionPhase::Stage | SessionPhase::GameOver) {
            return Err("match requires an active stage");
        }
        let result = self
            .multiplayer
            .as_ref()
            .and_then(Multiplayer::result)
            .ok_or("no competitive match")?;
        self.phase = SessionPhase::CourseClear;
        self.audio.emit(AudioCue::Goal);
        Ok(result)
    }

    pub fn open_bridge(&mut self, row: usize, first: usize, last: usize) {
        if first <= last && self.grid.contains(first, row) && self.grid.contains(last, row) {
            for x in first..=last {
                self.grid
                    .set(x, row, crate::tile_collision::TileCell::default());
            }
        }
    }

    pub fn coin_at(&self, x: i32, y: i32) -> bool {
        self.grid.cell(x, y).kind == crate::tile_collision::TileKind::Coin
    }

    pub fn listener_submerged(&self) -> bool {
        let (wet, listeners) = self
            .players
            .iter()
            .enumerate()
            .filter(|(seat, _)| {
                self.multiplayer
                    .as_ref()
                    .and_then(|party| party.players.get(*seat))
                    .is_none_or(Multiplayer::walking)
            })
            .fold((0, 0), |(wet, count), (_, player)| {
                let submerged = self.environment.submerged(player.position)
                    || self.grid.kind_at(player.position) == TileKind::Water;
                (wet + usize::from(submerged), count + 1)
            });
        listeners != 0 && wet * 2 >= listeners
    }

    fn party_bounces(&mut self, before: [Vec3; 4], story: bool) {
        let Some(multi) = &mut self.multiplayer else {
            return;
        };
        let eligible = |player: &crate::multiplayer::MultiPlayer| {
            player.alive && !player.bubble && player.carried_by.is_none()
        };
        for (index, previous) in before.into_iter().enumerate().take(self.players.len()) {
            if !multi.players.get(index).is_some_and(eligible) {
                continue;
            }
            let p = &self.players[index];
            if p.velocity.y >= 0.0 {
                continue;
            }
            let target = self
                .players
                .iter()
                .enumerate()
                .find(|(other, target)| {
                    let top = target.position.y + 24.0;
                    *other != index
                        && multi.players.get(*other).is_some_and(eligible)
                        && (p.position.x - target.position.x).abs() < 14.0
                        && (!story || (p.position.z - target.position.z).abs() < 8.0)
                        && previous.y >= top
                        && p.position.y < top
                        && p.position.y > target.position.y
                })
                .map(|(index, _)| index);
            if let Some(target) = target {
                if story || multi.head_bounce(index as u8, target as u8) {
                    if story {
                        self.players[index].position.y = self.players[target].position.y + 24.0;
                    }
                    let audio_start = self.audio.events().len();
                    self.players[index].stomp_bounce(false, &mut self.audio);
                    self.audio
                        .tag_since(audio_start, self.players[index].position.x);
                }
            }
        }
    }

    pub fn game_over(&mut self) {
        if !self
            .multiplayer
            .as_ref()
            .is_some_and(Multiplayer::is_competitive)
        {
            let _ = self.record_death();
        }
        self.phase = SessionPhase::GameOver;
    }
    pub fn can_enter(&self, course: CourseId) -> Result<bool, &'static str> {
        if let Some(campaign) = &self.campaign {
            return Ok(campaign.can_enter(self.save_slot(), &self.graph, course));
        }
        Ok(self
            .save
            .progress(SlotKind::Regular, self.slot, self.graph.clone())?
            .can_enter(course))
    }
    pub fn save_slot(&self) -> &game_files::save::Slot {
        self.save.slot(SlotKind::Regular, self.slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_files::{
        course::{Area, Course, Entrance, Settings, StageFile},
        save,
    };
    use std::collections::BTreeMap;
    const HEADER: usize = 0x6a0;
    const SLOT: usize = 0x980;
    fn crc(d: &[u8]) -> u32 {
        let mut c = u32::MAX;
        for b in d {
            c ^= u32::from(*b);
            for _ in 0..8 {
                c = (c >> 1) ^ if c & 1 != 0 { 0xedb88320 } else { 0 };
            }
        }
        !c
    }
    fn seal(d: &mut [u8]) {
        let n = d.len() - 4;
        let value = crc(&d[..n]).to_be_bytes();
        d[n..].copy_from_slice(&value);
    }
    fn save() -> Vec<u8> {
        let mut b = vec![0; save::SIZE];
        b[..5].copy_from_slice(b"SMNE\x0e");
        seal(&mut b[4..HEADER]);
        for s in b[HEADER..].as_chunks_mut::<SLOT>().0 {
            s[0] = 14;
            seal(s);
        }
        b
    }
    fn stage() -> StageRuntime {
        let f = StageFile {
            number: 1,
            course: Course {
                tilesets: [[0; 0x20]; 4],
                settings: Settings {
                    unk_0: [0; 16],
                    start_entrance: 1,
                    unk_11: [0; 3],
                },
                scroll_limits: vec![],
                block3: vec![],
                backgrounds_a: vec![],
                backgrounds_b: vec![],
                entrances: vec![Entrance {
                    x: 1,
                    y: 1,
                    unk_4: [0; 4],
                    id: 1,
                    dest_file: 0,
                    dest_entrance: u8::MAX,
                    kind: 0,
                    unk_c: 0,
                    area: 1,
                    unk_e: 0,
                    unk_f: 0,
                    flags: 0,
                    unk_12: [0; 2],
                }],
                objects: vec![],
                object_kinds: vec![],
                areas: vec![Area {
                    x: 0,
                    y: 0,
                    width: 64,
                    height: 64,
                    color_obj: 0,
                    unk_a: 0,
                    id: 1,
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
                }],
                block10: vec![],
                scroll_areas: vec![],
                runs: vec![],
                nodes: vec![],
            },
            layers: [None, None, None],
        };
        StageRuntime::boot(f, BTreeMap::new()).unwrap()
    }
    fn session() -> GameSession {
        GameSession::new(
            &save(),
            CourseUnlockGraph::default(),
            CollisionGrid::new(20, 20),
        )
        .unwrap()
    }
    fn course() -> CourseId {
        CourseId {
            world: 0,
            course: 0,
        }
    }
    #[test]
    fn starts_title_and_selects_slot() {
        let mut s = session();
        assert_eq!(s.phase(), SessionPhase::Title);
        s.select_slot(2).unwrap();
        assert_eq!(s.phase(), SessionPhase::WorldMap);
        assert!(s.select_slot(3).is_err());
    }

    #[test]
    fn quick_slots_replay_press_with_exact_snapshot_bytes() {
        use crate::{press::PressScript, quick_slots::QuickSlots};
        let script: PressScript = "0:down:18 2:2:6 p2:1:up:15 p3:4:a p4:8:shake"
            .parse()
            .unwrap();
        let mut game = session();
        game.enter_stage(course(), stage(), 4, MultiplayerMode::StoryCoop)
            .unwrap();
        let mut slots = QuickSlots::default();
        for _ in 0..5 {
            slots.step_press(&mut game, &script, 4).unwrap();
        }
        let slot = slots.save(&game);
        let mut expected = Vec::new();
        for _ in 0..10 {
            slots.step_press(&mut game, &script, 4).unwrap();
            expected.push(game.snapshot_digest());
        }
        let bytes = game.snapshot();
        slots.load(slot, &mut game).unwrap();
        assert_eq!(slots.frame(), 5);
        for digest in expected {
            slots.step_press(&mut game, &script, 4).unwrap();
            assert_eq!(game.snapshot_digest(), digest);
        }
        assert_eq!(game.snapshot(), bytes);
    }

    #[test]
    fn quick_slots_wrap_and_only_evict_oldest() {
        use crate::quick_slots::{QuickSlots, QUICK_SLOTS};
        let mut game = session();
        game.enter_stage(course(), stage(), 1, MultiplayerMode::StoryCoop)
            .unwrap();
        let mut slots = QuickSlots::default();
        for slot in 0..QUICK_SLOTS + 2 {
            assert_eq!(slots.save(&game), slot % QUICK_SLOTS);
            slots.step(&mut game, &[Input::default()]).unwrap();
        }
        for slot in 0..QUICK_SLOTS {
            assert!(slots.is_occupied(slot));
            slots.load(slot, &mut game).unwrap();
            let expected = if slot < 2 { slot + QUICK_SLOTS } else { slot } as u64;
            assert_eq!(slots.frame(), expected);
            assert_eq!(game.tick_count(), expected);
        }
    }

    #[test]
    fn invalid_quick_slot_leaves_state_and_cursor_unchanged() {
        let mut game = session();
        let before = game.snapshot();
        let mut slots = crate::quick_slots::QuickSlots::default();
        assert!(slots.load(9, &mut game).is_err());
        assert!(slots.load(10, &mut game).is_err());
        assert!(!slots.is_occupied(usize::MAX));
        assert_eq!(game.snapshot(), before);
        assert_eq!(slots.frame(), 0);
    }

    #[test]
    fn failed_single_step_does_not_advance_cursor() {
        let mut slots = crate::quick_slots::QuickSlots::default();
        let mut game = session();
        assert!(slots.step(&mut game, &[Input::default()]).is_err());
        assert_eq!(slots.frame(), 0);
    }

    #[test]
    fn step_press_rejects_missing_player_seats() {
        let mut game = session();
        game.enter_stage(course(), stage(), 1, MultiplayerMode::StoryCoop)
            .unwrap();
        let mut slots = crate::quick_slots::QuickSlots::default();
        assert!(slots
            .step_press(&mut game, &"p4:1:2".parse().unwrap(), 1)
            .is_err());
        assert_eq!(game.tick_count(), 0);
    }

    #[test]
    fn loading_slot_does_not_rewind_eviction_order() {
        let mut game = session();
        let mut slots = crate::quick_slots::QuickSlots::default();
        assert_eq!(slots.save(&game), 0);
        game.select_slot(1).unwrap();
        assert_eq!(slots.save(&game), 1);
        slots.load(0, &mut game).unwrap();
        assert_eq!(game.phase(), SessionPhase::Title);
        assert_eq!(slots.save(&game), 2);
    }

    #[test]
    fn stage_entry_and_tick_emit_frame() {
        let mut s = session();
        s.select_slot(0).unwrap();
        s.enter_stage(course(), stage(), 1, MultiplayerMode::StoryCoop)
            .unwrap();
        let t = s.tick(&[Input::default()]).unwrap();
        assert_eq!(t.tick, 1);
        assert_eq!(t.frame.tick, 1);
    }
    #[test]
    fn supports_four_player_session() {
        let mut s = session();
        s.enter_stage(course(), stage(), 4, MultiplayerMode::StoryCoop)
            .unwrap();
        assert_eq!(s.players.len(), 4);
        assert!(s.multiplayer.is_some());
    }
    #[test]
    fn invalid_player_count_is_rejected() {
        let mut s = session();
        assert!(s
            .enter_stage(course(), stage(), 5, MultiplayerMode::FreeForAll)
            .is_err());
    }
    #[test]
    fn course_clear_commits_quick_save_and_returns_map() {
        let mut s = session();
        s.select_slot(0).unwrap();
        s.enter_stage(course(), stage(), 1, MultiplayerMode::StoryCoop)
            .unwrap();
        s.clear_course(false, 3, 9000).unwrap();
        assert_eq!(s.phase(), SessionPhase::CourseClear);
        assert_eq!(s.save_slot().score, 9000);
        s.return_to_map();
        assert_eq!(s.phase(), SessionPhase::WorldMap);
    }
    #[test]
    fn game_over_changes_session_phase() {
        let mut s = session();
        s.game_over();
        assert_eq!(s.phase(), SessionPhase::GameOver);
    }
    #[test]
    fn clear_requires_stage() {
        assert!(session().clear_course(false, 0, 0).is_err());
    }
    #[test]
    fn deterministic_two_player_replay() {
        let (mut a, mut b) = (session(), session());
        for s in [&mut a, &mut b] {
            s.enter_stage(course(), stage(), 2, MultiplayerMode::StoryCoop)
                .unwrap();
        }
        let script = (0..20)
            .map(|i| Input {
                right: i < 10,
                jump: i == 1,
                jump_held: i < 6,
                ..Default::default()
            })
            .collect::<Vec<_>>();
        let mut ha = Vec::new();
        let mut hb = Vec::new();
        for input in script {
            ha.push(a.tick(&[input, input]).unwrap().frame);
            hb.push(b.tick(&[input, input]).unwrap().frame);
        }
        assert_eq!(ha, hb);
        assert_eq!(a.save_bytes(), b.save_bytes());
    }
    #[test]
    fn session_attaches_yoshi_and_boss() {
        let mut s = session();
        s.attach_yoshi(Yoshi::default());
        s.attach_boss(Boss::new(crate::bosses::BossKind::Koopaling));
        assert!(s.yoshi.is_some());
        assert!(s.boss.is_some());
    }
    #[test]
    fn stage_clear_unlocks_next_course() {
        let mut graph = CourseUnlockGraph::default();
        graph.add(crate::world::UnlockEdge {
            from: course(),
            to: CourseId {
                world: 0,
                course: 1,
            },
            requires_secret: false,
        });
        let mut s = GameSession::new(&save(), graph, CollisionGrid::new(20, 20)).unwrap();
        s.select_slot(0).unwrap();
        s.enter_stage(course(), stage(), 1, MultiplayerMode::StoryCoop)
            .unwrap();
        s.clear_course(false, 0, 0).unwrap();
        assert!(s
            .can_enter(CourseId {
                world: 0,
                course: 1
            })
            .unwrap());
    }
}
