//! `daWmStop_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `+0x138`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8077b110` at `0x8077B110` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b110_FUN_8077b110.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F2710`, installs vtable `0x8081_8158` at
/// `+0x60`, initialises `+0x138` and the animation object at `+0x154`.
///
/// # Safety
/// `actor` must be aligned and at least `0x160` bytes large.
///
/// # Confidence
/// high - three calls, one store and the vtable literal; the sibling destructor
/// at `0x8077B160` unwinds the same two members in reverse.
pub unsafe fn fn_8077b110(actor: usize) -> usize {
    abi_call1!(0x800F_2710, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8158));
    abi_call1!(0x8006_9020, actor + 0x138);
    abi_call1!(0x8016_A2F0, actor + 0x154);
    actor
}


/// Loads the `cobStop` BRRES and binds it to the `+0x154` draw adapter.
///
/// # Original
/// - Ghidra: `FUN_8077b2b0` at `0x8077B2B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b2b0_FUN_8077b2b0.c`
///
/// # Arguments
/// * `this` - object owning the resource accessor `+0x138` and adapter `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs the `+0x138` accessor (`0x800690C0`) with the `0x80377C48` arena,
/// loads `g3d/model.brres` for the `cobStop` object through `0x800DF180`,
/// resolves the `cobStop` binding with `0x80239E30`, initialises the `+0x154`
/// adapter with size `0x20` and draw mode `1`, releases the accessor with
/// `0x800690E0`.
///
/// # Safety
/// `this` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - both strings are read from the REL (`0x80818150` = `cobStop`,
/// `0x80818140` = `g3d/model.brres`), and the call sequence matches the
/// already translated `fn_80650e60`.
pub unsafe fn fn_8077b2b0(this: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is a
    // main.dol allocator/arena handle, 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        this + 0x138,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let mut loaded = crate::platform::GuestLocal::new( abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8150u32),
        crate::platform::rel(0x8081_8140u32),
    ));
    let mut binding = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, (loaded.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x8081_8150u32)));
    abi_call6!(
        0x8016_A3A0,
        this + 0x154,
        (binding.as_mut_ptr() as *mut u32) as u32,
        this + 0x138,
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, this + 0x154);
    abi_call1!(0x8006_90E0, this + 0x138);
}

/// Rebuilds the `+0x154` part matrix from the position and Euler angles.
///
/// # Original
/// - Ghidra: `FUN_8077b360` at `0x8077B360` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b360_FUN_8077b360.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC..+0xB4`, matrix `+0x7C`, angles
///   `+0x100..+0x104` and draw adapter `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_8077ab80`] but on the `+0x154` adapter.
///
/// # Safety
/// `this` must be live and its `+0x154` adapter constructed.
///
/// # Confidence
/// high - the raw words differ from [`fn_8077ab80`] only in the adapter
/// displacement (`+0x154` instead of `+0x1AC`) and the `bl` encodings.
pub unsafe fn fn_8077b360(this: usize) {
    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = platform::read_u16(this + 0x100);
    angle_y[0] = platform::read_u16(this + 0x102);
    angle_z[0] = platform::read_u16(this + 0x104);

    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32,
    );
    abi_call2!(0x8016_A170, this + 0x154, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x154, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x154, 0);
}
