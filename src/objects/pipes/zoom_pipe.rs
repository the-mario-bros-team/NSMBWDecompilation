//! `daZoomPipe_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaObjPipeBase};

/// Allocates `0x5E0` bytes and constructs the actor whose final vtable is
/// `0x8081D0D4`, with three callback tables and one model helper.
///
/// # Original
/// `FUN_807A6360`, `0x807A6360`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a6360_FUN_807a6360.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x802DC9A0` three times
/// and `0x8007F7A0`; writes `+0x60` twice, `+0x394`, `+0x3B0`, `+0x3B4`,
/// `+0x434`, `+0x48C` and `+0x4E4`.
///
/// # Safety
/// The allocator, base/NW4R constructors, callback-table builder and
/// `0x8007F7A0` initialiser must be ready.
///
/// # Confidence
/// high - allocation, both vtables and all three table geometries are
/// explicit; the class identity is `// unknown:`.
pub unsafe fn class_init_807a6360() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5E0) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        // observed: the base vtable is replaced by the final one at the end.
        platform::write_u32(object + DBase::OFFSET_VPTR, 0x8030_7A70);
        abi_call1!(0x8006_9020, object + DaObjPipeBase::OFFSET_ALLOCATOR);
        DaObjPipeBase::at(object).set_res_file(0);
        // unknown: 0x802DC9A0 builds callback tables (stride 0x40 / 0x2C).
        abi_call5!(
            0x802D_C9A0,
            object + DaObjPipeBase::OFFSET_MODEL_A,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            object + DaObjPipeBase::OFFSET_TEX_PAT_A,
            crate::platform::rel(0x806C_9590u32),
            0x8016_6A70,
            0x2C,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            object + DaObjPipeBase::OFFSET_TEX_SRT_A,
            crate::platform::rel(0x806F_3010u32),
            0x8016_76A0,
            0x2C,
            2
        );
        abi_call1!(0x8007_F7A0, object + DaObjPipeBase::OFFSET_BG_CTR);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_D0D4));
    }
    object
}

/// Switches the actor to motion set `2` and loads its four-word motion record.
///
/// # Original
/// - Ghidra: `FUN_807a6430` at `0x807a6430` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6430_FUN_807a6430.c`
///
/// # Arguments
/// * `actor` - live actor; motion record `+0x318..+0x324`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x80063F80(actor, 2)` and stores `0.0f` at `+0x320`, `136.0f` at
/// `+0x324`, `32.0f` at `+0x318` and `272.0f` at `+0x31C`.
///
/// # Safety
/// `actor` must be a live actor with this motion block.
///
/// # Confidence
/// high - the four constants at `0x807D0560..0x807D056C` are `0.0f`,
/// `136.0f`, `32.0f` and `272.0f` in the REL bytes, and the stores are literal.
pub unsafe fn switch_zoom_pipe_motion_807a6430(actor: usize) -> u32 {
    abi_call2!(0x8006_3F80, actor, 2);
    // observed: 0x807D0560 = 0.0f, 0x807D0564 = 136.0f, 0x807D0568 = 32.0f,
    // 0x807D056C = 272.0f.
    DActor::at(actor).visible_offset().set_x(f32::from_bits(0x0000_0000));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(0x4308_0000));
    DActor::at(actor).visible_size().set_x(f32::from_bits(0x4200_0000));
    DActor::at(actor).visible_size().set_y(f32::from_bits(0x4388_0000));
    1
}
