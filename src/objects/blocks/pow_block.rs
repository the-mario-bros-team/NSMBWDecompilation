//! `daPowBlock_c`: 29 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80723c30BytePtr, ActUnk80723c30First, ActUnk80723c30FirstVtable, ActUnk80723c30Flagged, ActUnk80723c30Iface, ActUnk80723c30IfaceVtable, ActUnk80723c30Second, ActUnk80723c30SecondVtable, ActUnk80723c30State, ActUnk80723c30StateVtable};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaPowBlock};
use crate::game::layouts::{DaPowBlockChild, DaPowBlockEvent};
use crate::game::layouts::{DaPowBlockNode, DaPowBlockOut};


// ---------------------------------------------------------------------------
// Wave 4: daPowBlock_c stage actor (0x80725790..0x807262F0)
// ---------------------------------------------------------------------------
//
// `daPowBlock_c` is the carried/throwable POW block. The class name and seven
// state names come from `register_pow_states_80725bc0`; the registration callback is the
// destructor `0x80726140`. Fields used here are `// inferred:` from the
// cluster: `+0x60` vtable, `+0xE8`/`+0xEC`/`+0xF0` velocity, `+0x12C` flags,
// `+0x394` interface object, `+0x3F0` model animation, `+0x430` collision
// object, `+0x4CC` model, `+0x524`/`+0x528` model holder/self pointer.

/// Advances the POW block's model animation and collision scale.
///
/// Plays virtual slot `+0x1C` on the model object at `+0x3F0`, then updates the
/// model/collision transform with four scaled floats and notifies the actor
/// when the collision object reports a hit.
///
/// # Original
/// `FUN_80725790`, `0x80725790`, 148 bytes,
/// `work/ghidra/rel-d-basesNP/export/80725790_FUN_80725790.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daPowBlock_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the model virtual, `0x8007FBF0` with four floats, `0x80169020`, and
/// `0x80064D10`.
///
/// # Safety
/// `actor` and its model/collision objects must be live.
///
/// # Confidence
/// high - every scale constant and call argument is explicit; the engine
/// function `0x8007FBF0` itself is unnamed.
pub unsafe fn execute_state_shock(actor: usize) {
    vmethod0(actor + 0x3F0, 0x1C);

    // unknown: 0x8007FBF0 is a model transform/collision helper taking four
    // single-precision arguments, a destination object and a flag.
    let x = platform::read_f32(crate::platform::rel(0x807C_D1EC)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_474();
    let y = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_478();
    let z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_474();
    let w = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    call_f32x4_u32x2(0x8007_FBF0, x, y, z, w, (actor + 0x4CC) as u32, 0);

    if abi_call1!(0x8016_9020, actor + DaPowBlock::OFFSET_MODEL_CLIP) != 0 {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Second copy of [`execute_state_shock`] used by the same actor.
///
/// # Original
/// `FUN_807259E0`, `0x807259E0`, 148 bytes,
/// `work/ghidra/rel-d-basesNP/export/807259e0_FUN_807259e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daPowBlock_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`execute_state_shock`].
///
/// # Safety
/// Same as [`execute_state_shock`].
///
/// # Confidence
/// high - byte-identical body; kept separate to preserve both call targets.
pub unsafe fn execute_state_shock2(actor: usize) {
    vmethod0(actor + 0x3F0, 0x1C);

    let x = platform::read_f32(crate::platform::rel(0x807C_D1EC)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_474();
    let y = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_478();
    let z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_474();
    let w = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    call_f32x4_u32x2(0x8007_FBF0, x, y, z, w, (actor + 0x4CC) as u32, 0);

    if abi_call1!(0x8016_9020, actor + DaPowBlock::OFFSET_MODEL_CLIP) != 0 {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Per-frame steering step of the POW block: ground touch latches the fall
/// speed and the second probe snaps the X position.
///
/// # Original
/// - Ghidra: `FUN_80724B60` at `0x80724B60` (148 bytes)
/// - Symbol: `daPowBlock_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724b60_FUN_80724b60.c`
///
/// # Arguments
/// * `actor` - POW-block object; collision `+0x1EC`, motion `+0xAC`/`+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the base actor, writes `0` to the fall speed when `0x80072BC0`
/// reports ground, copies `+0xB8` into `+0xAC` when `0x8006FA40` hits, and
/// applies the two-word impulse `(0x80429D08, 0x80429D0C)` in mode 5.
///
/// # Safety
/// `actor` and its collision object must be live.
///
/// # Confidence
/// high - the two probes, the two stores and the impulse are literal.
pub unsafe fn execute_state_wait_80724b60(actor: usize) {
    // observed: the export drops the `this` argument of both base steps.
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
    }
    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
    }

    let mut impulse = crate::platform::GuestLocal::new( [
        platform::read_u32(0x8042_9D08),
        platform::read_u32(0x8042_9D0C),
    ]);
    abi_call3!(0x8006_51C0, actor, 5, impulse.as_mut_ptr() as u32);
}

/// Sets the mid-air `0x175`/`0x170` placement and arms mode 5.
///
/// # Original
/// - Ghidra: `FUN_80724C00` at `0x80724C00` (128 bytes)
/// - Symbol: `daPowBlock_c::initializeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724c00_FUN_80724c00.c`
///
/// # Arguments
/// * `actor` - POW block; half-height `+0x474`/`+0x478`, placement
///   `+0x16C`/`+0x170`, mode byte `+0x175`, slot byte `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the biased half-extents, calls the truncated helper `0x80724320`,
/// arms mode 5 with the slot byte, and copies the slot byte to `+0x284`.
///
/// # Safety
/// `actor` must be live; `0x80724320` is truncated by bad instruction data and
/// is only reachable by address.
///
/// # Confidence
/// medium - all arithmetic is literal, but `0x80724320` has no recovered tail.
pub unsafe fn initialize_state_carry_80724c00(actor: usize) {
    let bias = platform::read_f32(crate::platform::rel(0x807C_D1B4));
    let half_x = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_474();
    let half_z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * crate::game::layouts::DaPowBlock::at(actor as usize).unk_478();
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    // observed 0x80724C44/0x80724C48: +0x170 (cc+0x28) gets 0.5*[+0x478] and
    // +0x16C (cc+0x24) gets 0.5*[+0x474].
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(bias + half_z);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(bias + half_x);

    // observed: Ghidra prints `FUN_80724320()` without the `this` argument.
    abi_call1!(crate::platform::rel(0x8072_4320), actor);
    abi_call3!(
        0x8006_5480,
        actor,
        5,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32
    );
    DaPowBlock::at(actor).set_unk_284(crate::game::layouts::DActor::at(actor as usize).owner_player() as u8);
}

/// Rebinds the POW block to its player and clears the low two flags.
///
/// # Original
/// - Ghidra: `FUN_80724C80` at `0x80724C80` (80 bytes)
/// - Symbol: `daPowBlock_c::finalizeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724c80_FUN_80724c80.c`
///
/// # Arguments
/// * `actor` - POW block; slot byte `+0x38D`, flags at `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the player, calls `0x8012E510`, clears bits 0-1 of `+0x12C`, and
/// rebuilds the collision transform through `0x807242C0`.
///
/// # Safety
/// `actor` must be live and the player object present.
///
/// # Confidence
/// medium - every store is literal; `0x807242C0` is truncated and called by
/// address.
pub unsafe fn finalize_state_carry_80724c80(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32
    );
    abi_call2!(0x8012_E510, player, actor);
    crate::game::layouts::DActor::at(actor as usize).set_unk_12c(crate::game::layouts::DActor::at(actor as usize).unk_12c() & 0xFFFF_FFFC);
    abi_call1!(crate::platform::rel(0x8072_42C0), actor);
}

/// Advances the in-place yaw and toggles direction on a floor contact.
///
/// # Original
/// - Ghidra: `FUN_80724F90` at `0x80724F90` (188 bytes)
/// - Symbol: `daPowBlock_c::executeState_Drop()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724f90_FUN_80724f90.c`
///
/// # Arguments
/// * `actor` - POW block; yaw `+0x102`, facing `+0x348`, horizontal speed
///   `+0xE8`, vertical speed `+0xEC`, collision `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the signed halfword `0x807CD1F0[facing]` to the yaw. When `0x80072BC0` reports
/// no ground and `0x8006FA40` hits, it toggles the facing byte and negates the horizontal
/// speed. When it reports ground, it clears the vertical speed and dispatches `Shock`
/// (`0x80830518`).
///
/// # Safety
/// `actor` and its collision object must be live.
///
/// # Confidence
/// high - the table, the toggle and the state name are literal.
pub unsafe fn execute_state_drop_80724f90(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let delta = crate::game::layouts::Rel807CD1F0Record::at(crate::platform::rel(0x807C_D1F0)).entry(index) as i16;
    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(delta) as u16) as i16);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0518));
    }
}

