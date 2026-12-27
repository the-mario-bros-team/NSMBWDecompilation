//! Fixed-tick state for original authored arena challenges.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaKind {
    Sentinel,
    Duelist,
    BridgeKeeper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaStrike {
    Stomp,
    Projectile,
    Chill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaObjective {
    Key,
    BridgeSwitch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaPhase {
    Intro,
    Guarded,
    Exposed,
    Recovery,
    Objective,
    Cleared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaEncounter {
    kind: ArenaKind,
    phase: ArenaPhase,
    health: u8,
    max_health: u8,
    world: u8,
    remaining: u16,
}

impl ArenaEncounter {
    pub fn for_world(world: u8, kind: ArenaKind) -> Option<Self> {
        (world < 8 || (world == 8 && kind == ArenaKind::BridgeKeeper)).then(|| {
            let max_health = (if kind == ArenaKind::BridgeKeeper {
                4
            } else {
                3
            }) + world / 3;
            Self {
                kind,
                phase: ArenaPhase::Intro,
                health: max_health,
                max_health,
                world,
                remaining: 16,
            }
        })
    }

    pub fn phase(self) -> ArenaPhase {
        self.phase
    }

    pub fn phase_ticks(self) -> u16 {
        self.remaining
    }

    pub fn health(self) -> (u8, u8) {
        (self.health, self.max_health)
    }

    pub fn objective(self) -> ArenaObjective {
        if self.kind == ArenaKind::BridgeKeeper {
            ArenaObjective::BridgeSwitch
        } else {
            ArenaObjective::Key
        }
    }

    fn enraged(self) -> bool {
        self.health * 2 <= self.max_health
    }

    fn guard_frames(self) -> u16 {
        24 - u16::from(self.world) - if self.enraged() { 6 } else { 0 }
    }

    pub fn tick(&mut self) {
        if self.remaining == 0 {
            return;
        }
        self.remaining -= 1;
        if self.remaining != 0 {
            return;
        }
        match self.phase {
            ArenaPhase::Intro | ArenaPhase::Recovery | ArenaPhase::Exposed => {
                self.phase = ArenaPhase::Guarded;
                self.remaining = self.guard_frames();
            }
            ArenaPhase::Guarded => {
                self.phase = ArenaPhase::Exposed;
                self.remaining = if self.enraged() { 22 } else { 32 };
            }
            ArenaPhase::Objective | ArenaPhase::Cleared => {}
        }
    }

    /// A successful strike opens a recovery window. Further strikes in the
    /// same or later recovery ticks have no effect.
    pub fn strike(&mut self, strike: ArenaStrike) -> bool {
        if self.phase != ArenaPhase::Exposed {
            return false;
        }
        let damage = if self.kind == ArenaKind::Duelist && strike == ArenaStrike::Stomp {
            2
        } else {
            1
        };
        self.health = self.health.saturating_sub(damage);
        if self.health == 0 {
            self.phase = ArenaPhase::Objective;
            self.remaining = 0;
        } else {
            self.phase = ArenaPhase::Recovery;
            self.remaining =
                18 + u16::from(self.world) * 2 + if strike == ArenaStrike::Chill { 12 } else { 0 };
        }
        true
    }

    pub fn activate(&mut self, objective: ArenaObjective) -> bool {
        if self.phase != ArenaPhase::Objective || objective != self.objective() {
            return false;
        }
        self.phase = ArenaPhase::Cleared;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chill_extends_recovery_before_the_multi_phase_objective() {
        let mut initial = ArenaEncounter::for_world(0, ArenaKind::Sentinel).unwrap();
        assert!(!initial.strike(ArenaStrike::Chill));
        while initial.phase() != ArenaPhase::Exposed {
            initial.tick();
        }
        let mut ordinary = initial;
        assert!(ordinary.strike(ArenaStrike::Projectile));
        assert!(initial.strike(ArenaStrike::Chill));
        for _ in 0..18 {
            initial.tick();
            ordinary.tick();
        }
        assert_eq!(ordinary.phase(), ArenaPhase::Guarded);
        assert_eq!(initial.phase(), ArenaPhase::Recovery);
        for _ in 0..12 {
            initial.tick();
        }
        assert_eq!(initial.phase(), ArenaPhase::Guarded);
        assert_eq!(initial.health(), ordinary.health());
    }
}
