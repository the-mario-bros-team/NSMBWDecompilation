#![forbid(unsafe_code)]
//! Native game-state runtime building blocks.
//!
//! These types consume parsed `game-files` records and keep runtime state in
//! ordinary Rust values. They deliberately do not emulate guest pointers or
//! claim to reproduce every game-specific actor policy.

pub mod actor;
pub mod audio_cues;
pub mod authored_actors;
pub mod blueprint;
pub mod bosses;
pub mod campaign;
pub mod course_events;
pub mod course_play;
pub mod disc;
pub mod encounter;
pub mod enemies;
pub mod hud_state;
pub mod inventory;
pub mod items;
pub mod multiplayer;
pub mod party_replay;
pub mod pipes;
pub mod platforms;
pub mod player;
pub mod press;
pub mod quick_slots;
pub mod render_list;
pub mod replay;
pub mod rollback;
pub mod save_session;
pub mod session;
pub mod snapshot;
pub mod speedrun;
pub mod stage;
pub mod stage_dynamics;
pub mod tile_collision;
pub mod water_ice;
pub mod world;
pub mod yoshi;

pub use actor::{Aabb, Actor, ActorId, ActorKind, ActorRegistry, Lifecycle, ProfileId, Vec3};
pub use audio_cues::{AudioCue, AudioCueQueue};
pub use bosses::{Boss, BossEvent, BossKind, BossState};
pub use campaign::{Campaign, CampaignCourse, CourseRole, ProfileBadges};
pub use enemies::{Enemy, EnemyEvent, EnemyKind, EnemyState};
pub use hud_state::HudState;
pub use items::{Block, BlockEvent, BlockKind, ItemKind, Projectile, ProjectileKind};
pub use multiplayer::{CameraFrame, MultiPlayer, Multiplayer, MultiplayerMode};
pub use pipes::{Transition, TransitionKind};
pub use platforms::{Platform, PlatformMotion};
pub use player::{Input, Player, PowerUp};
pub use render_list::{EffectCue, HudOverlay, Quad, RenderFrame, Sprite, Viewport};
pub use replay::{InputFrame, Replay, ReplayCheckpoint};
pub use save_session::{SaveSession, SlotKind};
pub use session::{GameSession, SessionPhase, SessionTick};
pub use snapshot::SnapshotError;
pub use stage::{EntranceResult, StageRuntime, TickReport};
pub use tile_collision::{CollisionGrid, Contact, TileCell, TileKind};
pub use water_ice::{Environment, Hazard, Spotlight, Tide, Wind, ZoneModifiers};
pub use world::{
    CourseId, CourseUnlockGraph, MapNetwork, ProgressEvent, ToadHousePhase, ToadHouseVisit,
    UnlockEdge, WorldProgress,
};
pub use yoshi::{TongueState, Yoshi, YoshiEvent, YoshiFood};