/// Second copy of the yaw step, using the `0x807CD204` halfword table.
///
/// # Original
/// - Ghidra: `FUN_807250B0` at `0x807250B0` (188 bytes)
/// - Symbol: `daPowBlock_c::executeState_Drop2()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807250b0_FUN_807250b0.c`
///
/// # Arguments
/// * `actor` - POW block; same layout as [`execute_state_drop_80724f90`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`execute_state_drop_80724f90`] except that the yaw delta is read from
/// `0x807CD204`.
///
/// # Safety
/// `actor` and its collision object must be live.
///
/// # Confidence
/// high - the two bodies differ only in the table address.
pub unsafe fn execute_state_drop2_807250b0(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let delta = crate::game::layouts::Rel807CD204Record::at(crate::platform::rel(0x807C_D204)).entry(index) as i16;
    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(delta) as u16) as i16);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) == 0 {
        if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0518));
    }
}

/// Dropping state: probes the landing point once, fires one of three effect
/// tiers, then dispatches `Shock` or `Shock2`.
///
/// # Original
/// - Ghidra: `FUN_80725270` at `0x80725270` (864 bytes)
/// - Symbol: `daPowBlock_c::executeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80725270_FUN_80725270.c`
///
/// # Arguments
/// * `actor` - POW block; probe latch `+0x4BC`, position `+0xAC`, slot byte
///   `+0x38F`, sub-type `+0x2D1`, motion `+0xE8`/`+0xEC`/`+0xF8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the `0x200`-byte block at `+0x102`, probes `0x80075270` at the block
/// position, and for kinds 1/2 or 4 or 3 spawns the matching effect through
/// `0x800929F0` plus sound `0x282`/`0x283`/`0x284` and dust `0x80078410`.
/// Latches `+0x4BC`, then selects `Shock` (`0x80830518`) or `Shock2`
/// (`0x80830558`) from the two collision probes.
///
/// # Safety
/// `actor` must be live; the effect, sound and collision managers must be
/// initialised.
///
/// # Confidence
/// medium - the branch constants and all calls are literal; the stack vectors
/// are rebuilt where the export overlaps them, and `0x80075270`'s return
/// values are `// inferred:` from the sibling 0x806EC930 body.
pub unsafe fn execute_state_throw_80725270(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 2, 0, 0x200);

    if crate::game::layouts::DaPowBlock::at(actor as usize).unk_4bc() == 0 {
        let mut probe = crate::platform::GuestLocal::at_frame(8, [platform::read_f32(crate::platform::rel(0x807C_D1BC)), 0.0]);
        let kind = call_f32x2_u32x2(
            0x8007_5270,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
            platform::read_f32(crate::platform::rel(0x807C_D218)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
            probe.as_mut_ptr() as u32,
        );
        let player = crate::game::layouts::DActor::at(actor as usize).layer() as u32;
        let one = platform::read_f32(crate::platform::rel(0x807C_D1B4));

        if kind.wrapping_sub(1) < 2 {
            let mut centre = crate::platform::GuestLocal::at_frame(0x70, [
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            // observed: f1 = x, f2 = the probed height at r1+8.
            let variation = crate::platform::guest_fn!(0x8007_6530usize, fn(u32, u32, u32, f32, f32) -> u32)(
                player,
                crate::game::layouts::DActor::at(actor as usize).bc().unk_e5() as u32,
                0,
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
                probe[0],
            );
            let mut extra = crate::platform::GuestLocal::at_frame(0x40, [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                (((variation as i32) < 3) as u32) | (player << 16),
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 2]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                centre.as_mut_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x282,
                sample.as_mut_ptr() as u32,
                0
            );
            call_f32x2_u32x2(
                0x8007_8410,
                centre[0],
                centre[1],
                platform::read_u32(0x8042_9DD0),
                4,
            );

            let surge = platform::read_f32(crate::platform::rel(0x807C_D224));
            let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_D1B8));
            let raise = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < surge;
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_D220))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(surge);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
            if raise {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(surge);
            }
            crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_4bc(1);
        } else if kind == 4 {
            let mut centre = crate::platform::GuestLocal::at_frame(0x58, [
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            let mut extra = crate::platform::GuestLocal::at_frame(0x34, [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                (player << 16) | 7,
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 2]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                centre.as_mut_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x283,
                sample.as_mut_ptr() as u32,
                0
            );
            call_f32x2_u32x2(
                0x8007_8410,
                centre[0],
                centre[1],
                platform::read_u32(0x8042_9DD0),
                6,
            );
            crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_4bc(1);
        } else if kind == 3 {
            let mut centre = crate::platform::GuestLocal::at_frame(0x4C, [
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            let mut extra = crate::platform::GuestLocal::at_frame(0x28, [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                (player << 16) | 5,
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                centre.as_mut_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x284,
                sample.as_mut_ptr() as u32,
                0
            );
            call_f32x2_u32x2(
                0x8007_8410,
                centre[0],
                centre[1],
                platform::read_u32(0x8042_9DD0),
                6,
            );
            crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_4bc(1);
        }
    }

    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) == 0 {
        if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0518));
        }
    } else {
        let left = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < platform::read_f32(crate::platform::rel(0x807C_D1BC));
        crate::game::layouts::DActor::at(actor as usize).set_facing(left as u8);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0558));
    }
}

