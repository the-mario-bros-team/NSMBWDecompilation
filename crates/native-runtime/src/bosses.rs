//! Shared native boss encounter phases and authored boss-specific triggers.
use crate::actor::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    Koopaling,
    BowserJr,
    Bowser,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossState {
    Intro,
    Combat,
    ShellSpin,
    WandAttack,
    Chase,
    Bridge,
    Defeated,
    WorldClear,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossEvent {
    Hit(u8),
    Projectile,
    BridgeAxe,
    ChaseStarted,
    Victory,
    WorldClear,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub kind: BossKind,
    pub state: BossState,
    pub hits: u8,
    pub position: Vec3,
    pub projectile: Option<Vec3>,
    pub axe_activated: bool,
    pub demo_triggered: bool,
}
impl Boss {
    pub fn new(kind: BossKind) -> Self {
        Self {
            kind,
            state: BossState::Intro,
            hits: 0,
            position: Vec3::ZERO,
            projectile: None,
            axe_activated: false,
            demo_triggered: false,
        }
    }
    pub fn start(&mut self) {
        self.state = if self.kind == BossKind::Bowser {
            BossState::Bridge
        } else {
            BossState::Combat
        };
    }
    pub fn stomp(&mut self) -> BossEvent {
        if !matches!(
            self.state,
            BossState::Combat | BossState::ShellSpin | BossState::Chase
        ) {
            return BossEvent::Hit(self.hits);
        }
        self.hits = self.hits.saturating_add(1);
        if self.hits == 2 && self.kind == BossKind::Koopaling {
            self.state = BossState::ShellSpin;
        }
        if self.hits >= 3 {
            self.state = BossState::Defeated;
            self.demo_triggered = true;
            BossEvent::Victory
        } else {
            BossEvent::Hit(self.hits)
        }
    }
    pub fn wand_attack(&mut self, velocity: Vec3) -> BossEvent {
        if self.kind != BossKind::Koopaling || self.state == BossState::Defeated {
            return BossEvent::Hit(self.hits);
        }
        self.state = BossState::WandAttack;
        self.projectile = Some(velocity);
        BossEvent::Projectile
    }
    pub fn clown_car_ram(&mut self) -> BossEvent {
        if self.kind != BossKind::BowserJr || self.state == BossState::Defeated {
            return BossEvent::Hit(self.hits);
        }
        self.state = BossState::Combat;
        self.hits = self.hits.saturating_add(1);
        if self.hits >= 3 {
            self.state = BossState::Defeated;
            self.demo_triggered = true;
            BossEvent::Victory
        } else {
            BossEvent::Hit(self.hits)
        }
    }
    pub fn bridge_axe(&mut self) -> BossEvent {
        if self.kind != BossKind::Bowser {
            return BossEvent::Hit(self.hits);
        }
        self.axe_activated = true;
        BossEvent::BridgeAxe
    }
    pub fn tick(&mut self) -> Option<BossEvent> {
        if self.kind == BossKind::Bowser && self.state == BossState::Bridge && self.axe_activated {
            self.state = BossState::Chase;
            return Some(BossEvent::ChaseStarted);
        }
        None
    }
    pub fn clear_world(&mut self) -> BossEvent {
        if self.state == BossState::Defeated && self.demo_triggered {
            self.state = BossState::WorldClear;
            BossEvent::WorldClear
        } else {
            BossEvent::Hit(self.hits)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn koopaling_defeats_after_three_stomps() {
        let mut b = Boss::new(BossKind::Koopaling);
        b.start();
        assert_eq!(b.stomp(), BossEvent::Hit(1));
        assert_eq!(b.stomp(), BossEvent::Hit(2));
        assert_eq!(b.state, BossState::ShellSpin);
        assert_eq!(b.stomp(), BossEvent::Victory);
    }
    #[test]
    fn koopaling_wand_emits_projectile() {
        let mut b = Boss::new(BossKind::Koopaling);
        b.start();
        assert_eq!(
            b.wand_attack(Vec3 {
                x: 2.,
                y: 3.,
                z: 0.
            }),
            BossEvent::Projectile
        );
        assert!(b.projectile.is_some());
    }
    #[test]
    fn clown_car_has_three_hit_encounter() {
        let mut b = Boss::new(BossKind::BowserJr);
        b.start();
        b.clown_car_ram();
        b.clown_car_ram();
        assert_eq!(b.clown_car_ram(), BossEvent::Victory);
    }
    #[test]
    fn bridge_axe_starts_bowser_chase() {
        let mut b = Boss::new(BossKind::Bowser);
        b.start();
        assert_eq!(b.bridge_axe(), BossEvent::BridgeAxe);
        assert_eq!(b.tick(), Some(BossEvent::ChaseStarted));
        assert_eq!(b.state, BossState::Chase);
    }
    #[test]
    fn victory_demo_makes_world_clear() {
        let mut b = Boss::new(BossKind::Koopaling);
        b.start();
        for _ in 0..3 {
            b.stomp();
        }
        assert_eq!(b.clear_world(), BossEvent::WorldClear);
    }
    #[test]
    fn intro_rejects_early_damage() {
        let mut b = Boss::new(BossKind::BowserJr);
        assert_eq!(b.stomp(), BossEvent::Hit(0));
    }
}
