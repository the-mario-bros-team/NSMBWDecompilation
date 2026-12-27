//! Headless fixed-tick integration of the native game subsystems.
#![forbid(unsafe_code)]

mod arena;
mod frame;
mod ghost;
mod presentation;
pub use arena::{ArenaSpec, BridgeSpan};
pub mod rasterizer;
pub mod replay;
pub mod retail_bridge;
pub mod rollback;
pub use frame::{AudioStems, EngineFrame, FrameDigests};

use game_files::{brlyt::Layout, course::StageFile};
use native_audio::{
    AudioBus, BrstmStreamPlayer, MixRate, MusicState, NativeAudioMixer, PcmVoice, RoomReverb,
    SpatialSource,
};
use native_runtime::{
    authored_actors::ActorRules,
    course_events::CourseEvents,
    course_play::CourseFeatures,
    encounter::{ArenaEncounter, ArenaPhase},
    inventory::{StockItem, StockUse},
    stage::{validate_area_links, AreaLink},
    stage_dynamics::StageDynamics,
    Aabb, AudioCue, Campaign, CollisionGrid, CourseId, CourseRole, CourseUnlockGraph, EffectCue,
    Environment, GameSession, HudState, Input, Multiplayer, MultiplayerMode, ProfileId,
    RenderFrame, SessionPhase, SnapshotError, Spotlight, StageRuntime, Vec3,
};
use native_ui::localized::{Language, LocalizedBmg};
use native_ui::screens::{Character, GameMode, MenuAction, Screen, ScreenFlow};
use std::{collections::BTreeMap, fmt, sync::Arc};

pub const TICK_RATE: usize = 60;
pub const SAMPLE_RATE: usize = 48_000;
pub const SAMPLES_PER_TICK: usize = SAMPLE_RATE / TICK_RATE;
const AVATAR_RESOURCE: u32 = 0x2_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Menu(MenuAction),
    SelectCourse(CourseId),
    CopySaveTo(u8),
    UseStock { player: u8, item: StockItem },
    StartAssist,
    StopAssist,
    TakeOverDemo,
    PlayHint(u8),
}

/// Optional rules for an authored run. Ironman shares one life per attempt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChallengeRules {
    pub low_gravity: bool,
    pub countdown: bool,
    pub ironman: bool,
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
    unmapped_markers: BTreeMap<u8, Vec<native_runtime::Sprite>>,
}

#[derive(Clone)]
struct CueVoice {
    cue: AudioCue,
    voice: PcmVoice,
    range: Option<u32>,
}

#[derive(Clone)]
struct EngineState {
    screen: ScreenFlow,
    mixer: NativeAudioMixer,
    cues: Vec<CueVoice>,
    layouts: Vec<(Screen, Arc<Layout>)>,
    courses: BTreeMap<CourseId, Arc<RegisteredCourse>>,
    selected: Option<CourseId>,
    active: Option<Arc<RegisteredCourse>>,
    star_mask: u8,
    tick: u64,
    world: Option<RenderFrame>,
    lights: Vec<Spotlight>,
    effects: Vec<(EffectCue, u64)>,
    catalog: Option<Arc<LocalizedBmg>>,
    language: Language,
    course_banners: BTreeMap<CourseId, (u32, u32)>,
    priority_music: bool,
    match_result: Option<native_runtime::multiplayer::MatchResult>,
    arenas: BTreeMap<CourseId, ArenaSpec>,
    course_features: BTreeMap<CourseId, CourseFeatures>,
    course_events: BTreeMap<CourseId, CourseEvents>,
    stage_dynamics: BTreeMap<CourseId, StageDynamics>,
    zone_modifiers: BTreeMap<CourseId, BTreeMap<u8, native_runtime::water_ice::ZoneModifiers>>,
    area_links: BTreeMap<CourseId, Vec<AreaLink>>,
    actor_rules: BTreeMap<CourseId, ActorRules>,
    arena: Option<arena::ActiveArena>,
    gift_houses: BTreeMap<CourseId, StockItem>,
    last_gift: Option<StockItem>,
    armed_stars: [u8; 3],
    star_music_frames: u16,
    opened_star_road: u8,
    map_routes: Vec<native_runtime::world::UnlockEdge>,
    room_audio: BTreeMap<(CourseId, u8), RoomReverb>,
    acoustic_zones: BTreeMap<(CourseId, u8), native_audio::ZoneAcoustics>,
    demo: Option<(Arc<native_runtime::party_replay::PartyReplay>, u32)>,
    speedrun: Option<native_runtime::speedrun::RaceClock>,
    split_arrivals: [Option<u64>; 4],
    ghost: Option<Arc<ghost::Ghost>>,
    hint_movies: BTreeMap<u8, Arc<native_runtime::party_replay::PartyReplay>>,
    captions: Option<native_ui::accessibility::CaptionQueue>,
    challenges: ChallengeRules,
    rush_round: Option<u8>,
    stems_enabled: bool,
    clear_fanfares: [Option<BrstmStreamPlayer>; 2],
    debug_overlay: Option<native_ui::debug_overlay::DebugOverlay>,
    menu_motion: bool,
    menu_age: u8,
}

impl EngineState {
    fn course_order(&self, session: &GameSession) -> Vec<CourseId> {
        let mut courses: Vec<_> = self
            .courses
            .keys()
            .chain(self.gift_houses.keys())
            .copied()
            .chain(session.campaign_cannons())
            .collect();
        courses.sort_unstable();
        courses
    }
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
                cues: vec![CueVoice {
                    cue: AudioCue::BattleCountdown,
                    voice: PcmVoice::new(
                        (0..1600)
                            .map(|i| if i % 60 < 30 { 1600 - i } else { i - 1600 })
                            .collect(),
                        SAMPLE_RATE as u32,
                        false,
                        15,
                        64,
                    ),
                    range: None,
                }],
                layouts: Vec::new(),
                courses: BTreeMap::new(),
                selected: None,
                active: None,
                star_mask: 0,
                tick: 0,
                world: None,
                lights: Vec::new(),
                effects: Vec::new(),
                catalog: None,
                language: Language::En,
                course_banners: BTreeMap::new(),
                priority_music: false,
                match_result: None,
                arenas: BTreeMap::new(),
                course_features: BTreeMap::new(),
                course_events: BTreeMap::new(),
                stage_dynamics: BTreeMap::new(),
                zone_modifiers: BTreeMap::new(),
                area_links: BTreeMap::new(),
                actor_rules: BTreeMap::new(),
                arena: None,
                gift_houses: BTreeMap::new(),
                last_gift: None,
                armed_stars: [0; 3],
                star_music_frames: 0,
                opened_star_road: 0,
                map_routes: Vec::new(),
                room_audio: BTreeMap::new(),
                acoustic_zones: BTreeMap::new(),
                demo: None,
                speedrun: None,
                split_arrivals: [None; 4],
                ghost: None,
                hint_movies: BTreeMap::new(),
                captions: None,
                challenges: ChallengeRules::default(),
                rush_round: None,
                stems_enabled: false,
                clear_fanfares: [None, None],
                debug_overlay: None,
                menu_motion: false,
                menu_age: 6,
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

