//! `daEnBarnar_c`: 18 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `daEnBaramakiGesso_c` actor (size `0x998`).
///
/// Observed layout: class vtable `0x80B33F5C` at `+0x060`; the usual
/// `+0x524` sub-object and `+0x544` list; then a repeated pair of small
/// holder/owner blocks at `+0x584` and `+0x5F4`, each initialised with
/// `0x803295D8`, rewritten to `0x80329578`, and given an `0x8016A5E0`
/// sub-object at `+0x594`/`+0x604`. An animation object sits at `+0x62C`,
/// and two helper objects with vtable `0x80329958` sit at `+0x744`/`+0x86C`.
///
/// # Original
/// - Ghidra: `FUN_80a07280` at `0x80A07280` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07280_FUN_80a07280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]. The function has no return
/// value in the export; callers use the profile/actor registration path.
///
/// # Confidence
/// high - allocation size and every store are explicit; the class label comes
/// from the adjacent `daEnBaramakiGesso_c` state table.
pub unsafe fn alloc_baramaki_gesso_actor() -> usize {
    let base = call1(FN_801628C0, 0x998) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_3F5C));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        platform::write_u32(base + 0x584, 0);
        platform::write_u32(base + 0x588, 0x8032_95D8);
        platform::write_u32(base + 0x58C, 0);
        platform::write_u32(base + 0x590, 0);
        call1(FN_8016A5E0, (base + 0x594) as u32);
        platform::write_u32(base + 0x588, 0x8032_9578);
        platform::write_u32(base + 0x5B0, 0);
        call1(FN_80169CD0, (base + 0x5B4) as u32);
        platform::write_u32(base + 0x5F4, 0);
        platform::write_u32(base + 0x5F8, 0x8032_95D8);
        platform::write_u32(base + 0x5FC, 0);
        platform::write_u32(base + 0x600, 0);
        call1(FN_8016A5E0, (base + 0x604) as u32);
        platform::write_u32(base + 0x5F8, 0x8032_9578);
        platform::write_u32(base + 0x620, 0);
        call1(FN_8007F7A0, (base + 0x62C) as u32);
        call1(FN_802D7AA0, (base + 0x744) as u32);
        platform::write_u32(base + 0x744, 0x8032_9958);
        platform::write_u32(base + 0x858, 0);
        platform::write_u32(base + 0x85C, 0);
        platform::write_u8(base + 0x860, 0);
        platform::write_u8(base + 0x861, 0);
        platform::write_u32(base + 0x864, 0);
        platform::write_u32(base + 0x868, 0);
        call1(FN_802D7AA0, (base + 0x86C) as u32);
        platform::write_u32(base + 0x86C, 0x8032_9958);
        platform::write_u32(base + 0x980, 0);
        platform::write_u32(base + 0x984, 0);
        platform::write_u8(base + 0x988, 0);
        platform::write_u8(base + 0x989, 0);
        platform::write_u32(base + 0x98C, 0);
        platform::write_u32(base + 0x990, 0);
    }
    base // r3: the new actor, or 0 (`mr r3,r28`)
}

/// Binds the `fire_cannon` model to the `daEnBaramakiGesso_c` actor.
///
/// The model is loaded as `g3d/fire_cannon.brres` under the name
/// `fire_cannon` (`0x80B33F00`/`0x80B33EE8`), stored at `+0x540`, and then
/// handed to [`fn_80a07600`] and [`fn_80a076e0`] for the body and effect
/// holders.
///
/// # Original
/// - Ghidra: `FUN_80a07580` at `0x80A07580` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07580_FUN_80a07580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Allocates the model, writes `+0x540`, and fills the holders through the two
/// local helpers.
///
/// # Safety
/// The resource manager at `0x8042A038` and the holder objects must be valid.
///
/// # Confidence
/// high - both asset strings and the call order are explicit.
pub unsafe fn fn_80a07580(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        // "fire_cannon"
        crate::platform::rel(0x80B3_3F00),
        // "g3d/fire_cannon.brres"
        crate::platform::rel(0x80B3_3EE8),
    );
    platform::write_u32(actor + 0x540, model);

    platform::in_frame(crate::platform::rel(0x80A0_7600u32), || fn_80a07600(actor));
    platform::in_frame(crate::platform::rel(0x80A0_76E0u32), || fn_80a076e0(actor));
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Binds the `fire_cannon` body holder at `+0x544` and its clip at `+0x588`.
///
/// The body is looked up by the name `fire_cannon`; its clip is stored at
/// `+0x584` and bound through `0x80167420`. The blend at `0x80B2AAF0` is
/// applied to the `+0x588` holder.
///
/// # Original
/// - Ghidra: `FUN_80a07600` at `0x80A07600` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07600_FUN_80a07600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor with the model already at `+0x540`.
///
/// # Side effects
/// Writes `+0x544`, `+0x584` and `+0x588`.
///
/// # Safety
/// The model at `+0x540` must be loaded.
///
/// # Confidence
/// high - every holder offset and binder argument is explicit.
pub unsafe fn fn_80a07600(actor: usize) {
    let body = call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(0x80B3_3F00));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);

    let clip = call2(FN_8023A270, (actor + 0x540) as u32, crate::platform::rel(0x80B3_3F00));
    platform::write_u32(actor + 0x584, clip);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call6(
        FN_80167420,
        (actor + 0x588) as u32,
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let mut clip_ptr = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x584)]);
    call5(
        FN_80167800,
        (actor + 0x588) as u32,
        (actor + 0x544) as u32,
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_AAF0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x588) as u32,
    );
}

