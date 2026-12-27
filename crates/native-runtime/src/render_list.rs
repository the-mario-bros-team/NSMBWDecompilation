//! Renderer-neutral frame description built from native runtime values.
use crate::actor::{ActorId, Vec3};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub position: Vec3,
    pub size: Vec3,
    pub material: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    pub actor: ActorId,
    pub position: Vec3,
    pub resource: u32,
    pub layer: i16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudOverlay {
    pub timer: u32,
    pub score: u32,
    pub lives: u8,
    pub coins: u16,
}
/// Resource IDs for untextured markers. Authored actor profile IDs are u16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Marker {
    Player = 0x1_0000,
    Enemy,
    Object,
    Item,
    Companion,
    Boss,
    Particle,
    Bubble,
    Checkpoint,
    CheckpointActive,
    Glider,
    Assist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectCue {
    Dust,
    BlockBump,
    PowerUp,
    Goal,
    BrickShatter,
    CoinSparkle,
    StompPuff,
    IceShatter,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RenderFrame {
    pub tick: u64,
    pub camera: Vec3,
    pub viewport: Viewport,
    pub tiles: Vec<Quad>,
    pub sprites: Vec<Sprite>,
    pub hud: HudOverlay,
    pub effects: Vec<EffectCue>,
}
impl RenderFrame {
    pub fn sort_sprites(&mut self) {
        self.sprites.sort_by_key(|s| (s.layer, s.actor));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sprite_order_is_stable() {
        let mut f = RenderFrame {
            tick: 0,
            camera: Vec3::ZERO,
            viewport: Viewport {
                x: 0.,
                y: 0.,
                width: 640.,
                height: 480.,
            },
            tiles: vec![],
            sprites: vec![
                Sprite {
                    actor: ActorId(2),
                    position: Vec3::ZERO,
                    resource: 1,
                    layer: 0,
                },
                Sprite {
                    actor: ActorId(1),
                    position: Vec3::ZERO,
                    resource: 1,
                    layer: 0,
                },
            ],
            hud: HudOverlay {
                timer: 0,
                score: 0,
                lives: 0,
                coins: 0,
            },
            effects: vec![],
        };
        f.sort_sprites();
        assert_eq!(f.sprites[0].actor, ActorId(1));
    }
    #[test]
    fn render_frame_holds_world_hud_effects() {
        let f = RenderFrame {
            tick: 60,
            camera: Vec3::ZERO,
            viewport: Viewport {
                x: 0.,
                y: 0.,
                width: 640.,
                height: 480.,
            },
            tiles: vec![Quad {
                position: Vec3::ZERO,
                size: Vec3 {
                    x: 16.,
                    y: 16.,
                    z: 0.,
                },
                material: 1,
            }],
            sprites: vec![],
            hud: HudOverlay {
                timer: 300,
                score: 20,
                lives: 5,
                coins: 2,
            },
            effects: vec![EffectCue::Goal],
        };
        assert_eq!(f.tiles.len(), 1);
        assert_eq!(f.effects[0], EffectCue::Goal);
    }
}
