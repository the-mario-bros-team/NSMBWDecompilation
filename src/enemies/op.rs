//! `daEnOP_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Restores the three words at `+0x6D0..+0x6D8`, steps the holder and calls
/// virtual slot `+0x288`.
///
/// # Original
/// - Ghidra: `FUN_80ad5c40` at `0x80AD5C40` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5c40_FUN_80ad5c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; words at `+0x6D0..+0x6D8`, holder at `+0x5DC`.
///
/// # Side effects
/// Three word copies, one holder step and one virtual call.
///
/// # Safety
/// The vtable at `+0x60` and the holder must be valid.
///
/// # Confidence
/// medium - the stores are literal; the roles of the three source words are
/// not established.
pub unsafe fn fn_80ad5c40(this: usize) {
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d0(crate::platform::rel(EN65_DAT_80B5C238));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d4(crate::platform::rel(EN65_DAT_80B5C23C));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d8(crate::platform::rel(EN65_PTR_80B5C240));
    call1(EN65_FN_8007F950, (this + 0x5DC) as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x288) as usize, this as u32);
}

// --- 132b.8 `0x80AD5CD0` contact-mask gate and two-state emitter burst ------

/// Mask-gated contact handler of the `0x4D40`-class container.
///
/// The two contact words `+0x358`/`+0x35C` are ANDed with the two masks behind
/// `0x8042A078`; when neither intersects, the body returns immediately.
/// Otherwise [`fn_80ad54a0`] integrates the sway, the class vtable slot `+0x280`
/// applies `16.0 * (s8)+0x4C2C` and `16.0 * (s8)+0x4C2D` as its two floats, and
/// the `+4` variant nibble selects one of two emitter states: bits 12-15 zero
/// returns after dispatching `0x80B766B0`; otherwise the `+0x564` display node
/// is stopped (bit 27 clear) or started (bit 27 set) before dispatching
/// `0x80B76730`.
///
/// # Original
/// - Ghidra: `FUN_80ad5cd0` at `0x80AD5CD0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5cd0_FUN_80ad5cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x4D40`-class container; `+0x358`/`+0x35C` contact words,
///   `+0x4C2C`/`+0x4C2D` side bytes, `+0x564` display node, `+0x60` vtable.
///
/// # Side effects
/// Integrates the sway, applies two side offsets, starts or stops one display
/// node and dispatches one of the two state objects.
///
/// # Safety
/// `this`, its vtable and the mask pointer at `0x8042A078` must be live.
///
/// # Confidence
/// high - the mask read through the pointer, both `s8` side values and the
/// nibble/bit tests are literal in the export.
pub unsafe fn fn_80ad5cd0(this: usize) {
    let masks = platform::read_u32(0x8042_A078) as usize;
    let first = platform::read_u32(this + 0x358) & platform::read_u32(masks);
    let second = platform::read_u32(this + 0x35C) & platform::read_u32(masks + 4);
    if (first | second) == 0 {
        return;
    }

    fn_80ad54a0(this);
    let scale = read_f32(crate::platform::rel(0x80B3_0964));
    let side_left = scale * (crate::game::layouts::DaEnOP::at(this as usize).unk_4c2c() as i8 as f32);
    let side_right = scale * (crate::game::layouts::DaEnOP::at(this as usize).unk_4c2d() as i8 as f32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call3_f64_f64(
        platform::read_u32(vtable + 0x280) as usize,
        side_left as f64,
        side_right as f64,
        this as u32,
    );

    let word = platform::read_u32(this + 4);
    if (word >> 12) & 0xF == 0 {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_66B0),
        );
    } else if (word >> 27) & 1 == 0 {
        call1(W150_FN_800D79B0, (this + 0x564) as u32);
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_6730),
        );
    } else {
        call1(W150_FN_800D7980, (this + 0x564) as u32);
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_6730),
        );
    }
}
