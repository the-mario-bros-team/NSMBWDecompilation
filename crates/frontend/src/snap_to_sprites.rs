//! Test-only E1 guest RAM reads and writes between VI fields.

use std::collections::BTreeSet;

use game_version::E1;
use guest_mem::Mem;
use hle_ios::wiimote::{button, Input};
use hle_os::System;

use super::{switch_course, Course, INFO, SCENE_REQUEST, START_RECORD};
use crate::say::{say, say_err};

const SCENE: E1 = E1(0x8042_8730);
const SCENE_WORLD_MAP: u16 = 3;
const SCENE_STAGE: u16 = 5;
const NO_SCENE: u16 = 0x2EE;
const STAGE_TIMER: E1 = E1(0x8042_A070);
const TIMER_STEP: i32 = 92;
const REST: E1 = E1(0x8035_4E90);
const DEMO_MANAGER: E1 = E1(0x8042_9C94);
const GOAL_LIST: u32 = 0x20;
const TREE_ROOT: E1 = E1(0x8037_7A10);
const PROFILE_OPENING_TITLE: u16 = 0x2BB;
const TITLE_CHECK: u32 = 60;
const CHANGE_POWER_UP: E1 = E1(0x8014_5AC0);
const PLAYER_VTABLE: u32 = 0x60;
const PLAYER_SET_STAR: u32 = 0x3D8;
const STAR: u8 = 7;
const POWER_UPS: [&str; 8] = ["Small", "Super Mushroom", "Fire Flower", "Mini Mushroom", "Propeller Mushroom", "Penguin Suit", "Ice Flower", "Star"];

#[derive(Default)]
struct CourseMonitor {
    in_course: bool,
    frames: u32,
    goal: bool,
    deaths: u32,
    last_scene: u16,
    checking: Option<u32>,
    timer: u32,
    time: i32,
    rest: Option<[u32; 4]>,
}

