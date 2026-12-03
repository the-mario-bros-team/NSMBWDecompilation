//! `daEnJugemBody_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main `jugem` per-frame step: follow the owner, tilt, fade and release.
///
/// The snap [`fn_80a947f0`] and the tilt [`fn_80a950c0`] run first. For the
/// alternate form (`+0x81C == 1`) the owner's state is asked for
/// [`STATE_80B73F38`]; on a miss the carried object `+0x148` is armed once
/// and the fade `+0x810` rises to `0.0`. Independently, a horizontal speed of
/// at least `1.24` arms `+0x148` once. [`fn_80a94bf0`] then decides whether
/// the clip holder `+0x74C` advances.
///
/// # Original
/// - Ghidra: `FUN_80a95150` at `0x80A95150` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95150_FUN_80a95150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes `+0x810`, `+0x82C`; arms `+0x148`; advances the animation.
///
/// # Safety
/// The owner and its state vtable must be valid; `0x80162590` may return `0`.
///
/// # Confidence
/// medium - the flow is explicit, but the owner state check and the fade
/// timer roles are inferred from their guards.
pub unsafe fn fn_80a95150(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A9_47F0u32), || fn_80a947f0(actor));
    fn_80a950c0(actor);

    if platform::read_i32(actor + 0x81C) == 1 {
        let owner = call1(FN_80162590, actor as u32) as usize;
        let owner_vtable = platform::read_u32(owner + 0x394) as usize;
        let state = call1(
            platform::read_u32(owner_vtable + 0x28) as usize,
            (owner + 0x394) as u32,
        ) as usize;
        let state_vtable = platform::read_u32(state) as usize;
        let matched = call2(
            platform::read_u32(state_vtable + 0x14) as usize,
            state as u32,
            crate::platform::rel(STATE_80B73F38) as u32,
        );

        // observed: `-1 < (int)(-x | x)` is the compiler's `x == 0` test.
        if (0u32.wrapping_sub(matched) | matched) as i32 >= 0
            && platform::read_i32(actor + 0x82C) == 0
        {
            platform::write_u32(actor + 0x82C, 1);
            call1(FN_8008C330, (actor + 0x148) as u32);
        }

        let cap = read_f32(crate::platform::rel(DAT_80B2EBAC));
        if read_f32(actor + 0x810) < cap {
            let mut fade = read_f32(actor + 0x810) + read_f32(crate::platform::rel(DAT_80B2EC34));
            write_f32(actor + 0x810, fade);
            if cap <= fade {
                write_f32(actor + 0x810, cap);
            }
        }
    }

    if read_f32(crate::platform::rel(DAT_80B2EC74)) <= read_f32(actor + 0xDC)
        && platform::read_i32(actor + 0x82C) == 0
    {
        platform::write_u32(actor + 0x82C, 1);
        call1(FN_8008C330, (actor + 0x148) as u32);
    }

    if platform::in_frame(crate::platform::rel(0x80A9_4BF0u32), || fn_80a94bf0(actor)) != 0 {
        let holder_vtable = platform::read_u32(actor + 0x74C) as usize;
        call1(
            platform::read_u32(holder_vtable + 0x1C) as usize,
            (actor + 0x74C) as u32,
        );
    }
}

/// Enters the `throw_st` clip and clears the attached flag.
///
/// # Original
/// - Ghidra: `FUN_80a95280` at `0x80A95280` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95280_FUN_80a95280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object starting a throw.
///
/// # Side effects
/// Selects clip `1` and writes `+0x824`.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the clip index and the clear are explicit.
pub unsafe fn fn_80a95280(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A9_4AD0u32), || fn_80a94ad0(actor, 1));
    platform::write_u32(actor + 0x824, 0);
}

/// Per-frame step of the `throw_st` state: follow, run the machine, advance
/// the clip.
///
/// # Original
/// - Ghidra: `FUN_80a952d0` at `0x80A952D0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a952d0_FUN_80a952d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object in the `throw_st` state.
///
/// # Side effects
/// Runs [`fn_80a947f0`] and [`fn_80a94eb0`], then the `+0x74C` animation.
///
/// # Safety
/// The owner and both holders must be valid.
///
/// # Confidence
/// high - the three calls are explicit.
pub unsafe fn fn_80a952d0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A9_47F0u32), || fn_80a947f0(actor));
    platform::in_frame(crate::platform::rel(0x80A9_4EB0u32), || fn_80a94eb0(actor));
    let holder_vtable = platform::read_u32(actor + 0x74C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x74C) as u32,
    );
}


