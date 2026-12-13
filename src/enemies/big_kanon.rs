//! `daEnBigKanon_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Rebuilds the `daEnKanon_c` `+0x54C` matrix, applies the `+0x834` sway and
/// caches nodes 3, 6 and 8.
///
/// The body rotates the position by the three angles, builds the matrix at
/// `+0x7C`, translates it by `(0, +0x834, 0)` and by `(0, -0x834, 0)` through
/// `0x801C0540`, commits the result to the `+0x54C` holder with the `+0xDC`
/// scale, and copies the translations of nodes 3, 6 and 8 to `+0x75C`,
/// `+0x744` and `+0x750` (three words each).
///
/// # Original
/// - Ghidra: `FUN_80a9ec50` at `0x80A9EC50` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ec50_FUN_80a9ec50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor; sway `+0x834`, holder `+0x54C`.
///
/// # Side effects
/// Rewrites `+0x7C`, the `+0x54C` holder and nine cached words.
///
/// # Safety
/// The holder and its nodes 3, 6 and 8 must be valid.
///
/// # Confidence
/// high - the rotations, the two translations, the three node indices and the
/// nine stores are literal.
pub unsafe fn fn_80a9ec50(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        W118_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        W118_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        W118_FN_8016EDD0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );

    let zero = read_f32(crate::platform::rel(W118_DAT_80B2F2F4)) as f64;
    let sway = read_f32(actor + 0x834) as f64;
    let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        W118_FN_801C0BD0,
        zero,
        sway,
        zero,
        translation.as_mut_ptr() as u32,
    );
    call3(
        W118_FN_801C0540,
        (actor + 0x7C) as u32,
        translation.as_mut_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        W118_FN_8016ECB0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        W118_FN_8016EEF0,
        (actor + 0x7C) as u32,
        value.as_mut_ptr() as u32,
    );

    let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        W118_FN_801C0BD0,
        zero,
        -sway,
        zero,
        translation.as_mut_ptr() as u32,
    );
    call3(
        W118_FN_801C0540,
        (actor + 0x7C) as u32,
        translation.as_mut_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    call2(
        W118_FN_8016A170,
        (actor + 0x54C) as u32,
        (actor + 0x7C) as u32,
    );
    call2(
        W118_FN_8016A150,
        (actor + 0x54C) as u32,
        (actor + 0xDC) as u32,
    );
    call2(W118_FN_8016A1A0, (actor + 0x54C) as u32, 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        W118_FN_80168180,
        (actor + 0x54C) as u32,
        3,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x75C, matrix[3]);
    platform::write_u32(actor + 0x760, matrix[7]);
    platform::write_u32(actor + 0x764, matrix[11]);

    call3(
        W118_FN_80168180,
        (actor + 0x54C) as u32,
        6,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x744, matrix[3]);
    platform::write_u32(actor + 0x748, matrix[7]);
    platform::write_u32(actor + 0x74C, matrix[11]);

    call3(
        W118_FN_80168180,
        (actor + 0x54C) as u32,
        8,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x750, matrix[3]);
    platform::write_u32(actor + 0x754, matrix[7]);
    platform::write_u32(actor + 0x758, matrix[11]);
}

