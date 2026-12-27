//! Fixed-input replay runner with stable FNV-1a state checkpoints.

use crate::{
    audio_cues::AudioCueQueue,
    hud_state::HudState,
    player::{Input, Player},
    tile_collision::CollisionGrid,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputFrame {
    pub input: Input,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayCheckpoint {
    pub tick: u64,
    pub digest: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replay {
    pub frames: Vec<InputFrame>,
    pub checkpoints: Vec<ReplayCheckpoint>,
}

impl Replay {
    pub fn run(
        &mut self,
        player: &mut Player,
        hud: &mut HudState,
        grid: &CollisionGrid,
        checkpoint_every: usize,
    ) -> Vec<ReplayCheckpoint> {
        let mut audio = AudioCueQueue::default();
        let mut result = Vec::new();
        for (i, frame) in self.frames.iter().enumerate() {
            player.tick(frame.input, grid, hud, &mut audio);
            if checkpoint_every > 0 && (i + 1) % checkpoint_every == 0 {
                result.push(ReplayCheckpoint {
                    tick: (i + 1) as u64,
                    digest: state_digest(player, hud),
                });
            }
        }
        self.checkpoints = result.clone();
        result
    }
}

pub fn state_digest(player: &Player, hud: &HudState) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    for f in [
        player.position.x,
        player.position.y,
        player.position.z,
        player.velocity.x,
        player.velocity.y,
        player.velocity.z,
    ] {
        feed(&f.to_bits().to_le_bytes());
    }
    feed(&[player.power as u8, player.motion as u8, player.facing as u8]);
    feed(&player.invincibility.to_le_bytes());
    feed(&player.coins.to_le_bytes());
    feed(&[player.star_coins, player.jump_hold]);
    feed(&[
        u8::from(player.wall_jump_ready),
        u8::from(player.goal_capture),
    ]);
    for (x, y) in &player.collected_tiles {
        feed(&x.to_le_bytes());
        feed(&y.to_le_bytes());
    }
    feed(&hud.timer_seconds.to_le_bytes());
    feed(&[hud.lives]);
    feed(&hud.coins.to_le_bytes());
    feed(&hud.score.to_le_bytes());
    feed(&[hud.star_coins, hud.timer_frames, u8::from(hud.hurry_up)]);
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_script_has_bit_exact_checkpoints() {
        let frames = (0..120)
            .map(|i| InputFrame {
                input: Input {
                    right: i < 50,
                    left: i >= 50,
                    jump: i == 2,
                    jump_held: i < 10,
                    ..Default::default()
                },
            })
            .collect::<Vec<_>>();
        let mut a = Replay {
            frames: frames.clone(),
            ..Default::default()
        };
        let mut b = Replay {
            frames,
            ..Default::default()
        };
        let (g1, g2) = (CollisionGrid::new(24, 24), CollisionGrid::new(24, 24));
        let (mut p1, mut p2) = (Player::default(), Player::default());
        let (mut h1, mut h2) = (HudState::default(), HudState::default());
        assert_eq!(
            a.run(&mut p1, &mut h1, &g1, 15),
            b.run(&mut p2, &mut h2, &g2, 15)
        );
        assert_eq!(p1, p2);
    }
    #[test]
    fn digest_tracks_game_state() {
        let p = Player::default();
        let h = HudState::default();
        let original = state_digest(&p, &h);
        let mut changed = p.clone();
        changed.position.x = 1.;
        assert_ne!(original, state_digest(&changed, &h));
    }
    #[test]
    fn zero_interval_disables_checkpoints() {
        let mut r = Replay {
            frames: vec![InputFrame::default(); 3],
            ..Default::default()
        };
        let mut p = Player::default();
        let mut h = HudState::default();
        assert!(r
            .run(&mut p, &mut h, &CollisionGrid::default(), 0)
            .is_empty());
    }
}