/// First `Wm_ob_powdown` impact: attaches the `ind` clip, plays the burst and
/// arms a 60-frame timer.
///
/// # Original
/// - Ghidra: `FUN_807255D0` at `0x807255D0` (432 bytes)
/// - Symbol: `daPowBlock_c::initializeState_Shock()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807255d0_FUN_807255d0.c`
///
/// # Arguments
/// * `actor` - POW block; resource `+0x3EC`, model `+0x3F0`, clip `+0x430`,
///   effect origin `+0x4C0`, timer `+0x4A4`, flags `+0x59C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the `ind` clip at the model position, raises flag `0x1000`, spawns
/// `Wm_ob_powdown_ind` and `Wm_ob_powdown` at `+0x4C0`, plays sound `0x27D`,
/// updates the 2-D player icon, emits the dust pair, re-arms mode 5 and sets
/// the timer to `0x3C`.
///
/// # Safety
/// `actor` must be live and the NW4R/effect/sound managers initialised.
///
/// # Confidence
/// high - both effect names, the sound id, the mode and the timer are literal.
pub unsafe fn initialize_state_shock(actor: usize) {
    let clip = abi_call2!(0x8023_A0B0, actor + DaPowBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_ABD4u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + DaPowBlock::OFFSET_MODEL_CLIP,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D1BC)),
        (actor + 0x3F0) as u32,
        (actor + DaPowBlock::OFFSET_MODEL_CLIP) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D1B4)),
        (actor + DaPowBlock::OFFSET_MODEL_CLIP) as u32,
    );

    let mut origin = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaPowBlock::at(actor as usize).unk_4c0(),
        crate::game::layouts::DaPowBlock::at(actor as usize).unk_4c4(),
        platform::read_u32(crate::platform::rel(0x807C_D228)),
    ]);
    crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_59c(crate::game::layouts::DaPowBlock::at(actor as usize).unk_59c() | 0x1000);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABDCu32), 0, origin.as_mut_ptr() as u32, 0, 0);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABF0u32), 0, actor + DaPowBlock::OFFSET_UNK_4C0, 0, 0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x27D,
        sample.as_mut_ptr() as u32,
        0
    );

    if (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) < 4 {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
            0xB,
            3,
            0xC,
            0
        );
    } else {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            0xFFFF_FFFF,
            0xB,
            1,
            0xC,
            0
        );
    }

    abi_call4!(
        0x8007_77B0,
        platform::read_u32(0x8042_9DD0),
        (crate::game::layouts::DaPowBlock::at(actor as usize).unk_468() as i32 as u32) & 0xFFFF,
        ((-crate::game::layouts::DaPowBlock::at(actor as usize).unk_46c()) as i32 as u32) & 0xFFFF,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
    );
    abi_call3!(0x8006_5480, actor, 5, 0xFFFF_FFFF);
    abi_call1!(0x8007_F950, actor + 0x4CC);
    crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_4a4(0x3C);
}

/// Second `Wm_ob_powdown` impact with a 30-frame timer and a hard motion stop.
///
/// # Original
/// - Ghidra: `FUN_80725830` at `0x80725830` (408 bytes)
/// - Symbol: `daPowBlock_c::initializeState_Shock2()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80725830_FUN_80725830.c`
///
/// # Arguments
/// * `actor` - POW block; same layout as [`initialize_state_shock`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shares the clip/effect/sound sequence with [`initialize_state_shock`] but only keeps
/// the `+0x38D < 4` icon branch, clears both motion components and sets the
/// timer to `0x1E`.
///
/// # Safety
/// `actor` must be live and the NW4R/effect/sound managers initialised.
///
/// # Confidence
/// high - the differing stores and the timer are literal.
pub unsafe fn initialize_state_shock2(actor: usize) {
    let clip = abi_call2!(0x8023_A0B0, actor + DaPowBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_ABD4u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + DaPowBlock::OFFSET_MODEL_CLIP,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D1BC)),
        (actor + 0x3F0) as u32,
        (actor + DaPowBlock::OFFSET_MODEL_CLIP) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D1B4)),
        (actor + DaPowBlock::OFFSET_MODEL_CLIP) as u32,
    );

    let mut origin = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaPowBlock::at(actor as usize).unk_4c0(),
        crate::game::layouts::DaPowBlock::at(actor as usize).unk_4c4(),
        platform::read_u32(crate::platform::rel(0x807C_D228)),
    ]);
    crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_59c(crate::game::layouts::DaPowBlock::at(actor as usize).unk_59c() | 0x1000);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABDCu32), 0, origin.as_mut_ptr() as u32, 0, 0);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABF0u32), 0, actor + DaPowBlock::OFFSET_UNK_4C0, 0, 0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x27D,
        sample.as_mut_ptr() as u32,
        0
    );

    if (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) < 4 {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
            0xB,
            3,
            0xC,
            0
        );
    }

    let stop = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(stop);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(stop);
    abi_call4!(
        0x8007_77B0,
        platform::read_u32(0x8042_9DD0),
        (crate::game::layouts::DaPowBlock::at(actor as usize).unk_468() as i32 as u32) & 0xFFFF,
        ((-crate::game::layouts::DaPowBlock::at(actor as usize).unk_46c()) as i32 as u32) & 0xFFFF,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
    );
    abi_call3!(0x8006_5480, actor, 5, 0xFFFF_FFFF);
    abi_call1!(0x8007_F950, actor + 0x4CC);
    crate::game::layouts::DaPowBlock::at(actor as usize).set_unk_4a4(0x1E);
}

