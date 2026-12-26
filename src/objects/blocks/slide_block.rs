//! `daSlideBlock_c`: 32 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80737f30Again, ActUnk80737f30Character, ActUnk80737f30Flag, ActUnk80737f30Found};
use crate::game::layouts::{FBase};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaSlideBlock};
use crate::game::layouts::{DaSlideBlockObject, DaSlideBlockOccupant};
use crate::game::layouts::{DaSlideBlockNode, DaSlideBlockOut};


/// Per-frame driver: watches for the landing motion and queues sound `0x26F`.
///
/// # Original
/// - Ghidra: `FUN_80738f00` at `0x80738f00` (228 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Wait()`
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
/// `x` into `+0xAC` when `0x8006FA40` reports a hit. Finally sends the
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
pub unsafe fn execute_state_wait_80738f00(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    let manager = platform::read_u32(0x8042_9D60);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        DaSlideBlock::at(actor).set_landing_latch(0);
    } else {
        if DaSlideBlock::at(actor).landing_latch() == 0 {
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(0x8019_8C30, manager, 0x26F, sample.as_ptr() as u32, 0);
        }
        DaSlideBlock::at(actor).set_landing_latch(1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DBE4))));
    }

    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
    }

    let record = crate::platform::GuestLocal::new( [
        platform::read_u32(0x8042_9D08),
        platform::read_u32(0x8042_9D0C),
    ]);
    abi_call3!(0x8006_51C0, actor, 7, record.as_ptr() as u32);
}

/// Snaps the actor to the flat collision shape and sets its collision extents.
///
/// # Original
/// - Ghidra: `FUN_80738ff0` at `0x80738ff0` (132 bytes)
/// - Symbol: `daSlideBlock_c::initializeState_Carry()`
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
/// Rebuilds the flat records with [`rebuild_flat_slide_collision_80738690`], sets state `2`, ORs `0x900000`
/// into the `+0x47C` mask, sets the collision extents to the half extents plus `1.0`,
/// and calls `0x80065480(actor, 7, character)`.
///
/// # Safety
/// `actor` must be live and the motion object initialised.
///
/// # Confidence
/// medium - all constants and stores are literal; Ghidra prints the
/// [`rebuild_flat_slide_collision_80738690`] call without an operand, so the receiver is `// observed:`
/// from the fact that `actor` stays live in a callee-saved register.
pub unsafe fn initialize_state_carry_80738ff0(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8073_8690u32), || rebuild_flat_slide_collision_80738690(actor));

    let half_y = 0.5f32 * DaSlideBlock::at(actor).half_extent_y();
    let half_x = 0.5f32 * DaSlideBlock::at(actor).half_extent_x();

    DaSlideBlock::at(actor).set_unk_578(2);
    DaSlideBlock::at(actor).set_collision_record_b(DaSlideBlock::at(actor).collision_record_b() | 0x90_0000);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(1.0f32 + half_y);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(1.0f32 + half_x);
    abi_call3!(0x8006_5480, actor, 7, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32);
}

/// Rebinds the actor to its owning player and rebuilds its kind-`0x81` collision records.
///
/// # Original
/// - Ghidra: `FUN_80739080` at `0x80739080` (80 bytes)
/// - Symbol: `daSlideBlock_c::finalizeState_Carry()`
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
/// [`rebuild_slide_collision_80738580`].
///
/// # Safety
/// `actor` must be live and the character resolver initialised.
///
/// # Confidence
/// high - the resolver, the mask and the call are literal.
pub unsafe fn finalize_state_carry_80739080(actor: usize) {
    let character = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32);
    abi_call2!(0x8012_E510, character, actor);
    crate::game::layouts::DActor::at(actor as usize).set_unk_12c(crate::game::layouts::DActor::at(actor as usize).unk_12c() & 0xFFFF_FFFC);
    crate::platform::in_frame(crate::platform::rel(0x8073_8580u32), || rebuild_slide_collision_80738580(actor));
}

/// Resets the actor to its "mounted" pose and forces the four masks.
///
/// # Original
/// - Ghidra: `FUN_80739300` at `0x80739300` (348 bytes)
/// - Symbol: `daSlideBlock_c::initializeState_Throw()`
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
/// medium - every store and table index is literal; the `fcmpo` clamp at
/// `0x80739360..0x8073937C` only rewrites the dead `f3` copy (`fmr f3,f4` /
/// `fmr f4,f3`), so `+0xE8` keeps `pitch + 0.75 * character[+0xE8]`, and the
/// pitch/yaw roles are `// inferred:` from the angle stores.
pub unsafe fn initialize_state_throw_80739300(actor: usize) {
    let character = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32) as usize;
    let direction = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let index = direction * 4;

    let mut pitch = platform::read_f32(crate::platform::rel(0x807C_DC10) + index);
    let lift = 0.75f32 * DBaseActor::at(character).speed().x();
    let yaw = platform::read_f32(crate::platform::rel(0x807C_DC18) + index);

    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(0.0625f32);
    pitch += lift;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(yaw);

    let half_y = 0.5f32 * DaSlideBlock::at(actor).half_extent_y();
    let half_x = 0.5f32 * DaSlideBlock::at(actor).half_extent_x();
    let sway = 2.0f32 * platform::read_f32(crate::platform::rel(0x807C_DBD0) + index);
    let span = 2.0f32 + half_y;

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(pitch);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(-1.0f32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(0.0f32);
    DaSlideBlock::at(actor).set_landing_latch(0);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(sway);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(span);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(half_x);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(half_y);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() | 0xB0);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 0x200);
    abi_call1!(0x8006_5CB0, actor);
    DaSlideBlock::at(actor).set_unk_57c(DaSlideBlock::at(actor).unk_57c() | 0x1000);
    DaSlideBlock::at(actor).set_collision_record_b(DaSlideBlock::at(actor).collision_record_b() | 0x9C_0000);
    DaSlideBlock::at(actor).set_collision_record_a(DaSlideBlock::at(actor).collision_record_a() | 0xC_0000);
    DaSlideBlock::at(actor).set_collision_record_c(DaSlideBlock::at(actor).collision_record_c() | 0x9C_0000);
}

