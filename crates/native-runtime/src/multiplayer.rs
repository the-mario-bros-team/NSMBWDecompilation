//! Deterministic 2–4 player modes, team actions and shared camera framing.
use crate::actor::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MultiplayerMode {
    StoryCoop,
    CoinBattle,
    FreeForAll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub player: u8,
    pub coins: u16,
    pub stars: u8,
    pub score: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchResult {
    pub mode: MultiplayerMode,
    pub standings: Vec<Standing>,
    pub winners: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiPlayer {
    pub id: u8,
    pub position: Vec3,
    pub bubble: bool,
    pub carried_by: Option<u8>,
    pub coins: u16,
    pub stars: u8,
    pub score: u32,
    pub alive: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFrame {
    pub center: Vec3,
    pub zoom: f32,
    pub min: Vec3,
    pub max: Vec3,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Multiplayer {
    pub mode: MultiplayerMode,
    pub players: Vec<MultiPlayer>,
    pub camera: CameraFrame,
}
impl Multiplayer {
    pub(crate) fn walking(player: &MultiPlayer) -> bool {
        player.alive && !player.bubble && player.carried_by.is_none()
    }

    pub fn is_competitive(&self) -> bool {
        self.mode != MultiplayerMode::StoryCoop
    }

    pub fn result(&self) -> Option<MatchResult> {
        if !self.is_competitive() {
            return None;
        }
        let rank = |p: &Standing| match self.mode {
            MultiplayerMode::CoinBattle => (u32::from(p.coins), p.stars, p.score),
            _ => (p.score, p.stars, u32::from(p.coins)),
        };
        let mut standings: Vec<_> = self
            .players
            .iter()
            .map(|p| Standing {
                player: p.id,
                coins: p.coins,
                stars: p.stars,
                score: p.score,
            })
            .collect();
        standings.sort_unstable_by_key(|p| (std::cmp::Reverse(rank(p)), p.player));
        let best = standings.first().map(rank);
        let winners = standings
            .iter()
            .take_while(|p| Some(rank(p)) == best)
            .map(|p| p.player)
            .collect();
        Some(MatchResult {
            mode: self.mode,
            standings,
            winners,
        })
    }

    pub fn new(
        mode: MultiplayerMode,
        count: u8,
        zone_min: Vec3,
        zone_max: Vec3,
    ) -> Result<Self, &'static str> {
        if !(2..=4).contains(&count) {
            return Err("multiplayer requires 2..=4 players");
        }
        let players = (0..count)
            .map(|id| MultiPlayer {
                id,
                position: Vec3 {
                    x: f32::from(id) * 24.,
                    y: 0.,
                    z: 0.,
                },
                bubble: false,
                carried_by: None,
                coins: 0,
                stars: 0,
                score: 0,
                alive: true,
            })
            .collect();
        Ok(Self {
            mode,
            players,
            camera: CameraFrame {
                center: Vec3::ZERO,
                zoom: 1.,
                min: zone_min,
                max: zone_max,
            },
        })
    }
    pub fn bubble(&mut self, id: u8) -> bool {
        if let Some(p) = self.players.get_mut(usize::from(id)) {
            if p.alive && !p.bubble && p.carried_by.is_none() {
                p.bubble = true;
                return true;
            }
        }
        false
    }
    pub fn pop_bubble(&mut self, id: u8, near: u8) -> bool {
        let can_rescue = id != near
            && self
                .players
                .get(usize::from(near))
                .is_some_and(Self::walking);
        let Some(p) = self.players.get_mut(usize::from(id)) else {
            return false;
        };
        if p.alive && p.bubble && can_rescue {
            p.bubble = false;
            return true;
        }
        false
    }
    pub fn head_bounce(&mut self, attacker: u8, target: u8) -> bool {
        if attacker == target {
            return false;
        }
        let Some(p) = self.players.get_mut(usize::from(attacker)) else {
            return false;
        };
        p.score = p.score.saturating_add(200);
        true
    }
    pub fn carry(&mut self, carrier: u8, target: u8) -> bool {
        if carrier == target {
            return false;
        }
        let (Some(a), Some(b)) = (
            self.players.get(usize::from(carrier)),
            self.players.get(usize::from(target)),
        ) else {
            return false;
        };
        if !a.alive || b.carried_by.is_some() {
            return false;
        }
        self.players[usize::from(target)].carried_by = Some(carrier);
        true
    }
    pub fn throw(&mut self, carrier: u8, target: u8, direction: i8) -> bool {
        let Some(p) = self.players.get_mut(usize::from(target)) else {
            return false;
        };
        if p.carried_by != Some(carrier) {
            return false;
        }
        p.carried_by = None;
        p.position.x += f32::from(direction.clamp(-1, 1)) * 24.;
        p.position.y += 12.;
        true
    }
    pub fn collect_coin(&mut self, id: u8, amount: u16) {
        if let Some(p) = self.players.get_mut(usize::from(id)) {
            p.coins = p.coins.saturating_add(amount);
            p.score = p.score.saturating_add(u32::from(amount) * 100);
        }
    }
    pub fn collect_star(&mut self, id: u8) {
        if let Some(p) = self.players.get_mut(usize::from(id)) {
            p.stars = p.stars.saturating_add(1);
            p.score = p.score.saturating_add(1000);
        }
    }
    pub fn update_camera(&mut self) {
        let active: Vec<_> = self
            .players
            .iter()
            .filter(|p| p.alive && !p.bubble && p.carried_by.is_none())
            .collect();
        if active.is_empty() {
            return;
        }
        let (mut minx, mut maxx, mut miny, mut maxy) = (
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        );
        for p in active {
            minx = minx.min(p.position.x);
            maxx = maxx.max(p.position.x);
            miny = miny.min(p.position.y);
            maxy = maxy.max(p.position.y);
        }
        self.camera.center.x = ((minx + maxx) * 0.5).clamp(self.camera.min.x, self.camera.max.x);
        self.camera.center.y = ((miny + maxy) * 0.5).clamp(self.camera.min.y, self.camera.max.y);
        let spread = (maxx - minx).max(maxy - miny);
        self.camera.zoom = (1.0 / (1.0 + spread / 320.0)).clamp(0.5, 1.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mp() -> Multiplayer {
        Multiplayer::new(
            MultiplayerMode::StoryCoop,
            4,
            Vec3 {
                x: -100.,
                y: -50.,
                z: 0.,
            },
            Vec3 {
                x: 100.,
                y: 50.,
                z: 0.,
            },
        )
        .unwrap()
    }
    #[test]
    fn supports_four_players_and_rejects_one() {
        assert_eq!(mp().players.len(), 4);
        assert!(Multiplayer::new(MultiplayerMode::StoryCoop, 1, Vec3::ZERO, Vec3::ZERO).is_err());
    }
    #[test]
    fn bubble_rescue_pops_for_teammate() {
        let mut m = mp();
        assert!(m.bubble(2));
        assert!(m.pop_bubble(2, 0));
        assert!(!m.players[2].bubble);
    }
    #[test]
    fn player_can_carry_and_throw_teammate() {
        let mut m = mp();
        assert!(m.carry(0, 1));
        assert!(m.throw(0, 1, 1));
        assert_eq!(m.players[1].carried_by, None);
        assert!(m.players[1].position.x > 24.);
    }
    #[test]
    fn player_bounce_awards_score() {
        let mut m = mp();
        assert!(m.head_bounce(1, 0));
        assert_eq!(m.players[1].score, 200);
    }
    #[test]
    fn coin_battle_tracks_individual_tallies() {
        let mut m = mp();
        m.mode = MultiplayerMode::CoinBattle;
        m.collect_coin(2, 5);
        assert_eq!(m.players[2].coins, 5);
        assert_eq!(m.players[2].score, 500);
    }
    #[test]
    fn camera_frames_and_clamps_players() {
        let mut m = mp();
        m.players[0].position.x = -400.;
        m.players[1].position.x = 400.;
        m.update_camera();
        assert_eq!(m.camera.center.x, 0.);
        assert!(m.camera.zoom < 1.);
    }
    #[test]
    fn stars_have_score_and_tally() {
        let mut m = mp();
        m.collect_star(3);
        assert_eq!(m.players[3].stars, 1);
        assert_eq!(m.players[3].score, 1000);
    }
}

#[cfg(test)]
mod battle_tests {
    use super::*;

    fn battle(mode: MultiplayerMode) -> Multiplayer {
        Multiplayer::new(
            mode,
            4,
            Vec3::ZERO,
            Vec3 {
                x: 100.0,
                y: 100.0,
                z: 0.0,
            },
        )
        .unwrap()
    }

    #[test]
    fn coins_rank_before_stars_in_coin_battle() {
        let mut party = battle(MultiplayerMode::CoinBattle);
        party.collect_coin(0, 3);
        party.collect_coin(1, 2);
        party.collect_star(1);
        assert_eq!(party.result().unwrap().winners, [0]);
    }

    #[test]
    fn stars_decide_equal_coin_tallies() {
        let mut party = battle(MultiplayerMode::CoinBattle);
        party.collect_coin(0, 2);
        party.collect_coin(1, 2);
        party.collect_star(1);
        let result = party.result().unwrap();
        assert_eq!(result.winners, [1]);
        assert_eq!(result.standings[0].stars, 1);
    }

    #[test]
    fn free_for_all_uses_stars_before_coins_at_equal_points() {
        let mut party = battle(MultiplayerMode::FreeForAll);
        party.collect_coin(0, 10);
        party.collect_star(3);
        assert_eq!(party.result().unwrap().winners, [3]);
    }

    #[test]
    fn exact_ties_share_first_place_in_seat_order() {
        let mut party = battle(MultiplayerMode::CoinBattle);
        party.collect_star(3);
        party.collect_star(1);
        assert_eq!(party.result().unwrap().winners, [1, 3]);
    }
}
