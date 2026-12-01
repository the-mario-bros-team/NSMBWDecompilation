//! `daWmSmallCloud_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the larger `+0x1B8`-array class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80779900` at `0x80779900` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779900_FUN_80779900.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs `0x800F5FD0`, writes `-1` at `+0x184`, installs vtable `0x8081_7F48` at
/// `+0x60`, initialises `+0x18C`, clears `+0x1A8`, constructs `+0x1AC` and
/// builds the 1-element array at `+0x1B8` (element constructor `0x806F0060`,
/// destructor `0x8064B270`, stride `0x38`).
///
/// # Safety
/// `actor` must be aligned and at least `0x1F0` bytes large.
///
/// # Confidence
/// high - identical shape to [`fn_8075a6c0`]; the vtable, offsets, size `0x38`
/// and count `1` are literal.
pub unsafe fn fn_80779900(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_7F48));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    // unknown: 0x802DC9A0 is the static array builder; the per-element
    // constructor 0x806F0060 and destructor 0x8064B270 are address-only.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}


/// Clears the actor's `+0x1F4` word.
///
/// # Original
/// - Ghidra: `FUN_80779f90` at `0x80779F90` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779f90_FUN_80779f90.c`
///
/// # Arguments
/// - `this`: actor whose `+0x1F4` word is reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores zero at `this + 0x1F4`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - one store; only the field's role is `// unknown:`.
pub unsafe fn fn_80779f90(this: usize) {
    platform::write_u32(this + 0x1F4, 0);
}

/// Tail-calls `0x801006E0` with a table entry selected by `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_8077a000` at `0x8077A000` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a000_FUN_8077a000.c`
///
/// # Arguments
/// * `this` - actor with the byte index at `+0x04`.
/// * `_r4`, `_r5` - overwritten before the call and therefore unused.
/// * `r6` - fourth argument forwarded to the callee.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x801006E0(*(0x8042A18C), table[index], this + 0xAC, r6)` with
/// `table = 0x80817F38` and `index = (+0x04 & 0xFF)`.
///
/// # Safety
/// The global and the table must be live.
///
/// # Confidence
/// high - the `rlwinm 2,22,29` byte index, the `lwzx` and the tail branch are
/// literal; only the unused incoming `r4`/`r5` are ignored.
pub unsafe fn fn_8077a000(this: usize, _r4: u32, _r5: u32, r6: u32) -> u32 {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize;
    abi_call4!(
        0x8010_06E0,
        platform::read_u32(0x8042_A18C),
        platform::read_u32(crate::platform::rel(0x8081_7F38) + index * 4),
        this + 0xAC,
        r6
    )
}

/// Loads the per-variant cloud model and starts its clip.
///
/// Formats `"CS_W%d"` with `byte[0x8042A24D] + 1` into a 44-byte stack name,
/// mounts `"g3d/model.brres"` from that name, and publishes the returned holder
/// at `+0x1A8`. The variant byte selects the model descriptor from the pointer
/// table at `0x80817EE0` and the clip descriptor from the lazily built table at
/// `0x80832BB0`; both tables hold the `CS_W7_MoveCloud01/02/03` and
/// `CS_W6aCloud` strings.
///
/// # Original
/// - Ghidra: `FUN_80779ca0` at `0x8077_9CA0` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779ca0_FUN_80779ca0.c`
///
/// # Arguments
/// * `this` - object with the model block at `+0x18C..+0x1EC` and the variant
///   word `+0x4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1A8`, `+0x1AC`, `+0x1B8`, `+0x1EC`, the one-shot global table
/// `0x80832BB0..0x80832BC0`, and calls the model/clip helpers.
///
/// # Safety
/// `this` must be a live object of this family; the resource manager at
/// `0x8042A038` and the globals must be initialised.
///
/// # Confidence
/// high - the body is the same sequence as the already translated twin
/// [`fn_80760070`], and the two strings (`0x80817EF0 = "CS_W%d"`,
/// `0x80817EF8 = "g3d/model.brres"`) plus the four descriptor pointers were read
/// out of the REL. `0x802E17DC` is an unnamed `sprintf`-style formatter whose
/// destination is the 44-byte stack buffer.
pub unsafe fn fn_80779ca0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // observed: r1+0x14 is a 44-byte scratch buffer filled by 0x802E17DC.
    let mut name = crate::platform::GuestLocal::new( [0u8; 44]);
    abi_call3!(
        0x802E_17DC,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_7EF0u32), // "CS_W%d"
        platform::read_u8(0x8042_A24D) as u32 + 1
    );
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_7EF8u32) // "g3d/model.brres"
    );
    platform::write_u32(this + 0x1A8, holder);

    let variant = (platform::read_u32(this + 0x4) & 0xFF) as usize;
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        this + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_7EE0) + variant * 4)
    )]);
    abi_call6!(
        0x8016_A3A0,
        this + 0x1AC,
        model.as_mut_ptr() as u32,
        this + 0x18C,
        0x20,
        1,
        0
    );

    // observed: the clip table is built once; the flag byte is set afterwards.
    if platform::read_u8(crate::platform::rel(0x8083_2BC0)) == 0 {
        for index in 0..4 {
            platform::write_u32(
                crate::platform::rel(0x8083_2BB0) + index * 4,
                platform::read_u32(crate::platform::rel(0x8081_7EE0) + index * 4),
            );
        }
        platform::write_u8(crate::platform::rel(0x8083_2BC0), 1);
    }

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_A0B0,
        this + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8083_2BB0) + variant * 4)
    )]);
    let mut model_copy = crate::platform::GuestLocal::new( [model[0]]);
    abi_call5!(
        0x8016_50D0,
        this + 0x1B8,
        model_copy.as_mut_ptr() as u32,
        clip.as_mut_ptr() as u32,
        this + 0x18C,
        0
    );

    platform::write_u8(this + 0x1EC, platform::read_u8(crate::platform::rel(0x807C_F5C0)));
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F5C4)),
        (this + 0x1B8) as u32,
    );
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_F5C4)),
        (this + 0x1B8) as u32,
    );
    vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
    abi_call1!(0x800F_2A10, this + 0x1AC);
    abi_call1!(0x8006_90E0, this + 0x18C);
}

