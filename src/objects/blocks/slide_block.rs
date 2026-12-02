//! `daSlideBlock_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Per-frame driver: watches for the landing motion and queues sound `0x26F`.
///
/// # Original
/// - Ghidra: `FUN_80738f00` at `0x80738f00` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738f00_FUN_80738f00.c`
///
/// # Arguments
/// * `actor` - live actor; landing latch `+0x460`, ground word `+0xEC`,
///   motion at `+0x1EC`, position `+0xAC`, spawn position `+0xB8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the standard `0x8006CDE0`/`0x8006CD40` pre/post pair, queues sound
/// `0x26F` once when `+0x460` latches, zeroes `+0xEC`, and copies the spawn
/// position into `+0xAC` when `0x8006FA40` reports a hit. Finally sends the
/// two-word record `0x80429D08/0x80429D0C` through `0x800651C0(actor, 7, ...)`.
///
/// # Safety
/// `actor` and its motion object must be live; the sound manager at
/// `0x80429D60` must be initialised.
///
/// # Confidence
/// medium - every branch and store is literal; the float word stored into
/// `+0xEC` is the `0.0f` constant at `0x807CDBE4` reused from the same local
/// that first held the sound manager, which is `// observed:` from the export.
pub unsafe fn fn_80738f00(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    let manager = platform::read_u32(0x8042_9D60);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        platform::write_u32(actor + 0x460, 0);
    } else {
        if platform::read_i32(actor + 0x460) == 0 {
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(0x8019_8C30, manager, 0x26F, sample.as_ptr() as u32, 0);
        }
        platform::write_u32(actor + 0x460, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DBE4))));
    }

    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
    }

    let record = crate::platform::GuestLocal::new( [
        platform::read_u32(0x8042_9D08),
        platform::read_u32(0x8042_9D0C),
    ]);
    abi_call3!(0x8006_51C0, actor, 7, record.as_ptr() as u32);
}

/// Snaps the actor to the flat collision shape and clears its motion.
///
/// # Original
/// - Ghidra: `FUN_80738ff0` at `0x80738ff0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738ff0_FUN_80738ff0.c`
///
/// # Arguments
/// * `actor` - live actor; half extents `+0x464`/`+0x468`, position words
///   `+0x16C`/`+0x170`, state word `+0x578`, mask `+0x47C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the flat records with [`fn_80738690`], sets state `2`, adds
/// `0x900000` to the `+0x47C` mask, offsets the position by the half extents
/// plus `1.0`, and calls `0x80065480(actor, 7, character)`.
///
/// # Safety
/// `actor` must be live and the motion object initialised.
///
/// # Confidence
/// medium - all constants and stores are literal; Ghidra prints the
/// [`fn_80738690`] call without an operand, so the receiver is `// observed:`
/// from the fact that `actor` stays live in a callee-saved register.
pub unsafe fn fn_80738ff0(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8073_8690u32), || fn_80738690(actor));

    let half_y = 0.5f32 * platform::read_f32(actor + 0x468);
    let half_x = 0.5f32 * platform::read_f32(actor + 0x464);

    platform::write_u32(actor + 0x578, 2);
    platform::write_u32(actor + 0x47C, platform::read_u32(actor + 0x47C) | 0x90_0000);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(1.0f32 + half_y);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(1.0f32 + half_x);
    abi_call3!(0x8006_5480, actor, 7, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as u32);
}

/// Rebinds the actor to its owning player and rebuilds its flat records.
///
/// # Original
/// - Ghidra: `FUN_80739080` at `0x80739080` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80739080_FUN_80739080.c`
///
/// # Arguments
/// * `actor` - live actor; character byte `+0x38D`, mask word `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the character object through `0x8005F900`, hands it to
/// `0x8012E510`, clears the low two bits of `+0x12C`, and calls
/// [`fn_80738580`].
///
/// # Safety
/// `actor` must be live and the character resolver initialised.
///
/// # Confidence
/// high - the resolver, the mask and the call are literal.
pub unsafe fn fn_80739080(actor: usize) {
    let character = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as u32);
    abi_call2!(0x8012_E510, character, actor);
    crate::game::layouts::DActor::at(actor as usize).set_unk_12c(crate::game::layouts::DActor::at(actor as usize).unk_12c() & 0xFFFF_FFFC);
    crate::platform::in_frame(crate::platform::rel(0x8073_8580u32), || fn_80738580(actor));
}