    pub fn save_archive_bytes(&self) -> Vec<u8> {
        self.session.save_archive_bytes()
    }

    pub fn save_bytes(&self) -> Vec<u8> {
        self.session.save_bytes()
    }

    /// Set boot selections before opening the title menu.
    pub fn configure_start(&mut self, slot: Option<u8>, players: u8) -> Result<(), EngineError> {
        if self.state.screen.screen != Screen::Title
            || slot.is_some_and(|slot| slot >= 3)
            || !(1..=4).contains(&players)
        {
            return Err(EngineError::Stage(
                "boot selection needs the title screen, a valid slot and 1..=4 players",
            ));
        }
        if let Some(slot) = slot {
            self.state.screen.save_slot = slot;
        }
        self.state.screen.player_count = players;
        Ok(())
    }

    pub fn register_gift_house(
        &mut self,
        id: CourseId,
        item: StockItem,
    ) -> Result<(), EngineError> {
        if CourseId::new(id.world, id.course).is_none()
            || self.state.courses.contains_key(&id)
            || self.is_cannon(id)
        {
            return Err(EngineError::Stage(
                "gift house needs its own authored map node",
            ));
        }
        self.state.gift_houses.insert(id, item);
        if self.state.selected.is_none() {
            self.state.selected = Some(id);
        }
        Ok(())
    }

    pub fn register_course_features(
        &mut self,
        id: CourseId,
        features: CourseFeatures,
    ) -> Result<(), EngineError> {
        if !self.state.courses.contains_key(&id) {
            return Err(EngineError::UnknownCourse(id));
        }
        features.validate().map_err(EngineError::Stage)?;
        self.state.course_features.insert(id, features);
        Ok(())
    }

    /// Register stage-local event channels, locations and conduit routes.
    /// Boots with explicit bindings from parsed map sections to save courses.
    pub fn boot_from_worldmap(
        save: &[u8],
        sections: &[game_files::worldmap::Section],
        courses: &BTreeMap<(String, game_files::worldmap::Node), CourseId>,
        secrets: &std::collections::BTreeSet<(
            String,
            game_files::worldmap::Node,
            game_files::worldmap::Node,
        )>,
        campaign: Option<Campaign>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let graph = CourseUnlockGraph::checked_from_worldmap(sections, courses, secrets)?;
        let routes = graph.edges().to_vec();
        let mut engine = Self::boot(save, graph, campaign)?;
        engine.state.map_routes = routes;
        Ok(engine)
    }

    pub fn register_stage_dynamics(
        &mut self,
        id: CourseId,
        dynamics: StageDynamics,
    ) -> Result<(), EngineError> {
        if !self.state.courses.contains_key(&id) {
            return Err(EngineError::UnknownCourse(id));
        }
        dynamics.validate().map_err(EngineError::Stage)?;
        self.state.stage_dynamics.insert(id, dynamics);
        Ok(())
    }

    pub fn register_zone_modifiers(
        &mut self,
        course: CourseId,
        zones: BTreeMap<u8, native_runtime::water_ice::ZoneModifiers>,
    ) -> Result<(), EngineError> {
        let registered = self
            .state
            .courses
            .get(&course)
            .ok_or(EngineError::UnknownCourse(course))?;
        if zones.iter().any(|(&id, modifiers)| {
            !modifiers.valid()
                || !registered
                    .spec
                    .stage
                    .course
                    .areas
                    .iter()
                    .any(|zone| zone.id == id)
        }) {
            return Err(EngineError::Stage("invalid zone modifier"));
        }
        self.state.zone_modifiers.insert(course, zones);
        Ok(())
    }

    pub fn register_course_events(
        &mut self,
        id: CourseId,
        events: CourseEvents,
    ) -> Result<(), EngineError> {
        if !self.state.courses.contains_key(&id) {
            return Err(EngineError::UnknownCourse(id));
        }
        events.validate().map_err(EngineError::Stage)?;
        self.state.course_events.insert(id, events);
        Ok(())
    }

    /// Connect entrances in one caller-authored stage file.
    pub fn register_area_links(
        &mut self,
        id: CourseId,
        links: Vec<AreaLink>,
    ) -> Result<(), EngineError> {
        let course = self
            .state
            .courses
            .get(&id)
            .ok_or(EngineError::UnknownCourse(id))?;
        validate_area_links(&course.spec.stage, &links).map_err(EngineError::Stage)?;
        self.state.area_links.insert(id, links);
        Ok(())
    }

    /// Bind caller-authored behavior to the profiles of a registered course.
    pub fn register_actor_rules(
        &mut self,
        id: CourseId,
        rules: ActorRules,
    ) -> Result<(), EngineError> {
        if !self.state.courses.contains_key(&id) {
            return Err(EngineError::UnknownCourse(id));
        }
        self.session
            .validate_actor_rules(id, &rules)
            .map_err(EngineError::Stage)?;
        self.state.actor_rules.insert(id, rules);
        Ok(())
    }

    pub fn register_arena(&mut self, id: CourseId, spec: ArenaSpec) -> Result<(), EngineError> {
        let course = self
            .state
            .courses
            .get(&id)
            .ok_or(EngineError::UnknownCourse(id))?;
        if ArenaEncounter::for_world(id.world, spec.kind).is_none()
            || !arena_fits(&spec, &course.spec.grid)
        {
            return Err(EngineError::Stage("invalid authored arena"));
        }
        self.state.arenas.insert(id, spec);
        Ok(())
    }

    pub fn encounter(&self) -> Option<ArenaEncounter> {
        self.state.arena.as_ref().map(|arena| arena.encounter)
    }

