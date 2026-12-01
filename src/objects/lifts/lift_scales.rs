//! `daLiftScales_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Enters the loading state when a player steps onto the lift.
///
/// # Original
/// - Ghidra: `FUN_806da220` at `0x806DA220` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da220_FUN_806da220.c`
///
/// # Arguments
/// * `this` - lift actor; trigger masks `+0x358`/`+0x35C`, span `+0x5A0`,
///   state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When either mask intersects the global pad words at `0x8042A078`/
/// `0x8042A07C`, copies `+0x5A0` into `+0x5AC`, re-requests the contact volumes
/// ([`fn_806d9e80`]), runs the paired-single rebuild `0x806D9FC0`, and switches
/// the state to `0x8082DA28`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// high - the two mask tests, the copy, the state pointer and both callees are
/// literal.
pub unsafe fn fn_806da220(this: usize) {
    let pressed = (platform::read_u32(0x8042_A07C) & platform::read_u32(this + 0x35C)) != 0
        || (platform::read_u32(0x8042_A078) & platform::read_u32(this + 0x358)) != 0;
    if pressed {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(f32::from_bits(crate::game::layouts::DaLiftScales::at(this as usize).unk_5a0()));
        fn_806d9e80(this);
        // unknown: 0x806D9FC0 rebuilds the same matrix; its export contains
        // unrecovered GQR lane extraction, so it is invoked by address.
        abi_call1!(crate::platform::rel(0x806D_9FC0), this);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DA28));
    }
}

/// Steps toward the exit state when the riders leave the lift.
///
/// # Original
/// - Ghidra: `FUN_806da2e0` at `0x806DA2E0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da2e0_FUN_806da2e0.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, trigger masks `+0x358`/`+0x35C`,
///   state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With the exit flag set and no pad input, drops every rider ([`fn_806d9f70`])
/// and enters state `0x8082D9E8`. Otherwise rebuilds the matrix, re-runs
/// [`fn_806da120`], and for every selected slot calls [`fn_806db9f0`] before
/// entering `0x8082DA68`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the guards, the state pointers and the `2` seed of the slot mask are
/// literal; `0x806D9FC0` is called by address for the reason given in
/// [`fn_806da220`].
pub unsafe fn fn_806da2e0(this: usize) {
    let quiet = (platform::read_u32(0x8042_A07C) & platform::read_u32(this + 0x35C)) == 0
        && (platform::read_u32(0x8042_A078) & platform::read_u32(this + 0x358)) == 0;
    if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4() != 0 && quiet {
        fn_806d9f70(this);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D9E8));
        return;
    }

    // unknown: 0x806D9FC0, see [`fn_806da220`].
    abi_call1!(crate::platform::rel(0x806D_9FC0), this);
    let selection = fn_806da120(this);
    if selection != 0 {
        let mut bit = 2u32;
        let mut node = abi_call1!(0x8016_25B0, this) as usize;
        while node != 0 {
            if (selection & bit) != 0 {
                fn_806db9f0(node);
            }
            bit >>= 1;
            node = abi_call1!(0x8016_25D0, node) as usize;
        }
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DA68));
    }
}

/// Counts the departure delay down and leaves the lift when it expires.
///
/// # Original
/// - Ghidra: `FUN_806da410` at `0x806DA410` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da410_FUN_806da410.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, delay byte `+0x5BC`, state
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same quiet-exit branch as [`fn_806da2e0`]. Otherwise rebuilds the matrix,
/// re-runs [`fn_806da120`], and either enters the waiting state `0x8082DA28`
/// when the load is empty or decrements `+0x5BC` and enters `0x8082DAA8` when it
/// reaches zero.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the branches, the byte decrement and the three state pointers are
/// literal; `0x806D9FC0` is called by address, see [`fn_806da220`].
pub unsafe fn fn_806da410(this: usize) {
    let quiet = (platform::read_u32(0x8042_A07C) & platform::read_u32(this + 0x35C)) == 0
        && (platform::read_u32(0x8042_A078) & platform::read_u32(this + 0x358)) == 0;
    if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4() != 0 && quiet {
        fn_806d9f70(this);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D9E8));
        return;
    }

    // unknown: 0x806D9FC0, see [`fn_806da220`].
    abi_call1!(crate::platform::rel(0x806D_9FC0), this);
    if fn_806da120(this) == 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DA28));
        return;
    }

    let next = crate::game::layouts::DaLiftScales::at(this as usize).unk_5bc().wrapping_sub(1);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bc(next);
    if next == 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DAA8));
    }
}