/// Frame driver for the "driven" state: queues sound `0x26D` on every frame the
/// `0x8007_2BC0` gate is set and restarts the clip when the mount ends.
///
/// # Original
/// - Ghidra: `FUN_807394b0` at `0x807394b0` (252 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Throw()`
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
/// owner word every frame the gate is set. Ends by dispatching [`call_member_394_slot_18_80738780`] when
/// `0x8006FA40` reports the motion finished.
///
/// # Safety
/// `actor` must be live; the sound manager at `0x80429D60` must be ready.
///
/// # Confidence
/// medium - all three calls and the latch are literal; the five-argument
/// `0x80199390` tuple is known only by address, so its extra owner argument is
/// `// observed:` rather than named.
pub unsafe fn execute_state_throw_807394b0(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    abi_call1!(0x8006_CDE0, actor);
    platform::call1(0x8006_CD40, actor as u32);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut link = crate::platform::GuestLocal::new( [0u32; 2]);
    let manager = platform::read_u32(0x8042_9D60);
    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        DaSlideBlock::at(actor).set_landing_latch(0);
    } else {
        if DaSlideBlock::at(actor).landing_latch() == 0 {
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(0x8019_8C30, manager, 0x26F, sample.as_ptr() as u32, 0);
        }
        let owner = FBase::at(actor).id();
        DaSlideBlock::at(actor).set_landing_latch(1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0f32);
        abi_call2!(0x8006_A4B0, link.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call5!(0x8019_9390, manager, 0x26D, owner, link.as_ptr() as u32, 0);
    }

    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
        call_member_394_slot_18_80738780(actor);
    }
}

/// Releases the mount interface and queues sound `0x26C`.
///
/// # Original
/// - Ghidra: `FUN_807395b0` at `0x807395b0` (132 bytes)
/// - Symbol: `daSlideBlock_c::initializeState_Break()`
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
pub unsafe fn initialize_state_break(actor: usize) {
    DaSlideBlock::at(actor).set_interface_bits(DaSlideBlock::at(actor).interface_bits() & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, actor + DaSlideBlock::OFFSET_INTERFACE_BITS, 2);
    abi_call1!(0x800B_82D0, actor + DaSlideBlock::OFFSET_INTERFACE_BITS);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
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
/// - Symbol: `daSlideBlock_c::executeState_Break()`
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
pub unsafe fn execute_state_break(actor: usize) {
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    abi_call1!(0x8007_F950, actor + 0x4AC);
    abi_call2!(0x8006_4D10, actor, 1);
}

/// Frame driver for the "mounted" state: flips the direction byte and mirrors
/// the pitch when the motion ends, or restarts the clip when it does not.
///
/// # Original
/// - Ghidra: `FUN_807396f0` at `0x807396f0` (156 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Drop()`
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
/// [`execute_state_drop2_807397e0`] has the same body.
pub unsafe fn execute_state_drop_807396f0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_DBE4))));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1028));
    }
}

/// Second entry point with the same body as [`execute_state_drop_807396f0`] (the class
/// registers both, so both are reconstructed).
///
/// # Original
/// - Ghidra: `FUN_807397e0` at `0x807397e0` (156 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Drop2()`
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
/// Identical to [`execute_state_drop_807396f0`]: toggles `+0x348` and negates `+0xE8` on an
/// event, or zeroes `+0xEC` and starts clip `0x80831028`.
///
/// # Safety
/// `actor` must be live and its animator initialised.
///
/// # Confidence
/// high - the export is byte-for-byte the same sequence as [`execute_state_drop_807396f0`].
pub unsafe fn execute_state_drop2_807397e0(actor: usize) {
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8006_CD40, actor as u32);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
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
/// - Symbol: `daSlideBlock_c::initializeState_Melt()`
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
pub unsafe fn initialize_state_melt(actor: usize) {
    let step = 1.0f32 / 60.0f32;
    let step_z = DBaseActor::at(actor).scale().x() * step;
    let step_y = DBaseActor::at(actor).scale().y() * step;
    let step_x = DBaseActor::at(actor).scale().z() * step;

    DaSlideBlock::at(actor).set_release_frames(0x3C);
    DaSlideBlock::at(actor).set_release_step_x(step_z);
    DaSlideBlock::at(actor).set_release_step_y(step_y);
    DaSlideBlock::at(actor).set_release_step_z(step_x);
    DaSlideBlock::at(actor).set_interface_bits(DaSlideBlock::at(actor).interface_bits() & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, actor + DaSlideBlock::OFFSET_INTERFACE_BITS, 4);

    let fall = 0.5f32 * DaSlideBlock::at(actor).half_extent_y() / 60.0f32;
    DBaseActor::at(actor).speed().set_x(0.0f32);
    DBaseActor::at(actor).speed().set_z(0.0f32);
    DBaseActor::at(actor).speed().set_y(fall);
    abi_call3!(0x8006_5480, actor, 7, 0xFFFF_FFFF);
}

