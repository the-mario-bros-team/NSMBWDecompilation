//! `daEnBoomerangbros_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x858`-byte `daEnBomhei_c` actor.
///
/// `0x801628C0(0x858)` plus the base constructor `0x80094E80`; then the
/// temporary class word `0x80302414` at `+0x60`, the model-holder context
/// `+0x524` (`0x80069020`), the cleared model resource `+0x540`, the model
/// record `+0x544` (`0x80169CD0`), the animation holder `+0x584`
/// (`0x80168D10`, vtable `0x80B330E0`), the embedded transform block
/// `+0x5BC..+0x5CC` (two vtables and the `0x8016A5E0` sub-object), the two
/// halfwords `+0x704`/`+0x706`, the self-referencing record `+0x718..+0x724`
/// (vtable `0x80302738` rewritten to `0x80329958`), the `+0x838..+0x84C`
/// words, and finally the class vtable `0x80B3B604` plus `+0x850 = 1`.
///
/// # Original
/// - Ghidra: `FUN_80a2b1d0` at `0x80A2B1D0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b1d0_FUN_80a2b1d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x858` bytes and installs six vtables.
///
/// # Safety
/// The allocator and every holder constructor must be callable.
///
/// # Confidence
/// high - the size, every store and the call order are literal; the class name
/// is inferred from the create slot `0x80B3B5F8` that points at this address.
pub unsafe fn fn_80a2b1d0() -> usize {
    let actor = call1(FN_801628C0, 0x858) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, DAT_80302414);
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(DAT_80B330E0) as u32);
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, DAT_803295D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, DAT_80329548);
        platform::write_u32(actor + 0x5E8, 0);
        platform::write_u16(actor + 0x704, 0);
        platform::write_u16(actor + 0x706, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u32(actor + 0x71C, DAT_80302738);
        platform::write_u32(actor + 0x720, actor as u32);
        call1(FN_802D7AA0, (actor + 0x724) as u32);
        platform::write_u32(actor + 0x724, W92_VT_80329958);
        platform::write_u32(actor + 0x838, 0);
        platform::write_u32(actor + 0x83C, 0);
        platform::write_u8(actor + 0x840, 0);
        platform::write_u8(actor + 0x841, 0);
        platform::write_u32(actor + 0x844, 0);
        platform::write_u32(actor + 0x848, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(W92_VT_80B3B604));
        platform::write_u32(actor + 0x84C, 0);
        platform::write_u32(actor + 0x850, 1);
    }
    actor
}

/// Places the carried child at the actor's `+0x5EC` origin, four units lower.
///
/// The child is obtained from [`fn_80a2b630`]; when it exists the three floats
/// at `+0x5EC` are copied with `0x8016F130`, the Y component is reduced by
/// `0x80B2BB20` (`4.0`) and written to the child's `+0xAC..+0xB4`. The
/// child's halfword angles `+0x102`/`+0x104` are preserved and its `+0x100`
/// angle receives [`fn_80a2b570`]'s heading.
///
/// # Original
/// - Ghidra: `FUN_80a2b4c0` at `0x80A2B4C0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b4c0_FUN_80a2b4c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the origin `+0x5EC` and the child query of
///   [`fn_80a2b630`].
///
/// # Side effects
/// Writes the child's position and its `+0x100` angle.
///
/// # Safety
/// The child, when present, must be a live actor with an angle block.
///
/// # Confidence
/// medium - every store is literal; the child's `+0x100` slot is inferred to be
/// its yaw from the `+0x4000` quarter-turn bias in [`fn_80a2b570`].
pub unsafe fn fn_80a2b4c0(this: usize) {
    let child = platform::in_frame(crate::platform::rel(0x80A2_B630u32), || fn_80a2b630(this));
    if child != 0 {
        let mut origin = crate::platform::GuestLocal::new( [0.0f32; 3]);
        call2(
            FN_8016F130,
            (this + 0x5EC) as u32,
            origin.as_mut_ptr() as u32,
        );
        let roll = platform::read_u16(child + 0x104);
        let pitch = platform::read_u16(child + 0x102);
        let yaw = platform::in_frame(crate::platform::rel(0x80A2_B570u32), || fn_80a2b570(this));
        origin[1] -= read_f32(crate::platform::rel(W92_DAT_80B2BB20));
        platform::write_f32(child + 0xAC, origin[0]);
        platform::write_f32(child + 0xB0, origin[1]);
        platform::write_f32(child + 0xB4, origin[2]);
        platform::write_u16(child + 0x100, yaw as u16);
        platform::write_u16(child + 0x102, pitch);
        platform::write_u16(child + 0x104, roll);
    }
}

/// Solves the heading from the actor's `+0x5EC` point to its `+0x61C` point.
///
/// Both three-float points are copied out with `0x8016F130` and the two
/// horizontal differences are handed to the `atan2`-shaped `0x801611C0`
/// (`(y2 - y1, x2 - x1)`); the result is a halfword angle biased by `0x4000`,
/// i.e. a quarter turn away from the raw arc tangent.
///
/// # Original
/// - Ghidra: `FUN_80a2b570` at `0x80A2B570` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b570_FUN_80a2b570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the two point blocks at `+0x5EC` and `+0x61C`.
///
/// # Returns
/// The biased heading as a sign-extended halfword.
///
/// # Safety
/// Both point blocks must be valid; `0x801611C0` must be callable.
///
/// # Confidence
/// high - both vector copies, the argument order and the `0x4000` bias are
/// literal.
pub unsafe fn fn_80a2b570(this: usize) -> i32 {
    let mut from = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut to = crate::platform::GuestLocal::new( [0.0f32; 3]);
    call2(
        FN_8016F130,
        (this + 0x5EC) as u32,
        from.as_mut_ptr() as u32,
    );
    call2(FN_8016F130, (this + 0x61C) as u32, to.as_mut_ptr() as u32);
    let angle = w90_call2_f64x2(
        FN_801611C0,
        (from[1] - to[1]) as f64,
        (from[0] - to[0]) as f64,
    ) as i16;
    (angle as i32 + 0x4000) as i16 as i32
}