/// Counts the departure delay down without rebuilding the lift.
///
/// # Original
/// - Ghidra: `FUN_806da890` at `0x806DA890` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da890_FUN_806da890.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, delay byte `+0x5BC`, state
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If the exit flag is set and no pad input arrives, drops the riders
/// ([`fn_806d9f70`]) and enters `0x8082D9E8`; then always decrements `+0x5BC`
/// and enters `0x8082DB28` when it reaches zero.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the guard, the decrement and both state pointers are literal; the
/// difference from [`fn_806da410`] (no matrix rebuild, no early return) is
/// `// observed:`.
pub unsafe fn fn_806da890(this: usize) {
    if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4() != 0 {
        let quiet = (platform::read_u32(0x8042_A07C) & platform::read_u32(this + 0x35C)) == 0
            && (platform::read_u32(0x8042_A078) & platform::read_u32(this + 0x358)) == 0;
        if quiet {
            fn_806d9f70(this);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D9E8));
        }
    }

    let next = crate::game::layouts::DaLiftScales::at(this as usize).unk_5bc().wrapping_sub(1);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bc(next);
    if next == 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DB28));
    }
}

// ---------------------------------------------------------------------------
// Wave 149: rider tilt, rail height, broom ride, course ramps, castle gate,
// boss key and forest-manager course sync (0x8066DDC0..0x80794C00)
// ---------------------------------------------------------------------------

