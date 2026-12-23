//! daEnMagnumKild_c: the magnum kild enemy actor, unit src/enemies/magnum_kild.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine.
//! The file holds one allocating constructor that builds the models, animation and the two sub-object arrays.
//! Its state, update and draw code is not in this file.
//! Start with alloc_killer_actor, the only function.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::platform::rel;


/// Allocates the actor block, runs the base actor constructor on it, and installs the class vtable.
/// It then sets up the heap, clears a block of counters, constructs the model, animation and bounds
/// objects, and builds three fixed-size arrays of sub-objects. Returns the new actor, or zero when
/// the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80aab210` at `0x80AAB210` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab210_FUN_80aab210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory, zeroes fields, and builds three containers.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; the container constructors
/// receive function pointers that must be valid.
///
/// # Confidence
/// high - allocation size, vtable, offsets and constructor arguments are
/// explicit; class identity comes from the adjacent `daEnKiller_c` table.
pub unsafe fn alloc_killer_actor() -> usize {
    let base = call1(F_BASE_NW, 0xE48) as usize;
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_4118));
        call1(D_HEAP_ALLOCATOR_CT, (base + 0x528) as u32);
        platform::write_u32(base + 0x544, 0);
        platform::write_u32(base + 0x548, 0);
        platform::write_u32(base + 0x54C, 0);
        let mut off = 0x550;
        while off < 0x58C {
            platform::write_u32(base + off, 0);
            off += 4;
        }
        call1(MDL_CT, (base + 0x58C) as u32);
        call1(MDL_CT, (base + 0x5CC) as u32);
        call5(
            CONSTRUCT_ARRAY,
            (base + 0x60C) as u32,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            0x10,
        );
        call1(FANM_CT, (base + 0xA0C) as u32);
        platform::write_u32(base + 0xA0C, crate::platform::rel(0x80B3_30E0));
        call1(D_BG_CTR_CT, (base + 0xA60) as u32);
        call5(
            CONSTRUCT_ARRAY,
            (base + 0xBB8) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            0x10,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + 0xC90) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            0x10,
        );
    }
    base
}
