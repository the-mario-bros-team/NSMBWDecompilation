//! `daEnIgaKuribo_c`: 29 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Damage entry: binds the `damage` pair, stops the actor and clears the tilt.
///
/// # Original
/// - Ghidra: `FUN_80a808d0` at `0x80A808D0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a808d0_FUN_80a808d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Runs the `damage` bind of [`fn_80a80710`]/[`fn_80a80780`], zeroes the three
/// velocity words `+0xE8..+0xF0`, releases the `+0x148` holder and clears the
/// tilt angle at `+0x102`.
///
/// # Safety
/// The clip holders and the `+0x148` holder must be live.
///
/// # Confidence
/// high - the two binds, the three zero stores and the release are literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_die_fumi(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A8_0710u32), || fn_80a80710(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)) as f64, actor, crate::platform::rel(W128_STR_DAMAGE), 1));
    platform::in_frame(crate::platform::rel(0x80A8_0780u32), || fn_80a80780(actor, crate::platform::rel(W128_STR_DAMAGE), 1));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    call1(FN_8008C380, (actor + 0x148) as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
}

/// Runs the three base updates and switches to `0x80B733F8` when the `+0x100`
/// angle clamp reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a809f0` at `0x80A809F0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a809f0_FUN_80a809f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls `0x8006CDE0`, `0x800955F0` and `0x80096E60`, clamps `+0x100` against
/// `0` with mask `0x600`, and switches state through vtable slot `+0xD4`.
///
/// # Safety
/// The actor, its class vtable and the two clamp callees must be valid.
///
/// # Confidence
/// high - the three calls, the clamp and the guarded switch are literal.
pub unsafe fn da_en_iga_kuribo_execute_state_kyoro_st(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if call3(FN_8015F4F0, (actor + 0x100) as u32, 0, 0x600) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnIgaKuribo::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W128_STATE_80B733F8),
        );
    }
}

/// Look entry: rebinds all four clips and plays sound `0x1F2`.
///
/// # Original
/// - Ghidra: `FUN_80a80a60` at `0x80A80A60` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80a60_FUN_80a80a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Binds `look` into `+0x584`, `+0x5BC`, `+0x624` and `+0x5F4`, then plays
/// sound `0x1F2` at the `+0xAC` position.
///
/// # Safety
/// Every clip holder and the sound manager must be live.
///
/// # Confidence
/// high - the four binds and the sound request are literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_kyoro(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A8_0710u32), || fn_80a80710(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)) as f64, actor, crate::platform::rel(W128_STR_LOOK), 1));
    platform::in_frame(crate::platform::rel(0x80A8_0780u32), || fn_80a80780(actor, crate::platform::rel(W128_STR_LOOK), 1));
    platform::in_frame(crate::platform::rel(0x80A8_0860u32), || fn_80a80860(actor, crate::platform::rel(W128_STR_LOOK), 1));
    platform::in_frame(crate::platform::rel(0x80A8_07F0u32), || fn_80a807f0(actor, crate::platform::rel(W128_STR_LOOK), 1));

    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1F2,
        point.as_ptr() as u32,
        0,
    );
}

/// Releases the four holders, updates the actor and switches to `0x80B73438`
/// when the `+0x584` holder reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a80b10` at `0x80A80B10` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80b10_FUN_80a80b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls slot `+0x14` of `+0x5F4`, `+0x5BC` and `+0x624`, slot `+0x1C` of
/// `+0x544`, `0x80096E60`, and on a `0x80169020` hit plays sound `499` and
/// switches state through vtable slot `+0xD4`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the sound manager must be live.
///
/// # Confidence
/// high - the four slot calls, the guard, the sound and the switch are literal.
pub unsafe fn da_en_iga_kuribo_execute_state_kyoro(actor: usize) {
    let holder = actor + 0x5F4;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let holder = actor + 0x5BC;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let holder = actor + 0x624;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let model = actor + 0x544;
    let vtable = platform::read_u32(model) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, model as u32);

    call1(FN_80096E60, actor as u32);
    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(
            FN_80197F00,
            platform::read_u32(DAT_80429D5C),
            499,
            point.as_ptr() as u32,
            0,
        );
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnIgaKuribo::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W128_STATE_80B73438),
        );
    }
}

/// Frame step of the first attack: re-binds the holders, then jumps when the
/// player's `1` button is taken and the actor is grounded.
///
/// # Original
/// - Ghidra: `FUN_80a80c60` at `0x80A80C60` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80c60_FUN_80a80c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls slot `+0x14` of `+0x5BC`/`+0x624` and slot `+0x1C` of `+0x544`, the
/// three base updates, then on button bit `1` plus a `0x8006A200(1)` hit sets
/// `+0xEC = 2.0`; on bit `4` it switches to `0x80B734F8`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the input helper must be live.
///
/// # Confidence
/// high - the slot calls, the two bit tests and the stores are literal. The
/// `stfd` pair at `0x80B2E304` also writes `5500.0` to `+0xF0`, which the body
/// keeps.
pub unsafe fn da_en_iga_kuribo_execute_state_iga_walk(actor: usize) {
    let holder = actor + 0x5BC;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let holder = actor + 0x624;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let model = actor + 0x544;
    let vtable = platform::read_u32(model) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, model as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    let buttons = call1(FN_80096E60, actor as u32);

    if buttons & 1 != 0 && call1(FN_8006A200, 1) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E304)));
    }
    if buttons & 4 != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnIgaKuribo::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W128_STATE_80B734F8),
        );
    }
}

