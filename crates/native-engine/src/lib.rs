//! Headless fixed-tick integration of the native game subsystems.
#![forbid(unsafe_code)]

mod frame;
mod presentation;
pub mod rasterizer;
pub mod replay;
pub mod retail_bridge;
pub use frame::{EngineFrame, FrameDigests};

use game_files::{brlyt::Layout, course::StageFile};
use native_audio::{BrstmStreamPlayer, MixRate, NativeAudioMixer, PcmVoice};
use native_runtime::{
    Aabb, AudioCue, Campaign, CollisionGrid, CourseId, CourseUnlockGraph, Environment, GameSession,
    HudState, Input, MultiplayerMode, ProfileId, RenderFrame, SessionPhase, SnapshotError,
    Spotlight, StageRuntime, Vec3,
};
use native_ui::screens::{GameMode, MenuAction, Screen, ScreenFlow};
use std::{collections::BTreeMap, fmt, sync::Arc};

pub const TICK_RATE: usize = 60;
pub const SAMPLE_RATE: usize = 48_000;
pub const SAMPLES_PER_TICK: usize = SAMPLE_RATE / TICK_RATE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Menu(MenuAction),
    SelectCourse(CourseId),
}

/// Stage authored by the caller. Goal and collectible regions test the
/// center of each active player after movement.
pub struct CourseSpec {
    pub stage: StageFile,
    pub profiles: BTreeMap<u16, ProfileId>,
    pub grid: CollisionGrid,
    pub spawn: Vec3,
    pub time_limit: u32,
    pub environment: Environment,
    pub normal_goal: Aabb,
    pub secret_goal: Option<Aabb>,
    pub star_coins: [Option<Aabb>; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineError {
    UnknownCourse(CourseId),
    LockedCourse(CourseId),
    SelectCourseOnMap,
    MissingSelection,
    UnsupportedSaveAction,
    Stage(&'static str),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCourse(id) => write!(f, "unregistered course {id:?}"),
            Self::LockedCourse(id) => write!(f, "locked course {id:?}"),
            Self::SelectCourseOnMap => f.write_str("select courses on the world map"),
            Self::MissingSelection => f.write_str("select a course before entering"),
            Self::UnsupportedSaveAction => {
                f.write_str("copy and erase are unavailable in this controller")
            }
            Self::Stage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for EngineError {}

struct RegisteredCourse {
    spec: CourseSpec,
    tiles: Vec<native_runtime::Quad>,
}

#[derive(Clone)]
struct EngineState {
    screen: ScreenFlow,
    mixer: NativeAudioMixer,
    cues: Vec<(AudioCue, PcmVoice)>,
    layouts: Vec<(Screen, Arc<Layout>)>,
    courses: BTreeMap<CourseId, Arc<RegisteredCourse>>,
    selected: Option<CourseId>,
    active: Option<Arc<RegisteredCourse>>,
    star_mask: u8,
    tick: u64,
    world: Option<RenderFrame>,
    lights: Vec<Spotlight>,
}

/// Owned in-process checkpoint. The runtime payload uses its versioned binary
/// format. The controller, UI and mixer are captured with their exact cursors.
#[derive(Clone)]
pub struct EngineSnapshot {
    runtime: Vec<u8>,
    state: EngineState,
}

pub struct NativeEngine {
    session: GameSession,
    state: EngineState,
}

impl NativeEngine {
    pub fn boot(
        save: &[u8],
        graph: CourseUnlockGraph,
        campaign: Option<Campaign>,
    ) -> Result<Self, game_files::Error> {
        let mut session = GameSession::new(save, graph, CollisionGrid::default())?;
        if let Some(campaign) = campaign {
            session = session.with_campaign(campaign);
        }
        Ok(Self {
            session,
            state: EngineState {
                screen: ScreenFlow::default(),
                mixer: NativeAudioMixer::new(MixRate::Hz48000, 32),
                cues: Vec::new(),
                layouts: Vec::new(),
                courses: BTreeMap::new(),
                selected: None,
                active: None,
                star_mask: 0,
                tick: 0,
                world: None,
                lights: Vec::new(),
            },
        })
    }

    pub fn session(&self) -> &GameSession {
        &self.session
    }

    pub fn screen(&self) -> &ScreenFlow {
        &self.state.screen
    }

    pub fn selected_course(&self) -> Option<CourseId> {
        self.state.selected
    }

    pub fn save_bytes(&self) -> Vec<u8> {
        self.session.save_bytes()
    }

    pub fn register_course(&mut self, id: CourseId, course: CourseSpec) -> Result<(), EngineError> {
        self.register_course_with_layer(id, course, 1)
    }

    fn register_course_with_layer(
        &mut self,
        id: CourseId,
        course: CourseSpec,
        collision_layer: usize,
    ) -> Result<(), EngineError> {
        if CourseId::new(id.world, id.course).is_none() {
            return Err(EngineError::UnknownCourse(id));
        }
        if let Some(metadata) = self.session.campaign_course(id) {
            let undeclared_coin = course
                .star_coins
                .iter()
                .enumerate()
                .any(|(i, zone)| zone.is_some() && metadata.star_coins & (1 << i) == 0);
            if undeclared_coin || (course.secret_goal.is_some() && !metadata.secret_exit) {
                return Err(EngineError::Stage(
                    "course geometry disagrees with campaign metadata",
                ));
            }
        }
        let tiles = retail_bridge::geometry(&course, collision_layer);
        self.state.courses.insert(
            id,
            Arc::new(RegisteredCourse {
                spec: course,
                tiles,
            }),
        );
        if self.state.selected.is_none() {
            self.state.selected = Some(id);
        }
        Ok(())
    }

    pub fn attach_companion(
        &mut self,
        companion: native_runtime::Yoshi,
    ) -> Result<(), EngineError> {
        if self.state.active.is_none() {
            return Err(EngineError::Stage("companion requires an active course"));
        }
        self.session.attach_yoshi(companion);
        Ok(())
    }

    pub fn attach_boss(&mut self, boss: native_runtime::Boss) -> Result<(), EngineError> {
        if self.state.active.is_none() {
            return Err(EngineError::Stage("boss requires an active course"));
        }
        self.session.attach_boss(boss);
        Ok(())
    }

    pub fn set_layout(&mut self, screen: Screen, layout: Layout) {
        self.state.layouts.retain(|(key, _)| *key != screen);
        self.state.layouts.push((screen, Arc::new(layout)));
    }

    /// Supply an unplayed effect voice for a runtime cue.
    pub fn set_sound(&mut self, cue: AudioCue, sound: PcmVoice) {
        self.state.cues.retain(|(key, _)| *key != cue);
        self.state.cues.push((cue, sound));
    }

    pub fn set_bgm(&mut self, stream: Option<BrstmStreamPlayer>, crossfade_samples: u32) {
        self.state.mixer.set_bgm(stream, crossfade_samples);
    }

    pub fn bgm_position(&self) -> Option<usize> {
        self.state.mixer.bgm_position()
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            runtime: self.session.snapshot(),
            state: self.state.clone(),
        }
    }

    pub fn from_snapshot(snapshot: &EngineSnapshot) -> Result<Self, SnapshotError> {
        Ok(Self {
            session: GameSession::from_snapshot(&snapshot.runtime)?,
            state: snapshot.state.clone(),
        })
    }

    pub fn load_snapshot(&mut self, snapshot: &EngineSnapshot) -> Result<(), SnapshotError> {
        *self = Self::from_snapshot(snapshot)?;
        Ok(())
    }

    /// Advance one 60 Hz frame. A paused frame keeps its previous world
    /// output and emits silence without advancing the game or audio cursors.
    pub fn tick(
        &mut self,
        command: Option<Command>,
        inputs: &[Input],
    ) -> Result<EngineFrame, EngineError> {
        let mut committed_save = match command {
            Some(Command::Menu(action)) => self.menu(action)?,
            Some(Command::SelectCourse(course)) => {
                if self.state.screen.screen != Screen::WorldMap {
                    return Err(EngineError::SelectCourseOnMap);
                }
                if !self.state.courses.contains_key(&course) {
                    return Err(EngineError::UnknownCourse(course));
                }
                self.state.selected = Some(course);
                None
            }
            None => None,
        };
        if self.state.screen.screen == Screen::Stage {
            committed_save = self.gameplay(inputs)?;
        }
        self.state.tick = self.state.tick.wrapping_add(1);
        let cues: Vec<_> = self.session.audio.drain().collect();
        for (_, cue) in &cues {
            if let Some((_, voice)) = self.state.cues.iter().find(|(key, _)| key == cue) {
                let mut voice = voice.clone();
                voice.set_pitch_q16(1 << 16, self.state.mixer.rate());
                self.state.mixer.play(voice);
            }
        }
        self.state.mixer.set_paused(matches!(
            self.state.screen.screen,
            Screen::PauseMenu | Screen::Options
        ));
        let mut pcm = [[0, 0]; SAMPLES_PER_TICK];
        self.state.mixer.mix(&mut pcm);
        Ok(EngineFrame {
            tick: self.state.tick,
            screen: self.state.screen.screen,
            world: self.state.world.clone(),
            spotlights: self.state.lights.clone(),
            ui: presentation::render(&self.state, &self.session),
            pcm,
            cues,
            committed_save,
        })
    }

    fn menu(&mut self, action: MenuAction) -> Result<Option<Vec<u8>>, EngineError> {
        let from = self.state.screen.screen;
        match (from, action) {
            (Screen::WorldMap, MenuAction::Confirm) => {
                self.enter_course()?;
                return Ok(None);
            }
            (Screen::WorldMap, MenuAction::Next | MenuAction::Previous) => {
                self.cycle_course(action == MenuAction::Next);
                return Ok(None);
            }
            (Screen::WorldMap, MenuAction::Pause) => return Ok(None),
            (Screen::Stage, action) if action != MenuAction::Pause => return Ok(None),
            (Screen::SaveSelect, MenuAction::Copy | MenuAction::Erase) => {
                return Err(EngineError::UnsupportedSaveAction)
            }
            (Screen::GameOver, MenuAction::Confirm) => {
                self.leave_stage(Screen::WorldMap);
                return Ok(None);
            }
            _ => {}
        }

        self.state.screen.handle(action);
        let to = self.state.screen.screen;
        if to != from {
            match to {
                Screen::Title | Screen::SaveSelect => self.leave_stage(to),
                Screen::WorldMap => {
                    if matches!(from, Screen::ModeSelect | Screen::SaveSelect) {
                        self.session
                            .select_slot(usize::from(self.state.screen.save_slot))
                            .map_err(EngineError::Stage)?;
                    }
                    self.leave_stage(to);
                }
                _ => {}
            }
        }
        if action == MenuAction::QuickSave && matches!(from, Screen::WorldMap | Screen::SaveSelect)
        {
            self.session.quick_save().map_err(EngineError::Stage)?;
            return Ok(Some(self.save_bytes()));
        }
        Ok(None)
    }

    fn leave_stage(&mut self, to: Screen) {
        match to {
            Screen::Title => self.session.show_title(),
            Screen::SaveSelect => self.session.show_save_select(),
            Screen::WorldMap => self.session.leave_for_world_map(),
            _ => return,
        }
        self.state.screen.enter(to);
        self.state.active = None;
        self.state.world = None;
        self.state.lights.clear();
    }

    fn cycle_course(&mut self, next: bool) {
        let courses: Vec<_> = self.state.courses.keys().copied().collect();
        let Some(selected) = self.state.selected else {
            return;
        };
        let Some(index) = courses.iter().position(|id| *id == selected) else {
            return;
        };
        let count = courses.len();
        self.state.selected = Some(courses[(index + if next { 1 } else { count - 1 }) % count]);
    }

    fn enter_course(&mut self) -> Result<(), EngineError> {
        let id = self.state.selected.ok_or(EngineError::MissingSelection)?;
        let course = self
            .state
            .courses
            .get(&id)
            .cloned()
            .ok_or(EngineError::UnknownCourse(id))?;
        if !self.session.can_enter(id).map_err(EngineError::Stage)? {
            return Err(EngineError::LockedCourse(id));
        }
        let spec = &course.spec;
        let mode = match self.state.screen.mode {
            GameMode::Story => MultiplayerMode::StoryCoop,
            GameMode::CoinBattle => MultiplayerMode::CoinBattle,
            GameMode::FreeForAll => MultiplayerMode::FreeForAll,
        };
        let stage = StageRuntime::boot(spec.stage.clone(), spec.profiles.clone())
            .map_err(EngineError::Stage)?;
        self.session
            .enter_stage(id, stage, self.state.screen.player_count, mode)
            .map_err(EngineError::Stage)?;
        self.session.set_collision_grid(spec.grid.clone());
        self.session.set_environment(spec.environment);
        self.session.hud = HudState {
            timer_seconds: spec.time_limit,
            lives: self.session.save_slot().lives[0],
            coins: u16::from(self.session.save_slot().coins[0]),
            ..HudState::default()
        };
        for player in &mut self.session.players {
            player.position = spec.spawn;
        }
        self.state.star_mask = 0;
        self.state.active = Some(course);
        self.state.screen.enter(Screen::Stage);
        Ok(())
    }

    fn gameplay(&mut self, inputs: &[Input]) -> Result<Option<Vec<u8>>, EngineError> {
        let mut step = self.session.tick(inputs).map_err(EngineError::Stage)?;
        self.state.lights = step.spotlights;
        let course = self
            .state
            .active
            .as_ref()
            .ok_or(EngineError::Stage("active course data missing"))?;
        let viewport = &step.frame.viewport;
        let camera = step.frame.camera;
        let left = camera.x - viewport.width * 0.5 - viewport.x;
        let top = camera.y + viewport.height * 0.5 + viewport.y;
        step.frame.tiles = course
            .tiles
            .iter()
            .filter(|tile| {
                tile.position.x < left + viewport.width
                    && tile.position.x + tile.size.x > left
                    && tile.position.y < top
                    && tile.position.y + tile.size.y > top - viewport.height
            })
            .cloned()
            .collect();
        let spec = &course.spec;
        if step.phase == SessionPhase::GameOver || self.session.hud.timer_seconds == 0 {
            self.session.game_over();
            self.state.screen.enter(Screen::GameOver);
        } else {
            let active_players = |index: usize| {
                self.session
                    .multiplayer
                    .as_ref()
                    .and_then(|mp| mp.players.get(index))
                    .is_none_or(|p| p.alive && !p.bubble && p.carried_by.is_none())
            };
            for (index, player) in self.session.players.iter_mut().enumerate() {
                if !active_players(index) {
                    continue;
                }
                for (bit, coin) in spec.star_coins.iter().enumerate() {
                    if self.state.star_mask & (1 << bit) == 0
                        && coin.is_some_and(|zone| contains(zone, player.position))
                    {
                        self.state.star_mask |= 1 << bit;
                        player.collect_star_coin(&mut self.session.hud, &mut self.session.audio);
                    }
                }
            }
            // The secret destination takes precedence when both triggers are reached.
            let reached = |zone| {
                self.session
                    .players
                    .iter()
                    .enumerate()
                    .any(|(i, p)| active_players(i) && contains(zone, p.position))
            };
            let secret = spec.secret_goal.is_some_and(reached);
            if secret || reached(spec.normal_goal) {
                self.session
                    .clear_course(secret, self.state.star_mask, self.session.hud.score)
                    .map_err(EngineError::Stage)?;
                step.frame.effects.push(native_runtime::EffectCue::Goal);
                self.state.screen.enter(Screen::CourseClear);
            }
        }
        self.state.world = Some(step.frame);
        Ok(matches!(
            self.state.screen.screen,
            Screen::CourseClear | Screen::GameOver
        )
        .then(|| self.save_bytes()))
    }
}

fn contains(region: Aabb, point: Vec3) -> bool {
    (region.min.x..=region.max.x).contains(&point.x)
        && (region.min.y..=region.max.y).contains(&point.y)
        && (region.min.z..=region.max.z).contains(&point.z)
}