/// Updates the ridden object's facing direction from the rider's local state.
///
/// # Original
/// - Ghidra: `FUN_80724cd0` at `0x80724CD0` (596 bytes)
/// - Symbol: `daPowBlock_c::executeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724cd0_FUN_80724cd0.c`
///
/// # Arguments
/// * `this` - ridden actor: rider slot `+0x38D`, heading `+0x102`, facing byte
///   `+0x348`, flags `+0x12C`, holder `+0x394`, probe block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the heading from the `0x807CD1D0` step table, then either the spin
/// path (bit 0 of `+0x12C`) or the three normal facing probes, each committing
/// `+0x348` and posting `0x80830458`/`0x80830498`/`0x808304D8` through virtual
/// `+0x18`.
///
/// # Safety
/// `this` must be a live actor and the rider returned by `0x8005F900` must be
/// live with readable `+0xC4..+0xCC` and `+0x1EC`.
///
/// # Confidence
/// high - the facing flag is `(*(f32*)(rider+0xC4) >= 0.0)` and both commit
/// sites store it through the `cntlzw` chain. The spin path posts `0x80830498`
/// (`r30+216`), not `0x80830458`; the export is authoritative there.
/// `// unknown:` the meaning of the `+0xC4` sign (likely a local X).
pub unsafe fn execute_state_carry_80724cd0(this: usize) {
    let rider = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;
    let own = DActor::at(rider).facing();

    let base = platform::call1(0x8012_9910, rider as u32) as u16 as i16;
    // observed: `lwzx` from 0x807CD1D0 with index `own * 4`, then
    // `mulli r4,r0,14336` (0x3800) on the full word.
    let step = crate::game::layouts::Rel807CD1D0Record::at(crate::platform::rel(0x807C_D1D0)).entry(own as usize).wrapping_mul(0x3800);
    let heading = step
        .wrapping_add(base as i32 as u32)
        .wrapping_add(DBaseActor::at(rider).angle().y() as i32 as u32);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((heading as u16) as i16);

    let flags = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if (flags & 1) == 0 {
        // observed: the export caches the rider's `+0xC4..+0xCC` vector and uses
        // its first lane for the facing flag and its second lane for the height
        // window test.
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        point[0] = DBaseActor::at(rider).pos_change().x().to_bits();
        point[1] = DBaseActor::at(rider).pos_change().y().to_bits();
        point[2] = DBaseActor::at(rider).pos_change().z().to_bits();
        let mut probe = crate::platform::GuestLocal::<u32>::new( 0u32);
        let facing = DBaseActor::at(rider).pos_change().x() >= platform::read_f32(crate::platform::rel(0x807C_D1BC));
        let y = DBaseActor::at(rider).pos_change().y();
        if y <= platform::read_f32(crate::platform::rel(0x807C_D1BC))
            || abi_call2!(crate::platform::rel(0x8072_4580), this, ((probe.as_mut_ptr() as *mut u32)) as u32) == 0
            || *probe == 0
        {
            if abi_call2!(0x8005_6CF0, rider, 0x46) == 0 {
                if platform::read_f32(crate::platform::rel(0x807C_D1BC)) < y {
                    let mut height = crate::platform::GuestLocal::<f32>::new( 0f32);
                    if abi_call3!(
                        0x8007_28C0,
                        rider + DActor::OFFSET_BC,
                        point.as_ptr() as u32,
                        ((height.as_mut_ptr() as *mut f32)) as u32
                    ) != 0
                        && crate::game::layouts::DBaseActor::at(this as usize).pos().y() < *height
                        && *height
                            < crate::game::layouts::DBaseActor::at(this as usize).pos().y()
                                + platform::read_f32(crate::platform::rel(0x807C_D1D8))
                    {
                        crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
                        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0458));
                        return;
                    }
                }
                if abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, point.as_ptr() as u32) != 0 {
                    crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
                    vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0458));
                }
            }
        } else {
            crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0458));
        }
    } else {
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        if (flags & 2) == 0 {
            crate::game::layouts::DActor::at(this as usize).set_facing(DActor::at(rider).facing() ^ 1);
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0498));
        } else {
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_04D8));
        }
        vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}

/// Resets a ride/attachment pose: height, rotation and three flag words.
///
/// Looks up the object for the character id at `+0x38D`, builds a height from a
/// four-entry `f32` table indexed by `+0x348` plus `0.75 * object->+0xE8`,
/// clears the sub-object word at `+0x134`, then writes a velocity triple (x from the
/// table and speed, y `-1.5`, z `0.0`), gravity `-0.2`, two flag words and a zero counter.
///
/// # Original
/// - Ghidra: `FUN_80725170` at `0x80725170` (196 bytes)
/// - Symbol: `daPowBlock_c::initializeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80725170_FUN_80725170.c`
///
/// # Arguments
/// * `this` - actor: character id `+0x38D`, table index `+0x348`, and every
///   field written (`+0x114`, `+0xE8`, `+0xEC`, `+0xF0`, `+0x488`, `+0x494`,
///   `+0x4BC`, `+0x59C`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eight fields on `this` and clears `+0x134` through `0x80065CB0`.
///
/// # Safety
/// `this` must be a live actor and the table at `0x807CD208` must hold at least
/// `*(u8*)(this+0x348) + 1` floats.
///
/// # Confidence
/// high - all 49 words decode; the table read, the `0.75 * obj->0xE8` product
/// and all eight stores are literal, and the export matches.
pub unsafe fn initialize_state_throw_80725170(this: usize) {
    // observed: `lbz` then `extsb` - the id is a signed byte.
    let character = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32;
    // unknown: 0x8005F900(id) resolves the player object (`*(node + 8)`).
    let player = abi_call1!(0x8005_F900, character) as usize;

    // observed: `lfsx` over the table at 0x807CD208 = {2.5, -2.5, 0.75, -1.5}.
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let table = crate::game::layouts::Rel807CD208Record::at(crate::platform::rel(0x807C_D208)).entry(index);
    // observed: 0x807CD210 is the table's second entry reused as 0.75.
    let height = table + 0.75f32 * DBaseActor::at(player).speed().x();

    // observed: 0x80065CB0(this) is `*(u32*)(this + 0x134) = 0`.
    abi_call1!(0x8006_5CB0, this);

    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_59c(crate::game::layouts::DaPowBlock::at(this as usize).unk_59c() | 0x1000);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.2); // observed: 0x807CD200
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(height);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-1.5); // observed: 0x807CD214
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0); // observed: 0x807CD1BC
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_488(crate::game::layouts::DaPowBlock::at(this as usize).unk_488() | 0x0090_0000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_494(crate::game::layouts::DaPowBlock::at(this as usize).unk_494() | 0x0090_0000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_4bc(0);
}


/// Registers the seven `daPowBlock_c` state descriptors.
///
/// Each descriptor uses vtable `0x8080AEBC`, nine parameter words from a
/// 0x24-byte block, callback [`delete_pow_state_80726140`], and a node at `descriptor-0x10`.
/// Two words at `0x808303C0`/`0x808303C4` are initialised before the states.
///
/// # Original
/// `FUN_80725BC0`, `0x80725BC0`, 1,408 bytes,
/// `work/ghidra/rel-d_basesNP/export/80725bc0_FUN_80725bc0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven descriptors/nodes and the two shared words.
///
/// # Safety
/// The REL state data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all seven state strings and every descriptor field are explicit.
pub unsafe fn register_pow_states_80725bc0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    // unknown: 0x807CD22C is a REL word copied into both shared slots.
    let shared = platform::read_u32(crate::platform::rel(0x807C_D22C));
    platform::write_u32(crate::platform::rel(0x8083_03C0), shared);
    platform::write_u32(crate::platform::rel(0x8083_03C4), shared);

    register_state_desc(
        crate::platform::rel(0x8083_03D8),
        crate::platform::rel(0x8080_ADF4),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_ACF8),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_03C8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0418),
        crate::platform::rel(0x8080_AE10),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_AD1C),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_0408),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0458),
        crate::platform::rel(0x8080_AE2C),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_AD40),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_0448),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0498),
        crate::platform::rel(0x8080_AE48),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_AD64),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_0488),
    );
    register_state_desc(
        crate::platform::rel(0x8083_04D8),
        crate::platform::rel(0x8080_AE64),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_AD88),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_04C8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0518),
        crate::platform::rel(0x8080_AE80),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_ADAC),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_0508),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0558),
        crate::platform::rel(0x8080_AE9C),
        crate::platform::rel(0x8080_AEBC),
        crate::platform::rel(0x8080_ADD0),
        crate::platform::rel(0x8072_6140),
        crate::platform::rel(0x8083_0548),
    );
}