/// Allocates and constructs the `0x830`-byte `jugem` platform actor.
///
/// The allocation is `0x801628C0(0x830)`, then the base constructor
/// `0x80094E80`, the base vtable [`VT_80B50938`] (shared with the wave-28
/// cloud actor), a model holder at `+0x528`, an animation holder at `+0x548`,
/// a clip holder at `+0x588` (`0x80B330E0`), an Mtx object at `+0x5C0`
/// (`0x80329958`), a zeroed block `+0x6D4..+0x6E4`, the class vtable
/// [`VT_80B50E10`], and a second model/animation/clip triple at
/// `+0x72C/+0x74C/+0x78C`.
///
/// # Original
/// - Ghidra: `FUN_80a93b10` at `0x80A93B10` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93b10_FUN_80a93b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails. The export declares
/// `void`; the allocated pointer is left in `r3` for the caller
/// (`// inferred:`).
///
/// # Side effects
/// Allocates `0x830` bytes and initialises every sub-object listed above.
///
/// # Safety
/// The allocator `0x801628C0` and the five sub-object constructors must be
/// valid on the target.
///
/// # Confidence
/// high - every size, offset, vtable and call is explicit. The
/// `0x802DCD74`/`0x802DCDC0` save fragments in the export are compiler
/// prologue/epilogue, not calls, and are omitted.
pub unsafe fn fn_80a93b10() -> usize {
    let actor = call1(FN_801628C0, 0x830) as usize;
    if actor == 0 {
        return 0;
    }

    // inferred: the base constructor takes the new object in `r3`, which the
    // export does not print.
    call1(FN_80094E80, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B50938) as u32);
    call1(FN_80069020, (actor + 0x528) as u32);
    platform::write_u32(actor + 0x544, 0);
    call1(FN_80169CD0, (actor + 0x548) as u32);
    call1(FN_80168D10, (actor + 0x588) as u32);
    platform::write_u32(actor + 0x588, crate::platform::rel(DAT_80B330E0) as u32);
    call1(FN_802D7AA0, (actor + 0x5C0) as u32);
    platform::write_u32(actor + 0x5C0, VT_80329958 as u32);

    platform::write_u32(actor + 0x6D4, 0);
    platform::write_u32(actor + 0x6D8, 0);
    platform::write_u8(actor + 0x6DC, 0);
    platform::write_u8(actor + 0x6DD, 0);
    platform::write_u32(actor + 0x6E0, 0);
    platform::write_u32(actor + 0x6E4, 0);

    platform::write_u32(actor + 0x60, crate::platform::rel(VT_80B50E10) as u32);
    call1(FN_80069020, (actor + 0x72C) as u32);
    platform::write_u32(actor + 0x748, 0);
    call1(FN_80169CD0, (actor + 0x74C) as u32);
    call1(FN_80168D10, (actor + 0x78C) as u32);
    platform::write_u32(actor + 0x78C, crate::platform::rel(DAT_80B330E0) as u32);

    actor
}

/// Releases the throw sequence by calling [`fn_80a94b70`] and reporting
/// success.
///
/// # Original
/// - Ghidra: `FUN_80a93e20` at `0x80A93E20` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93e20_FUN_80a93e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object; the export declares no parameter, but the
///   call to `0x80A94B70` needs the live object in `r3` (`// inferred:`).
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`fn_80a94b70`].
///
/// # Safety
/// `actor` must be the live `jugem` object.
///
/// # Confidence
/// medium - the constant return is explicit; the receiver is recovered from
/// the callee signature.
pub unsafe fn fn_80a93e20(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A9_4B70u32), || fn_80a94b70(actor));
    1
}

/// Stops the carrier's effect slot and enters its release state.
///
/// When the signed byte `+0x38D` is not `-1`, the effect is spawned through
/// `0x800E20A0` (with the two SDA floats `0.0` and `24.0`, the object at
/// `0x8042A050`, the actor and kind `4`), then the slot counter is released
/// through `0x800CEA20(object, +0x38D)`. The class state
/// [`STATE_80B74134`] is entered last.
///
/// # Original
/// - Ghidra: `FUN_80a93fb0` at `0x80A93FB0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93fb0_FUN_80a93fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object leaving the platform state.
///
/// # Side effects
/// Spawns/stops one effect and switches class state.
///
/// # Safety
/// The effect manager at `0x80429FB0`, the SDA floats and the class vtable at
/// `+0x60` must be valid.
///
/// # Confidence
/// high - both calls, their argument order and the state switch are explicit.
pub unsafe fn fn_80a93fb0(actor: usize) {
    if platform::read_u8(actor + 0x38D) != 0xFF {
        // observed: r6 (`+0x38D`, `extsb`) is left set; the callee reads it.
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            4,
            platform::read_u8(actor + 0x38D) as i8 as i32 as u32,
        );
        call2(
            FN_800CEA20,
            platform::read_u32(DAT_80429FB0),
            platform::read_u8(actor + 0x38D) as i8 as i32 as u32,
        );
    }
    switch_state(actor, crate::platform::rel(STATE_80B74134));
}

