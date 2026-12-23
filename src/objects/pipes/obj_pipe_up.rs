//! `daObjPipeUp_c : daObjPipeBase_c` - the warp pipe that faces up.
//!
//! Start at [`create_80718750`]; the shared pipe code is
//! [`crate::objects::pipes::obj_pipe_base`]. REL `d_basesNP`, synthetic base
//! `0x80600000` (not a runtime address).

use crate::objects::pipes::obj_pipe_base::{create_pipe_facing, PIPE_DIR_UP};

/// The `create` of the up-facing pipe.
///
/// # Original
/// - `0x80718750` (108 bytes), `d_basesNP`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718750_FUN_80718750.c`
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Builds the pipe (direction `PIPE_DIR_UP`) and stores its visible rectangle.
///
/// # Safety
/// `this` must be a live pipe actor.
///
/// # Confidence
/// high - one call with literal arguments and four float copies.
pub unsafe fn create_80718750(this: usize) -> u32 {
    create_pipe_facing(this, PIPE_DIR_UP, 0x807C_CDD0)
}
