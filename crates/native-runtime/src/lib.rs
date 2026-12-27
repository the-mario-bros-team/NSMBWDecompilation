#![forbid(unsafe_code)]
//! Native game-state runtime building blocks.
//!
//! These types consume parsed `game-files` records and keep runtime state in
//! ordinary Rust values. They deliberately do not emulate guest pointers or
//! claim to reproduce every game-specific actor policy.

pub mod actor;
pub mod audio_cues;
pub mod hud_state;
pub mod player;
pub mod replay;
pub mod save_session;
pub mod stage;
pub mod tile_collision;
pub mod world;

pub use actor::{Aabb, Actor, ActorId, ActorKind, ActorRegistry, Lifecycle, ProfileId, Vec3};
pub use audio_cues::{AudioCue, AudioCueQueue};
pub use hud_state::HudState;
pub use player::{Input, Player, PowerUp};
pub use replay::{InputFrame, Replay, ReplayCheckpoint};
pub use save_session::{SaveSession, SlotKind};
pub use stage::{EntranceResult, StageRuntime, TickReport};
pub use tile_collision::{CollisionGrid, Contact, TileCell, TileKind};
pub use world::{
    CourseId, CourseUnlockGraph, MapNetwork, ProgressEvent, ToadHousePhase, ToadHouseVisit,
    UnlockEdge, WorldProgress,
};