/// Rebuilds the six `karon_parts` node matrices of the `daEnKanon_c` actor.
///
/// Six iterations (node positions at `+0x768`, angles at `+0x7F8`, both
/// `0xC`/`6` bytes apart) rotate the position, build the `+0x7C` matrix, write
/// pitch/yaw/roll and commit the matrix plus the `+0xDC` scale to the holder at
/// `+0x58C + n * 0x40`.
///
/// # Original
/// - Ghidra: `FUN_80a9ee00` at `0x80A9EE00` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ee00_FUN_80a9ee00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the actor is the incoming `r3`
///   (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the `daEnKanon_c` actor, passed in `r3`.
///
/// # Side effects
/// Rewrites `+0x7C` and the six part holders.
///
/// # Safety
/// All six node records and holders must be valid.
///
/// # Confidence
/// medium - the loop count, the strides, the six calls and the angle order are
/// literal.
pub unsafe fn fn_80a9ee00(actor: usize) {
    let mut index = 0;
    let mut position_offset = 0usize;
    let mut angle_offset = 0usize;
    let mut holder = actor + 0x58C;

    while index < 6 {
        let mut position = crate::platform::GuestLocal::new( [
            read_f32(actor + 0x768 + position_offset),
            read_f32(actor + 0x76C + position_offset),
            read_f32(actor + 0x770 + position_offset),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [
            platform::read_u16(actor + 0x7F8 + angle_offset),
            platform::read_u16(actor + 0x7FA + angle_offset),
            platform::read_u16(actor + 0x7FC + angle_offset),
        ]);
        call3(
            W118_FN_80064AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1,
        );
        call4_f64x3(
            W118_FN_801C0BD0,
            position[0] as f64,
            position[1] as f64,
            position[2] as f64,
            (actor + 0x7C) as u32,
        );

        let mut value = crate::platform::GuestLocal::new( [angles[1]]);
        call2(
            W118_FN_8016EDD0,
            (actor + 0x7C) as u32,
            value.as_mut_ptr() as u32,
        );
        let mut value = crate::platform::GuestLocal::new( [angles[0]]);
        call2(
            W118_FN_8016ECB0,
            (actor + 0x7C) as u32,
            value.as_mut_ptr() as u32,
        );
        let mut value = crate::platform::GuestLocal::new( [angles[2]]);
        call2(
            W118_FN_8016EEF0,
            (actor + 0x7C) as u32,
            value.as_mut_ptr() as u32,
        );

        call2(W118_FN_8016A170, holder as u32, (actor + 0x7C) as u32);
        call2(W118_FN_8016A150, holder as u32, (actor + 0xDC) as u32);
        call2(W118_FN_8016A1A0, holder as u32, 0);

        index += 1;
        position_offset += 0xC;
        angle_offset += 6;
        holder += 0x40;
    }
}

/// `daEnKanon_c` state gate: enters `Damage` unless the stage reports mode `2`.
///
/// `0x800964A0` returns `0` (report success, `1`), `2` (report `0`, no change)
/// or anything else, in which case the `+0x394` controller state is cached at
/// `+0x844`, `+0x876` and `+0x868` are cleared and the actor enters
/// `0x80B74708` (`Damage`).
///
/// # Original
/// - Ghidra: `FUN_80a9efe0` at `0x80A9EFE0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9efe0_FUN_80a9efe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Returns
/// `1` for stage mode `0`, `0` for mode `2` and for the damage entry.
///
/// # Side effects
/// May write `+0x844`, `+0x876`, `+0x868` and switch state.
///
/// # Safety
/// The `+0x394` controller and the class vtable must be valid.
///
/// # Confidence
/// medium - the three modes, the stores and the state switch are literal; the
/// meaning of the `0x800964A0` result is inferred from the return values.
pub unsafe fn fn_80a9efe0(actor: usize, cc: u32, other: u32) -> u32 {
    // `dEn_c::Enfumi_check(this, cc, other, 0)`.
    let mode = call4(W118_FN_800964A0, actor as u32, cc, other, 0);
    if mode == 0 {
        return 1;
    }
    if mode == 2 {
        return 0;
    }

    let state = controller_state(actor + 0x394);
    platform::write_u32(actor + 0x844, state as u32);
    platform::write_u8(actor + 0x876, 0);
    switch_state(actor, crate::platform::rel(W118_STATE_80B74708));
    platform::write_u16(actor + 0x868, 0);
    0
}

/// `daEnKanon_c` contact callback: reports the touch, updates the facing and
/// leaves `Turn` for `Walk`.
///
/// The `+0x848` word must be clear. The other actor's `+0x60` vtable slot
/// `+0x3F4` is asked whether it touched this actor; when it answers non-zero
/// the facing byte `+0x348` is recomputed from the two `+0xAC + 0xD0` heights
/// (unless the actor is already in `GetUp`), a `Turn` state switches to
/// `Walk`, and the side angle/speed pair is refreshed from `0x80B2F234` /
/// `0x80B2F240` (again unless in `GetUp`).
///
/// # Original
/// - Ghidra: `FUN_80a9f080` at `0x80A9F080` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f080_FUN_80a9f080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
/// - `event`: collision event whose `+0x4` word is the other actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x102`, `+0xE8` and may switch to `Walk`.
///
/// # Safety
/// Both actors and their vtables must be live.
///
/// # Confidence
/// medium - the guards, the three name tests and every store are literal; the
/// byte return of `0x80064A30` and the `+0x3F4` slot role are inferred.
pub unsafe fn fn_80a9f080(actor: usize, event: usize) {
    if platform::read_u32(actor + 0x848) != 0 {
        return;
    }

    let other = platform::read_u32(event + 4) as usize;
    let vtable = platform::read_u32(other + 0x60) as usize;
    if call3(
        platform::read_u32(vtable + 0x3F4) as usize,
        other as u32,
        actor as u32,
        0,
    ) == 0
    {
        return;
    }

    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(W118_STATE_80B74788)) == 0 {
        let side = call2_f64_f64(
            W118_FN_80064A30,
            (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
            (read_f32(actor + 0xAC) + read_f32(actor + 0xD0)) as f64,
        ) as u8;
        platform::write_u8(actor + 0x348, side);
    }

    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(W118_STATE_80B74688)) != 0 {
        switch_state(actor, crate::platform::rel(W118_STATE_80B74648));
    }

    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(W118_STATE_80B74788)) == 0 {
        let side = platform::read_u8(actor + 0x348) as usize;
        platform::write_u16(
            actor + 0x102,
            platform::read_u16(crate::platform::rel(W118_DAT_80B2F234) + side * 2),
        );
        platform::write_u32(
            actor + 0xE8,
            platform::read_u32(crate::platform::rel(W118_DAT_80B2F240) + side * 4),
        );
    }
}

