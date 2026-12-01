//! `daNut_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the height-follower state machine of the `0x80705xxx` actor.
///
/// While `+0x3FC` (a signed 16-bit vertical step) is positive the body only
/// forwards the interface event `0x8082F3A0` to virtual slot `+0x18` of the
/// object at `+0x394`. While the hold counter `+0x40C` is positive it counts
/// down and, when it reaches zero, snaps the floor `+0x3FE` to `-512`.
/// Otherwise it integrates `+0x3FC` by `+0x400`, clamps it against `+0x3FE`,
/// advances the rotation word `+0x100`, emits sound `0x2F7` with the wrapped
/// step as its parameter, re-arms the rate object at `+0x1EC` with `-1.0`, and
/// when flag bit `0x2A` of `+0x274` is set clears the step/floor and drops the
/// vertical node back to the body position `+0xB8`.
///
/// # Original
/// - Ghidra: `FUN_80706510` at `0x80706510` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706510_FUN_80706510.c`
///
/// # Arguments
/// * `this` - the lift actor; step `+0x3FC`, floor `+0x3FE`, rate `+0x400`,
///   hold counter `+0x40C`, angle `+0x100`, position `+0xAC`, node height
///   `+0xB8`, node scale/offset `+0xE8`, flags `+0x274`, interface `+0x394`,
///   rate object `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, `+0x3FE`, `+0x100`, `+0xAC`, `+0xE8`; calls `0x80706230`,
/// `0x8006CD40`, `0x802DE514`, `0x8006A4B0`, `0x801995A0`, `0x8006FA40` and
/// one interface virtual.
///
/// # Safety
/// `this` must be a live actor of this family and `+0x394` must hold a live
/// interface object.
///
/// # Confidence
/// high - every `lha`/`sth` displacement, the `0x2A` mask, the `0x2F7` sound id
/// and both float constants (`-1.0` at `0x807C_C6E8`, `0.0` at `0x807C_C6C4`)
/// are read from the raw words.
pub unsafe fn fn_80706510(this: usize) {
    if platform::read_u16(this + 0x3FC) as i16 <= 0 {
        if platform::read_i32(this + 0x40C) <= 0 {
            let mut delta = (platform::read_u16(this + 0x3FC) as i16 as i32)
                .wrapping_sub(platform::read_u16(this + 0x400) as i16 as i32);
            platform::write_u16(this + 0x3FC, delta as u16);
            // observed: the raw `extsh` re-sign-extends the truncated store.
            delta = delta as i16 as i32;
            let floor = platform::read_u16(this + 0x3FE) as i16 as i32;
            if delta < floor {
                platform::write_u16(this + 0x3FC, floor as u16);
            }

            abi_call1!(crate::platform::rel(0x8070_6230), this);
            abi_call1!(0x8006_CD40, this);

            // observed: reloaded after 0x80706230, exactly as the `lha` at
            // 0x807065AC does.
            let step = platform::read_u16(this + 0x3FC) as i16 as i32;
            let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16 as i32).wrapping_add(step);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

            if step != 0 {
                let wrapped = abi_call1!(0x802D_E514, step as u32) as u16 as i16;
                let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
                abi_call6!(
                    0x8019_95A0,
                    platform::read_u32(0x8042_9D60),
                    0x2F7,
                    platform::read_u32(this),
                    sample.as_ptr() as u32,
                    wrapped as i32 as u32,
                    0
                );
            }

            let mut rate = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_C6E8))]);
            abi_call2!(0x8006_FA40, this + 0x1EC, rate.as_mut_ptr() as u32);

            if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x2A != 0 {
                platform::write_u16(this + 0x3FE, 0);
                platform::write_u16(this + 0x3FC, 0);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6C4)));
                crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
            }
        } else {
            let countdown = platform::read_i32(this + 0x40C) - 1;
            platform::write_i32(this + 0x40C, countdown);
            if countdown == 0 {
                platform::write_u16(this + 0x3FE, 0xFE00);
            }
        }
    } else {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_F3A0u32)
        );
    }
}

/// Unconditional twin of [`fn_80706510`]'s integration path.
///
/// Decrements `+0x3FC` by `+0x400` and clamps against `+0x3FE`, always (there is
/// no positive-step or hold-counter gate), advances the angle `+0x100`, stops
/// the rate object at `+0x1EC`, and while flag `0x15` of `+0x274` is set drops
/// the vertical node to `+0xB8` with a zero offset. It then always emits sound
/// `0x2F6`, and finally signals the `0x8082F360` event on interface slot `+0x18`
/// when flag `0x2A` is set or the clamped step reached zero.
///
/// # Original
/// - Ghidra: `FUN_80706690` at `0x80706690` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706690_FUN_80706690.c`
///
/// # Arguments
/// * `this` - same lift actor layout as [`fn_80706510`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, `+0x3FE`, `+0x100`, `+0xAC`, `+0xE8`; calls `0x80706230`,
/// `0x8006CD40`, `0x8006FA40`, `0x802DE514`, `0x8006A4B0`, `0x801995A0` and one
/// interface virtual.
///
/// # Safety
/// `this` must be a live actor of this family and `+0x394` must hold a live
/// interface object.
///
/// # Confidence
/// high - the two masks (`0x15`, `0x2A`), the `0x2F6` sound id and the
/// `+0x3FC == 0` reload are raw-byte verified.
pub unsafe fn fn_80706690(this: usize) {
    let mut delta = (platform::read_u16(this + 0x3FC) as i16 as i32)
        .wrapping_sub(platform::read_u16(this + 0x400) as i16 as i32);
    platform::write_u16(this + 0x3FC, delta as u16);
    // observed: `extsh` re-sign-extends the truncated store before the compare.
    delta = delta as i16 as i32;
    let floor = platform::read_u16(this + 0x3FE) as i16 as i32;
    if delta < floor {
        platform::write_u16(this + 0x3FC, floor as u16);
    }

    abi_call1!(crate::platform::rel(0x8070_6230), this);
    abi_call1!(0x8006_CD40, this);

    let step = platform::read_u16(this + 0x3FC) as i16 as i32;
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16 as i32).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

    abi_call2!(0x8006_FA40, this + 0x1EC, 0);

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x15 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6C4)));
    }

    let wrapped = abi_call1!(0x802D_E514, step as u32) as u16 as i16;
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call6!(
        0x8019_95A0,
        platform::read_u32(0x8042_9D60),
        0x2F6,
        platform::read_u32(this),
        sample.as_ptr() as u32,
        wrapped as i32 as u32,
        0
    );

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x2A != 0
        || platform::read_u16(this + 0x3FC) as i16 == 0
    {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_F360u32)
        );
    }
}