/// Advances the 60-frame release by one step and clears the mode at the end.
///
/// # Original
/// - Ghidra: `FUN_80739950` at `0x80739950` (140 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Melt()`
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
pub unsafe fn execute_state_melt(actor: usize) {
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    abi_call1!(0x8007_F950, actor + 0x4AC);
    platform::call1(0x8006_CD40, actor as u32);

    let remaining = DaSlideBlock::at(actor).release_frames() - 1;
    let velocity_x = DBaseActor::at(actor).scale().x() - DaSlideBlock::at(actor).release_step_x();
    let velocity_y = DBaseActor::at(actor).scale().y() - DaSlideBlock::at(actor).release_step_y();
    let velocity_z = DBaseActor::at(actor).scale().z() - DaSlideBlock::at(actor).release_step_z();
    DBaseActor::at(actor).scale().set_x(velocity_x);
    DBaseActor::at(actor).scale().set_y(velocity_y);
    DBaseActor::at(actor).scale().set_z(velocity_z);
    DaSlideBlock::at(actor).set_release_frames(remaining);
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
/// `+0x12C` or the standing branch, which dispatches one of the
/// three state descriptors.
///
/// # Original
/// - Ghidra: `FUN_807390d0` at `0x807390D0` (548 bytes)
/// - Symbol: `daSlideBlock_c::executeState_Carry()`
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
/// Writes the yaw, `+0x348`, `+0x114`, `+0xEC` and `+0x175`, and dispatches one of
/// the descriptors `0x80830FE8`, `0x808310A8` or `0x80831068`.
///
/// # Safety
/// `this` must be live, `0x8005F900(+0x38D)` must return a character record, and
/// the `0x80830F50` descriptor block must be built.
///
/// # Confidence
/// medium - every offset, both comparisons, the `{-1, 1}` table, the constants
/// and the four call sites are literal; `0x80738780`, `0x80738D40` and
/// `0x80738DB0` are address-named and the descriptor objects are REL BSS.
pub unsafe fn execute_state_carry_807390d0(this: usize) {
    // unknown: 0x8005F900 maps the signed character id at `+0x38D` to the
    // character record.
    let character = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8;
    let target = abi_call1!(0x8005_F900, character as i32 as u32) as usize;
    let direction = DActor::at(target).facing() as usize;
    // observed: 0x807CDC00 is `{-1, 1}`; one table unit is 0x3000 (half turn).
    let mirror = crate::game::layouts::Rel807CDC00Record::at(crate::platform::rel(0x807C_DC00)).entry(direction);
    // unknown: 0x80129910 returns the character's own `s16` angle.
    let own_angle = abi_call1!(0x8012_9910, target) as u16 as i16;
    let yaw = mirror
        .wrapping_mul(0x3000)
        .wrapping_add(own_angle as i32)
        .wrapping_add(DBaseActor::at(target).angle().y() as i32);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw as u16) as i16);

    let flags = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if flags & 1 != 0 {
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        // observed: 0x807CDBF8 is -0.1875f.
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.1875);
        if flags & 2 != 0 {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0FE8));
        } else {
            crate::game::layouts::DActor::at(this as usize).set_facing(DActor::at(target).facing() ^ 1);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_10A8));
        }
        return;
    }

    // observed: the vector is the character's `+0xC4..+0xCC`; 0x807CDBE4 is 0.0f
    // and the `cntlzw` chain materialises `x < 0.0` into the direction bit.
    let mut sample = crate::platform::GuestLocal::new( [
        DBaseActor::at(target).pos_change().x(),
        DBaseActor::at(target).pos_change().y(),
        DBaseActor::at(target).pos_change().z(),
    ]);
    let below_x = DBaseActor::at(target).pos_change().x() < 0.0;

    if DBaseActor::at(target).pos_change().y() > 0.0 {
        // observed: 0x807CDC08 is 3.0f.
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(3.0);
        // unknown: 0x8006EF40 queries the motion object at `+0x1EC`.
        let hit = abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
        if hit != 0 {
            call_member_394_slot_18_80738780(this);
            return;
        }
        let mut flag = crate::platform::GuestLocal::<u32>::new( 0u32);
        let found = scan_slide_occupants_80738d40(this, (flag.as_mut_ptr() as *mut u32) as usize);
        if found != 0 && *flag != 0 {
            call_member_394_slot_18_80738780(this);
            return;
        }
    }

    // unknown: 0x80056CF0 is the event-flag bit test; 0x46 is the gate.
    if abi_call2!(0x8005_6CF0, target, 0x46) != 0 {
        return;
    }

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    // unknown: 0x8006FA40 is the point-in-motion test at the character position.
    let hit = abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, sample.as_mut_ptr() as u32);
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
pub unsafe fn delete_slide_state_8073a170(object: usize, free: i32) -> usize {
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
pub unsafe fn call_interface_slot_18_8073a290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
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
pub unsafe fn call_interface_slot_24_8073a2c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/ice.brres`, its `ice_A1` pane and clip.
///
/// # Original
/// `FUN_80737F30`, `0x80737F30`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/80737f30_FUN_80737f30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - ice object; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clip word `+0x430`, clip object `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `ice_A1` at priority `0x24`, creates the `ice_A1` clip, starts it,
/// applies the time at `0x807CDBE4`, then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES name, pane name and both animation calls are explicit.
pub unsafe fn load_ice_model_80737f30(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_DF7Cu32),
        crate::platform::rel(0x8080_DF6Cu32)
    );
    DaSlideBlock::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaSlideBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_DF80u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x24,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A270, actor + DaSlideBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_DF80u32));
    DaSlideBlock::at(actor).set_clip_handle(clip);
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x434,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [DaSlideBlock::at(actor).clip_handle()]);
    abi_call5!(
        0x8016_7800,
        actor + 0x434,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_DBE4)),
        (actor + 0x3F0) as u32,
        (actor + 0x434) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