    pub fn opened_star_road(&self) -> u8 {
        self.state.opened_star_road
    }

    fn is_cannon(&self, id: CourseId) -> bool {
        self.session
            .campaign_course(id)
            .is_some_and(|course| course.role == CourseRole::Cannon)
    }

    pub fn register_course(&mut self, id: CourseId, course: CourseSpec) -> Result<(), EngineError> {
        self.register_course_with_layer(id, course, 1, false)
    }

    fn register_course_with_layer(
        &mut self,
        id: CourseId,
        course: CourseSpec,
        collision_layer: usize,
        show_unmapped_markers: bool,
    ) -> Result<(), EngineError> {
        if CourseId::new(id.world, id.course).is_none() {
            return Err(EngineError::UnknownCourse(id));
        }
        if self.is_cannon(id) {
            return Err(EngineError::Stage("cannons are map nodes"));
        }
        if self.state.gift_houses.contains_key(&id) {
            return Err(EngineError::Stage("course overlaps an authored gift house"));
        }
        if self
            .state
            .arenas
            .get(&id)
            .is_some_and(|arena| !arena_fits(arena, &course.grid))
        {
            return Err(EngineError::Stage(
                "replacement course does not contain the arena",
            ));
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
        let unmapped_markers = if show_unmapped_markers {
            retail_bridge::unmapped_markers(&course)
        } else {
            BTreeMap::new()
        };
        self.state.courses.insert(
            id,
            Arc::new(RegisteredCourse {
                spec: course,
                tiles,
                unmapped_markers,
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

    pub fn set_localization(&mut self, catalog: LocalizedBmg, language: Language) {
        self.state.catalog = Some(Arc::new(catalog));
        self.state.language = language;
    }

    pub fn set_language(&mut self, language: Language) {
        self.state.language = language;
    }

    pub fn set_course_banner(&mut self, course: CourseId, key: (u32, u32)) {
        self.state.course_banners.insert(course, key);
    }

    pub fn set_music_stems(
        &mut self,
        percussion: Option<BrstmStreamPlayer>,
        priority: Option<BrstmStreamPlayer>,
    ) {
        self.state.mixer.set_music_stems(percussion, priority);
    }

    pub fn set_invincibility_music(&mut self, enabled: bool) {
        self.state.priority_music = enabled;
    }

    pub fn register_acoustic_zone(
        &mut self,
        course: CourseId,
        area: u8,
        profile: native_audio::ZoneAcoustics,
    ) -> Result<(), EngineError> {
        self.register_room_audio(course, area, profile.room)?;
        self.state.acoustic_zones.insert((course, area), profile);
        Ok(())
    }

    pub fn register_room_audio(
        &mut self,
        course: CourseId,
        area: u8,
        room: RoomReverb,
    ) -> Result<(), EngineError> {
        let registered = self
            .state
            .courses
            .get(&course)
            .ok_or(EngineError::UnknownCourse(course))?;
        if !registered
            .spec
            .stage
            .course
            .areas
            .iter()
            .any(|zone| zone.id == area)
        {
            return Err(EngineError::Stage("room audio requires a registered area"));
        }
        self.state.room_audio.insert((course, area), room);
        Ok(())
    }

    pub fn set_audio_bus_muted(&mut self, bus: AudioBus, muted: bool) {
        self.state.mixer.set_bus_muted(bus, muted);
    }

    pub fn ramp_audio_bus_q15(&mut self, bus: AudioBus, target: u16, frames: u32) {
        self.state.mixer.ramp_bus_q15(bus, target, frames);
    }

    pub fn music_state(&self) -> MusicState {
        self.state.mixer.music_state()
    }

    pub fn match_result(&self) -> Option<&native_runtime::multiplayer::MatchResult> {
        self.state.match_result.as_ref()
    }

    pub fn bubble_player(&mut self, player: u8) -> bool {
        self.state.screen.screen == Screen::Stage && self.session.bubble_player(player)
    }

    pub fn rescue_player(&mut self, player: u8, helper: u8) -> bool {
        self.state.screen.screen == Screen::Stage
            && player != helper
            && self
                .session
                .multiplayer
                .as_mut()
                .is_some_and(|m| m.pop_bubble(player, helper))
    }

    pub fn set_layout(&mut self, screen: Screen, layout: Layout) {
        self.state.layouts.retain(|(key, _)| *key != screen);
        self.state.layouts.push((screen, Arc::new(layout)));
    }

    /// Supply an unplayed effect voice for a runtime cue.
    pub fn set_sound(&mut self, cue: AudioCue, sound: PcmVoice) {
        self.install_sound(cue, sound, None);
    }

    /// Position this cue at the lead player's X coordinate during gameplay.
    /// The current stage camera is the listener.
    pub fn set_spatial_sound(&mut self, cue: AudioCue, sound: PcmVoice, range: u32) {
        self.install_sound(cue, sound, Some(range));
    }

    fn install_sound(&mut self, cue: AudioCue, voice: PcmVoice, range: Option<u32>) {
        self.state.cues.retain(|entry| entry.cue != cue);
        self.state.cues.push(CueVoice { cue, voice, range });
    }

    pub fn set_pause_duck_q15(&mut self, gain: Option<u16>) {
        self.state.mixer.set_pause_duck_q15(gain);
    }

    pub fn set_bgm_loop_crossfade_ms(&mut self, milliseconds: u16) {
        self.state.mixer.set_loop_crossfade_ms(milliseconds);
    }

    pub fn set_audio_stem_capture(&mut self, enabled: bool) {
        self.state.stems_enabled = enabled;
    }

    pub fn set_clear_fanfares(
        &mut self,
        normal: Option<BrstmStreamPlayer>,
        castle: Option<BrstmStreamPlayer>,
    ) {
        self.state.clear_fanfares = [normal, castle];
    }

    pub fn set_debug_overlay(&mut self, overlay: Option<native_ui::debug_overlay::DebugOverlay>) {
        self.state.debug_overlay = overlay;
    }

    pub fn set_menu_motion(&mut self, enabled: bool) {
        self.state.menu_motion = enabled;
    }

    pub fn set_bgm(&mut self, stream: Option<BrstmStreamPlayer>, crossfade_samples: u32) {
        self.state.mixer.set_bgm(stream, crossfade_samples);
    }

    pub fn bgm_position(&self) -> Option<usize> {
        self.state.mixer.bgm_position()
    }

    /// Use an authored input recording for the current stage. Pause freezes
    /// the cursor. Taking over preserves the entire game and audio state.
    pub fn start_demo(
        &mut self,
        replay: native_runtime::party_replay::PartyReplay,
    ) -> Result<(), EngineError> {
        if self.state.screen.screen != Screen::Stage {
            return Err(EngineError::Stage("demo requires active play"));
        }
        if replay.ticks() == 0 || usize::from(replay.players()) != self.session.players.len() {
            return Err(EngineError::Stage("demo input must match the active party"));
        }
        self.session.stop_assist();
        self.state.demo = Some((Arc::new(replay), 0));
        Ok(())
    }

    pub fn enable_speedrun(&mut self) {
        let clock = self.state.speedrun.get_or_insert_with(Default::default);
        if clock.current().is_none() && self.state.screen.screen == Screen::Stage {
            if let Some(course) = self.state.selected {
                clock.start(course);
            }
        }
    }

    pub fn speedrun(&self) -> Option<&native_runtime::speedrun::RaceClock> {
        self.state.speedrun.as_ref()
    }

    /// Carry run timing and display preferences across a deliberate save reload.
    /// An attempt and its ghost belong to the old stage.
    pub fn continue_run_after_reload(&mut self, previous: &Self) {
        self.state.speedrun = previous.state.speedrun.clone();
        if let Some(clock) = &mut self.state.speedrun {
            clock.leave();
        }
        self.state.screen.settings = previous.state.screen.settings;
        self.state
            .hint_movies
            .clone_from(&previous.state.hint_movies);
        self.apply_settings(native_ui::settings::Settings::default());
        self.state.challenges = previous.state.challenges;
        self.set_sound_captions(previous.state.captions.is_some());
    }

    pub fn set_challenges(&mut self, rules: ChallengeRules) {
        if rules == self.state.challenges {
            return;
        }
        let previous = self.state.challenges;
        self.state.challenges = rules;
        if self.state.screen.screen == Screen::Stage {
            if previous.low_gravity != rules.low_gravity {
                if let Some(course) = &self.state.active {
                    let mut environment = course.spec.environment;
                    if rules.low_gravity {
                        environment.gravity_scale *= 0.55;
                    }
                    self.session.set_environment(environment);
                }
            }
            self.apply_challenges();
        }
    }

    fn apply_challenges(&mut self) {
        if self.state.challenges.countdown {
            self.session.hud.timer_seconds = self.session.hud.timer_seconds.min(45);
        }
        if self.state.challenges.ironman || self.session.ironman_enabled() {
            self.session
                .configure_ironman(self.state.challenges.ironman);
        }
    }

    pub fn set_boss_rush_round(&mut self, round: u8) -> Result<(), EngineError> {
        if !(1..=9).contains(&round) {
            return Err(EngineError::Stage("invalid boss rush round"));
        }
        self.state.rush_round = Some(round);
        Ok(())
    }

    pub fn set_hud_palette(&mut self, palette: native_ui::accessibility::HudPalette) {
        self.state.screen.settings.palette = palette;
    }

    pub fn set_sound_captions(&mut self, enabled: bool) {
        self.state.screen.settings.captions = enabled;
        if enabled {
            self.state.captions.get_or_insert_with(Default::default);
        } else {
            self.state.captions = None;
        }
    }

    pub fn settings_bytes(&self) -> [u8; 17] {
        self.state.screen.settings.to_bytes()
    }

    pub fn load_settings(&mut self, bytes: &[u8]) -> Result<(), EngineError> {
        let settings =
            native_ui::settings::Settings::from_bytes(bytes).map_err(EngineError::Stage)?;
        let old = self.state.screen.settings;
        self.state.screen.settings = settings;
        self.apply_settings(old);
        Ok(())
    }

    fn apply_settings(&mut self, old: native_ui::settings::Settings) {
        let settings = self.state.screen.settings;
        let gain = |step: u8| (u32::from(step) * 32768 / 10) as u16;
        if old.music != settings.music {
            self.state
                .mixer
                .ramp_bus_q15(AudioBus::Music, gain(settings.music), 0);
        }
        if old.effects != settings.effects {
            self.state
                .mixer
                .ramp_bus_q15(AudioBus::Effects, gain(settings.effects), 0);
        }
        if old.captions != settings.captions {
            self.set_sound_captions(settings.captions);
        }
    }

    pub fn register_hint_movie(
        &mut self,
        hint: u8,
        tape: native_runtime::party_replay::PartyReplay,
    ) -> Result<(), EngineError> {
        if usize::from(hint) >= native_ui::settings::HINTS.len() || tape.ticks() == 0 {
            return Err(EngineError::Stage("invalid hint movie"));
        }
        self.state.hint_movies.insert(hint, Arc::new(tape));
        Ok(())
    }

    pub fn set_ghost_replay(
        &mut self,
        tape: &native_runtime::party_replay::PartyReplay,
    ) -> Result<(), EngineError> {
        let reference = ghost::Ghost::replay(self, tape)?;
        self.enable_speedrun();
        self.state.ghost = Some(Arc::new(reference));
        Ok(())
    }

    pub fn demo_tick(&self) -> Option<u32> {
        self.state.demo.as_ref().map(|(_, tick)| *tick)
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

    /// Advance one 60 Hz frame. Pause keeps the previous world frame and
    /// stage audio cursors. An optional music preview has its own cursor.
    pub fn tick(
        &mut self,
        command: Option<Command>,
        inputs: &[Input],
    ) -> Result<EngineFrame, EngineError> {
        let previous_screen = self.state.screen.screen;
        let mut committed_save = match command {
            Some(Command::Menu(action)) => self.menu(action)?,
            Some(Command::SelectCourse(course)) => {
                if !self.state.screen.screen.is_map() {
                    return Err(EngineError::SelectCourseOnMap);
                }
                if !self.state.courses.contains_key(&course)
                    && !self.state.gift_houses.contains_key(&course)
                    && !self.is_cannon(course)
                {
                    return Err(EngineError::UnknownCourse(course));
                }
                self.state.selected = Some(course);
                self.state.last_gift = None;
                None
            }
            Some(Command::CopySaveTo(slot)) => Some(self.copy_selected_save(slot)?),
            Some(Command::UseStock { player, item }) => Some(self.use_stock(player, item)?),
            Some(Command::StartAssist) => {
                if self.state.screen.screen != Screen::Stage {
                    return Err(EngineError::Stage("course assist requires active play"));
                }
                self.session.start_assist().map_err(EngineError::Stage)?;
                self.state.demo = None;
                None
            }
            Some(Command::PlayHint(hint)) => {
                let slot = self.state.screen.save_slot;
                if !self.state.screen.settings.hint_owned(slot, hint) {
                    return Err(EngineError::Stage("hint movie is locked"));
                }
                let movie = self
                    .state
                    .hint_movies
                    .get(&hint)
                    .ok_or(EngineError::Stage("hint movie is unavailable"))?;
                self.start_demo(movie.as_ref().clone())?;
                None
            }
            Some(Command::TakeOverDemo) => {
                self.state.demo = None;
                None
            }
            Some(Command::StopAssist) => {
                self.session.stop_assist();
                None
            }
            None => None,
        };
        if self.state.screen.screen == Screen::Stage {
            let demo = self
                .state
                .demo
                .as_ref()
                .and_then(|(tape, tick)| tape.input_at(*tick));
            let remapped: [Input; 4];
            let live = if self.state.screen.settings.swap_jump_interact {
                remapped = std::array::from_fn(|seat| {
                    let mut input = inputs.get(seat).copied().unwrap_or_default();
                    std::mem::swap(&mut input.jump, &mut input.interact);
                    input.jump_held = input.jump;
                    input
                });
                &remapped[..self.session.players.len()]
            } else {
                inputs
            };
            committed_save = self.gameplay(demo.as_ref().map_or(live, |frame| frame.as_slice()))?;
            if let Some(clock) = &mut self.state.speedrun {
                clock.advance();
                if self.state.screen.screen == Screen::CourseClear {
                    clock.clear();
                }
            }
            if let Some((tape, tick)) = &mut self.state.demo {
                *tick += 1;
                if *tick == tape.ticks() || self.state.screen.screen != Screen::Stage {
                    self.state.demo = None;
                }
            }
        }
        self.state.tick = self.state.tick.wrapping_add(1);
        if let Some(captions) = &mut self.state.captions {
            captions.tick();
        }
        let mut cues = Vec::new();
        if let Some(world) = &self.state.world {
            self.state
                .mixer
                .set_listener_x(world.camera.x.round() as i32);
        }
        let source_x = self
            .state
            .world
            .as_ref()
            .and_then(|_| self.session.players.first())
            .map(|player| player.position.x.round() as i32);
        for (sequence, cue, origin) in self.session.audio.drain_with_origins() {
            cues.push((sequence, cue));
            if matches!(cue, AudioCue::Goal | AudioCue::RushClear) {
                let fanfares = &self.state.clear_fanfares;
                let castle = cue == AudioCue::RushClear || self.state.arena.is_some();
                if let Some(track) = fanfares[usize::from(castle)]
                    .as_ref()
                    .or(fanfares[0].as_ref())
                {
                    self.state
                        .mixer
                        .play_fanfare(track.clone(), SAMPLES_PER_TICK as u32 * 8);
                }
            }
            if let Some(captions) = &mut self.state.captions {
                captions.push(ghost::caption(cue));
            }
            if let Some(entry) = self.state.cues.iter().find(|entry| entry.cue == cue) {
                let mut voice = entry.voice.clone();
                voice.set_pitch_q16(1 << 16, self.state.mixer.rate());
                if let Some((x, range)) = origin.or(source_x).zip(entry.range) {
                    self.state
                        .mixer
                        .play_spatial(voice, SpatialSource { x, range });
                } else {
                    self.state.mixer.play(voice);
                }
            }
        }
        let paused = self.state.screen.is_paused();
        let in_stage = paused || self.state.screen.screen == Screen::Stage;
        self.state.mixer.set_music_state(MusicState {
            hurry: in_stage && self.session.hud.timer_seconds < 100,
            underwater: in_stage && self.session.listener_submerged(),
            percussion: in_stage && self.session.companion_mounted(),
            priority: in_stage
                && (self.state.priority_music
                    || self.state.star_music_frames != 0
                    || self.session.authored_shield_active()),
        });
        let zone = self
            .session
            .active_stage()
            .zip(self.state.selected)
            .map(|(stage, course)| (course, stage.current_area()));
        let room = zone
            .and_then(|key| self.state.room_audio.get(&key))
            .copied()
            .unwrap_or_default();
        if self.state.acoustic_zones.is_empty() {
            self.state.mixer.set_room(room);
        } else {
            let profile = zone
                .and_then(|key| self.state.acoustic_zones.get(&key))
                .copied()
                .unwrap_or_else(|| native_audio::ZoneAcoustics::for_room(room));
            self.state
                .mixer
                .set_zone_acoustics(profile, SAMPLES_PER_TICK as u32 * 6);
        }
        self.state.mixer.set_paused(paused);
        let mut pcm = [[0, 0]; SAMPLES_PER_TICK];
        let audio_stems = if self.state.stems_enabled {
            let mut stems = AudioStems {
                music: vec![[0, 0]; SAMPLES_PER_TICK],
                effects: vec![[0, 0]; SAMPLES_PER_TICK],
            };
            self.state
                .mixer
                .mix_stems(&mut pcm, &mut stems.music, &mut stems.effects);
            Some(stems)
        } else {
            self.state.mixer.mix(&mut pcm);
            None
        };
        let mut world = self.state.world.clone();
        if let (Some(world), Some(reference), Some(split), Some(stage)) = (
            &mut world,
            &self.state.ghost,
            self.state
                .speedrun
                .as_ref()
                .and_then(|clock| clock.current()),
            self.session.active_stage(),
        ) {
            reference.overlay(world, split, stage.current_area());
        }
        let mut ui = presentation::render(&self.state, &self.session);
        self.state.menu_age = if previous_screen == self.state.screen.screen {
            self.state.menu_age.saturating_add(1)
        } else {
            0
        };
        if self.state.menu_motion && self.state.screen.screen != Screen::Stage {
            native_ui::debug_overlay::apply_menu_entrance(&mut ui, self.state.menu_age);
        }
        if let Some(mut overlay) = self.state.debug_overlay {
            overlay.tick = self.state.tick;
            overlay.low_gravity = self.state.challenges.low_gravity;
            overlay.countdown = self.state.challenges.countdown;
            overlay.ironman = self.state.challenges.ironman;
            overlay.append(&mut ui);
        }
        self.state.screen.settings.palette.apply(&mut ui);
        Ok(EngineFrame {
            tick: self.state.tick,
            screen: self.state.screen.screen,
            world,
            spotlights: self.state.lights.clone(),
            scenery: self
                .state
                .world
                .as_ref()
                .and_then(|_| self.session.active_stage())
                .and_then(StageRuntime::zone_scenery),
            ui,
            pcm,
            audio_stems,
            cues,
            committed_save,
        })
    }

    fn copy_selected_save(&mut self, to: u8) -> Result<Vec<u8>, EngineError> {
        let from = self.state.screen.save_slot;
        self.session
            .copy_save_file(usize::from(from), usize::from(to))
            .map_err(EngineError::Stage)?;
        self.state.armed_stars[usize::from(to)] = 0;
        self.state.screen.copied_slots.push((from, to));
        self.state.screen.settings.copy_hints(from, to);
        Ok(self.save_bytes())
    }

    fn use_stock(&mut self, player: u8, item: StockItem) -> Result<Vec<u8>, EngineError> {
        if player >= self.state.screen.player_count {
            return Err(EngineError::Stage("stock recipient is not in the party"));
        }
        let slot = usize::from(self.state.screen.save_slot);
        let mask = 1 << player;
        if item == StockItem::Star && self.state.armed_stars[slot] & mask != 0 {
            return Err(EngineError::Stage("player already has a star ready"));
        }
        if self
            .session
            .use_stock(usize::from(player), item)
            .map_err(EngineError::Stage)?
            == StockUse::StarReady
        {
            self.state.armed_stars[slot] |= mask;
        }
        self.session.audio.emit(AudioCue::PowerUp);
        self.session.quick_save().map_err(EngineError::Stage)?;
        Ok(self.save_bytes())
    }

    fn menu(&mut self, action: MenuAction) -> Result<Option<Vec<u8>>, EngineError> {
        let from = self.state.screen.screen;
        match (from, action) {
            (screen, MenuAction::Confirm) if screen.is_map() => {
                if let Some(id) = self.state.selected {
                    if self.is_cannon(id) {
                        if !self.session.can_enter(id).map_err(EngineError::Stage)? {
                            return Err(EngineError::LockedCourse(id));
                        }
                        let landing = self
                            .session
                            .activate_cannon(id)
                            .map_err(EngineError::Stage)?;
                        self.state.selected = Some(landing);
                        self.state.screen.enter(Screen::WorldMap);
                        self.session.audio.emit(AudioCue::AreaChange);
                        return Ok(Some(self.save_bytes()));
                    }
                    if let Some(&item) = self.state.gift_houses.get(&id) {
                        self.session
                            .claim_gift(id, item)
                            .map_err(EngineError::Stage)?;
                        self.state.last_gift = Some(item);
                        self.state.screen.enter(Screen::WorldMap);
                        self.session.audio.emit(AudioCue::PowerUp);
                        return Ok(Some(self.save_bytes()));
                    }
                }
                self.enter_course()?;
                return Ok(None);
            }
            (screen, MenuAction::Next | MenuAction::Previous) if screen.is_map() => {
                self.cycle_course(action == MenuAction::Next);
                return Ok(None);
            }
            (Screen::WorldMap, MenuAction::Credits) => {
                if self.session.save_slot().completion.0 & game_files::save::Completion::FINAL_BOSS
                    == 0
                {
                    return Err(EngineError::Stage("credits require a saved finale clear"));
                }
                self.state.screen.enter(Screen::Credits);
                return Ok(None);
            }
            (Screen::HintShop, MenuAction::Confirm) => {
                let slot = self.state.screen.save_slot;
                let hint = self.state.screen.selected;
                let medals = presentation::profile_medals(&self.session);
                self.state
                    .screen
                    .settings
                    .unlock_hint(slot, hint, medals)
                    .map_err(EngineError::Stage)?;
                return Ok(None);
            }
            (Screen::WorldMap, MenuAction::Pause) => return Ok(None),
            (Screen::Stage, action) if action != MenuAction::Pause => return Ok(None),
            (Screen::SaveSelect, MenuAction::Copy) => {
                return Ok(Some(
                    self.copy_selected_save((self.state.screen.save_slot + 1) % 3)?,
                ));
            }
            (Screen::SaveSelect, MenuAction::Erase) => {
                let slot = self.state.screen.save_slot;
                self.session
                    .erase_save_file(usize::from(slot))
                    .map_err(EngineError::Stage)?;
                self.state.armed_stars[usize::from(slot)] = 0;
                self.state.screen.erased_slots.push(slot);
                self.state.screen.settings.erase_hints(slot);
                return Ok(Some(self.save_bytes()));
            }
            (Screen::GameOver, MenuAction::Confirm) => {
                self.leave_stage(Screen::WorldMap);
                return Ok(None);
            }
            _ => {}
        }

        let previous = self.state.screen.settings;
        self.state.screen.handle(action);
        if previous != self.state.screen.settings {
            self.apply_settings(previous);
        }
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
        if let Some(clock) = &mut self.state.speedrun {
            clock.leave();
        }
        self.state.demo = None;
        self.state.world = None;
        self.state.lights.clear();
        self.state.effects.clear();
        self.state.priority_music = false;
        self.state.match_result = None;
        self.state.arena = None;
        self.state.last_gift = None;
        self.state.star_music_frames = 0;
    }

    fn cycle_course(&mut self, next: bool) {
        let courses = self.state.course_order(&self.session);
        self.state.last_gift = None;
        let Some(index) = courses
            .iter()
            .position(|id| Some(*id) == self.state.selected)
        else {
            self.state.selected = courses.first().copied();
            return;
        };
        if self.state.screen.screen == Screen::WorldMap && !self.state.map_routes.is_empty() {
            let from = courses[index];
            let adjacent = |to| {
                self.state.map_routes.iter().any(|edge| {
                    if next {
                        edge.from == from && edge.to == to
                    } else {
                        edge.to == from && edge.from == to
                    }
                }) && self.session.can_enter(to).unwrap_or(false)
            };
            self.state.selected = if next {
                courses.into_iter().find(|&to| adjacent(to))
            } else {
                courses.into_iter().rev().find(|&to| adjacent(to))
            }
            .or(Some(from));
            return;
        }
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
        if self
            .session
            .campaign_course(id)
            .is_some_and(|course| course.role == CourseRole::Ambush)
            && !self.state.arenas.contains_key(&id)
        {
            return Err(EngineError::Stage("ambush needs an authored arena"));
        }
        let spec = &course.spec;
        let mode = match self.state.screen.mode {
            GameMode::Story => MultiplayerMode::StoryCoop,
            GameMode::CoinBattle => MultiplayerMode::CoinBattle,
            GameMode::FreeForAll => MultiplayerMode::FreeForAll,
        };
        if mode != MultiplayerMode::StoryCoop && self.state.screen.player_count < 2 {
            return Err(EngineError::Stage(
                "competitive modes require at least two players",
            ));
        }
        let stage = StageRuntime::boot(spec.stage.clone(), spec.profiles.clone())
            .map_err(EngineError::Stage)?;
        self.session
            .enter_stage(id, stage, self.state.screen.player_count, mode)
            .map_err(EngineError::Stage)?;
        self.session.set_collision_grid(spec.grid.clone());
        let mut environment = spec.environment;
        if self.state.challenges.low_gravity {
            environment.gravity_scale *= 0.55;
        }
        self.session.set_environment(environment);
        if let Some(zones) = self.state.zone_modifiers.get(&id) {
            self.session
                .configure_zone_modifiers(zones.clone())
                .map_err(EngineError::Stage)?;
        }
        if mode == MultiplayerMode::StoryCoop {
            if let Some(rules) = self.state.actor_rules.get(&id) {
                self.session
                    .configure_actor_rules(rules.clone())
                    .map_err(EngineError::Stage)?;
            }
            if let Some(links) = self.state.area_links.get(&id) {
                self.session
                    .configure_area_links(links.clone())
                    .map_err(EngineError::Stage)?;
            }
            if let Some(dynamics) = self.state.stage_dynamics.get(&id) {
                self.session
                    .configure_stage_dynamics(*dynamics)
                    .map_err(EngineError::Stage)?;
            }
            if let Some(events) = self.state.course_events.get(&id) {
                self.session
                    .configure_course_events(events.clone())
                    .map_err(EngineError::Stage)?;
            }
            if let Some(features) = self.state.course_features.get(&id) {
                self.session
                    .configure_course_features(features.clone())
                    .map_err(EngineError::Stage)?;
            }
        }
        self.session.hud = HudState {
            timer_seconds: spec.time_limit,
            lives: self.session.save_slot().lives[0],
            coins: u16::from(self.session.save_slot().coins[0]),
            ..HudState::default()
        };
        self.apply_challenges();
        for player in &mut self.session.players {
            player.position = spec.spawn;
        }
        self.state.star_mask = 0;
        self.state.split_arrivals = [None; 4];
        self.state.opened_star_road = 0;
        self.state.last_gift = None;
        self.state.star_music_frames = 0;
        if mode == MultiplayerMode::StoryCoop {
            let slot = usize::from(self.state.screen.save_slot);
            let active = self.state.armed_stars[slot] & ((1 << self.session.players.len()) - 1);
            self.state.armed_stars[slot] &= !active;
            for (index, player) in self.session.players.iter_mut().enumerate() {
                if active & (1 << index) != 0 {
                    player.invincibility = 180;
                    self.state.star_music_frames = 180;
                }
            }
        }
        self.state.arena = if mode == MultiplayerMode::StoryCoop {
            self.state
                .arenas
                .get(&id)
                .and_then(|spec| arena::ActiveArena::new(id.world, *spec))
        } else {
            None
        };
        if self.state.rush_round.is_some() && self.state.arena.is_some() {
            self.session.audio.emit(AudioCue::ArenaOpen);
        }
        self.state.active = Some(course);
        if let Some(clock) = &mut self.state.speedrun {
            clock.start(id);
        }
        self.state.screen.enter(Screen::Stage);
        Ok(())
    }

    fn gameplay(&mut self, inputs: &[Input]) -> Result<Option<Vec<u8>>, EngineError> {
        let feet = std::array::from_fn(|i| self.session.players.get(i).map_or(0.0, |p| p.feet().y));
        self.session.sync_authored_medals(self.state.star_mask);
        let mut step = self.session.tick(inputs).map_err(EngineError::Stage)?;
        let tick = step.frame.tick;
        self.state
            .effects
            .retain(|&(_, since)| tick.wrapping_sub(since) < 8);
        for cue in step.frame.effects.drain(..) {
            if let Some((_, since)) = self
                .state
                .effects
                .iter_mut()
                .find(|(effect, _)| *effect == cue)
            {
                *since = tick;
            } else {
                self.state.effects.push((cue, tick));
            }
        }
        step.frame
            .effects
            .extend(self.state.effects.iter().map(|&(cue, _)| cue));
        self.state.star_mask |= self.session.authored_medals();
        for sprite in &mut step.frame.sprites {
            if sprite.resource == native_runtime::render_list::Marker::Player as u32 {
                let seat = (u64::MAX - sprite.actor.0) as usize;
                if let Some(&choice) = self.state.screen.characters.get(seat) {
                    if choice != Character::ALL[seat] {
                        sprite.resource = AVATAR_RESOURCE + choice as u32;
                    }
                }
            }
        }
        self.state.star_music_frames = self.state.star_music_frames.saturating_sub(1);
        let active_players: [bool; 4] = std::array::from_fn(|index| {
            self.session
                .multiplayer
                .as_ref()
                .and_then(|mp| mp.players.get(index))
                .is_none_or(|p| p.alive && !p.bubble && p.carried_by.is_none())
        });
        if let Some(arena) = &mut self.state.arena {
            let previous = arena.encounter.phase();
            arena.tick(&mut self.session, inputs, feet, active_players);
            if self.state.rush_round.is_some()
                && previous != arena.encounter.phase()
                && matches!(
                    arena.encounter.phase(),
                    ArenaPhase::Exposed | ArenaPhase::Objective
                )
            {
                self.session.audio.emit(AudioCue::ArenaPhase);
            }
            arena.draw(&mut step.frame);
        }
        let bridge = self
            .state
            .arena
            .as_ref()
            .and_then(arena::ActiveArena::bridge_open);
        self.state.lights = step.spotlights;
        let competitive = self
            .session
            .multiplayer
            .as_ref()
            .is_some_and(Multiplayer::is_competitive);
        let course = self
            .state
            .active
            .as_ref()
            .ok_or(EngineError::Stage("active course data missing"))?;
        if let Some(markers) = self
            .session
            .active_stage()
            .and_then(|stage| course.unmapped_markers.get(&stage.current_area()))
        {
            step.frame.sprites.extend_from_slice(markers);
        }
        let viewport = &step.frame.viewport;
        let camera = step.frame.camera;
        let left = camera.x - viewport.width * 0.5 - viewport.x;
        let top = camera.y + viewport.height * 0.5 + viewport.y;
        step.frame.tiles = course
            .tiles
            .iter()
            .filter(|tile| {
                let cell_size = native_runtime::tile_collision::CELL_SIZE;
                let covered = bridge.is_some_and(|span| {
                    let x = (tile.position.x / cell_size) as usize;
                    (tile.position.y / cell_size) as usize == span.row
                        && (span.first..=span.last).contains(&x)
                        && tile.material != rasterizer::TileVisual::Scenery as u32
                        && tile.material != rasterizer::TileVisual::Foreground as u32
                });
                !covered
                    && tile.position.x < left + viewport.width
                    && tile.position.x + tile.size.x > left
                    && tile.position.y < top
                    && tile.position.y + tile.size.y > top - viewport.height
                    && (!competitive
                        || tile.material != rasterizer::TileVisual::Coin as u32
                        || self.session.coin_at(
                            (tile.position.x / native_runtime::tile_collision::CELL_SIZE) as i32,
                            (tile.position.y / native_runtime::tile_collision::CELL_SIZE) as i32,
                        ))
            })
            .cloned()
            .collect();
        let spec = &course.spec;
        let ended = step.phase == SessionPhase::GameOver || self.session.hud.timer_seconds == 0;
        let mut finish_match = competitive
            && self.session.multiplayer.as_ref().is_some_and(|m| {
                ended
                    || (m.mode == MultiplayerMode::FreeForAll
                        && m.players.iter().filter(|p| p.alive).count() <= 1)
            });
        if !competitive && ended {
            if step.phase != SessionPhase::GameOver {
                self.session.game_over();
            }
            self.state.screen.enter(Screen::GameOver);
        } else if !finish_match {
            for (index, player) in self.session.players.iter_mut().enumerate() {
                if !active_players.get(index).copied().unwrap_or(false) {
                    continue;
                }
                for (bit, coin) in spec.star_coins.iter().enumerate() {
                    if self.state.star_mask & (1 << bit) == 0
                        && coin.is_some_and(|zone| contains(zone, player.position))
                    {
                        self.state.star_mask |= 1 << bit;
                        player.collect_star_coin(&mut self.session.hud, &mut self.session.audio);
                        if let Some(m) = &mut self.session.multiplayer {
                            if competitive {
                                m.collect_star(index as u8);
                            }
                        }
                    }
                }
            }
            // The secret destination takes precedence when both triggers are reached.
            let reached = |zone| {
                self.session.players.iter().enumerate().any(|(i, p)| {
                    active_players.get(i).copied().unwrap_or(false) && contains(zone, p.position)
                })
            };
            let secret = spec.secret_goal.is_some_and(reached);
            let arena_cleared = self
                .encounter()
                .is_none_or(|arena| arena.phase() == ArenaPhase::Cleared);
            let normal =
                reached(spec.normal_goal) || (!competitive && self.session.at_authored_exit());
            let cleared = if !competitive && !secret && arena_cleared {
                self.session.advance_scoring_exit().unwrap_or(normal)
            } else {
                secret || normal
            };
            if arena_cleared && !competitive {
                if let Some(split) = self
                    .state
                    .speedrun
                    .as_ref()
                    .and_then(|clock| clock.current())
                {
                    for (index, player) in self.session.players.iter().enumerate() {
                        if active_players[index]
                            && (contains(spec.normal_goal, player.position)
                                || spec
                                    .secret_goal
                                    .is_some_and(|goal| contains(goal, player.position))
                                || player.goal_capture)
                        {
                            self.state.split_arrivals[index]
                                .get_or_insert(split.course_ticks.saturating_add(1));
                        }
                    }
                }
            }
            if arena_cleared && cleared {
                if competitive {
                    finish_match = true;
                } else {
                    let before = self.session.star_road_mask();
                    self.session.capture_party_goal();
                    self.session
                        .clear_course(secret, self.state.star_mask, self.session.hud.score)
                        .map_err(EngineError::Stage)?;
                    self.state.opened_star_road = self.session.star_road_mask() & !before;
                    if self.state.opened_star_road != 0 {
                        self.session.audio.emit(AudioCue::AreaChange);
                    }
                    step.frame.effects.push(native_runtime::EffectCue::Goal);
                    if self.state.rush_round == Some(9) {
                        self.session.audio.emit(AudioCue::RushClear);
                    }
                    self.state.screen.enter(Screen::CourseClear);
                }
            }
        }
        if finish_match {
            self.state.match_result =
                Some(self.session.finish_match().map_err(EngineError::Stage)?);
            self.state.screen.enter(Screen::CourseClear);
        }
        self.state.world = Some(step.frame);
        if competitive {
            return Ok(None);
        }
        Ok(matches!(
            self.state.screen.screen,
            Screen::CourseClear | Screen::GameOver
        )
        .then(|| self.save_bytes()))
    }
}

fn arena_fits(arena: &ArenaSpec, grid: &CollisionGrid) -> bool {
    let valid = |bounds: Aabb| {
        [
            bounds.min.x,
            bounds.min.y,
            bounds.min.z,
            bounds.max.x,
            bounds.max.y,
            bounds.max.z,
        ]
        .into_iter()
        .all(f32::is_finite)
            && bounds.min.x < bounds.max.x
            && bounds.min.y < bounds.max.y
            && bounds.min.z <= bounds.max.z
    };
    let bridge_matches = (arena.kind == native_runtime::encounter::ArenaKind::BridgeKeeper)
        == arena.bridge.is_some();
    valid(arena.body)
        && valid(arena.objective)
        && bridge_matches
        && arena.bridge.is_none_or(|s| {
            s.first <= s.last && grid.contains(s.first, s.row) && grid.contains(s.last, s.row)
        })
}

fn contains(region: Aabb, point: Vec3) -> bool {
    (region.min.x..=region.max.x).contains(&point.x)
        && (region.min.y..=region.max.y).contains(&point.y)
        && (region.min.z..=region.max.z).contains(&point.z)
}
