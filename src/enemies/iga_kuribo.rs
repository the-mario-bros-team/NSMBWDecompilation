//! `daEnIgaKuribo_c`: 10 functions.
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
pub unsafe fn fn_80a808d0(actor: usize) {
    fn_80a80710(read_f64(crate::platform::rel(W128_DAT_80B2E2F8)), actor, crate::platform::rel(W128_STR_DAMAGE), 1);
    fn_80a80780(actor, crate::platform::rel(W128_STR_DAMAGE), 1);

    write_f32(actor + 0xE8, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    write_f32(actor + 0xEC, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    call1(FN_8008C380, (actor + 0x148) as u32);
    platform::write_u16(actor + 0x102, 0);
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
pub unsafe fn fn_80a809f0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if call3(FN_8015F4F0, (actor + 0x100) as u32, 0, 0x600) != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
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
pub unsafe fn fn_80a80a60(actor: usize) {
    fn_80a80710(read_f64(crate::platform::rel(W128_DAT_80B2E2F8)), actor, crate::platform::rel(W128_STR_LOOK), 1);
    fn_80a80780(actor, crate::platform::rel(W128_STR_LOOK), 1);
    fn_80a80860(actor, crate::platform::rel(W128_STR_LOOK), 1);
    fn_80a807f0(actor, crate::platform::rel(W128_STR_LOOK), 1);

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
pub unsafe fn fn_80a80b10(actor: usize) {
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
        let vtable = platform::read_u32(actor + 0x60) as usize;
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
pub unsafe fn fn_80a80c60(actor: usize) {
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
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W128_DAT_80B2E304)));
        write_f32(actor + 0xF0, read_f32(crate::platform::rel(W128_DAT_80B2E308)));
    }
    if buttons & 4 != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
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
pub unsafe fn fn_80a80d60(actor: usize) {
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
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W128_DAT_80B2E304)));
        write_f32(actor + 0xF0, read_f32(crate::platform::rel(W128_DAT_80B2E308)));
    }

    let side = platform::read_u8(actor + 0x348) as usize;
    let angle = platform::read_u16(DAT_8042C1A4 + side * 2) as i16 as i32 as u32;
    if call3(FN_8015F4F0, (actor + 0x102) as u32, angle, 0x200) != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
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
pub unsafe fn fn_80a81050(actor: usize) {
    fn_80a80710(read_f64(crate::platform::rel(W128_DAT_80B2E2F8)), actor, crate::platform::rel(W128_STR_WALK), 0);
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W128_DAT_80B2E328)) as f64,
        (actor + 0x584) as u32,
    );
    fn_80a807f0(actor, crate::platform::rel(W128_STR_WAKE_UP), 1);
    fn_80a80860(actor, crate::platform::rel(W128_STR_WAKE_UP), 1);
    fn_80a80780(actor, crate::platform::rel(W128_STR_WALK), 0);

    write_f32(actor + 0xE8, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));
    write_f32(actor + 0xEC, read_f32(crate::platform::rel(W128_DAT_80B2E2E8)));
    write_f32(actor + 0xF0, read_f32(crate::platform::rel(W128_DAT_80B2E2F8)));

    let side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32);
    platform::write_u8(actor + 0x348, side as u8);
    write_f32(actor + 0x114, read_f32(crate::platform::rel(W128_DAT_80B2E32C)));
    platform::write_u16(actor + 0x100, 0xE000);

    fn_80a803f0(actor);
    fn_80a806b0(actor);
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
pub unsafe fn fn_80a81150(this: usize) {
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
    fn_80a80470(this);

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
        fn_80a80860(this, crate::platform::rel(0x80B4_D760), 0);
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
pub unsafe fn fn_80a80f40(this: usize) {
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
pub unsafe fn fn_80a80e50(this: usize) {
    fn_80a80710(0.0, this, crate::platform::rel(W154_STR_80B4D760), 0);
    fn_80a80780(this, crate::platform::rel(W154_STR_80B4D7A0), 1);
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