/// Resets the actor to its "mounted" pose and forces the three masks.
///
/// # Original
/// - Ghidra: `FUN_80739300` at `0x80739300` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80739300_FUN_80739300.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x348`, character byte `+0x38D`,
///   half extents `+0x464`/`+0x468`, masks `+0x46C`, `+0x47C`, `+0x48C`,
///   `+0x57C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pitch/yaw pair `+0xE8`/`+0xF4` from the two direction tables at
/// `0x807CDC10` (pitch `3.0`/`-3.0`) and `0x807CDC18` (yaw `4.0`/`-4.0`) plus
/// `0.75 * character[+0xE8]`, stores the `0.0625f` and `-1.0f`/`0.0f`
/// constants, rebuilds the position words `+0x164..+0x170` from the half
/// extents and the `{1.0, -1.0}` table at `0x807CDBD0`, sets `+0x175 = 9`,
/// calls `0x80065CB0`, and ORs `0x1000`/`0xC0000`/`0x9C0000` into the masks.
///
/// # Safety
/// `actor` must be live and the character object resolvable.
///
/// # Confidence
/// medium - every store and table index is literal; the `fVar1 < fVar2 &&
/// fVar2 < fVar1` clamp cannot be taken (it is dead in the C, reproduced here
/// for fidelity), and the pitch/yaw roles are `// inferred:` from the angle
/// stores.
pub unsafe fn fn_80739300(actor: usize) {
    let character = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as u32) as usize;
    let direction = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let index = direction * 4;

    let mut pitch = platform::read_f32(crate::platform::rel(0x807C_DC10) + index);
    let lift = 0.75f32 * platform::read_f32(character + 0xE8);
    let yaw = platform::read_f32(crate::platform::rel(0x807C_DC18) + index);

    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(0.0625f32);
    pitch += lift;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(yaw);
    if pitch < yaw && yaw < pitch {
        // observed: both comparisons cannot hold at once, so this branch is
        // unreachable; it is kept because the export prints it.
        pitch = yaw;
    }

    let half_y = 0.5f32 * platform::read_f32(actor + 0x468);
    let half_x = 0.5f32 * platform::read_f32(actor + 0x464);
    let sway = 2.0f32 * platform::read_f32(crate::platform::rel(0x807C_DBD0) + index);
    let span = 2.0f32 + half_y;

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(pitch);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(-1.0f32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(0.0f32);
    platform::write_u32(actor + 0x460, 0);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(sway);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(span);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(half_x);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(half_y);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() | 0xB0);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 0x200);
    abi_call1!(0x8006_5CB0, actor);
    platform::write_u32(actor + 0x57C, platform::read_u32(actor + 0x57C) | 0x1000);
    platform::write_u32(actor + 0x47C, platform::read_u32(actor + 0x47C) | 0x9C_0000);
    platform::write_u32(actor + 0x46C, platform::read_u32(actor + 0x46C) | 0xC_0000);
    platform::write_u32(actor + 0x48C, platform::read_u32(actor + 0x48C) | 0x9C_0000);
}

/// Frame driver for the "driven" state: queues sound `0x26D` on the first
/// frame and restarts the clip when the mount ends.
///
/// # Original
/// - Ghidra: `FUN_807394b0` at `0x807394b0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807394b0_FUN_807394b0.c`
///
/// # Arguments
/// * `actor` - live actor; state latch `+0x460`, motion `+0x1EC`, position
///   `+0xAC`, owner word `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CD90`, the `0x8006CDE0`/`0x8006CD40` pair, then queues sound
/// `0x26F` while `+0x460` is still `0` and sound `0x26D` with the actor's
/// owner word once. Ends by dispatching [`fn_80738780`] when
/// `0x8006FA40` reports the motion finished.
///
/// # Safety
/// `actor` must be live; the sound manager at `0x80429D60` must be ready.
///
/// # Confidence
/// medium - all three calls and the latch are literal; the five-argument
/// `0x80199390` tuple is known only by address, so its extra owner argument is
/// `// observed:` rather than named.
pub unsafe fn fn_807394b0(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    abi_call1!(0x8006_CDE0, actor);
    platform::call1(0x8006_CD40, actor as u32);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut link = crate::platform::GuestLocal::new( [0u32; 2]);
    let manager = platform::read_u32(0x8042_9D60);
    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        platform::write_u32(actor + 0x460, 0);
    } else {
        if platform::read_i32(actor + 0x460) == 0 {
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(0x8019_8C30, manager, 0x26F, sample.as_ptr() as u32, 0);
        }
        let owner = platform::read_u32(actor);
        platform::write_u32(actor + 0x460, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0f32);
        abi_call2!(0x8006_A4B0, link.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(0x8019_9390, manager, 0x26D, owner, link.as_ptr() as u32, 0);
    }

    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
        fn_80738780(actor);
    }
}