/// Plays the `dead` clip, unlinks the carried object and forwards a release.
///
/// # Original
/// - Ghidra: `FUN_80a940a0` at `0x80A940A0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a940a0_FUN_80a940a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object being destroyed.
/// * `first`, `second` - two words forwarded unchanged to `0x800A02D0`.
///
/// # Side effects
/// Selects clip index `4` (`dead`), unlinks `+0x148` and calls
/// `0x800A02D0`.
///
/// # Safety
/// The model holders, the linked object and `0x800A02D0` must be valid.
///
/// # Confidence
/// high - the clip index, the unlink and the forwarded arguments are
/// explicit.
pub unsafe fn fn_80a940a0(actor: usize, first: u32, second: u32) {
    platform::in_frame(crate::platform::rel(0x80A9_4AD0u32), || fn_80a94ad0(actor, 4));
    call1(FN_8008C380, (actor + 0x148) as u32);
    call3(FN_800A02D0, actor as u32, first, second);
}

/// Snaps the actor onto its owning object's transform.
///
/// `0x80162590` returns the owner; when it is `0` the actor retires itself
/// through `0x80162510`. Otherwise the owner's position `+0x6EC..+0x6F4`,
/// angles `+0x100..+0x104` and speed triplet `+0xDC..+0xE4` are copied onto
/// `+0xAC..+0xB4`, `+0x100..+0x104` and `+0xDC..+0xE4`.
///
/// # Original
/// - Ghidra: `FUN_80a947f0` at `0x80A947F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a947f0_FUN_80a947f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object following its owner.
///
/// # Side effects
/// Nine word copies; may retire the actor.
///
/// # Safety
/// The owner returned by `0x80162590` must be live when non-zero.
///
/// # Confidence
/// high - the owner query and all nine copies are explicit.
pub unsafe fn fn_80a947f0(actor: usize) {
    let owner = call1(FN_80162590, actor as u32) as usize;
    if owner == 0 {
        call1(FN_80162510, actor as u32);
        return;
    }

    platform::write_u32(actor + 0xAC, platform::read_u32(owner + 0x6EC));
    platform::write_u32(actor + 0xB0, platform::read_u32(owner + 0x6F0));
    platform::write_u32(actor + 0xB4, platform::read_u32(owner + 0x6F4));
    platform::write_u16(actor + 0x100, platform::read_u16(owner + 0x100));
    platform::write_u16(actor + 0x102, platform::read_u16(owner + 0x102));
    platform::write_u16(actor + 0x104, platform::read_u16(owner + 0x104));
    platform::write_u32(actor + 0xDC, platform::read_u32(owner + 0xDC));
    platform::write_u32(actor + 0xE0, platform::read_u32(owner + 0xE0));
    platform::write_u32(actor + 0xE4, platform::read_u32(owner + 0xE4));
}

/// Binds the `g3d/jugem.brres` archive, the `jugem` model and the `wait`
/// clip to the second holder triple.
///
/// # Original
/// - Ghidra: `FUN_80a949b0` at `0x80A949B0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a949b0_FUN_80a949b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object whose model is being created.
///
/// # Side effects
/// Allocates/loads model assets and initialises `+0x72C`, `+0x748`, `+0x74C`
/// and `+0x78C`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, ids, stores and helper calls are explicit.
pub unsafe fn fn_80a949b0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x72C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B50DB8) as u32,
        crate::platform::rel(STR_80B50DA8) as u32,
    );
    platform::write_u32(actor + 0x748, resource);

    let model = call2(FN_80239E30, (actor + 0x748) as u32, crate::platform::rel(STR_80B50DB8) as u32);
    let mut model_slot = crate::platform::GuestLocal::new( [model, 0, 0, 0]);
    call6(
        FN_80169D90,
        (actor + 0x74C) as u32,
        model_slot.as_mut_ptr() as u32,
        (actor + 0x72C) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x74C) as u32);

    let mut clip = call2(FN_8023A0B0, (actor + 0x748) as u32, crate::platform::rel(STR_80B50DC0) as u32);
    let pair = crate::platform::GuestLocal::new( [model, clip]);
    let clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (actor + 0x78C) as u32,
        pair.as_ptr() as u32,
        clip_slot.as_ptr() as u32,
        (actor + 0x72C) as u32,
        0,
    );

    let clip_ids = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x78C) as u32,
        (actor + 0x74C) as u32,
        clip_ids.as_ptr() as u32,
        0,
    );

    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2EC34)) as f64,
        (actor + 0x74C) as u32,
        (actor + 0x78C) as u32,
    );
    call1(FN_800690E0, (actor + 0x72C) as u32);
}

