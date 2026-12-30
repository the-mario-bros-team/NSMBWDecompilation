//! Shard 7 of the recompiled guest functions: `gen/s07.rs` (USA revision 1)
//! and `gen/<version>/s07.rs` (the other versions), written by `ppc-recomp`
//! (see `crates/game-recomp`).

#[path = "../../gen/s07.rs"]
mod code;

pub use code::*;

#[cfg(direct_blocks)]
#[path = "../../gen/direct/s07.rs"]
pub mod direct;

#[path = "../../gen/e2/s07.rs"]
pub mod e2;
#[path = "../../gen/p1/s07.rs"]
pub mod p1;
#[path = "../../gen/p2/s07.rs"]
pub mod p2;
#[path = "../../gen/j1/s07.rs"]
pub mod j1;
#[path = "../../gen/j2/s07.rs"]
pub mod j2;
#[path = "../../gen/k/s07.rs"]
pub mod k;
#[path = "../../gen/w/s07.rs"]
pub mod w;
