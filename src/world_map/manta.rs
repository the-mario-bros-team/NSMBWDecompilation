//! `daWmManta_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the ship actor's resource holder and animation group.
///
/// # Original
/// - Ghidra: `FUN_80770fd0` at `0x80770fd0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770fd0_FUN_80770fd0.c`
///
/// # Arguments
/// * `this` - storage for the whole object.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs vtable `0x80816FA0` at
/// `+0x60`, builds the holder `+0x188` (`0x80069020`), clears `+0x1A4`,
/// builds the animation group `+0x1A8` (`0x80169CD0`) and the one-element
/// `0x38`-stride pool `+0x1E8` with constructor `0x806F0060` and destructor
/// `0x8064B270`.
///
/// # Safety
/// `this` must point to writable object storage and the NW4R/allocator helpers
/// must be initialised.
///
/// # Confidence
/// high - the vtable, the pool arguments and every call are literal.
pub unsafe fn fn_80770fd0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_6FA0));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    this
}


// ---------------------------------------------------------------------------
// Wave 56: giant forest object and Peach-castle actors (0x807714F0..0x80777670)
//
// Two clusters from the `0x8077` bucket:
//  - an unnamed `0x5C7F4`-byte manager at `0x80771540` that owns three
//    fixed-stride inline arrays (stride `0xBF8`, `0x16518` and `0x3F08`) of
//    per-tree records, plus its array element constructors/destructors and the
//    three collision queries `0x80772180`/`0x80772280`/`0x80772300`;
//  - the `cobPeachCastle` course object and the `peach` actor that share the
//    `+0x1E4`/`+0x1E8` pane-record array and the `Fly_wmap_B1` /
//    `cobPeachCastleFlag` pane tables.
// ---------------------------------------------------------------------------

/// Returns the current world/area byte used by the ship and castle logic.
///
/// # Original
/// - Ghidra: `FUN_807714f0` at `0x807714f0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807714f0_FUN_807714f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `0x8042A24D`. `// inferred:` it is the current world/area id:
/// `fn_807702a0` compares it against `2` before spawning effects.
///
/// # Side effects
/// None (one global byte read).
///
/// # Safety
/// Reads a fixed main.dol address; the module must be loaded.
///
/// # Confidence
/// medium - the load is literal, the meaning is inferred from its callers.
pub unsafe fn fn_807714f0() -> u8 {
    platform::read_u8(0x8042_A24D)
}

/// Loads `g3d/togezo.brres` and binds its first animation into the group.
///
/// # Original
/// - Ghidra: `FUN_80771240` at `0x80771240` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80771240_FUN_80771240.c`
///
/// # Arguments
/// * `actor` - the ship actor; holder `+0x188`, resource `+0x1A4`, animation
///   group `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the holder (`0x800690C0`, `0x20`-byte record), loads the model with
/// `0x800DF180` from the mount `0x8042A038`, resolves the animation named
/// `togezo` (`0x80816F98`) in `g3d/togezo.brres` (`0x80816F84`) through
/// `0x80239E30`, binds it with `0x80169D90`, then starts and commits the
/// holder (`0x800F2A20`, `0x800690E0`).
///
/// # Safety
/// `actor` must be live and the mount at `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings, the mount offset and every call argument are literal.
pub unsafe fn fn_80771240(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_6F98u32),
        crate::platform::rel(0x8081_6F84u32)
    );
    platform::write_u32(actor + 0x1A4, resource);

    let mut clip = crate::platform::GuestLocal::new( [0u32; 4]);
    clip[0] = abi_call2!(0x8023_9E30, actor + 0x1A4, crate::platform::rel(0x8081_6F98u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x1A8,
        clip.as_ptr() as u32,
        actor + 0x188,
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, actor + 0x1A8);
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Rebuilds the ship actor's matrix from its position and angle triple.
///
/// # Original
/// - Ghidra: `FUN_807712f0` at `0x807712f0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807712f0_FUN_807712f0.c`
///
/// # Arguments
/// * `actor` - the ship actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C` and scale `+0xDC`.
/// * `target` - the draw/interface object receiving the rebuilt transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, writes the rotation triple with
/// `0x8016EF50`, and hands the matrix, the scale block and slot `0` to
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0` on `target`.
///
/// # Safety
/// `actor` and `target` must be live and the matrix at `+0x7C` writable.
///
/// # Confidence
/// medium - the three float loads before `0x801C0BD0` are dead in the C export,
/// so the position triple is `// inferred:` from the existing
/// [`call_f32x3_u32`] prototype of that helper; everything else is literal.
pub unsafe fn fn_807712f0(actor: usize, target: usize) {
    let x = platform::read_f32(actor + 0xAC);
    let y = platform::read_f32(actor + 0xB0);
    let z = platform::read_f32(actor + 0xB4);
    let mut rotation = crate::platform::GuestLocal::new( [0i16; 3]);
    rotation[0] = platform::read_u16(actor + 0x100) as i16;
    rotation[1] = platform::read_u16(actor + 0x102) as i16;
    rotation[2] = platform::read_u16(actor + 0x104) as i16;

    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        rotation.as_ptr() as u32,
        rotation.as_ptr().add(1) as u32,
        rotation.as_ptr().add(2) as u32
    );
    abi_call2!(0x8016_A170, target, actor + 0x7C);
    abi_call2!(0x8016_A150, target, actor + 0xDC);
    abi_call2!(0x8016_A1A0, target, 0);
}

/// Resets the ship actor's scale triple and the `+0x224` word.
///
/// # Original
/// - Ghidra: `FUN_807713b0` at `0x807713b0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807713b0_FUN_807713b0.c`
///
/// # Arguments
/// * `actor` - the ship actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807CF370` to `+0xDC`, `+0xE0` and `+0xE4`, and clears `+0x224`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - two literal stores, one of them repeated three times.
pub unsafe fn fn_807713b0(actor: usize) {
    let scale = platform::read_u32(crate::platform::rel(0x807C_F370));
    platform::write_u32(actor + 0xDC, scale);
    platform::write_u32(actor + 0xE0, scale);
    platform::write_u32(actor + 0xE4, scale);
    platform::write_u32(actor + 0x224, 0);
}