/// Destroys a registered `daPowBlock_c` state object.
///
/// # Original
/// `FUN_80726140`, `0x80726140`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80726140_FUN_80726140.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - standard registered destructor shape.
pub unsafe fn delete_pow_state_80726140(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}


// ---------------------------------------------------------------------------
// Wave 30: stage props and their model loaders (0x80723C30..0x8073D340)
// ---------------------------------------------------------------------------
//
// The functions below continue the address-ordered sweep above the wave-29
// window. They are nine actor constructors and twenty-one `g3d/*.brres`
// loaders/helpers. The loaders share the shape already documented in
// [`load_bolt_model_8071c0d0`]: resource accessor `0x800690C0` / `0x8016A7F0`, BRRES
// resource `0x800DF180`, pane lookup `0x80239E30`, binding `0x80169D90` or
// `0x8016A3A0`, finaliser `0x80064BF0`, and the accessor close `0x800690E0`.
// Constructor/loader pairing is `// inferred:` from the field offsets each
// body touches; the REL keeps vtable-only classes, so no class string names
// the constructors.

/// Constructs the unnamed `0x5B8`-byte block actor whose loader opens
/// `g3d/block_pow.brres`.
///
/// # Original
/// `FUN_80723C30`, `0x80723C30`, 140 bytes,
/// `work/ghidra/rel-d_basesNP/export/80723c30_FUN_80723c30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5B8` bytes, runs the shared base constructor, installs vtable
/// `0x8080AC00`, then builds the accessor at `+0x3D0`, the motion block at
/// `+0x3F0`, the callback table at `+0x430` and the motion block at `+0x4CC`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - allocator size, vtable and every initialiser are explicit;
/// `// inferred:` the pairing with [`load_pow_model_80723e00`] comes from the shared
/// `+0x3D0`/`+0x3EC`/`+0x3F0` fields.
pub unsafe fn class_init_80723c30() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5B8) as usize;
    if actor != 0 {
        // observed: Ghidra prints `func_0x80066fc0()` without the `this`
        // argument; the sibling constructors pass the new object.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_AC00));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        DaPowBlock::at(actor).set_brres_resource(0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        abi_call1!(0x8016_8D10, actor + DaPowBlock::OFFSET_MODEL_CLIP);
        DaPowBlock::at(actor).set_model_clip(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x8007_F7A0, actor + 0x4CC);
    }
    actor
}

/// Loads `g3d/block_pow.brres`, binds the `block_pow` pane and its `shake`
/// clip.
///
/// # Original
/// `FUN_80723E00`, `0x80723E00`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/80723e00_FUN_80723e00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - block-power object from [`class_init_80723c30`]; accessor `+0x3D0`,
///   resource `+0x3EC`, model `+0x3F0`, clip holder `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor with priority `0x20`, loads the BRRES, binds the pane,
/// then binds the clip named at `0x8080ABD4`, and closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane/clip names and all five calls are explicit.
pub unsafe fn load_pow_model_80723e00(actor: usize) {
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
        crate::platform::rel(0x8080_ABC8u32),
        crate::platform::rel(0x8080_ABB4u32)
    );
    DaPowBlock::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaPowBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_ABC8u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A0B0, actor + DaPowBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_ABD4u32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + DaPowBlock::OFFSET_MODEL_CLIP,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Rebuilds the collision transform and model placement of the POW-block
/// interaction object.
///
/// # Original
/// - Ghidra: `FUN_80724020` at `0x80724020` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724020_FUN_80724020.c`
///
/// # Arguments
/// * `actor` - live object; position `+0xAC`, angles `+0x100`, model `+0x3F0`,
///   clip helper `+0x430`, state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the `+0x394` interface for the `Drop` state (`0x80830418`); when it
/// is current, asks `0x80724460` for a placement and writes it back to
/// `+0xAC`/`+0xB0`. Rebuilds `+0x7C` from position and angles, applies the
/// three Euler angles, and copies the transform into the model.
///
/// # Safety
/// `actor` and its interface/model must be live; `0x80724460` is
/// GQR-rejected and only reachable by address.
///
/// # Confidence
/// medium - all branches and stores are literal, but `0x80724460` is
/// address-only and the interface's meaning is `// unknown:`.
pub unsafe fn rebuild_pow_matrix_80724020(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);

    let iface = actor + DActorState::OFFSET_STATE_MGR;
    let iface_vtable = ActUnk80723c30Iface::at(iface as usize).unk_0() as usize;
    let getter = ActUnk80723c30IfaceVtable::at(iface_vtable).unk_28() as usize;
    let state = abi_call1!(getter, iface) as usize;
    let state_vtable = ActUnk80723c30State::at(state).unk_0() as usize;
    let query = ActUnk80723c30StateVtable::at(state_vtable).unk_14() as usize;

    if abi_call2!(query, state as u32, crate::platform::rel(0x8083_0418u32)) != 0 {
        let mut placed = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // unknown: 0x80724460 resolves a placement; GQR-rejected in the export.
        abi_call2!(crate::platform::rel(0x8072_4460), placed.as_mut_ptr() as u32, actor as u32);
        *position = *placed;
        DBaseActor::at(actor).pos().set_x(placed[0]);
        DBaseActor::at(actor).pos().set_y(placed[1]);
    }

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( angles[1]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[0];
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[2];
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Reads the model's current matrix into the collision block at `+0x4C0`.
///
/// # Original
/// - Ghidra: `FUN_80724170` at `0x80724170` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724170_FUN_80724170.c`
///
/// # Arguments
/// * `actor` - live object; model `+0x3F0`, destination record `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads a 52-byte matrix through `0x80168180` and feeds it to `0x8016F130`.
///
/// # Safety
/// `actor` must be live and both model/record blocks writable.
///
/// # Confidence
/// high - the frame size and both calls are explicit.
pub unsafe fn read_pow_matrix_80724170(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    abi_call3!(0x8016_8180, actor + 0x3F0, 0, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_F130, matrix.as_mut_ptr() as u32, actor + DaPowBlock::OFFSET_UNK_4C0);
}

/// Copies a player's slot byte into the owner and switches it to `Shock`.
///
/// # Original
/// - Ghidra: `FUN_807243F0` at `0x807243F0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807243f0_FUN_807243f0.c`
///
/// # Arguments
/// * `owner` - object whose `+0x38D` slot byte and `+0x394` interface are
///   updated.
/// * `player` - player object; vtable slot `+0x6C` returns a byte pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's slot byte to the owner's `+0x38D` when it is below 4, then
/// dispatches the `Shock`
/// state (`0x80830518`) through the owner's interface.
///
/// # Safety
/// Both objects must be live; the slot must return a readable pointer.
///
/// # Confidence
/// high - the guard, the store and the state name are literal.
pub unsafe fn enter_pow_shock_807243f0(owner: usize, player: usize) {
    let byte_ptr = actor_method0(player, 0x6C) as usize;
    let slot = ActUnk80723c30BytePtr::at(byte_ptr).unk_0();
    if slot < 4 {
        DActor::at(owner).set_owner_player(slot as i8);
    }
    vmethod1(owner + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0518));
}

