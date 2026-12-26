//! The tables in `WorldMap/RouteInfo.arc` and `WorldMap/CollectionCoinCourseSort.arc`.
//! Point numbers are local to each point/route pair (world 3 has two pairs).
//! Route endpoints name model nodes, including intermediate nodes with no point row.

use crate::{archive_files, csv, Error};
use std::collections::BTreeMap;

pub type Node = [u8; 4];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub number: u8,
    pub name: Node,
    pub tags: Vec<String>,
    pub related_points: Vec<Node>,
    /// These lists include object names as well as route names.
    pub events: Vec<String>,
    pub alternate_events: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Road,
    Jump,
    Sand,
    RopeLadder,
    Quicksand,
    Snow,
    Slope,
    Ice,
    IceSlope,
    Wood,
    Ladder,
    Dirt,
    RightLadder,
    LeftLadder,
    RockLadder,
    Vine,
}

impl Terrain {
    // Match the Shift-JIS labels directly. All the other columns are ASCII.
    fn parse(label: &[u8]) -> Result<Self, Error> {
        Ok(match label {
            b"\x93\xb9" => Self::Road,
            b"\x83W\x83\x83\x83\x93\x83v" => Self::Jump,
            b"\x8d\xbb" => Self::Sand,
            b"\x82\xcd\x82\xb5\x82\xb2\x93\xea" => Self::RopeLadder,
            b"\x97\xac\x8d\xbb" => Self::Quicksand,
            b"\x90\xe1" => Self::Snow,
            b"\x8d\xe2" => Self::Slope,
            b"\x95X" => Self::Ice,
            b"\x95X\x8d\xe2" => Self::IceSlope,
            b"\x96\xd8" => Self::Wood,
            b"\x82\xcd\x82\xb5\x82\xb2" => Self::Ladder,
            b"\x93y" => Self::Dirt,
            b"\x82\xcd\x82\xb5\x82\xb2\x89E" => Self::RightLadder,
            b"\x82\xcd\x82\xb5\x82\xb2\x8d\xb6" => Self::LeftLadder,
            b"\x82\xcd\x82\xb5\x82\xb2\x8a\xe2" => Self::RockLadder,
            b"\x83c\x83^" => Self::Vine,
            _ => return Err(Error(format!("unknown terrain {label:02x?}"))),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    A,
    B,
    C,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The two halves of the route name after its leading R.
    pub from: Node,
    pub to: Node,
    pub terrain: Terrain,
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Table suffix, e.g. W1, W2a, W3a or W3b.
    pub name: String,
    pub points: Vec<Point>,
    /// In file order, including repeated routes in W5.
    pub routes: Vec<Route>,
}

fn node(bytes: &[u8]) -> Result<Node, Error> {
    if !bytes.iter().all(u8::is_ascii_alphanumeric) {
        return Err(Error("invalid node name".into()));
    }
    bytes
        .try_into()
        .map_err(|_| Error("expected four-byte node name".into()))
}

fn list<T>(cell: &[u8], parse: fn(&[u8]) -> Result<T, Error>) -> Result<Vec<T>, Error> {
    if cell.is_empty() {
        return Ok(Vec::new());
    }
    cell.split(|&b| b == b',').map(parse).collect()
}

fn token(bytes: &[u8]) -> Result<String, Error> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_alphanumeric) {
        return Err(Error("invalid tag or event".into()));
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

fn point(row: &[Vec<u8>], index: usize) -> Result<Point, Error> {
    let [number, name, tags, related, events, a, b, alternate, c] = row else {
        return Err(Error("expected nine point fields".into()));
    };
    if index > u8::MAX as usize || number.as_slice() != index.to_string().as_bytes() {
        return Err(Error(format!("expected point number {index}")));
    }
    if !a.is_empty() || !b.is_empty() || !c.is_empty() {
        return Err(Error("unexpected data in reserved point fields".into()));
    }
    Ok(Point {
        number: index as u8,
        name: node(name)?,
        tags: list(tags, token)?,
        related_points: list(related, node)?,
        events: list(events, token)?,
        alternate_events: list(alternate, token)?,
    })
}

fn route(row: &[Vec<u8>], _: usize) -> Result<Route, Error> {
    let [name, terrain, groups] = row else {
        return Err(Error("expected three route fields".into()));
    };
    if name.len() != 9 || name[0] != b'R' {
        return Err(Error("invalid route name".into()));
    }
    Ok(Route {
        from: node(&name[1..5])?,
        to: node(&name[5..])?,
        terrain: Terrain::parse(terrain)?,
        groups: list(groups, |group| match group {
            b"A" => Ok(Group::A),
            b"B" => Ok(Group::B),
            b"C" => Ok(Group::C),
            _ => Err(Error("unknown route group".into())),
        })?,
    })
}

fn table<T>(
    path: &str,
    data: &[u8],
    parse: fn(&[Vec<u8>], usize) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    let rows = csv::parse(data);
    if rows.is_empty() {
        return Err(Error(format!("{path}: empty table")));
    }
    rows.iter()
        .enumerate()
        .map(|(i, row)| parse(row, i).map_err(|e| Error(format!("{path}:{}: {e}", i + 1))))
        .collect()
}

/// Read all point/route pairs of `RouteInfo.arc`, sorted by section name.
pub fn route_info(archive: Vec<u8>) -> Result<Vec<Section>, Error> {
    let mut points = BTreeMap::new();
    let mut routes = BTreeMap::new();
    for (path, data) in archive_files(archive)? {
        let path = path.trim_start_matches("./");
        let Some((world, file)) = path.split_once('/') else {
            continue;
        };
        let Some(stem) = file.strip_suffix(".csv") else {
            continue;
        };
        let Some(name) = stem
            .strip_prefix("point")
            .or_else(|| stem.strip_prefix("route"))
        else {
            continue;
        };
        if !matches!(world.as_bytes(), [b'W', b'1'..=b'9'])
            || !matches!(name.strip_prefix(world), Some("" | "a" | "b"))
        {
            return Err(Error(format!("invalid map table path {path}")));
        }
        let duplicate = if stem.starts_with("point") {
            points
                .insert(name.to_owned(), table(path, &data, point)?)
                .is_some()
        } else {
            routes
                .insert(name.to_owned(), table(path, &data, route)?)
                .is_some()
        };
        if duplicate {
            return Err(Error(format!("duplicate table {path}")));
        }
    }
    let mut sections = Vec::new();
    for (name, points) in points {
        let routes = routes
            .remove(&name)
            .ok_or_else(|| Error(format!("{name}: missing routes")))?;
        sections.push(Section {
            name,
            points,
            routes,
        });
    }
    if let Some(name) = routes.keys().next() {
        return Err(Error(format!("{name}: missing points")));
    }
    if sections.is_empty() {
        return Err(Error("no world map tables".into()));
    }
    Ok(sections)
}

/// A slot in the collection coin screen, with its authored course key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoinSlot {
    Empty,
    Normal(String),
    Secret(String),
}

/// Read CollectionCoinCourseSort.arc. Worlds 1 through 8 each occupy twelve
/// consecutive slots, including the empty ones.
pub fn coin_order(archive: Vec<u8>) -> Result<Vec<CoinSlot>, Error> {
    const PATH: &str = "CollectionCoinCourseSort/collection_coin_course_sort.csv";
    let mut files = archive_files(archive)?
        .into_iter()
        .filter(|(path, _)| path.trim_start_matches("./") == PATH);
    let (_, data) = files
        .next()
        .ok_or_else(|| Error(format!("missing {PATH}")))?;
    if files.next().is_some() {
        return Err(Error(format!("duplicate {PATH}")));
    }
    let mut rows = csv::parse(&data);
    let end = rows.pop().ok_or_else(|| Error("empty coin order".into()))?;
    if !matches!(end.as_slice(), [cell] if cell.as_slice() == b"end") || rows.len() != 8 * 12 {
        return Err(Error("expected 96 coin slots followed by end".into()));
    }
    let mut slots = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let bad = || Error(format!("{PATH}:{}: invalid coin slot", i + 1));
        let [index, key, kind] = row.as_slice() else {
            return Err(bad());
        };
        if index.as_slice() != i.to_string().as_bytes() {
            return Err(bad());
        }
        if key.as_slice() == b"null" && kind.as_slice() == b"null" {
            slots.push(CoinSlot::Empty);
            continue;
        }
        let world = b'1' + (i / 12) as u8;
        let suffix = key.strip_prefix(&[world, b'_']).ok_or_else(bad)?;
        if suffix.is_empty() || !suffix.iter().all(u8::is_ascii_alphanumeric) {
            return Err(bad());
        }
        let key = String::from_utf8_lossy(key).into_owned();
        slots.push(match kind.as_slice() {
            b"normal" => CoinSlot::Normal(key),
            b"secret" => CoinSlot::Secret(key),
            _ => return Err(bad()),
        });
    }
    Ok(slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Raw U8 with a root, one directory and the supplied file nodes.
    fn archive(dir: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
        let count = files.len() + 2;
        let mut names = vec![0];
        let mut add_name = |name: &str| {
            let offset = names.len() as u32;
            names.extend_from_slice(name.as_bytes());
            names.push(0);
            offset
        };
        let directory = add_name(dir);
        let offsets: Vec<_> = files.iter().map(|(name, _)| add_name(name)).collect();
        let size = count * 12 + names.len();
        let data_start = (32 + size).next_multiple_of(32);
        let mut bytes = Vec::new();
        for word in [0x55aa382d, 32, size as u32, data_start as u32, 0, 0, 0, 0] {
            bytes.extend_from_slice(&word.to_be_bytes());
        }
        let mut node = |name: u32, start: usize, len: usize| {
            bytes.extend_from_slice(&name.to_be_bytes());
            bytes.extend_from_slice(&(start as u32).to_be_bytes());
            bytes.extend_from_slice(&(len as u32).to_be_bytes());
        };
        node(1 << 24, 0, count);
        node(1 << 24 | directory, 0, count);
        let mut start = data_start;
        for ((_, data), offset) in files.iter().zip(offsets) {
            node(offset, start, data.len());
            start += data.len().next_multiple_of(32);
        }
        bytes.extend_from_slice(&names);
        bytes.resize(data_start, 0);
        for (_, data) in files {
            bytes.extend_from_slice(data);
            bytes.resize(bytes.len().next_multiple_of(32), 0);
        }
        bytes
    }

    const POINT: &[u8] = b"0,W304,\"scroll,stop\",W304,\"RIce2,RW304W3C0\",,,RIce1,\r\n";
    const ROUTE: &[u8] = b"RW304W3C0,\x95\x58\x8d\xe2,\"A,C\"\r\n";

    #[test]
    fn pairs_by_suffix_and_keeps_lists_and_duplicate_routes() {
        let twice = [ROUTE, ROUTE].concat();
        let data = archive(
            "W3",
            &[
                ("routeW3b.csv", &twice),
                ("pointW3a.csv", POINT),
                ("pointW3b.csv", POINT),
                ("routeW3a.csv", b"RW304F001,\x93\xb9,"),
            ],
        );
        let sections = route_info(data).unwrap();
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].name, "W3a");
        assert_eq!(sections[0].routes[0].terrain, Terrain::Road);
        let section = &sections[1];
        assert_eq!(section.name, "W3b");
        let point = &section.points[0];
        assert_eq!(point.name, *b"W304");
        assert_eq!(point.tags, ["scroll", "stop"]);
        assert_eq!(point.related_points, [*b"W304"]);
        assert_eq!(point.events, ["RIce2", "RW304W3C0"]);
        assert_eq!(point.alternate_events, ["RIce1"]);
        let expected = Route {
            from: *b"W304",
            to: *b"W3C0",
            terrain: Terrain::IceSlope,
            groups: vec![Group::A, Group::C],
        };
        assert_eq!(section.routes, [expected.clone(), expected]);
    }

