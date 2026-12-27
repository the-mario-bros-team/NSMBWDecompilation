//! Authored story-course features and their fixed-tick state.
use crate::{
    player::Motion, render_list::Marker, Aabb, AudioCue, AudioCueQueue, CollisionGrid, Input,
    Player, PowerUp, Vec3,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckpointSpec {
    pub trigger: Aabb,
    pub respawn: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssistStep {
    pub frames: u16,
    /// -1 walks left, 0 stays put, and 1 walks right.
    pub direction: i8,
    pub jump: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForageKind {
    Fruit,
    Seed,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forage {
    pub position: Vec3,
    pub kind: ForageKind,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CourseFeatures {
    pub checkpoint: Option<CheckpointSpec>,
    pub assist: Vec<AssistStep>,
    pub glider: Option<Vec3>,
    pub forage: Vec<Forage>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistStatus {
    Ready,
    Active,
}

fn finite(p: Vec3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

pub(crate) fn within(p: Vec3, q: Vec3, x: f32, y: f32) -> bool {
    (p.x - q.x).abs() <= x && (p.y - q.y).abs() <= y && (p.z - q.z).abs() <= 8.0
}

impl CourseFeatures {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.checkpoint.is_some_and(|checkpoint| {
            let Aabb { min, max } = checkpoint.trigger;
            !finite(checkpoint.respawn)
                || !finite(min)
                || !finite(max)
                || min.x >= max.x
                || min.y >= max.y
                || min.z > max.z
        }) {
            return Err("invalid checkpoint bounds");
        }
        if self
            .assist
            .iter()
            .any(|step| step.frames == 0 || !(-1..=1).contains(&step.direction))
        {
            return Err("invalid assist step");
        }
        if self.glider.is_some_and(|point| !finite(point))
            || self.forage.iter().any(|entry| !finite(entry.position))
            || (self.glider.is_none() && !self.forage.is_empty())
        {
            return Err("invalid glider or forage placement");
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ThrownSeed {
    position: Vec3,
    velocity: Vec3,
    frames: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Glider {
    position: Vec3,
    rider: Option<u8>,
    lift: u8,
    fruits: u8,
    seed: bool,
    thrown: Option<ThrownSeed>,
}

impl Glider {
    fn new(position: Vec3) -> Self {
        Self {
            position,
            rider: None,
            lift: 0,
            fruits: 0,
            seed: false,
            thrown: None,
        }
    }

    pub(crate) fn pre_move(&mut self, player: &mut Player, id: u8, input: Input, pressed: bool) {
        if self.rider.is_none() && pressed && within(self.position, player.position, 18.0, 22.0) {
            self.rider = Some(id);
            self.lift = 0;
        }
        if self.rider == Some(id) {
            if matches!(player.motion, Motion::Grounded | Motion::Crouching) {
                self.lift = 12;
            } else if input.jump_held && player.motion == Motion::Airborne && self.lift > 0 {
                player.velocity.y = player.velocity.y.max(1.35);
                self.lift -= 1;
            }
        }
    }

    pub(crate) fn carries(&self, seat: u8) -> bool {
        self.rider == Some(seat)
    }

    pub(crate) fn release(&mut self, id: u8) {
        if self.rider == Some(id) {
            self.rider = None;
        }
    }

    pub(crate) fn after_move(
        &mut self,
        rider: u8,
        player: &mut Player,
        pressed: bool,
        forage: &mut Vec<Forage>,
        audio: &mut AudioCueQueue,
    ) -> bool {
        if self.rider != Some(rider) {
            return false;
        }
        self.position = player.position;
        if !pressed {
            return false;
        }
        if self.seed {
            self.seed = false;
            self.thrown = Some(ThrownSeed {
                position: player.position.translated(Vec3 {
                    x: f32::from(player.facing) * 10.0,
                    y: 0.0,
                    z: 0.0,
                }),
                velocity: Vec3 {
                    x: f32::from(player.facing) * 5.0,
                    y: 2.5,
                    z: 0.0,
                },
                frames: 60,
            });
            audio.emit(AudioCue::Stomp);
            true
        } else if let Some(index) = forage.iter().position(|entry| {
            let dx = (entry.position.x - player.position.x) * f32::from(player.facing);
            (-4.0..=32.0).contains(&dx) && within(entry.position, player.position, 32.0, 16.0)
        }) {
            match forage.remove(index).kind {
                ForageKind::Seed => {
                    self.seed = true;
                    audio.emit(AudioCue::Coin);
                }
                ForageKind::Fruit => {
                    self.fruits += 1;
                    if self.fruits == 3 {
                        self.fruits = 0;
                        if player.power == PowerUp::Small {
                            player.power = PowerUp::Super;
                        }
                        player.invincibility = player.invincibility.max(90);
                        audio.emit(AudioCue::PowerUp);
                    } else {
                        audio.emit(AudioCue::Coin);
                    }
                }
            }
            true
        } else {
            false
        }
    }

    pub(crate) fn tick_seed(&mut self, grid: &CollisionGrid) {
        if let Some(seed) = &mut self.thrown {
            seed.frames -= 1;
            seed.velocity.y -= 0.25;
            let contact = grid.resolve(
                &mut seed.position,
                &mut seed.velocity,
                Vec3 {
                    x: 3.0,
                    y: 3.0,
                    z: 0.0,
                },
            );
            if seed.frames == 0 || contact.grounded || contact.wall_left || contact.wall_right {
                self.thrown = None;
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CoursePlay {
    pub(crate) spec: CourseFeatures,
    pub(crate) checkpoint: bool,
    pub(crate) assist: Option<(usize, u16)>,
    pub(crate) glider: Option<Glider>,
    pub(crate) forage: Vec<Forage>,
    pub(crate) bubble_held: u8,
    pub(crate) interact_held: u8,
    pub(crate) bubble_wait: [u8; 4],
}

impl CoursePlay {
    pub(crate) fn new(spec: CourseFeatures) -> Self {
        Self {
            glider: spec.glider.map(Glider::new),
            forage: spec.forage.clone(),
            spec,
            ..Self::default()
        }
    }

    pub(crate) fn assist_frame(&mut self) -> Option<Input> {
        let (index, remaining) = self.assist?;
        let step = &self.spec.assist[index];
        self.assist = if remaining > 1 {
            Some((index, remaining - 1))
        } else {
            self.spec
                .assist
                .get(index + 1)
                .map(|next| (index + 1, next.frames))
        };
        Some(Input {
            left: step.direction < 0,
            right: step.direction > 0,
            jump: step.jump && remaining == step.frames,
            jump_held: step.jump,
            ..Input::default()
        })
    }

    pub(crate) fn markers(&self) -> impl Iterator<Item = (Vec3, Marker)> + '_ {
        self.spec
            .checkpoint
            .iter()
            .map(|checkpoint| {
                (
                    checkpoint.respawn,
                    if self.checkpoint {
                        Marker::CheckpointActive
                    } else {
                        Marker::Checkpoint
                    },
                )
            })
            .chain(self.glider.iter().flat_map(|glider| {
                std::iter::once((glider.position, Marker::Glider)).chain(
                    glider
                        .thrown
                        .iter()
                        .map(|seed| (seed.position, Marker::Particle)),
                )
            }))
            .chain(
                self.forage
                    .iter()
                    .map(|entry| (entry.position, Marker::Item)),
            )
    }

    pub(crate) fn validate_state(&self) -> bool {
        self.spec.validate().is_ok()
            && (!self.checkpoint || self.spec.checkpoint.is_some())
            && self.assist.is_none_or(|(index, remaining)| {
                self.spec
                    .assist
                    .get(index)
                    .is_some_and(|step| (1..=step.frames).contains(&remaining))
            })
            && self.glider.as_ref().is_none_or(|glider| {
                glider.fruits < 3
                    && glider
                        .thrown
                        .as_ref()
                        .is_none_or(|seed| (1..=60).contains(&seed.frames))
            })
    }
}

crate::snapshot::state_fields!(Forage { position, kind });
crate::snapshot::state_fields!(CheckpointSpec { trigger, respawn });
crate::snapshot::state_fields!(AssistStep {
    frames,
    direction,
    jump
});
crate::snapshot::state_fields!(CourseFeatures {
    checkpoint,
    assist,
    glider,
    forage
});
crate::snapshot::state_fields!(ThrownSeed {
    position,
    velocity,
    frames
});
crate::snapshot::state_fields!(Glider {
    position,
    rider,
    lift,
    fruits,
    seed,
    thrown
});
crate::snapshot::state_fields!(CoursePlay {
    spec,
    checkpoint,
    assist,
    glider,
    forage,
    bubble_held,
    interact_held,
    bubble_wait
});