/// Returns the actor's carried child, or `0` when it is absent or busy.
///
/// The guard chain is `+0x718 != 0`, the `0x80162D00` lookup yields an object,
/// and that object's `+0x410` word is zero. `// inferred:` the lookup's
/// receiver is the `+0x718` owner word - the export prints no argument, but the
/// guard reads that word immediately before the call.
///
/// # Original
/// - Ghidra: `FUN_80a2b630` at `0x80A2B630` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b630_FUN_80a2b630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the owner word at `+0x718`.
///
/// # Returns
/// The child object, or `0`.
///
/// # Safety
/// The owner word, when set, must resolve to a live object.
///
/// # Confidence
/// medium - the three guards are literal; the lookup's argument is inferred.
pub unsafe fn fn_80a2b630(this: usize) -> usize {
    let owner = platform::read_u32(this + 0x718);
    if owner == 0 {
        return 0;
    }
    let child = call1(FN_80162D00, owner) as usize;
    if child == 0 || platform::read_u32(child + 0x410) != 0 {
        return 0;
    }
    child
}

/// Switches the actor to the state `0x80352BB4` and halves two counters.
///
/// The class slot `+0xD4` (the state setter used throughout this module) is
/// invoked with the descriptor; then the `i32` words `+0x6E0` and `+0x6DC` are
/// both arithmetic-shifted right by one.
///
/// # Original
/// - Ghidra: `FUN_80a2b6d0` at `0x80A2B6D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b6d0_FUN_80a2b6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the vtable at `+0x60` and the two counters.
///
/// # Side effects
/// Changes the actor state and writes both counters.
///
/// # Safety
/// The vtable slot `+0xD4` must accept a state descriptor.
///
/// # Confidence
/// high - the slot, the descriptor and both shifts are literal.
pub unsafe fn fn_80a2b6d0(this: usize) {
    let vtable = platform::read_u32(this + 0x60) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        W92_STATE_80352BB4,
    );
    let upper = platform::read_i32(this + 0x6E0);
    platform::write_i32(this + 0x6E0, upper >> 1);
    let lower = platform::read_i32(this + 0x6DC);
    platform::write_i32(this + 0x6DC, lower >> 1);
}

/// Produces the shipped `27` constant through the `2^52` integer idiom.
///
/// # Original
/// - Ghidra: `FUN_80a2b490` at `0x80A2B490` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b490_FUN_80a2b490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the body builds its two operands from the literals `0x4330`, `0x8000`
/// and `27`.
///
/// # Returns
/// `fsubs((f64)(2^52 + 2^31 + 27), *(f64*)0x80B2BB18)`. As in
/// [`fn_80a6f8c0`], the single-precision operand rounding makes the shipped
/// result `0.0`; the double difference would be `27.0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80B2BB18` double must be mapped.
///
/// # Confidence
/// high - the twelve words are decoded from the ELF and match [`fn_80a6f8c0`]
/// word for word apart from the literal (`0x1B` instead of `0x1E`) and the bias
/// address.
pub unsafe fn fn_80a2b490() -> f32 {
    // observed: `li r3,0x1B` + the 0x4330/0x8000 split = 2^52 + 2^31 + 27.
    let biased = f64::from_bits(0x4330_0000_8000_001B);
    // observed: 0x80B2BB18 = 0x4330000080000000 = 2^52 + 2^31.
    let bias = read_f64(crate::platform::rel(W138_DAT_80B2BB18));
    // observed: `fsubs f1,f0,f1` rounds both operands to single precision.
    (biased as f32) - (bias as f32)
}


/// Raises effect `0x6C` at the model origin, four units lower.
///
/// The `+0x5EC` point is copied out, its Y component loses `0x80B2BB20`
/// (`4.0`), and `0x80064610` is called with the effect id `0x6C`, the word
/// `0x000E0000 | side` (side from `+0x348`) and the adjusted point.
///
/// # Original
/// - Ghidra: `FUN_80a2b780` at `0x80A2B780` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2b780_FUN_80a2b780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the origin `+0x5EC` and the side byte `+0x348`.
///
/// # Side effects
/// Spawns one effect through `0x80064610`.
///
/// # Safety
/// The effect manager behind `0x80064610` must be initialised.
///
/// # Confidence
/// high - the id, the composed argument and the `4.0` drop are literal.
pub unsafe fn fn_80a2b780(this: usize) {
    let mut origin = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 3]);
    call2(
        FN_8016F130,
        (this + 0x5EC) as u32,
        origin.as_mut_ptr() as u32,
    );
    origin[1] -= read_f32(crate::platform::rel(W92_DAT_80B2BB20));
    call5(
        FN_80064610,
        0x6C,
        platform::read_u8(this + 0x348) as u32 | 0x000E_0000,
        origin.as_mut_ptr() as u32,
        0,
        0,
    );
}
