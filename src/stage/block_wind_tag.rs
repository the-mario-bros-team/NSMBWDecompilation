//! `daBlockWindTag_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the bomb's contact/explosion state machine.
///
/// Reads the `+0x3D0` handle through `0x80162D00`, mirrors its `+0x394` value
/// into `+0x3EC`, and when that value crosses `0.0` (was non-zero, previous
/// sample `0.0`) clears `+0x3E0`, rotates the four-phase word `+0x3F4` and
/// resets `+0x3F8`/`+0x3FC`. While the phase word is odd the body tests the
/// `0.1`/`0.2` thresholds, runs the `+0x3E0`/`+0x400` countdowns and calls
/// `0x806564A0(actor, falling)`.
///
/// # Original
/// - Ghidra: `FUN_806566f0` at `0x806566F0` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806566f0_FUN_806566f0.c`
///
/// # Arguments
/// * `actor` - the actor; handle `+0x3D0`, state `+0x3E0`, samples
///   `+0x3EC`/`+0x3F0`, phase `+0x3F4`, flags `+0x3F8`/`+0x3FC`, counter
///   `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The sample/phase stores and one `0x806564A0` call per eligible frame.
///
/// # Safety
/// `[actor+0x3D0]` must resolve through `0x80162D00` to a record readable at
/// `+0x394`/`+0x398`.
///
/// # Confidence
/// medium - every offset, threshold and branch is literal; `0x80162D00`'s
/// record layout (a height/nozzle pair) is inferred from the two compared
/// floats, and `0x806564A0` is called address-only.
pub unsafe fn fn_806566f0(actor: usize) {
    let record = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x3D0)) as usize;
    // observed: 0.0f is `0x807C8910`, 0.1f `0x807C8918`, 0.2f `0x807C891C`.
    let zero = platform::read_f32(crate::platform::rel(0x807C_8910));
    if record == 0 {
        return;
    }

    let sample = platform::read_f32(record + 0x394);
    platform::write_f32(actor + 0x3EC, sample);
    if sample != zero && platform::read_f32(actor + 0x3F0) == zero {
        platform::write_u32(actor + 0x3E0, 0);
        let phase = (platform::read_i32(actor + 0x3F4) + 1) as u32 & 3;
        platform::write_u32(actor + 0x3F4, phase);
        platform::write_u32(actor + 0x3F8, 0);
        if platform::read_i32(actor + 0x400) == 0 {
            platform::write_u32(actor + 0x3FC, 0);
        }
    }
    platform::write_f32(actor + 0x3F0, platform::read_f32(actor + 0x3EC));

    let limit = platform::read_f32(record + 0x398);
    if platform::read_f32(actor + 0x3EC) == limit {
        platform::write_u32(actor + 0x3F8, 1);
    }
    if platform::read_u32(actor + 0x3F4) & 1 == 0 {
        return;
    }

    let mut trigger = false;
    if platform::read_i32(actor + 0x3F8) == 0 {
        if platform::read_f32(crate::platform::rel(0x807C_8918)) <= platform::read_f32(actor + 0x3EC) {
            trigger = true;
        }
    } else if platform::read_i32(actor + 0x3FC) != 0 {
        if platform::read_i32(actor + 0x400) != 0 {
            let counter = platform::read_i32(actor + 0x400) - 1;
            platform::write_i32(actor + 0x400, counter);
        }
        if platform::read_i32(actor + 0x400) != 0
            && platform::read_f32(actor + 0x3EC) == limit
        {
            trigger = true;
        }
    }
    if !trigger {
        return;
    }

    let falling = platform::read_f32(actor + 0x3EC) <= zero;
    if platform::read_i32(actor + 0x3E0) != 0 {
        let timer = platform::read_i32(actor + 0x3E0) - 1;
        platform::write_i32(actor + 0x3E0, timer);
    }
    if platform::read_i32(actor + 0x3E0) == 0 {
        let wait = if platform::read_f32(actor + 0x3EC) < platform::read_f32(crate::platform::rel(0x807C_891C)) {
            0x20
        } else {
            8
        };
        platform::write_i32(actor + 0x3E0, wait);
        // unknown: 0x806564A0 advances the explosion effect; its own export
        // ends in the out-of-range call 0x80A46F60, so it stays address-only.
        abi_call2!(crate::platform::rel(0x8065_64A0), actor, falling as u32);
    }
}

