//! `daWmKinokoBase_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the shared base of the sibling actor.
///
/// # Original
/// - Ghidra: `FUN_8076b3f0` at `0x8076B3F0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b3f0_FUN_8076b3f0.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs the base vtable `0x80816538`, initialises the
/// manager at `+0x188`, the animation object at `+0x1A8`, the `0x38`-stride
/// array at `+0x1E8` with two elements, and the `+0x264` sub-object, then
/// installs the interface vtable `0x807FEF40` at `+0x258`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, constructor call and store is literal.
pub unsafe fn fn_8076b3f0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_6538));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    platform::write_u32(actor + 0x25C, 0);
    platform::write_u32(actor + 0x258, 0x8032_95D8);
    platform::write_u32(actor + 0x260, 0);
    abi_call1!(0x8016_A5E0, actor + 0x264);
    platform::write_u32(actor + 0x280, 0);
    platform::write_u32(actor + 0x258, crate::platform::rel(0x807F_EF40));
    actor
}


/// Destroys the sibling actor's parts and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8076b4a0` at `0x8076B4A0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b4a0_FUN_8076b4a0.c`
///
/// # Arguments
/// * `actor` - the object being destroyed; may be null.
/// * `free` - when positive the storage is released through `0x80162920`.
///
/// # Returns
/// `actor`, so the caller can chain the result.
///
/// # Side effects
/// Releases the `+0x258` sub-object, frees the `+0x1E8` array, tears down the
/// animation object, the manager and the two `+0x158`/`+0x13C` sub-objects, runs
/// the base destructor `0x800F2770` and optionally frees the object.
///
/// # Safety
/// `actor` must be a live object or null.
///
/// # Confidence
/// high - the guard, the seven teardown calls and the optional free are literal.
pub unsafe fn fn_8076b4a0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        // observed: the C tests `actor + 600 != 0`, which can never be null.
        if actor + 600 != 0 {
            abi_call2!(0x8016_7EC0, actor + 600, 0);
        }
        abi_call4!(0x802D_CA98, actor + 0x1E8, crate::platform::rel(0x8064_B270u32), 0x38, 2);
        abi_call2!(0x8016_9D20, actor + 0x1A8, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x188, 0xFFFF_FFFF);
        // observed: the second `actor != 0` test is redundant but literal.
        abi_call2!(0x8016_A340, actor + 0x158, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, actor + 0x13C, 0xFFFF_FFFF);
        abi_call2!(0x800F_2770, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// One-shot model/animation set-up of the `cobKinoko` sibling actor.
///
/// Opens the `+0x188` render block, loads the variant pane named by `+0x28C` and
/// the fixed `cobKinokoRed` pane out of `g3d/model.brres`, builds the body model
/// and its `+0x1A8` animation object, binds the two clips at `+0x1E8`/`+0x220`
/// (`kinoko` and `trunk`) drawn from the `u32[2]` at `+0x288`, builds the
/// eight-part group at `+0x258`, attaches both clips to the group, and releases
/// the animation accessor.
///
/// # Original
/// - Ghidra: `FUN_8076b710` at `0x8076B710` (644 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b710_FUN_8076b710.c`
///
/// # Arguments
/// * `this` - the actor whose constructor is [`fn_8076b3f0`]; `+0x28C` is the
///   only per-variant input (archive lookup name and body pane name).
///
/// # Returns
/// Nothing (`r3` is left as the `0x800690E0` result and is not read).
///
/// # Side effects
/// Writes `+0x1A4`, `+0x280`, `+0x1A8`, the two clip entries, the per-entry bytes
/// `+0x480`/`+0x4B8`, and the group at `+0x258`.
///
/// # Safety
/// `this` must be a live `cobKinoko` actor with a readable `+0x288` id pair.
///
/// # Confidence
/// high - every pane, string, frame value and call argument is literal; the only
/// `psq` words are the scalar `f31` spill pair through `qr0`.
pub unsafe fn fn_8076b710(this: usize) {
    // 1. Virtual +0x80 on the class vtable at +0x60.
    let vtable = platform::read_u32(this + 0x60) as usize;
    let slot = platform::read_u32(vtable + 0x80) as usize;
    abi_call1!(slot, this);

    // 2. Open the render block; the third argument is the *value* at 0x80377C48.
    abi_call5!(
        0x8006_90C0,
        this + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // 3./4. Variant pane ("g3d/model.brres") and the fixed cobKinokoRed pane.
    let variant = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(this + 0x28C),
        crate::platform::rel(0x8081_6508u32),
    );
    platform::write_u32(this + 0x1A4, variant);
    let red = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_6518u32),
        crate::platform::rel(0x8081_6508u32),
    );
    platform::write_u32(this + 0x280, red);

    // 5./6. Body model and animation object.
    let mut body = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_9E30,
        this + 0x1A4,
        platform::read_u32(this + 0x28C),
    ));
    abi_call6!(
        0x8016_9D90,
        this + 0x1A8,
        (body.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0x60,
        1,
        0,
    );

    // 7. Two clips at +0x1E8 and +0x220, ids from the u32[2] at +0x288.
    let ids = platform::read_u32(this + 0x288) as usize;
    let mut entry = this + 0x1E8;
    for i in 0..2usize {
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_A0B0,
            this + 0x280,
            platform::read_u32(ids + i * 4),
        ));
        let mut model = crate::platform::GuestLocal::new( *body);
        abi_call5!(
            0x8016_50D0,
            entry,
            (model.as_mut_ptr() as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            this + 0x188,
            0,
        );
        abi_call4!(
            0x8016_51F0,
            entry,
            this + 0x1A8,
            (clip.as_mut_ptr() as *mut u32) as u32,
            1,
        );
        platform::write_u8(this + 0x480 + i * 0x38, 1);
        // Current frame 0.0 (0x807CF0D8), end frame +0x210 - 1.0 (0x807CF0DC).
        call_f32_u32(0x8016_80E0, 0.0, entry as u32);
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(this + 0x210) - 1.0,
            entry as u32,
        );
        entry += 0x38;
    }

    // 8. Eight-part group and its animation binding.
    let mut group_model = crate::platform::GuestLocal::new( *body);
    abi_call5!(
        0x8016_5520,
        this + 0x258,
        (group_model.as_mut_ptr() as *mut u32) as u32,
        8,
        this + 0x188,
        0,
    );
    call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x1A8) as u32, (this + 0x258) as u32);

    // 9. Attach both clips to the group.
    call_f32_u32x3(0x8016_56C0, 1.0, (this + 0x258) as u32, 0, (this + 0x1E8) as u32);
    call_f32_u32x3(0x8016_56C0, 1.0, (this + 0x258) as u32, 1, (this + 0x220) as u32);

    // 10. Release the animation accessor.
    call_f32_u32x2(0x8016_9F80, 1.0, (this + 0x1A8) as u32, (this + 0x258) as u32);
    abi_call1!(0x800D_FBE0, this + 0x1E8);
    abi_call1!(0x800D_FBE0, this + 0x220);

    // 11. Bind the named clips.
    abi_call4!(0x800D_F990, this + 0x1A8, this + 0x1E8, crate::platform::rel(0x8081_6528u32), 0);
    abi_call4!(0x800D_F990, this + 0x1A8, this + 0x220, crate::platform::rel(0x8081_6530u32), 0);

    // 12. Appearance gate.
    if abi_call1!(0x800F_D8A0, this) != 0
        && abi_call1!(0x800F_D8C0, this) == 0
        && abi_call1!(0x800F_D8E0, this) == 0
    {
        call_f32_u32(0x8016_8FE0, 0.0, (this + 0x1E8) as u32);
    }

    // 13. Save/player gate: only the first clip's end frame is rewritten.
    if call0_ret(0x800F_D2E0) != 0
        && platform::read_u32(crate::platform::rel(0x8083_278C)) != (platform::read_u32(this + 4) & 0xFF)
    {
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(this + 0x210) - 1.0,
            (this + 0x1E8) as u32,
        );
    }

    // 14. Release the animation object and the render block.
    abi_call1!(0x800F_2A20, this + 0x1A8);
    abi_call1!(0x8006_90E0, this + 0x188);
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8076ba60` at `0x8076BA60` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ba60_FUN_8076ba60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn fn_8076ba60() {}

/// Rebuilds a second ride family's pose and restarts its model and effects.
///
/// # Original
/// - Ghidra: `FUN_8076b560` at `0x8076B560` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b560_FUN_8076b560.c`
///
/// # Arguments
/// * `this` - ride object; position `+0xAC..+0xB4`, previous position
///   `+0x128..+0x134`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Loads the model resources through [`fn_8076b710`], copies the position into
/// `+0x128/+0x12C/+0x130`, stores `120.0` (`0x807C_F0C8`) at `+0x134`, calls
/// the empty `0x8076_BA60` body and then the untranslated `0x8076B9B0(this)`.
///
/// # Safety
/// `this` must be a live ride object of the [`fn_8076b710`] class.
///
/// # Confidence
/// high - the same position-copy/constant template as [`fn_8075aef0`], with the
/// `120.0` literal read from the ELF; `0x8076BA60` is the 4-byte `blr` already
/// transcribed as [`fn_8076ba60`], and `0x8076B9B0` has no Rust body yet, so it
/// is called by address with the observed `this`.
pub unsafe fn fn_8076b560(this: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8076_B710u32), || fn_8076b710(this));
    platform::write_f32(this + 0x128, platform::read_f32(this + 0xAC));
    platform::write_f32(this + 0x12C, platform::read_f32(this + 0xB0));
    platform::write_f32(this + 0x130, platform::read_f32(this + 0xB4));
    platform::write_f32(this + 0x134, platform::read_f32(crate::platform::rel(0x807C_F0C8))); // 120.0
    fn_8076ba60();
    abi_call1!(crate::platform::rel(0x8076_B9B0), this);
    1
}

