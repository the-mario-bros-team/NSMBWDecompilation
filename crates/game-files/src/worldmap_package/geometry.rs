//! Static course-select geometry in each CS model's local coordinate system.
use super::{brres, BTreeMap, Error, Vertex, WorldMapPackage};
use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct MapLayout {
    positions: BTreeMap<Vertex, [f32; 3]>,
    segments: BTreeSet<(Vertex, Vertex)>,
}

impl WorldMapPackage {
    /// Build once and reuse across save changes. World 3's two sections have
    /// separate coordinate spaces even though they share a BRRES archive.
    pub fn map_layout(&self) -> Result<MapLayout, Error> {
        let mut layout = MapLayout::default();
        for number in 1..=9 {
            let world = self
                .world(number)
                .ok_or_else(|| Error(format!("missing world {number}")))?;
            let entries = brres::read(world.course_model)?;
            for section in world.sections {
                let name = format!("CS_{}", section.name);
                let model = entries
                    .iter()
                    .find_map(|entry| match &entry.body {
                        brres::Body::Model(model) if entry.resource.name == name.as_bytes() => {
                            Some(model)
                        }
                        _ => None,
                    })
                    .ok_or_else(|| Error(format!("missing map model {name}")))?;
                for (bone, joint) in model.bones.iter().zip(&model.joints) {
                    let Ok(node) = bone.name.try_into() else {
                        continue;
                    };
                    let Some(vertex) = self.graph.vertex(&section.name, node) else {
                        continue;
                    };
                    let pos = joint.position();
                    if !pos.iter().all(|f| f.is_finite())
                        || layout.positions.insert(vertex, pos).is_some()
                    {
                        return Err(Error(format!("invalid map joint {vertex:?}")));
                    }
                }
            }
        }
        for edge in self.graph.edges() {
            for v in [edge.from, edge.to] {
                if !layout.positions.contains_key(&v) {
                    return Err(Error(format!("missing map joint {v:?}")));
                }
            }
            if edge.route.is_some() {
                layout.segments.insert((edge.from, edge.to));
                layout.segments.insert((edge.to, edge.from));
            }
        }
        Ok(layout)
    }
}

impl MapLayout {
    pub fn position(&self, vertex: Vertex) -> Option<[f32; 3]> {
        self.positions.get(&vertex).copied()
    }

    /// Optional uniform Catmull-Rom interpolation for segment i of a graph
    /// path. The knots are retail bind positions. The interpolation and timing
    /// are presentation choices, independent of the game's animation code.
    /// Pipe and warp links break the curve and cannot be sampled.
    pub fn sample(&self, path: &[Vertex], i: usize, t: f32) -> Option<[f32; 3]> {
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let &a = path.get(i)?;
        let &b = path.get(i + 1)?;
        if !self.segments.contains(&(a, b)) {
            return None;
        }
        let p = self.position(a)?;
        let q = self.position(b)?;
        if t == 0.0 {
            return Some(p);
        }
        if t == 1.0 {
            return Some(q);
        }
        let before = i
            .checked_sub(1)
            .and_then(|j| path.get(j))
            .copied()
            .filter(|&v| self.segments.contains(&(v, a)))
            .and_then(|v| self.position(v));
        let after = path
            .get(i + 2)
            .copied()
            .filter(|&v| self.segments.contains(&(b, v)))
            .and_then(|v| self.position(v));
        Some(std::array::from_fn(|k| {
            let delta = q[k] - p[k];
            let m = before.map_or(delta, |v| 0.5 * (q[k] - v[k]));
            let n = after.map_or(delta, |v| 0.5 * (v[k] - p[k]));
            p[k] + t * (m + t * (3.0 * delta - 2.0 * m - n + t * (m + n - 2.0 * delta)))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_stops_at_transfers() {
        let [a, b, c, d] = [0, 1, 2, 3].map(|x| Vertex {
            section: 0,
            node: [x; 4],
        });
        let mut layout = MapLayout::default();
        for (v, x) in [(a, 0.), (b, 4.), (c, 12.), (d, 900.)] {
            layout.positions.insert(v, [x; 3]);
        }
        layout.segments.extend([(a, b), (b, c)]);
        let path = [a, b, c, d];
        assert_eq!(layout.sample(&path, 0, 0.5), Some([1.75; 3]));
        assert_eq!(layout.sample(&path, 1, 0.5), Some([7.75; 3]));
        assert_eq!(layout.sample(&path, 2, 0.5), None);
        assert_eq!(layout.sample(&path, usize::MAX, 0.5), None);
        assert_eq!(layout.sample(&path, 0, f32::NAN), None);
    }
}
