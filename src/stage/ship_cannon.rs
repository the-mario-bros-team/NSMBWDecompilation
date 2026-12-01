//! `daShipCannon_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the fire cannon's burst timer and posts its interface event.
///
/// Decrements the countdown at `+0x63C` while it is nonzero. When it reaches
/// zero and the cannon is inside the camera window ([`fn_80733d90`]), `+0x640`
/// selects the burst builder: `0x80733B00` when zero, otherwise
/// [`fn_80733c30`]. The `0x80830EA0` event is posted on the `+0x394` interface
/// on every zero-count frame, whether or not the window test passes.
///
/// # Original
/// - Ghidra: `FUN_80734170` at `0x80734170` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734170_FUN_80734170.c`
///
/// # Arguments
/// * `this` - fire-cannon object; countdown `+0x63C`, mode `+0x640`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x63C`, may run a burst builder, and calls virtual slot `+0x18` of
/// `+0x394` with `0x80830EA0`.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// high - the countdown, mode branch, both burst targets and the event address
/// are explicit in the raw words.
pub unsafe fn fn_80734170(this: usize) {
    let mut remaining = crate::game::layouts::DaShipCannon::at(this as usize).unk_63c();
    if remaining != 0 {
        remaining -= 1;
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_63c(remaining);
    }

    if remaining == 0 {
        if fn_80733d90(this) != 0 {
            if crate::game::layouts::DaShipCannon::at(this as usize).unk_640() == 0 {
                // unknown: 0x80733B00 is the alternate burst builder; it has no
                // Rust body yet, so it is called by address.
                abi_call1!(crate::platform::rel(0x8073_3B00), this);
            } else {
                fn_80733c30(this);
            }
        }
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0EA0));
    }
}

/// Oscillates the fire cannon's perch tilt and mirrors it for the left barrel.
///
/// Index `(2 * +0x634 + u8(+0x348)) * 2 & 0x1FE` selects a signed step from
/// `0x807CD890` that is accumulated into `+0x644`. While the sum stays within
/// `-0x2000..=0x2000`, `+0x644` snaps to the matching value at `0x807CD7E0`
/// and the `0x80830E60` event is posted. The mirrored angle at `+0x646` is
/// `0x8000 - tilt` for variant `1` and `-tilt` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80734340` at `0x80734340` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80734340_FUN_80734340.c`
///
/// # Arguments
/// * `this` - fire-cannon object; variant `+0x634`, column byte `+0x348`,
///   tilt `+0x644`, mirrored tilt `+0x646`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both tilt halfwords and calls virtual slot `+0x18` of `+0x394` with
/// `0x80830E60` when the snap triggers.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// high - the masked index, both tables, the `0x2000` window and the
/// `addis`/`addi`/`neg` mirror sequence are decoded from the raw words, and the
/// mirror matches the sibling at [`fn_80733a40`].
pub unsafe fn fn_80734340(this: usize) {
    let row = (crate::game::layouts::DaShipCannon::at(this as usize).unk_634() << 1) & 0xFFFF_FFFE;
    let index = ((row
        .wrapping_add(crate::game::layouts::DActor::at(this as usize).facing() as u32)
        << 1)
        & 0x1FE) as usize;

    let tilt = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16)
        .wrapping_add(platform::read_u16(crate::platform::rel(0x807C_D890) + index) as i16);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(tilt as u16);

    if (-0x2000..=0x2000).contains(&tilt) {
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(platform::read_u16(crate::platform::rel(0x807C_D7E0) + index));
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0E60));
    }

    if crate::game::layouts::DaShipCannon::at(this as usize).unk_634() == 1 {
        // observed: `addis +1` / `addi -0x8000` / `neg`, i.e. `0x8000 - tilt`
        // after the 16-bit wrap.
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(0x8000u16.wrapping_sub(crate::game::layouts::DaShipCannon::at(this as usize).unk_644()));
    } else {
        let negated = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16).wrapping_neg();
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(negated as u16);
    }
}

/// Advances the tilt ramp of the rotating rail actor.
///
/// Decrements the delay `+0x63C` (stopping at zero) and, on the frame it
/// reaches zero, adds the per-`(mode, variant)` step from the `s16[4]` table at
/// `0x807CD880` (`{512, -512, -512, 512}`) to `+0x644`. The sum is truncated to
/// a halfword and sign-extended; outside `-9727..=9727` the slot's reset value
/// from the `s16[4]` table at `0x807CD888` (`{9728, -9728, -9728, 9728}`) is
/// stored instead and the message `0x80830EE0` is posted through virtual
/// `+0x18` of the `+0x394` interface. The mirror angle `+0x646` is finally
/// `0x8000 - tilt` when `+0x634 == 1`, else `-tilt`.
///
/// # Original
/// - Ghidra: `FUN_80734240` at `0x8073_4240` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734240_FUN_80734240.c`
///
/// # Arguments
/// * `this` - actor; delay `+0x63C`, mode `+0x634`, variant byte `+0x348`,
///   tilt `+0x644`, mirror `+0x646`, interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May decrement `+0x63C`, write `+0x644`/`+0x646` and dispatch one virtual
/// message.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface vtable.
///
/// # Confidence
/// high - the table index (`rlwinm` pairs producing `((mode*2 + byte) * 2) &
/// 0x1FE`), the `0x2600`/`0xDA00` clamp pair (9728/-9728), the `extsh` before
/// the test, and both table values were read from the image; the mirror
/// `0x8000 - tilt` matches the translated sibling at `0x80733A40`.
pub unsafe fn fn_80734240(this: usize) {
    let delay = crate::game::layouts::DaShipCannon::at(this as usize).unk_63c();
    if delay != 0 {
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_63c(delay - 1);
    }
    if crate::game::layouts::DaShipCannon::at(this as usize).unk_63c() == 0 {
        let mode = crate::game::layouts::DaShipCannon::at(this as usize).unk_634() as i32;
        let slot = ((mode * 2 + crate::game::layouts::DActor::at(this as usize).facing() as i32) * 2 & 0x1FE) as usize;

        let step = platform::read_u16(crate::platform::rel(0x807C_D880) + slot) as i16 as i32;
        let sum = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16 as i32 + step) as u16;
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(sum);

        let tilt = sum as i16 as i32;
        if tilt > 0x25FF || tilt < -0x25FF {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(platform::read_u16(crate::platform::rel(0x807C_D888) + slot));
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0EE0));
        }

        let tilt = crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16;
        if mode == 1 {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(0x8000u16.wrapping_sub(tilt as u16));
        } else {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646((tilt as u16).wrapping_neg());
        }
    }
}