// ---------------------------------------------------------------------------
// Wave 101: the `0x8073` course actor at `0x80738050..0x80739950` plus four
// standalone helpers at `0x8073A170..0x8073AB90`. The actor keeps its class
// vtable at `+0x60`, an NW4R animator at `+0x394` (slot `+0x18` starts a clip,
// its `+0x28` state object answers "is clip playing?" through slot `+0x14`), a
// clip interface at `+0x434`, a model holder at `+0x3F0`, a motion object at
// `+0x1EC`, three 16-byte collision records at `+0x46C`, `+0x47C` and `+0x48C`,
// and a bitfield pair at `+0x4AC`/`+0x590`. `+0x38C` holds a state byte, `+0x38D`
// the character id used to resolve the owning player through `0x8005F900`.
// ---------------------------------------------------------------------------

/// Runs the actor's teardown: releases both sub-interfaces and its bitfields.
///
/// # Original
/// - Ghidra: `FUN_80738050` at `0x80738050` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738050_FUN_80738050.c`
///
/// # Arguments
/// * `actor` - live actor; animator `+0x394`, clip interface `+0x434`,
///   layout block `+0x4AC`, bitfield `+0x590`.
///
/// # Returns
/// `1`, the value the C returns literally.
///
/// # Side effects
/// Dispatches animator slot `+0x10` and clip slot `+0x14`, releases the two
/// blocks through `0x8007FDA0` and `0x800B8110`, then calls `0x80064F50` with
/// mode `0`.
///
/// # Safety
/// `actor` must be live and both sub-interfaces initialised.
///
/// # Confidence
/// high - the two virtual slots and the three calls are literal.
pub unsafe fn update_slide_block_80738050(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    vmethod0(actor + 0x434, 0x14);
    abi_call1!(0x8007_FDA0, actor + 0x4AC);
    abi_call1!(0x800B_8110, actor + DaSlideBlock::OFFSET_INTERFACE_BITS);
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Shuts the model holder down through its own virtual slot.
///
/// # Original
/// - Ghidra: `FUN_807380c0` at `0x807380c0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807380c0_FUN_807380c0.c`
///
/// # Arguments
/// * `actor` - live actor; model holder at `+0x3F0`.
///
/// # Returns
/// `1`, the value the C returns literally.
///
/// # Side effects
/// Calls virtual `+0x14` of the holder at `+0x3F0`.
///
/// # Safety
/// `actor + 0x3F0` must hold a live model holder with a valid vtable.
///
/// # Confidence
/// medium - the slot is literal but Ghidra prints the call with no operands;
/// the receiver is `// inferred:` from the PPC `r3` convention.
pub unsafe fn call_member_3f0_slot_14_807380c0(actor: usize) -> u32 {
    vmethod0(actor + 0x3F0, 0x14);
    1
}

/// Attaches a player object to the actor and starts its default animation.
///
/// # Original
/// - Ghidra: `FUN_807383f0` at `0x807383f0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807383f0_FUN_807383f0.c`
///
/// # Arguments
/// * `actor` - live actor; character byte `+0x38D`, owner word `+0x4E4`.
/// * `player` - player object whose class vtable sits at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the first byte returned by player slot `+0x6C` into `+0x38D`, stores
/// `player` at `+0x4E4`, and starts the clip named `0x80830FA8`.
///
/// # Safety
/// Both objects must be live and the player's vtable valid.
///
/// # Confidence
/// medium - the byte copy and the two stores are literal; the `+0x6C` slot is
/// `// inferred:` to return a character-id pointer because its byte is stored
/// and later fed to `0x8005F900`.
pub unsafe fn attach_slide_player_807383f0(actor: usize, player: usize) {
    let character = actor_method0(player, 0x6C) as usize;
    DActor::at(actor).set_owner_player((ActUnk80737f30Character::at(character).unk_0()) as i8);
    DaSlideBlock::at(actor).set_player_object(player as u32);
    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0FA8));
}

/// Rebuilds the three collision records from the actor's half extents.
///
/// The records are `+0x46C` (kind `0x81`, x extents plus a zero), `+0x47C`
/// (kind `0x81`, the same extents plus `1.0 + y`) and `+0x48C` (kind `0x81`,
/// `4.0`, the y extent and `1.0 + half x`). Every linear value is scaled by
/// `4096.0`, the 12-bit fixed-point unit the collision owner expects.
///
/// # Original
/// - Ghidra: `FUN_80738580` at `0x80738580` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738580_FUN_80738580.c`
///
/// # Arguments
/// * `actor` - live actor; half extents `+0x464`/`+0x468`, records
///   `+0x46C..+0x498`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the twelve record words and hands the three records to `0x8006D090`
/// together with the motion object at `+0x1EC`.
///
/// # Safety
/// `actor` must be live and its motion object initialised.
///
/// # Confidence
/// high - all nine stores and the four constants (`4096.0f` at `0x807CDBF0`,
/// `4.0f` at `0x807CDBF4`, `1.0f` at `0x807CDBA8`, `0.5f` at `0x807CDBE0`) are
/// literal.
pub unsafe fn rebuild_slide_collision_80738580(actor: usize) {
    let half_x = 0.5f32 * DaSlideBlock::at(actor).half_extent_x();
    let tall_y = 1.0f32 + DaSlideBlock::at(actor).half_extent_y();
    let raw_y = DaSlideBlock::at(actor).half_extent_y();

    DaSlideBlock::at(actor).set_unk_478(0);
    DaSlideBlock::at(actor).set_unk_490(0x4000);
    DaSlideBlock::at(actor).set_collision_record_a(0x81);
    DaSlideBlock::at(actor).set_collision_record_b(0x81);

    let span = crate::rel_fill::fctiwz(4096.0f32 * (half_x - 4.0f32)) as i32;
    DaSlideBlock::at(actor).set_collision_record_c(0x81);
    DaSlideBlock::at(actor).set_unk_470(span.wrapping_neg());
    DaSlideBlock::at(actor).set_unk_474(span);
    DaSlideBlock::at(actor).set_unk_480(span.wrapping_neg());
    DaSlideBlock::at(actor).set_unk_484(span);
    DaSlideBlock::at(actor).set_unk_488(crate::rel_fill::fctiwz(4096.0f32 * tall_y) as i32);
    DaSlideBlock::at(actor).set_unk_494(crate::rel_fill::fctiwz(4096.0f32 * (raw_y - 4.0f32)) as i32);
    DaSlideBlock::at(actor).set_unk_498(crate::rel_fill::fctiwz(4096.0f32 * (1.0f32 + half_x)) as i32);
    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_A,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_B,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_C
    );
}

