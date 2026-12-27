//! `daObjSeaweed_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaObjSeaweed};

/// Allocates and constructs the `0x5C8`-byte actor with the `0x808088B0`
/// vtable.
///
/// # Original
/// - Ghidra: `FUN_80719d00` at `0x80719D00` (132 bytes)
/// - Symbol: `daObjSeaweed_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719d00_FUN_80719d00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Runs the `0x80094E80` base constructor, installs the vtable, constructs the
/// accessor at `+0x524`, clears `+0x540`, constructs the motion block at
/// `+0x544`, and re-runs the `+0x584` sub-object through `0x80168D10` before
/// publishing its `0x807E3E98` vtable.
///
/// # Safety
/// The heap allocator, `0x80094E80` and the NW4R constructors must be usable.
///
/// # Confidence
/// high - the allocation size, vtable and every field offset are explicit;
/// `observed:` the export prints `func_0x80094e80()` without its `this`, which
/// is still the newly allocated object in `r3`, as in the sibling constructors.
pub unsafe fn class_init_80719d00() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5C8) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8009_4E80, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_88B0));
    abi_call1!(0x8006_9020, object + 0x524);
    DaObjSeaweed::at(object).set_unk_540(0);
    abi_call1!(0x8016_9CD0, object + 0x544);
    abi_call1!(0x8016_8D10, object + DaObjSeaweed::OFFSET_UNK_584);
    DaObjSeaweed::at(object).set_unk_584(crate::platform::rel(0x807E_3E98));

    object
}

/// Destroys the `0x5C8`-byte actor and optionally frees it.
///
/// Releases the animation sub-object at `+0x584`, the motion block at
/// `+0x544`, the accessor at `+0x524` and the base object, then frees `this`
/// when `free_flag > 0`.
///
/// # Original
/// - Ghidra: `FUN_8071a230` at `0x8071A230` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071a230_FUN_8071a230.c`
///
/// # Arguments
/// * `this` - object returned by [`class_init_80719d00`], or `0`.
/// * `free_flag` - when positive, `0x80162920` releases the storage.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live object of this class and not already freed.
///
/// # Confidence
/// high - every offset, release call and the free gate are literal;
/// `observed:` the `addic. r3,r3,0x584` guard tests an address that is always
/// non-zero after the outer null test, so it is folded into the outer guard.
pub unsafe fn destroy_seaweed_actor_8071a230(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x584) != 0 {
            abi_call2!(0x8016_8D80, this + 0x584, 0);
        }
        abi_call2!(0x8016_9D20, this + 0x544, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free_flag > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}
