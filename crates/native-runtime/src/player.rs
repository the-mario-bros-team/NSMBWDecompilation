//! Deterministic native player movement and action state.

use crate::{
    actor::Vec3,
    audio_cues::{AudioCue, AudioCueQueue},
    hud_state::HudState,
    tile_collision::{CollisionGrid, Slope, TileKind},
    water_ice::Environment,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PowerUp {
    #[default]
    Small,
    Super,
    Fire,
    Ice,
    Propeller,
    Penguin,
    Mini,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_held: bool,
    pub crouch: bool,
    pub ground_pound: bool,
    pub spin: bool,
    pub bubble: bool,
    pub interact: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    #[default]
    Grounded,
    Airborne,
    WallSlide,
    Crouching,
    GroundPound,
    Goal,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub position: Vec3,
    pub velocity: Vec3,
    pub power: PowerUp,
    pub motion: Motion,
    pub facing: i8,
    pub invincibility: u16,
    pub coins: u16,
    pub star_coins: u8,
    pub jump_hold: u8,
    pub wall_jump_ready: bool,
    pub goal_capture: bool,
    pub(crate) collected_tiles: BTreeSet<(i32, i32)>,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            power: PowerUp::Small,
            motion: Motion::Grounded,
            facing: 1,
            invincibility: 0,
            coins: 0,
            star_coins: 0,
            jump_hold: 0,
            wall_jump_ready: false,
            goal_capture: false,
            collected_tiles: BTreeSet::new(),
        }
    }
}

impl Player {
    pub fn tick(
        &mut self,
        input: Input,
        grid: &CollisionGrid,
        hud: &mut HudState,
        audio: &mut AudioCueQueue,
    ) {
        self.tick_in_environment(input, grid, hud, audio, Environment::default(), 0);
    }

    pub fn feet(&self) -> Vec3 {
        let half_height = if self.motion == Motion::Crouching {
            8.0
        } else {
            12.0
        };
        Vec3 {
            y: self.position.y - half_height,
            ..self.position
        }
    }

