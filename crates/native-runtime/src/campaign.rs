//! Campaign rules over the supplied course roster, route graph, and save slot.

use crate::world::{CourseId, CourseUnlockGraph, WorldProgress};
use game_files::save::{Completion, CourseFlags, Slot};
use std::collections::BTreeMap;

pub const REGULAR_WORLDS: u8 = 8;
pub const STAR_ROAD_WORLD: u8 = 8;
pub const WORLD_STAR_COINS: u8 = 24;
pub const SUPER_GUIDE_DEATHS: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseRole {
    Regular,
    Tower,
    Castle,
    Airship,
    StarRoad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignCourse {
    pub id: CourseId,
    pub role: CourseRole,
    pub secret_exit: bool,
    /// Bit mask of Star Coins placed in this course.
    pub star_coins: u8,
}

/// Courses use zero-based save indices. Star Road course indices 0–7
/// correspond to regular worlds 0–7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Campaign {
    pub(crate) courses: BTreeMap<CourseId, CampaignCourse>,
}

impl Campaign {
    pub fn new(courses: impl IntoIterator<Item = CampaignCourse>) -> Result<Self, &'static str> {
        let mut roster = BTreeMap::new();
        let mut coins = [0u32; REGULAR_WORLDS as usize];
        let mut castles = [0u8; REGULAR_WORLDS as usize];
        for course in courses {
            let id = course.id;
            if CourseId::new(id.world, id.course).is_none() || course.star_coins & !7 != 0 {
                return Err("invalid campaign course or Star Coin mask");
            }
            match (id.world, course.role) {
                (0..REGULAR_WORLDS, CourseRole::StarRoad) => {
                    return Err("Star Road courses belong in world 9");
                }
                (0..REGULAR_WORLDS, role) => {
                    coins[usize::from(id.world)] += course.star_coins.count_ones();
                    castles[usize::from(id.world)] += u8::from(role == CourseRole::Castle);
                }
                (STAR_ROAD_WORLD, CourseRole::StarRoad)
                    if id.course < REGULAR_WORLDS && course.star_coins == 7 => {}
                _ => return Err("invalid Star Road course"),
            }
            if roster.insert(id, course).is_some() {
                return Err("duplicate campaign course");
            }
        }
        for world in 0..REGULAR_WORLDS {
            if coins[usize::from(world)] != u32::from(WORLD_STAR_COINS)
                || castles[usize::from(world)] != 1
                || !roster.contains_key(&CourseId {
                    world: STAR_ROAD_WORLD,
                    course: world,
                })
            {
                return Err(
                    "each regular world needs 24 Star Coins, a castle, and a Star Road course",
                );
            }
        }
        Ok(Self { courses: roster })
    }

    pub fn course(&self, id: CourseId) -> Option<&CampaignCourse> {
        self.courses.get(&id)
    }

    pub fn world_star_coins(&self, slot: &Slot, world: u8) -> Option<u32> {
        (world <= STAR_ROAD_WORLD).then(|| {
            self.courses
                .values()
                .filter(|course| course.id.world == world)
                .map(|course| {
                    (Self::flags(slot, course.id).star_coins() & course.star_coins).count_ones()
                })
                .sum()
        })
    }

    pub fn can_enter(&self, slot: &Slot, graph: &CourseUnlockGraph, id: CourseId) -> bool {
        match self.course(id).map(|course| course.role) {
            Some(CourseRole::StarRoad) => self.star_road_unlocked(slot, id.course),
            Some(_) => WorldProgress::new(slot.clone(), graph.clone()).can_enter(id),
            None => false,
        }
    }

    pub fn star_road_unlocked(&self, slot: &Slot, world: u8) -> bool {
        world < REGULAR_WORLDS
            && self.final_castle_cleared(slot)
            && self.world_star_coins(slot, world) == Some(u32::from(WORLD_STAR_COINS))
    }

    pub fn completion_rank(&self, slot: &Slot) -> u8 {
        self.completion_flags(slot).count_ones() as u8
    }

    pub fn super_guide_available(&self, slot: &Slot, id: CourseId) -> bool {
        self.course(id).is_some() && Self::deaths(slot, id) >= SUPER_GUIDE_DEATHS
    }

    pub(crate) fn record_death(&self, slot: &mut Slot, id: CourseId) -> Result<bool, &'static str> {
        self.course(id).ok_or("course is outside the campaign")?;
        let deaths = &mut slot.deaths[usize::from(id.world)][usize::from(id.course)];
        *deaths = deaths.saturating_add(1);
        let unlocked = *deaths >= SUPER_GUIDE_DEATHS;
        if unlocked {
            slot.completion.0 |= Completion::SUPER_GUIDE_TRIGGERED;
        }
        Ok(unlocked)
    }

    pub(crate) fn update_completion(&self, slot: &mut Slot) {
        const RANK_MASK: u8 = Completion::FINAL_BOSS
            | Completion::ALL_GOALS
            | Completion::ALL_REGULAR_COINS
            | Completion::ALL_SPECIAL_COINS
            | Completion::COMPLETE;
        slot.completion.0 =
            (slot.completion.0 & !(RANK_MASK | Completion::EMPTY)) | self.completion_flags(slot);
        let star_road = (0..REGULAR_WORLDS).any(|world| self.star_road_unlocked(slot, world));
        slot.worlds[usize::from(STAR_ROAD_WORLD)].set_unlocked(star_road);
    }

    fn flags(slot: &Slot, id: CourseId) -> CourseFlags {
        slot.courses[usize::from(id.world)][usize::from(id.course)]
    }

    fn deaths(slot: &Slot, id: CourseId) -> u8 {
        slot.deaths[usize::from(id.world)][usize::from(id.course)]
    }

    fn final_castle_cleared(&self, slot: &Slot) -> bool {
        self.courses.values().any(|course| {
            course.id.world == REGULAR_WORLDS - 1
                && course.role == CourseRole::Castle
                && Self::flags(slot, course.id).0 & CourseFlags::NORMAL_EXIT != 0
        })
    }

    fn completion_flags(&self, slot: &Slot) -> u8 {
        let mut rank = 0;
        if self.final_castle_cleared(slot) {
            rank |= Completion::FINAL_BOSS;
        }
        let has_coins = |course: &CampaignCourse| {
            Self::flags(slot, course.id).star_coins() & course.star_coins == course.star_coins
        };
        let has_normal = |course: &CampaignCourse| {
            Self::flags(slot, course.id).0 & CourseFlags::NORMAL_EXIT != 0
        };
        let regular = || {
            self.courses
                .values()
                .filter(|c| c.role != CourseRole::StarRoad)
        };
        if regular().all(has_normal) {
            rank |= Completion::COMPLETE;
        }
        if regular().all(has_coins) {
            rank |= Completion::ALL_REGULAR_COINS;
        }
        if self
            .courses
            .values()
            .filter(|c| c.role == CourseRole::StarRoad)
            .all(has_coins)
        {
            rank |= Completion::ALL_SPECIAL_COINS;
        }
        if self.courses.values().all(|course| {
            has_normal(course)
                && (!course.secret_exit
                    || Self::flags(slot, course.id).0 & CourseFlags::SECRET_EXIT != 0)
        }) {
            rank |= Completion::ALL_GOALS;
        }
        rank
    }
}