/// Releases the mount interface and queues sound `0x26C`.
///
/// # Original
/// - Ghidra: `FUN_807395b0` at `0x807395b0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807395b0_FUN_807395b0.c`
///
/// # Arguments
/// * `actor` - live actor; bitfield `+0x590`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit `2` of `+0x590`, calls `0x800B8250(+0x590, 2)` and
/// `0x800B82D0(+0x590)`, queues sound `0x26C` at the actor position, and
/// calls `0x80065480(actor, 7, -1)`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// medium - every call and mask is literal; the bitfield owner at `+0x590`
/// keeps its `// unknown:` element type.
pub unsafe fn fn_807395b0(actor: usize) {
    platform::write_u32(actor + 0x590, platform::read_u32(actor + 0x590) & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, actor + 0x590, 2);
    abi_call1!(0x800B_82D0, actor + 0x590);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x26C,
        sample.as_ptr() as u32,
        0
    );
    abi_call3!(0x8006_5480, actor, 7, 0xFFFF_FFFF);
}

/// Releases the transform interface and the layout block, then sets mode `1`.
///
/// # Original
/// - Ghidra: `FUN_80739650` at `0x80739650` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80739650_FUN_80739650.c`
///
/// # Arguments
/// * `actor` - live actor; transform block `+0x148`, layout `+0x4AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008C380(+0x148)`, `0x8007F950(+0x4AC)` and
/// `0x80064D10(actor, 1)`.
///
/// # Safety
/// `actor` must be live and both blocks initialised.
///
/// # Confidence
/// high - three literal calls.
pub unsafe fn fn_80739650(actor: usize) {
    abi_call1!(0x8008_C380, actor + 0x148);
    abi_call1!(0x8007_F950, actor + 0x4AC);
    abi_call2!(0x8006_4D10, actor, 1);
}

/// Frame driver for the "mounted" state: flips the direction byte and mirrors
/// the pitch when the motion ends, or restarts the clip when it does not.
///
/// # Original
/// - Ghidra: `FUN_807396f0` at `0x807396f0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807396f0_FUN_807396f0.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x348`, pitch `+0xE8`, ground
///   word `+0xEC`, motion `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the `0x8006CDE0`/`0x8006CD40` pair. While the motion is inactive it
/// toggles `+0x348` and negates `+0xE8` when `0x8006FA40` reports an event; when
/// the motion is active it zeroes `+0xEC` and starts clip `0x80831028`.
///
/// # Safety
/// `actor` must be live and its animator initialised.
///
/// # Confidence
/// high - both branches and the XOR/negate are literal; the twin
/// [`fn_807397e0`] has the same body.
pub unsafe fn fn_807396f0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DBE4))));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1028));
    }
}

/// Second entry point with the same body as [`fn_807396f0`] (the class
/// registers both, so both are reconstructed).
///
/// # Original
/// - Ghidra: `FUN_807397e0` at `0x807397e0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807397e0_FUN_807397e0.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x348`, pitch `+0xE8`, ground
///   word `+0xEC`, motion `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`fn_807396f0`]: toggles `+0x348` and negates `+0xE8` on an
/// event, or zeroes `+0xEC` and starts clip `0x80831028`.
///
/// # Safety
/// `actor` must be live and its animator initialised.
///
/// # Confidence
/// high - the export is byte-for-byte the same sequence as [`fn_807396f0`].
pub unsafe fn fn_807397e0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DBE4))));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1028));
    }
}

