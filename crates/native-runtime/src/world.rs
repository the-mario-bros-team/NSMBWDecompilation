use game_files::{
    save::{Completion, CourseFlags, Slot},
    worldmap::{Group, Node, Section, Terrain},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CourseId {
    pub world: u8,
    pub course: u8,
}

impl CourseId {
    pub fn new(world: u8, course: u8) -> Option<Self> {
        (world < 10 && course < 42).then_some(Self { world, course })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgressEvent {
    pub course: CourseId,
    pub player: u8,
    pub normal_exit: bool,
    pub secret_exit: bool,
    pub star_coins: u8,
    pub award_lives: u8,
    pub award_score: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnlockEdge {
    pub from: CourseId,
    pub to: CourseId,
    pub requires_secret: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CourseUnlockGraph {
    edges: Vec<UnlockEdge>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToadHousePhase {
    #[default]
    Closed,
    Offering,
    Claimed,
}

/// One native reward interaction. The caller supplies the reward slot because
/// house-specific offer tables are game data/event policy, not encoded in a
/// save slot. A visit can award at most one item.
#[derive(Clone, Debug, Default)]
pub struct ToadHouseVisit {
    pub phase: ToadHousePhase,
}

impl ToadHouseVisit {
    pub fn open(&mut self) -> Result<(), &'static str> {
        if self.phase != ToadHousePhase::Closed {
            return Err("toad house visit is already active or claimed");
        }
        self.phase = ToadHousePhase::Offering;
        Ok(())
    }

    pub fn claim(
        &mut self,
        progress: &mut WorldProgress,
        item_slot: usize,
    ) -> Result<(), &'static str> {
        if self.phase != ToadHousePhase::Offering {
            return Err("toad house is not offering a reward");
        }
        progress.add_powerup(item_slot, 1)?;
        self.phase = ToadHousePhase::Claimed;
        Ok(())
    }
}

impl crate::snapshot::State for CourseUnlockGraph {
    fn write(&self, output: &mut Vec<u8>) {
        self.edges.write(output);
    }

    fn read(
        input: &mut crate::snapshot::Reader<'_>,
    ) -> Result<Self, crate::snapshot::SnapshotError> {
        let edges: Vec<UnlockEdge> = Vec::read(input)?;
        if edges.iter().any(|edge| {
            [edge.from, edge.to]
                .into_iter()
                .any(|id| CourseId::new(id.world, id.course).is_none())
        }) {
            return Err(crate::snapshot::SnapshotError::InvalidState(
                "invalid unlock edge",
            ));
        }
        Ok(Self { edges })
    }
}

impl CourseUnlockGraph {
    pub fn add(&mut self, edge: UnlockEdge) {
        if CourseId::new(edge.from.world, edge.from.course).is_some()
            && CourseId::new(edge.to.world, edge.to.course).is_some()
        {
            self.edges.push(edge);
        }
    }

    /// Builds progression edges from parsed route records after the caller
    /// maps authored nodes to save course indices. Route CSVs do not encode
    /// exit policy, so secret-route classification is explicit input.
    pub fn from_worldmap(
        sections: &[Section],
        course_nodes: &BTreeMap<(String, Node), CourseId>,
        secret_routes: &BTreeSet<(String, Node, Node)>,
    ) -> Self {
        let mut graph = Self::default();
        for section in sections {
            for route in &section.routes {
                let (Some(&from), Some(&to)) = (
                    course_nodes.get(&(section.name.clone(), route.from)),
                    course_nodes.get(&(section.name.clone(), route.to)),
                ) else {
                    continue;
                };
                graph.add(UnlockEdge {
                    from,
                    to,
                    requires_secret: secret_routes.contains(&(
                        section.name.clone(),
                        route.from,
                        route.to,
                    )),
                });
            }
        }
        graph
    }

    /// Validates explicit course and secret-exit bindings against loaded map data.
    pub fn checked_from_worldmap(
        sections: &[Section],
        course_nodes: &BTreeMap<(String, Node), CourseId>,
        secret_routes: &BTreeSet<(String, Node, Node)>,
    ) -> Result<Self, &'static str> {
        let map = MapNetwork::from_sections(sections);
        if course_nodes.iter().any(|((section, node), course)| {
            !map.contains_point(section, *node)
                || CourseId::new(course.world, course.course).is_none()
        }) {
            return Err("world map binding has an unknown point or invalid course");
        }
        if secret_routes.iter().any(|(section, from, to)| {
            map.route(section, *from, *to).is_none()
                || !course_nodes.contains_key(&(section.clone(), *from))
                || !course_nodes.contains_key(&(section.clone(), *to))
        }) {
            return Err("secret exit requires a map route with two bound courses");
        }
        Ok(Self::from_worldmap(sections, course_nodes, secret_routes))
    }

    pub fn edges(&self) -> &[UnlockEdge] {
        &self.edges
    }
}

#[derive(Clone, Debug)]
pub struct WorldProgress {
    pub slot: Slot,
    graph: CourseUnlockGraph,
}

impl WorldProgress {
    pub fn new(slot: Slot, graph: CourseUnlockGraph) -> Self {
        Self { slot, graph }
    }

    pub fn can_enter(&self, course: CourseId) -> bool {
        if CourseId::new(course.world, course.course).is_none() {
            return false;
        }
        let incoming: Vec<_> = self
            .graph
            .edges
            .iter()
            .filter(|edge| edge.to == course)
            .collect();
        if incoming.is_empty() {
            return course.world == 0 || self.slot.worlds[usize::from(course.world)].unlocked();
        }
        incoming.into_iter().any(|edge| {
            if edge.to != course {
                return false;
            }
            let flags =
                self.slot.courses[usize::from(edge.from.world)][usize::from(edge.from.course)].0;
            let required = if edge.requires_secret {
                CourseFlags::SECRET_EXIT
            } else {
                CourseFlags::NORMAL_EXIT
            };
            flags & required != 0
        })
    }

    pub fn complete(&mut self, event: ProgressEvent) -> Result<(), &'static str> {
        let Some(course) = CourseId::new(event.course.world, event.course.course) else {
            return Err("course index out of range");
        };
        if event.star_coins & !0x7 != 0 {
            return Err("star coin mask out of range");
        }
        if event.player >= 4 {
            return Err("player index out of range");
        }
        if !event.normal_exit && !event.secret_exit {
            return Err("completion requires an exit");
        }
        let flags = &mut self.slot.courses[usize::from(course.world)][usize::from(course.course)];
        if event.normal_exit {
            flags.0 |= CourseFlags::NORMAL_EXIT;
        }
        if event.secret_exit {
            flags.0 |= CourseFlags::SECRET_EXIT;
        }
        flags.set_star_coins(flags.star_coins() | event.star_coins);
        self.slot.completion.0 =
            (self.slot.completion.0 & !Completion::EMPTY) | Completion::COMPLETE;
        self.slot.score = self.slot.score.saturating_add(event.award_score);
        let lives = &mut self.slot.lives[usize::from(event.player)];
        *lives = lives.saturating_add(event.award_lives);
        self.unlock_reachable_worlds();
        Ok(())
    }

    pub fn unlock_reachable_worlds(&mut self) {
        loop {
            let mut changed = false;
            for edge in &self.graph.edges {
                if self.can_reach_edge(edge) {
                    let world = usize::from(edge.to.world);
                    if world < self.slot.worlds.len() && !self.slot.worlds[world].unlocked() {
                        self.slot.worlds[world].set_unlocked(true);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn can_reach_edge(&self, edge: &UnlockEdge) -> bool {
        if edge.from.world == 0 || self.slot.worlds[usize::from(edge.from.world)].unlocked() {
            let flags =
                self.slot.courses[usize::from(edge.from.world)][usize::from(edge.from.course)].0;
            let required = if edge.requires_secret {
                CourseFlags::SECRET_EXIT
            } else {
                CourseFlags::NORMAL_EXIT
            };
            flags & required != 0
        } else {
            false
        }
    }

    pub fn collected_star_coins(&self, world: u8) -> Option<u32> {
        let courses = self.slot.courses.get(usize::from(world))?;
        Some(
            courses
                .iter()
                .map(|flags| flags.star_coins().count_ones())
                .sum(),
        )
    }

    pub fn inventory(&self) -> &[u8; 7] {
        &self.slot.stock
    }

    pub fn add_powerup(&mut self, item: usize, count: u8) -> Result<(), &'static str> {
        let stock = self
            .slot
            .stock
            .get_mut(item)
            .ok_or("power-up inventory index out of range")?;
        *stock = stock.saturating_add(count);
        Ok(())
    }

    pub fn add_coins(&mut self, player: usize, count: u8) -> Result<(), &'static str> {
        let coins = self
            .slot
            .coins
            .get_mut(player)
            .ok_or("player index out of range")?;
        *coins = coins.saturating_add(count);
        Ok(())
    }

    pub fn add_lives(&mut self, player: usize, count: u8) -> Result<(), &'static str> {
        let lives = self
            .slot
            .lives
            .get_mut(player)
            .ok_or("player index out of range")?;
        *lives = lives.saturating_add(count);
        Ok(())
    }

    pub fn add_score(&mut self, amount: u32) {
        self.slot.score = self.slot.score.saturating_add(amount);
    }
    pub fn lives(&self) -> &[u8; 4] {
        &self.slot.lives
    }
    pub fn coins(&self) -> &[u8; 4] {
        &self.slot.coins
    }
    pub fn score(&self) -> u32 {
        self.slot.score
    }
}

/// Parsed world-map route topology. This models authored route edges; game
/// event scripts still decide when a route is enabled.
#[derive(Clone, Debug, Default)]
pub struct MapNetwork {
    routes: BTreeMap<(String, Node, Node), (Terrain, Vec<Group>)>,
    points: BTreeSet<(String, Node)>,
}

impl MapNetwork {
    pub fn from_sections(sections: &[Section]) -> Self {
        let mut map = Self::default();
        for section in sections {
            map.points.extend(
                section
                    .points
                    .iter()
                    .map(|point| (section.name.clone(), point.name)),
            );
            for route in &section.routes {
                map.routes.insert(
                    (section.name.clone(), route.from, route.to),
                    (route.terrain, route.groups.clone()),
                );
            }
        }
        map
    }

    pub fn contains_point(&self, section: &str, node: Node) -> bool {
        self.points.contains(&(section.to_owned(), node))
    }
    pub fn route(&self, section: &str, from: Node, to: Node) -> Option<(Terrain, &[Group])> {
        self.routes
            .get(&(section.to_owned(), from, to))
            .map(|(terrain, groups)| (*terrain, groups.as_slice()))
    }
    pub fn routes_from(
        &self,
        section: &str,
        from: Node,
    ) -> impl Iterator<Item = (Node, Terrain)> + '_ {
        let section = section.to_owned();
        self.routes
            .iter()
            .filter_map(move |((name, start, end), (terrain, _))| {
                (name == &section && *start == from).then_some((*end, *terrain))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_keys_reject_physical_padding_rows() {
        assert!(CourseId::new(8, 41).is_some());
        assert!(CourseId::new(9, 42).is_none());
    }

    #[test]
    fn map_network_preserves_authored_route_terrain_and_group() {
        let sections = vec![Section {
            name: "W1".into(),
            points: vec![game_files::worldmap::Point {
                number: 0,
                name: *b"A001",
                tags: vec![],
                related_points: vec![],
                events: vec![],
                alternate_events: vec![],
            }],
            routes: vec![game_files::worldmap::Route {
                from: *b"A001",
                to: *b"B001",
                terrain: Terrain::Road,
                groups: vec![Group::A],
            }],
        }];
        let network = MapNetwork::from_sections(&sections);
        assert!(network.contains_point("W1", *b"A001"));
        assert_eq!(
            network.route("W1", *b"A001", *b"B001").unwrap().0,
            Terrain::Road
        );
        assert!(network
            .routes_from("W1", *b"A001")
            .any(|(to, _)| to == *b"B001"));
        let nodes = BTreeMap::from([
            (
                ("W1".to_owned(), *b"A001"),
                CourseId {
                    world: 0,
                    course: 0,
                },
            ),
            (
                ("W1".to_owned(), *b"B001"),
                CourseId {
                    world: 1,
                    course: 0,
                },
            ),
        ]);
        let graph = CourseUnlockGraph::from_worldmap(
            &sections,
            &nodes,
            &BTreeSet::from([("W1".to_owned(), *b"A001", *b"B001")]),
        );
        assert!(graph.edges()[0].requires_secret);
    }
}