/// Frame step of the second attack: jumps on button `1` and turns on the
/// `+0x102` angle when the side-turned clamp reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a80d60` at `0x80A80D60` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80d60_FUN_80a80d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Re-binds `+0x5BC`/`+0x624`/`+0x544`, runs the three base updates, jumps on
/// button `1` plus a `0x8006A200(1)` hit, clamps `+0x102` toward the per-side
/// entry of `0x8042C1A4` with mask `0x200`, and switches to `0x80B734B8`.
///
/// # Safety
/// Every holder's vtable, the class vtable and the input helper must be live.
///
/// # Confidence
/// high - the side table index, the mask and the guarded switch are literal;
/// the `stfd` pair at `0x80B2E304` also writes `5500.0` to `+0xF0`.
pub unsafe fn da_en_iga_kuribo_execute_state_iga_turn(actor: usize) {
    let holder = actor + 0x5BC;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let holder = actor + 0x624;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);

    let model = actor + 0x544;
    let vtable = platform::read_u32(model) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, model as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    let buttons = call1(FN_80096E60, actor as u32);

    if buttons & 1 != 0 && call1(FN_8006A200, 1) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E304)));
    }

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let angle = platform::read_u16(DAT_8042C1A4 + side * 2) as i16 as i32 as u32;
    if call3(FN_8015F4F0, (actor + 0x102) as u32, angle, 0x200) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnIgaKuribo::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W128_STATE_80B734B8),
        );
    }
}

/// Wake-up entry: rebinds the `wakeUp` pair, seeds the velocity and the turn
/// rate, then raises both effects.
///
/// # Original
/// - Ghidra: `FUN_80a81050` at `0x80A81050` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81050_FUN_80a81050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Binds `walk`/`wakeUp`, blends `3.0` onto `+0x584`, writes the velocity
/// `{0.0, 6.0, 0.0}`, stores the side byte from `0x80096240`, sets `+0x114` to
/// `-0.275` and `+0x100` to `0xE000`, then calls [`fn_80a803f0`] and
/// [`fn_80a806b0`].
///
/// # Safety
/// The clip holders, the sound manager and the `0x80096240` probe must be
/// valid.
///
/// # Confidence
/// high - every call, store and constant is literal.
pub unsafe fn da_en_iga_kuribo_initialize_state_jump(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A8_0710u32), || fn_80a80710(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)) as f64, actor, crate::platform::rel(W128_STR_WALK), 0));
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W128_DAT_80B2E328)) as f64,
        (actor + 0x584) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A8_07F0u32), || fn_80a807f0(actor, crate::platform::rel(W128_STR_WAKE_UP), 1));
    platform::in_frame(crate::platform::rel(0x80A8_0860u32), || fn_80a80860(actor, crate::platform::rel(W128_STR_WAKE_UP), 1));
    platform::in_frame(crate::platform::rel(0x80A8_0780u32), || fn_80a80780(actor, crate::platform::rel(W128_STR_WALK), 0));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E2E8)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));

    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32);
    crate::game::layouts::DActor::at(actor as usize).set_facing(side as u8);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(W128_DAT_80B2E32C)));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0xE000 as u16) as i16);

    platform::in_frame(crate::platform::rel(0x80A8_03F0u32), || fn_80a803f0(actor));
    platform::in_frame(crate::platform::rel(0x80A8_06B0u32), || fn_80a806b0(actor));
}

// --- 131b.2 `0x80A81150` descent step that lands into `walk` ----------------