/// Starts the 60-frame release: latches the per-frame deltas and clears the
/// vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80739880` at `0x80739880` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80739880_FUN_80739880.c`
///
/// # Arguments
/// * `actor` - live actor; velocity `+0xDC..+0xE4`, fall record
///   `+0x49C..+0x4A8`, bitfield `+0x590`, half y `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Divides the three velocity words by `60.0` into `+0x4A0..+0x4A8`, sets the
/// counter `+0x49C` to `0x3C`, clears bit `2` of `+0x590`, calls
/// `0x800B8250(+0x590, 4)`, sets `+0xE8`/`+0xF0` to `0.0` and `+0xEC` to
/// `0.5 * y / 60.0`, then calls `0x80065480(actor, 7, -1)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three deltas, the `0x3C` counter and the three constants
/// (`0.0166667f` at `0x807CDC4C`, `60.0f` at `0x807CDC50`) are literal.
pub unsafe fn fn_80739880(actor: usize) {
    let step = 1.0f32 / 60.0f32;
    let step_z = platform::read_f32(actor + 0xDC) * step;
    let step_y = platform::read_f32(actor + 0xE0) * step;
    let step_x = platform::read_f32(actor + 0xE4) * step;

    platform::write_u32(actor + 0x49C, 0x3C);
    platform::write_f32(actor + 0x4A0, step_z);
    platform::write_f32(actor + 0x4A4, step_y);
    platform::write_f32(actor + 0x4A8, step_x);
    platform::write_u32(actor + 0x590, platform::read_u32(actor + 0x590) & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, actor + 0x590, 4);

    let fall = 0.5f32 * platform::read_f32(actor + 0x468) / 60.0f32;
    platform::write_f32(actor + 0xE8, 0.0f32);
    platform::write_f32(actor + 0xF0, 0.0f32);
    platform::write_f32(actor + 0xEC, fall);
    abi_call3!(0x8006_5480, actor, 7, 0xFFFF_FFFF);
}