/// Binds the `fire_effect1x3_right` effect holder at `+0x5B4`.
///
/// The effect name and clip are selected from two pointer tables at
/// `0x80B33ED8` and `0x80B33EE0` by the actor index at `+0x740`. The clip is
/// stored at `+0x5F4` and bound through `0x80167420` at `+0x5F8`; the blend at
/// `0x80B2AAF0` is applied to `+0x5B4`.
///
/// # Original
/// - Ghidra: `FUN_80a076e0` at `0x80A076E0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a076e0_FUN_80a076e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Writes `+0x5B4`, `+0x5F4` and `+0x5F8`.
///
/// # Safety
/// The model at `+0x540` must be loaded and `+0x740` must index a valid
/// effect pair.
///
/// # Confidence
/// high - the table addresses and holder offsets are explicit; the table
/// values themselves live in the REL data section.
pub unsafe fn fn_80a076e0(actor: usize) {
    let index = platform::read_u32(actor + 0x740) as usize;
    let effect_name = platform::read_u32(crate::platform::rel(0x80B3_3ED8) + index * 4);
    let effect_clip = platform::read_u32(crate::platform::rel(0x80B3_3EE0) + index * 4);

    let body = call2(FN_80239E30, (actor + 0x540) as u32, effect_name);
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        FN_80169D90,
        (actor + 0x5B4) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x5B4) as u32);

    let clip = call2(FN_8023A270, (actor + 0x540) as u32, effect_clip);
    platform::write_u32(actor + 0x5F4, clip);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call6(
        FN_80167420,
        (actor + 0x5F8) as u32,
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let mut clip_ptr = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x5F4)]);
    call5(
        FN_80167800,
        (actor + 0x5F8) as u32,
        (actor + 0x5B4) as u32,
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_AAF0)) as f64,
        (actor + 0x5B4) as u32,
        (actor + 0x5F8) as u32,
    );
}

/// Per-frame update for the fire-cannon helpers.
///
/// Runs the body holder's `+0x14` slot, asks the actor vtable `+0x2A0` whether
/// the effect should also advance, and if so runs the effect holder's `+0x14`
/// slot. Always reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a077d0` at `0x80A077D0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a077d0_FUN_80a077d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Two or three virtual calls.
///
/// # Safety
/// The `+0x544`/`+0x5B4` holders and the class vtable must be valid.
///
/// # Confidence
/// high - the three vtable slots and the branch are explicit.
pub unsafe fn fn_80a077d0(actor: usize) -> u32 {
    let body_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(body_vtable + 0x14) as usize,
        (actor + 0x544) as u32,
    );

    let actor_vtable = platform::read_u32(actor + 0x60) as usize;
    let advance_effect = call1(platform::read_u32(actor_vtable + 0x2A0) as usize, actor as u32);
    if advance_effect != 0 {
        let effect_vtable = platform::read_u32(actor + 0x5B4) as usize;
        call1(
            platform::read_u32(effect_vtable + 0x14) as usize,
            (actor + 0x5B4) as u32,
        );
    }
    1
}

/// Advances the animation object at `+0x62C`.
///
/// # Original
/// - Ghidra: `FUN_80a07900` at `0x80A07900` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07900_FUN_80a07900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One animation call.
///
/// # Safety
/// The `+0x62C` object must be constructed.
///
/// # Confidence
/// high - the single call and return are explicit.
pub unsafe fn fn_80a07900(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x62C) as u32);
    1
}