/// Selects one of the five `jugem` clips and rebinds it.
///
/// The clip name comes from the pointer table [`PTR_80B50DF8`]
/// (`1 = throw_st`, `2 = throw_wait`, `3 = throw`, `4 = dead`). The loop flag
/// is the word at `DAT_80B2EC38 + index * 4`. The pair is attached with the
/// `1.0` blend and the frame rate is reset with `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_80a94ad0` at `0x80A94AD0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94ad0_FUN_80a94ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
/// * `index` - clip index, `1..4` in every observed call.
///
/// # Side effects
/// Rebinds `+0x78C`, applies the blend and writes `+0x818`.
///
/// # Safety
/// The model table, both holders and `0x801680E0` must be valid.
///
/// # Confidence
/// high - the table lookup, the loop-flag lookup and the three calls are
/// explicit; the clip strings are read from the REL image.
pub unsafe fn fn_80a94ad0(actor: usize, index: u32) {
    let mut clip = call2(FN_8023A0B0,
        (actor + 0x748) as u32,
        platform::read_u32(crate::platform::rel(PTR_80B50DF8) + index as usize * 4),
    );

    let clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x78C) as u32,
        (actor + 0x74C) as u32,
        clip_slot.as_ptr() as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2EC38) + index as usize * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2EC34)) as f64,
        (actor + 0x74C) as u32,
        (actor + 0x78C) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2EC34)) as f64,
        (actor + 0x78C) as u32,
    );
    platform::write_u32(actor + 0x818, index);
}

/// Releases the player object registered at `+0x7F4`.
///
/// The handle is looked up with `0x80162D00` and the result retired with
/// `0x80162510`. Both arms of the `+0x81C` test are identical in the export,
/// so both are kept as separate branches (the original may differ only in
/// registers that Ghidra folded).
///
/// # Original
/// - Ghidra: `FUN_80a94b70` at `0x80A94B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94b70_FUN_80a94b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object holding the handle.
///
/// # Side effects
/// Retires the registered object and clears `+0x7F4`.
///
/// # Safety
/// The handle must be a live registry id when non-zero.
///
/// # Confidence
/// high - the guard, both identical arms and the clear are explicit.
pub unsafe fn fn_80a94b70(actor: usize) {
    let handle = platform::read_u32(actor + 0x7F4);
    if handle == 0 {
        return;
    }

    if platform::read_i32(actor + 0x81C) == 1 {
        let object = call1(FN_80162D00, handle);
        if object != 0 {
            call1(FN_80162510, object);
        }
    } else {
        let object = call1(FN_80162D00, handle);
        if object != 0 {
            call1(FN_80162510, object);
        }
    }
    platform::write_u32(actor + 0x7F4, 0);
}

/// Tests whether the owner carries the `throw_st` state and starts a retry
/// timer.
///
/// The owner's state object (`+0x394`, slot `+0x28`) is asked for
/// [`STATE_80B73FB8`] through slot `+0x14`. Only when it matches does the
/// function act: with `+0x81C == 0` a `0x8006CF10(actor, 0x39)` probe below
/// `4` switches immediately, otherwise `+0x81C != 0` arms `0x2D` and
/// switches. When no switch happens the retry word `+0x820` becomes `0x8C`
/// or `0x118` (selected by bit 24 of the flags at `+0x4`), or is decremented
/// when already armed.
///
/// # Original
/// - Ghidra: `FUN_80a94bf0` at `0x80A94BF0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94bf0_FUN_80a94bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object in its wait state.
///
/// # Returns
/// `0` when [`STATE_80B740F8`] was entered, `1` otherwise.
///
/// # Side effects
/// Writes `+0x820`; may switch class state.
///
/// # Safety
/// The owner and its state vtable must be valid; the owner may be `0` (the
/// export tests it).
///
/// # Confidence
/// medium - the state test and the timer arithmetic are explicit; the
/// `0x8006CF10` result range is only known from the `4` comparison.
pub unsafe fn fn_80a94bf0(actor: usize) -> u32 {
    let owner = call1(FN_80162590, actor as u32) as usize;
    if owner != 0 {
        let owner_vtable = platform::read_u32(owner + 0x394) as usize;
        let state = call1(
            platform::read_u32(owner_vtable + 0x28) as usize,
            (owner + 0x394) as u32,
        ) as usize;
        let state_vtable = platform::read_u32(state) as usize;
        let matched = call2(
            platform::read_u32(state_vtable + 0x14) as usize,
            state as u32,
            crate::platform::rel(STATE_80B73FB8) as u32,
        );

        // observed: `(int)(-x | x) < 0` is the compiler's `x != 0` test.
        if ((0u32.wrapping_sub(matched) | matched) as i32) < 0 {
            if platform::read_i32(actor + 0x820) == 0 {
                let mut switch_now = false;
                if platform::read_i32(actor + 0x81C) == 0 {
                    if (call2(FN_8006CF10, actor as u32, 0x39) as i32) < 4 {
                        switch_now = true;
                    }
                } else {
                    platform::write_u32(actor + 0x820, 0x2D);
                    switch_now = true;
                }

                if switch_now {
                    switch_state(actor, crate::platform::rel(STATE_80B740F8));
                    return 0;
                }

                if platform::read_i32(actor + 0x81C) == 0 {
                    if (platform::read_u32(actor + 4) >> 24) & 1 == 0 {
                        platform::write_u32(actor + 0x820, 0x8C);
                    } else {
                        platform::write_u32(actor + 0x820, 0x118);
                    }
                }
            } else {
                let timer = platform::read_i32(actor + 0x820) - 1;
                platform::write_i32(actor + 0x820, timer);
            }
        }
    }
    1
}

