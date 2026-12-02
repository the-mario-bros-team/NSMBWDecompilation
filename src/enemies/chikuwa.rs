//! `daEnChikuwa_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame handler of the door: ticks the machine, the `+0x6AC`
/// countdown and the `+0x6B2` phase selector.
///
/// # Original
/// - Ghidra: `FUN_80a327c0` at `0x80A327C0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a327c0_FUN_80a327c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; countdown `+0x6AC`, phase `+0x6B2`, speed `+0x114`.
///
/// # Side effects
/// Runs [`fn_80a324e0`], the two base updates, the countdown, the palette flip
/// and either the low-health speed or the `0x80B70150` dispatch.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - every branch, constant and call is literal; the two empty argument
/// lists of the export are the original `r3` receiver.
pub unsafe fn fn_80a327c0(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A3_24E0u32), || fn_80a324e0(this));
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if platform::read_i32(this + 0x6AC) != 0 {
        platform::write_i32(this + 0x6AC, platform::read_i32(this + 0x6AC) - 1);
    }
    if platform::read_i32(this + 0x6AC) < 2 {
        if platform::read_i32(this + 0x6AC) == 1 {
            platform::write_u16(this + 0x6B0, 0);
            platform::write_u32(this + 0x6A4, 0);
        }
    } else {
        fn_80a32750(this);
    }

    if platform::read_u16(this + 0x6B2) < 0x50 {
        if platform::read_u16(this + 0x6B2) == 0x40 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN87_FLOAT_80B2BF3C))));
        }
        if crate::game::layouts::DBaseActor::at(this as usize).gravity() == read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)) {
            if platform::read_u32(DAT_8042A200) & 2 != 0 {
                platform::write_u32(this + 0x6A4, platform::read_u32(this + 0x6A4) ^ 1);
            }
        } else {
            platform::write_u32(this + 0x6A4, 0);
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let dispatch = platform::read_u32(vtable + 0xD4) as usize;
            call2(dispatch, this as u32, crate::platform::rel(EN87_WORD_80B70150) as u32);
        }
    }
}

/// Landing handler: runs the ground step and, on contact flag 2, resets the
/// height to `+0x69C` and dispatches `0x80B70190`.
///
/// # Original
/// - Ghidra: `FUN_80a328d0` at `0x80A328D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a328d0_FUN_80a328d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Two base updates, the `1.0` ground step `0x80097170`, and on contact the
/// `+0x5B4` record reset, a `0.0` blend, four `0.0` words, the `+0x69C` height
/// restore and the state dispatch.
///
/// # Safety
/// `this` and its collision record must be live.
///
/// # Confidence
/// high - the contact query, the five stores and the dispatch are literal; the
/// `0x80097170` call takes `1.0` as its double argument.
pub unsafe fn fn_80a328d0(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    if call2(FN_80064F50, this as u32, 2) != 0 {
        call1(FN_8007F950, (this + 0x5B4) as u32);
        call3_f64(
            FN_80166EF0,
            read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)) as f64,
            (this + 0x584) as u32,
            0,
        );
        let zero = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)).to_bits();
        platform::write_u32(this + 0x6B8, zero);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(platform::read_u32(this + 0x69C)));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let dispatch = platform::read_u32(vtable + 0xD4) as usize;
        call2(dispatch, this as u32, crate::platform::rel(EN87_WORD_80B70190) as u32);
    }
}

/// Advances the `+0x6B8` timer; on reaching `1.0` it emits the landing effect,
/// re-arms the target and mirrors the timer into the three speed words.
///
/// # Original
/// - Ghidra: `FUN_80a329b0` at `0x80A329B0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a329b0_FUN_80a329b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; timer `+0x6B8`, spawn X/Y `+0x698`/`+0x69C`.
///
/// # Side effects
/// Adds `0.05` to the timer, clamps it at `1.0`, calls `0x80077860`,
/// `0x80A326F0` and `0x80162510`, then copies the timer into `+0xDC..+0xE4`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// high - the step, the comparison, the two fixed-point conversions and the
/// three mirrored stores are literal.
pub unsafe fn fn_80a329b0(this: usize) {
    let one = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20));
    let timer = read_f32(this + 0x6B8) + read_f32(crate::platform::rel(EN87_FLOAT_80B2BF40));
    write_f32(this + 0x6B8, timer);
    if one <= timer {
        let y = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF1C)) + read_f32(this + 0x69C);
        write_f32(this + 0x6B8, one);
        let stage = platform::read_u32(DAT_80429DD0);
        let x = read_f32(this + 0x698) - read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18));
        call5(
            FN_80077860,
            stage,
            (x as i32 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0,
            7,
        );
        platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || fn_80a326f0(this, 1));
        call1(FN_80162510, this as u32);
    }
    let value = platform::read_u32(this + 0x6B8);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(value));
}


/// Deleting destructor of the `ankou` actor.
///
/// # Original
/// - Ghidra: `FUN_80a32d90` at `0x80A32D90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32d90_FUN_80a32d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed `0x6E0`-byte actor.
///
/// # Confidence
/// high - the null test, the two calls and the constant return are literal;
/// only the class name is inferred from the adjacent constructor.
pub unsafe fn fn_80a32d90(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder of the `ankou` destructor.
///
/// # Original
/// - Ghidra: `FUN_80a32eb0` at `0x80A32EB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32eb0_FUN_80a32eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn fn_80a32eb0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80a32ee0` at `0x80A32EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32ee0_FUN_80a32ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a32eb0`].
pub unsafe fn fn_80a32ee0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}