/// Rebuilds the three collision records with the flat `1` kind.
///
/// This is [`rebuild_slide_collision_80738580`] for the state that only needs the y extent: each
/// record's kind word becomes `1`, the x extents collapse onto the centred
/// span, and only the y extent words `+0x488` and `+0x494` are written.
///
/// # Original
/// - Ghidra: `FUN_80738690` at `0x80738690` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738690_FUN_80738690.c`
///
/// # Arguments
/// * `actor` - live actor; half extents `+0x464`/`+0x468`, records
///   `+0x46C..+0x498`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the twelve record words and passes the records to `0x8006D090`.
///
/// # Safety
/// `actor` must be live and its motion object initialised.
///
/// # Confidence
/// high - every store is literal; only the record layout stays `// unknown:`.
pub unsafe fn rebuild_flat_slide_collision_80738690(actor: usize) {
    let tall_y = DaSlideBlock::at(actor).half_extent_y();
    let half_x = 0.5f32 * DaSlideBlock::at(actor).half_extent_x();

    DaSlideBlock::at(actor).set_collision_record_a(1);
    DaSlideBlock::at(actor).set_collision_record_b(1);
    DaSlideBlock::at(actor).set_collision_record_c(1);
    DaSlideBlock::at(actor).set_unk_478(0);

    let extent_y = crate::rel_fill::fctiwz(4096.0f32 * tall_y) as i32;
    DaSlideBlock::at(actor).set_unk_490(0);
    let span = crate::rel_fill::fctiwz(4096.0f32 * (half_x - 4.0f32)) as i32;
    DaSlideBlock::at(actor).set_unk_470(span.wrapping_neg());
    DaSlideBlock::at(actor).set_unk_474(span);
    DaSlideBlock::at(actor).set_unk_480(span.wrapping_neg());
    DaSlideBlock::at(actor).set_unk_484(span);
    DaSlideBlock::at(actor).set_unk_488(extent_y);
    DaSlideBlock::at(actor).set_unk_494(extent_y);
    DaSlideBlock::at(actor).set_unk_498(span);
    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_A,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_B,
        actor + DaSlideBlock::OFFSET_COLLISION_RECORD_C
    );
}

/// Switches the actor's animator to the clip named `0x80831028`.
///
/// # Original
/// - Ghidra: `FUN_80738780` at `0x80738780` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738780_FUN_80738780.c`
///
/// # Arguments
/// * `actor` - live actor with an animator at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches animator slot `+0x18` with the name object at `0x80831028`.
///
/// # Safety
/// `actor` must be live and its animator initialised.
///
/// # Confidence
/// high - the slot and the name address are literal; Ghidra notes that the
/// tail of the function was an unrecovered jump table, which the single call
/// explains.
pub unsafe fn call_member_394_slot_18_80738780(actor: usize) {
    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1028));
}

/// Runs the actor's touch test against one player object.
///
/// The test only fires while the actor is below the ground plane (`+0xEC`
/// negative) and the player's state byte is `1` or `2`. It then reports the
/// touch through player virtual `+0x3F4` with event id `0x11`, after playing
/// the character-specific contact effect for the first four characters.
///
/// # Original
/// - Ghidra: `FUN_807387a0` at `0x807387a0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807387a0_FUN_807387a0.c`
///
/// # Arguments
/// * `actor` - live actor; ground word `+0xEC`.
/// * `player` - player object; state byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// `1` when the touch was reported, `0` otherwise.
///
/// # Side effects
/// May call `0x800D8B00` (six arguments: manager `0x8042A008`, character id,
/// `6`, `2`, `0`, `0`) and always dispatches the player's `+0x3F4` virtual.
///
/// # Safety
/// Both objects must be live; the player's vtable must have slot `+0x3F4`.
///
/// # Confidence
/// medium - the guards, the effect arguments and the event id are literal; the
/// meaning of the `0x800D8B00` argument tuple is `// inferred:` and the
/// character-id slot is inferred as in [`attach_slide_player_807383f0`].
pub unsafe fn report_slide_touch_807387a0(actor: usize, player: usize) -> u32 {
    let state = DActor::at(player).kind();
    if DBaseActor::at(actor).speed().y() < 0.0 && (state == 1 || state == 2) {
        let character = actor_method0(player, 0x6C) as usize;
        let manager = platform::read_u32(0x8042_A008);
        if ActUnk80737f30Character::at(character).unk_0() < 4 {
            let again = actor_method0(player, 0x6C) as usize;
            abi_call6!(
                0x800D_8B00,
                manager,
                // observed 0x80738840 `extsb r4,r0`: the second argument is the
                // sign-extended byte (the `cmpli` guard at 0x80738800/04 keeps only 0..3).
                ActUnk80737f30Again::at(again).unk_0() as i8 as i32 as u32,
                6,
                2,
                0,
                0
            );
        }
        let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
        let report = platform::read_u32(vtable + 0x3F4) as usize;
        abi_call3!(report, player as u32, actor as u32, 0x11);
        1
    } else {
        0
    }
}