/// Integrates the balance lift's rider tilt and posts the lift state messages.
///
/// This is the per-frame body of `daLiftScales_c`, the `lift_tenbin` balance
/// lift. It takes the rider load from [`fn_806da120`], integrates the platform
/// rate `+0x5B0`, damps it toward zero when the load is neutral, clamps it to
/// `-3.5..3.5`, rejects a zero crossing against the previous rate, adds it to
/// the accumulated tilt `+0x5AC` against the ceiling `+0x5A8`, plays sound
/// `0x2B5` on every non-zero step and posts one of the three state messages
/// (`0x8082D9E8`, `0x8082DA28`, `0x8082DAE8`) through the interface at
/// `+0x394`. When the tilt hits a stop it selects one of the four rider slots
/// into `+0x5BD` and copies that rider's position relative to the lift into
/// `+0x530..+0x538`.
///
/// # Original
/// - Ghidra: `FUN_806da520` at `0x806DA520` (804 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da520_FUN_806da520.c`
///
/// # Arguments
/// * `this` - `daLiftScales_c` actor; rider masks `+0x358`/`+0x35C`, presence
///   word `+0x5B4`, tilt ceiling `+0x5A8`, tilt `+0x5AC`, rate `+0x5B0`,
///   selected slot byte `+0x5BD`, rider offset `+0x530..+0x538`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5AC`, `+0x5B0`, `+0x530..+0x538` and `+0x5BD`; drops every rider
/// ([`fn_806d9f70`]) and re-seeds the rider heights ([`fn_806d9fc0`]) when the
/// presence word is set but no pad word matches; posts up to one state message;
/// plays cue `0x2B5` through `0x80199390` with the audio manager from
/// `0x80429D60`.
///
/// # Safety
/// `this` must be a live lift actor and `0x8042A078` must hold the two-word
/// rider mask when the presence word is non-zero.
///
/// # Confidence
/// high - the gate, both rate constants, the `-3.5`/`3.5` clamp, the two state
/// words and the three message blocks are literal. `observed:` the two
/// `load == 1` / `load == 2` rate arms are `fsubs`/`fadds` of the same
/// `0.020751953125` literal, and the `else` arm is the `0.078125` decay.
pub unsafe fn fn_806da520(this: usize) {
    let present = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4();
    let mut hit = false;
    if present != 0 {
        // `0x8042A078` holds a pointer to a two-word rider mask in main.dol BSS.
        let mask = platform::read_u32(0x8042_A078) as usize;
        hit = (platform::read_u32(mask) & platform::read_u32(this + 0x358)) != 0
            || (platform::read_u32(mask + 4) & platform::read_u32(this + 0x35C)) != 0;
    }
    if present != 0 && !hit {
        fn_806d9f70(this);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D9E8));
        return;
    }

    let load = fn_806da120(this);
    let mut rate = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0();
    if load == 1 {
        rate -= platform::read_f32(crate::platform::rel(0x807C_B8C0)); // 0.020751953125
    } else if load == 2 {
        rate += platform::read_f32(crate::platform::rel(0x807C_B8C0));
    } else {
        let step = platform::read_f32(crate::platform::rel(0x807C_B8BC)); // 0.078125
        if rate >= 0.0 {
            rate -= step;
            if rate < 0.0 {
                rate = 0.0;
            }
        } else {
            rate += step;
            if rate > 0.0 {
                rate = 0.0;
            }
        }
    }

    let low = platform::read_f32(crate::platform::rel(0x807C_B8C4)); // -3.5
    let high = platform::read_f32(crate::platform::rel(0x807C_B8C8)); // 3.5
    if rate < low {
        rate = low;
    } else if rate > high {
        rate = high;
    }

    // observed: the previous rate is still at `+0x5B0` here, so a sign change
    // against it is suppressed before the accumulation.
    let previous = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0();
    if (rate > 0.0 && previous < 0.0) || (rate < 0.0 && previous > 0.0) {
        rate = 0.0;
    }

    let ceiling = crate::game::layouts::DaLiftScales::at(this as usize).unk_5a8();
    let sum = crate::game::layouts::DaLiftScales::at(this as usize).unk_5ac() + rate;
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(sum);
    let mut stop = 0u32;
    if sum > ceiling {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(ceiling);
        stop = load & 2;
        rate = 0.0;
    } else if sum < 0.0 {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(0.0);
        stop = load & 1;
        rate = 0.0;
    }

    if rate != 0.0 {
        let mut out = crate::platform::GuestLocal::new( [0u8; 8]);
        let mut cue = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x()
                + platform::read_f32(crate::platform::rel(0x807C_B88C)) * crate::game::layouts::DaLiftScales::at(this as usize).unk_5a4(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        abi_call2!(0x8006_A4B0, out.as_mut_ptr(), cue.as_mut_ptr());
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x2B5u32,
            platform::read_u32(this),
            out.as_mut_ptr(),
            0u32
        );
    }

    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5b0(rate);
    fn_806d9fc0(this);

    if stop != 0 {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_538(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bd(0xFF);
        let mut node = abi_call1!(0x8016_25B0, this) as usize;
        while node != 0 {
            for slot in 0..4usize {
                if platform::read_u8(node + 0x584 + slot) != 0 {
                    let x = platform::read_f32(node + 0xAC);
                    let y = platform::read_f32(node + 0xB0);
                    let z = platform::read_f32(node + 0xB4);
                    // observed: the two absolute stores at `0x806DA77C`/`0x806DA788`
                    // are overwritten two instructions later; kept for fidelity.
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(x);
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(y);
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(x - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(y - crate::game::layouts::DBaseActor::at(this as usize).pos().y());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_538(z - crate::game::layouts::DBaseActor::at(this as usize).pos().z());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bd(slot as u8);
                    break;
                }
            }
            if crate::game::layouts::DaLiftScales::at(this as usize).unk_5bd() as i8 >= 0 {
                break;
            }
            // observed: `0x801625D0` is entered with the node still in `r3`.
            node = abi_call1!(0x8016_25D0, node) as usize;
        }
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DAE8));
    } else if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0() == 0.0 && load == 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DA28));
    }
}