/// Airborne/descent half of a world-map walker: finalise, integrate, land.
///
/// Four sub-object finalisers run first (three `+0x14` slots and the `+0x1C`
/// slot of `+0x544`), then the three standard actor helpers and
/// [`fn_80a80470`]. The vertical speed is squared to `-0.5 * f * f` while the
/// `+0x274` class word allows it, the `+0x114` term is latched to `-0.1875`
/// when the speed crosses zero, and while the speed stays negative the actor is
/// turned back toward its side's `+0x102` target. On ground contact the speed
/// is zeroed, the `+0x584` clip holder is bound at rate `2.0`, `"walk"` is
/// applied, the `+0x5F4` handle is re-keyed into `+0x544` and the state
/// switches to `0x80B734B8`.
///
/// # Original
/// - Ghidra: `FUN_80a81150` at `0x80A81150` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81150_FUN_80a81150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the walker; `+0xEC` vertical speed, `+0x114` descent term,
///   `+0x274` class flag word, `+0x348` side byte, `+0x1EC` physics block,
///   `+0x5F4`/`+0x624`/`+0x5BC`/`+0x544`/`+0x584` holders.
///
/// # Side effects
/// Runs five sub-object methods, rewrites `+0x114`, `+0xEC`, `+0x100`,
/// `+0x102` and `+0x544`, and may dispatch state `0x80B734B8`.
///
/// # Safety
/// Every holder pointer and its vtable must be valid.
///
/// # Confidence
/// high - the mask, the squared-speed form `f * (-0.5 * f)`, the per-side turn
/// table and the landing block are all literal; the pre-helper `+0xEC` value is
/// kept exactly where the prologue saves `f31`.
pub unsafe fn da_en_iga_kuribo_execute_state_jump(this: usize) {
    // observed: `f31` is saved before the helpers overwrite `+0xEC`.
    let previous_speed = crate::game::layouts::DBaseActor::at(this as usize).speed().y();

    for holder in [0x5F4usize, 0x624, 0x5BC] {
        let vtable = platform::read_u32(this + holder) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, (this + holder) as u32);
    }
    let vtable = crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);

    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x8009_6E60, this as u32);
    platform::in_frame(crate::platform::rel(0x80A8_0470u32), || fn_80a80470(this));

    let zero = read_f32(crate::platform::rel(0x80B2_E2F8));
    let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
    if speed > zero && (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000) != 0 {
        let scale = read_f32(crate::platform::rel(0x80B2_E334)) * speed;
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_E330))));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(speed * scale);
    }
    if previous_speed > zero && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= zero {
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_E330))));
    }
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < zero {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        call3(
            0x8015_F4F0,
            (this + 0x102) as u32,
            read_i16(0x8042_C1A4 + side * 2) as i32 as u32,
            0x600,
        );
        call3(0x8015_F4F0, (this + 0x100) as u32, 0, 0x200);
    }

    if call1(0x8007_0CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_E2F8))));
        call2_f64(0x8016_80E0, read_f32(crate::platform::rel(0x80B2_E304)) as f64, (this + 0x584) as u32);
        platform::in_frame(crate::platform::rel(0x80A8_0860u32), || fn_80a80860(this, crate::platform::rel(0x80B4_D760), 0));
        let vtable = crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_5f4() as usize;
        let handle = call1(platform::read_u32(vtable + 0xC) as usize, (this + 0x5F4) as u32);
        call2(0x8016_8520, (this + 0x544) as u32, handle);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + 0xD4) as usize, this as u32, crate::platform::rel(0x80B7_34B8));
    }
}

// --- 135b.5 `0x80A80F40` `daEnIgaKuribo_c` swing/heading step ----------------

/// Advances the `daEnIgaKuribo_c` swing oscillator and writes the heading.
///
/// Three base updates run first. The phase at `+0x65A` then selects the
/// amplitude direction: the positive half-turn (`(u16)(phase + 0x4000) <=
/// 0x7FFF`) ramps `+0x658` up by `16` with the `0x300` ceiling, the negative
/// half ramps it down by `16` with the `0xD0` floor. The amplitude is added to
/// the phase, the phase halfword is widened as an unsigned `u16` and scaled by
/// `1/256` into turns, `0x80237BD0` returns the sine, and `1280.0 * sin` is
/// truncated into the `s16` at `+0x100`. The `+0x65C` counter is decremented
/// and a transition to zero dispatches the `+0xD4` state slot with the BSS
/// descriptor `0x80B733B8`.
///
/// # Original
/// - Ghidra: `FUN_80a80f40` at `0x80A80F40` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80f40_FUN_80a80f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x658` amplitude, `+0x65A` phase, `+0x65C`
///   countdown, `+0x100` the written heading, `+0x60` the actor vtable.
///
/// # Side effects
/// Writes `+0x658`, `+0x65A`, `+0x65C`, `+0x100` and may switch state.
///
/// # Safety
/// `this` and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - both ramp arms, the `qr3` widen (`GQR3 = 0x00050005`), the `fctiwz`
/// truncation and the `+0xD4` dispatch are literal; `0x8006CDE0` receives
/// `this` in `r3` in the raw stream even though Ghidra prints no argument.
pub unsafe fn da_en_iga_kuribo_execute_state_sleep(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096E60, this as u32);

    let phase = crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_65a() as i16;
    // observed: `addi r0,r3,0x4000`, `rlwinm 0,16,31`, `cmpli 0x7FFF`, and the
    // branch to the decay arm only when the result is above `0x7FFF`.
    if phase.wrapping_add(0x4000) as u16 <= 0x7FFF {
        let raised = (crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_658() as i16).wrapping_add(16);
        crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_658(raised as u16);
        // observed: `extsh` of the stored halfword, then `cmpwi 0x300`.
        if raised as i32 > 0x300 {
            crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_658(0x300);
        }
    } else {
        let lowered = (crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_658() as i16).wrapping_sub(16);
        crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_658(lowered as u16);
        if (lowered as i32) < 0xD0 {
            crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_658(0xD0);
        }
    }

    let phase = (crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_65a() as i16)
        .wrapping_add(crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_658() as i16);
    crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_65a(phase as u16);

    // observed: `sth r0,8(r1)` then `psq_l f1,0(r1+8),3,1`: with
    // `GQR3 = 0x00050005` this is exactly `(f32)(u16)phase`.
    let turns = (phase as u16) as f32 * read_f32(crate::platform::rel(W153_F32_80B2E320));
    let sine = w147_sin16(turns);
    let amplitude = read_f32(crate::platform::rel(W153_F32_80B2E324)) * sine;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x(((amplitude as i32) as u16) as i16);

    // observed: `addic.` on the counter, the store, then the dispatch.
    let next = (crate::game::layouts::DaEnIgaKuribo::at(this as usize).unk_65c() as i32).wrapping_sub(1);
    crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_65c(next as u32);
    if next < 1 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, this as u32, crate::platform::rel(W153_STATE_80B733B8));
    }
}

