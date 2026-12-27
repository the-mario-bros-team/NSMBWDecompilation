//! Native enemy, hazard and collectible state machines.
use crate::actor::{Aabb, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Goomba,
    Koopa,
    BulletBill,
    PiranhaPlant,
    Firebar,
    Spinner,
    StarCoin,
    RedCoinRing,
    PSwitch,
    PowBlock,
    Checkpoint,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyState {
    Walking,
    Turned,
    Shell,
    ShellMoving,
    Emerging,
    Retreating,
    Active,
    Collected,
    Triggered,
    Activated,
    Defeated,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub state: EnemyState,
    pub position: Vec3,
    pub velocity: Vec3,
    pub timer: u16,
    pub facing: i8,
    pub hits: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyEvent {
    Stomped,
    ShellKicked,
    Combo(u8),
    Coin,
    Switch,
    Checkpoint,
    Damage,
    Defeated,
}
impl Enemy {
    pub fn new(kind: EnemyKind, position: Vec3) -> Self {
        Self {
            kind,
            state: EnemyState::Walking,
            position,
            velocity: Vec3 {
                x: -1.,
                y: 0.,
                z: 0.,
            },
            timer: 0,
            facing: -1,
            hits: 0,
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.timer > 0 {
            self.timer -= 1;
        }
        match self.state {
            EnemyState::Walking => {
                self.position.x += self.velocity.x * dt;
                if self.timer == 0 {
                    self.facing = -self.facing;
                    self.velocity.x = f32::from(self.facing);
                    self.timer = 90;
                }
            }
            EnemyState::ShellMoving => self.position.x += self.velocity.x * dt,
            EnemyState::Emerging => {
                if self.timer == 0 {
                    self.state = EnemyState::Active;
                    self.timer = 120;
                }
            }
            EnemyState::Retreating => {
                if self.timer == 0 {
                    self.state = EnemyState::Emerging;
                    self.timer = 60;
                }
            }
            _ => {}
        }
    }
    pub fn stomp(&mut self) -> EnemyEvent {
        match self.kind {
            EnemyKind::Goomba
                if self.state == EnemyState::Walking || self.state == EnemyState::Turned =>
            {
                self.state = EnemyState::Defeated;
                EnemyEvent::Stomped
            }
            EnemyKind::Koopa => {
                self.state = EnemyState::Shell;
                self.velocity = Vec3::ZERO;
                EnemyEvent::Stomped
            }
            EnemyKind::BulletBill => {
                self.state = EnemyState::Defeated;
                EnemyEvent::Stomped
            }
            EnemyKind::StarCoin | EnemyKind::RedCoinRing => self.collect(),
            EnemyKind::PSwitch | EnemyKind::PowBlock => self.trigger(),
            EnemyKind::Checkpoint => {
                self.state = EnemyState::Activated;
                EnemyEvent::Checkpoint
            }
            _ => EnemyEvent::Damage,
        }
    }
    pub fn kick_shell(&mut self, direction: i8) -> EnemyEvent {
        if self.kind == EnemyKind::Koopa && self.state == EnemyState::Shell {
            self.state = EnemyState::ShellMoving;
            self.velocity.x = f32::from(direction.clamp(-1, 1)) * 8.;
            EnemyEvent::ShellKicked
        } else if self.state == EnemyState::ShellMoving {
            self.hits = self.hits.saturating_add(1);
            EnemyEvent::Combo(self.hits)
        } else {
            EnemyEvent::Damage
        }
    }
    pub fn collect(&mut self) -> EnemyEvent {
        if matches!(self.kind, EnemyKind::StarCoin | EnemyKind::RedCoinRing)
            && self.state != EnemyState::Collected
        {
            self.state = EnemyState::Collected;
            EnemyEvent::Coin
        } else {
            EnemyEvent::Damage
        }
    }
    pub fn trigger(&mut self) -> EnemyEvent {
        if matches!(self.kind, EnemyKind::PSwitch | EnemyKind::PowBlock)
            && self.state != EnemyState::Triggered
        {
            self.state = EnemyState::Triggered;
            EnemyEvent::Switch
        } else {
            EnemyEvent::Damage
        }
    }
    pub fn bounds(&self) -> Aabb {
        Aabb::around(
            self.position,
            Vec3 {
                x: 8.,
                y: 8.,
                z: 8.,
            },
        )
    }
    pub fn launch_bullet(&mut self, direction: i8, speed: f32) -> bool {
        if self.kind != EnemyKind::BulletBill {
            return false;
        }
        self.state = EnemyState::Active;
        self.velocity.x = speed.abs() * f32::from(direction.clamp(-1, 1));
        true
    }
    pub fn retreat(&mut self) -> bool {
        if self.kind != EnemyKind::PiranhaPlant {
            return false;
        }
        self.state = EnemyState::Retreating;
        self.timer = 60;
        true
    }
    pub fn hazard_active(&self, tick: u64) -> bool {
        match self.kind {
            EnemyKind::Firebar => tick % 120 < 90,
            EnemyKind::Spinner => tick % 60 < 30,
            _ => false,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn enemy(k: EnemyKind) -> Enemy {
        Enemy::new(k, Vec3::ZERO)
    }
    #[test]
    fn goomba_stomp_defeats() {
        let mut e = enemy(EnemyKind::Goomba);
        assert_eq!(e.stomp(), EnemyEvent::Stomped);
        assert_eq!(e.state, EnemyState::Defeated);
    }
    #[test]
    fn koopa_stomp_then_kick() {
        let mut e = enemy(EnemyKind::Koopa);
        assert_eq!(e.stomp(), EnemyEvent::Stomped);
        assert_eq!(e.kick_shell(1), EnemyEvent::ShellKicked);
        assert_eq!(e.state, EnemyState::ShellMoving);
    }
    #[test]
    fn shell_combo_counts_hits() {
        let mut e = enemy(EnemyKind::Koopa);
        e.state = EnemyState::ShellMoving;
        assert_eq!(e.kick_shell(-1), EnemyEvent::Combo(1));
    }
    #[test]
    fn piranha_emerges_after_timer() {
        let mut e = enemy(EnemyKind::PiranhaPlant);
        e.state = EnemyState::Emerging;
        e.tick(1.);
        assert_eq!(e.state, EnemyState::Active);
    }
    #[test]
    fn collectibles_and_switches_are_one_shot() {
        let mut c = enemy(EnemyKind::StarCoin);
        assert_eq!(c.collect(), EnemyEvent::Coin);
        assert_eq!(c.collect(), EnemyEvent::Damage);
        let mut s = enemy(EnemyKind::PowBlock);
        assert_eq!(s.trigger(), EnemyEvent::Switch);
    }
    #[test]
    fn bullet_launcher_sets_native_velocity() {
        let mut e = enemy(EnemyKind::BulletBill);
        assert!(e.launch_bullet(-1, 5.));
        assert_eq!(e.velocity.x, -5.);
    }
    #[test]
    fn hazards_have_deterministic_active_windows() {
        let e = enemy(EnemyKind::Spinner);
        assert!(e.hazard_active(10));
        assert!(!e.hazard_active(40));
    }
}