/// Rebuilds the model matrix of the sibling actor from position and angles.
///
/// Byte-for-byte the same body as [`fn_80763b70`], reached from
/// [`fn_8076b560`] with `r3 = this`.
///
/// # Original
/// - Ghidra: `FUN_8076b9b0` at `0x8076B9B0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076b9b0_FUN_8076b9b0.c`
/// - Raw words: identical to `0x80763B70` word for word (`lfs` of
///   `0xB4`/`0xB0`/`0xAC`, three `lha` of `0x100`/`0x102`/`0x104`,
///   `bl 0x801C0BD0(+0x7C)`, `bl 0x8016EF50`, `bl 0x8016A170`,
///   `bl 0x8016A150`, `bl 0x8016A1A0`).
/// - Caller: `0x8076B5A8` in `fn_8076b560`, `mr r3,r31` then `bl 0x8076B9B0`.
///
/// # Arguments
/// * `this` - the actor: position at `+0xAC`, matrix at `+0x7C`, angles at
///   `+0x100`, colour/scale at `+0xDC`, animation object at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the animation object at `+0x1A8`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// high - the raw words match `0x80763B70` exactly, so the translation is the
/// same body with this address. Declared signature: `fn(this: usize)`.
pub unsafe fn fn_8076b9b0(this: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );

    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = platform::read_u16(this + 0x100);
    y[0] = platform::read_u16(this + 0x102);
    z[0] = platform::read_u16(this + 0x104);
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, this + 0x1A8, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A8, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A8, 0);
}
