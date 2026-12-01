//! `daPowBlock_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 4: daPowBlock_c stage actor (0x80725790..0x807262F0)
// ---------------------------------------------------------------------------
//
// `daPowBlock_c` is the carried/throwable POW block. The class name and seven
// state names come from `fn_80725bc0`; the registration callback is the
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
pub unsafe fn fn_80725790(actor: usize) {
    vmethod0(actor + 0x3F0, 0x1C);

    // unknown: 0x8007FBF0 is a model transform/collision helper taking four
    // single-precision arguments, a destination object and a flag.
    let x = platform::read_f32(crate::platform::rel(0x807C_D1EC)) * platform::read_f32(actor + 0x474);
    let y = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x478);
    let z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x474);
    let w = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    call_f32x4_u32x2(0x8007_FBF0, x, y, z, w, (actor + 0x4CC) as u32, 0);

    if abi_call1!(0x8016_9020, actor + 0x430) != 0 {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Second copy of [`fn_80725790`] used by the same actor.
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
/// Identical to [`fn_80725790`].
///
/// # Safety
/// Same as [`fn_80725790`].
///
/// # Confidence
/// high - byte-identical body; kept separate to preserve both call targets.
pub unsafe fn fn_807259e0(actor: usize) {
    vmethod0(actor + 0x3F0, 0x1C);

    let x = platform::read_f32(crate::platform::rel(0x807C_D1EC)) * platform::read_f32(actor + 0x474);
    let y = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x478);
    let z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x474);
    let w = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    call_f32x4_u32x2(0x8007_FBF0, x, y, z, w, (actor + 0x4CC) as u32, 0);

    if abi_call1!(0x8016_9020, actor + 0x430) != 0 {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Per-frame steering step of the POW block: ground touch latches the fall
/// speed and the second probe snaps the X position.
///
/// # Original
/// - Ghidra: `FUN_80724B60` at `0x80724B60` (148 bytes)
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
pub unsafe fn fn_80724b60(actor: usize) {
    // observed: the export drops the `this` argument of both base steps.
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
    }
    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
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
pub unsafe fn fn_80724c00(actor: usize) {
    let bias = platform::read_f32(crate::platform::rel(0x807C_D1B4));
    let half_x = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x474);
    let half_z = platform::read_f32(crate::platform::rel(0x807C_D1B8)) * platform::read_f32(actor + 0x478);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(bias + half_x);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(bias + half_z);

    // observed: Ghidra prints `FUN_80724320()` without the `this` argument.
    abi_call1!(crate::platform::rel(0x8072_4320), actor);
    abi_call3!(
        0x8006_5480,
        actor,
        5,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32
    );
    platform::write_u8(actor + 0x284, crate::game::layouts::DActor::at(actor as usize).owner_player() as u8);
}

/// Rebinds the POW block to its player and clears the low two flags.
///
/// # Original
/// - Ghidra: `FUN_80724C80` at `0x80724C80` (80 bytes)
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
pub unsafe fn fn_80724c80(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        platform::read_u8(actor + 0x38D) as i8 as i32 as u32
    );
    abi_call2!(0x8012_E510, player, actor);
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0x12C) & 0xFFFF_FFFC);
    abi_call1!(crate::platform::rel(0x8072_42C0), actor);
}

/// Advances the in-place yaw and toggles direction on a floor contact.
///
/// # Original
/// - Ghidra: `FUN_80724F90` at `0x80724F90` (188 bytes)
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
/// Adds the signed halfword `0x807CD1F0[facing]` to the yaw. On ground it
/// toggles the facing byte and negates the horizontal speed; on the ceiling it
/// clears the vertical speed and dispatches `Shock` (`0x80830518`).
///
/// # Safety
/// `actor` and its collision object must be live.
///
/// # Confidence
/// high - the table, the toggle and the state name are literal.
pub unsafe fn fn_80724f90(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let delta = platform::read_u16(crate::platform::rel(0x807C_D1F0) + index * 2) as i16;
    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw.wrapping_add(delta) as u16) as i16);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
            crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0518));
    }
}