/// The three-state throw machine over `+0x818`.
///
/// * state `1` (`throw_st`): when the clip frame reaches `16.0` and `+0x824`
///   is clear, a player object is spawned near `+0xAC` (`0x80A443A0` or
///   `0x80B14D80`, selected by `+0x81C`) and linked to the actor; `+0x824`
///   is then set. When the clip finishes the timer `+0x828` is armed with
///   `0xF`, clip `2` (`throw_wait`) is selected and the function returns `0`.
/// * state `2` (`throw_wait`): the timer counts down; at zero `+0x824` is
///   cleared and clip `3` (`throw`) is selected.
/// * state `3` (`throw`): at frame `14.0` the linked player is released
///   (`0x80162D00`/`0x80162510`, with `0x80A94D10` applying the impulse).
///   When the clip finishes [`STATE_80B740B8`] is entered and `0` returned.
///
/// # Original
/// - Ghidra: `FUN_80a94eb0` at `0x80A94EB0` (528 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94eb0_FUN_80a94eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object; `+0x818` is the state index (`0x206` in the
///   export's word-index form).
///
/// # Returns
/// `0` after a state switch, `1` when the state is unchanged.
///
/// # Side effects
/// Spawns/retires the carried player object, rebinds clips and writes
/// `+0x7F4`, `+0x824` and `+0x828`.
///
/// # Safety
/// The two spawn helpers (`0x80A443A0`, `0x80B14D80`), the release helper
/// `0x80A94D10` and the clip holder must be valid.
///
/// # Confidence
/// medium - the state flow is explicit and every call is kept by address, but
/// the two spawn helpers have damaged exports and `0x80A94D10` is not
/// modelled.
pub unsafe fn fn_80a94eb0(actor: usize) -> u32 {
    let state = platform::read_i32(actor + 0x818);

    if state == 1 {
        let frame = call1_ret_f32(FN_80168080, (actor + 0x78C) as u32) as f64;
        if read_f32(crate::platform::rel(DAT_80B2EC6C)) as f64 <= frame && platform::read_i32(actor + 0x824) == 0 {
            if platform::read_i32(actor + 0x81C) == 1 {
                let player = call1(crate::platform::rel(FN_80A443A0), (actor + 0xAC) as u32) as usize;
                if player != 0 {
                    platform::write_u32(player + 0x9F8, platform::read_u32(actor));
                    platform::write_u8(player + 0x9FC, 1);
                    platform::write_u32(actor + 0x7F4, platform::read_u32(player));
                }
            } else {
                let mode = ((platform::read_u32(actor + 4) & 3) << 4) | 1;
                let player = call2(crate::platform::rel(FN_80B14D80), (actor + 0xAC) as u32, mode) as usize;
                if player != 0 {
                    platform::write_u32(player + 0x9D4, platform::read_u32(actor));
                    platform::write_u8(player + 0x9D8, 1);
                    platform::write_u32(actor + 0x7F4, platform::read_u32(player));
                }
            }
            platform::write_u32(actor + 0x824, 1);
        }

        if call1(FN_80169020, (actor + 0x78C) as u32) != 0 {
            platform::write_u32(actor + 0x828, 0xF);
            platform::in_frame(crate::platform::rel(0x80A9_4AD0u32), || fn_80a94ad0(actor, 2));
            return 0;
        }
    } else if state == 2 {
        if platform::read_i32(actor + 0x828) != 0 {
            let timer = platform::read_i32(actor + 0x828) - 1;
            platform::write_i32(actor + 0x828, timer);
        }
        if platform::read_i32(actor + 0x828) == 0 {
            platform::write_u32(actor + 0x824, 0);
            platform::in_frame(crate::platform::rel(0x80A9_4AD0u32), || fn_80a94ad0(actor, 3));
        }
    } else if state == 3 {
        let frame = call1_ret_f32(FN_80168080, (actor + 0x78C) as u32) as f64;
        if read_f32(crate::platform::rel(DAT_80B2EC70)) as f64 <= frame && platform::read_i32(actor + 0x824) == 0 {
            platform::write_u32(actor + 0x824, 1);
            if platform::read_u32(actor + 0x7F4) != 0 {
                if platform::read_i32(actor + 0x81C) == 1 {
                    // inferred: the export drops the argument; the handle at
                    // +0x7F4 is the only id in scope.
                    let player =
                        call1(FN_80162D00, platform::read_u32(actor + 0x7F4)) as usize;
                    if player != 0 {
                        platform::write_u8(player + 0x9FC, 0);
                        call2(crate::platform::rel(FN_80A94D10), actor as u32, player as u32);
                    }
                } else {
                    let player =
                        call1(FN_80162D00, platform::read_u32(actor + 0x7F4)) as usize;
                    if player != 0 {
                        platform::write_u8(player + 0x9D8, 0);
                        call2(crate::platform::rel(FN_80A94D10), actor as u32, player as u32);
                    }
                }
                platform::write_u32(actor + 0x7F4, 0);
            }
        }

        if call1(FN_80169020, (actor + 0x78C) as u32) != 0 {
            switch_state(actor, crate::platform::rel(STATE_80B740B8));
            return 0;
        }
    }
    1
}