// --- 136b.4 `0x80A80E50` `daEnIgaKuribo_c` `Kyoro` state entry ---------------

/// Enters the `daEnIgaKuribo_c` `Kyoro` state: two clips, a velocity reset, the
/// swing seed and a random `300..389` frame timer.
///
/// The `walk` clip is bound with blend `0.0` and loop flag `0`, the `look` clip
/// with flag `1`, and the `+0x5BC` holder is blended to `0.0`. The velocity
/// triple `+0xE8..+0xF0` is cleared, `+0x658` becomes `0xD0`, `+0x65A`
/// becomes `0xC000` (`-16384` as `s16`), and the `0xC000` halfword is widened
/// `u16 -> f32` by `1/256` into `192.0` turns for the sine. `1280.0 * sin`
/// truncates into the `s16` at `+0x100` (about `-266`). The timer at `+0x65C`
/// is `0x800B2EE0(90) + 300`.
///
/// # Original
/// - Ghidra: `FUN_80a80e50` at `0x80A80E50` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80e50_FUN_80a80e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnIgaKuribo_c` actor; `+0x540`/`+0x544` the model bank,
///   `+0x584`/`+0x5BC` the two clip holders, `+0x100` the swing angle.
///
/// # Side effects
/// Binds two clips, clears three velocities, writes `+0x658`, `+0x65A`,
/// `+0x100` and `+0x65C`, and consumes one random draw.
///
/// # Safety
/// The model bank and both clip holders must be constructed.
///
/// # Confidence
/// high - every store, both clip names, the `qr3` reduction
/// `(f32)(u16)0xC000 / 256` and the `rand + 300` timer are literal;
/// `0x800B2EE0` is used as value-returning exactly as the rest of this module
/// already does.
pub unsafe fn da_en_iga_kuribo_initialize_state_sleep(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A8_0710u32), || fn_80a80710(0.0, this, crate::platform::rel(W154_STR_80B4D760), 0));
    platform::in_frame(crate::platform::rel(0x80A8_0780u32), || fn_80a80780(this, crate::platform::rel(W154_STR_80B4D7A0), 1));
    call2_f64(FN_80168FE0, 0.0, (this + 0x5BC) as u32);

    let zero = read_f32(crate::platform::rel(W154_F32_80B2E2F8));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_658(0x00D0);
    crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_65a(0xC000);

    // observed: `sth r0,8(r1)` + `psq_l f1,0(r4),3,1` with `GQR3 = 0x00050005`
    // is the unsigned 16-bit widen, then `fmuls` by the `1/256` at `0x80B2E320`.
    let turns = 0xC000u16 as f32 * read_f32(crate::platform::rel(W154_F32_80B2E320));
    let sine = w141_sin16(turns);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x(((read_f32(crate::platform::rel(W154_F32_80B2E324)) * sine) as i32 as u16) as i16);

    crate::game::layouts::DaEnIgaKuribo::at(this as usize).set_unk_65c(call1(FN_800B2EE0, 90).wrapping_add(300));
}


/// Allocates and constructs one `daEnIcicle_c` actor (size `0x798`).
///
/// Observed layout: class vtable `0x80B4D7A8` at `+0x060`, a model block at
/// `+0x524`, a model holder at `+0x544`, two animation holders at `+0x584`
/// (`0x80B330E0`) and `+0x5BC` (`0x80B354B8`), a
/// `0x803295D8`/`0x80329518` pair at `+0x5F4`, a
/// `0x803295D8`/`0x80329548` pair at `+0x624`, an animation node at `+0x66C`
/// (`0x80329958`), and counter/flag fields at `+0x780..+0x790`.
///
/// # Original
/// - Ghidra: `FUN_80a7f6f0` at `0x80A7F6F0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f6f0_FUN_80a7f6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnIcicle_c` state table.
pub unsafe fn alloc_icicle_actor() -> usize {
    let actor = call1(FN_801628C0, 0x798) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x80B4_D7A8));
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(0x80B3_30E0));
        call1(FN_80168D10, (actor + 0x5BC) as u32);
        platform::write_u32(actor + 0x5BC, crate::platform::rel(0x80B3_54B8));
        platform::write_u32(actor + 0x5F4, 0x8032_95D8);
        platform::write_u32(actor + 0x5F8, 0);
        platform::write_u32(actor + 0x5FC, 0);
        call1(FN_8016A5E0, (actor + 0x600) as u32);
        platform::write_u32(actor + 0x5F4, 0x8032_9518);
        platform::write_u32(actor + 0x61C, 0);
        platform::write_u32(actor + 0x620, 0);
        platform::write_u32(actor + 0x624, 0x8032_95D8);
        platform::write_u32(actor + 0x628, 0);
        platform::write_u32(actor + 0x62C, 0);
        call1(FN_8016A5E0, (actor + 0x630) as u32);
        platform::write_u32(actor + 0x624, 0x8032_9548);
        platform::write_u32(actor + 0x64C, 0);
        platform::write_u32(actor + 0x650, 1);
        call1(FN_802D7AA0, (actor + 0x66C) as u32);
        platform::write_u32(actor + 0x66C, 0x8032_9958);
        platform::write_u32(actor + 0x780, 0);
        platform::write_u32(actor + 0x784, 0);
        platform::write_u8(actor + 0x788, 0);
        platform::write_u8(actor + 0x789, 0);
        platform::write_u32(actor + 0x78C, 0);
        platform::write_u32(actor + 0x790, 0);
    }
    actor
}