/// Second copy of the yaw step, using the `0x807CD204` halfword table.
///
/// # Original
/// - Ghidra: `FUN_807250B0` at `0x807250B0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807250b0_FUN_807250b0.c`
///
/// # Arguments
/// * `actor` - POW block; same layout as [`fn_80724f90`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`fn_80724f90`] except that the yaw delta is read from
/// `0x807CD204`.
///
/// # Safety
/// `actor` and its collision object must be live.
///
/// # Confidence
/// high - the two bodies differ only in the table address.
pub unsafe fn fn_807250b0(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let index = platform::read_u8(actor + 0x348) as usize;
    let delta = platform::read_u16(crate::platform::rel(0x807C_D204) + index * 2) as i16;
    let yaw = platform::read_u16(actor + 0x102) as i16;
    platform::write_u16(actor + 0x102, yaw.wrapping_add(delta) as u16);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) == 0 {
        if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
            platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
            platform::write_f32(actor + 0xE8, -platform::read_f32(actor + 0xE8));
        }
    } else {
        platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0518));
    }
}

/// Dropping state: probes the landing point once, fires one of three effect
/// tiers, then dispatches `Shock` or `Shock2`.
///
/// # Original
/// - Ghidra: `FUN_80725270` at `0x80725270` (864 bytes)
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
pub unsafe fn fn_80725270(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + 0x102, 0, 0x200);

    if platform::read_u32(actor + 0x4BC) == 0 {
        let mut probe = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_D1BC)), 0.0]);
        let kind = call_f32x2_u32x2(
            0x8007_5270,
            platform::read_f32(actor + 0xAC),
            platform::read_f32(crate::platform::rel(0x807C_D218)) + platform::read_f32(actor + 0xB0),
            platform::read_u8(actor + 0x38F) as u32,
            probe.as_mut_ptr() as u32,
        );
        let player = platform::read_u8(actor + 0x38F) as u32;
        let one = platform::read_f32(crate::platform::rel(0x807C_D1B4));

        if kind.wrapping_sub(1) < 2 {
            let mut centre = crate::platform::GuestLocal::new( [
                platform::read_f32(actor + 0xAC),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            let variation = abi_call3!(
                0x8007_6530,
                player,
                platform::read_u8(actor + 0x2D1) as u32,
                0
            );
            let mut extra = crate::platform::GuestLocal::new( [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                ((variation < 3) as u32) | (player << 16),
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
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
            let speed = platform::read_f32(actor + 0xE8) * platform::read_f32(crate::platform::rel(0x807C_D1B8));
            let raise = platform::read_f32(actor + 0xEC) < surge;
            platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x807C_D220)));
            platform::write_f32(actor + 0xF8, surge);
            platform::write_f32(actor + 0xE8, speed);
            if raise {
                platform::write_f32(actor + 0xEC, surge);
            }
            platform::write_u32(actor + 0x4BC, 1);
        } else if kind == 4 {
            let mut centre = crate::platform::GuestLocal::new( [
                platform::read_f32(actor + 0xAC),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            let mut extra = crate::platform::GuestLocal::new( [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                (player << 16) | 7,
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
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
            platform::write_u32(actor + 0x4BC, 1);
        } else if kind == 3 {
            let mut centre = crate::platform::GuestLocal::new( [
                platform::read_f32(actor + 0xAC),
                probe[0],
                platform::read_f32(crate::platform::rel(0x807C_D21C)),
            ]);
            let mut extra = crate::platform::GuestLocal::new( [one; 3]);
            abi_call5!(
                0x8009_29F0,
                platform::read_u32(0x8042_9EE8),
                centre.as_mut_ptr() as u32,
                (player << 16) | 5,
                0xFFFF_FFFF,
                extra.as_mut_ptr() as u32
            );
            let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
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
            platform::write_u32(actor + 0x4BC, 1);
        }
    }

    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) == 0 {
        if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
            platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_D1BC)));
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0518));
        }
    } else {
        let left = platform::read_f32(actor + 0xE8) < platform::read_f32(crate::platform::rel(0x807C_D1BC));
        platform::write_u8(actor + 0x348, left as u8);
        platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_D1BC)));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0558));
    }
}