/// Derives the four tilt words at `+0x164..+0x170` from the speed triplet.
///
/// `+0x164 = 0.0 * +0xDC`, `+0x168 = 8.0 * +0xE0`, `+0x16C = 8.0 * +0xDC`
/// and `+0x170 = 8.0 * +0xE0`.
///
/// # Original
/// - Ghidra: `FUN_80a950c0` at `0x80A950C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a950c0_FUN_80a950c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes the four tilt words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four products are explicit.
pub unsafe fn fn_80a950c0(actor: usize) {
    let x = read_f32(actor + 0xDC);
    let y = read_f32(actor + 0xE0);

    write_f32(actor + 0x164, read_f32(crate::platform::rel(DAT_80B2EB70)) * x);
    write_f32(actor + 0x168, read_f32(crate::platform::rel(DAT_80B2EB74)) * y);
    write_f32(actor + 0x16C, read_f32(crate::platform::rel(DAT_80B2EB78)) * x);
    write_f32(actor + 0x170, read_f32(crate::platform::rel(DAT_80B2EB7C)) * y);
}

/// Rotates the pitch at `+0x100` by `-0x44C` (`-1100` units, about 6 degrees).
///
/// # Original
/// - Ghidra: `FUN_80a95120` at `0x80A95120` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95120_FUN_80a95120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes `+0x100`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the single read-modify-write is explicit.
pub unsafe fn fn_80a95120(actor: usize) {
    let pitch = platform::read_u16(actor + 0x100) as i16;
    platform::write_u16(actor + 0x100, pitch.wrapping_sub(0x44C) as u16);
}

/// Clears a node's first flag and arms it for a positive count.
///
/// This is the fourth byte-identical copy of the `0x8015F800`/`0x802B9280`
/// callback family (after `0x80A91280`, `0x80A912E0` and `0x80A93990`).
///
/// # Original
/// - Ghidra: `FUN_80a959a0` at `0x80A959A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a959a0_FUN_80a959a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - both calls and the `count > 0` test are explicit.
pub unsafe fn fn_80a959a0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Clears a node's first flag and arms it for a positive count.
///
/// Fifth copy of the same callback; the two copies are separate vtable slots
/// of the platform's node objects.
///
/// # Original
/// - Ghidra: `FUN_80a95a00` at `0x80A95A00` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a00_FUN_80a95a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`fn_80a959a0`].
pub unsafe fn fn_80a95a00(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Constant producer, returns `0x80357BF4`.
///
/// The same 12-byte getter exists at `0x80A8E8E0`; it materialises one shared
/// state-name object of `main.dol`.
///
/// # Original
/// - Ghidra: `FUN_80a95a60` at `0x80A95A60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a60_FUN_80a95a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn fn_80a95a60() -> u32 {
    0x8035_7BF4
}

