//! Optional fixed-tick movement and forced scrolling for authored stages.
use crate::{player::Motion, AudioCue, AudioCueQueue, Input, Player, PowerUp, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoScroll {
    pub start_x: f32,
    pub end_x: f32,
    /// Horizontal world units per gameplay tick.
    pub speed: f32,
    /// Optional distance behind the camera at which a player takes a hazard hit.
    pub max_lag: Option<f32>,
}

impl AutoScroll {
    pub fn position(self, elapsed: u64) -> f32 {
        (self.start_x + self.speed * elapsed as f32).min(self.end_x)
    }

    fn valid(self) -> bool {
        [self.start_x, self.end_x, self.speed]
            .into_iter()
            .all(f32::is_finite)
            && self.start_x < self.end_x
            && self.speed > 0.0
            && self.max_lag.is_none_or(|lag| lag.is_finite() && lag > 0.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StageDynamics {
    pub advanced_movement: bool,
    pub scroll: Option<AutoScroll>,
}

impl StageDynamics {
    pub fn validate(self) -> Result<(), &'static str> {
        if self.scroll.is_some_and(|scroll| !scroll.valid()) {
            return Err("invalid authored autoscroll");
        }
        Ok(())
    }
}

#[derive(Default)]
pub(crate) struct MotionSeat {
    land_window: u8,
    series: u8,
    jump_down: bool,
    spin_down: bool,
    spun: bool,
    carried: Vec3,
}

impl MotionSeat {
    /// Prepare player intent without altering the recorded controller input.
    /// Returns the filtered input and whether the subsequent step can land.
    pub(crate) fn prepare(
        &mut self,
        player: &mut Player,
        raw: Input,
        submerged: bool,
        audio: &mut AudioCueQueue,
    ) -> (Input, bool) {
        let mut input = raw;
        let jump = raw.jump && !self.jump_down;
        let spin = raw.spin && !self.spin_down;
        self.jump_down = raw.jump;
        self.spin_down = raw.spin;
        let carry = std::mem::take(&mut self.carried);
        let grounded = matches!(player.motion, Motion::Grounded | Motion::Crouching);
        self.land_window = self.land_window.saturating_sub(1);
        if self.land_window == 0 && grounded {
            self.series = 0;
        }
        if submerged {
            self.series = 0;
            self.spun = false;
            return (input, false);
        }
        input.jump = false;
        input.spin = false;
        if grounded {
            self.spun = false;
            if jump || spin {
                let running = player.velocity.x.abs() >= 2.0 && raw.left != raw.right;
                self.series = if jump && running {
                    self.series % 3 + 1
                } else {
                    1
                };
                player.velocity.x += carry.x;
                let launch = if !jump {
                    6.6
                } else if player.power == PowerUp::Mini {
                    9.0
                } else {
                    7.5
                };
                let boost = if running && jump {
                    f32::from(self.series.saturating_sub(1)) * 0.75
                } else {
                    0.0
                };
                player.velocity.y = launch + boost + carry.y.clamp(-2.0, 2.0);
                player.motion = Motion::Airborne;
                player.jump_hold = 0;
                player.wall_jump_ready = false;
                self.spun = !jump;
                self.land_window = 0;
                audio.emit(AudioCue::Jump);
            }
        } else if jump && player.wall_jump(audio) {
            input.left = false;
            input.right = false;
            player.jump_hold = 0;
            self.series = 0;
            self.spun = false;
        } else if spin && !self.spun && !raw.ground_pound && player.motion != Motion::GroundPound {
            self.spun = true;
            input.spin = true;
        }
        (
            input,
            !matches!(player.motion, Motion::Grounded | Motion::Crouching),
        )
    }

    pub(crate) fn after_step(
        &mut self,
        player: &Player,
        was_airborne: bool,
        pound: bool,
        audio: &mut AudioCueQueue,
    ) {
        if was_airborne && player.motion == Motion::Grounded {
            self.land_window = 12;
            self.spun = false;
            if pound {
                self.series = 0;
                audio.emit(AudioCue::Stomp);
            }
        }
    }

    pub(crate) fn set_carry(&mut self, velocity: Vec3) {
        self.carried = velocity;
    }
}

#[derive(Default)]
pub(crate) struct StageDynamicsState {
    pub(crate) spec: StageDynamics,
    start_tick: u64,
    pub(crate) seats: [MotionSeat; 4],
}

impl StageDynamicsState {
    pub(crate) fn new(spec: StageDynamics, start_tick: u64) -> Self {
        Self {
            spec,
            start_tick,
            ..Self::default()
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.spec != StageDynamics::default()
    }

    pub(crate) fn valid(&self) -> bool {
        self.spec.validate().is_ok()
            && self.seats.iter().all(|seat| {
                seat.series <= 3
                    && seat.land_window <= 12
                    && [seat.carried.x, seat.carried.y, seat.carried.z]
                        .into_iter()
                        .all(f32::is_finite)
            })
    }

    pub(crate) fn camera_x(&self, tick: u64) -> Option<f32> {
        self.spec
            .scroll
            .map(|scroll| scroll.position(tick.wrapping_sub(self.start_tick)))
    }

    pub(crate) fn behind(&self, x: f32, tick: u64) -> bool {
        self.spec
            .scroll
            .and_then(|scroll| scroll.max_lag)
            .zip(self.camera_x(tick))
            .is_some_and(|(lag, camera)| x < camera - lag)
    }
}

crate::snapshot::state_fields!(AutoScroll {
    start_x,
    end_x,
    speed,
    max_lag
});
crate::snapshot::state_fields!(StageDynamics {
    advanced_movement,
    scroll
});
crate::snapshot::state_fields!(MotionSeat {
    land_window,
    series,
    jump_down,
    spin_down,
    spun,
    carried
});
crate::snapshot::state_fields!(StageDynamicsState {
    spec,
    start_tick,
    seats
});

#[cfg(test)]
mod tests {
    use super::*;

    fn scroll() -> AutoScroll {
        AutoScroll {
            start_x: 12.0,
            end_x: 82.0,
            speed: 2.0,
            max_lag: Some(5.0),
        }
    }

    fn grounded() -> Player {
        Player {
            motion: Motion::Grounded,
            ..Player::default()
        }
    }

    #[test]
    fn scroll_uses_gameplay_tick_origin_and_clamps_at_end() {
        let state = StageDynamicsState::new(
            StageDynamics {
                scroll: Some(scroll()),
                ..StageDynamics::default()
            },
            200,
        );
        assert_eq!(state.camera_x(200), Some(12.0));
        assert_eq!(state.camera_x(205), Some(22.0));
        assert_eq!(state.camera_x(240), Some(82.0));
    }

    #[test]
    fn scroll_lag_boundary_is_exclusive() {
        let state = StageDynamicsState::new(
            StageDynamics {
                scroll: Some(scroll()),
                ..StageDynamics::default()
            },
            3,
        );
        assert!(!state.behind(7.0, 3));
        assert!(state.behind(6.0, 3));
        assert!(state.behind(7.0, 4));
    }

    #[test]
    fn scroll_rejects_invalid_distances_and_speed() {
        for invalid in [
            AutoScroll {
                max_lag: Some(f32::NAN),
                ..scroll()
            },
            AutoScroll {
                start_x: 83.0,
                ..scroll()
            },
            AutoScroll {
                speed: 0.0,
                ..scroll()
            },
            AutoScroll {
                end_x: f32::INFINITY,
                ..scroll()
            },
        ] {
            assert!(StageDynamics {
                scroll: Some(invalid),
                ..StageDynamics::default()
            }
            .validate()
            .is_err());
        }
    }

    #[test]
    fn one_press_launches_even_if_jump_is_held_over_landing() {
        let mut seat = MotionSeat::default();
        let mut player = grounded();
        let mut audio = AudioCueQueue::default();
        let jump = Input {
            jump: true,
            jump_held: true,
            ..Input::default()
        };
        let (input, _) = seat.prepare(&mut player, jump, false, &mut audio);
        assert!(input.jump_held);
        assert_eq!(player.velocity.y, 7.5);
        player = grounded();
        seat.after_step(&player, true, false, &mut audio);
        seat.prepare(&mut player, jump, false, &mut audio);
        assert_eq!(player.motion, Motion::Grounded);
        assert_eq!(audio.events().len(), 1);
    }

    #[test]
    fn three_running_jumps_gain_height_and_restart_the_series() {
        let mut seat = MotionSeat::default();
        let mut audio = AudioCueQueue::default();
        let run = Input {
            right: true,
            ..Input::default()
        };
        for launch in [7.5, 8.25, 9.0, 7.5] {
            let mut player = grounded();
            player.velocity.x = 3.0;
            seat.after_step(&player, true, false, &mut audio);
            seat.prepare(&mut player, run, false, &mut audio);
            seat.prepare(&mut player, Input { jump: true, ..run }, false, &mut audio);
            assert_eq!(player.velocity.y, launch);
        }
    }

    #[test]
    fn delayed_landing_input_expires_the_jump_series() {
        let mut seat = MotionSeat {
            series: 2,
            land_window: 1,
            ..MotionSeat::default()
        };
        let mut player = grounded();
        player.velocity.x = 3.0;
        seat.prepare(
            &mut player,
            Input {
                right: true,
                jump: true,
                ..Input::default()
            },
            false,
            &mut AudioCueQueue::default(),
        );
        assert_eq!(player.velocity.y, 7.5);
    }

    #[test]
    fn wall_jump_ignores_input_back_into_the_wall_for_launch_tick() {
        let mut player = Player {
            facing: -1,
            motion: Motion::WallSlide,
            wall_jump_ready: true,
            ..Player::default()
        };
        let (input, _) = MotionSeat::default().prepare(
            &mut player,
            Input {
                left: true,
                jump: true,
                ..Input::default()
            },
            false,
            &mut AudioCueQueue::default(),
        );
        assert!(!input.left && player.velocity.x > 0.0 && player.velocity.y > 0.0);
    }

    #[test]
    fn grounded_spin_launches_without_allowing_a_second_air_spin() {
        let mut player = grounded();
        let mut seat = MotionSeat::default();
        let mut audio = AudioCueQueue::default();
        let spin = Input {
            spin: true,
            ..Input::default()
        };
        let (first, _) = seat.prepare(&mut player, spin, false, &mut audio);
        assert!(!first.spin && player.velocity.y == 6.6);
        seat.prepare(&mut player, Input::default(), false, &mut audio);
        let (second, _) = seat.prepare(&mut player, spin, false, &mut audio);
        assert!(!second.spin);
    }

    #[test]
    fn pound_suppresses_air_spin_and_emits_impact_when_landed() {
        let mut player = Player {
            motion: Motion::Airborne,
            ..Player::default()
        };
        let mut seat = MotionSeat::default();
        let mut audio = AudioCueQueue::default();
        let input = Input {
            ground_pound: true,
            spin: true,
            ..Input::default()
        };
        let (input, airborne) = seat.prepare(&mut player, input, false, &mut audio);
        assert!(input.ground_pound && !input.spin && airborne);
        player.motion = Motion::Grounded;
        seat.after_step(&player, airborne, true, &mut audio);
        assert_eq!(audio.events(), &[(1, AudioCue::Stomp)]);
    }

    #[test]
    fn platform_momentum_applies_once_to_takeoff() {
        let mut seat = MotionSeat::default();
        let mut player = grounded();
        let mut audio = AudioCueQueue::default();
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        seat.set_carry(Vec3 {
            x: 1.5,
            y: 9.0,
            z: 0.0,
        });
        seat.prepare(&mut player, jump, false, &mut audio);
        assert_eq!((player.velocity.x, player.velocity.y), (1.5, 9.5));
        player = grounded();
        seat.prepare(&mut player, Input::default(), false, &mut audio);
        seat.prepare(&mut player, jump, false, &mut audio);
        assert_eq!((player.velocity.x, player.velocity.y), (0.0, 7.5));
    }

    #[test]
    fn swimming_keeps_stroke_input_and_cancels_the_landing_series() {
        let mut seat = MotionSeat {
            series: 3,
            ..MotionSeat::default()
        };
        let mut player = grounded();
        let stroke = Input {
            jump: true,
            ..Input::default()
        };
        let (swim, _) = seat.prepare(&mut player, stroke, true, &mut AudioCueQueue::default());
        assert!(swim.jump);
        assert_eq!(seat.series, 0);
        assert_eq!(player.velocity.y, 0.0);
    }
}