/// Spawns the indexed `Wm_en_fireburner3ind` effect through the `+0x744`
/// helper.
///
/// The helper matrix is copied from `+0x710` into a 28-byte scratch buffer,
/// the angle vector is `(0, 0, actor[+0x104] - 0x4000)` and the name is read
/// from the pointer table at `0x80B33F40` by the actor index at `+0x740`.
/// The virtual `+0xA0` slot receives `(helper, name, 0, matrix, angles, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a079a0` at `0x80A079A0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a079a0_FUN_80a079a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Emits one effect through `actor+0x744`.
///
/// # Safety
/// The helper and the name table must be valid.
///
/// # Confidence
/// high - the table address, angle bias and six-argument virtual call are
/// explicit.
pub unsafe fn fn_80a079a0(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 28]);
    call2(
        FN_8016F130,
        (actor + 0x710) as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[2] = platform::read_u16(actor + 0x104).wrapping_sub(0x4000);

    let index = platform::read_u32(actor + 0x740) as usize;
    let name = platform::read_u32(crate::platform::rel(0x80B3_3F40) + index * 4);
    let vtable = platform::read_u32(actor + 0x744) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0x744) as u32,
        name,
        0,
        matrix.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        0,
    );
}

/// Spawns the fixed `Wm_en_fireburner` effect through the `+0x86C` helper.
///
/// The name pointer is `0x80B33F48`, two bytes past the exported symbol
/// `s___Wm_en_fireburner_80b33f46` (the leading two underscores are skipped).
/// The helper matrix is copied from `+0x710`, and the angle vector is
/// `(0, 0, actor[+0x104] - 0x4000)`.
///
/// # Original
/// - Ghidra: `FUN_80a07a30` at `0x80A07A30` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07a30_FUN_80a07a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Emits one effect through `actor+0x86C`.
///
/// # Safety
/// The helper and its vtable must be valid.
///
/// # Confidence
/// high - the name address and six-argument call are explicit.
pub unsafe fn fn_80a07a30(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 28]);
    call2(
        FN_8016F130,
        (actor + 0x710) as u32,
        matrix.as_mut_ptr() as u32,
    );

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[2] = platform::read_u16(actor + 0x104).wrapping_sub(0x4000);

    let vtable = platform::read_u32(actor + 0x86C) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0x86C) as u32,
        // "Wm_en_fireburner" (0x80B33F46 + 2)
        crate::platform::rel(0x80B3_3F48),
        0,
        matrix.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        0,
    );
}

/// Places the `fire_cannon` body holder at the actor position.
///
/// The position at `+0xAC..+0xB4` and the angles at `+0x624..+0x628` are
/// rotated through `0x80064AF0`; the matrix is built at `+0x7C` and committed
/// to `+0x544`. The holder receives three copies of the constant at
/// `0x80B2AAE8` before the transform is committed.
///
/// # Original
/// - Ghidra: `FUN_80a07ab0` at `0x80A07AB0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07ab0_FUN_80a07ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and commits it to `+0x544`.
///
/// # Safety
/// The actor and its body holder must be valid.
///
/// # Confidence
/// high - every position/angle offset and commit call is explicit.
pub unsafe fn fn_80a07ab0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x624),
        platform::read_u16(actor + 0x626),
        platform::read_u16(actor + 0x628),
    ]);

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        FN_801C0BD0,
        x as f64,
        y as f64,
        z as f64,
        (actor + 0x7C) as u32,
    );

    // observed: the middle angle feeds 0x8016EDD0, the first 0x8016ECB0 and
    // the third 0x8016EEF0.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);

    let constant = platform::read_u32(crate::platform::rel(0x80B2_AAE8));
    let mut vector = crate::platform::GuestLocal::new( [constant; 3]);
    call2(
        FN_8016A150,
        (actor + 0x544) as u32,
        vector.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);
}

/// Places the fire effect holder at the actor position plus a facing offset.
///
/// The X/Y position comes from `+0xAC`/`+0xB0` plus the eight-byte entry at
/// `0x80B6E928` selected by the facing byte at `+0x348`; Z is the constant at
/// `0x80B2AAFC`. After the position/angle rotation, the matrix is built at
/// `+0x7C`, only the third angle is applied, and the result is committed to
/// `+0x5B4` with the scale vector at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80a07ba0` at `0x80A07BA0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07ba0_FUN_80a07ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBaramakiGesso_c` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and commits it to `+0x5B4`.
///
/// # Safety
/// The actor, its effect holder and the facing table must be valid.
///
/// # Confidence
/// high - the facing table stride and all commit calls are explicit.
pub unsafe fn fn_80a07ba0(actor: usize) {
    let facing = platform::read_u8(actor + 0x348) as usize;
    let mut position = crate::platform::GuestLocal::new( [
        (read_f32(actor + 0xAC) + read_f32(crate::platform::rel(0x80B6_E928) + facing * 8)).to_bits(),
        (read_f32(actor + 0xB0) + read_f32(crate::platform::rel(0x80B6_E92C) + facing * 8)).to_bits(),
        read_f32(crate::platform::rel(0x80B2_AAFC)).to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        FN_801C0BD0,
        x as f64,
        y as f64,
        z as f64,
        (actor + 0x7C) as u32,
    );

    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x5B4) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x5B4) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x5B4) as u32, 0);
}

// --- `0x80A08120..0x80A086D0`: the `lift_taru` lift actor. ---