/// Reports whether any child record is in state 1 or 2.
///
/// # Original
/// - Ghidra: `FUN_80724580` at `0x80724580` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724580_FUN_80724580.c`
///
/// # Arguments
/// * `owner` - object whose `+0x4D8` list head is walked.
/// * `flagged` - optional out word; set to 1 when a hit child also has bit 2
///   at `+0x10D4`.
///
/// # Returns
/// `1` when at least one live child has `+0x38C` equal to 1 or 2, else `0`.
///
/// # Side effects
/// Clears `*flagged` first and may set it to 1.
///
/// # Safety
/// The list and every child record must be readable.
///
/// # Confidence
/// high - the list stride, the two state values and the bit test are literal.
pub unsafe fn check_pow_children_80724580(owner: usize, flagged: usize) -> u32 {
    if flagged != 0 {
        ActUnk80723c30Flagged::at(flagged).set_unk_0(0);
    }
    let mut found = 0u32;
    let mut node = DaPowBlock::at(owner).child_list() as usize;
    while node != 0 {
        let child = DaPowBlockNode::at(node).unk_4() as usize;
        if child != 0 {
            let kind = DaPowBlockChild::at(child).unk_38c();
            if kind == 1 || kind == 2 {
                if flagged != 0 && (DaPowBlockChild::at(child).unk_10d4() & 2) != 0 {
                    ActUnk80723c30Flagged::at(flagged).set_unk_0(1);
                }
                found = 1;
            }
        }
        node = DaPowBlockNode::at(node).unk_6c() as usize;
    }
    found
}

/// Reacts to a contact when the owner is not in a shock state.
///
/// # Original
/// - Ghidra: `FUN_807245F0` at `0x807245F0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807245f0_FUN_807245f0.c`
///
/// # Arguments
/// * `owner` - object with the `+0x394` state interface and `+0x5A4` flags.
/// * `event` - contact record forwarded to [`enter_pow_shock_807243f0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the state interface for `Shock` (`0x80830518`) and `Shock2`
/// (`0x80830558`); when neither matches and `+0x5A4 & 0xE` is set, calls
/// [`enter_pow_shock_807243f0`].
///
/// # Safety
/// `owner` and `event` must be live.
///
/// # Confidence
/// medium - the calls and names are literal, but the `+0x14` return convention
/// is `// inferred:` from the paired Shock/Shock2 probe.
pub unsafe fn trigger_pow_shock_807245f0(owner: usize, event: usize) {
    let iface = owner + DActorState::OFFSET_STATE_MGR;
    let iface_vtable = ActUnk80723c30Iface::at(iface as usize).unk_0() as usize;
    let getter = ActUnk80723c30IfaceVtable::at(iface_vtable).unk_28() as usize;

    let first = abi_call1!(getter, iface) as usize;
    let first_vtable = ActUnk80723c30First::at(first).unk_0() as usize;
    let first_query = ActUnk80723c30FirstVtable::at(first_vtable).unk_14() as usize;

    let mut matched = true;
    if abi_call2!(first_query, first as u32, crate::platform::rel(0x8083_0518u32)) == 0 {
        let second = abi_call1!(getter, iface) as usize;
        let second_vtable = ActUnk80723c30Second::at(second).unk_0() as usize;
        let second_query = ActUnk80723c30SecondVtable::at(second_vtable).unk_14() as usize;
        if abi_call2!(second_query, second as u32, crate::platform::rel(0x8083_0558u32)) == 0 {
            matched = false;
        }
    }

    if !matched && (DaPowBlock::at(owner).unk_5a4() & 0xE) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8072_43F0u32), || enter_pow_shock_807243f0(owner, event));
    }
}

/// Handles the `0x15A` contact or retries the shock transition.
///
/// # Original
/// - Ghidra: `FUN_807246D0` at `0x807246D0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807246d0_FUN_807246d0.c`
///
/// # Arguments
/// * `owner` - object with the `+0x394` state interface and `+0x5A4` flags.
/// * `event` - contact record; `+0x08` is compared with `0x15A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When neither shock state is current: a `0x15A` event clears `+0x5A4` and
/// calls `0x806B1B10`; otherwise a set `+0x5A4 & 0xE` mask calls
/// [`enter_pow_shock_807243f0`].
///
/// # Safety
/// `owner` and `event` must be live.
///
/// # Confidence
/// medium - the event id, the mask and both calls are literal; the state
/// return convention is the same inference as [`trigger_pow_shock_807245f0`].
pub unsafe fn dispatch_pow_event_807246d0(owner: usize, event: usize) {
    let iface = owner + DActorState::OFFSET_STATE_MGR;
    let iface_vtable = ActUnk80723c30Iface::at(iface as usize).unk_0() as usize;
    let getter = ActUnk80723c30IfaceVtable::at(iface_vtable).unk_28() as usize;

    let first = abi_call1!(getter, iface) as usize;
    let first_vtable = ActUnk80723c30First::at(first).unk_0() as usize;
    let first_query = ActUnk80723c30FirstVtable::at(first_vtable).unk_14() as usize;

    let mut matched = true;
    if abi_call2!(first_query, first as u32, crate::platform::rel(0x8083_0518u32)) == 0 {
        let second = abi_call1!(getter, iface) as usize;
        let second_vtable = ActUnk80723c30Second::at(second).unk_0() as usize;
        let second_query = ActUnk80723c30SecondVtable::at(second_vtable).unk_14() as usize;
        if abi_call2!(second_query, second as u32, crate::platform::rel(0x8083_0558u32)) == 0 {
            matched = false;
        }
    }

    if !matched {
        if DaPowBlockEvent::at(event).unk_8() == 0x15A {
            DaPowBlock::at(owner).set_unk_5a4(0);
            abi_call1!(crate::platform::rel(0x806B_1B10), event);
        } else if (DaPowBlock::at(owner).unk_5a4() & 0xE) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8072_43F0u32), || enter_pow_shock_807243f0(owner, event));
        }
    }
}

