//! `daObjPipeRight_c : daObjPipeBase_c` - the warp pipe that faces right.
//!
//! Start at [`create_80718540`]; the shared pipe code is
//! [`crate::objects::pipes::obj_pipe_base`]. REL `d_basesNP`, synthetic base
//! `0x80600000` (not a runtime address).

use crate::objects::pipes::obj_pipe_base::{create_pipe_facing, PIPE_DIR_RIGHT};

/// The `create` of the right-facing pipe.
///
/// # Original
/// - `0x80718540` (108 bytes), `d_basesNP`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718540_FUN_80718540.c`
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Builds the pipe (direction `PIPE_DIR_RIGHT`) and stores its visible rectangle.
///
/// # Safety
/// `this` must be a live pipe actor.
///
/// # Confidence
/// high - one call with literal arguments and four float copies.
pub unsafe fn create_80718540(this: usize) -> u32 {
    create_pipe_facing(this, PIPE_DIR_RIGHT, 0x807C_CDC0)
}