/// Frees one object of the `lift_taru` family and returns it.
///
/// # Original
/// - Ghidra: `FUN_80a08120` at `0x80A08120` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08120_FUN_80a08120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `mode`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn fn_80a08120(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Five-link `+0x30` chain walker of the `lift_taru` family.
///
/// Same shape as [`fn_80a05ac0`]: each link's vtable slot `+0x0C` is called
/// with the link as receiver; a non-zero answer returns the *current* object,
/// and after five zero answers the walk recurses on the last link's `+0x30`.
///
/// # Original
/// - Ghidra: `FUN_80a08260` at `0x80A08260` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08260_FUN_80a08260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The matching object, or the recursive result past five links.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every link and its vtable must be readable.
///
/// # Confidence
/// high - the unrolled window, the predicate slot and the recursion are
/// literal.
pub unsafe fn fn_80a08260(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = child;
    }
    platform::in_frame(crate::platform::rel(0x80A0_8260u32), || fn_80a08260(platform::read_u32(object + 0x30) as usize))
}

/// `:`-suffix name predicate of the `lift_taru` family.
///
/// Identical to [`fn_80a05ba0`] and [`fn_80a0d230`]: locate the last colon in
/// the supplied name, fetch the object's own name through virtual slot `+0x20`,
/// locate its last colon, and compare the two suffixes with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a08340` at `0x80A08340` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08340_FUN_80a08340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated; the object's vtable must be readable.
///
/// # Confidence
/// medium - the flow is literal, but the two string helpers are identified by
/// their call shape rather than by name.
pub unsafe fn fn_80a08340(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(EN83_FN_802E1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(EN83_FN_802E1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(EN83_FN_802E1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80a08400` at `0x80A08400` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08400_FUN_80a08400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80a08400(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte argument-swapping forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a08430` at `0x80A08430` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08430_FUN_80a08430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80a08400`]; only the address differs.
pub unsafe fn fn_80a08430(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 126a.4 `0x80A073B0` constant producer ----------------------------------

/// Materialises the `main.dol` word `0x80377A04`.
///
/// The body is three instructions: `lis r3,0x8037`, `addi r3,r3,0x7A04` and
/// `blr`. It is one of the module's constant producers, called by a state table
/// to obtain a fixed address.
///
/// # Original
/// - Ghidra: `FUN_80a073b0` at `0x80A073B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a073b0_FUN_80a073b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None; the body touches no memory.
///
/// # Safety
/// None: no dereference and no call.
///
/// # Confidence
/// high - all three instructions are literal in the REL and the export reduces
/// to the same constant; what the target object is stays `// unknown:`.
pub unsafe fn fn_80a073b0() -> u32 {
    W144_DAT_80377A04
}

// --- 126a.5 `0x80A073C0` constant producer ----------------------------------

/// Materialises the `main.dol` word `0x80377A04` (second slot).
///
/// Instruction-for-instruction identical to [`fn_80a073b0`]: `lis r3,0x8037`,
/// `addi r3,r3,0x7A04`, `blr`. Two adjacent 12-byte entries returning the same
/// word means two table slots share one constant.
///
/// # Original
/// - Ghidra: `FUN_80a073c0` at `0x80A073C0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a073c0_FUN_80a073c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None: no dereference and no call.
///
/// # Confidence
/// high - the three words are literal and match the export; the identity of the
/// constant is `// unknown:`.
pub unsafe fn fn_80a073c0() -> u32 {
    W144_DAT_80377A04
}

// --- 137f.1 `0x80A07C80` three-argument `main.dol` tail request -------------

/// Stages three arguments and tail-branches to `0x80168180`.
///
/// `r3 = this + 0x5B4`, `r4 = 0`, `r5 = this + 0x710`. No export row exists for
/// `0x80168180`, so the callee's role is unknown; what the stream fixes is the
/// argument staging, and the tail branch returns the callee's `r3` to this
/// caller unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a07c80` at `0x80A07C80` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a07c80_FUN_80a07c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the callee receives `this + 0x5B4` and `this + 0x710`.
///
/// # Returns
/// Whatever `0x80168180` leaves in `r3`; the branch is a tail call, so the value
/// is not modified here.
///
/// # Side effects
/// Unknown beyond the call itself.
///
/// # Safety
/// Both `this + 0x5B4` and `this + 0x710` must be valid for the callee.
///
/// # Confidence
/// low - the three staged registers are literal, but no callee contract exists
/// in either export, so only the instruction sequence is certain.
pub unsafe fn fn_80a07c80(this: usize) -> u32 {
    // observed: `addi r5,r3,0x710` / `li r4,0` / `addi r3,r3,0x5B4` /
    // `b 0x80168180`.
    call3(FN_80168180, (this + 0x5B4) as u32, 0, (this + 0x710) as u32)
}
