//! Native Yoshi mount, tongue, flutter and berry/egg state.
use crate::actor::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TongueState {
    Retracted,
    Extending,
    Holding,
    Retracting,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YoshiFood {
    Enemy,
    Berry,
    Shell,
    Fireball,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YoshiEvent {
    Mounted,
    Dismounted,
    Swallowed,
    Spat,
    Flutter,
    PowerEgg(u8),
    None,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Yoshi {
    pub mounted_player: Option<u8>,
    pub position: Vec3,
    pub tongue: TongueState,
    pub stomach: Option<YoshiFood>,
    pub berries: u8,
    pub flutter_frames: u8,
    pub velocity: Vec3,
}
impl Default for Yoshi {
    fn default() -> Self {
        Self {
            mounted_player: None,
            position: Vec3::ZERO,
            tongue: TongueState::Retracted,
            stomach: None,
            berries: 0,
            flutter_frames: 0,
            velocity: Vec3::ZERO,
        }
    }
}
impl Yoshi {
    pub fn mount(&mut self, player: u8) -> YoshiEvent {
        if self.mounted_player.is_none() {
            self.mounted_player = Some(player);
            YoshiEvent::Mounted
        } else {
            YoshiEvent::None
        }
    }
    pub fn dismount(&mut self) -> YoshiEvent {
        if self.mounted_player.take().is_some() {
            YoshiEvent::Dismounted
        } else {
            YoshiEvent::None
        }
    }
    pub fn tongue_start(&mut self) -> bool {
        if self.tongue == TongueState::Retracted {
            self.tongue = TongueState::Extending;
            true
        } else {
            false
        }
    }
    pub fn swallow(&mut self, food: YoshiFood) -> YoshiEvent {
        self.tongue = TongueState::Retracting;
        self.stomach = Some(food);
        if food == YoshiFood::Berry {
            self.berries = self.berries.saturating_add(1);
            if self.berries >= 5 {
                self.berries = 0;
                return YoshiEvent::PowerEgg(1);
            }
        }
        YoshiEvent::Swallowed
    }
    pub fn spit(&mut self) -> YoshiEvent {
        if self.stomach.take().is_some() {
            self.tongue = TongueState::Retracted;
            YoshiEvent::Spat
        } else {
            YoshiEvent::None
        }
    }
    pub fn flutter(&mut self, held: bool) -> YoshiEvent {
        if held {
            self.flutter_frames = self.flutter_frames.saturating_add(1).min(30);
            if self.flutter_frames == 0 {
                return YoshiEvent::None;
            }
            self.velocity.y = self.velocity.y.max(1.5);
            YoshiEvent::Flutter
        } else {
            self.flutter_frames = 0;
            YoshiEvent::None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mount_dismount_transitions() {
        let mut y = Yoshi::default();
        assert_eq!(y.mount(1), YoshiEvent::Mounted);
        assert_eq!(y.mount(2), YoshiEvent::None);
        assert_eq!(y.dismount(), YoshiEvent::Dismounted);
    }
    #[test]
    fn tongue_extends_and_swallow_retracts() {
        let mut y = Yoshi::default();
        assert!(y.tongue_start());
        assert_eq!(y.swallow(YoshiFood::Enemy), YoshiEvent::Swallowed);
        assert_eq!(y.tongue, TongueState::Retracting);
    }
    #[test]
    fn shell_can_be_spit() {
        let mut y = Yoshi::default();
        y.swallow(YoshiFood::Shell);
        assert_eq!(y.spit(), YoshiEvent::Spat);
        assert_eq!(y.stomach, None);
    }
    #[test]
    fn five_berries_make_egg() {
        let mut y = Yoshi::default();
        for _ in 0..4 {
            y.swallow(YoshiFood::Berry);
        }
        assert_eq!(y.swallow(YoshiFood::Berry), YoshiEvent::PowerEgg(1));
        assert_eq!(y.berries, 0);
    }
    #[test]
    fn flutter_gives_lift_with_cap() {
        let mut y = Yoshi::default();
        for _ in 0..31 {
            y.flutter(true);
        }
        assert_eq!(y.flutter_frames, 30);
        assert_eq!(y.velocity.y, 1.5);
    }
    #[test]
    fn fireball_can_be_spat() {
        let mut y = Yoshi::default();
        y.swallow(YoshiFood::Fireball);
        assert_eq!(y.spit(), YoshiEvent::Spat);
    }
}