/// First `Wm_ob_powdown` impact: attaches the `ind` clip, plays the burst and
/// arms a 60-frame timer.
///
/// # Original
/// - Ghidra: `FUN_807255D0` at `0x807255D0` (432 bytes)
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
pub unsafe fn fn_807255d0(actor: usize) {
    let clip = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x8080_ABD4u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D1BC)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D1B4)),
        (actor + 0x430) as u32,
    );

    let mut origin = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x4C0),
        platform::read_u32(actor + 0x4C4),
        platform::read_u32(crate::platform::rel(0x807C_D228)),
    ]);
    platform::write_u32(actor + 0x59C, platform::read_u32(actor + 0x59C) | 0x1000);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABDCu32), 0, origin.as_mut_ptr() as u32, 0, 0);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABF0u32), 0, actor + 0x4C0, 0, 0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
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
        (platform::read_f32(actor + 0x468) as i32 as u32) & 0xFFFF,
        ((-platform::read_f32(actor + 0x46C)) as i32 as u32) & 0xFFFF,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
    );
    abi_call3!(0x8006_5480, actor, 5, 0xFFFF_FFFF);
    abi_call1!(0x8007_F950, actor + 0x4CC);
    platform::write_u32(actor + 0x4A4, 0x3C);
}

/// Second `Wm_ob_powdown` impact with a 30-frame timer and a hard motion stop.
///
/// # Original
/// - Ghidra: `FUN_80725830` at `0x80725830` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80725830_FUN_80725830.c`
///
/// # Arguments
/// * `actor` - POW block; same layout as [`fn_807255d0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Shares the clip/effect/sound sequence with [`fn_807255d0`] but only keeps
/// the `+0x38D < 4` icon branch, clears both motion components and sets the
/// timer to `0x1E`.
///
/// # Safety
/// `actor` must be live and the NW4R/effect/sound managers initialised.
///
/// # Confidence
/// high - the differing stores and the timer are literal.
pub unsafe fn fn_80725830(actor: usize) {
    let clip = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x8080_ABD4u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D1BC)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D1B4)),
        (actor + 0x430) as u32,
    );

    let mut origin = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x4C0),
        platform::read_u32(actor + 0x4C4),
        platform::read_u32(crate::platform::rel(0x807C_D228)),
    ]);
    platform::write_u32(actor + 0x59C, platform::read_u32(actor + 0x59C) | 0x1000);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABDCu32), 0, origin.as_mut_ptr() as u32, 0, 0);
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_ABF0u32), 0, actor + 0x4C0, 0, 0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x27D,
        sample.as_mut_ptr() as u32,
        0
    );

    if platform::read_u8(actor + 0x38D) < 4 {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            platform::read_u8(actor + 0x38D) as i8 as i32 as u32,
            0xB,
            3,
            0xC,
            0
        );
    }

    let stop = platform::read_f32(crate::platform::rel(0x807C_D1BC));
    platform::write_f32(actor + 0xE8, stop);
    platform::write_f32(actor + 0xEC, stop);
    abi_call4!(
        0x8007_77B0,
        platform::read_u32(0x8042_9DD0),
        (platform::read_f32(actor + 0x468) as i32 as u32) & 0xFFFF,
        ((-platform::read_f32(actor + 0x46C)) as i32 as u32) & 0xFFFF,
        platform::read_u8(actor + 0x38F) as u32,
    );
    abi_call3!(0x8006_5480, actor, 5, 0xFFFF_FFFF);
    abi_call1!(0x8007_F950, actor + 0x4CC);
    platform::write_u32(actor + 0x4A4, 0x1E);
}

