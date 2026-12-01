//! `daKokoopaSearchFire_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Retires the actor when `+0x460` is set after refreshing the magic attack.
///
/// # Original
/// `FUN_806b98c0`, `0x806b98c0`, 112 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b98c0_FUN_806b98c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806B96F0` by address, then on `+0x460 != 0` selects state
/// `0x8082C680`, rebuilds the transform through [`fn_806b92c0`], and calls
/// interface virtual `+0x1C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and all three calls are explicit.
pub unsafe fn fn_806b98c0(actor: usize) {
    // observed: the C drops the `this` argument of 0x806B96F0; it stays in r3.
    fn_806b96f0(actor);
    if platform::read_u32(actor + 0x460) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_C680));
        fn_806b92c0(actor);
        vmethod0(actor + 0x394, 0x1C);
    }
}

/// Initialises the magic-attack countdown, direction and sound.
///
/// # Original
/// `FUN_806b9930`, `0x806b9930`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9930_FUN_806b9930.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; countdown `+0x470`, direction `+0x47C`,
///   current angle `+0x47E`, player `+0x484`, tick count `+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the animation state at `+0x148`, stores the random direction from
/// [`fn_806b9740`] and the angle from `0x806B9800`, corrects the angle for the
/// local player's variant byte, stores the tick count from `0x80C3DFD0`, and
/// queues sound `0x51D`.
///
/// # Safety
/// `actor` must be live; the player and boss helpers must be initialised.
///
/// # Confidence
/// high - every store and both angle corrections are explicit. `0x806B9800`
/// is GQR-rejected and stays an address-only call.
pub unsafe fn fn_806b9930(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;

    abi_call1!(0x8008_C330, actor + 0x148);
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(call_f32_1(crate::platform::rel(0x80C3_DFA0), player as u32));
    platform::write_u32(actor + 0x470, 0x10);

    platform::write_u32(actor + 0x484, fn_806b9740(actor));

    // unknown: 0x806B9800 is GQR-rejected; it returns a `s16` angle in r3.
    let angle = abi_call1!(crate::platform::rel(0x806B_9800), actor) as u16 as i16;
    platform::write_u16(actor + 0x47C, angle as u16);
    platform::write_u16(actor + 0x47E, angle as u16);

    let variant = platform::read_u8(player + 0x348);
    if variant == 0 {
        if (angle as u16).wrapping_add(0xD000) < 0x1001 {
            platform::write_u16(actor + 0x47E, 0x3000);
        }
    } else if (angle as u16).wrapping_add(0xC000) < 0x1001 {
        platform::write_u16(actor + 0x47E, 0x5000);
    }

    platform::write_u32(actor + 0x480, abi_call1!(crate::platform::rel(0x80C3_DFD0), player as u32));

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x51D,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Queues sound `0x57F` at the actor position.
///
/// # Original
/// `FUN_806B9C60`, `0x806B9C60`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9c60_FUN_806b9c60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; the three-float position starts at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Samples the position through `0x8006A4B0` and queues sound `0x57F` through
/// `0x80198C30` with the sound-manager word at `0x80429D60`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// high - both calls and the sound id are explicit. The class is `// unknown:`.
pub unsafe fn fn_806b9c60(actor: usize) {
    let sound_manager = platform::read_u32(0x8042_9D60);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_manager,
        0x57F,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Per-frame update of a rotating actor whose two angles drive `+0xE8`/`+0xEC`.
///
/// Ticks the `+0x434` sub-object, blends the `+0x47C` halfword with an imported
/// angle into `+0x47E`, stores `+0x10C * cos/sin(angle)`, then runs the shared
/// update chain and the `+0x480` retry counter. Two of the callees are import
/// relocations whose bodies are not in this REL.
///
/// # Original
/// - Ghidra: `FUN_806b9a30` at `0x806B9A30` (476 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9a30_FUN_806b9a30.c`
///
/// # Arguments
/// * `this` - object with the `+0x434` sub-object, the `+0x47C`/`+0x47E` angles,
///   `+0x10C` radius, `+0x470`/`+0x480` counters, `+0x484` selector and the
///   `+0x394` sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0x470`, `+0x47C`, `+0x47E`, `+0x480` and `+0x484`;
/// calls the two imports, `0x80162590`, `0x8015F4F0`, `0x8006CD40`,
/// `0x8005F900`, `0x80162510` and six bodies of this module.
///
/// # Safety
/// `this` must be a live actor; the imports at `0x80C3DFC0`/`0x80C3DFB0` must be
/// resolved by the loader.
///
/// # Confidence
/// medium - both `qr3` loads are u16 (GQR3 = 0x00050005) and every branch is
/// literal; the two imports and the `0x80429CA8` bitmask are named, not resolved.
pub unsafe fn fn_806b9a30(this: usize) {
    // unknown: 0x80162590(this) returns `*(this[0x10] + 0x10)` or 0 - a manager
    // pointer derived from the actor; its result is only forwarded to the two
    // imports below.
    let global = abi_call1!(0x8016_2590, this) as usize;
    vmethod0(this + 0x434, 0x14);
    // unknown: 0x80C3DFC0 / 0x80C3DFB0 are import-relocation targets outside the
    // REL image; the first returns an angle, the second a repeat period.
    let target_angle = abi_call1!(crate::platform::rel(0x80C3_DFC0), global) as u16 as i16;
    abi_call3!(
        0x8015_F4F0,
        this + 0x47E,
        crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_47c() as i16 as i32,
        target_angle as i32
    );

    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_AC50));
    let angle = crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_47e();
    let radius = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let cosine = f32_of_f32(0x8023_7C40, angle as f32 * inverse256);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(radius * cosine);
    let sine = f32_of_f32(0x8023_7BD0, angle as f32 * inverse256);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(radius * sine);

    abi_call1!(0x8006_CD40, this);
    if (crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_470() as i32) > 0 {
        crate::game::layouts::DaKokoopaSearchFire::at(this as usize).set_unk_470(crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_470().wrapping_sub(1));
        fn_806b96f0(this);
    }
    fn_806b96c0(this);

    if fn_806b94e0(this) == 0 {
        let remaining = (crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_480() as i32) - 1;
        crate::game::layouts::DaKokoopaSearchFire::at(this as usize).set_unk_480(remaining as u32);
        if remaining < 1 {
            vmethod0(this, 0xE4);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_C700));
        } else {
            let period = abi_call1!(crate::platform::rel(0x80C3_DFB0), global) as i32;
            if remaining % period == 0 {
                let selector = crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_484();
                // observed: `lbz` of the main.dol bitmask at 0x80429CA8.
                let mask = platform::read_u8(0x8042_9CA8) as u32;
                if abi_call1!(0x8005_F900, selector) == 0
                    || (mask & (1u32 << (selector & 0xFF))) == 0
                {
                    crate::game::layouts::DaKokoopaSearchFire::at(this as usize).set_unk_484(fn_806b9740(this));
                }
                if crate::game::layouts::DaKokoopaSearchFire::at(this as usize).unk_484() < 4 {
                    // unknown: 0x806B9800 is the untranslated next-angle picker;
                    // its result is stored as a halfword.
                    crate::game::layouts::DaKokoopaSearchFire::at(this as usize).set_unk_47c(abi_call1!(crate::platform::rel(0x806B_9800), this) as u16);
                }
            }
        }
        fn_806b92c0(this);
    } else {
        vmethod0(this, 0xE0);
        abi_call1!(0x8016_2510, this);
    }
}

/// Finalises an actor: resets its aim, runs the `+0xE0` virtual, then frees it.
///
/// # Original
/// - Ghidra: `FUN_806b9cb0` at `0x806B9CB0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9cb0_FUN_806b9cb0.c`
///
/// # Arguments
/// * `this` - actor being deleted; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806b9720`]`(this)`, then virtual slot `+0xE0` of the `+0x60`
/// vtable with `this` as the receiver, then `0x8016_2510(this)` (the actor
/// allocator's release).
///
/// # Safety
/// `this` must be live and its `+0x60` vtable valid; after the release the
/// pointer is dangling.
///
/// # Confidence
/// high - Ghidra prints the first call without arguments, but the raw words are
/// `mr r3,r31` from the prologue then `bl 0x806b9720`, so the actor pointer is
/// passed; the `+0xE0` slot is loaded from `+0x60` and the release target is
/// the same one used by [`fn_806b1be0`].
pub unsafe fn fn_806b9cb0(this: usize) {
    fn_806b9720(this);
    actor_method0(this, 0xE0);
    abi_call1!(0x8016_2510, this);
}
