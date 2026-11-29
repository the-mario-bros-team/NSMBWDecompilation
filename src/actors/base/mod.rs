//! The actor base chain: `fBase_c` -> `dBase_c` -> `dBaseActor_c` -> `dActor_c` -> `dActorState_c` -> `dEn_c`, and the state machinery.

pub mod actor;
pub mod actor_create_manager;
pub mod actor_group_id_manager;
pub mod actor_manager;
pub mod actor_multi_state;
pub mod actor_state;
pub mod base_actor;
pub mod d_base;
pub mod enemy_base;
pub mod stage_actor;
pub mod state;