    pub fn tick_in_environment(
        &mut self,
        input: Input,
        grid: &CollisionGrid,
        hud: &mut HudState,
        audio: &mut AudioCueQueue,
        environment: Environment,
        elapsed: u64,
    ) {
        if self.motion == Motion::Goal {
            return;
        }
        if self.invincibility > 0 {
            self.invincibility -= 1;
        }
        let submerged =
            environment.submerged(self.position) || grid.kind_at(self.position) == TileKind::Water;
        let grounded = self.motion == Motion::Grounded || self.motion == Motion::Crouching;
        let feet = self.feet();
        let below = feet.translated(Vec3 {
            y: -0.1,
            ..Vec3::ZERO
        });
        let support = grid.cell_at(below);
        let on_ice = grounded && (environment.slippery(feet) || support.kind == TileKind::Ice);
        let downslope = if input.crouch && grounded && !submerged {
            match support.slope {
                Slope::RisingLeft => 1.0,
                Slope::RisingRight => -1.0,
                _ => 0.0,
            }
        } else {
            0.0
        };
        let streamlined = self.power == PowerUp::Penguin;
        let direction = i8::from(input.right) - i8::from(input.left);
        if direction != 0 {
            self.facing = direction;
            let (traction, speed) = if submerged && streamlined {
                (0.40, 4.25)
            } else if submerged {
                (0.30, 3.0)
            } else if on_ice {
                (0.18, 4.5)
            } else {
                (0.45, 4.5)
            };
            self.velocity.x =
                (self.velocity.x + f32::from(direction) * traction).clamp(-speed, speed);
        } else {
            self.velocity.x *= if submerged && streamlined {
                0.91
            } else if submerged {
                0.82
            } else if on_ice {
                0.96
            } else if self.motion == Motion::Grounded {
                0.72
            } else {
                0.97
            };
            if self.velocity.x.abs() < 0.05 {
                self.velocity.x = 0.0;
            }
        }
        if downslope != 0.0 {
            self.velocity.x = (self.velocity.x + 0.55 * downslope).clamp(-6.0, 6.0);
        }
        if let Some(wind) = environment.wind {
            self.velocity.x = (self.velocity.x + wind.at(elapsed)).clamp(-6.0, 6.0);
        }
        if submerged {
            self.motion = Motion::Airborne;
            self.jump_hold = 0;
            self.wall_jump_ready = false;
            self.velocity.y = self.velocity.y * 0.84 + 0.48 - 0.38 * environment.gravity_scale;
            if input.jump {
                self.velocity.y = self.velocity.y.max(if streamlined { 3.4 } else { 2.8 });
            } else if input.crouch {
                self.velocity.y -= if streamlined { 0.85 } else { 0.55 };
            }
            self.velocity.y = if streamlined {
                self.velocity.y.clamp(-3.6, 4.0)
            } else {
                self.velocity.y.clamp(-2.8, 3.2)
            };
        } else {
            if grounded && input.jump {
                self.velocity.y = if self.power == PowerUp::Mini {
                    9.0
                } else {
                    7.5
                };
                self.motion = Motion::Airborne;
                self.jump_hold = 0;
                audio.emit(AudioCue::Jump);
            }
            if input.ground_pound && !grounded {
                self.motion = Motion::GroundPound;
                self.velocity.y = -10.0;
                self.jump_hold = 20;
            }
            if input.spin && !grounded {
                if self.power == PowerUp::Propeller {
                    if self.jump_hold < 13 {
                        self.velocity.y = self.velocity.y.max(8.0);
                        self.jump_hold = 13;
                    }
                } else {
                    self.velocity.y = self.velocity.y.max(4.0);
                }
            }
            if self.velocity.y > 0.0 && input.jump_held && self.jump_hold < 12 {
                self.velocity.y += 0.28;
                self.jump_hold += 1;
            } else {
                self.velocity.y -= 0.38 * environment.gravity_scale;
            }
        }
        let mut half = Vec3 {
            x: if self.power == PowerUp::Mini {
                4.5
            } else {
                7.0
            },
            y: 12.0,
            z: 4.0,
        };
        if input.crouch && grounded && !submerged && downslope == 0.0 {
            half.y = 8.0;
            self.motion = Motion::Crouching;
        } else if self.motion == Motion::Crouching {
            self.motion = Motion::Grounded;
        }
        let contact = grid.resolve(&mut self.position, &mut self.velocity, half);
        if contact.grounded {
            self.motion = Motion::Grounded;
            self.jump_hold = 0;
            self.wall_jump_ready = false;
        } else if !submerged && (contact.wall_left || contact.wall_right) {
            self.motion = Motion::WallSlide;
            self.facing = if contact.wall_right { 1 } else { -1 };
            self.velocity.y = self.velocity.y.max(-2.0);
            self.wall_jump_ready = true;
        } else if self.motion != Motion::GroundPound {
            self.motion = Motion::Airborne;
        }
        for (x, y) in contact.bumped {
            let cell = grid.cell(x, y);
            if cell.kind == TileKind::Question || cell.kind == TileKind::Breakable {
                audio.emit(AudioCue::PowerUp);
            }
        }
        let bounds = crate::actor::Aabb::around(self.position, half);
        for (x, y) in grid.overlaps_kind(bounds, TileKind::Coin) {
            if self.collected_tiles.insert((x, y)) {
                self.coins = self.coins.saturating_add(1);
                hud.collect_coin();
                audio.emit(AudioCue::Coin);
            }
        }
    }
    pub fn wall_jump(&mut self, audio: &mut AudioCueQueue) -> bool {
        if !self.wall_jump_ready {
            return false;
        }
        self.velocity.x = -f32::from(self.facing) * 4.0;
        self.velocity.y = 7.0;
        self.wall_jump_ready = false;
        self.motion = Motion::Airborne;
        audio.emit(AudioCue::Jump);
        true
    }
    pub fn take_power_up(&mut self, power: PowerUp, audio: &mut AudioCueQueue) {
        if self.power != power {
            self.power = power;
            self.invincibility = 90;
            audio.emit(AudioCue::PowerUp);
        }
    }
    pub fn collect_star_coin(&mut self, hud: &mut HudState, audio: &mut AudioCueQueue) {
        self.star_coins = self.star_coins.saturating_add(1).min(3);
        hud.add_star_coin();
        audio.emit(AudioCue::Coin);
    }
    pub fn stomp_bounce(&mut self, high: bool, audio: &mut AudioCueQueue) {
        self.velocity.y = if high { 9.0 } else { 6.5 };
        self.motion = Motion::Airborne;
        audio.emit(AudioCue::Stomp);
    }
    pub fn capture_goal(&mut self, audio: &mut AudioCueQueue) {
        self.goal_capture = true;
        self.motion = Motion::Goal;
        self.velocity = Vec3::ZERO;
        audio.emit(AudioCue::Goal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn movement_and_jump_are_repeatable() {
        let g = CollisionGrid::new(20, 20);
        let mut a = Player::default();
        let mut b = a.clone();
        let (mut ha, mut hb) = (HudState::default(), HudState::default());
        let (mut aa, mut ab) = (AudioCueQueue::default(), AudioCueQueue::default());
        let input = Input {
            right: true,
            jump: true,
            jump_held: true,
            ..Default::default()
        };
        for _ in 0..8 {
            a.tick(input, &g, &mut ha, &mut aa);
            b.tick(input, &g, &mut hb, &mut ab);
        }
        assert_eq!(a, b);
        assert_eq!(aa, ab);
    }
    #[test]
    fn powerup_and_invincibility_transition() {
        let mut p = Player::default();
        let mut a = AudioCueQueue::default();
        p.take_power_up(PowerUp::Fire, &mut a);
        assert_eq!(p.power, PowerUp::Fire);
        assert_eq!(p.invincibility, 90);
        assert_eq!(a.events().len(), 1);
    }
    #[test]
    fn goal_capture_stops_player() {
        let mut p = Player::default();
        p.velocity.x = 4.;
        let mut a = AudioCueQueue::default();
        p.capture_goal(&mut a);
        assert_eq!(p.velocity, Vec3::ZERO);
        assert_eq!(p.motion, Motion::Goal);
    }
    #[test]
    fn wall_jump_requires_contact() {
        let mut p = Player::default();
        let mut a = AudioCueQueue::default();
        assert!(!p.wall_jump(&mut a));
        p.wall_jump_ready = true;
        assert!(p.wall_jump(&mut a));
        assert_eq!(p.velocity.y, 7.);
    }
    #[test]
    fn stomp_bounces() {
        let mut p = Player::default();
        let mut a = AudioCueQueue::default();
        p.stomp_bounce(true, &mut a);
        assert_eq!(p.velocity.y, 9.);
        assert_eq!(a.events()[0].1, AudioCue::Stomp);
    }
    #[test]
    fn small_powerup_change_sets_iframes_once() {
        let mut p = Player::default();
        let mut a = AudioCueQueue::default();
        p.take_power_up(PowerUp::Small, &mut a);
        assert_eq!(p.invincibility, 0);
        assert!(a.events().is_empty());
    }
    #[test]
    fn star_coin_count_caps_at_three() {
        let mut p = Player::default();
        let (mut h, mut a) = (HudState::default(), AudioCueQueue::default());
        for _ in 0..5 {
            p.collect_star_coin(&mut h, &mut a);
        }
        assert_eq!(p.star_coins, 3);
        assert_eq!(h.star_coins, 3);
    }
    #[test]
    fn goal_player_does_not_move_on_later_ticks() {
        let (mut p, mut h, mut a) = (
            Player::default(),
            HudState::default(),
            AudioCueQueue::default(),
        );
        p.capture_goal(&mut a);
        let before = p.position;
        p.tick(
            Input {
                right: true,
                jump: true,
                ..Default::default()
            },
            &CollisionGrid::default(),
            &mut h,
            &mut a,
        );
        assert_eq!(p.position, before);
    }
    #[test]
    fn horizontal_input_accelerates_and_releases() {
        let (mut p, mut h, mut a) = (
            Player {
                position: Vec3 {
                    x: 100.,
                    y: 100.,
                    z: 0.,
                },
                ..Player::default()
            },
            HudState::default(),
            AudioCueQueue::default(),
        );
        let grid = CollisionGrid::new(20, 20);
        p.tick(
            Input {
                right: true,
                ..Default::default()
            },
            &grid,
            &mut h,
            &mut a,
        );
        assert!(p.velocity.x > 0.);
        let before = p.velocity.x;
        p.tick(Input::default(), &grid, &mut h, &mut a);
        assert!(p.velocity.x < before);
    }
    #[test]
    fn coin_tile_is_collected_only_once() {
        let (mut p, mut h, mut a) = (
            Player::default(),
            HudState::default(),
            AudioCueQueue::default(),
        );
        p.position = Vec3 {
            x: 24.,
            y: 24.,
            z: 0.,
        };
        let mut g = CollisionGrid::new(4, 4);
        g.set(
            1,
            1,
            crate::tile_collision::TileCell {
                flags: 0,
                kind: TileKind::Coin,
                slope: Default::default(),
            },
        );
        for _ in 0..2 {
            p.tick(Input::default(), &g, &mut h, &mut a);
        }
        assert_eq!(p.coins, 1);
        assert_eq!(h.coins, 1);
    }
    #[test]
    fn crouching_slides_down_an_authored_floor_slope() {
        let mut grid = CollisionGrid::new(8, 8);
        grid.set(
            2,
            1,
            crate::TileCell::for_kind(TileKind::Solid).on_slope(Slope::RisingRight),
        );
        let mut player = Player {
            position: Vec3 {
                x: 40.0,
                y: 36.0,
                z: 0.0,
            },
            ..Player::default()
        };
        player.tick(
            Input {
                crouch: true,
                ..Input::default()
            },
            &grid,
            &mut HudState::default(),
            &mut AudioCueQueue::default(),
        );
        assert!(player.position.x < 40.0);
        assert!(player.velocity.x < 0.0);
    }

    #[test]
    fn rotor_lift_is_single_use_in_air_and_current_form_swims_faster() {
        let mut grid = CollisionGrid::new(8, 8);
        let point = Vec3 {
            x: 40.0,
            y: 40.0,
            z: 0.0,
        };
        let mut player = Player {
            position: point,
            motion: Motion::Airborne,
            power: PowerUp::Propeller,
            ..Player::default()
        };
        let mut hud = HudState::default();
        let mut audio = AudioCueQueue::default();
        let spin = Input {
            spin: true,
            ..Input::default()
        };
        player.tick(spin, &grid, &mut hud, &mut audio);
        let boost = player.velocity.y;
        assert!(boost > 7.0);
        player.tick(spin, &grid, &mut hud, &mut audio);
        assert!(player.velocity.y < boost);
        grid.set(2, 2, crate::TileCell::for_kind(TileKind::Water));
        let mut swimmer = Player {
            position: point,
            ..Player::default()
        };
        let mut streamlined = Player {
            power: PowerUp::Penguin,
            ..swimmer.clone()
        };
        let swim = Input {
            right: true,
            jump: true,
            ..Input::default()
        };
        swimmer.tick(swim, &grid, &mut hud, &mut audio);
        streamlined.tick(swim, &grid, &mut hud, &mut audio);
        assert!(streamlined.velocity.x > swimmer.velocity.x);
        assert!(streamlined.velocity.y > swimmer.velocity.y);
    }
}