/// Flips the carried object's facing when the player's menu probes allow it.
///
/// Five string probes run against `this+0x394`'s query interface. The flip needs
/// the `+0xE8 * scale[(u8)slot] < 0.0` gate and is suppressed only when the
/// `C`/`D` probes and the `E` probe all answer zero; otherwise the
/// `+0x5A4 & 0xE` fallback chain runs `0x807243F0`.
///
/// # Original
/// - Ghidra: `FUN_807247d0` at `0x807247D0` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807247d0_FUN_807247d0.c`
///
/// # Arguments
/// * `this` - flipped object: scale `+0xE8`, facing byte `+0x348`, query group
///   `+0x394`, flag word `+0x5A4`.
/// * `owner` - owner: state byte `+0x38C`, vtable `+0x60`.
/// * `slot` - player slot; only the low byte indexes the scale table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Flips `+0x348`, negates `+0xE8`, and fires virtual `+0x3F4` on the owner with
/// `(owner, this, 3)`; may call `0x80056CF0` and `0x807243F0`.
///
/// # Safety
/// `this`/`owner` must be live objects with initialised vtables.
///
/// # Confidence
/// medium - all probes and calls are literal, but `0x807CD1C0` is only a coherent
/// four-entry table; other indices read neighbouring `.rodata`.
pub unsafe fn flip_pow_facing_807247d0(this: usize, owner: usize, slot: u32) {
    // unknown: five menu-query strings and the per-slot scale table; only
    // indices 0..3 of 0x807CD1C0 (1.0, -1.0, -0.1875, -4.5) are meaningful.
    let mut enabled = true;
    let query = vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
    if vmethod1(query, 0x14, crate::platform::rel(0x8083_0518)) == 0 {
        let query = vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
        if vmethod1(query, 0x14, crate::platform::rel(0x8083_0558)) == 0 {
            enabled = false;
        }
    }

    if !enabled {
        let scale = platform::read_f32(crate::platform::rel(0x807C_D1C0) + (slot & 0xFF) as usize * 4);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() * scale < platform::read_f32(crate::platform::rel(0x807C_D1BC)) {
            // observed: `r28` starts at 1 and is cleared only when C, D and E
            // all return zero; `r27` skips probe E when C or D answered.
            let mut flip = true;
            let mut proceed = true;
            let query = vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
            if vmethod1(query, 0x14, crate::platform::rel(0x8083_04D8)) == 0 {
                let query = vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
                if vmethod1(query, 0x14, crate::platform::rel(0x8083_0458)) == 0 {
                    proceed = false;
                }
            }
            if !proceed {
                let query = vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
                if vmethod1(query, 0x14, crate::platform::rel(0x8083_0498)) == 0 {
                    flip = false;
                }
            }
            if flip {
                crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
                if DActor::at(owner).kind() == 1 {
                    let vtable = platform::read_u32(owner + DBase::OFFSET_VPTR) as usize;
                    abi_call3!(platform::read_u32(vtable + 0x3F4) as usize, owner, this, 3);
                }
                return;
            }
        }

        if (crate::game::layouts::DaPowBlock::at(this as usize).unk_5a4() & 0xE) != 0 {
            if DActor::at(owner).kind() == 1
                && abi_call2!(0x8005_6CF0, owner, 0x3C) != 0
            {
                let vtable = platform::read_u32(owner + DBase::OFFSET_VPTR) as usize;
                abi_call3!(platform::read_u32(vtable + 0x3F4) as usize, owner, this, 3);
            }
            abi_call2!(crate::platform::rel(0x8072_43F0), this, owner);
        }
    }
}

/// Returns the actor's own position when its player is in the attached state,
/// otherwise a position from the player's placement path.
///
/// The player is resolved from the signed byte at `this+0x38D` and asked for
/// query `4` through `0x80056CF0`. A non-zero answer copies `this+0xAC..0xB4`;
/// zero goes through the 3-float read `0x8012DE80`, a matrix build, the
/// translation at `m+0x108`, a zero translation, and finally extracts the
/// result with `0x8016F130`.
///
/// # Original
/// - Ghidra: `FUN_80724460` at `0x80724460` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80724460_FUN_80724460.c`
///
/// # Arguments
/// * `out` - three-float destination.
/// * `this` - actor: player slot `+0x38D`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls before the early return and nine on the fallback path; three output stores.
///
/// # Safety
/// `out` must be valid for three floats, the player slot must be live and the
/// matrix helpers must accept the 64-byte stack scratch.
///
/// # Confidence
/// medium - all nine calls, both branches and the three stores are literal; the
/// matrix helper contracts are inferred from the register pattern.
pub unsafe fn resolve_pow_placement_80724460(out: *mut f32, this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_D1BC)); // 0.0
    let slot = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32;
    let player = abi_call1!(0x8005_F900, slot);
    if abi_call2!(0x8005_6CF0, player, 4) != 0 {
        platform::write_f32(out as usize, crate::game::layouts::DBaseActor::at(this as usize).pos().x());
        DaPowBlockOut::at(out as usize).set_unk_4(crate::game::layouts::DBaseActor::at(this as usize).pos().y());
        DaPowBlockOut::at(out as usize).set_unk_8(crate::game::layouts::DBaseActor::at(this as usize).pos().z());
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8012_DE80, position.as_mut_ptr() as u32, player);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 16]); // 64-byte scratch at r1+0x50
    // unknown: 0x801C0BD0(mtx_out, x, y, z) builds a translation matrix.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(position.as_ptr() as usize),
        platform::read_f32(position.as_ptr() as usize + 4),
        platform::read_f32(position.as_ptr() as usize + 8),
        matrix.as_mut_ptr() as u32,
    );
    let model = abi_call1!(0x8005_6E30, player) as usize;
    // unknown: 0x801C0540(out, b, out) concatenates in place.
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        (model + 0x108) as u32,
        matrix.as_mut_ptr() as u32
    );

    let mut identity = crate::platform::GuestLocal::new( [0u32; 12]); // 48-byte scratch at r1+0x20
    call_f32x3_u32(
        0x801C_0BD0,
        zero,
        zero,
        zero,
        identity.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        identity.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32
    );

    let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
    // unknown: 0x8016F130(mtx, &out3) extracts the translation.
    abi_call2!(
        0x8016_F130,
        matrix.as_ptr() as u32,
        result.as_mut_ptr() as u32
    );
    platform::write_f32(out as usize, platform::read_f32(result.as_ptr() as usize));
    DaPowBlockOut::at(out as usize).set_unk_4(platform::read_f32(result.as_ptr() as usize + 4));
    DaPowBlockOut::at(out as usize).set_unk_8(platform::read_f32(result.as_ptr() as usize + 8));
}

