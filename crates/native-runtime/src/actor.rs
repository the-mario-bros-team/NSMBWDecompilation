use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub fn translated(self, delta: Self) -> Self {
        Self {
            x: self.x + delta.x,
            y: self.y + delta.y,
            z: self.z + delta.z,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn around(center: Vec3, half: Vec3) -> Self {
        Self {
            min: Vec3 {
                x: center.x - half.x,
                y: center.y - half.y,
                z: center.z - half.z,
            },
            max: Vec3 {
                x: center.x + half.x,
                y: center.y + half.y,
                z: center.z + half.z,
            },
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProfileId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Player,
    Enemy,
    Object,
    Effect,
    Profile(ProfileId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifecycle {
    PendingCreate,
    Active,
    PendingDelete,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Actor {
    pub id: ActorId,
    pub kind: ActorKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extent: Vec3,
    pub parent: Option<ActorId>,
    pub children: Vec<ActorId>,
    pub lifecycle: Lifecycle,
    pub execute_count: u64,
}

impl Actor {
    pub fn bounds(&self) -> Aabb {
        Aabb::around(self.position, self.half_extent)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorPhase {
    Create(ActorId),
    Execute(ActorId),
    Draw(ActorId),
    Delete(ActorId),
}

#[derive(Default)]
pub struct ActorRegistry {
    next_id: u64,
    actors: BTreeMap<ActorId, Actor>,
}

crate::snapshot::state_fields!(ActorRegistry { next_id, actors });

impl ActorRegistry {
    pub(crate) fn last_serial(&self) -> u64 {
        self.next_id
    }

    pub(crate) fn reserve_after(&mut self, serial: u64) {
        self.next_id = self.next_id.max(serial);
    }

    pub fn spawn(
        &mut self,
        kind: ActorKind,
        position: Vec3,
        half_extent: Vec3,
        parent: Option<ActorId>,
    ) -> ActorId {
        self.next_id += 1;
        let id = ActorId(self.next_id);
        let actor = Actor {
            id,
            kind,
            position,
            velocity: Vec3::ZERO,
            half_extent,
            parent,
            children: Vec::new(),
            lifecycle: Lifecycle::PendingCreate,
            execute_count: 0,
        };
        self.actors.insert(id, actor);
        if let Some(parent_id) = parent {
            if let Some(parent_actor) = self.actors.get_mut(&parent_id) {
                parent_actor.children.push(id);
            } else if let Some(child) = self.actors.get_mut(&id) {
                child.parent = None;
            }
        }
        id
    }

    pub fn get(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }
    pub fn get_mut(&mut self, id: ActorId) -> Option<&mut Actor> {
        self.actors.get_mut(&id)
    }
    pub fn iter(&self) -> impl Iterator<Item = &Actor> {
        self.actors.values()
    }
    pub fn len(&self) -> usize {
        self.actors.len()
    }
    pub fn is_empty(&self) -> bool {
        self.actors.is_empty()
    }

    /// Runs create before execute and advances active actors by one fixed step.
    /// BTreeMap order gives stable actor ordering independent of insertion hash.
    pub fn tick(&mut self, dt_seconds: f32) -> Vec<ActorPhase> {
        let mut phases = Vec::new();
        let ids: Vec<_> = self.actors.keys().copied().collect();
        for id in &ids {
            if let Some(actor) = self.actors.get_mut(id) {
                if actor.lifecycle == Lifecycle::PendingCreate {
                    actor.lifecycle = Lifecycle::Active;
                    phases.push(ActorPhase::Create(*id));
                }
            }
        }
        for id in ids {
            if let Some(actor) = self.actors.get_mut(&id) {
                if actor.lifecycle == Lifecycle::Active {
                    actor.position = actor.position.translated(Vec3 {
                        x: actor.velocity.x * dt_seconds,
                        y: actor.velocity.y * dt_seconds,
                        z: actor.velocity.z * dt_seconds,
                    });
                    actor.execute_count += 1;
                    phases.push(ActorPhase::Execute(id));
                }
            }
        }
        phases
    }

    pub fn draw_phase(&self) -> Vec<ActorPhase> {
        self.actors
            .values()
            .filter(|a| a.lifecycle == Lifecycle::Active)
            .map(|a| ActorPhase::Draw(a.id))
            .collect()
    }

    pub fn request_delete(&mut self, id: ActorId) -> bool {
        if let Some(actor) = self.actors.get_mut(&id) {
            actor.lifecycle = Lifecycle::PendingDelete;
            true
        } else {
            false
        }
    }

    /// Deletes marked actors and their descendants in stable id order.
    pub fn flush_deletes(&mut self) -> Vec<ActorPhase> {
        let mut doomed = Vec::new();
        for actor in self.actors.values() {
            if actor.lifecycle == Lifecycle::PendingDelete {
                let mut pending = vec![actor.id];
                while let Some(id) = pending.pop() {
                    if doomed.contains(&id) {
                        continue;
                    }
                    if let Some(child) = self.actors.get(&id) {
                        pending.extend(child.children.iter().copied());
                    }
                    doomed.push(id);
                }
            }
        }
        doomed.sort();
        doomed.dedup();
        let mut phases = Vec::new();
        for id in doomed {
            if self.actors.remove(&id).is_some() {
                phases.push(ActorPhase::Delete(id));
            }
        }
        let live: BTreeSet<_> = self.actors.keys().copied().collect();
        for actor in self.actors.values_mut() {
            actor.children.retain(|id| live.contains(id));
        }
        phases
    }

    pub fn contacts(&self, area: Aabb) -> Vec<ActorId> {
        self.actors
            .values()
            .filter(|actor| actor.lifecycle == Lifecycle::Active && actor.bounds().intersects(area))
            .map(|actor| actor.id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_order_is_deterministic_and_deletes_children() {
        let mut registry = ActorRegistry::default();
        let root = registry.spawn(
            ActorKind::Player,
            Vec3::ZERO,
            Vec3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            },
            None,
        );
        let child = registry.spawn(
            ActorKind::Effect,
            Vec3 {
                x: 1.5,
                y: 0.0,
                z: 0.0,
            },
            Vec3::ZERO,
            Some(root),
        );
        assert_eq!(
            registry.tick(1.0 / 60.0),
            vec![
                ActorPhase::Create(root),
                ActorPhase::Create(child),
                ActorPhase::Execute(root),
                ActorPhase::Execute(child)
            ]
        );
        assert_eq!(
            registry.contacts(Aabb::around(
                Vec3::ZERO,
                Vec3 {
                    x: 2.0,
                    y: 2.0,
                    z: 2.0
                }
            )),
            vec![root, child]
        );
        assert!(registry.request_delete(root));
        assert_eq!(
            registry.flush_deletes(),
            vec![ActorPhase::Delete(root), ActorPhase::Delete(child)]
        );
        assert!(registry.is_empty());
    }
}