/// Builds the `kuribo_iga` model and its four animation holders.
///
/// The model is loaded as `g3d/kuribo_iga.brres` under the name `kuribo_iga`
/// (`0x80B4D754`/`0x80B4D73C`). One body clip is used for the `+0x584`
/// holder, a second (`0x8023A200`) for `+0x624`, the `wakeUp` clip
/// (`0x80B4D768`) for `+0x5F4`, and a fourth (`0x8023A120`) for `+0x5BC`.
/// The holder at `+0x544` receives animation id `0x17B`.
///
/// # Original
/// - Ghidra: `FUN_80a7f930` at `0x80A7F930` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f930_FUN_80a7f930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose model block starts at `+0x524`.
///
/// # Side effects
/// Allocates a model, four animation holders and one extra clip pointer;
/// writes `+0x540`, `+0x544`, `+0x584`, `+0x5BC`, `+0x5F4`, `+0x620`, `+0x624`.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the two asset strings and every holder store are explicit.
pub unsafe fn fn_80a7f930(actor: usize) {
    call5(
        0x8006_90C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "kuribo_iga"
        crate::platform::rel(0x80B4_D754),
        // "g3d/kuribo_iga.brres"
        crate::platform::rel(0x80B4_D73C),
    );
    platform::write_u32(actor + 0x540, model);

    let body = call2(
        0x8023_9E30,
        (actor + 0x540) as u32,
        // "kuribo_iga"
        crate::platform::rel(0x80B4_D754),
    );
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0]);
    call6(
        0x8016_9D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x17B,
        1,
        0,
    );
    call1(0x8006_4BD0, (actor + 0x544) as u32);

    // "walk"
    let walk = call2(0x8023_A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B4_D760));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut walk_slot = crate::platform::GuestLocal::new( [walk]);
    call5(
        0x8016_50D0,
        (actor + 0x584) as u32,
        body_ref.as_mut_ptr() as u32,
        walk_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    // "walk"
    let second = call2(0x8023_A200, (actor + 0x540) as u32, crate::platform::rel(0x80B4_D760));
    platform::write_u32(actor + 0x620, second);
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut second_slot = crate::platform::GuestLocal::new( [second]);
    call6(
        0x8016_6830,
        (actor + 0x624) as u32,
        body_ref.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    // "wakeUp"
    let wake = call2(0x8023_A190, (actor + 0x540) as u32, crate::platform::rel(0x80B4_D768));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut wake_slot = crate::platform::GuestLocal::new( [wake]);
    call6(
        0x8016_5C30,
        (actor + 0x5F4) as u32,
        body_ref.as_mut_ptr() as u32,
        wake_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    // "walk"
    let fourth = call2(0x8023_A120, (actor + 0x540) as u32, crate::platform::rel(0x80B4_D760));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut fourth_slot = crate::platform::GuestLocal::new( [fourth]);
    call5(
        0x8016_7C40,
        (actor + 0x5BC) as u32,
        body_ref.as_mut_ptr() as u32,
        fourth_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    call1(0x8006_90E0, (actor + 0x524) as u32);
}

/// Copies the holder translation into the actor's `+0x660` snapshot.
///
/// The body reads matrix index 0 from the holder at `+0x544` and extracts its
/// translation words (`+0xC`, `+0x1C`, `+0x2C`) through `0x8016F130` into the
/// three floats at `+0x660..+0x668`.
///
/// # Original
/// - Ghidra: `FUN_80a7fce0` at `0x80A7FCE0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7fce0_FUN_80a7fce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the holder at `+0x544`.
///
/// # Side effects
/// Writes three floats at `+0x660`.
///
/// # Safety
/// The holder must be valid and the matrix index 0 must exist.
///
/// # Confidence
/// high - the matrix read, the extraction offsets and the destination are
/// explicit.
pub unsafe fn fn_80a7fce0(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        (actor + 0x660) as u32,
    );
}

/// Dispose callback of the `fugu` descriptor.
///
/// The engine destroy hook `0x8015F800(object, 0)` runs first, and a positive
/// `mode` then passes the object to the release thunk `0x802B9280`. The same
/// three-part shape appears in every state descriptor of this file; the
/// pointer is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a819e0` at `0x80A819E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a819e0_FUN_80a819e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object to dispose; may be null.
/// * `mode` - positive when the storage must also be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the engine destructor and, for `mode > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live object of the class.
///
/// # Confidence
/// high - the null guard, both calls and the returned pointer are literal.
pub unsafe fn fn_80a819e0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Second dispose callback of the `fugu` descriptor.
///
/// Byte-for-byte identical to [`fn_80a819e0`]; the two words sit at `+0x00`
/// of the two descriptor halves, which is why the export repeats the body.
///
/// # Original
/// - Ghidra: `FUN_80a81a40` at `0x80A81A40` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81a40_FUN_80a81a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object to dispose; may be null.
/// * `mode` - positive when the storage must also be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same as [`fn_80a819e0`].
///
/// # Safety
/// `this` must be null or a live object of the class.
///
/// # Confidence
/// high - the body is the same guard and two calls as the sibling.
pub unsafe fn fn_80a81a40(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Constant producer of the `fugu` descriptor.
///
/// Returns the shared `DieFumi` death descriptor `0x80357BB4`, the same value
/// that the killer death records of section 88 store through `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80a81aa0` at `0x80A81AA0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81aa0_FUN_80a81aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The state descriptor address `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single returned constant is literal.
pub unsafe fn fn_80a81aa0() -> u32 {
    0x8035_7BB4
}

/// Walks up to five `+0x30` owner links looking for a live state owner.
///
/// At each level the *child* of the current owner is probed through vtable
/// slot `+0x0C`. The first non-zero answer makes the walk return the current
/// owner (the object whose child answered). After five levels the probe is
/// repeated by a recursive call on the sixth link.
///
/// # Original
/// - Ghidra: `FUN_80a81b90` at `0x80A81B90` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81b90_FUN_80a81b90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object whose `+0x30` chain is walked.
///
/// # Returns
/// The owner whose child accepted the probe, or the result of the recursive
/// call once the five inline levels are exhausted.
///
/// # Side effects
/// Calls the `+0x0C` slot of up to six objects.
///
/// # Safety
/// Every object on the chain must be live and expose a vtable at `+0x00`.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal.
pub unsafe fn fn_80a81b90(this: usize) -> usize {
    let mut owner = this;
    let mut level = 0;
    while level < 5 {
        let child = platform::read_u32(owner + 0x30) as usize;
        if invoke_slot(child, 0x0C) != 0 {
            return owner;
        }
        owner = child;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A8_1B90u32), || fn_80a81b90(owner))
}

/// `:`-suffix name predicate of the `fugu` descriptor.
///
/// Both names are cut at their last `:` (`0x802E1C40` is `strrchr`) and the two
/// suffixes are compared with `0x802E1AB4` (`strcmp`). The object's own name
/// comes from vtable slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_80a81c70` at `0x80A81C70` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81c70_FUN_80a81c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the object exposing the name through vtable `+0x20`.
/// * `name` - the candidate name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// Calls the name slot and the two string helpers; no writes.
///
/// # Safety
/// `name` must be a NUL-terminated string and the object live.
///
/// # Confidence
/// high - both helpers are already named in this file and the slot is literal.
pub unsafe fn fn_80a81c70(this: usize, name: u32) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, name, 0x3A);
    if colon != 0 {
        suffix = colon + 1;
    }
    let own = invoke_slot(this, 0x20);
    let own_colon = call2(FN_802E1C40, own, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, suffix) == 0
}

