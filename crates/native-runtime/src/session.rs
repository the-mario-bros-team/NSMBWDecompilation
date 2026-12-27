//! Top-level native game session joining saves, world progression and stage play.
use crate::{
    actor::Vec3,
    audio_cues::{AudioCue, AudioCueQueue},
    bosses::Boss,
    campaign::Campaign,
    hud_state::HudState,
    multiplayer::{Multiplayer, MultiplayerMode},
    player::{Input, Player},
    render_list::{HudOverlay, RenderFrame, Viewport},
    save_session::{SaveSession, SlotKind},
    stage::StageRuntime,
    tile_collision::CollisionGrid,
    water_ice::{Environment, Hazard, Spotlight},
    world::{CourseId, CourseUnlockGraph, ProgressEvent},
    yoshi::Yoshi,
};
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
    stage: Option<StageRuntime>,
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
    environment_start
});

impl GameSession {
    pub(crate) fn validate_snapshot(&self) -> Result<(), crate::snapshot::SnapshotError> {
        use crate::snapshot::SnapshotError::InvalidState;
        if self.slot >= 3 {
            return Err(InvalidState("invalid session save slot"));
        }
        if matches!(self.phase, SessionPhase::Stage | SessionPhase::CourseClear)
            && (self.stage.is_none() || self.course.is_none())
        {
            return Err(InvalidState("active stage missing"));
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
    pub fn tick_count(&self) -> u64 {
        self.tick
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
        self.phase = phase;
    }
    pub fn set_collision_grid(&mut self, grid: CollisionGrid) {
        self.grid = grid;
    }
    pub fn quick_save(&mut self) -> Result<(), &'static str> {
        self.save.quick_save(self.slot)
    }
    pub fn campaign_course(&self, course: CourseId) -> Option<&crate::campaign::CampaignCourse> {
        self.campaign.as_ref()?.course(course)
    }
    pub fn select_slot(&mut self, slot: usize) -> Result<(), &'static str> {
        self.save.select(SlotKind::Regular, slot)?;
        self.slot = slot;
        self.phase = SessionPhase::WorldMap;
        Ok(())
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
        self.players = vec![Player::default(); usize::from(players)];
        self.multiplayer = if players > 1 {
            Some(Multiplayer::new(
                mode,
                players,
                self.zone_min,
                self.zone_max,
            )?)
        } else {
            None
        };
        self.course = Some(course);
        self.stage = Some(stage);
        self.phase = SessionPhase::Stage;
        self.set_environment(Environment::default());
        Ok(())
    }
    pub fn attach_yoshi(&mut self, yoshi: Yoshi) {
        self.yoshi = Some(yoshi)
    }
    pub fn attach_boss(&mut self, boss: Boss) {
        self.boss = Some(boss)
    }
    pub fn tick(&mut self, inputs: &[Input]) -> Result<SessionTick, &'static str> {
        if self.phase != SessionPhase::Stage {
            return Err("gameplay tick requires an active stage");
        }
        let previous_timer = self.hud.timer_seconds;
        self.hud.tick();
        if previous_timer > 100 && self.hud.timer_seconds == 100 {
            self.audio.emit(AudioCue::HurryUp);
        }
        let elapsed = self.tick.wrapping_sub(self.environment_start);
        let competitive = self
            .multiplayer
            .as_ref()
            .is_some_and(Multiplayer::is_competitive);
        let free_for_all = self
            .multiplayer
            .as_ref()
            .is_some_and(|m| m.mode == MultiplayerMode::FreeForAll);
        let before: [Vec3; 4] =
            std::array::from_fn(|i| self.players.get(i).map_or(Vec3::ZERO, |p| p.position));
        let mut hazard_hits = Vec::new();
        for (i, p) in self.players.iter_mut().enumerate() {
            let mut multiplayer_player =
                self.multiplayer.as_mut().and_then(|m| m.players.get_mut(i));
            if multiplayer_player
                .as_ref()
                .is_some_and(|mp| !mp.alive || mp.bubble || mp.carried_by.is_some())
            {
                continue;
            }
            let previous_coins = p.coins;
            p.tick_in_environment(
                inputs.get(i).copied().unwrap_or_default(),
                &self.grid,
                &mut self.hud,
                &mut self.audio,
                self.environment,
                elapsed,
            );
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
            if let Some(hazard) = self.environment.hazard_at(p.feet(), elapsed) {
                hazard_hits.push((i, hazard));
                if let Some(mp) = multiplayer_player {
                    mp.alive = false;
                }
            }
        }
        if !hazard_hits.is_empty()
            && self
                .multiplayer
                .as_ref()
                .is_none_or(|m| m.players.iter().all(|p| !p.alive))
        {
            self.game_over();
        }
        if free_for_all {
            self.competitive_bounces(before);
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
        if self.multiplayer.is_none() {
            if let Some(player) = self.players.first() {
                stage.set_camera_target(player.position);
            }
        }
        let report = stage.tick();
        let camera = if let Some(m) = &mut self.multiplayer {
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
                    crate::actor::ActorKind::Profile(id) => u32::from(id.0),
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
            if self
                .multiplayer
                .as_ref()
                .and_then(|mp| mp.players.get(i))
                .is_none_or(|p| p.alive)
            {
                sprites.push(marker(i as u64, player.position, Marker::Player, 2));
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
        let frame = RenderFrame {
            tick: self.tick,
            camera,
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
            effects: Vec::new(),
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
                .filter_map(|(_, p)| self.environment.spotlight(p.position))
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

    pub fn coin_at(&self, x: i32, y: i32) -> bool {
        self.grid.cell(x, y).kind == crate::tile_collision::TileKind::Coin
    }

    pub fn listener_submerged(&self) -> bool {
        self.players
            .first()
            .is_some_and(|player| self.environment.submerged(player.position))
    }

    fn competitive_bounces(&mut self, before: [Vec3; 4]) {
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
                        && previous.y >= top
                        && p.position.y < top
                        && p.position.y > target.position.y
                })
                .map(|(index, _)| index);
            if let Some(target) = target {
                if multi.head_bounce(index as u8, target as u8) {
                    self.players[index].stomp_bounce(false, &mut self.audio);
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
