//! Campaign rules over the supplied course roster, route graph, and save slot.

use crate::world::{CourseId, CourseUnlockGraph, UnlockEdge, WorldProgress};
use game_files::save::{Completion, CourseFlags, Slot};
use std::collections::BTreeMap;

pub const REGULAR_WORLDS: u8 = 8;
pub const STAR_ROAD_WORLD: u8 = 8;
pub const WORLD_STAR_COINS: u8 = 24;
pub const SUPER_GUIDE_DEATHS: u8 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProfileBadges {
    pub finale: bool,
    pub regular_exits: bool,
    pub regular_coins: bool,
    pub bonus_coins: bool,
    pub all_exits: bool,
    pub shiny: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseRole {
    Regular,
    Tower,
    Castle,
    Airship,
    StarRoad,
    Cannon,
    Ambush,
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
            if course.role == CourseRole::Cannon && (course.secret_exit || course.star_coins != 0) {
                return Err("cannon nodes cannot contain coins or a secret exit");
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

    /// A complete original course roster and progression graph.
    pub fn original() -> (Self, CourseUnlockGraph) {
        let id = |world, course| CourseId { world, course };
        let mut courses = Vec::new();
        let mut graph = CourseUnlockGraph::default();
        let mut route = |from, to, requires_secret| {
            graph.add(UnlockEdge {
                from,
                to,
                requires_secret,
            })
        };
        for world in 0..REGULAR_WORLDS {
            let node = |course| id(world, course);
            for index in 0..8 {
                courses.push(CampaignCourse {
                    id: node(index),
                    role: match index {
                        3 => CourseRole::Tower,
                        6 => CourseRole::Airship,
                        7 => CourseRole::Castle,
                        _ => CourseRole::Regular,
                    },
                    secret_exit: index == 1 && world + 2 < REGULAR_WORLDS,
                    star_coins: 7,
                });
            }
            for (from, to) in [
                (0, 1),
                (1, 2),
                (2, 9),
                (9, 3),
                (3, 4),
                (4, 5),
                (5, 6),
                (6, 7),
            ] {
                route(node(from), node(to), false);
            }
            courses.push(CampaignCourse {
                id: node(9),
                role: CourseRole::Ambush,
                secret_exit: false,
                star_coins: 0,
            });
            if world + 1 < REGULAR_WORLDS {
                route(node(7), id(world + 1, 0), false);
            }
            if world + 2 < REGULAR_WORLDS {
                courses.push(CampaignCourse {
                    id: node(8),
                    role: CourseRole::Cannon,
                    secret_exit: false,
                    star_coins: 0,
                });
                route(node(1), node(8), true);
                route(node(8), id(world + 2, 0), false);
            }
            courses.push(CampaignCourse {
                id: id(STAR_ROAD_WORLD, world),
                role: CourseRole::StarRoad,
                secret_exit: false,
                star_coins: 7,
            });
        }
        let campaign = Self::new(courses).expect("original campaign roster is complete");
        debug_assert!(campaign.validate_graph(&graph).is_ok());
        (campaign, graph)
    }

    /// Check that every authored route has usable endpoints and exit rules.
    pub fn validate_graph(&self, graph: &CourseUnlockGraph) -> Result<(), &'static str> {
        for edge in graph.edges() {
            let from = self
                .course(edge.from)
                .ok_or("route source is outside the campaign")?;
            let to = self
                .course(edge.to)
                .ok_or("route destination is outside the campaign")?;
            if from.id == to.id
                || to.role == CourseRole::StarRoad
                || (edge.requires_secret && !from.secret_exit)
            {
                return Err("invalid campaign route or exit");
            }
        }
        for id in self.cannons() {
            if self.cannon_destination(graph, id).is_none() {
                return Err("cannon needs a secret approach and one forward destination");
            }
        }
        Ok(())
    }

    pub fn cannons(&self) -> impl Iterator<Item = CourseId> + '_ {
        self.courses
            .values()
            .filter(|course| course.role == CourseRole::Cannon)
            .map(|course| course.id)
    }

    pub fn cannon_destination(&self, graph: &CourseUnlockGraph, id: CourseId) -> Option<CourseId> {
        if self.course(id)?.role != CourseRole::Cannon
            || !graph.edges().iter().any(|edge| {
                edge.to == id
                    && edge.requires_secret
                    && self
                        .course(edge.from)
                        .is_some_and(|source| source.secret_exit)
            })
        {
            return None;
        }
        let mut exits = graph.edges().iter().filter(|edge| edge.from == id);
        let edge = exits.next()?;
        (exits.next().is_none()
            && !edge.requires_secret
            && edge.to.world > id.world
            && edge.to.world < REGULAR_WORLDS
            && self.course(edge.to).is_some_and(|course| {
                !matches!(course.role, CourseRole::Cannon | CourseRole::Ambush)
            }))
        .then_some(edge.to)
    }

    pub fn badges(&self, slot: &Slot) -> ProfileBadges {
        let rank = self.completion_flags(slot);
        ProfileBadges {
            finale: rank & Completion::FINAL_BOSS != 0,
            regular_exits: rank & Completion::COMPLETE != 0,
            regular_coins: rank & Completion::ALL_REGULAR_COINS != 0,
            bonus_coins: rank & Completion::ALL_SPECIAL_COINS != 0,
            all_exits: rank & Completion::ALL_GOALS != 0,
            shiny: rank.count_ones() == 5
                && slot.completion.0 & Completion::SUPER_GUIDE_TRIGGERED == 0
                && self.courses.values().all(|course| {
                    Self::flags(slot, course.id).0
                        & (CourseFlags::GUIDE_NORMAL_EXIT | CourseFlags::GUIDE_SECRET_EXIT)
                        == 0
                }),
        }
    }

    pub fn courses(&self) -> impl Iterator<Item = CampaignCourse> + '_ {
        self.courses.values().copied()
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
