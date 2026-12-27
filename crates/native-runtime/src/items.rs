//! Block contents and projectile simulation.
use crate::{
    actor::{Aabb, Vec3},
    player::PowerUp,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Question,
    Brick,
    CoinBlock,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Mushroom,
    FireFlower,
    IceFlower,
    Propeller,
    Penguin,
    Mini,
    Star,
    OneUp,
    Coin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockEvent {
    Spawn(ItemKind),
    Shattered,
    Coin,
    Empty,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: BlockKind,
    pub hits: u8,
    pub contents: ItemKind,
    pub used: bool,
}
impl Block {
    pub fn bump(&mut self, super_form: bool) -> BlockEvent {
        if self.used {
            return BlockEvent::Empty;
        }
        self.hits = self.hits.saturating_add(1);
        if self.kind == BlockKind::Brick && super_form {
            self.used = true;
            return BlockEvent::Shattered;
        }
        self.used = true;
        if self.contents == ItemKind::Coin {
            BlockEvent::Coin
        } else {
            BlockEvent::Spawn(self.contents)
        }
    }
}
impl ItemKind {
    pub fn power(self) -> Option<PowerUp> {
        Some(match self {
            Self::Mushroom => PowerUp::Super,
            Self::FireFlower => PowerUp::Fire,
            Self::IceFlower => PowerUp::Ice,
            Self::Propeller => PowerUp::Propeller,
            Self::Penguin => PowerUp::Penguin,
            Self::Mini => PowerUp::Mini,
            Self::Star => return None,
            Self::OneUp | Self::Coin => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    Fireball,
    Iceball,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub kind: ProjectileKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub active: bool,
}
impl Projectile {
    pub fn tick(&mut self, dt: f32, hit: bool) -> bool {
        if !self.active {
            return false;
        }
        self.position.x += self.velocity.x * dt;
        self.velocity.y -= 0.25 * dt;
        self.position.y += self.velocity.y * dt;
        if hit {
            self.active = false;
            true
        } else {
            false
        }
    }
    pub fn hits(&self, b: Aabb) -> bool {
        Aabb::around(
            self.position,
            Vec3 {
                x: 3.,
                y: 3.,
                z: 3.,
            },
        )
        .intersects(b)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComboScore {
    pub streak: u8,
    pub score: u32,
    pub lives: u8,
}
impl ComboScore {
    pub fn award(&mut self) {
        self.streak = self.streak.saturating_add(1);
        if self.streak >= 8 {
            self.lives = self.lives.saturating_add(1);
            self.streak = 0;
        } else {
            self.score = self.score.saturating_add(200 * u32::from(self.streak));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn question_block_spawns_once() {
        let mut b = Block {
            kind: BlockKind::Question,
            hits: 0,
            contents: ItemKind::FireFlower,
            used: false,
        };
        assert_eq!(b.bump(false), BlockEvent::Spawn(ItemKind::FireFlower));
        assert_eq!(b.bump(false), BlockEvent::Empty);
    }
    #[test]
    fn super_breaks_brick() {
        let mut b = Block {
            kind: BlockKind::Brick,
            hits: 0,
            contents: ItemKind::Coin,
            used: false,
        };
        assert_eq!(b.bump(true), BlockEvent::Shattered);
    }
    #[test]
    fn item_power_mapping() {
        assert_eq!(ItemKind::Penguin.power(), Some(PowerUp::Penguin));
        assert_eq!(ItemKind::Star.power(), None);
    }
    #[test]
    fn projectile_moves_and_hits() {
        let mut p = Projectile {
            kind: ProjectileKind::Fireball,
            position: Vec3::ZERO,
            velocity: Vec3 {
                x: 2.,
                y: 1.,
                z: 0.,
            },
            active: true,
        };
        assert!(p.tick(1., true));
        assert!(!p.active);
    }
    #[test]
    fn combo_awards_extra_life() {
        let mut c = ComboScore::default();
        for _ in 0..8 {
            c.award();
        }
        assert_eq!(c.lives, 1);
        assert_eq!(c.streak, 0);
    }
}