/// Virtual that never reports a touch.
///
/// # Original
/// - Ghidra: `FUN_80738890` at `0x80738890` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738890_FUN_80738890.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Nothing to uphold; the body is a constant return.
///
/// # Confidence
/// high - the body is literally `return 0`.
pub unsafe fn return_0_80738890() -> u32 {
    0
}

/// Runs the animator-driven touch test with event id `3`.
///
/// # Original
/// - Ghidra: `FUN_807388a0` at `0x807388a0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807388a0_FUN_807388a0.c`
///
/// # Arguments
/// * `actor` - live actor with an animator at `+0x394`.
/// * `player` - player object; state byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// `1` when the touch was reported, `0` otherwise.
///
/// # Side effects
/// Queries the animator state object for the clip named `0x80830FE8`; when it
/// answers non-zero and the player state is `1` or `2`, reports event `3`
/// through player virtual `+0x3F4`.
///
/// # Safety
/// Both objects must be live and every vtable valid.
///
/// # Confidence
/// medium - the slots, the name and the event id are literal; the state
/// object's `+0x14` query is `// inferred:` to be an "is playing" test because
/// its zero/non-zero result gates the event.
pub unsafe fn notify_slide_touch_807388a0(actor: usize, player: usize) -> u32 {
    let state = vmethod0(actor + 0x394, 0x28) as usize;
    let playing = vmethod1(state, 0x14, crate::platform::rel(0x8083_0FE8));
    let player_state = DActor::at(player).kind();
    if playing != 0 && (player_state == 1 || player_state == 2) {
        let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
        let report = platform::read_u32(vtable + 0x3F4) as usize;
        abi_call3!(report, player as u32, actor as u32, 3);
        1
    } else {
        0
    }
}

/// Touch handler for the "both clips idle" callback slot.
///
/// # Original
/// - Ghidra: `FUN_80738950` at `0x80738950` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738950_FUN_80738950.c`
///
/// # Arguments
/// * `actor` - live actor; animator `+0x394`, flag word `+0x584`.
/// * `player` - player object handed to [`report_slide_touch_807387a0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When neither clip `0x80831028` nor `0x808310E8` is playing and either the
/// `0xE` flag bits are set or [`report_slide_touch_807387a0`] reports a touch, restarts the
/// clip through [`call_member_394_slot_18_80738780`].
///
/// # Safety
/// Both objects must be live and every vtable valid.
///
/// # Confidence
/// high - the two queries, the `0xE` mask and the three-way guard are literal.
pub unsafe fn change_slide_state_on_touch_80738950(actor: usize, player: usize) {
    let mut blocked = true;
    let state = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(state, 0x14, crate::platform::rel(0x8083_1028)) == 0 {
        let state = vmethod0(actor + 0x394, 0x28) as usize;
        if vmethod1(state, 0x14, crate::platform::rel(0x8083_10E8)) == 0 {
            blocked = false;
        }
    }
    if !blocked
        && ((DaSlideBlock::at(actor).restart_flags() & 0xE) != 0 || crate::platform::in_frame(crate::platform::rel(0x8073_87A0u32), || report_slide_touch_807387a0(actor, player)) != 0)
    {
        call_member_394_slot_18_80738780(actor);
    }
}

/// Touch handler for the "idle" callback slot; identical to [`change_slide_state_on_touch_80738950`]
/// except that its ad-hoc test is the always-zero [`return_0_80738890`].
///
/// # Original
/// - Ghidra: `FUN_80738a40` at `0x80738a40` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738a40_FUN_80738a40.c`
///
/// # Arguments
/// * `actor` - live actor; animator `+0x394`, flag word `+0x584`.
/// * `_player` - second callback argument; the C passes it on but the callee
///   takes no parameters, so it is unused here.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Restarts the clip through [`call_member_394_slot_18_80738780`] when both clips are idle and the
/// `0xE` flag bits are set (the second disjunct is always false).
///
/// # Safety
/// `actor` must be live and its animator initialised.
///
/// # Confidence
/// high - the body is the same shape as [`change_slide_state_on_touch_80738950`] with a constant-false
/// second disjunct, which matches the `return 0` of [`return_0_80738890`].
pub unsafe fn change_slide_state_on_flags_80738a40(actor: usize, _player: usize) {
    let mut blocked = true;
    let state = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(state, 0x14, crate::platform::rel(0x8083_1028)) == 0 {
        let state = vmethod0(actor + 0x394, 0x28) as usize;
        if vmethod1(state, 0x14, crate::platform::rel(0x8083_10E8)) == 0 {
            blocked = false;
        }
    }
    if !blocked
        && ((DaSlideBlock::at(actor).restart_flags() & 0xE) != 0 || return_0_80738890() != 0)
    {
        call_member_394_slot_18_80738780(actor);
    }
}