/// `daEnKanon_c` second contact handler: flash record, `Wm_mr_softhit` and a
/// state-dependent sound.
///
/// The body mirrors the `pukupuku` handler: the two wide constants and the
/// contacting actor's class byte feed `0x800E20A0`, the `+0x90`/`0x94` contact
/// words raise `Wm_mr_softhit`, the controller state is cached at `+0x844`, the
/// `+0x868` latch is set when `+0x872` is clear, and sound `0x1D5` (when
/// `+0x872 == 1`) or `0x1D2` is requested at the actor position plus
/// `+0xD0..+0xD8`.
///
/// # Original
/// - Ghidra: `FUN_80a9f460` at `0x80A9F460` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f460_FUN_80a9f460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`). The
///   `_savegpr_27` prologue (`0x802DCD74`) was never modelled; the four
///   arguments are the incoming `r3`..`r6` (`mr r27,r3`, `mr r28,r4`,
///   `mr r29,r5`, `mr r30,r6`).
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor (incoming `r3`).
/// - `contact`: contact record whose `+0x90`/`0x94` words hold the point (`r4`).
/// - `record`: collision event whose `+0x4` word is the contacting actor (`r5`).
/// - `variant`: `0` selects `0x8009F5F0`, any other value `0x8009F690` (`r6`).
///
/// # Side effects
/// Builds the flash record, spawns one effect, writes `+0x844`/`+0x868` and
/// plays one sound.
///
/// # Safety
/// The contact record, the attacker's vtable and the sound manager must be
/// valid.
///
/// # Confidence
/// medium - every call, index and store is literal; the arguments are the
/// incoming `r3`..`r6` and the float width of the two wide constants is
/// inferred.
pub unsafe fn fn_80a9f460(actor: usize, contact: usize, record: usize, variant: u32) {
    let target = platform::read_u32(record + 4) as usize;
    let class = if target != 0 {
        let vtable = platform::read_u32(target + 0x60) as usize;
        let name = call1(platform::read_u32(vtable + 0x6C) as usize, target as u32) as usize;
        platform::read_u8(name) as i8 as i32
    } else {
        -1
    };

    let variant_id = if variant == 0 {
        call1(W118_FN_8009F5F0, target as u32)
    } else {
        call1(W118_FN_8009F690, target as u32)
    };
    call6_f64x2(
        W118_FN_800E20A0,
        read_f32(DAT_8042CC88) as f64,
        read_f32(DAT_8042CC8C) as f64,
        platform::read_u32(DAT_8042A050),
        actor as u32,
        variant_id,
        class as u32,
    );

    let mut point = crate::platform::GuestLocal::new( [
        platform::read_u32(contact + 0x90),
        (read_f32(contact + 0x94) + read_f32(crate::platform::rel(W118_DAT_80B2F2FC))).to_bits(),
        platform::read_u32(crate::platform::rel(W118_DAT_80B2F300)),
    ]);
    call5(
        W118_FN_8008F9F0,
        // observed 0x80A9F524: `lis r3,0x80b5` + `addi r3,r3,10264` = 0x80B52818.
        crate::platform::rel(0x80B5_2818u32) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );

    let state = controller_state(actor + 0x394);
    platform::write_u32(actor + 0x844, state as u32);
    if platform::read_u16(actor + 0x872) == 0 {
        platform::write_u16(actor + 0x868, 1);
    }

    let manager = platform::read_u32(DAT_80429D5C);
    let mut sound_position = crate::platform::GuestLocal::new( [
        (read_f32(actor + 0xAC) + read_f32(actor + 0xD0)).to_bits(),
        (read_f32(actor + 0xB0) + read_f32(actor + 0xD4)).to_bits(),
        (read_f32(actor + 0xB4) + read_f32(actor + 0xD8)).to_bits(),
    ]);
    if platform::read_u16(actor + 0x872) == 1 {
        // observed: `bl 0x8006A4B0` projects the position into an 8-byte
        // record first; the effect gets the record.
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(0x8006_A4B0, record.as_mut_ptr() as u32, sound_position.as_ptr() as u32);
        call4(
            W118_FN_80197F00,
            manager,
            0x1D5,
            record.as_mut_ptr() as u32,
            0,
        );
    } else {
        // observed: `bl 0x8006A4B0` projects the position into an 8-byte
        // record first; the effect gets the record.
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(0x8006_A4B0, record.as_mut_ptr() as u32, sound_position.as_ptr() as u32);
        call4(
            W118_FN_80197F00,
            manager,
            0x1D2,
            record.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Plays SE `0x1D2` at the actor once its `+0x872` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_80a9f770` at `0x80A9F770` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f770_FUN_80a9f770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x872` is a `u16` gate and `+0xAC` the sound position.
///
/// # Side effects
/// Calls `0x80A9F750(this)` when the gate is zero, copies `+0xAC` into a `Vec3`
/// and calls `0x80197F00(0x80429D5C, 0x1D2, &pos, 0)`.
///
/// # Safety
/// The actor and the sound context must be live.
///
/// # Confidence
/// medium - every instruction is literal, but the 28-byte callee
/// `0x80A9F750` also reads `r4`, which this stream never sets; only its `r3`
/// argument is reproduced here.
pub unsafe fn fn_80a9f770(this: usize, param: u32) {
    if platform::read_u16(this + 0x872) != 0 {
        return;
    }

    // observed: 0x80A9F750 reads `r4`, which is still the incoming one.
    let _ = call2(crate::platform::rel(W135_FN_80A9F750), this as u32, param);

    let mut pos = crate::platform::GuestLocal::new( [0u32; 3]);
    let _ = call2(
        W135_FN_8006A4B0,
        pos.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let _ = call4(
        W135_FN_80197F00,
        platform::read_u32(W135_PTR_80429D5C),
        0x1D2,
        pos.as_ptr() as u32,
        0,
    );
}

/// Allocates and constructs the `0x880`-byte actor whose class vtable is
/// `0x80B52918`.
///
/// # Original
/// - Ghidra: `FUN_80a9e5b0` at `0x80A9E5B0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e5b0_FUN_80a9e5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocation size `0x880` is the only immediate.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Fills the base actor, installs the class vtable at `+0x60` and the record
/// descriptor at `+0x524`, builds the `+0x52C`/`+0x54C` holders, registers the
/// six `0x40`-byte and two six-entry `0xC`-byte record arrays and installs the
/// `+0x70C` descriptor.
///
/// # Safety
/// The engine allocator and the three registration helpers must be live.
///
/// # Confidence
/// medium - all five calls, both `0x802DC9A0` registrations and every store are
/// literal; `0x80094E80`'s receiver is the fresh allocation left in `r3`, which
/// the export drops, and the callee roles are inferred from the record layouts.
pub unsafe fn fn_80a9e5b0() -> usize {
    let actor = call1(W135_FN_801628C0, 0x880) as usize;
    if actor == 0 {
        return 0;
    }

    // observed: no instruction reloads `r3` after the allocator, so the base
    // constructor receives the fresh object.
    let _ = call1(W135_FN_80094E80, actor as u32);

    platform::write_u32(actor + 0x60, crate::platform::rel(W135_DAT_80B52918) as u32);
    platform::write_u32(actor + 0x524, crate::platform::rel(W135_DAT_80B52B98) as u32);
    platform::write_u32(actor + 0x528, actor as u32);
    let _ = call1(W135_FN_80069020, (actor + 0x52C) as u32);
    platform::write_u32(actor + 0x548, 0);
    let _ = call1(W135_FN_80169CD0, (actor + 0x54C) as u32);
    let _ = call5(
        W135_FN_802DC9A0,
        (actor + 0x58C) as u32,
        W135_FN_80169CD0 as u32,
        W135_FN_80169D20 as u32,
        0x40,
        6,
    );

    let _ = call1(W135_FN_80168D10, (actor + 0x70C) as u32);
    platform::write_u32(actor + 0x70C, crate::platform::rel(W135_DAT_80B330E0) as u32);
    let _ = call5(
        W135_FN_802DC9A0,
        (actor + 0x768) as u32,
        crate::platform::rel(W135_DAT_80A2FC50) as u32,
        crate::platform::rel(W135_THUNK_80A00200),
        0xC,
        6,
    );
    let _ = call5(
        W135_FN_802DC9A0,
        (actor + 0x7B0) as u32,
        crate::platform::rel(W135_DAT_80A2FC50) as u32,
        crate::platform::rel(W135_THUNK_80A00200),
        0xC,
        6,
    );

    actor
}

/// Cancels the shared sound unless the other object reports a low state byte.
///
/// The `+0x1080` byte is loaded with `lbz`, sign-extended with `extsb`, and
/// compared signed against `7`; values below `7` return without a call.
///
/// # Original
/// - Ghidra: `FUN_80a9f750` at `0x80A9F750` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f750_FUN_80a9f750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_self`: the incoming `r3`; the body never reads it before the global
///   load overwrites it.
/// - `other`: the incoming `r4`, the object whose `+0x1080` state byte gates
///   the call. All three callers (`0x80A9F770`, `0x80A9F7E0`, `0x80A9F850`)
///   pass their own second argument through untouched.
///
/// # Side effects
/// Tail-branches to `0x800CE8C0(*(u32*)0x80429FB0)` when the byte is `>= 7`.
///
/// # Safety
/// `other` must be a live object; the manager word is BSS.
///
/// # Confidence
/// medium - the load, the signed compare and the tail target are exact; the
/// only inferred datum is the caller-side name of `r4` (the conditional part
/// recorded by `docs/SPEC_WAVE139_ENEMIES.md` and wave 135).
pub unsafe fn fn_80a9f750(_self: usize, other: usize) {
    let state = (platform::read_u8(other + 0x1080) as i8) as i32;
    // observed: `extsb` then `cmpi` against 7, `bltlr`.
    if state < 7 {
        return;
    }
    let sound = platform::read_u32(W140_PTR_80429FB0);
    let _ = call1(W140_FN_800CE8C0, sound);
}

/// Binds `g3d/karon.brres`, the `karon` model and its `karon_partsA` family.
///
/// The `+0x52C` holder is reset, the archive loaded, the model bound to the
/// `+0x54C` body holder with id `0x20`, attached to `+0x524`, and the `karon`
/// clip is bound to `+0x70C`. A six-entry loop then binds the six
/// `karon_partsA..` names to the `+0x58C + n * 0x40` holders.
///
/// # Original
/// - Ghidra: `FUN_80a9faf0` at `0x80A9FAF0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9faf0_FUN_80a9faf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Side effects
/// Loads the model and initialises seven holders.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, the six-entry table and every call are literal.
pub unsafe fn fn_80a9faf0(actor: usize) {
    call5(
        W118_FN_800690C0,
        (actor + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        W118_FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W118_STR_80B528B0) as u32,
        crate::platform::rel(W118_STR_80B528A0) as u32,
    );
    platform::write_u32(actor + 0x548, resource);

    let model = call2(
        W118_FN_80239E30,
        (actor + 0x548) as u32,
        crate::platform::rel(W118_STR_80B528B0) as u32,
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call6(
        W118_FN_80169D90,
        (actor + 0x54C) as u32,
        model_word.as_mut_ptr() as u32,
        (actor + 0x52C) as u32,
        0x20,
        1,
        0,
    );
    call1(W118_FN_80064BD0, (actor + 0x54C) as u32);
    call2(
        W118_FN_8016A000,
        (actor + 0x54C) as u32,
        (actor + 0x524) as u32,
    );

    let clip = call2(
        W118_FN_8023A0B0,
        (actor + 0x548) as u32,
        crate::platform::rel(W118_DAT_80B528B8) as u32,
    );
    // unknown: adjacent stack slots; the callee may read more than one word
    // from each pointer.
    let mut body_word = crate::platform::GuestLocal::new( [model]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        W118_FN_801650D0,
        (actor + 0x70C) as u32,
        body_word.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        (actor + 0x52C) as u32,
        0,
    );
    call4(
        W118_FN_801651F0,
        (actor + 0x70C) as u32,
        (actor + 0x54C) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W118_FN_80169F80,
        read_f32(crate::platform::rel(W118_DAT_80B2F2E0)) as f64,
        (actor + 0x54C) as u32,
        (actor + 0x70C) as u32,
    );

    let mut index = 0usize;
    let mut holder = actor + 0x58C;
    while index < 6 {
        let part = call2(
            W118_FN_80239E30,
            (actor + 0x548) as u32,
            platform::read_u32(crate::platform::rel(W118_PTR_80B52888) + index * 4),
        );
        let mut word = crate::platform::GuestLocal::new( [part]);
        call6(
            W118_FN_80169D90,
            holder as u32,
            word.as_mut_ptr() as u32,
            (actor + 0x52C) as u32,
            0x20,
            1,
            0,
        );
        call1(W118_FN_80064BD0, holder as u32);
        holder += 0x40;
        index += 1;
    }
    call1(W118_FN_800690E0, (actor + 0x52C) as u32);
}

/// `daEnKanon_c` hit-box test at the actor position.
///
/// The four-word box is built from `+0x320`, `+0x324`, `+0x318 * 0x80B2F350`
/// and `+0x31C * 0x80B2F350`, then `0x80064DA0` is asked about the actor
/// position and the side byte `+0x349`. A hit retires the actor through
/// `0x80064D10(actor, +0x390)`.
///
/// # Original
/// - Ghidra: `FUN_80a9fde0` at `0x80A9FDE0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9fde0_FUN_80a9fde0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Returns
/// `true` when the box hit.
///
/// # Side effects
/// May retire the actor.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the box words, the scale and the two calls are literal; the role
/// of the `0x80064DA0`/`0x80064D10` pair is inferred from the retire call.
pub unsafe fn fn_80a9fde0(actor: usize) -> bool {
    let mut box_ = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x320),
        platform::read_u32(actor + 0x324),
        (read_f32(crate::platform::rel(W118_DAT_80B2F350)) * read_f32(actor + 0x318)).to_bits(),
        (read_f32(crate::platform::rel(W118_DAT_80B2F350)) * read_f32(actor + 0x31C)).to_bits(),
    ]);
    let hit = call4(
        W118_FN_80064DA0,
        actor as u32,
        (actor + 0xAC) as u32,
        box_.as_mut_ptr() as u32,
        platform::read_u8(actor + 0x349) as u32,
    );
    if hit != 0 {
        call2(
            W118_FN_80064D10,
            actor as u32,
            platform::read_u8(actor + 0x390) as u32,
        );
    }
    hit != 0
}

/// Starts the `daEnKanon_c` contact reaction when the actor is in Walk/Turn.
///
/// The body queries `0x800665A0` with `0x80429D40`; when that returns non-zero
/// and `+0x85E` is clear, it asks the `+0x394` owner for its state object. If
/// neither `Walk` (`0x80B74648`) nor `Turn` (`0x80B74688`) is active, the
/// body returns without changing anything. Otherwise it sets `+0x85E = 1`,
/// `+0x860 = 0`, and `+0x864 = 0x800`.
///
/// # Original
/// - Ghidra: `FUN_80aa0370` at `0x80AA0370` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0370_FUN_80aa0370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Queries the owner vtable and may write the three reaction fields.
///
/// # Safety
/// The owner at `+0x394` and both vtables must be valid.
///
/// # Confidence
/// high - both state probes and the three stores are explicit.
pub unsafe fn fn_80aa0370(actor: usize) {
    let active = call1(FN_800665A0, platform::read_u32(0x8042_9D40));
    if active == 0 || platform::read_u16(actor + 0x85E) != 0 {
        return;
    }

    let owner = call1(
        platform::read_u32(platform::read_u32(actor + 0x394) as usize + 0x28) as usize,
        (actor + 0x394) as u32,
    ) as usize;
    let walk = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(0x80B7_4648),
    );

    if walk == 0 {
        let owner_again = call1(
            platform::read_u32(platform::read_u32(actor + 0x394) as usize + 0x28) as usize,
            (actor + 0x394) as u32,
        ) as usize;
        let turn = call2(
            platform::read_u32(platform::read_u32(owner_again) as usize + 0x14) as usize,
            owner_again as u32,
            crate::platform::rel(0x80B7_4688),
        );
        if turn == 0 {
            return;
        }
    }

    platform::write_u16(actor + 0x85E, 1);
    platform::write_u32(actor + 0x860, 0);
    platform::write_u32(actor + 0x864, 0x800);
}

/// Advances the `daEnKanon_c` reaction timer.
///
/// With `+0x85E` set, the body subtracts `0x20` from `+0x864` (floor `0x80`),
/// adds the step to `+0x860`, adds it to the signed angle at `+0x85C`, and
/// clears all three fields once `+0x860` reaches `0x10000`.
///
/// # Original
/// - Ghidra: `FUN_80aa0450` at `0x80AA0450` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0450_FUN_80aa0450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x85C`/`+0x85E`/`+0x860`/`+0x864`.
///
/// # Safety
/// `actor` must be writable through `+0x866`.
///
/// # Confidence
/// high - the floor, the accumulator and the wrap point are explicit.
pub unsafe fn fn_80aa0450(actor: usize) {
    if platform::read_u16(actor + 0x85E) == 0 {
        return;
    }

    let mut step = platform::read_u32(actor + 0x864).wrapping_sub(0x20);
    if step < 0x81 {
        step = 0x80;
    }
    platform::write_u32(actor + 0x864, step);

    let accumulated = platform::read_u32(actor + 0x860).wrapping_add(step);
    platform::write_u32(actor + 0x860, accumulated);
    let angle = platform::read_u16(actor + 0x85C).wrapping_add(step as u16);
    platform::write_u16(actor + 0x85C, angle);

    if accumulated < 0x10000 {
        return;
    }
    platform::write_u32(actor + 0x860, 0);
    platform::write_u16(actor + 0x85C, 0);
    platform::write_u16(actor + 0x85E, 0);
}