fn sys_read32(sys: &System, a: u32) -> Option<u32> {
    sys.mem.ram(a, 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn sys_ptr(sys: &System, a: u32) -> Option<u32> {
    sys_read32(sys, a).filter(|p| (0x8000_0000..0x8180_0000).contains(p))
}

fn now_scene(sys: &System) -> u16 {
    sys_read32(sys, SCENE.va()).map_or(0, |w| w as u16)
}

fn rests(sys: &System) -> Option<[u32; 4]> {
    let mut r = [0; 4];
    for (i, v) in r.iter_mut().enumerate() {
        *v = sys_read32(sys, REST.va() + 4 * i as u32)?;
    }
    Some(r)
}

fn has_profile(sys: &System, profile: u16) -> bool {
    let mut node = sys_read32(sys, TREE_ROOT.va()).unwrap_or(0);
    for _ in 0..4096 {
        if node == 0 {
            break;
        }
        let object = sys_read32(sys, node + 0x10).filter(|&o| o != 0);
        if object.and_then(|o| sys_read32(sys, o + 8)).is_some_and(|w| (w >> 16) as u16 == profile) {
            return true;
        }
        match sys_read32(sys, node + 4) {
            Some(child) if child != 0 => node = child,
            _ => loop {
                if node == 0 {
                    break;
                }
                match sys_read32(sys, node + 0xC) {
                    Some(next) if next != 0 => {
                        node = next;
                        break;
                    }
                    _ => node = sys_read32(sys, node).unwrap_or(0),
                }
            },
        }
    }
    false
}

fn give_stage_power_up(sys: &mut System, player: u32, power_up: u8, star_frames: u32) -> Option<()> {
    if power_up == STAR {
        let set_star = sys_ptr(sys, player + PLAYER_VTABLE).and_then(|v| sys_ptr(sys, v + PLAYER_SET_STAR))?;
        sys.call_guest(set_star, &[player, 0, star_frames], &[]).ok()?;
    } else {
        sys.call_guest(CHANGE_POWER_UP.va(), &[player, u32::from(power_up)], &[]).ok()?;
    }
    Some(())
}

impl CourseMonitor {
    fn can_retry_actor_course(&self, sys: &System) -> bool {
        sys_read32(sys, SCENE.va()) == Some((u32::from(NO_SCENE) << 16) | u32::from(SCENE_WORLD_MAP))
    }

    fn can_exercise_actors(&self, sys: &System) -> bool {
        self.in_course
            && self.checking.is_none()
            && self.frames > 0
            && !self.goal
            && sys_read32(sys, SCENE.va()) == Some((u32::from(NO_SCENE) << 16) | u32::from(SCENE_STAGE))
            && sys.mem.ram(START_RECORD.va() + 7, 1).is_some_and(|b| b[0] == 0)
            && self.timer != 0
            && sys.mem.ram(self.timer + 12, 1).is_some_and(|b| b[0] == 0)
    }

    fn after_field(&mut self, sys: &System) {
        let scene = now_scene(sys);
        let last = std::mem::replace(&mut self.last_scene, scene);
        if scene != SCENE_STAGE {
            self.in_course = false;
            self.rest = None;
            self.timer = 0;
            return;
        }
        if last != SCENE_STAGE {
            self.in_course = true;
            self.frames = 0;
            self.goal = false;
            self.checking = Some(0);
        }
        if let Some(n) = self.checking {
            if has_profile(sys, PROFILE_OPENING_TITLE) {
                self.checking = None;
                self.in_course = false;
            } else if n >= TITLE_CHECK {
                self.checking = None;
            } else {
                self.checking = Some(n + 1);
            }
        }
        if !self.in_course {
            self.rest = None;
            self.timer = 0;
            return;
        }
        let timer = sys_ptr(sys, STAGE_TIMER.va());
        if let Some(t) = timer.filter(|&t| t == self.timer) {
            let now = sys_read32(sys, t + 4).map_or(self.time, |v| v as i32);
            if (1..=4 * TIMER_STEP).contains(&(self.time - now)) && !self.goal {
                self.frames += 1;
            }
        }
        if !self.goal {
            let manager = sys_ptr(sys, DEMO_MANAGER.va());
            self.goal = manager.is_some_and(|m| (0..4).any(|i| sys_read32(sys, m + GOAL_LIST + 4 * i).is_some_and(|p| p != u32::MAX)));
        }
        if let (Some(before), Some(now)) = (self.rest, rests(sys)) {
            let lost: u32 = before.iter().zip(now).map(|(&b, n)| b.saturating_sub(n).min(1)).sum();
            self.deaths += lost;
        }
        self.rest = rests(sys);
        self.timer = timer.unwrap_or(0);
        if self.timer != 0 {
            self.time = sys_read32(sys, self.timer + 4).map_or(0, |v| v as i32);
        }
    }
}

// E1: dBaseActor_c's intrusive list (src/actors/base/base_actor.rs),
// daPyMng_c's primary slot IDs, and dBg_c::m_bg_p (hle-os camera.rs).
const ACTOR_LIST: u32 = 0x8042_9da0;
const PLAYER_IDS: u32 = 0x8035_4e10;
const IDS_BY_BUCKET: u32 = 0x8037_7a70; // fManager_c::searchBaseByID
const BACKGROUND: u32 = 0x8042_9dd0;
const ZONE_OFFSET: u32 = 0x90030;
const STAGE_INFO: u32 = 0x8042_a1c8;
const COURSE_FILES: u32 = 0x8042_9e98;
const COURSE_INDEX: usize = 0x120e; // dScStage, following world and course
const COURSE_FILE_SIZE: u32 = 0x3b0;
const ENTRANCE_BLOCK: u32 = 6;
const ENTRANCE_SIZE: usize = 0x14;

const NODE: u32 = 0x70;
const POS: usize = 0xac;
const PREV_POS: usize = 0xb8;
const POS_CHANGE: usize = 0xc4;
const SPEED: usize = 0xe8;
const SPEED_TARGET: usize = 0xf4;
const FORWARD_SPEED: usize = 0x10c;
const FORWARD_SPEED_TARGET: usize = 0x110;
const KIND: usize = 0x38c;
const LAYER: usize = 0x38f;
const PLAYER_MODE: u32 = 0x153c;
const PLAYER_FLAGS: u32 = 0x10d4; // daPlBase_c, bit 0 is ground contact
const PLAYER_EVENT_FLAGS: u32 = 0x1014;
const MAX_ACTORS: usize = 2048;
const INTERVAL: u64 = 45;
const DPAD: u16 = button::LEFT | button::RIGHT | button::UP | button::DOWN;
const WORLD_RIGHT: u16 = button::DOWN;
const WORLD_LEFT: u16 = button::UP;
const WORLD_UP: u16 = button::RIGHT;
const WORLD_DOWN: u16 = button::LEFT;
const FORMS: [u8; 6] = [2, 6, 7, 5, 4, 3]; // Fire, Ice, Star, Penguin, Propeller, Mini
type Area = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Actor,
    Carry,
    Mount,
    Switch,
    Door,
    Entrance(u16),
    Goal,
}

#[derive(Debug, PartialEq)]
struct Destination {
    actor: u32,
    pos: [f32; 2],
    action: Action,
}

#[derive(Default)]
struct Combat {
    next: u64,
    form: usize,
}

#[derive(Clone, Copy, PartialEq)]
struct Zone([f32; 4]); // left, right, top, bottom

impl Zone {
    fn contains(self, [x, y]: [f32; 2]) -> bool {
        let [left, right, top, bottom] = self.0;
        (left + 4.0..=right - 4.0).contains(&x) && (bottom + 12.0..=top - 4.0).contains(&y)
    }
}

struct Anchor {
    zone: Zone,
    layer: u8,
    player_id: u32,
    pos: [f32; 2],
}

#[derive(Default)]
pub(super) struct Exercise {
    visited: BTreeSet<(Area, u32)>,
    areas: BTreeSet<Area>,
    last_area: Option<Area>,
    area_transitions: usize,
    at_goal: bool,
    goals: usize,
    entrances: BTreeSet<(Area, u8)>,
    frontier: Option<(Area, Zone, f32)>,
    next_scan: u64,
    last_snap: Option<(u64, Action)>,
    ground_after: u64,
    anchor: Option<Anchor>,
    last_rescue: Option<Anchor>,
    combat: Option<Combat>,
    goal: bool,
    players: Option<usize>,
    partner_fields: [usize; 3],
    sweeps: usize,
    rescues: usize,
    entrance_snaps: usize,
    special_visits: usize,
    retries: usize,
    forms_applied: usize,
    deaths: u32,
    course: Option<Course>,
    retrying: bool,
    retry_map_start: Option<u64>,
    monitor: CourseMonitor,
}

impl Exercise {
    pub(super) fn enabled(
        on: bool,
        combat: bool,
        goal: bool,
        players: Option<usize>,
    ) -> Option<Self> {
        on.then(|| Self {
            combat: combat.then(Combat::default),
            goal,
            players,
            ..Self::default()
        })
    }

    pub(super) fn summary(&self) -> String {
        let visits = self.visited.len();
        format!(
            "snap-to-sprites: visited {visits} distinct actors across {} teleports ({} sweeps, {} pit rescues, {} entrance snaps, {} course retries, {} form grants); {} areas, {} area transitions, {} goals, {} entrance probes, {} contextual actor visits, partner fields {:?}",
            visits + self.sweeps + self.rescues + self.entrance_snaps,
            self.sweeps,
            self.rescues,
            self.entrance_snaps,
            self.retries,
            self.forms_applied,
            self.areas.len(),
            self.area_transitions,
            self.goals,
            self.entrances.len(),
            self.special_visits,
            self.partner_fields,
        )
    }

    fn check_deaths(&mut self, deaths: u32) {
        if deaths > self.deaths {
            self.retrying = self.course.is_some();
            self.retry_map_start = None;
            self.anchor = None;
            self.last_snap = None;
        }
        self.deaths = deaths;
    }

    pub(super) fn step_before_field(
        &mut self,
        sys: &mut System,
        field: u64,
        inputs: &mut [Input; 4],
    ) {
        let running = self.monitor.can_exercise_actors(sys);
        if let Err(error) = self.check_course(sys, running, field, &mut inputs[0]) {
            say_err!("snap-to-sprites: could not re-enter the course: {error}");
        }
        if running {
            self.multiplayer_inputs(&sys.mem, field, inputs);
        }
        if let Some((player, form)) = self.before_field(&mut sys.mem, field, running, &mut inputs[0]) {
            // A short Star leaves later forms free to exercise their own hits.
            let applied = give_stage_power_up(sys, player, form, 60).is_some();
            self.finish_form(field, applied);
            if applied {
                say!("snap-combat: field {field} grants {}", POWER_UPS[form as usize]);
            }
        }
    }

    pub(super) fn after_field(&mut self, sys: &System) {
        self.monitor.after_field(sys);
    }

    fn check_course(
        &mut self,
        sys: &mut System,
        running: bool,
        field: u64,
        input: &mut Input,
    ) -> Result<(), String> {
        self.check_deaths(self.monitor.deaths);
        self.goals += usize::from(self.monitor.goal && !self.at_goal);
        self.at_goal = self.monitor.goal;
        let on_map = self.monitor.can_retry_actor_course(sys);
        if on_map {
            self.last_area = None;
        }
        if self.players.is_some() && (running || self.monitor.goal) {
            // Individual multiplayer deaths usually lead to a bubble, not
            // to the map. Keep observing the course while teammates play.
            self.retrying = false;
        }
        if self.retrying {
            if sys.mem.read_u16(SCENE_REQUEST.va()) == Ok(7) {
                // The real map has accepted entry. Keep its selected file,
                // players and transition, using the course we just left.
                self.retrying = false;
                let info = read_word(&sys.mem, INFO.va()).ok_or("missing course retry info")?;
                guest_ram(&sys.mem, info, 0x58).ok_or("invalid course retry info")?;
                if let Some(course) = self.course {
                    switch_course(sys, course)?;
                    self.retries += 1;
                }
            } else if on_map {
                let start = *self.retry_map_start.get_or_insert(field);
                let elapsed = field.saturating_sub(start);
                if elapsed >= 300 {
                    self.retrying = false;
                } else {
                    input.buttons &= !(DPAD | button::ONE | button::TWO);
                    if elapsed >= 15 && elapsed % 30 < 5 {
                        input.buttons |= button::TWO;
                    }
                }
            }
        } else if running {
            let record = sys.mem.ram(START_RECORD.va(), 16);
            self.course = record.filter(|r| r[12] < 9 && r[13] < 99).map(|r| Course {
                world: r[12],
                level: r[13],
                area: Some(r[6]),
                entrance: Some(r[5]),
                guide: false,
                hint: None,
                title: false,
            });
        }
        Ok(())
    }

    pub(super) fn multiplayer_inputs(&mut self, mem: &Mem, field: u64, inputs: &mut [Input; 4]) {
        let Some(count) = self.players else { return };
        let Some(ids) = player_ids(mem) else { return };
        let Some(leader) = player_actor_by_id(mem, ids[0]) else {
            return;
        };
        let round = field / 120;
        let bubble_slot = 1 + (round % (count as u64 - 1)) as usize;
        for (slot, (&id, input)) in ids.iter().zip(inputs).enumerate().take(count).skip(1) {
            let Some(partner) = player_actor_by_id(mem, id) else {
                continue;
            };
            if !input.connected || partner.layer != leader.layer {
                continue;
            }
            let phase = (field + 11 * (slot - 1) as u64) % 120;
            partner_pulse(
                input,
                phase,
                leader.pos[0] - partner.pos[0],
                slot == bubble_slot && player_mode(mem, &leader) == Some(0),
            );
            self.partner_fields[slot - 1] += 1;
        }
    }

    pub(super) fn finish_form(&mut self, field: u64, applied: bool) {
        if let Some(combat) = &mut self.combat {
            combat.next = field.saturating_add(90);
            if applied {
                combat.form = (combat.form + 1) % FORMS.len();
                self.forms_applied += 1;
                self.last_snap = None;
                self.next_scan = self.next_scan.max(field.saturating_add(18));
            }
        }
    }

    pub(super) fn before_field(
        &mut self,
        mem: &mut Mem,
        field: u64,
        running: bool,
        input: &mut Input,
    ) -> Option<(u32, u8)> {
        let Some(scene) = running.then(|| Scene::read(mem)).flatten() else {
            self.last_snap = None;
            return None;
        };
        let player = &scene.player;
        let area = area_key(mem);
        if let Some(area) = area {
            self.areas.insert(area);
            if let Some(previous) = self.last_area.replace(area) {
                if previous[..2] == area[..2] && previous[2] != area[2] {
                    self.area_transitions += 1;
                    say!(
                        "snap-goal: field {field} transitioned from area {} to {}",
                        previous[2] + 1,
                        area[2] + 1
                    );
                }
            }
        }
        if self.goal && !entrance_control_available(mem, player) {
            // A spawn, pipe demo or disabled input can leave the ground bit
            // set. Let the guest finish it, then probe without replacing it.
            self.last_snap = None;
            return None;
        }
        let key = area.unwrap_or([u8::MAX; 3]);
        if self
            .frontier
            .is_none_or(|(at, zone, _)| at != key || zone != scene.zone)
        {
            self.frontier = Some((key, scene.zone, player.pos[0]));
            self.anchor = None;
            self.last_rescue = None;
            self.last_snap = None;
            self.next_scan = field;
        }
        if scene.grounded
            && !scene.falling
            && scene.zone.contains(player.pos)
            && field >= self.ground_after
            && self.last_rescue.as_ref().is_none_or(|last| {
                last.player_id != player.id
                    || last.layer != player.layer
                    || (last.pos[0] - player.pos[0]).abs() > 24.0
            })
        {
            self.anchor = Some(Anchor {
                zone: scene.zone,
                layer: player.layer,
                player_id: player.id,
                pos: player.pos,
            });
            if let Some((_, _, x)) = &mut self.frontier {
                *x = x.max(player.pos[0]);
            }
        }
        if self.anchor.as_ref().is_some_and(|anchor| {
            // A floor close to the zone bottom is legal. Start rescue only
            // after falling below the recorded floor, even in that case.
            let threshold = (anchor.pos[1] - 88.0)
                .max(scene.zone.0[3] + 32.0)
                .min(anchor.pos[1] - 16.0);
            anchor.zone == scene.zone
                && anchor.layer == player.layer
                && anchor.player_id == player.id
                && scene.falling
                && player.pos[1] < threshold
                && write_position(mem, player.addr, anchor.pos).is_some()
        }) {
            self.rescues += 1;
            // Do not repeatedly return to a ledge that no longer supports us.
            // Record another anchor after real horizontal progress or respawn.
            self.last_rescue = self.anchor.take();
            self.last_snap = None;
            self.next_scan = field.saturating_add(INTERVAL);
            self.ground_after = field.saturating_add(12);
            return None;
        }
        if let Some(combat) = self.combat.as_ref().filter(|combat| {
            field >= combat.next
                && field >= self.ground_after
                && scene.grounded
                && scene.zone.contains(player.pos)
                && self
                    .last_snap
                    .is_none_or(|(start, _)| field.saturating_sub(start) >= 37)
        }) {
            return Some((player.addr, FORMS[combat.form]));
        }

        if field >= self.next_scan {
            self.next_scan = field.saturating_add(INTERVAL);
            if let Some(actors) = live_actors(mem).filter(|actors| {
                actors
                    .iter()
                    .any(|actor| actor.id == player.id && actor.addr == player.addr)
            }) {
                self.scan(mem, field, &scene, key, &actors);
            }
        }
        if let Some((start, action)) = self.last_snap {
            if let Some(phase @ 0..=36) = field.checked_sub(start) {
                pulse(input, phase, self.combat.is_some(), action);
            }
        }
        None
    }

    fn scan(&mut self, mem: &mut Mem, field: u64, scene: &Scene, area: Area, actors: &[Actor]) {
        let player = &scene.player;
        if !scene.zone.contains(player.pos) {
            return;
        }
        if let Some((id, action, approach)) = scene.entrance(mem, area, self.goal, &self.entrances)
        {
            if let Some(pos) = approach {
                if write_approach(mem, player.addr, pos).is_none() {
                    return;
                }
                self.ground_after = field.saturating_add(6);
                self.entrance_snaps += 1;
            }
            self.entrances.insert((area, id));
            self.last_snap = Some((field, action));
            say!(
                "snap-goal: field {field} probes entrance {id} in area {}",
                area[2] + 1
            );
            return;
        }
        let frontier = self.frontier.map_or(player.pos[0], |(_, _, x)| x);
        if let Some(dest) = scene.destination(actors, area, frontier, &self.visited, self.goal) {
            let position = if matches!(
                dest.action,
                Action::Door | Action::Entrance(_) | Action::Goal
            ) {
                write_approach(mem, player.addr, dest.pos)
            } else {
                write_position(mem, player.addr, dest.pos)
            };
            if position.is_some() {
                self.visited.insert((area, dest.actor));
                self.special_visits += usize::from(dest.action != Action::Actor);
                self.last_snap = Some((field, dest.action));
                self.ground_after = field.saturating_add(6);
            }
        } else if let Some(pos) = scene.sweep() {
            if write_position(mem, player.addr, pos).is_some() {
                self.sweeps += 1;
                self.last_snap = None;
                self.ground_after = field.saturating_add(6);
                self.next_scan = field.saturating_add(24);
            }
        } else if player.pos[0] >= scene.zone.0[1] - 32.0 {
            // Let collision, the camera and the transition state machine
            // advance the game once there is no more safe room to write x.
            self.last_snap = Some((field, Action::Goal));
        }
    }
}

fn pulse(input: &mut Input, phase: u64, combat: bool, action: Action) {
    // Release before firing even if a replay was holding run or jump.
    input.buttons &= !(button::ONE | button::TWO);
    input.shake = false;
    if action != Action::Actor {
        input.buttons &= !DPAD;
        input.buttons |= match action {
            Action::Door => {
                if (6..=33).contains(&phase) {
                    WORLD_UP
                } else {
                    0
                }
            }
            Action::Entrance(direction) => match phase {
                6..=16 if direction == WORLD_UP => direction | button::TWO,
                6..=33 => direction,
                _ => 0,
            },
            Action::Goal => {
                WORLD_RIGHT | button::ONE | if phase % 16 < 10 { button::TWO } else { 0 }
            }
            Action::Carry => {
                input.shake = matches!(phase, 5..=12);
                match phase {
                    2..=9 => button::ONE | WORLD_RIGHT,
                    10..=19 => button::ONE,
                    20..=26 => button::ONE | button::TWO,
                    27..=36 => WORLD_RIGHT, // Release run to throw.
                    _ => 0,
                }
            }
            Action::Mount => {
                input.shake = matches!(phase, 26..=32);
                match phase {
                    2..=10 => WORLD_RIGHT | button::TWO,
                    15..=19 | 23..=25 => button::ONE, // Tongue, then spit.
                    27..=32 => button::TWO,
                    _ => 0,
                }
            }
            Action::Switch => match phase {
                2..=8 => WORLD_RIGHT | button::ONE,
                12..=17 => button::TWO,
                20..=31 => WORLD_DOWN,
                _ => 0,
            },
            Action::Actor => 0,
        };
        return;
    }
    if combat {
        input.buttons &= !DPAD;
        match phase {
            2..=9 => input.buttons |= button::ONE | button::DOWN,
            13..=18 => input.buttons |= button::TWO,
            20..=26 => input.buttons |= button::LEFT, // World-down on the sideways Wii Remote.
            30..=33 => {
                input.buttons |= button::ONE;
                input.shake = true;
            }
            34..=36 => input.buttons |= button::DOWN,
            _ => {}
        }
    } else {
        match phase {
            2..=5 => input.buttons |= button::ONE,
            10..=13 => input.buttons |= button::TWO,
            18..=22 => input.shake = true,
            _ => {}
        }
    }
}

fn partner_pulse(input: &mut Input, phase: u64, dx: f32, bubble: bool) {
    input.buttons &= !(DPAD | button::ONE | button::TWO | button::A);
    let toward = if dx > 10.0 {
        WORLD_RIGHT
    } else if dx < -10.0 {
        WORLD_LEFT
    } else {
        0
    };
    input.shake = matches!(phase, 29..=39 | 79..=96);
    input.buttons |= match phase {
        0..=12 => toward | button::ONE,
        13..=23 => toward | button::TWO, // Approach or bounce off the leader.
        24..=28 => WORLD_DOWN,
        29..=48 => toward | button::ONE, // Lift with run + shake.
        49..=64 => toward,               // Release to throw.
        75..=77 if bubble => button::A,
        79..=96 => toward | button::TWO,
        _ => toward,
    };
}

struct Actor {
    addr: u32,
    id: u32,
    kind: u8,
    profile: u16,
    layer: u8,
    pos: [f32; 2],
}

fn guest_ram(mem: &Mem, addr: u32, size: usize) -> Option<&[u8]> {
    let cached =
        (0x8000_0000..0x8180_0000).contains(&addr) || (0x9000_0000..0x9400_0000).contains(&addr);
    if cached && addr.is_multiple_of(4) {
        mem.ram(addr, size)
    } else {
        None
    }
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn read_word(mem: &Mem, addr: u32) -> Option<u32> {
    Some(word(guest_ram(mem, addr, 4)?, 0))
}

fn half(bytes: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

fn area_key(mem: &Mem) -> Option<Area> {
    let stage = read_word(mem, STAGE_INFO)?;
    let info = guest_ram(mem, stage, COURSE_INDEX + 1)?;
    let index = info[COURSE_INDEX];
    (index < 4).then(|| [info[COURSE_INDEX - 2], info[COURSE_INDEX - 1], index])
}

fn player_ids(mem: &Mem) -> Option<[u32; 4]> {
    let slots = guest_ram(mem, PLAYER_IDS, 16)?;
    Some(std::array::from_fn(|i| word(slots, i * 4)))
}

fn finite(bytes: &[u8], offset: usize) -> Option<f32> {
    let value = f32::from_bits(word(bytes, offset));
    (value.abs() < 100_000.0).then_some(value)
}

fn active_actor(mem: &Mem, addr: u32) -> Option<Actor> {
    let base = guest_ram(mem, addr, 0x10)?;
    // FBase group 2 is the actor group. Creating/deleting or suspended
    // objects are not safe targets, even while their nodes are linked.
    let id = word(base, 0);
    if id == 0 || base[0xa] != 1 || base[0xb] != 0 || base[0xe] != 2 || base[0xf] & 2 != 0 {
        return None;
    }
    let actor = guest_ram(mem, addr, LAYER + 1)?;
    Some(Actor {
        addr,
        id,
        kind: actor[KIND],
        profile: half(base, 8),
        layer: actor[LAYER],
        pos: [finite(actor, POS)?, finite(actor, POS + 4)?],
    })
}

fn live_actors(mem: &Mem) -> Option<Vec<Actor>> {
    let mut node = read_word(mem, ACTOR_LIST)?;
    let mut prev = 0;
    let mut actors = Vec::new();
    for _ in 0..MAX_ACTORS {
        if node == 0 {
            return Some(actors);
        }
        let link = guest_ram(mem, node, 12)?;
        let addr = word(link, 8);
        if word(link, 0) != prev || addr.checked_add(NODE) != Some(node) {
            return None;
        }
        actors.extend(active_actor(mem, addr));
        prev = node;
        node = word(link, 4);
    }
    None
}

fn player_actor_by_id(mem: &Mem, id: u32) -> Option<Actor> {
    if id == 0 {
        return None;
    }
    let mut node = read_word(mem, IDS_BY_BUCKET + 8 * (id & 7))?;
    for _ in 0..MAX_ACTORS {
        let link = guest_ram(mem, node, 12)?;
        let addr = word(link, 8);
        if read_word(mem, addr) == Some(id) {
            let player = active_actor(mem, addr)?;
            return (player.kind == 1).then_some(player);
        }
        node = word(link, 4);
    }
    None
}

fn player_mode(mem: &Mem, player: &Actor) -> Option<u8> {
    // Scroll mode changes when the player is in a bubble or a demo.
    Some(mem.ram(player.addr.checked_add(PLAYER_MODE)?, 1)?[0])
}

fn entrance_control_available(mem: &Mem, player: &Actor) -> bool {
    // daPlBase_c::endDemoOutDokan clears 0x2a and 0x5e. setDokanIn
    // explicitly refuses 0x7e. These flags are observed, never cleared here.
    [0x2a_u32, 0x5e, 0x7e].into_iter().all(|flag| {
        player
            .addr
            .checked_add(PLAYER_EVENT_FLAGS + (flag / 32) * 4)
            .and_then(|addr| read_word(mem, addr))
            .is_some_and(|word| word & (1 << (flag % 32)) == 0)
    })
}

fn actor_action(profile: u16) -> Action {
    // E1 fBase_c::profile, from docs/rust-plan/phase1-rel-profiles.tsv.
    match profile {
        14 | 299 => Action::Mount, // Yoshi and the player Clown Car
        47 | 54 | 342 | 411 | 414 | 415 | 417 | 496 | 497 | 537 | 538 | 614 => Action::Carry,
        72..=76 | 498 => Action::Switch,
        33 | 205 | 208 | 209 | 228..=233 => Action::Door,
        584 => Action::Entrance(WORLD_UP),
        582 | 583 => Action::Entrance(WORLD_DOWN),
        585 => Action::Entrance(WORLD_LEFT),
        586 => Action::Entrance(WORLD_RIGHT),
        151 => Action::Goal,
        _ => Action::Actor,
    }
}

struct Scene {
    player: Actor,
    ids: [u32; 4],
    zone: Zone,
    grounded: bool,
    falling: bool,
}

impl Scene {
    fn read(mem: &Mem) -> Option<Self> {
        let ids = player_ids(mem)?;
        let player = player_actor_by_id(mem, ids[0])?;
        if player_mode(mem, &player)? != 0 {
            return None;
        }
        let bg = read_word(mem, BACKGROUND)?;
        guest_ram(mem, bg, 4)?;
        let bounds = guest_ram(mem, bg.checked_add(ZONE_OFFSET)?, 16)?;
        let zone = Zone([
            finite(bounds, 0)?,
            finite(bounds, 4)?,
            finite(bounds, 8)?,
            finite(bounds, 12)?,
        ]);
        let grounded = read_word(mem, player.addr.checked_add(PLAYER_FLAGS)?)? & 1 != 0;
        let speed_y = f32::from_bits(read_word(mem, player.addr.checked_add(SPEED as u32 + 4)?)?);
        let falling = speed_y.is_finite() && speed_y < -1.0;
        Some(Self {
            player,
            ids,
            zone,
            grounded,
            falling,
        })
    }

    fn destination(
        &self,
        actors: &[Actor],
        area: Area,
        frontier: f32,
        visited: &BTreeSet<(Area, u32)>,
        goal: bool,
    ) -> Option<Destination> {
        let player = &self.player;
        actors
            .iter()
            .filter(|actor| {
                actor.layer == player.layer
                    && actor.kind != 1
                    && !self.ids.contains(&actor.id)
                    && !visited.contains(&(area, actor.id))
            })
            .filter_map(|actor| {
                let action = actor_action(actor.profile);
                if actor.kind == 2 && action != Action::Mount {
                    return None;
                }
                let [x, y] = actor.pos;
                let [dx, dy] = [x - player.pos[0], y - player.pos[1]];
                let position = match action {
                    Action::Entrance(WORLD_LEFT) => [x + 20.0, y],
                    Action::Entrance(WORLD_RIGHT) => [x - 20.0, y],
                    Action::Door => [x, y + 4.0],
                    Action::Entrance(WORLD_UP) => [x, y - 24.0],
                    Action::Entrance(_) => [x, y + 12.0],
                    Action::Carry | Action::Mount => [x - 12.0, y + 12.0],
                    _ => [x - 12.0, y + 28.0],
                };
                (self.zone.contains(actor.pos)
                    && self.zone.contains(position)
                    && x >= frontier - 128.0
                    && (-128.0..=560.0).contains(&dx)
                    && dy.abs() <= 160.0)
                    .then_some((
                        Destination {
                            actor: actor.id,
                            pos: position,
                            action,
                        },
                        (!goal || action != Action::Goal),
                        dx * dx + dy * dy,
                    ))
            })
            .min_by(|a, b| a.1.cmp(&b.1).then_with(|| a.2.total_cmp(&b.2)))
            .map(|(dest, _, _)| dest)
    }

    fn sweep(&self) -> Option<[f32; 2]> {
        let player = &self.player;
        let [x, y] = player.pos;
        let next = (x + 240.0).min(self.zone.0[1] - 16.0);
        let pos = [next, y + 8.0];
        (self.grounded && next - x >= 8.0 && self.zone.contains(pos)).then_some(pos)
    }

    // Read the loaded area's CD entrance records as used by stage_object_tile_lookup.
    // No scene or exit state is written: collision and normal input enter it.
    fn entrance(
        &self,
        mem: &Mem,
        area: Area,
        seek: bool,
        visited: &BTreeSet<(Area, u8)>,
    ) -> Option<(u8, Action, Option<[f32; 2]>)> {
        if area[2] >= 4 || !self.grounded {
            return None;
        }
        let files = read_word(mem, COURSE_FILES)?;
        guest_ram(mem, files, 4)?;
        let file = files.checked_add(u32::from(area[2]) * COURSE_FILE_SIZE)?;
        let start = read_word(mem, file.checked_add(8 + ENTRANCE_BLOCK * 4)?)?;
        let count = read_word(mem, file.checked_add(0x78 + ENTRANCE_BLOCK * 4)?)? as usize;
        if count > 256 {
            return None;
        }
        let bytes = guest_ram(mem, start, count * ENTRANCE_SIZE)?;
        let [px, py] = self.player.pos;
        bytes
            .as_chunks::<ENTRANCE_SIZE>()
            .0
            .iter()
            .filter_map(|row| {
                let id = row[8];
                if visited.contains(&(area, id))
                    || row[0xe] != self.player.layer
                    || half(row, 0x10) & 0x80 != 0
                {
                    return None;
                }
                let x = f32::from(half(row, 0));
                let y = -f32::from(half(row, 2));
                let (action, pos) = match row[0xb] {
                    2 => (Action::Door, [x + 8.0, y + 4.0]),
                    // The upward pipe's entrance record is below its lip.
                    // Start above the lip so gravity can establish contact.
                    3 => (Action::Entrance(WORLD_DOWN), [x + 16.0, y + 28.0]),
                    4 => (Action::Entrance(WORLD_UP), [x + 16.0, y - 24.0]),
                    5 => (Action::Entrance(WORLD_LEFT), [x + 24.0, y - 16.0]),
                    6 => (Action::Entrance(WORLD_RIGHT), [x - 8.0, y - 16.0]),
                    _ => return None,
                };
                let dx = pos[0] - px;
                let dy = pos[1] - py;
                let near = dx.abs() <= 28.0 && dy.abs() <= 32.0;
                let can_approach = seek && (-96.0..=480.0).contains(&dx) && dy.abs() <= 128.0;
                (self.zone.contains(pos) && (near || can_approach))
                    .then_some(((id, action, can_approach.then_some(pos)), dx * dx + dy * dy))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(entrance, _)| entrance)
    }
}

fn write_position(mem: &mut Mem, player: u32, destination: [f32; 2]) -> Option<()> {
    // Change x/y only. Keep the previous position in sync so collision
    // never sweeps all the way from the old location. Leave z and its
    // motion untouched. Acquire the whole write range before changing it.
    let ram = mem.ram_mut(player.checked_add(POS as u32)?, SPEED + 8 - POS)?;
    for (i, value) in destination.into_iter().enumerate() {
        let axis = i * 4;
        for offset in [POS, PREV_POS] {
            let at = offset - POS + axis;
            ram[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        for offset in [POS_CHANGE, SPEED] {
            let at = offset - POS + axis;
            ram[at..at + 4].fill(0);
        }
    }
    Some(())
}

fn write_approach(mem: &mut Mem, player: u32, pos: [f32; 2]) -> Option<()> {
    // daPlBase_c's own pipe-start code also resets scalar run speed. A
    // normal jump or walk may otherwise carry the player past the opening.
    let controls = player.checked_add(SPEED_TARGET as u32)?;
    mem.ram(controls, FORWARD_SPEED_TARGET + 4 - SPEED_TARGET)?;
    write_position(mem, player, pos)?;
    mem.ram_mut(controls, 8)?.fill(0);
    mem.ram_mut(player.checked_add(FORWARD_SPEED as u32)?, 8)?
        .fill(0);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;

    const PLAYER: u32 = 0x8120_0000;
    const OTHER: u32 = PLAYER + 0x2000;
    const TARGET: u32 = OTHER + 0x2000;
    const BG: u32 = 0x8100_0000;
    const PLAYER_LINK: u32 = 0x8130_0000;

    fn put(mem: &mut Mem, addr: u32, value: u32) {
        mem.ram_mut(addr, 4)
            .unwrap()
            .copy_from_slice(&value.to_be_bytes());
    }

    fn actor(mem: &mut Mem, addr: u32, id: u32, kind: u8, x: f32, prev: u32, next: u32) {
        put(mem, addr, id);
        mem.ram_mut(addr + 0xa, 6)
            .unwrap()
            .copy_from_slice(&[1, 0, 0, 0, 2, 0]);
        mem.ram_mut(addr + KIND as u32, 1).unwrap()[0] = kind;
        put(mem, addr + POS as u32, x.to_bits());
        put(mem, addr + POS as u32 + 4, 100.0_f32.to_bits());
        put(mem, addr + NODE, prev);
        put(mem, addr + NODE + 4, next);
        put(mem, addr + NODE + 8, addr);
    }

    fn course() -> Mem {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, ACTOR_LIST, PLAYER + NODE);
        put(&mut mem, PLAYER_IDS, 10);
        put(&mut mem, PLAYER_IDS + 4, 11);
        put(&mut mem, IDS_BY_BUCKET + 8 * (10 & 7), PLAYER_LINK);
        put(&mut mem, PLAYER_LINK + 8, PLAYER);
        put(&mut mem, BACKGROUND, BG);
        for (i, v) in [0.0_f32, 1000.0, 300.0, 0.0].into_iter().enumerate() {
            put(&mut mem, BG + ZONE_OFFSET + i as u32 * 4, v.to_bits());
        }
        actor(&mut mem, PLAYER, 10, 1, 100.0, 0, OTHER + NODE);
        actor(&mut mem, OTHER, 11, 1, 130.0, PLAYER + NODE, TARGET + NODE);
        actor(&mut mem, TARGET, 12, 3, 160.0, OTHER + NODE, 0);
        put(&mut mem, PLAYER + PLAYER_FLAGS, 1);
        mem
    }

    #[test]
    fn disabled_creates_no_exerciser() {
        assert!(Exercise::enabled(false, false, false, None).is_none());
    }

    #[test]
    fn snaps_once_to_a_live_non_player_and_preserves_z() {
        let mut mem = course();
        let mut exercise = Exercise::default();
        let mut input = Input {
            buttons: button::ONE | button::DOWN,
            ..Input::default()
        };
        let x = PLAYER + POS as u32;
        put(&mut mem, x + 8, 77.0_f32.to_bits());
        exercise.before_field(&mut mem, 0, false, &mut input);
        assert!(exercise.visited.is_empty());
        assert_eq!(read_word(&mem, x), Some(100.0_f32.to_bits()));

        exercise.before_field(&mut mem, 1, true, &mut input);
        assert_eq!(exercise.visited.len(), 1);
        assert_eq!(input.buttons, button::DOWN);
        exercise.before_field(&mut mem, 3, true, &mut input);
        assert_eq!(input.buttons, button::DOWN | button::ONE);
        for offset in [POS, PREV_POS] {
            let pos = PLAYER + offset as u32;
            assert_eq!(read_word(&mem, pos), Some(148.0_f32.to_bits()));
            assert_eq!(read_word(&mem, pos + 4), Some(128.0_f32.to_bits()));
        }
        assert_eq!(read_word(&mem, x + 8), Some(77.0_f32.to_bits()));
        input = Input::default();
        exercise.before_field(&mut mem, 11, true, &mut input);
        assert_eq!(input.buttons, button::TWO);
        exercise.before_field(&mut mem, 19, true, &mut input);
        assert!(input.shake);
        exercise.before_field(&mut mem, 46, true, &mut Input::default());
        assert_eq!(exercise.visited.len(), 1);
        assert_eq!(exercise.sweeps, 1);
        assert_eq!(read_word(&mem, x), Some(388.0_f32.to_bits()));
    }

    #[test]
    fn rejects_null_unmapped_straddling_and_cyclic_actor_links() {
        let mut mem = course();
        let step = |mem: &mut Mem| {
            let mut exercise = Exercise::default();
            exercise.before_field(mem, 0, true, &mut Input::default());
            f32::from_bits(read_word(mem, PLAYER + POS as u32).unwrap())
        };
        for pointer in [0, u32::MAX, 0xcc00_0000, 0x817f_fffc] {
            put(&mut mem, ACTOR_LIST, pointer);
            assert_eq!(step(&mut mem), 100.0);
            put(&mut mem, ACTOR_LIST, PLAYER + NODE);
            put(&mut mem, BACKGROUND, pointer);
            assert_eq!(step(&mut mem), 100.0);
            put(&mut mem, BACKGROUND, BG);
        }
        put(&mut mem, ACTOR_LIST, PLAYER + NODE);
        put(&mut mem, TARGET + NODE + 4, PLAYER + NODE);
        assert_eq!(step(&mut mem), 100.0);
        put(&mut mem, TARGET + NODE + 4, 0);
        put(&mut mem, TARGET + POS as u32, f32::NAN.to_bits());
        assert_eq!(step(&mut mem), 340.0);
    }

    #[test]
    fn sweep_stops_at_the_right_margin() {
        let mut mem = course();
        let x = PLAYER + POS as u32;
        put(&mut mem, x, 900.0_f32.to_bits());
        let scene = Scene::read(&mem).unwrap();
        assert_eq!(scene.sweep(), Some([984.0, 108.0]));
        put(&mut mem, x, 984.0_f32.to_bits());
        let scene = Scene::read(&mem).unwrap();
        assert_eq!(scene.sweep(), None);
    }

    #[test]
    fn rescues_a_falling_player_but_never_writes_to_a_stale_slot() {
        let mut mem = course();
        let mut exercise = Exercise::default();
        let mut input = Input::default();
        exercise.before_field(&mut mem, 1, true, &mut input);
        let y = PLAYER + POS as u32 + 4;
        put(&mut mem, PLAYER + PLAYER_FLAGS, 0);
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-8.0_f32).to_bits());
        put(&mut mem, y, 25.0_f32.to_bits());
        exercise.before_field(&mut mem, 7, true, &mut input);
        assert_eq!(exercise.rescues, 1);
        assert_eq!(read_word(&mem, y), Some(100.0_f32.to_bits()));

        put(&mut mem, y, 15.0_f32.to_bits());
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-8.0_f32).to_bits());
        put(&mut mem, PLAYER_LINK + 8, u32::MAX);
        exercise.before_field(&mut mem, 8, true, &mut input);
        assert_eq!(exercise.rescues, 1);
        assert_eq!(read_word(&mem, y), Some(15.0_f32.to_bits()));

        exercise.course = Some(Course {
            world: 0,
            level: 0,
            area: None,
            entrance: None,
            guide: false,
            hint: None,
            title: false,
        });
        exercise.check_deaths(1);
        assert!(exercise.retrying);
        assert!(exercise.anchor.is_none());
        assert_eq!(exercise.visited.len(), 1);
        exercise.retrying = false;
        exercise.check_deaths(1);
        assert!(!exercise.retrying);
    }

    #[test]
    fn pit_rescue_cannot_loop_below_the_same_foothold() {
        let mut mem = course();
        let mut exercise = Exercise::default();
        let mut input = Input::default();
        let y = PLAYER + POS as u32 + 4;
        put(&mut mem, y, 20.0_f32.to_bits());
        exercise.before_field(&mut mem, 0, true, &mut input);

        put(&mut mem, PLAYER + PLAYER_FLAGS, 0);
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-3.0_f32).to_bits());
        put(&mut mem, y, 16.0_f32.to_bits());
        exercise.before_field(&mut mem, 1, true, &mut input);
        assert_eq!(exercise.rescues, 0);
        put(&mut mem, y, 3.0_f32.to_bits());
        exercise.before_field(&mut mem, 2, true, &mut input);
        assert_eq!(exercise.rescues, 1);

        put(&mut mem, PLAYER + PLAYER_FLAGS, 1);
        exercise.before_field(&mut mem, 16, true, &mut input);
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-3.0_f32).to_bits());
        put(&mut mem, y, 3.0_f32.to_bits());
        exercise.before_field(&mut mem, 22, true, &mut input);
        assert_eq!(exercise.rescues, 1);
        assert_eq!(read_word(&mem, y), Some(3.0_f32.to_bits()));
    }

    #[test]
    fn combat_cycles_all_forms_and_creates_a_world_down_edge() {
        let mut mem = course();
        let mut exercise = Exercise::enabled(true, true, false, None).unwrap();
        let mut input = Input::default();
        for (i, form) in [2, 6, 7, 5, 4, 3, 2].into_iter().enumerate() {
            let field = i as u64 * 90;
            assert_eq!(
                exercise.before_field(&mut mem, field, true, &mut input),
                Some((PLAYER, form))
            );
            exercise.finish_form(field, true);
        }
        assert_eq!(exercise.forms_applied, 7);
        input = Input {
            buttons: button::DOWN | button::TWO,
            ..Input::default()
        };
        pulse(&mut input, 20, true, Action::Actor);
        assert_eq!(input.buttons, button::LEFT);
        pulse(&mut input, 31, true, Action::Actor);
        assert_eq!(input.buttons, button::ONE);
        assert!(input.shake);
    }

    #[test]
    fn entrance_probe_checks_loaded_area_and_never_requests_a_scene() {
        let mut mem = course();
        let info = 0x8131_0000;
        let files = 0x8132_0000;
        let entries = 0x8133_0000;
        put(&mut mem, STAGE_INFO, info);
        put(&mut mem, COURSE_FILES, files);
        mem.ram_mut(info + COURSE_INDEX as u32 - 2, 3)
            .unwrap()
            .copy_from_slice(&[0, 2, 1]);
        let file = files + COURSE_FILE_SIZE;
        put(&mut mem, file + 8 + ENTRANCE_BLOCK * 4, entries);
        put(&mut mem, file + 0x78 + ENTRANCE_BLOCK * 4, 1);
        let row = mem.ram_mut(entries, ENTRANCE_SIZE).unwrap();
        row[0..4].copy_from_slice(&[0, 192, 0, 100]);
        row[8] = 7;
        row[0xb] = 3;
        put(&mut mem, PLAYER + POS as u32 + 4, (-108.0_f32).to_bits());
        put(&mut mem, BG + ZONE_OFFSET + 8, 0);
        put(&mut mem, BG + ZONE_OFFSET + 12, (-300.0_f32).to_bits());

        let key = area_key(&mem).unwrap();
        let scene = Scene::read(&mem).unwrap();
        assert_eq!(key, [0, 2, 1]);
        assert_eq!(scene.entrance(&mem, key, false, &BTreeSet::new()), None);
        let mut exercise = Exercise::enabled(true, false, true, None).unwrap();
        let mut input = Input::default();
        put(&mut mem, PLAYER + PLAYER_FLAGS, 0);
        exercise.before_field(&mut mem, 0, true, &mut input);
        assert_eq!(exercise.entrance_snaps, 0);
        put(&mut mem, PLAYER + PLAYER_FLAGS, 1);
        let mut exercise = Exercise::enabled(true, false, true, None).unwrap();
        exercise.before_field(&mut mem, 0, true, &mut input);
        exercise.before_field(&mut mem, 6, true, &mut input);
        assert_eq!(input.buttons, WORLD_DOWN);
        assert_eq!(exercise.entrance_snaps, 1);
        assert_eq!(exercise.entrances, BTreeSet::from([(key, 7)]));
        assert_eq!(
            read_word(&mem, PLAYER + POS as u32),
            Some(208.0_f32.to_bits())
        );
        assert_eq!(
            read_word(&mem, PLAYER + POS as u32 + 4),
            Some((-72.0_f32).to_bits())
        );
        assert_eq!(mem.read_u16(SCENE_REQUEST.va()).ok(), Some(0));
        assert_eq!(scene.entrance(&mem, key, true, &exercise.entrances), None);

        mem.ram_mut(entries + 0x11, 1).unwrap()[0] = 0x80;
        assert_eq!(scene.entrance(&mem, key, true, &BTreeSet::new()), None);
        put(&mut mem, file + 0x78 + ENTRANCE_BLOCK * 4, u32::MAX);
        assert_eq!(scene.entrance(&mem, key, true, &BTreeSet::new()), None);
    }

    #[test]
    fn entrance_preserves_a_running_pipe_demo_and_door_input_does_not_jump() {
        let mut mem = course();
        let player = Scene::read(&mem).unwrap().player;
        for flag in [0x2a, 0x5e, 0x7e] {
            let word = PLAYER + PLAYER_EVENT_FLAGS + flag / 32 * 4;
            put(&mut mem, word, 1 << (flag % 32));
            assert!(!entrance_control_available(&mem, &player));
            let mut exercise = Exercise::enabled(true, false, true, None).unwrap();
            exercise.before_field(&mut mem, 0, true, &mut Input::default());
            assert!(exercise.visited.is_empty());
            put(&mut mem, word, 0);
        }
        assert!(entrance_control_available(&mem, &player));
        let mut input = Input::default();
        pulse(&mut input, 8, false, Action::Door);
        assert_eq!(input.buttons, WORLD_UP);
        pulse(&mut input, 8, false, Action::Entrance(WORLD_UP));
        assert_eq!(input.buttons, WORLD_UP | button::TWO);
    }

    #[test]
    fn multiplayer_uses_only_joined_connected_slots_and_rotates_bubble_attempts() {
        let mut mem = course();
        let other_link = PLAYER_LINK + 0x20;
        put(&mut mem, IDS_BY_BUCKET + 8 * (11 & 7), other_link);
        put(&mut mem, other_link + 8, OTHER);
        let mut exercise = Exercise::enabled(true, false, false, Some(4)).unwrap();
        let mut inputs = [Input::default(); 4];
        inputs[1].connected = true;
        inputs[2].connected = true;
        inputs[2].buttons = button::PLUS;
        exercise.multiplayer_inputs(&mem, 75, &mut inputs);
        assert_eq!(inputs[1].buttons, button::A);
        assert_eq!(inputs[2].buttons, button::PLUS);
        assert_eq!(inputs[0], Input::default());
        assert_eq!(exercise.partner_fields, [1, 0, 0]);

        exercise.multiplayer_inputs(&mem, 195, &mut inputs);
        assert_eq!(inputs[1].buttons, WORLD_LEFT);
        inputs[1].connected = false;
        exercise.multiplayer_inputs(&mem, 315, &mut inputs);
        assert_eq!(exercise.partner_fields, [2, 0, 0]);

        let fourth = TARGET + 0x2000;
        actor(&mut mem, TARGET, 12, 1, 155.0, 0, 0);
        actor(&mut mem, fourth, 13, 1, 180.0, 0, 0);
        for (slot, player) in [(2, TARGET), (3, fourth)] {
            let id = 10 + slot;
            let link = PLAYER_LINK + 0x20 * slot;
            put(&mut mem, PLAYER_IDS + 4 * slot, id);
            put(&mut mem, IDS_BY_BUCKET + 8 * (id & 7), link);
            put(&mut mem, link + 8, player);
        }
        inputs[1].connected = true;
        inputs[3].connected = true;
        exercise.multiplayer_inputs(&mem, 184, &mut inputs);
        assert_eq!(inputs[2].buttons, button::PLUS | button::A);
        assert_eq!(inputs[3].buttons & button::A, 0);
        exercise.multiplayer_inputs(&mem, 293, &mut inputs);
        assert_eq!(inputs[3].buttons, button::A);
        assert_eq!(exercise.partner_fields, [4, 2, 2]);

        let mut two_players = Exercise::enabled(true, false, false, Some(2)).unwrap();
        let untouched = [inputs[2], inputs[3]];
        two_players.multiplayer_inputs(&mem, 293, &mut inputs);
        assert_eq!(inputs[2..], untouched);
        assert_eq!(two_players.partner_fields, [1, 0, 0]);
    }

    #[test]
    fn frontier_keeps_visited_actor_ids_local_to_each_area() {
        let mut mem = course();
        let scene = Scene::read(&mem).unwrap();
        let area = [0, 0, 0];
        let prior = BTreeSet::from([(area, 12)]);
        let actors = live_actors(&mem).unwrap();
        assert!(scene
            .destination(&actors, area, 100.0, &prior, false)
            .is_none());
        assert!(scene
            .destination(&actors, [0, 0, 1], 300.0, &prior, false)
            .is_none());
        put(&mut mem, TARGET + 8, 417 << 16 | 0x100);
        let actors = live_actors(&mem).unwrap();
        let dest = scene
            .destination(&actors, [0, 0, 1], 100.0, &prior, false)
            .unwrap();
        assert_eq!(dest.action, Action::Carry);
        let mut input = Input::default();
        pulse(&mut input, 7, false, dest.action);
        assert_eq!(input.buttons, button::ONE | WORLD_RIGHT);
        assert!(input.shake);
        pulse(&mut input, 28, false, dest.action);
        assert_eq!(input.buttons, WORLD_RIGHT);
        assert!(!input.shake);
    }
}
