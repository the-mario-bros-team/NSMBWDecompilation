//! `daLiftSlideKinoko_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Steps one bite/gear countdown and re-applies the plane heights.
///
/// # Original
/// - Ghidra: `FUN_806ddf50` at `0x806DDF50` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ddf50_FUN_806ddf50.c`
///
/// # Arguments
/// * `actor` - lift actor; countdown `+0x724`, phase `+0x720`, interface
///   `+0x394`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x724`; at zero it switches the interface to state `0x8082DD28`.
/// Otherwise it advances `+0x720` by `0x2C8`, clamps a negative result to
/// `0x8000`, and posts sound `0x2C3` through `0x80199390` with the actor id and
/// the position copied by `0x8006A4B0`. It finally stores the phase-to-height
/// conversion from `0x806DDA10` into `+0x710` and calls [`fn_806ddaf0`].
///
/// # Safety
/// `actor` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - the countdown, the wrap, the sound id and the two calls are literal.
pub unsafe fn fn_806ddf50(actor: usize) {
    let remaining = platform::read_u8(actor + 0x724).wrapping_sub(1);
    platform::write_u8(actor + 0x724, remaining);
    if remaining == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DD28));
    } else {
        let phase = platform::read_u16(actor + 0x720).wrapping_add(0x2C8);
        platform::write_u16(actor + 0x720, phase);
        if (phase as i16) < 0 {
            platform::write_u16(actor + 0x720, 0x8000);
        }
        let sound = platform::read_u32(0x8042_9D60);
        let id = platform::read_u32(actor);
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(
            0x8019_9390,
            sound,
            0x2C3,
            id,
            position.as_mut_ptr() as u32,
            0
        );
    }
    let height = call_u32x2_f32(crate::platform::rel(0x806D_DA10), actor as u32, platform::read_u16(actor + 0x720) as u32);
    platform::write_f32(actor + 0x710, height);
    fn_806ddaf0(actor);
}

/// Steps the second bite/gear countdown and re-applies the plane heights.
///
/// # Original
/// - Ghidra: `FUN_806de1c0` at `0x806DE1C0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de1c0_FUN_806de1c0.c`
///
/// # Arguments
/// * `actor` - lift actor; countdown `+0x724`, phase `+0x720`, interface
///   `+0x394`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`fn_806ddf50`] with three differences: the state is
/// `0x8082DE28`, the phase step is `0x2C8` clamped to `0` when it does not go
/// negative, and the sound id is `0x2C4`.
///
/// # Safety
/// `actor` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - the clamp direction, the state pointer and the sound id are literal and
/// differ from [`fn_806ddf50`] exactly as the export shows.
pub unsafe fn fn_806de1c0(actor: usize) {
    let remaining = platform::read_u8(actor + 0x724).wrapping_sub(1);
    platform::write_u8(actor + 0x724, remaining);
    if remaining == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DE28));
    } else {
        let phase = platform::read_u16(actor + 0x720).wrapping_add(0x2C8);
        platform::write_u16(actor + 0x720, phase);
        if (phase as i16) >= 0 {
            platform::write_u16(actor + 0x720, 0);
        }
        let sound = platform::read_u32(0x8042_9D60);
        let id = platform::read_u32(actor);
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(
            0x8019_9390,
            sound,
            0x2C4,
            id,
            position.as_mut_ptr() as u32,
            0
        );
    }
    let height = call_u32x2_f32(crate::platform::rel(0x806D_DA10), actor as u32, platform::read_u16(actor + 0x720) as u32);
    platform::write_f32(actor + 0x710, height);
    fn_806ddaf0(actor);
}

/// Counts down the effect timer; on expiry resets the `+0x394` interface,
/// otherwise advances the visual phase.
///
/// # Original
/// - Ghidra: `FUN_806de0b0` at `0x806DE0B0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de0b0_FUN_806de0b0.c`
///
/// # Arguments
/// * `this` - object with timer `+0x724`, phase `+0x722` and interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer byte; on expiry calls the `+0x18` virtual of `this+0x394`
/// with the descriptor `0x8082DDA8`, otherwise evaluates one discarded sine and
/// steps the phase by `0x800`.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a live interface object.
///
/// # Confidence
/// medium - the countdown, branch, phase step and sine argument are literal;
/// the reset target is a virtual call and `0x8082DDA8` is a BSS cell whose
/// contents are never written by this REL.
pub unsafe fn fn_806de0b0(this: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_724().wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_724(remaining);

    if remaining == 0 {
        // observed: `lwzu r12,916(r3)` moves the receiver to `this+0x394`.
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DDA8));
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_722();
        let _discarded = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0)),
        );
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_722(phase.wrapping_add(0x800));
    }
}

/// Byte-for-byte twin of [`fn_806de0b0`] with the `0x8082DEA8` reset
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_806de320` at `0x806DE320` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de320_FUN_806de320.c`
///
/// # Arguments
/// * `this` - object with timer `+0x724`, phase `+0x722` and interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_806de0b0`]; only the interface argument (`0x8082DEA8` rather
/// than `0x8082DDA8`) and one branch displacement differ.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a live interface object.
///
/// # Confidence
/// medium - the two ranges differ in exactly two words; both are transcribed
/// literally, and the reset descriptor is a BSS cell.
pub unsafe fn fn_806de320(this: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_724().wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_724(remaining);

    if remaining == 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DEA8));
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_722();
        let _discarded = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0)),
        );
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_722(phase.wrapping_add(0x800));
    }
}