/// First argument-swapping forwarder of the `fugu` descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a81d30` at `0x80A81D30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d30_FUN_80a81d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the C export drops `r12`; `interface_call` supplies it from the
/// binary's `addi r12` offset, so only the target's role is uncertain.
pub unsafe fn fn_80a81d30(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`fn_80a81d30`].
///
/// # Original
/// - Ghidra: `FUN_80a81d60` at `0x80A81D60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d60_FUN_80a81d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a81d30`]; only the address differs.
pub unsafe fn fn_80a81d60(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Clears the three-word reset radius, arms the `2` byte and plays sound `500`.
///
/// # Original
/// - Ghidra: `FUN_80a803f0` at `0x80A803F0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a803f0_FUN_80a803f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Writes `+0x164 = 0.0` and `+0x168..+0x170 = 8.0`, sets the byte at `+0x36D`
/// to `2`, clears bit `0x200` of `+0x120`, then plays sound `500` at the
/// `+0xAC` position through the manager at `0x80429D5C`.
///
/// # Safety
/// `actor` must be a live actor and the sound manager a valid handle.
///
/// # Confidence
/// high - the mask, the byte store, the four values and the sound request are
/// all literal. The four value stores are `stfd` pairs in the raw code; the
/// last pair also lands on `+0x174` with the untouched constant word `10.0`
/// (`0x80B2E300`), which the body keeps as a comment because the export names
/// only the quad `+0x164..+0x170`.
pub unsafe fn fn_80a803f0(actor: usize) {
    write_f32(actor + 0x164, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    write_f32(actor + 0x168, read_f32(crate::platform::rel(W128_DAT_80B2E2FC)));
    write_f32(actor + 0x16C, read_f32(crate::platform::rel(W128_DAT_80B2E2FC)));
    write_f32(actor + 0x170, read_f32(crate::platform::rel(W128_DAT_80B2E2FC)));
    platform::write_u8(actor + 0x36D, 2);
    platform::write_u32(
        actor + 0x120,
        platform::read_u32(actor + 0x120) & 0xFFFF_FDFF,
    );

    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        500,
        point.as_ptr() as u32,
        0,
    );
}

/// Raises `Wm_en_atitismoke` through the effect holder at `+0x66C`.
///
/// # Original
/// - Ghidra: `FUN_80a80470` at `0x80A80470` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80470_FUN_80a80470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Invokes slot `+0xA0` of the holder at `+0x66C` with the effect name and a
/// four-word record: `{+0x660, +0x664, 5500.0, 1.8}`.
///
/// # Safety
/// The holder at `+0x66C` and its vtable must be valid.
///
/// # Confidence
/// high - the vtable slot, the name and the record words are literal. The
/// fourth word comes from the `lfd` pair at `0x80B2E308`; the export prints the
/// first three only.
pub unsafe fn fn_80a80470(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = platform::read_u32(actor + 0x660);
    point[1] = platform::read_u32(actor + 0x664);
    point[2] = platform::read_u32(crate::platform::rel(W128_DAT_80B2E308));
    point[3] = platform::read_u32(crate::platform::rel(W128_DAT_80B2E30C));

    let holder = actor + 0x66C;
    let vtable = platform::read_u32(holder) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        holder as u32,
        crate::platform::rel(W128_STR_WM_EN_ATITISMOKE) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Builds the fifteen-word effect record and submits it to the `+0x484` pool.
///
/// The record is a smoke/impact request: its first column is zero, the second
/// is the actor position with a height offset, the third and fourth are the two
/// scale words and the rest are zero.
///
/// # Original
/// - Ghidra: `FUN_80a804d0` at `0x80A804D0` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a804d0_FUN_80a804d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Returns
/// The result of the `0x800B8700` pool submit.
///
/// # Side effects
/// Reads the owner probe at `+0x394` (slot `+0x28`, then slot `+0x14` with the
/// `0x80B733F8` state) when `+0x650` is set, then submits the record and
/// starts the `0x3C`-frame `0x80A0B5A0` callback.
///
/// # Safety
/// The owner probe object and its vtable must be live; the `+0x484` pool must
/// accept a fifteen-word record.
///
/// # Confidence
/// medium - the record layout and the two constant branches are literal; the
/// receiver of the `+0x28` probe slot is not printed by the export and the
/// probe's own fields are unknown.
pub unsafe fn fn_80a804d0(actor: usize) -> u32 {
    let (x, y, z, scale_a, scale_b) = if crate::game::layouts::DaEnIgaKuribo::at(actor as usize).unk_650() == 0 {
        (
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(W128_DAT_80B2E304)),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits(),
            read_f32(crate::platform::rel(W128_DAT_80B2E31C)),
            read_f32(crate::platform::rel(W128_DAT_80B2E31C)),
        )
    } else {
        let owner = actor + 0x394;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0x28 slot returns the probe object; the +0x14 slot is
        // then asked about the 0x80B733F8 state, exactly as the sibling
        // `0x80A7FB50` does.
        let probe = call1(platform::read_u32(vtable + 0x28) as usize, owner as u32) as usize;
        let probe_vtable = platform::read_u32(probe) as usize;
        let hit = call2(
            platform::read_u32(probe_vtable + 0x14) as usize,
            probe as u32,
            crate::platform::rel(W128_STATE_80B733F8),
        );
        (
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(W128_DAT_80B2E318)),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits(),
            read_f32(crate::platform::rel(W128_DAT_80B2E30C)),
            if hit != 0 {
                read_f32(crate::platform::rel(W128_DAT_80B2E310))
            } else {
                read_f32(crate::platform::rel(W128_DAT_80B2E314))
            },
        )
    };

    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[0] = 0;
    block[1] = x;
    block[2] = y.to_bits();
    block[3] = z;
    block[4] = scale_a.to_bits();
    block[5] = scale_b.to_bits();
    block[6] = scale_a.to_bits();

    let result = call3(
        FN_800B8700,
        (actor + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Raises `Wm_en_igafirehit` at the actor position with a `5500.0` third word.
///
/// # Original
/// - Ghidra: `FUN_80a806b0` at `0x80A806B0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a806b0_FUN_80a806b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
///
/// # Side effects
/// Calls the named effect spawner `0x8016C890(name, 0, record, 0, 0)` with the
/// four-word record `{+0x660, +0x664, 5500.0, 1.8}`.
///
/// # Safety
/// The effect spawner must be callable with a stack record.
///
/// # Confidence
/// high - the name, the call shape and the record words are literal.
pub unsafe fn fn_80a806b0(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    point[0] = platform::read_u32(actor + 0x660);
    point[1] = platform::read_u32(actor + 0x664);
    point[2] = platform::read_u32(crate::platform::rel(W128_DAT_80B2E308));
    point[3] = platform::read_u32(crate::platform::rel(W128_DAT_80B2E30C));

    call5(
        FN_8016C890,
        crate::platform::rel(W128_STR_WM_EN_IGAFIREHIT) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Binds one named clip into the `+0x584` holder and blends it onto `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a80710` at `0x80A80710` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80710_FUN_80a80710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `blend`: the `f64` blend time, passed in `f1` by every caller.
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`).
/// - `flag`: forwarded as the fourth argument of `0x801651F0`.
///
/// # Side effects
/// Looks up the clip on the model holder `+0x540`, attaches it to `+0x584`
/// through the model record `+0x544`, then applies the blend with
/// `0x80169F80`.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the raw `lwz`/`fmr` sequence shows `r3` is the actor, `r4` the name
/// and `r5` the flag; all three calls are literal.
pub unsafe fn fn_80a80710(blend: f64, actor: usize, name: usize, flag: u32) {
    let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, name as u32);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        blend,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
}

/// Binds one named clip into the `+0x5BC` holder and commits the model.
///
/// # Original
/// - Ghidra: `FUN_80a80780` at `0x80A80780` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80780_FUN_80a80780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`), forwarded in `r4` to `0x8023A120`.
/// - `flag`: fourth argument of `0x80167D60`.
///
/// # Side effects
/// Attaches the clip to `+0x5BC`, then calls slot `+0x18` of the `+0x544`
/// model record with that holder.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the three calls and the two arguments are literal.
pub unsafe fn fn_80a80780(actor: usize, name: usize, flag: u32) {
    let clip = call2(FN_8023A120, (actor + 0x540) as u32, name as u32);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_80167D60,
        (actor + 0x5BC) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        flag,
    );

    let model = actor + 0x544;
    let vtable = platform::read_u32(model) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        model as u32,
        (actor + 0x5BC) as u32,
    );
}

/// Binds one named clip into the `+0x5F4` holder and commits the model.
///
/// # Original
/// - Ghidra: `FUN_80a807f0` at `0x80A807F0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a807f0_FUN_80a807f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`), forwarded in `r4` to `0x8023A190`.
/// - `flag`: fifth argument of `0x80165FD0`.
///
/// # Side effects
/// Attaches the clip to `+0x5F4` with a zero fourth argument, then calls slot
/// `+0x18` of the `+0x544` model record with that holder.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the five-argument attach, the zero and the slot call are literal.
pub unsafe fn fn_80a807f0(actor: usize, name: usize, flag: u32) {
    let clip = call2(FN_8023A190, (actor + 0x540) as u32, name as u32);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_80165FD0,
        (actor + 0x5F4) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        0,
        flag,
    );

    let model = actor + 0x544;
    let vtable = platform::read_u32(model) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        model as u32,
        (actor + 0x5F4) as u32,
    );
}