/// Touch handler for the "animator" callback slot; identical to
/// [`change_slide_state_on_touch_80738950`] except that its ad-hoc test is [`notify_slide_touch_807388a0`].
///
/// # Original
/// - Ghidra: `FUN_80738b30` at `0x80738b30` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738b30_FUN_80738b30.c`
///
/// # Arguments
/// * `actor` - live actor; animator `+0x394`, flag word `+0x584`.
/// * `player` - player object handed to [`notify_slide_touch_807388a0`].
/// * `_arg` - third callback argument; the callee [`notify_slide_touch_807388a0`] takes two
///   parameters, so this one is unused.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Restarts the clip through [`call_member_394_slot_18_80738780`] when both clips are idle and
/// either the `0xE` flag bits are set or [`notify_slide_touch_807388a0`] reports a touch.
///
/// # Safety
/// Both objects must be live and every vtable valid.
///
/// # Confidence
/// high - the body is [`change_slide_state_on_touch_80738950`] with the three-argument dispatch swapped
/// for the two-argument [`notify_slide_touch_807388a0`].
pub unsafe fn change_slide_state_on_animator_touch_80738b30(actor: usize, player: usize, _arg: u32) {
    let mut blocked = true;
    let state = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(state, 0x14, crate::platform::rel(0x8083_1028)) == 0 {
        let state = vmethod0(actor + 0x394, 0x28) as usize;
        if vmethod1(state, 0x14, crate::platform::rel(0x8083_10E8)) == 0 {
            blocked = false;
        }
    }
    if !blocked
        && ((DaSlideBlock::at(actor).restart_flags() & 0xE) != 0 || crate::platform::in_frame(crate::platform::rel(0x8073_88A0u32), || notify_slide_touch_807388a0(actor, player)) != 0)
    {
        call_member_394_slot_18_80738780(actor);
    }
}

/// Scans the actor's child list for an occupant in state `1` or `2`.
///
/// # Original
/// - Ghidra: `FUN_80738d40` at `0x80738d40` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738d40_FUN_80738d40.c`
///
/// # Arguments
/// * `actor` - live actor; child-list head at `+0x4B8`.
/// * `flag` - optional `u32` out-parameter, or `0`.
///
/// # Returns
/// `1` when at least one occupant is in state `1` or `2`, `0` otherwise.
///
/// # Side effects
/// Clears `*flag` first and sets it to `1` for every match whose `+0x10D4`
/// word carries bit `2`.
///
/// # Safety
/// If non-zero, `flag` must be a writable word; every list node must be live.
///
/// # Confidence
/// medium - the walk and the mask are literal; the `+0x6C` link is
/// `// inferred:` to be the list successor from the loop shape.
pub unsafe fn scan_slide_occupants_80738d40(actor: usize, flag: usize) -> u32 {
    if flag != 0 {
        ActUnk80737f30Flag::at(flag).set_unk_0(0);
    }
    let mut found = 0u32;
    let mut node = DaSlideBlock::at(actor).occupant_list_head() as usize;
    while node != 0 {
        let occupant = DaSlideBlockNode::at(node).unk_4() as usize;
        if occupant != 0 {
            let state = DaSlideBlockOccupant::at(occupant).unk_38c();
            if state == 1 || state == 2 {
                if flag != 0 && (DaSlideBlockOccupant::at(occupant).unk_10d4() & 2) != 0 {
                    ActUnk80737f30Flag::at(flag).set_unk_0(1);
                }
                found = 1;
            }
        }
        node = DaSlideBlockNode::at(node).unk_6c() as usize;
    }
    found
}

/// Initialises the `daTorchiLight_c` collision box and its story callback.
///
/// Halves the two half extents (`+0x464` x, `+0x468` y) into the four-word box
/// at `+0x164`, rebuilds the three collision records with [`rebuild_slide_collision_80738580`], and
/// installs the touching callback triple on the `+0x4AC` record together with
/// its `0x964` word. The framing is the same actor [`attach_slide_player_807383f0`] and
/// [`rebuild_slide_collision_80738580`] serve.
///
/// # Original
/// - Ghidra: `FUN_807382f0` at `0x807382F0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807382f0_FUN_807382f0.c`
///
/// # Arguments
/// * `this` - live actor; half extents `+0x464`/`+0x468`, box `+0x164..+0x170`,
///   record `+0x4AC`, touch table `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the box words, the byte `+0x38F -> +0x58A` and the word `0x964` at
/// `+0x57C`, and calls `0x8008C3E0`, `0x8008C330`, [`rebuild_slide_collision_80738580`],
/// `0x8007FA40` and `0x8007F900`.
///
/// # Safety
/// `this` and its `+0x148` touch table must be live.
///
/// # Confidence
/// high - the Ghidra `unaff_GQR0`/`ldexpf` guards are the GQR0 compiler noise
/// named in the brief (there is no `psq_l`/`psq_st` in the raw words); every
/// load, store and call target is literal, and `0x807CDBE0` is `0.5`,
/// `0x807CDBE4` and `0x807CDBAC` are `0.0`, and `0x807CDBA8` is `1.0`.
pub unsafe fn init_slide_collision_807382f0(this: usize) {
    let half_x = 0.5f32 * DaSlideBlock::at(this).half_extent_x();
    let half_y = 0.5f32 * DaSlideBlock::at(this).half_extent_y();

    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807C_DBACu32));
    DaSlideBlock::at(this).set_unk_164(0.0); // 0x807CDBE4
    DaSlideBlock::at(this).set_unk_168(half_y);
    DaSlideBlock::at(this).set_unk_16c(half_x);
    DaSlideBlock::at(this).set_unk_170(1.0 + half_y); // 0x807CDBA8
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);

    crate::platform::in_frame(crate::platform::rel(0x8073_8580u32), || rebuild_slide_collision_80738580(this));

    call_f32x4_u32x8(
        0x8007_FA40,
        -half_x,
        DaSlideBlock::at(this).half_extent_y(),
        half_x,
        0.0, // 0x807CDBE4
        (this + 0x4AC) as u32,
        this as u32,
        // `lis 0x8074` + negative `addi`s: 0x8073_xxxx.
        crate::platform::rel(0x8073_8A40),
        crate::platform::rel(0x8073_8950),
        crate::platform::rel(0x8073_8B30),
        1,
        0,
        0,
    );

    DaSlideBlock::at(this).set_layer_copy(DActor::at(this).layer());
    DaSlideBlock::at(this).set_unk_57c(0x964);
    abi_call1!(0x8007_F900, this + 0x4AC);
}

