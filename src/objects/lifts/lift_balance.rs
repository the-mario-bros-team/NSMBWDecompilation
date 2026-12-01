//! `daLiftBalance_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Notifies the ride state machine when the player count reaches the target.
///
/// # Original
/// `FUN_806C7BA0`, `0x806C7BA0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c7ba0_FUN_806c7ba0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; target count at `+0x499`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the untranslated `0x806C7890` probe with three stack results, and when
/// the target count is reached switches the interface to `DAT_8082D0C8`.
///
/// # Safety
/// `actor` must be live and `0x806C7890` must be the probe described by the
/// export.
///
/// # Confidence
/// high - the compare and the interface switch are explicit.
/// `// unknown:` the three probe outputs at `sp+0x10`, `sp+0x0C`, `sp+0x08` are
/// only four and twelve bytes wide in the frame.
pub unsafe fn fn_806c7ba0(actor: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 0x1C]);
    let base = scratch.as_mut_ptr();
    let count = abi_call4!(
        crate::platform::rel(0x806C_7890),
        actor,
        base.add(0x10) as u32,
        base.add(0x0C) as u32,
        base.add(0x08) as u32
    );
    if (platform::read_u8(actor + 0x499) as i32) <= count as i32 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D0C8));
    }
}

/// Per-frame attack/charge tick: speed ramp, flash countdown and section limit.
///
/// Asks the child scanner `0x806C7890` for `(sum, hit, flags)`, advances the
/// speed accumulator `+0xAC` by a table-selected amount (or by `0.0` while
/// `flags & 2` is held), maintains the two-entry flash countdown, converts the
/// speed to a 16-bit angle for `0x806C7A20`, and finally clamps `+0xB0` to a
/// value derived from the current stage's section-4b entry, calling the
/// object's virtual `+0x18` slot when the clamp bites.
///
/// # Original
/// - Ghidra: `FUN_806c7c20` at `0x806C7C20` (668 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7c20_FUN_806c7c20.c`
///
/// # Arguments
/// * `this` - owner; speed `+0xAC`, clamp value `+0xB0`, section id `+0x349`,
///   interface object `+0x394`, countdown pair `+0x494`/`+0x496`, modes
///   `+0x498`/`+0x49A`/`+0x49B`, flash `+0x49E` and flags `+0x49F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, the countdown fields and the flash fields, and calls
/// `0x806C7890`, `0x806C7A20`, `0x8008E410` and one vtable slot.
///
/// # Safety
/// `this` must be a live object; the scanner writes through the three stack
/// locals handed to it, so nothing outside `this` is dereferenced here.
///
/// # Confidence
/// medium - every store, constant and comparison is literal, but the contract of
/// `0x806C7890` (its `(sum, hit, flags)` out-parameters) is taken from the
/// sibling spec analysis rather than from this body, and the limit conversion is
/// an arithmetic re-derivation (see below). `observed:` the raw words at
/// `0x806C7E40..0x806C7E74` compute `-(raw * 4096 + 0x80000) / 4096`, i.e.
/// exactly `-(raw + 128.0)`, not the `(raw - 0x80000) / 4096` the wave-151 spec
/// prose states: `neg r3,r0` runs before `addis r0,r3,-8`.
pub unsafe fn fn_806c7c20(this: usize) {
    let mut pos = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let mut hit = crate::platform::GuestLocal::<i32>::new( 0i32);
    let mut flags = crate::platform::GuestLocal::<u32>::new( 0u32);
    let count = abi_call4!(
        crate::platform::rel(0x806C_7890),
        this,
        (pos.as_mut_ptr() as *mut f32) as usize,
        (hit.as_mut_ptr() as *mut i32) as usize,
        (flags.as_mut_ptr() as *mut u32) as usize
    ) as i32;

    // observed: `addi r0,r4,-2` + `cmpli r0,1` is an unsigned range test, so both
    // mode 2 and mode 3 take the first arm.
    let mode2 = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49a();
    if mode2.wrapping_sub(2) <= 1 {
        if count < crate::game::layouts::DaLiftBalance::at(this as usize).unk_49b() as i32 {
            let v = crate::game::layouts::DaLiftBalance::at(this as usize).unk_496() as i16;
            crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(v.wrapping_sub(1) as u16);
        } else {
            crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(crate::game::layouts::DaLiftBalance::at(this as usize).unk_494());
        }
    } else if mode2 == 1 {
        let v = crate::game::layouts::DaLiftBalance::at(this as usize).unk_496() as i16;
        crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(v.wrapping_sub(1) as u16);
    }

    let mut speed = platform::read_f32(crate::platform::rel(0x807C_B104));
    if *flags & 2 == 0 {
        // observed: `lfsx` with `count * 4` and no bounds check; `count` indexes
        // the same array that holds the `+-4.0` clamps at index 7 and 8.
        let slot = crate::platform::rel(0x807C_B114usize).wrapping_add((count as u32).wrapping_mul(4) as usize);
        speed = *pos * platform::read_f32(slot);
        if speed < platform::read_f32(crate::platform::rel(0x807C_B130)) {
            speed = platform::read_f32(crate::platform::rel(0x807C_B130));
        } else if speed > platform::read_f32(crate::platform::rel(0x807C_B134)) {
            speed = platform::read_f32(crate::platform::rel(0x807C_B134));
        }
    }

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + speed);
    match crate::game::layouts::DaLiftBalance::at(this as usize).unk_498() {
        0 => {
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B138));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        1 => {
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B13C));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        2 => {
            if *flags & 1 != 0 {
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(0x78);
                let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() | 0x80;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
            } else if *hit != 0 && crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x80 != 0 {
                let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x7F;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(0);
            }
            let t = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49e();
            if t != 0 {
                let t = t - 1;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(t);
                if t == 0 {
                    let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x7F;
                    crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
                }
            }
            // observed: `rlwinm r0,r0,27,29,29` extracts flag bit 7 into the
            // `+0.25` / `-0.25` slot pair at `0x807CB128`.
            let idx = if crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x80 != 0 {
                4
            } else {
                0
            };
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B128) + idx);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        _ => {}
    }

    if *flags & 2 == 0 {
        // observed: `fneg` then two `fmuls` (0.25 and 4096.0), then `fctiwz` and
        // `extsh`, i.e. truncation toward zero followed by a 16-bit wrap.
        let a = (-speed) * platform::read_f32(crate::platform::rel(0x807C_B138)) * platform::read_f32(crate::platform::rel(0x807C_B140));
        abi_call2!(crate::platform::rel(0x806C_7A20), this, (a as i32) as i16 as u32);
    }

    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage_base = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if platform::read_u32(stage_base + 0x2C) == 0 {
        0
    } else {
        stage_base
    };
    // unknown: 0x8008E410 returns the section-4b descriptor for `(stage, id)`;
    // only its `+2` u16 is read here.
    let entry = abi_call3!(0x8008_E410, stage, crate::game::layouts::DActor::at(this as usize).unk_349(), 0) as usize;
    let raw = platform::read_u16(entry + 2) as i32;
    let limit = -((raw as f32) + 128.0);
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() >= limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(limit);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D108));
    }
}
