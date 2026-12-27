//! Progression model over RouteInfo and a live save slot. Authored route
//! events span chains of K/F nodes. We treat ordinary and alternate events
//! as normal and secret exits, respectively. A shared segment opens for
//! any matching event. Unlisted segments are connectors. This models
//! persistent progress, without transient switch, ambush or demo state.

use crate::save::{CourseId, Exit, Slot};
use crate::worldmap::{self, CoinSlot, Group, Node, Point, Route, Section};
use crate::Error;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Vertex {
    pub section: usize,
    pub node: Node,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Start,
    Course(CourseId),
    ToadHouse(u8),
    Ambush,
    Cannon,
    Junction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gate {
    Start,
    Exit(CourseId, Exit),
    /// World 9 branches require every Star Coin in the corresponding world.
    AllCoins(u8),
}

#[derive(Debug)]
pub struct Edge {
    pub from: Vertex,
    pub to: Vertex,
    /// Index in the source section. None for paired pipe and link points.
    pub route: Option<usize>,
    pub gates: Vec<Gate>,
}

pub struct Graph {
    sections: Vec<Section>,
    worlds: Vec<u8>,
    points: BTreeMap<Vertex, usize>,
    adjacent: BTreeMap<Vertex, Vec<usize>>,
    edges: Vec<Edge>,
    courses: BTreeSet<CourseId>,
    coins: Vec<CoinSlot>,
}

fn course(world: u8, node: Node) -> Option<CourseId> {
    if node[..2] != [b'W', b'1' + world] {
        return None;
    }
    let stage = match (node[2], node[3]) {
        (b'0', n @ b'1'..=b'9') => n - b'1',
        (b'G', b'0') => 20,
        (b'T', b'0') => 21,
        (b'C', b'0') => 23,
        (b'A', b'0') => 37,
        _ => return None,
    };
    CourseId::new(world, stage).ok()
}

// Search only through intermediate nodes. Walking through another W node
// would assign this exit to routes beyond the next playable course.
fn reach(routes: &[Route], start: Node, reverse: bool) -> BTreeSet<Node> {
    let mut seen = BTreeSet::from([start]);
    let mut todo = vec![start];
    while let Some(node) = todo.pop() {
        for r in routes {
            let (from, to) = if reverse {
                (r.to, r.from)
            } else {
                (r.from, r.to)
            };
            if from == node && seen.insert(to) && to[0] != b'W' {
                todo.push(to);
            }
        }
    }
    seen
}

fn gates(world: u8, section: &Section) -> Result<Vec<Vec<Gate>>, Error> {
    let mut result = vec![Vec::new(); section.routes.len()];
    for point in &section.points {
        for (events, exit) in [
            (&point.events, Exit::Normal),
            (&point.alternate_events, Exit::Secret),
        ] {
            for event in events {
                let bytes = event.as_bytes();
                if bytes.len() != 9 || bytes[0] != b'R' {
                    continue;
                }
                let start = crate::array::<4>(bytes, 1);
                let end = crate::array::<4>(bytes, 5);
                let gate = if let Some(id) = course(world, point.name) {
                    Gate::Exit(id, exit)
                } else if let [b'W', b'9', b'0', n @ b'1'..=b'8'] = end {
                    Gate::AllCoins(n - b'1')
                } else {
                    Gate::Start
                };
                let forward = reach(&section.routes, start, false);
                let backward = reach(&section.routes, end, true);
                if !forward.contains(&end) {
                    return Err(Error(format!("{}: no route for {event}", section.name)));
                }
                for (r, choices) in section.routes.iter().zip(&mut result) {
                    if forward.contains(&r.from)
                        && backward.contains(&r.to)
                        && (r.from == start || r.from[0] != b'W')
                        && (r.to == end || r.to[0] != b'W')
                        && !choices.contains(&gate)
                    {
                        choices.push(gate);
                    }
                }
            }
        }
    }
    Ok(result)
}

impl Graph {
    pub fn parse(routes: Vec<u8>, coins: Vec<u8>) -> Result<Self, Error> {
        Self::new(worldmap::route_info(routes)?, worldmap::coin_order(coins)?)
    }

    pub fn new(sections: Vec<Section>, coins: Vec<CoinSlot>) -> Result<Self, Error> {
        let mut graph = Self {
            sections,
            coins,
            worlds: Vec::new(),
            points: BTreeMap::new(),
            adjacent: BTreeMap::new(),
            edges: Vec::new(),
            courses: BTreeSet::new(),
        };
        let mut links: BTreeMap<(u8, &str), Vec<Vertex>> = BTreeMap::new();
        let mut names = BTreeSet::new();
        for (section, s) in graph.sections.iter().enumerate() {
            let [b'W', digit @ b'1'..=b'9', ..] = s.name.as_bytes() else {
                return Err(Error(format!("bad section {}", s.name)));
            };
            if !names.insert(&s.name) {
                return Err(Error(format!("duplicate section {}", s.name)));
            }
            let world = *digit - b'1';
            graph.worlds.push(world);
            for (i, p) in s.points.iter().enumerate() {
                let at = Vertex {
                    section,
                    node: p.name,
                };
                if graph.points.insert(at, i).is_some() {
                    return Err(Error("duplicate map point".into()));
                }
                graph.adjacent.entry(at).or_default();
                if let Some(id) = course(world, p.name) {
                    graph.courses.insert(id);
                }
                for tag in ["dokan", "link1"] {
                    if p.tags.iter().any(|t| t == tag) {
                        links.entry((world, tag)).or_default().push(at);
                    }
                }
            }
            for (i, (r, choices)) in s.routes.iter().zip(gates(world, s)?).enumerate() {
                graph.edges.push(Edge {
                    from: Vertex {
                        section,
                        node: r.from,
                    },
                    to: Vertex {
                        section,
                        node: r.to,
                    },
                    route: Some(i),
                    gates: choices,
                });
            }
        }
        for ends in links.values() {
            if let &[from, to] = ends.as_slice() {
                graph.edges.push(Edge {
                    from,
                    to,
                    route: None,
                    gates: vec![],
                });
            }
        }
        for (i, e) in graph.edges.iter().enumerate() {
            graph.adjacent.entry(e.from).or_default().push(i);
            graph.adjacent.entry(e.to).or_default().push(i);
        }
        Ok(graph)
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
    pub fn coins(&self) -> &[CoinSlot] {
        &self.coins
    }

    pub fn vertex(&self, name: &str, node: Node) -> Option<Vertex> {
        let section = self.sections.iter().position(|s| s.name == name)?;
        let v = Vertex { section, node };
        self.adjacent.contains_key(&v).then_some(v)
    }

    pub fn point(&self, v: Vertex) -> Option<&Point> {
        self.sections
            .get(v.section)?
            .points
            .get(*self.points.get(&v)?)
    }

    pub fn kind(&self, v: Vertex) -> Option<Kind> {
        let world = *self.worlds.get(v.section)?;
        self.adjacent.get(&v)?;
        if let Some(id) = course(world, v.node) {
            return Some(Kind::Course(id));
        }
        if let Some(point) = self.point(v) {
            if point.tags.iter().any(|t| {
                matches!(
                    t.as_str(),
                    "kuribo2" | "trap1" | "Hbros1" | "Puku1" | "Pak1" | "Pak2" | "Pak3" | "Jug1"
                )
            }) {
                return Some(Kind::Ambush);
            }
        }
        Some(match v.node {
            [b'W', _, b'K', n @ b'0'..=b'9'] => Kind::ToadHouse(n - b'0'),
            [b'W', _, b'W', _] => Kind::Cannon,
            [b'W', _, b'S', _] => Kind::Start,
            _ => Kind::Junction,
        })
    }

    /// Empty and unused display keys have no corresponding playable node.
    pub fn coin_course(&self, index: usize) -> Option<CourseId> {
        let key = match self.coins.get(index)? {
            CoinSlot::Normal(k) | CoinSlot::Secret(k) => k,
            CoinSlot::Empty => return None,
        };
        let (w, k) = key.split_once('_')?;
        let world = w.parse::<u8>().ok()?.checked_sub(1)?;
        let stage = match k {
            "g1" => 20,
            "t1" => 21,
            "c1" => 23,
            "a1" => 37,
            _ => k.parse::<u8>().ok()?.checked_sub(1)?,
        };
        let id = CourseId::new(world, stage).ok()?;
        self.courses.contains(&id).then_some(id)
    }

    /// (collected, available) over unique playable courses, including
    /// courses missing from the display table. World is zero-based.
    pub fn star_coins(&self, slot: &Slot, world: Option<u8>) -> (u16, u16) {
        let mut counts = (0, 0);
        for &id in &self.courses {
            if world.is_some_and(|w| w != id.world()) {
                continue;
            }
            counts.0 += slot.course(id).star_coins().count_ones() as u16;
            counts.1 += 3;
        }
        counts
    }

    pub fn route(&self, edge: &Edge) -> Option<&Route> {
        self.sections
            .get(edge.from.section)?
            .routes
            .get(edge.route?)
    }

    /// None for group means the union of the authored A/B/C variants.
    pub fn unlocked(&self, edge: &Edge, slot: &Slot, group: Option<Group>) -> bool {
        let Some(&world) = self.worlds.get(edge.from.section) else {
            return false;
        };
        if slot.is_empty() || !slot.worlds[world as usize].unlocked() {
            return false;
        }
        if let (Some(route), Some(group)) = (self.route(edge), group) {
            if !route.groups.is_empty() && !route.groups.contains(&group) {
                return false;
            }
        }
        edge.gates.is_empty()
            || edge.gates.iter().any(|gate| match *gate {
                Gate::Start => true,
                Gate::AllCoins(w) => {
                    let (have, total) = self.star_coins(slot, Some(w));
                    total > 0 && have == total
                }
                Gate::Exit(id, exit) => {
                    slot.cleared(id, exit)
                        || slot.cleared(
                            id,
                            match exit {
                                Exit::Normal => Exit::GuideNormal,
                                Exit::Secret => Exit::GuideSecret,
                                other => other,
                            },
                        )
                }
            })
    }

    /// Fewest open segments, allowing backtracking. Both endpoints are included.
    pub fn path(
        &self,
        start: Vertex,
        goal: Vertex,
        slot: &Slot,
        group: Option<Group>,
    ) -> Option<Vec<Vertex>> {
        self.adjacent.get(&start)?;
        self.adjacent.get(&goal)?;
        if slot.is_empty() || !slot.worlds[self.worlds[start.section] as usize].unlocked() {
            return None;
        }
        let mut prev = BTreeMap::from([(start, start)]);
        let mut queue = VecDeque::from([start]);
        while let Some(at) = queue.pop_front() {
            if at == goal {
                let mut path = vec![at];
                let mut current = at;
                while current != start {
                    current = prev[&current];
                    path.push(current);
                }
                path.reverse();
                return Some(path);
            }
            for &i in &self.adjacent[&at] {
                let edge = &self.edges[i];
                let next = if at == edge.from { edge.to } else { edge.from };
                if !prev.contains_key(&next) && self.unlocked(edge, slot, group) {
                    prev.insert(next, at);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{Save, SIZE};
    use crate::worldmap::Terrain;

    fn slot() -> Slot {
        let mut data = vec![0; SIZE];
        data[..5].copy_from_slice(b"SMNE\x0e");
        data[0x69c..0x6a0].copy_from_slice(&0xbfb4_b64au32.to_be_bytes());
        for block in data[0x6a0..].as_chunks_mut::<0x980>().0 {
            block[0] = 14;
            block[0x97c..].copy_from_slice(&0x58a0_e274u32.to_be_bytes());
        }
        let [slot, _, _] = Save::parse(&data).unwrap().regular;
        slot
    }

    fn point(name: Node) -> Point {
        Point {
            name,
            number: 0,
            tags: vec![],
            events: vec![],
            alternate_events: vec![],
            related_points: vec![],
        }
    }

    fn route(from: Node, to: Node) -> Route {
        Route {
            from,
            to,
            terrain: Terrain::Road,
            groups: vec![],
        }
    }

    #[test]
    fn normal_and_secret_paths_have_separate_gates() {
        let mut p = point(*b"W101");
        p.events.push("RW101W102".into());
        p.alternate_events.push("RW101W1W0".into());
        let mut secret = route(*b"W101", *b"W1W0");
        secret.groups.push(Group::B);
        let section = Section {
            name: "W1".into(),
            points: vec![p, point(*b"W102"), point(*b"W1W0")],
            routes: vec![route(*b"W101", *b"K001"), route(*b"K001", *b"W102"), secret],
        };
        let graph = Graph::new(
            vec![section],
            vec![CoinSlot::Normal("1_1".into()), CoinSlot::Empty],
        )
        .unwrap();
        let a = graph.vertex("W1", *b"W101").unwrap();
        let b = graph.vertex("W1", *b"W102").unwrap();
        let c = graph.vertex("W1", *b"W1W0").unwrap();
        let mut save = slot();
        let id = graph.coin_course(0).unwrap();
        assert_eq!(graph.coin_course(1), None);
        save.set_cleared(id, Exit::Normal, true);
        assert!(graph.path(a, b, &save, None).is_none());
        save.worlds[0].set_unlocked(true);
        assert_eq!(graph.path(b, a, &save, None).unwrap().len(), 3);
        assert!(graph.path(a, c, &save, None).is_none());
        save.set_cleared(id, Exit::GuideSecret, true);
        assert!(graph.path(a, c, &save, Some(Group::A)).is_none());
        assert_eq!(graph.path(a, c, &save, Some(Group::B)).unwrap(), [a, c]);
        save.set_star_coins(id, 5).unwrap();
        assert_eq!(graph.star_coins(&save, None), (2, 6));
    }

    #[test]
    fn section_local_nodes_and_paired_links() {
        let section = |name: &str| {
            let mut p = point(*b"F001");
            p.tags.push("link1".into());
            Section {
                name: name.into(),
                points: vec![p],
                routes: vec![],
            }
        };
        let graph =
            Graph::new(vec![section("W3a"), section("W3b"), section("W4")], vec![]).unwrap();
        let a = graph.vertex("W3a", *b"F001").unwrap();
        let b = graph.vertex("W3b", *b"F001").unwrap();
        let c = graph.vertex("W4", *b"F001").unwrap();
        let mut save = slot();
        save.worlds[2].set_unlocked(true);
        save.worlds[3].set_unlocked(true);
        assert_eq!(graph.path(a, b, &save, None).unwrap(), [a, b]);
        assert!(graph.path(a, c, &save, None).is_none());
        let mut broken = section("W1");
        broken.points[0].events.push("RW101W102".into());
        assert!(Graph::new(vec![broken], vec![]).is_err());
    }

    #[test]
    fn retail_map_progression() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let dir = root.join("WorldMap");
        let graph = Graph::parse(
            std::fs::read(dir.join("RouteInfo.arc")).unwrap(),
            std::fs::read(dir.join("CollectionCoinCourseSort.arc")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            (
                graph.sections.len(),
                graph.points.len(),
                graph.adjacent.len()
            ),
            (10, 245, 628)
        );
        assert_eq!(graph.edges.len(), 646 + 3);
        assert_eq!(
            graph
                .edges
                .iter()
                .filter(|e| e
                    .gates
                    .iter()
                    .any(|g| matches!(g, Gate::Exit(_, Exit::Secret))))
                .count(),
            99
        );
        assert_eq!(graph.coins.len(), 96);
        assert_eq!(
            (0..96).filter(|&i| graph.coin_course(i).is_some()).count(),
            65
        );
        let kinds = |wanted: fn(Kind) -> bool| {
            graph
                .points
                .keys()
                .filter(|&&v| wanted(graph.kind(v).unwrap()))
                .count()
        };
        assert_eq!(kinds(|k| matches!(k, Kind::ToadHouse(_))), 24);
        assert_eq!(kinds(|k| k == Kind::Ambush), 34);
        let mut save = slot();
        save.worlds[0].set_unlocked(true);
        save.worlds[8].set_unlocked(true);
        let start = graph.vertex("W9", *b"W9S1").unwrap();
        let bonus = graph.vertex("W9", *b"W901").unwrap();
        assert!(graph.path(start, bonus, &save, None).is_none());
        for &id in &graph.courses {
            save.set_star_coins(id, 7).unwrap();
        }
        assert_eq!(graph.star_coins(&save, None), (231, 231));
        assert!(graph.path(start, bonus, &save, None).is_some());
        let a = graph.vertex("W1", *b"W103").unwrap();
        let cannon = graph.vertex("W1", *b"W1W0").unwrap();
        assert!(graph.path(a, cannon, &save, None).is_none());
        save.set_cleared(CourseId::new(0, 2).unwrap(), Exit::Secret, true);
        assert!(graph.path(a, cannon, &save, None).is_some());
    }
}