/// Initialises a two-axis emitter pair and starts a ten-argument effect.
///
/// `f31 = *(f32*)(this+0x474) * 0.5`, `f30 = *(f32*)(this+0x478) * 0.5`.
/// `0x8008C3E0(this+0x148, this, &0.0)` primes the sub-object, the four floats
/// `+0x164..+0x170` are written as `(0.0, f30, f31, 1.0 + f30)`, the sub-object
/// is finalised, and `0x807242C0(this)` runs. The builder `0x8007FA40` then
/// receives `(this+0x4CC, this, -f31, *(f32*)(this+0x478), f31, 0.0, cb1, cb2,
/// cb3, 1, 0, 0)`. Finally `+0x5AA = +0x38F`, `+0x59C = 0x940`, and
/// `0x8007F900(this+0x4CC)` starts the effect.
///
/// # Original
/// - Ghidra: `FUN_807241c0` at `0x807241C0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807241c0_FUN_807241c0.c`
///
/// # Arguments
/// * `this` - actor: extents `+0x474`/`+0x478`, emitter `+0x4CC`, sub-object
///   `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls, four float stores, two bookkeeping stores and one effect start.
///
/// # Safety
/// `this` must be live; the three callback addresses and the effect block at
/// `+0x4CC` must be valid for `0x8007FA40`.
///
/// # Confidence
/// medium - every operand and all five calls are literal; the ten-argument
/// contract of `0x8007FA40` is not described by this REL, so it stays
/// `// unknown:`.
pub unsafe fn init_pow_block_collision_807241c0(this: usize) {
    let half = 0.5f32; // observed: 0x807CD1B8
    let fx = crate::game::layouts::DaPowBlock::at(this as usize).unk_474() * half;
    let fy = crate::game::layouts::DaPowBlock::at(this as usize).unk_478() * half;

    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807C_D18Cu32));
    let raised = 1.0f32 + fy; // observed: 1.0 is 0x807CD1B4
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(0.0); // observed: 0.0 is 0x807CD1BC
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(fy);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(fx);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(raised);
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);
    abi_call1!(crate::platform::rel(0x8072_42C0), this);

    // unknown: 0x8007FA40(effect, this, f32, f32, f32, f32, cb1, cb2, cb3, 1, 0, 0)
    call_f32x4_u32x8(
        0x8007_FA40,
        -fx,
        crate::game::layouts::DaPowBlock::at(this as usize).unk_478(),
        fx,
        0.0,
        (this + 0x4CC) as u32,
        this as u32,
        crate::platform::rel(0x8072_46D0),
        crate::platform::rel(0x8072_45F0),
        crate::platform::rel(0x8072_47D0),
        1u32,
        0u32,
        0u32,
    );

    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_5aa(crate::game::layouts::DActor::at(this as usize).layer());
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_59c(0x940);
    abi_call1!(0x8007_F900, this + 0x4CC);
}

/// Rebuilds the POW block's collision volume with the wide half-extent set.
///
/// Seeds three consecutive 3-word records starting at `+0x47C` (the two that
/// Ghidra shows as separate stores plus the third at `+0x494`), then binds the
/// collision block at `+0x1EC` to the actor and those records through
/// `0x8006D090`. All extent words are 16.16 fixed point: `0x10000` is 1.0,
/// `0xC000` 0.75, `0x8000` 0.5.
///
/// The Ghidra export stops at `halt_baddata()`; the recovered tail words are a
/// `b 0x8006D090` tail call with `r3 = this + 0x1EC`, `r4 = this`,
/// `r5 = this + 0x47C`, `r6 = this + 0x488`, `r7 = this + 0x494`.
///
/// # Original
/// - Ghidra: `FUN_807242c0` at `0x807242C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807242c0_FUN_807242c0.c`
///
/// # Arguments
/// * `this` - the POW block actor whose collision volume is being rebuilt.
///
/// # Returns
/// Nothing observable; the tail call's result is discarded by every known
/// caller (`0x80724C80`, `0x8072...` in the same cluster).
///
/// # Side effects
/// Writes `+0x47C..+0x4A0` and calls `0x8006D090`.
///
/// # Safety
/// `this` must be a live actor with the full `+0x4A4` extent.
///
/// # Confidence
/// medium - every store and the tail-call argument setup (`addi r5/r6/r7`,
/// `addi r3,r3,492`, `mr r4,r3`) are literal; the meaning of the six fixed-point
/// words is `// inferred:` from the paired [`rebuild_pow_collision_narrow_80724320`] variant.
pub unsafe fn rebuild_pow_collision_807242c0(this: usize) {
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_47c(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_480(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_484(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_488(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_48c(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_490(0x1_0000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_494(1);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_498(0x4000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_49c(0xC000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_4a0(0x8000);
    abi_call5!(
        0x8006_D090,
        this + DActor::OFFSET_BC,
        this,
        this + DaPowBlock::OFFSET_UNK_47C,
        this + DaPowBlock::OFFSET_UNK_488,
        this + DaPowBlock::OFFSET_UNK_494
    );
}

/// Rebuilds the POW block's collision volume with the narrow half-extent set.
///
/// Same structure as [`rebuild_pow_collision_807242c0`] but with the `0x498`/`0x49C` pair swapped
/// and `+0x4A0` set to `0x3000` (0.1875). The Ghidra export again stops at
/// `halt_baddata()`; the raw tail is `b 0x8006D090` with the same five
/// arguments as [`rebuild_pow_collision_807242c0`].
///
/// # Original
/// - Ghidra: `FUN_80724320` at `0x80724320` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80724320_FUN_80724320.c`
///
/// # Arguments
/// * `this` - the POW block actor whose collision volume is being rebuilt.
///
/// # Returns
/// Nothing observable.
///
/// # Side effects
/// Writes `+0x47C..+0x4A0` and calls `0x8006D090`.
///
/// # Safety
/// `this` must be a live actor with the full `+0x4A4` extent.
///
/// # Confidence
/// medium - loads `li r8,0x4000`, `addi r9,r11,-0x4000` and `li r0,0x3000` fix
/// the three differing words; the tail call is recovered from the raw words and
/// corrects the earlier `// TODO:` note that this function had no tail.
pub unsafe fn rebuild_pow_collision_narrow_80724320(this: usize) {
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_47c(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_480(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_484(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_488(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_48c(0);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_490(0x1_0000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_494(1);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_498(0xC000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_49c(0x4000);
    crate::game::layouts::DaPowBlock::at(this as usize).set_unk_4a0(0x3000);
    abi_call5!(
        0x8006_D090,
        this + DActor::OFFSET_BC,
        this,
        this + DaPowBlock::OFFSET_UNK_47C,
        this + DaPowBlock::OFFSET_UNK_488,
        this + DaPowBlock::OFFSET_UNK_494
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80726260` at `0x80726260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726260_FUN_80726260.c`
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
pub unsafe fn call_interface_slot_18_80726260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80726290` at `0x80726290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726290_FUN_80726290.c`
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
pub unsafe fn call_interface_slot_24_80726290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