    #[test]
    fn rejects_missing_mismatched_and_duplicate_tables() {
        let p = ("pointW3a.csv", POINT);
        let r = ("routeW3a.csv", ROUTE);
        assert!(route_info(vec![]).is_err());
        assert!(route_info(archive("W3", &[])).is_err());
        assert!(route_info(archive("W3", &[p])).is_err());
        assert!(route_info(archive("W3", &[r])).is_err());
        assert!(route_info(archive("W3", &[p, ("routeW3b.csv", ROUTE)])).is_err());
        assert!(route_info(archive("W3", &[p, p, r])).is_err());
        assert!(route_info(archive("W2", &[p, r])).is_err());
    }

    #[test]
    fn rejects_malformed_rows_with_location() {
        let bad_points: &[&[u8]] = &[
            b"",
            b"0,W101",
            b"2,W101,,,,,,,",
            b"0,W1,,,,,,,",
            b"0,W101,,bad,,,,,",
            b"0,W101,,,,x,,,",
            b"0,W101,\"stop,\",,,,,,",
        ];
        for data in bad_points {
            assert!(table("points", data, point).is_err(), "{data:?}");
        }
        let bad_routes: &[&[u8]] = &[
            b"R,\x93\xb9,",
            b"XW304W3C0,\x93\xb9,",
            b"RW304W3C0,?,",
            b"RW304W3C0,\x93\xb9,D",
            b"RW304W3C0,\x93\xb9",
        ];
        for data in bad_routes {
            let bytes = [ROUTE, *data].concat();
            let err = table("routes", &bytes, route).unwrap_err();
            assert!(err.0.starts_with("routes:2:"), "{err}");
        }
    }