/// Constant producer, returns `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80a95a70` at `0x80A95A70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a70_FUN_80a95a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BB4`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn fn_80a95a70() -> u32 {
    0x8035_7BB4
}

/// Walks up to five `+0x30` owner links and returns the first node whose
/// parent answers the virtual `+0x0C` query with a non-zero word.
///
/// Each test asks the *parent* (`node + 0x30`) through its vtable slot `+0x0C`
/// and returns the current node when the answer is non-zero. After five failed
/// tests the function recurses on the next parent. This is the same body as
/// [`fn_80a41f80`], [`fn_80a8e9d0`] and [`fn_80a98050`].
///
/// # Original
/// - Ghidra: `FUN_80a95b60` at `0x80A95B60` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95b60_FUN_80a95b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node with an owner pointer at `+0x30`.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn fn_80a95b60(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
    }
    platform::in_frame(crate::platform::rel(0x80A9_5B60u32), || fn_80a95b60(platform::read_u32(current + 0x30) as usize))
}

/// Compares the part of an object name after the last `:` with a supplied
/// name.
///
/// `0x802E1C40` is the `strchr`-shaped helper; the code skips the colon. The
/// same suffix is extracted from the name returned by virtual slot `+0x20`,
/// then `0x802E1AB4` (string compare) decides equality. This is the same body
/// as [`fn_80a42060`] and [`fn_80a98130`].
///
/// # Original
/// - Ghidra: `FUN_80a95c40` at `0x80A95C40` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95c40_FUN_80a95c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable `+0x20` returns a `char*` name.
/// * `name` - comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result; the export does not name either libc function.
pub unsafe fn fn_80a95c40(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Seventh `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a95d00` at `0x80A95D00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d00_FUN_80a95d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a95d00(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Eighth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a95d30` at `0x80A95D30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d30_FUN_80a95d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a95d30(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 130c.5 `0x80A94D10` contact-driven lean and effect ---------------------

/// Leans the actor away from a contact and emits effect `0x1B9`.
///
/// [`fn_80a92320`] supplies the contact actor and one measured float. When a
/// contact exists the body scales `0.5 * contact.+0xE8` and adds or subtracts
/// `0.125`/`0.5` (selected by whether the measurement exceeds `32.0`), clamps
/// to `Ã‚±2.0`, multiplies by the sine of the negated `+0x102` angle, and packs
/// the result into `+0xE8`. The sign of the result lands in the `+0x348` side
/// byte, `+0xEC` becomes `3.0` and `+0xF0` becomes `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a94d10` at `0x80A94D10` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94d10_FUN_80a94d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x102` angle is mirrored.
/// - `target`: the actor that receives the lean and the effect position.
///
/// # Side effects
/// Emits effect `0x1B9` and writes four `target` fields.
///
/// # Safety
/// Both actors, the contact query and the effect manager must be live.
///
/// # Confidence
/// medium - every constant and store is literal and the single `qr3` site is
/// the negated angle; the meaning of `fn_80a92320`'s first output is
/// `// inferred:` from the two comparison thresholds.
pub unsafe fn fn_80a94d10(this: usize, target: usize) {
    let zero = read_f32(crate::platform::rel(0x80B2_EBAC));
    let mut first = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut second = crate::platform::GuestLocal::new( [0u32; 1]);
    write_f32(first.as_mut_ptr() as usize, zero);
    write_f32(second.as_mut_ptr() as usize, zero);

    let contact = platform::in_frame(crate::platform::rel(0x80A9_2320u32), || fn_80a92320(
        this,
        first.as_mut_ptr() as usize,
        second.as_mut_ptr() as usize,
    ));
    if contact == 0 {
        return;
    }

    let measured = read_f32(first.as_ptr() as usize);
    let base = read_f32(crate::platform::rel(0x80B2_EBB4)) * read_f32(contact + 0xE8);
    let table = if measured.abs() >= read_f32(crate::platform::rel(0x80B2_EC58)) {
        crate::platform::rel(0x80B2_EC54usize)
    } else {
        crate::platform::rel(0x80B2_EC50)
    };
    let extra = read_f32(table);

    let mut value;
    if measured >= zero {
        value = base + extra;
        if value > read_f32(crate::platform::rel(0x80B2_EC60)) {
            value = read_f32(crate::platform::rel(0x80B2_EC60));
        }
    } else {
        value = base - extra;
        if value < read_f32(crate::platform::rel(0x80B2_EC5C)) {
            value = read_f32(crate::platform::rel(0x80B2_EC5C));
        }
    }

    let flipped = read_i16(this + 0x102).wrapping_neg();
    let phase = (flipped as u16) as f32 * read_f32(crate::platform::rel(0x80B2_EC64));
    let sine = w147_sin16(phase);
    let value = value * sine;
    let negative = value < zero;

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base_ptr = position.as_mut_ptr() as usize;
    platform::write_u32(base_ptr, platform::read_u32(target + 0xAC));
    platform::write_u32(base_ptr + 4, platform::read_u32(target + 0xB0));
    platform::write_u32(base_ptr + 8, platform::read_u32(target + 0xB4));
    let mut packed = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        0x8006_A4B0,
        packed.as_mut_ptr() as usize as u32,
        base_ptr as u32,
    );
    call4(
        0x8019_7F00,
        platform::read_u32(DAT_80429D5C),
        0x1B9,
        packed.as_ptr() as usize as u32,
        0,
    );

    platform::write_u8(target + 0x348, negative as u8);
    write_f32(target + 0xE8, value);
    platform::write_u32(target + 0xEC, platform::read_u32(crate::platform::rel(0x80B2_EC68)));
    write_f32(target + 0xF0, zero);
}

