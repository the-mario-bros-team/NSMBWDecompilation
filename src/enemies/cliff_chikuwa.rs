//! `daEnCliffChikuwa_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Ramps `+0xDC` by `0.05` per frame, clamps it at `1.0` and fires the `+0xD4`
/// callback at the ceiling.
///
/// # Original
/// - Ghidra: `FUN_80a398c0` at `0x80A398C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a398c0_FUN_80a398c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xDC` is the ramp, `+0x5B0` the motion-record block,
///   `+0x60` the class vtable and `+0xE0`/`+0xE4` the two mirrors.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0` and `+0xE4`; at the ceiling also resets `+0x5B0` and
/// dispatches vtable `+0xD4` with the `main.dol` token `0x80B70618`.
///
/// # Safety
/// The class vtable and the motion block must be live.
///
/// # Confidence
/// high - the `fcmpo`/`cror 2,1,2`/`bne` idiom is `>=` (and unordered is
/// skipped), and the two trailing stores reload `+0xDC` after the merge.
pub unsafe fn fn_80a398c0(this: usize) {
    let ceiling = read_f32(crate::platform::rel(W136_DAT_80B2C268));
    let value = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(crate::platform::rel(W136_DAT_80B2C2A0));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(value);

    if ceiling <= value {
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(ceiling);
        let _ = call1(W136_FN_800DAE80, (this + 0x5B0) as u32);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W136_TOKEN_80B70618),
        );
    }

    // observed: the stream reloads `+0xDC` here, so both mirrors receive the
    // final (clamped or incremented) value.
    let final_value = crate::game::layouts::DBaseActor::at(this as usize).scale().x();
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(final_value);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(final_value);
}

// --- 128d.2 `0x80A39650` `brakesmoke` warning step ---------------------------

/// Steps the `brakesmoke` warning state: clip choice, timer and side flip.
///
/// With no hit child ([`fn_80a395a0`]) the body seeds `+0x624 = 16`,
/// `+0x620 = 0x5A`, clears the facing and the side words and holds the resting
/// clip. Otherwise it holds the `1.0` clip, counts both timers down, calls
/// [`fn_80a39560`] above one, and while `+0x620 < 0x10` flips the side every
/// second frame through the `0x80B2C28C` halfword table. At `0x620 == 0` it
/// seeds the `-0.1875` fall speed and switches to `0x80B70658`.
///
/// # Original
/// - Ghidra: `FUN_80a39650` at `0x80A39650` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39650_FUN_80a39650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0x584` the clip holder, `+0x620` the
///   warning timer, `+0x624` the state timer, `+0x104` the side halfword,
///   `+0x114` the fall speed, `+0x61C` the side flag, `+0x628` the cleared word.
///
/// # Side effects
/// Writes five words, may flip the side and may switch state.
///
/// # Safety
/// The class vtable at `+0x60` and the clip holder must be live.
///
/// # Confidence
/// high - both tables, both timers and the frame bit are literal; the field
/// roles follow the already-translated [`fn_80a39560`] of the same class.
pub unsafe fn fn_80a39650(this: usize) {
    if fn_80a395a0(this) == 0 {
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_624(0x10);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_620(0x5A);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_628(0);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
        call3_f64(
            FN_80166EF0,
            read_f32(crate::platform::rel(W146_F32_80B2C26C)) as f64,
            (this + 0x584) as u32,
            0,
        );
        return;
    }

    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(W146_F32_80B2C268)) as f64,
        (this + 0x584) as u32,
        0,
    );

    if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32) != 0 {
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_624(((crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32) - 1) as u32);
    }
    let timer = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32;
    if timer < 2 {
        if timer == 1 {
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_628(0);
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
        }
    } else {
        fn_80a39560(this);
    }

    if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_620() as i32) < 0x10 {
        if platform::read_u32(W146_DAT_8042A200) & 2 != 0 {
            let side = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_61c() ^ 1;
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(side);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((platform::read_u16(crate::platform::rel(W146_DAT_80B2C28C) + side as usize * 2)) as i16);
        }
        if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_620() as i32) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W146_F32_80B2C290)));
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
            switch_state(this, crate::platform::rel(W146_STATE_80B70658));
        }
    }
}

// --- 128d.3 `0x80A397B0` `brakesmoke` respawn step ---------------------------

/// Runs the `brakesmoke` respawn step: clip probe, position reset and state swap.
///
/// The body copies the actor position four units higher, hands it with radius
/// `1.2` to `0x80097170` (a landing probe), then asks `0x80064F50` for the frame
/// commit. On success it resets the three scales to `0.0`, restores the position
/// from the `+0x610` cache, resets the `+0x5B0` motion helper, holds the resting
/// clip and switches to `0x80B70698`.
///
/// # Original
/// - Ghidra: `FUN_80a397b0` at `0x80A397B0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a397b0_FUN_80a397b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0xAC`/`+0xB0`/`+0xB4` position, `+0x610`
///   the cached spawn position, `+0xDC`/`+0xE0`/`+0xE4` the scale triple,
///   `+0x5B0` the motion helper, `+0x584` the clip holder.
///
/// # Side effects
/// One probe call, three position/scale resets and one state switch.
///
/// # Safety
/// The actor, its clip holder and the class vtable must be live.
///
/// # Confidence
/// medium - every store and call is literal; the role of `0x80097170`'s radius
/// is inferred from its `1.2` argument and the sibling respawn steps.
pub unsafe fn fn_80a397b0(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    write_f32(
        point.as_mut_ptr() as usize + 4,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W146_F32_80B2C298)),
    );
    point[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    call3_f64(
        W146_FN_80097170,
        read_f32(crate::platform::rel(W146_F32_80B2C29C)) as f64,
        this as u32,
        point.as_mut_ptr() as u32,
    );

    if call2(FN_80064F50, this as u32, 2) != 0 {
        let reset = read_f32(crate::platform::rel(W146_F32_80B2C26C));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(reset);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(reset);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(reset);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_610()));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_614()));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_618()));
        call1(W146_FN_800DAED0, (this + 0x5B0) as u32);
        call3_f64(FN_80166EF0, reset as f64, (this + 0x584) as u32, 0);
        switch_state(this, crate::platform::rel(W146_STATE_80B70698));
    }
}