    fn coins(data: &str) -> Result<Vec<CoinSlot>, Error> {
        coin_order(archive(
            "CollectionCoinCourseSort",
            &[("collection_coin_course_sort.csv", data.as_bytes())],
        ))
    }

    #[test]
    fn coin_slots_preserve_padding_and_require_the_terminator() {
        let mut data = String::from("0,1_1,normal\n1,1_a1,secret\n");
        for i in 2..96 {
            data.push_str(&format!("{i},null,null\n"));
        }
        assert!(coins(&data).is_err());
        data.push_str("end");
        let slots = coins(&data).unwrap();
        assert_eq!(slots.len(), 96);
        assert_eq!(slots[0], CoinSlot::Normal("1_1".into()));
        assert_eq!(slots[1], CoinSlot::Secret("1_a1".into()));
        assert_eq!(slots[95], CoinSlot::Empty);
        for invalid in [
            "1,1_1,normal",
            "0,2_1,normal",
            "0,null,secret",
            "0,1_1,null",
        ] {
            assert!(coins(&data.replace("0,1_1,normal", invalid)).is_err());
        }
        assert!(coins(&data.replace("95,null,null\n", "")).is_err());
    }

    #[test]
    fn retail_world_maps() {
        let Some(root) = std::env::var_os("NSMBW_EXTRACT") else {
            return;
        };
        let root = std::path::PathBuf::from(root);
        let dir = [root.join("DATA/files"), root.join("files"), root]
            .into_iter()
            .map(|path| path.join("WorldMap"))
            .find(|path| {
                path.join("RouteInfo.arc").is_file()
                    && path.join("CollectionCoinCourseSort.arc").is_file()
            });
        let Some(dir) = dir else { return };
        let sections = route_info(std::fs::read(dir.join("RouteInfo.arc")).unwrap()).unwrap();
        assert_eq!(sections.len(), 10);
        assert_eq!(sections.iter().map(|s| s.points.len()).sum::<usize>(), 245);
        assert_eq!(sections.iter().map(|s| s.routes.len()).sum::<usize>(), 646);
        assert_eq!(sections[0].points[0].name, *b"W1S0");
        let slots =
            coin_order(std::fs::read(dir.join("CollectionCoinCourseSort.arc")).unwrap()).unwrap();
        assert_eq!(
            slots
                .iter()
                .filter(|s| matches!(s, CoinSlot::Secret(_)))
                .count(),
            6
        );
        assert_eq!(
            slots
                .iter()
                .filter(|s| matches!(s, CoinSlot::Empty))
                .count(),
            16
        );
    }
}