/// Updates the ridden object's facing direction from the rider's local state.
///
/// # Original
/// - Ghidra: `FUN_80724cd0` at `0x80724CD0` (596 bytes)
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
pub unsafe fn fn_80724cd0(this: usize) {
    let rider = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;
    let own = platform::read_u8(rider + 0x348);

    let base = platform::call1(0x8012_9910, rider as u32) as u16 as i16;
    // observed: `lwzx` from 0x807CD1D0 with index `own * 4`, then
    // `mulli r4,r0,14336` (0x3800) on the full word.
    let step = platform::read_u32(crate::platform::rel(0x807C_D1D0) + own as usize * 4).wrapping_mul(0x3800);
    let heading = step
        .wrapping_add(base as i32 as u32)
        .wrapping_add(platform::read_u16(rider + 0x102) as i16 as i32 as u32);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((heading as u16) as i16);

    let flags = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if (flags & 1) == 0 {
        // observed: the export caches the rider's `+0xC4..+0xCC` vector and uses
        // its first lane for the facing flag and its second lane for the height
        // window test.
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        point[0] = platform::read_u32(rider + 0xC4);
        point[1] = platform::read_u32(rider + 0xC8);
        point[2] = platform::read_u32(rider + 0xCC);
        let mut probe = crate::platform::GuestLocal::<u32>::new( 0u32);
        let facing = platform::read_f32(rider + 0xC4) >= platform::read_f32(crate::platform::rel(0x807C_D1BC));
        let y = platform::read_f32(rider + 0xC8);
        if y <= platform::read_f32(crate::platform::rel(0x807C_D1BC))
            || abi_call2!(crate::platform::rel(0x8072_4580), this, ((probe.as_mut_ptr() as *mut u32)) as u32) == 0
            || *probe == 0
        {
            if abi_call2!(0x8005_6CF0, rider, 0x46) == 0 {
                if platform::read_f32(crate::platform::rel(0x807C_D1BC)) < y {
                    let mut height = crate::platform::GuestLocal::<f32>::new( 0f32);
                    if abi_call3!(
                        0x8007_28C0,
                        rider + 0x1EC,
                        point.as_ptr() as u32,
                        ((height.as_mut_ptr() as *mut f32)) as u32
                    ) != 0
                        && crate::game::layouts::DBaseActor::at(this as usize).pos().y() < *height
                        && *height
                            < crate::game::layouts::DBaseActor::at(this as usize).pos().y()
                                + platform::read_f32(crate::platform::rel(0x807C_D1D8))
                    {
                        crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
                        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0458));
                        return;
                    }
                }
                if abi_call2!(0x8006_FA40, this + 0x1EC, point.as_ptr() as u32) != 0 {
                    crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
                    vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0458));
                }
            }
        } else {
            crate::game::layouts::DActor::at(this as usize).set_facing(facing as u8);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0458));
        }
    } else {
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        if (flags & 2) == 0 {
            crate::game::layouts::DActor::at(this as usize).set_facing(platform::read_u8(rider + 0x348) ^ 1);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0498));
        } else {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_04D8));
        }
        vmethod0(this + 0x394, 0x1C);
    }
}

/// Resets a ride/attachment pose: height, rotation and three flag words.
///
/// Looks up the object for the character id at `+0x38D`, builds a height from a
/// four-entry `f32` table indexed by `+0x348` plus `0.75 * object->+0xE8`,
/// clears the sub-object word at `+0x134`, then stamps a fixed rotation (three
/// floats), a fixed height, two flag words and a zero counter.
///
/// # Original
/// - Ghidra: `FUN_80725170` at `0x80725170` (196 bytes)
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
pub unsafe fn fn_80725170(this: usize) {
    // observed: `lbz` then `extsb` - the id is a signed byte.
    let character = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32;
    // unknown: 0x8005F900(id) resolves the player object (`*(node + 8)`).
    let player = abi_call1!(0x8005_F900, character) as usize;

    // observed: `lfsx` over the table at 0x807CD208 = {2.5, -2.5, 0.75, -1.5}.
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let table = platform::read_f32(crate::platform::rel(0x807C_D208) + 4 * index);
    // observed: 0x807CD210 is the table's second entry reused as 0.75.
    let height = table + 0.75f32 * platform::read_f32(player + 0xE8);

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
