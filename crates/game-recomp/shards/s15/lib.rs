//! Shard 15 of the recompiled guest functions: `gen/s15.rs` (USA revision 1)
//! and `gen/<version>/s15.rs` (the other versions), written by `ppc-recomp`
//! (see `crates/game-recomp`).

#[path = "../../gen/s15.rs"]
mod code;

pub use code::*;

#[cfg(direct_blocks)]
#[path = "../../gen/direct/s15.rs"]
pub mod direct;

#[path = "../../gen/e2/s15.rs"]
pub mod e2;
#[path = "../../gen/p1/s15.rs"]
pub mod p1;
#[path = "../../gen/p2/s15.rs"]
pub mod p2;
#[path = "../../gen/j1/s15.rs"]
pub mod j1;
#[path = "../../gen/j2/s15.rs"]
pub mod j2;
#[path = "../../gen/k/s15.rs"]
pub mod k;
#[path = "../../gen/w/s15.rs"]
pub mod w;
