use crate::SAMPLES_PER_TICK;
use native_audio::mixer::pcm_digest;
use native_runtime::{AudioCue, RenderFrame, Spotlight, Vec3};
use native_ui::{screens::Screen, UiFrame};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioStems {
    pub music: Vec<[i16; 2]>,
    pub effects: Vec<[i16; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineFrame {
    pub tick: u64,
    pub screen: Screen,
    pub world: Option<RenderFrame>,
    pub spotlights: Vec<Spotlight>,
    pub scenery: Option<native_runtime::stage::ZoneScenery>,
    pub ui: UiFrame,
    pub pcm: [[i16; 2]; SAMPLES_PER_TICK],
    pub audio_stems: Option<AudioStems>,
    pub cues: Vec<(u64, AudioCue)>,
    /// Present on course clear, game over, or a manual quick save.
    pub committed_save: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameDigests {
    pub world: Option<u64>,
    pub ui: u64,
    pub pcm: u64,
}

impl EngineFrame {
    pub fn digests(&self) -> FrameDigests {
        FrameDigests {
            world: self.world.as_ref().map(|world| {
                let mut hash = Digest(world_digest(world));
                if let Some(scenery) = self.scenery {
                    hash.word(u64::from(scenery.color));
                    for layer in scenery.layers {
                        hash.word(layer.map_or(u64::MAX, u64::from));
                    }
                }
                hash.0
            }),
            ui: self.ui.stable_hash(),
            pcm: pcm_digest(&self.pcm),
        }
    }
}

struct Digest(u64);

impl Digest {
    fn word(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }

    fn float(&mut self, value: f32) {
        self.word(u64::from(value.to_bits()));
    }

    fn position(&mut self, value: Vec3) {
        for coordinate in [value.x, value.y, value.z] {
            self.float(coordinate);
        }
    }
}

fn world_digest(frame: &RenderFrame) -> u64 {
    let mut digest = Digest(0xcbf29ce484222325);
    digest.word(frame.tick);
    digest.position(frame.camera);
    for edge in [
        frame.viewport.x,
        frame.viewport.y,
        frame.viewport.width,
        frame.viewport.height,
    ] {
        digest.float(edge);
    }
    digest.word(frame.tiles.len() as u64);
    for tile in &frame.tiles {
        digest.position(tile.position);
        digest.position(tile.size);
        digest.word(u64::from(tile.material));
    }
    digest.word(frame.sprites.len() as u64);
    for sprite in &frame.sprites {
        digest.word(sprite.actor.0);
        digest.position(sprite.position);
        digest.word(u64::from(sprite.resource));
        digest.word(u64::from(sprite.layer as u16));
    }
    digest.word(u64::from(frame.hud.timer));
    digest.word(u64::from(frame.hud.score));
    digest.word(u64::from(frame.hud.lives));
    digest.word(u64::from(frame.hud.coins));
    digest.word(frame.effects.len() as u64);
    for effect in &frame.effects {
        digest.word(*effect as u64);
    }
    digest.0
}