/// Advances the 60-frame release by one step and clears the mode at the end.
///
/// # Original
/// - Ghidra: `FUN_80739950` at `0x80739950` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80739950_FUN_80739950.c`
///
/// # Arguments
/// * `actor` - live actor; velocity `+0xDC..+0xE4`, fall record
///   `+0x49C..+0x4A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the transform block and the layout, decrements `+0x49C`, subtracts
/// the three latched deltas from the velocity, and calls `0x80064D10(actor, 1)`
/// once the counter goes negative.
///
/// # Safety
/// `actor` must be live and both blocks initialised.
///
/// # Confidence
/// high - the subtraction order and the `iVar1 < 0` test are literal.
pub unsafe fn fn_80739950(actor: usize) {
    abi_call1!(0x8008_C380, actor + 0x148);
    abi_call1!(0x8007_F950, actor + 0x4AC);
    platform::call1(0x8006_CD40, actor as u32);

    let remaining = platform::read_i32(actor + 0x49C) - 1;
    let velocity_x = platform::read_f32(actor + 0xDC) - platform::read_f32(actor + 0x4A0);
    let velocity_y = platform::read_f32(actor + 0xE0) - platform::read_f32(actor + 0x4A4);
    let velocity_z = platform::read_f32(actor + 0xE4) - platform::read_f32(actor + 0x4A8);
    platform::write_f32(actor + 0xDC, velocity_x);
    platform::write_f32(actor + 0xE0, velocity_y);
    platform::write_f32(actor + 0xE4, velocity_z);
    platform::write_i32(actor + 0x49C, remaining);
    if remaining < 0 {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Drives the course actor's character heading and its mount/dismount
/// transitions.
///
/// The body resolves the character record from the signed byte at `+0x38D`,
/// composes the actor yaw from the `0x807CDC00` mirror table and the character's
/// own angle, and then runs either the mount branch selected by bit `0` of
/// `+0x12C` or the standing branch that can start the clip `0x80831028` or
/// dispatch the three state descriptors.
///
/// # Original
/// - Ghidra: `FUN_807390d0` at `0x807390D0` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807390d0_FUN_807390d0.c`
///
/// # Arguments
/// * `this` - live actor; yaw `+0x102`, mask `+0x12C`, direction byte `+0x348`,
///   copy source `+0x130`, float `+0x114`, motion `+0x1EC`, state byte `+0x175`,
///   animator `+0x394` and character byte `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the yaw, `+0x348`, `+0x114`, `+0xEC` and `+0x175`, and may start the
/// clip `0x80831028` or dispatch one of the three descriptors `0x80830FE8`,
/// `0x808310A8`, `0x80831068`.
///
/// # Safety
/// `this` must be live, `0x8005F900(+0x38D)` must return a character record, and
/// the `0x80830F50` descriptor block must be built.
///
/// # Confidence
/// medium - every offset, both comparisons, the `{-1, 1}` table, the constants
/// and the four call sites are literal; `0x80738780`, `0x80738D40` and
/// `0x80738DB0` are address-named and the descriptor objects are REL BSS.
pub unsafe fn fn_807390d0(this: usize) {
    // unknown: 0x8005F900 maps the signed character id at `+0x38D` to the
    // character record.
    let character = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8;
    let target = abi_call1!(0x8005_F900, character as i32 as u32) as usize;
    let direction = platform::read_u8(target + 0x348) as usize;
    // observed: 0x807CDC00 is `{-1, 1}`; one table unit is 0x3000 (half turn).
    let mirror = platform::read_i32(crate::platform::rel(0x807C_DC00) + direction * 4);
    // unknown: 0x80129910 returns the character's own `s16` angle.
    let own_angle = abi_call1!(0x8012_9910, target) as u16 as i16;
    let yaw = mirror
        .wrapping_mul(0x3000)
        .wrapping_add(own_angle as i32)
        .wrapping_add(platform::read_u16(target + 0x102) as i16 as i32);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw as u16) as i16);

    let flags = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if flags & 1 != 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        // observed: 0x807CDBF8 is -0.1875f.
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.1875);
        if flags & 2 != 0 {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0FE8));
        } else {
            crate::game::layouts::DActor::at(this as usize).set_facing(platform::read_u8(target + 0x348) ^ 1);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_10A8));
        }
        return;
    }

    // observed: the vector is the character's `+0xC4..+0xCC`; 0x807CDBE4 is 0.0f
    // and the `cntlzw` chain materialises `x < 0.0` into the direction bit.
    let mut sample = crate::platform::GuestLocal::new( [
        platform::read_f32(target + 0xC4),
        platform::read_f32(target + 0xC8),
        platform::read_f32(target + 0xCC),
    ]);
    let below_x = platform::read_f32(target + 0xC4) < 0.0;

    if platform::read_f32(target + 0xC8) > 0.0 {
        // observed: 0x807CDC08 is 3.0f.
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(3.0);
        // unknown: 0x8006EF40 queries the motion object at `+0x1EC`.
        let hit = abi_call2!(0x8006_EF40, this + 0x1EC, 0);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
        if hit != 0 {
            fn_80738780(this);
            return;
        }
        let mut flag = crate::platform::GuestLocal::<u32>::new( 0u32);
        let found = fn_80738d40(this, (flag.as_mut_ptr() as *mut u32) as usize);
        if found != 0 && *flag != 0 {
            fn_80738780(this);
            return;
        }
    }

    // unknown: 0x80056CF0 is the event-flag bit test; 0x46 is the gate.
    if abi_call2!(0x8005_6CF0, target, 0x46) != 0 {
        return;
    }

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    // unknown: 0x8006FA40 is the point-in-motion test at the character position.
    let hit = abi_call2!(0x8006_FA40, this + 0x1EC, sample.as_mut_ptr() as u32);
    if hit != 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing((below_x as u8) ^ 1);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_1068));
        return;
    }
    let mut flag = crate::platform::GuestLocal::<u32>::new( 0u32);
    // unknown: 0x80738DB0 is the airborne variant of 0x80738D40.
    let found = abi_call3!(
        crate::platform::rel(0x8073_8DB0),
        this,
        below_x as u32,
        ((flag.as_mut_ptr() as *mut u32)) as u32
    );
    if found != 0 && *flag != 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing((below_x as u8) ^ 1);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_1068));
    }
}


/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_8073a170` at `0x8073a170` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a170_FUN_8073a170.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Runs `0x8015F800(object, 0)` whenever `object` is non-null (the C's comma
/// operator runs it before the comparison), then `0x802B9280(object)` when
/// `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object with the name/state header that
/// `0x8015F800` expects.
///
/// # Confidence
/// high - the comma operator, both guards and the two calls are literal.
pub unsafe fn fn_8073a170(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073a290` at `0x8073A290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a290_FUN_8073a290.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073a290` at `0x8073A290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a290_FUN_8073a290.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073a290(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073a2c0` at `0x8073A2C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a2c0_FUN_8073a2c0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073a2c0` at `0x8073A2C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073a2c0_FUN_8073a2c0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8073a2c0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