// --- 131b.6 `0x80A94100` pair-contact record builder, counter variant -------

/// Counter-driven sibling of [`fn_80ae69e0`].
///
/// Instead of the `0x8009F630` contact word this variant advances the partner's
/// `+0x134` slot counter (clamped to `8`) and resolves the slot with
/// `0x8009F710(this+0x510, counter)`, and the whole slot block only runs while
/// the partner's `+0x6C` accessor byte is below `4`. The record uses the
/// `0x8042C1B0` per-side word and the three `0x8042C2D0..D8` geometry constants,
/// with `+0x428` carrying the resolved slot and `+0x431` the accessor byte.
///
/// # Original
/// - Ghidra: `FUN_80a94100` at `0x80A94100` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94100_FUN_80a94100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0x510` its slot block, `+0x414..+0x432` the
///   record.
/// - `point_src`: source of the `+0x90`/`+0x94` position pair.
/// - `pair`: record whose `+4` is the partner actor.
///
/// # Side effects
/// Advances the partner's `+0x134` counter, applies its side animation code and
/// writes the nine record words.
///
/// # Safety
/// The partner actor, its vtable and `point_src` must be live.
///
/// # Confidence
/// high - the `bVar1 < 4` gate, the counter clamp, both template blocks and the
/// `0x80B2EBD8` `z` sentinel are literal.
pub unsafe fn fn_80a94100(this: usize, point_src: usize, pair: usize) {
    let partner = platform::read_u32(pair + 4) as usize;
    let side = call2_f64_f64(
        0x8006_4A30,
        (read_f32(this + 0xAC) + read_f32(this + 0xD0)) as f64,
        (read_f32(partner + 0xAC) + read_f32(partner + 0xD0)) as f64,
    ) as u8;

    let partner_vtable = platform::read_u32(partner + 0x60) as usize;
    let class_pointer = call1(
        platform::read_u32(partner_vtable + 0x6C) as usize,
        partner as u32,
    ) as usize;
    let class = platform::read_u8(class_pointer);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, platform::read_u32(point_src + 0x90));
    platform::write_u32(base + 4, platform::read_u32(point_src + 0x94));
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(0x80B2_EBD8)));
    call2(0x8009_54D0, this as u32, base as u32);

    let mut slot = 0xFFFF_FFFFu32;
    if class < 4 {
        call3(
            0x8006_5B80,
            partner as u32,
            platform::read_u32(partner + 0x134),
            0,
        );
        let mut next = platform::read_i32(partner + 0x134) + 1;
        platform::write_i32(partner + 0x134, next);
        // observed: the raw test is `7 < n`, i.e. a clamp at 8.
        if next > 7 {
            next = 8;
            platform::write_i32(partner + 0x134, next);
        }
        slot = call2(
            0x8009_F710,
            (this + 0x510) as u32,
            platform::read_u32(partner + 0x134),
        );
    }

    platform::write_u8(this + 0x432, 1);
    platform::write_u32(
        this + 0x414,
        platform::read_u32(0x8042_C1B0 + side as usize * 4),
    );
    platform::write_u32(this + 0x418, platform::read_u32(0x8042_C2D4));
    platform::write_u32(this + 0x41C, platform::read_u32(0x8042_C2D8));
    platform::write_u32(this + 0x420, platform::read_u32(0x8042_C2D0));
    platform::write_u32(this + 0x424, platform::read_u32(crate::platform::rel(0x80B2_EBC8)));
    platform::write_u32(this + 0x428, slot);
    platform::write_u32(this + 0x42C, platform::read_u32(crate::platform::rel(0x80B2_EBD0)));
    platform::write_u8(this + 0x430, side);
    platform::write_u8(this + 0x431, class);
}