/// Binds one of two interface tags after refreshing the `0x79` handle.
///
/// # Original
/// - Ghidra: `FUN_80656570` at `0x80656570` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656570_FUN_80656570.c`
///
/// # Arguments
/// * `this` - actor; tag selector `+0x3E8`, interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80656500`]; while `+0x3E8 == 1` it dispatches the `+0x394`
/// interface's virtual `+0x18` with tag `0x80828920`, otherwise with
/// `0x808288E0`.
///
/// # Safety
/// `+0x394` must hold a live interface object.
///
/// # Confidence
/// high - the guard, the `== 1` test, the `+0x18` slot and both tag addresses
/// are literal; the two tags are `// unknown:` beyond being interface
/// descriptors.
pub unsafe fn fn_80656570(this: usize) {
    if !fn_80656500(this) {
        return;
    }

    // observed: `0x394(r31)` is the interface pointer and `0x18(r12)` its slot,
    // so the receiver is the embedded object at `this + 0x394`.
    let interface = this + 0x394;
    let vtable = platform::read_u32(interface) as usize;
    let entry = platform::read_u32(vtable + 0x18) as usize;
    let tag = if crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e8() == 1 {
        crate::platform::rel(0x8082_8920u32)
    } else {
        crate::platform::rel(0x8082_88E0u32)
    };
    abi_call2!(entry, interface as u32, tag);
}

/// Re-arms the camera-window timer while a player sits inside the window.
///
/// `0x80656080` gates the body. The `+0x3E0` countdown is then decremented when
/// non-zero and the function returns while it is still positive. At zero it
/// compares the camera height `[0x80429E00].+0x38` against the shared screen
/// base `[0x80429DD0] + 0x8FEA8`: a negative gap reloads `0x20`, otherwise `8`;
/// then `0x80656310(this, 1)` runs.
///
/// # Original
/// - Ghidra: `FUN_80656610` at `0x80656610` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80656610_FUN_80656610.c`
///
/// # Arguments
/// * `this` - owner of the `+0x3E0` countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3E0` and runs `0x80656310` on the re-arm frame.
///
/// # Safety
/// `0x80429E00` and `0x80429DD0` must hold the camera and shared screen base.
///
/// # Confidence
/// high - the `addis r5,r5,9` + `-0x158` addressing resolves to
/// `[0x80429DD0] + 0x8FEA8` (same base as `fn_806488e0`), `0x807C8910` is
/// `0.0`, and the `8`/`0x20` arms are the two `li` at `0x8065668C`/`0x80656680`.
pub unsafe fn fn_80656610(this: usize) {
    if fn_80656080(this) == 0 {
        return;
    }
    let timer = crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e0();
    if timer != 0 {
        crate::game::layouts::DaBlockWindTag::at(this as usize).set_unk_3e0(timer - 1);
    }
    if crate::game::layouts::DaBlockWindTag::at(this as usize).unk_3e0() != 0 {
        return;
    }

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let screen = platform::read_u32(0x8042_9DD0) as usize;
    let gap = platform::read_f32(camera + 0x38) - platform::read_f32(screen + 0x8FEA8);
    crate::game::layouts::DaBlockWindTag::at(this as usize).set_unk_3e0(if gap < platform::read_f32(crate::platform::rel(0x807C_8910)) {
            0x20
        } else {
            8
        });
    fn_80656310(this, 1);
}