/// Binds one named clip into the `+0x624` holder, latches it at `+0x620` and
/// applies the `0.0` blend.
///
/// # Original
/// - Ghidra: `FUN_80a80860` at `0x80A80860` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a80860_FUN_80a80860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the world-map enemy actor.
/// - `name`: clip name (`char*`).
/// - `flag`: fifth argument of `0x80166BD0`.
///
/// # Side effects
/// Stores the clip word at `+0x620`, attaches it to `+0x624`, then blends it
/// onto `+0x544` with the `f64 0.0` read at `0x80B2E2F8`.
///
/// # Safety
/// The model holder, the record and the clip must be live.
///
/// # Confidence
/// high - the store, the attach and the blend are literal.
pub unsafe fn fn_80a80860(actor: usize, name: usize, flag: u32) {
    let clip = call2(FN_8023A200, (actor + 0x540) as u32, name as u32);
    platform::write_u32(actor + 0x620, clip);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_80166BD0,
        (actor + 0x624) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        0,
        flag,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W128_DAT_80B2E2F8)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x624) as u32,
    );
}

/// Icicle model-matrix refresh; the uniform scale comes from a kind test.
///
/// # Original
/// - Ghidra: `FUN_80a7fb50` at `0x80A7FB50` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7fb50_FUN_80a7fb50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the icicle; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the
///   three angles, `+0x394` the kind-test owner, `+0x7C` the scratch matrix,
///   `+0x544` the render holder and `+0xDC` the offset vector.
///
/// # Side effects
/// Rebuilds `+0x7C` from the Euler-to-vector result, applies yaw, a
/// `(0, +scale, 0)` translate, pitch, a `(0, -scale, 0)` translate and roll, in
/// that order, then copies the matrix into `+0x544` with its offset.
///
/// # Safety
/// The actor, its `+0x394` owner object and the render holder must be live.
///
/// # Confidence
/// medium - the instruction stream is literal; the two scale values are chosen
/// by a `vt[0x28]`/`vt[0x14]` kind test whose token is only passed through.
pub unsafe fn fn_80a7fb50(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        W131_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let mut scale = read_f32(crate::platform::rel(W131_DAT_80B2E300));
    let owner_slot = platform::read_u32(this + 0x394) as usize;
    let owner = call1(
        platform::read_u32(owner_slot + 0x28) as usize,
        (this + 0x394) as u32,
    ) as usize;
    let kind = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(W131_TOKEN_80B73438),
    );
    if kind != 0 {
        scale = read_f32(crate::platform::rel(W131_DAT_80B2E304));
    }

    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );

    // observed: yaw comes from the middle angle, pitch from the first and roll
    // from the third.
    w130_rotate(this + 0x7C, W131_FN_8016EDD0, angles[1]);

    let mut scale_up = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        read_f32(crate::platform::rel(W131_DAT_80B2E2F8)) as f64,
        scale as f64,
        read_f32(crate::platform::rel(W131_DAT_80B2E2F8)) as f64,
        scale_up.as_mut_ptr() as u32,
    );
    call3(
        W131_FN_801C0540,
        (this + 0x7C) as u32,
        scale_up.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W131_FN_8016ECB0, angles[0]);

    let mut scale_down = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        read_f32(crate::platform::rel(W131_DAT_80B2E2F8)) as f64,
        -scale as f64,
        read_f32(crate::platform::rel(W131_DAT_80B2E2F8)) as f64,
        scale_down.as_mut_ptr() as u32,
    );
    call3(
        W131_FN_801C0540,
        (this + 0x7C) as u32,
        scale_down.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W131_FN_8016EEF0, angles[2]);

    call2(W131_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(W131_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(W131_FN_8016A1A0, (this + 0x544) as u32, 0);
}
