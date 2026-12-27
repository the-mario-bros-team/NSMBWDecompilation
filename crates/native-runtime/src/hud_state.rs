//! Native HUD values advanced at the stage's fixed update cadence.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudState {
    pub timer_seconds: u32,
    pub lives: u8,
    pub coins: u16,
    pub score: u32,
    pub star_coins: u8,
    pub timer_frames: u8,
    pub hurry_up: bool,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            timer_seconds: 300,
            lives: 5,
            coins: 0,
            score: 0,
            star_coins: 0,
            timer_frames: 0,
            hurry_up: false,
        }
    }
}

impl HudState {
    pub fn tick(&mut self) -> bool {
        if self.timer_seconds == 0 {
            return false;
        }
        self.timer_frames += 1;
        if self.timer_frames == 60 {
            self.timer_frames = 0;
            self.timer_seconds -= 1;
            if self.timer_seconds == 100 {
                self.hurry_up = true;
            }
            return true;
        }
        false
    }
    pub fn collect_coin(&mut self) -> bool {
        self.coins = self.coins.saturating_add(1);
        self.score = self.score.saturating_add(100);
        if self.coins >= 100 {
            self.coins -= 100;
            self.lives = self.lives.saturating_add(1);
            true
        } else {
            false
        }
    }
    pub fn add_star_coin(&mut self) {
        self.star_coins = self.star_coins.saturating_add(1).min(3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_counts_at_sixty_ticks_and_sets_hurry() {
        let mut h = HudState {
            timer_seconds: 101,
            ..Default::default()
        };
        for _ in 0..59 {
            assert!(!h.tick());
        }
        assert!(h.tick());
        assert_eq!(h.timer_seconds, 100);
        assert!(h.hurry_up);
    }
    #[test]
    fn hundred_coins_award_life() {
        let mut h = HudState {
            coins: 99,
            ..Default::default()
        };
        assert!(h.collect_coin());
        assert_eq!((h.coins, h.lives, h.score), (0, 6, 100));
    }
}
