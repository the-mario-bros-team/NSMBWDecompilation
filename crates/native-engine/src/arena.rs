//! Engine-side bridge between the original arena state machine and stage input.

use crate::contains;
use native_runtime::{
    actor::ActorId,
    encounter::{ArenaEncounter, ArenaKind, ArenaObjective, ArenaPhase, ArenaStrike},
    render_list::{Marker, Sprite},
    Aabb, AudioCue, GameSession, Input, PowerUp, Projectile, ProjectileKind, RenderFrame, Vec3,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BridgeSpan {
    pub row: usize,
    pub first: usize,
    pub last: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaSpec {
    pub kind: ArenaKind,
    pub body: Aabb,
    pub objective: Aabb,
    pub bridge: Option<BridgeSpan>,
}

#[derive(Clone)]
pub(crate) struct ActiveArena {
    pub(crate) encounter: ArenaEncounter,
    spec: ArenaSpec,
    shots: [Option<(Projectile, u8)>; 4],
    previous_spin: [bool; 4],
}

impl ActiveArena {
    pub(crate) fn new(world: u8, spec: ArenaSpec) -> Option<Self> {
        Some(Self {
            encounter: ArenaEncounter::for_world(world, spec.kind)?,
            spec,
            shots: [None; 4],
            previous_spin: [false; 4],
        })
    }

    pub(crate) fn bridge_open(&self) -> Option<BridgeSpan> {
        (self.encounter.phase() == ArenaPhase::Cleared)
            .then_some(self.spec.bridge)
            .flatten()
    }

    pub(crate) fn tick(
        &mut self,
        session: &mut GameSession,
        inputs: &[Input],
        feet: [f32; 4],
        active: [bool; 4],
    ) {
        let previous = self.encounter.phase();
        self.encounter.tick();
        if previous != ArenaPhase::Guarded && self.encounter.phase() == ArenaPhase::Guarded {
            session.audio.emit(AudioCue::AreaChange);
        }

        let body = self.spec.body;
        for (i, player) in session.players.iter_mut().take(4).enumerate() {
            let spin = inputs.get(i).is_some_and(|input| input.spin);
            if active[i] {
                if feet[i] >= body.max.y
                    && player.feet().y <= body.max.y
                    && player.velocity.y < 0.0
                    && player.position.x >= body.min.x
                    && player.position.x <= body.max.x
                    && player.position.z >= body.min.z
                    && player.position.z <= body.max.z
                    && self.encounter.strike(ArenaStrike::Stomp)
                {
                    player.stomp_bounce(false, &mut session.audio);
                }
                if matches!(player.power, PowerUp::Fire | PowerUp::Ice)
                    && spin
                    && !self.previous_spin[i]
                    && self.shots[i].is_none()
                    && matches!(
                        self.encounter.phase(),
                        ArenaPhase::Guarded | ArenaPhase::Exposed | ArenaPhase::Recovery
                    )
                {
                    self.shots[i] = Some((
                        Projectile {
                            kind: if player.power == PowerUp::Ice {
                                ProjectileKind::Iceball
                            } else {
                                ProjectileKind::Fireball
                            },
                            position: player.position,
                            velocity: Vec3 {
                                x: f32::from(player.facing) * 8.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            active: true,
                        },
                        32,
                    ));
                }
                if self.encounter.phase() == ArenaPhase::Guarded
                    && player.invincibility == 0
                    && contains(body, player.position)
                {
                    player.power = PowerUp::Small;
                    player.invincibility = 45;
                    player.velocity.x = if player.position.x < (body.min.x + body.max.x) * 0.5 {
                        -4.0
                    } else {
                        4.0
                    };
                    player.velocity.y = 3.0;
                }
            }
            self.previous_spin[i] = spin;
        }

        for shot in &mut self.shots {
            if let Some((projectile, remaining)) = shot {
                projectile.tick(1.0, false);
                *remaining -= 1;
                if projectile.hits(body) {
                    let strike = if projectile.kind == ProjectileKind::Iceball {
                        ArenaStrike::Chill
                    } else {
                        ArenaStrike::Projectile
                    };
                    if self.encounter.strike(strike) {
                        session.audio.emit(AudioCue::Stomp);
                    }
                    *shot = None;
                } else if *remaining == 0 {
                    *shot = None;
                }
            }
        }
        if self.encounter.phase() == ArenaPhase::Objective
            && session
                .players
                .iter()
                .zip(active)
                .any(|(player, active)| active && contains(self.spec.objective, player.position))
            && self.encounter.activate(self.encounter.objective())
        {
            session.audio.emit(AudioCue::Checkpoint);
            if let Some(span) = self.bridge_open() {
                session.open_bridge(span.row, span.first, span.last);
            }
        }
    }

    pub(crate) fn draw(&self, frame: &mut RenderFrame) {
        let mut marker = |index, area: Aabb, resource: Marker| {
            frame.sprites.push(Sprite {
                actor: ActorId(u64::MAX - index),
                position: Vec3 {
                    x: (area.min.x + area.max.x) * 0.5,
                    y: (area.min.y + area.max.y) * 0.5,
                    z: (area.min.z + area.max.z) * 0.5,
                },
                resource: resource as u32,
                layer: 1,
            });
        };
        match self.encounter.phase() {
            ArenaPhase::Objective => marker(
                9,
                self.spec.objective,
                if self.encounter.objective() == ArenaObjective::Key {
                    Marker::Item
                } else {
                    Marker::Object
                },
            ),
            ArenaPhase::Cleared => {}
            _ => marker(8, self.spec.body, Marker::Boss),
        }
        for (i, (projectile, _)) in self.shots.iter().flatten().enumerate() {
            frame.sprites.push(Sprite {
                actor: ActorId(u64::MAX - 10 - i as u64),
                position: projectile.position,
                resource: Marker::Particle as u32,
                layer: 3,
            });
        }
    }
}