/// Rebuilds the actor matrix and binds it to the `+0x1AC` holder.
///
/// # Original
/// - Ghidra: `FUN_80779E40` at `0x80779E40` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779e40_FUN_80779e40.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, model holder `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform, applies the three rotations, copies the transform and
/// `+0xDC` node into the `+0x1AC` holder and enables its draw adapter.
///
/// # Safety
/// `this` must be live and the holder at `+0x1AC` initialised.
///
/// # Confidence
/// high - the instruction stream is identical to [`fn_80777d20`]; the two
/// bodies are duplicated in the REL.
pub unsafe fn fn_80779e40(this: usize) {
    let x = platform::read_f32(this + 0xAC);
    let y = platform::read_f32(this + 0xB0);
    let z = platform::read_f32(this + 0xB4);
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(this + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(this + 0x104));

    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + 0x7C) as u32);

    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + 0x1AC, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1AC, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1AC, 0);
}

/// Re-arms the `+0x1B8` effect slot and refreshes the state flag of an object.
///
/// # Original
/// - Ghidra: `FUN_80779ef0` at `0x80779EF0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779ef0_FUN_80779ef0.c`
///
/// # Arguments
/// * `this` - live object with an effect slot at `+0x1B8`, a motion adapter at
///   `+0x1AC` and a byte flag at `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the `+0x1B8` slot twice (`1.0` through `0x801680E0`, `0.0` through
/// `0x80168FE0`), runs `0x8077A000` and [`fn_80779f90`], and for variant
/// `(+0x04 & 0xFF) == 3` clears the `+0x1AC` adapter and sets `+0x124` from
/// whether `0x800FAE40(5, 0x17)` returns non-zero.
///
/// # Safety
/// `this` must be live; `+0x60`'s vtable and the `+0x1AC` adapter must be valid.
///
/// # Confidence
/// high - both float constants (`0x807CF5C8` = `1.0`, `0x807CF5C4` = `0.0`),
/// the low-byte mask `rlwinm 0,24,31` and the inverted `beq` target are literal.
/// `0x8077A000` is called with only `this` because `r4`-`r6` still hold the
/// leftovers of the preceding `bl`; Ghidra likewise prints one argument.
pub unsafe fn fn_80779ef0(this: usize) {
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F5C8)),
        (this + 0x1B8) as u32,
    );
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_F5C4)),
        (this + 0x1B8) as u32,
    );
    abi_call1!(crate::platform::rel(0x8077_A000), this);
    fn_80779f90(this);
    if (platform::read_u32(this + 4) & 0xFF) == 3 {
        abi_call3!(0x8016_A2A0, this + 0x1AC, 0, 0);
        if abi_call2!(0x800F_AE40, 5, 0x17) == 0 {
            platform::write_u8(this + 0x124, 0);
        } else {
            platform::write_u8(this + 0x124, 1);
        }
    }
}