/// Reports whether any live child sits on the requested side of the actor.
///
/// Walks the `+0x4C0` child list through `0x80075230(node, this + 0x4AC)`. For
/// each child whose `+0x4` object is non-zero and whose kind byte `+0x38C` is
/// `1` or `2`, the x position `+0xAC` is compared with the actor's own `+0xAC`.
/// `side == 0` wants `this.x <= child.x`, any other value wants
/// `child.x <= this.x`; on a hit the state word `+0x10D4` bit `0x40` (side `0`)
/// or `0x20` (other side) latches `*found = 1`.
///
/// # Original
/// - Ghidra: `FUN_80738db0` at `0x80738DB0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738db0_FUN_80738db0.c`
///
/// # Arguments
/// * `this` - live actor; child list head `+0x4C0`, list owner `+0x4AC`.
/// * `side` - `0` for the "child is to the right" test, non-zero for the
///   mirrored test.
/// * `found` - optional out word; cleared on entry and set to `1` on a hit.
///
/// # Returns
/// `1` if at least one child qualified, otherwise `0`.
///
/// # Side effects
/// Clears and possibly sets `*found`.
///
/// # Safety
/// `this` must be live; `found` must be null or writable.
///
/// # Confidence
/// high - the frame helpers `0x802DCD74`/`0x802DCDC0` are the `_savegpr`/
/// `_restgpr` pair named in the brief (they preserve `r3 = r30`), and the two
/// `fcmpo`/`cror` pairs are the `<=` windows Ghidra folds.
pub unsafe fn check_slide_child_side_80738db0(this: usize, side: u32, found: *mut u32) -> u32 {
    if !found.is_null() {
        ActUnk80737f30Found::at(found as usize).set_unk_0(0);
    }

    let mut result = 0u32;
    let mut node = DaSlideBlock::at(this).child_list_head() as usize;
    while node != 0 {
        let object = DaSlideBlockNode::at(node).unk_4() as usize;
        if object != 0 {
            let kind = DaSlideBlockObject::at(object).unk_38c();
            if kind == 1 || kind == 2 {
                if side == 0 {
                    if DBaseActor::at(this).pos().x() <= DaSlideBlockObject::at(object).unk_ac() {
                        if !found.is_null() && (DaSlideBlockObject::at(object).unk_10d4() & 0x40) != 0 {
                            ActUnk80737f30Found::at(found as usize).set_unk_0(1);
                        }
                        result = 1;
                    }
                } else if DaSlideBlockObject::at(object).unk_ac() <= DBaseActor::at(this).pos().x() {
                    if !found.is_null() && (DaSlideBlockObject::at(object).unk_10d4() & 0x20) != 0 {
                        ActUnk80737f30Found::at(found as usize).set_unk_0(1);
                    }
                    result = 1;
                }
            }
        }
        node = abi_call2!(0x8007_5230, node as u32, (this + 0x4AC) as u32) as usize;
    }
    result
}

/// Resolves a position for an actor: either its raw `+0xAC` vector or the
/// translation of a matrix built from a bound resource.
///
/// # Original
/// - Ghidra: `FUN_80738460` at `0x80738460` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80738460_FUN_80738460.c`
///
/// # Arguments
/// * `out` - receives three `f32` (position or matrix translation).
/// * `actor` - source actor; object id signed byte at `+0x38D`, raw vector
///   `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900`, `0x80056CF0`, `0x8012DE80`, `0x801C0BD0`,
/// `0x80056E30`, `0x801C0540` and `0x8016F130`.
///
/// # Safety
/// `out` must point to three writable `f32`; `actor` must be live and the
/// resolved resource (if any) must be loaded.
///
/// # Confidence
/// medium - the branch, the `+0x38D`/`+0xAC..+0xB4` accesses and every call
/// address are literal; the transform argument order follows the raw registers
/// (`r3` is the destination of `0x801C0BD0`/`0x801C0540`) and is not otherwise
/// documented.
pub unsafe fn resolve_slide_position_80738460(out: usize, actor: usize) {
    // 0x807CDBE4 = 0.0, used as the uniform scale of the second transform.
    let id = DActor::at(actor).owner_player();
    let object = abi_call1!(0x8005_F900, id as i32 as u32) as usize;

    if abi_call2!(0x8005_6CF0, object, 4) == 0 {
        let mut raw = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8012_DE80, raw.as_mut_ptr(), object);

        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        let mut scale = crate::platform::GuestLocal::new( [0f32; 12]);
        call_f32x3_u32(
            0x801C_0BD0,
            raw[0],
            raw[1],
            raw[2],
            matrix.as_mut_ptr() as u32,
        );
        let resource = abi_call1!(0x8005_6E30, object) as usize;
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr(),
            resource + 0x108,
            matrix.as_mut_ptr()
        );
        call_f32x3_u32(0x801C_0BD0, 0.0, 0.0, 0.0, scale.as_mut_ptr() as u32);
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr(),
            scale.as_mut_ptr(),
            matrix.as_mut_ptr()
        );

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8016_F130, matrix.as_mut_ptr(), position.as_mut_ptr());
        platform::write_f32(out, position[0]);
        DaSlideBlockOut::at(out).set_unk_4(position[1]);
        DaSlideBlockOut::at(out).set_unk_8(position[2]);
    } else {
        platform::write_f32(out, DBaseActor::at(actor).pos().x());
        DaSlideBlockOut::at(out).set_unk_4(DBaseActor::at(actor).pos().y());
        DaSlideBlockOut::at(out).set_unk_8(DBaseActor::at(actor).pos().z());
    }
}
