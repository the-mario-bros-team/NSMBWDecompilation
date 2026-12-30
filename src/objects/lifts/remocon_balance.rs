//! `daRemoconBalance_c`: 39 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806cfb30Target, ActUnkCollectRiderSlotsSlotAddress};
use crate::game::layouts::{ActUnk806cfb30};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaLiftRemoconMain, DaRemoconBalance};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DBgParameter, DaPlBase, DaRemoconBalanceActor, DaRemoconBalanceNode, DaRemoconBalanceSlotAddress};
use crate::game::layouts::{DaRemoconBalanceConfig, DaRemoconBalanceEntry, DaRemoconBalanceRecord};


/// Initialises the `remo_lift_up` actor, loads its three parts and selects the
/// first state.
///
/// # Original
/// `FUN_806CEB40`, `0x806CEB40`, 664 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ceb40_FUN_806ceb40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r28,r3` right after it is the actor, and the epilogue `bl` was
///   being passed `next_state`, which is simply the routine's `r3` return.
///
/// # Arguments
/// - `actor`: the `remo_lift_up` actor, incoming `r3`.
///
/// # Returns
/// The next state word (`1` when the target was installed, `2` otherwise).
///
/// # Side effects
/// Copies the spawn position to `+0x5F0..+0x5F8`, seeds the height `+0xB4`
/// (chosen by spawn-parameter bit 28), the colour `+0xDC..+0xE4`, the collision block `+0x1EC`, the
/// bounding values `+0x318..+0x344` and the eight-word record at `+0x5D8`.
/// Loads the three parts through [`load_model_parts`], [`settle_attach_position`] and
/// [`rebuild_rope_attachment`], then switches to `0x8082D4D0` (no target) or
/// `0x8082D550`/`0x8082D510` (target found).
///
/// # Safety
/// `actor` must be live, and the `main.dol` tables
/// `0x8042BB08`/`0x8042BB0C`/`0x80429F7C` must be readable.
///
/// # Confidence
/// medium - every field, branch and call is explicit, but `0x800DB180` has no
/// export and takes five arguments printed as `(double)`; the meaning of the
/// `+0x04` bitfields is also `// inferred:` from this use.
pub unsafe fn init_actor(actor: usize) -> u32 {
    let flags = crate::game::layouts::FBase::at(actor as usize).params();

    let height = if (flags >> 0x1C) & 1 == 0 {
        platform::read_u32(crate::platform::rel(0x807C_B448))
    } else {
        platform::read_u32(crate::platform::rel(0x807C_B444))
    };
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(height));
    DaRemoconBalance::at(actor).set_spawn_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
    DaRemoconBalance::at(actor).set_spawn_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
    DaRemoconBalance::at(actor).set_spawn_z(crate::game::layouts::DBaseActor::at(actor as usize).pos().z());

    crate::platform::in_frame(crate::platform::rel(0x806C_F880u32), || load_model_parts(actor));
    // observed: the C writes `FUN_806cf880(iVar5)`, and the callee takes that
    // word in `r3` (`mr r27,r3` after its prologue `bl`).
    abi_call1!(0x8004_3CA0, actor);

    let colour = platform::read_u32(crate::platform::rel(0x807C_B44C));
    DaLiftRemoconMain::at(actor).set_rider_slot((0xFF as u8) as i8);
    DaRemoconBalance::at(actor).set_unk_62c(0);
    DaRemoconBalance::at(actor).set_flash_flags(DaRemoconBalance::at(actor).flash_flags() & 0x7F);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(colour));

    // unknown: 0x8006D090 binds the collision block +0x1EC to the actor and
    // the four-word record at 0x807CB438.
    abi_call5!(0x8006_D090, actor + DActor::OFFSET_BC, actor, 0, 0, crate::platform::rel(0x807C_B438u32));

    DaLiftRemoconMain::at(actor).set_unk_41a(platform::read_u8(0x8042_9D28));
    // unknown: 0x800DB180 installs the bounding box +0x3D0 from five floats
    // and five words; the export does not name the operation.
    call_f64x5_u32x5(
        0x800D_B180,
        platform::read_f32(crate::platform::rel(0x807C_B450)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B450)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B454)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B458)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B45C)) as f64,
        (actor + DaLiftRemoconMain::OFFSET_RIDE_CTR) as u32,
        actor as u32,
        0,
        1,
        0,
    );

    DaLiftRemoconMain::at(actor).set_unk_438(platform::read_u32(crate::platform::rel(0x807C_B460)));
    DaLiftRemoconMain::at(actor).set_unk_43c(0);
    DaLiftRemoconMain::at(actor).set_unk_434(2);

    let mut next_state = 2u32;
    if (flags & 1) == 0 || platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0xAF4) >= 0 {
        let spread_a = platform::read_f32(crate::platform::rel(0x807C_B46C)) + platform::read_f32(0x8042_BB0C);
        let spread_b = platform::read_f32(crate::platform::rel(0x807C_B46C)) + platform::read_f32(0x8042_BB08);
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_B450)));
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_B450)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B464))));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B468))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_338(spread_a);
        crate::game::layouts::DActor::at(actor as usize).set_unk_33c(spread_a);
        crate::game::layouts::DActor::at(actor as usize).set_unk_340(spread_b);
        crate::game::layouts::DActor::at(actor as usize).set_unk_344(spread_b);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
        abi_call1!(0x800D_AE80, actor + DaLiftRemoconMain::OFFSET_RIDE_CTR);

        let variant = (flags >> 4) & 3;
        DaRemoconBalance::at(actor).set_variant(variant);
        if variant == 0 {
            DaRemoconBalance::at(actor).set_required_rider_count(1);
        } else if variant == 1 {
            DaRemoconBalance::at(actor).set_required_rider_count(platform::read_u32(0x8042_9CA0) as u8);
        }
        DaRemoconBalance::at(actor).set_unk_662(0);
        DaRemoconBalance::at(actor).set_unk_62c((flags >> 8) & 1);

        call_u32x9(
            0x800D_F860,
            (actor + DaRemoconBalance::OFFSET_POSE_LATCHED) as u32,
            0x40,
            0x20,
            2,
            0x800,
            0,
            0,
            8,
            0x80,
        );

        let target = crate::platform::in_frame(crate::platform::rel(0x806C_FF90u32), || find_target_actor());
        // observed: the C writes `FUN_806cff90(iVar5)`, but its export prints
        // no arguments and looks up type 0x1CF globally.
        if target == 0 {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D4D0));
        } else {
            set_target_actor_806cff80(actor, target);
            crate::platform::in_frame(crate::platform::rel(0x806C_F350u32), || settle_attach_position(actor));
            crate::platform::in_frame(crate::platform::rel(0x806C_F250u32), || rebuild_rope_attachment(actor));
            if variant == 2 {
                vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D550));
            } else {
                vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D510));
            }
        }
        next_state = 1;
    }
    next_state
}

/// Builds the default transform and binds the first visible part at `+0x488`.
///
/// # Original
/// `FUN_806CEFC0`, `0x806CEFC0`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cefc0_FUN_806cefc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; model part `+0x488`, angle `+0x650`,
///   pitch `+0x104`, colour/scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a 60-byte transform from the actor position, adds the model angle
/// `0x800DF890(+0x5D8)` to `+0x650`, writes the X and Z angles, then copies the
/// transform and the colour vector into the part adapter.
///
/// # Safety
/// `actor` must be live and the part adapter constructed.
///
/// # Confidence
/// high - the transform sequence and the two angle writes are explicit.
pub unsafe fn place_visible_part(actor: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        transform.as_mut_ptr() as u32,
    );

    let mut angle_x = crate::platform::GuestLocal::new( [(abi_call1!(0x800D_F890, actor + DaRemoconBalance::OFFSET_POSE_LATCHED) as u16)
        .wrapping_add(DaRemoconBalance::at(actor).sway_angle() as u16)]);
    abi_call2!(
        0x8016_ECB0,
        transform.as_mut_ptr() as u32,
        angle_x.as_mut_ptr() as u32
    );
    let mut angle_z = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(
        0x8016_EEF0,
        transform.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, actor + DaRemoconBalance::OFFSET_VISIBLE_PART, transform.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + DaRemoconBalance::OFFSET_VISIBLE_PART, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaRemoconBalance::OFFSET_VISIBLE_PART, 0);
}

/// Places the second visible part at `+0x4C8` between the actor and its target.
///
/// # Original
/// `FUN_806CF060`, `0x806CF060`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf060_FUN_806cf060.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; target selector `+0x5EC`, part `+0x4C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When target `0x80162D00(+0x5EC)` is nonzero, builds the mixed position
/// (actor X/Z, target Y), converts it with `0x80064AF0`/`0x801C0BD0`, writes
/// the three angles and copies the transform plus `+0xDC` into the part
/// adapter.
///
/// # Safety
/// `actor` must be live; the target pointer must be `0` or a live actor.
///
/// # Confidence
/// high - the mixed X/Y/Z sources and the three angle writes are explicit.
pub unsafe fn place_box_part(actor: usize) {
    let target = abi_call1!(0x8016_2D00, DaRemoconBalance::at(actor).target_id()) as usize;
    if target != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
            DBaseActor::at(target).pos().y(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1
        );

        let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            transform.as_mut_ptr() as u32,
        );
        abi_call2!(
            0x8016_EDD0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(1) as *mut u16) as u32
        );
        abi_call2!(
            0x8016_ECB0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(0) as *mut u16) as u32
        );
        abi_call2!(
            0x8016_EEF0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(2) as *mut u16) as u32
        );

        abi_call2!(0x8016_A170, actor + DaRemoconBalance::OFFSET_BOX_PART, transform.as_mut_ptr() as u32);
        abi_call2!(0x8016_A150, actor + DaRemoconBalance::OFFSET_BOX_PART, actor + DBaseActor::OFFSET_SCALE);
        abi_call2!(0x8016_A1A0, actor + DaRemoconBalance::OFFSET_BOX_PART, 0);
    }
}

/// Places the third visible part at `+0x508` from the cached scale block.
///
/// # Original
/// `FUN_806CF160`, `0x806CF160`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf160_FUN_806cf160.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; position `+0x5FC..+0x604`, scale
///   `+0x634`, part `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a transform from `+0x5FC..+0x604`, converts the angles with
/// `0x80064AF0`, writes X/Y/Z, and copies the transform and the scale vector
/// `{0x807CB44C, +0x634, 0x807CB44C}` into the part adapter.
///
/// # Safety
/// `actor` must be live and the part adapter constructed.
///
/// # Confidence
/// high - the vectors, angle order and three copies are explicit.
pub unsafe fn place_line_part(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DaRemoconBalance::at(actor).attach_x(),
        DaRemoconBalance::at(actor).attach_y(),
        DaRemoconBalance::at(actor).attach_z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    // observed: the C keeps local_50 = +0x634 between the two colour words,
    // forming the three-float scale vector passed to 0x8016A150 below.
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        DaRemoconBalance::at(actor).attach_scale(),
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );

    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        transform.as_mut_ptr() as u32,
    );
    abi_call2!(
        0x8016_EDD0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(1) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_ECB0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(0) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_EEF0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(2) as *mut u16) as u32
    );

    abi_call2!(0x8016_A170, actor + DaRemoconBalance::OFFSET_LINE_PART, transform.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + DaRemoconBalance::OFFSET_LINE_PART, scale.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, actor + DaRemoconBalance::OFFSET_LINE_PART, 0);
}

/// Rebuilds the visible rope/cart attachment at `+0x50C`.
///
/// # Original
/// `FUN_806CF250`, `0x806CF250`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf250_FUN_806cf250.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; source object `+0x50C`, scale `+0x634`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Checks the source against the type descriptor `0x802F8FF0` with virtual
/// slot `+0x08`, builds an NW4R scene adapter with `0x8025C660`, resolves the
/// draw node through `0x8025C420`/`0x8023CC90`, enables it with `0x801C7100`,
/// and places the scaled node with `0x8025C470`/`0x801C0C60`/`0x8023CFA0`.
///
/// # Safety
/// `actor` must be live; the source object, if any, must expose the tested
/// virtual.
///
/// # Confidence
/// medium - the call sequence is explicit, but the overlapping C locals
/// (`local_80`/`local_84`, `auStack_48` and `auStack_78`) are reconstructed as
/// separate word buffers.
pub unsafe fn rebuild_rope_attachment(actor: usize) {
    let mut descriptor = crate::platform::GuestLocal::new( [0x802F_8FF0u32]);
    let mut source = DaRemoconBalance::at(actor).rope_source() as usize;
    let mut matches = false;
    if source != 0 {
        if vmethod1(source, 0x08, descriptor.as_mut_ptr() as u32) != 0 {
            matches = true;
        }
    }
    if !matches {
        source = 0;
    }

    let mut adapter = crate::platform::GuestLocal::new( [0u32; 15]);
    abi_call3!(0x8025_C660, adapter.as_mut_ptr() as u32, source, 0);
    let mut draw_node = crate::platform::GuestLocal::new( [0u32; 2]);
    draw_node[0] = abi_call2!(0x8025_C420, adapter.as_mut_ptr() as u32, 0);
    let node = abi_call2!(0x8023_CC90, draw_node.as_mut_ptr() as u32, 0);
    abi_call3!(0x801C_7100, node, 1, 1);

    let mut scale_node = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, adapter.as_mut_ptr() as u32, 0));
    let mut vector = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        DaRemoconBalance::at(actor).attach_scale(),
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        vector.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (scale_node.as_mut_ptr() as *mut u32) as u32,
        0,
        vector.as_mut_ptr() as u32
    );
}

/// Computes the settled attach position and scale from the current target.
///
/// # Original
/// `FUN_806CF350`, `0x806CF350`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf350_FUN_806cf350.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; target selector `+0x5EC`, output
///   `+0x5FC..+0x604` and scale `+0x634`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the actor X into `+0x5FC`, offsets Y by the target's Y distance times
/// a constant and Z by a constant, and writes `+0x634` as the distance times
/// another constant.
///
/// # Safety
/// `actor` must be live; the target pointer must be `0` or a live actor.
///
/// # Confidence
/// high - the three constants, the absolute difference and the four stores are
/// explicit.
pub unsafe fn settle_attach_position(actor: usize) {
    let target = abi_call1!(0x8016_2D00, DaRemoconBalance::at(actor).target_id()) as usize;
    let mut distance = platform::read_f32(crate::platform::rel(0x807C_B470));
    if target != 0 {
        distance = (crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - DBaseActor::at(target).pos().y()).abs();
    }
    let offset = platform::read_f32(crate::platform::rel(0x807C_B474)) * distance;
    let scale = distance * platform::read_f32(crate::platform::rel(0x807C_B478));
    let height = crate::game::layouts::DBaseActor::at(actor as usize).pos().z() - platform::read_f32(crate::platform::rel(0x807C_B468));

    DaRemoconBalance::at(actor).set_attach_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
    DaRemoconBalance::at(actor).set_attach_y(platform::fadds(
        DBaseActor::at(actor).pos().y() as f64,
        offset as f64,
    ));
    DaRemoconBalance::at(actor).set_attach_z(height);
    DaRemoconBalance::at(actor).set_attach_scale(scale);
}

/// Spawns the `Wm_en_burst_s` burst effect at the actor.
///
/// # Original
/// `FUN_806CF6A0`, `0x806CF6A0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf6a0_FUN_806cf6a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; effect origin `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016C890` with the effect name `0x807FA5FC` and a three-word
/// position whose Z comes from `0x807CB488`.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the string, position words and five arguments are explicit.
pub unsafe fn spawn_burst_effect(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_B488)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_A5FCu32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Tweens the rider index and starts or finishes the two attached animations.
///
/// # Original
/// `FUN_806CF700`, `0x806CF700`, 380 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf700_FUN_806cf700.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; rider byte `+0x430`, previous index
///   `+0x614`, animation control `+0x57C`/`+0x60C`, part `+0x488`, layout
///   `+0x548`, animation blocks `+0x580`/`+0x5AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the rider player through `0x8005F900` and its count at `+0x14D4`,
/// starts or stops the
/// two animations with `0x80166EF0`, advances the visible part and clears the
/// animation control word when `0x80169020` reports completion.
///
/// # Safety
/// `actor` must be live and the animation blocks constructed.
///
/// # Confidence
/// medium - the control flow is explicit; `0x8005F900` prints no argument in
/// this C file, so the actor's `+0x430` rider byte is inferred as the slot.
pub unsafe fn update_attach_anim(actor: usize) {
    let rider = DaLiftRemoconMain::at(actor).rider_slot();
    let mut count = 0u32;
    if rider != -1 {
        // observed: the C drops the index argument of 0x8005F900. The same
        // routine is called with a slot index in 0x806517C0; here the actor's
        // rider byte is the only candidate.
        let player = abi_call1!(0x8005_F900, rider as i32 as u32) as usize;
        let raw = DaPlBase::at(player).unk_14d4() as u8 as i8;
        count = raw.wrapping_add(1) as u32;
    }

    let previous = DaRemoconBalance::at(actor).rider_count_prev();
    if previous as i32 != count as i32 {
        if previous == 0 {
            DaRemoconBalance::at(actor).set_attach_anim_control(1);
            DaRemoconBalance::at(actor).set_attach_anim_phase(1);
            crate::platform::in_frame(crate::platform::rel(0x806C_F6A0u32), || spawn_burst_effect(actor));
        } else if count == 0 {
            DaRemoconBalance::at(actor).set_attach_anim_control(3);
            DaRemoconBalance::at(actor).set_attach_anim_phase(2);
            crate::platform::in_frame(crate::platform::rel(0x806C_F6A0u32), || spawn_burst_effect(actor));
        }
    }

    if DaRemoconBalance::at(actor).attach_anim_phase() != 2 {
        // observed: `CONCAT44(0x43300000, count ^ 0x80000000)` minus the double
        // at 0x807CB480 is the compiler's unsigned-int-to-double conversion.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
            - read_f64(crate::platform::rel(0x807C_B480));
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK) as u32, 0);
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK) as u32, 0);
    }
    DaRemoconBalance::at(actor).set_rider_count_prev((count as u8) as i8);

    if DaRemoconBalance::at(actor).attach_anim_phase() != 0 {
        vmethod0(actor + DaRemoconBalance::OFFSET_VISIBLE_PART, 0x1C);
        if abi_call1!(0x8016_9020, actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM) != 0 {
            if DaRemoconBalance::at(actor).attach_anim_phase() == 2 {
                let home = platform::read_f32(crate::platform::rel(0x807C_B450));
                call_f32_u32x2(0x8016_6EF0, home, (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK) as u32, 0);
                call_f32_u32x2(0x8016_6EF0, home, (actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK) as u32, 0);
            }
            DaRemoconBalance::at(actor).set_attach_anim_phase(0);
        }
    }
}

/// Loads `g3d/remo_lift_up.brres` and binds its three parts.
///
/// # Original
/// `FUN_806CF880`, `0x806CF880`, 676 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf880_FUN_806cf880.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it (then `addi r3,r3,0x468`) is the actor,
///   and the epilogue `bl` was passed a literal `0` that never existed.
///
/// # Arguments
/// - `actor`: the `remo_lift_up` actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource accessor `+0x468`, loads the BRRES
/// (`0x807FA60C`) with the `remo_lift_up` name `0x807FA624`, builds the visible
/// part `+0x488` plus animation `+0x548`, the box part `+0x4C8` plus animation
/// `+0x5AC`, and the line part `+0x508`. The `change_mark` pane is
/// `0x807FA634`, the box pane `0x807FA640` and the line pane `0x807FA654`.
///
/// # Safety
/// `actor` must be live and the resource system initialised.
///
/// # Confidence
/// medium - every model name and call is explicit, but the overlapping C locals
/// (`local_2C`/`local_30` and `local_34`/`local_38`) are reconstructed as
/// adjacent word pairs.
pub unsafe fn load_model_parts(actor: usize) {

    abi_call5!(
        0x8006_90C0,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_A624u32),
        crate::platform::rel(0x807F_A60Cu32)
    );
    DaRemoconBalance::at(actor).set_brres_holder(holder);

    let model = abi_call2!(0x8023_9E30, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A624u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRemoconBalance::OFFSET_VISIBLE_PART,
        model_slot.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRemoconBalance::OFFSET_VISIBLE_PART);
    abi_call2!(0x8016_A000, actor + DaRemoconBalance::OFFSET_VISIBLE_PART, actor + DaRemoconBalance::OFFSET_VISIBLE_PART_LINK);

    let mark = abi_call2!(0x8023_A0B0, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A634u32));
    // observed: `&local_2C` and `&local_30` overlap in the C; the two words
    // visible at each pointer are reconstructed as [model, model] and
    // [mark, model].
    let mut model_pair = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_pair = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM,
        model_pair.as_mut_ptr() as u32,
        mark_pair.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0
    );
    let mut mark_slot = crate::platform::GuestLocal::new( [mark]);
    abi_call4!(
        0x8016_51F0,
        actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM,
        actor + DaRemoconBalance::OFFSET_VISIBLE_PART,
        mark_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        (actor + DaRemoconBalance::OFFSET_VISIBLE_PART) as u32,
        (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM) as u32,
    );

    let animated = abi_call2!(0x8023_A200, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A624u32));
    let mut animated_pair = crate::platform::GuestLocal::new( [model, mark]);
    let mut animated_record = crate::platform::GuestLocal::new( [animated, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK,
        animated_pair.as_mut_ptr() as u32,
        animated_record.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0,
        1
    );
    let mut animated_slot = crate::platform::GuestLocal::new( [animated]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK,
        actor + DaRemoconBalance::OFFSET_VISIBLE_PART,
        animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DaRemoconBalance::OFFSET_VISIBLE_PART, 0x18, (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK) as u32);
    let home = platform::read_f32(crate::platform::rel(0x807C_B450));
    call_f32_u32x2(0x8016_6EF0, home, (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM_BLOCK) as u32, 0);

    let box_model = abi_call2!(0x8023_9E30, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A640u32));
    let mut box_slot = crate::platform::GuestLocal::new( [box_model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRemoconBalance::OFFSET_BOX_PART,
        box_slot.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRemoconBalance::OFFSET_BOX_PART);
    abi_call2!(0x8016_A000, actor + DaRemoconBalance::OFFSET_BOX_PART, actor + DaRemoconBalance::OFFSET_BOX_PART_LINK);

    let box_animated = abi_call2!(0x8023_A200, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A640u32));
    let mut box_pair = crate::platform::GuestLocal::new( [box_model, box_model]);
    let mut box_record = crate::platform::GuestLocal::new( [box_animated, box_model]);
    abi_call6!(
        0x8016_6830,
        actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK,
        box_pair.as_mut_ptr() as u32,
        box_record.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0,
        1
    );
    let mut box_animated_slot = crate::platform::GuestLocal::new( [box_animated]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK,
        actor + DaRemoconBalance::OFFSET_BOX_PART,
        box_animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DaRemoconBalance::OFFSET_BOX_PART, 0x18, (actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK) as u32);
    call_f32_u32x2(0x8016_6EF0, home, (actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + DaRemoconBalance::OFFSET_BOX_ANIM_BLOCK) as u32, 0);

    let line_model = abi_call2!(0x8023_9E30, actor + DaRemoconBalance::OFFSET_BRRES_HOLDER, crate::platform::rel(0x807F_A654u32));
    let mut line_slot = crate::platform::GuestLocal::new( [line_model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRemoconBalance::OFFSET_LINE_PART,
        line_slot.as_mut_ptr() as u32,
        actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRemoconBalance::OFFSET_LINE_PART);
    abi_call1!(0x8006_90E0, actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR);
}

/// Collects which player slots still occupy the `remo_lift_up` actor.
///
/// # Original
/// `FUN_806CFD00`, `0x806CFD00`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cfd00_FUN_806cfd00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; rider list `+0x3E0`, slot words
///   `+0x618/+0x61C` per pair, height record `+0x5D8`/`+0x5E6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the rider list, marks the rider index reported by the entity's
/// virtual `+0x6C`, then compares the six-word slot array with the two actor
/// pairs and copies `+0x5E6` to `+0x5D8` when any pair changed.
///
/// # Safety
/// `actor` must be live; each list entity must expose the `+0x60` sub-object
/// with a valid virtual `+0x6C`.
///
/// # Confidence
/// medium - the C's `local_28[6]` overlaps the two pair reads; the Rust models
/// it as a six-word array and documents the reconstruction.
pub unsafe fn collect_rider_slots(actor: usize) {
    // observed: local_28 is a six-word array in the C; only [0..3] are cleared
    // explicitly and [2..5] are read back by the loop below. All six are
    // cleared here so no uninitialised word is read.
    let mut slots = [0i32; 6];

    let mut entry = DaLiftRemoconMain::at(actor).rider_list_head() as usize;
    while entry != 0 {
        let entity = DaRemoconBalanceEntry::at(entry).unk_4() as usize;
        let status = DActor::at(entity).kind() as i8;
        if status == 1 || status == 2 {
            // observed: `lwz r12,0x60(r3)` with r3 = the entity: its own
            // virtual `+0x6C` (vtable at `+0x60`), receiver the entity.
            let index = platform::read_u8(actor_method0(entity, 0x6C) as usize) as i8;
            if index != -1 {
                let index = index as usize;
                if index < slots.len() {
                    slots[index] = 1;
                }
            }
        }
        entry = DaRemoconBalanceEntry::at(entry).unk_c() as usize;
    }

    let mut changed = false;
    for pair in 0..2usize {
        let base = pair * 2;
        let slot_address = actor + DaRemoconBalance::OFFSET_RIDERS_SEEN + pair * 8;
        let next_a = slots[base];
        let next_b = slots[base + 1];

        if ActUnkCollectRiderSlotsSlotAddress::at(slot_address as usize).unk_0() == 0 && next_a == 1 {
            changed = true;
        }
        if ActUnkCollectRiderSlotsSlotAddress::at(slot_address as usize).unk_0() == 1 && next_a == 0 {
            changed = true;
        }
        ActUnkCollectRiderSlotsSlotAddress::at(slot_address as usize).set_unk_0(next_a);

        if DaRemoconBalanceSlotAddress::at(slot_address as usize).unk_4() == 0 && next_b == 1 {
            changed = true;
        }
        if DaRemoconBalanceSlotAddress::at(slot_address as usize).unk_4() == 1 && next_b == 0 {
            changed = true;
        }
        DaRemoconBalanceSlotAddress::at(slot_address as usize).set_unk_4(next_b);
    }

    if changed {
        DaRemoconBalance::at(actor).set_pose_latched(DaRemoconBalance::at(actor).pose_target());
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ceac0` at `0x806CEAC0` (64 bytes)
/// - Symbol: `daRemoconBalance_c::nodeCallbackA_c::~nodeCallbackA_c()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ceac0_FUN_806ceac0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn da_remocon_balance_c_node_callback_a_node_callback_a_c(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ceb00` at `0x806CEB00` (64 bytes)
/// - Symbol: `daRemoconBalance_c::nodeCallbackB_c::~nodeCallbackB_c()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ceb00_FUN_806ceb00.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn da_remocon_balance_c_node_callback_b_node_callback_b_c(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Counts the live state-`1`/`2` children of an actor and accumulates their
/// status bits into a caller word.
///
/// # Original
/// - Ghidra: `FUN_806cfb30` at `0x806CFB30` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cfb30_FUN_806cfb30.c`
///
/// The export declares the body `void` and loses both arguments because the
/// prologue goes through `0x802DCD74` (`_savegpr_26`). The raw words show
/// `mr r27,r3` / `mr r28,r4` and `stw r30,0x0(r4)` immediately afterwards, so
/// `r3` is `this` and `r4` is the out word. The trailing `0x802DCDC0` is
/// `_restgpr_26`; it preserves `r3`, which the body sets to the counter with
/// `mr r3,r30`. Neither helper is emitted. The walk mirrors the already
/// translated [`count_remo_xline_riders_806d3680`] (same `+0x3E0` chain, `+0x0C` next, `+0x04`
/// actor, `+0x38C` kind, `0x8006EF40(actor + 0x1EC, 0)` probe,
/// `0x800656C0(actor, slot, flag)` dispatch).
///
/// # Arguments
/// * `this` - owner actor; child chain head `+0x3E0`, sign byte `+0x665`,
///   reported slot byte `+0x430`.
/// * `out` - caller word written at entry with `0` and then OR-ed with `1`,
///   `2` and `4`.
///
/// # Returns
/// The number of children seen in kind `1` or `2`.
///
/// # Side effects
/// Writes `out`, conditionally writes `+0x459` and `+0x34A` of the kind-`3`
/// children and the kind-`0`/id-`0x19B` children, and calls `0x800656C0` with
/// the owner's slot byte.
///
/// # Safety
/// `this`, `out` and every node of the `+0x3E0` chain must be live.
///
/// # Confidence
/// high - the kind dispatch (`cmpli 1`/`2`/`3` then the `kind == 0` fall-back),
/// the three `rlwinm`-mask tests (`MB 30` = `0x2`, `MB 26` = `0x20`,
/// `MB 25` = `0x40`), the `rlwinm 25,31,31` sign test on `+0x665`, the id
/// ladder `0x85` / `0x193` / `0x191` / `0x3C` / `0x19B` and the
/// `+ 0x807CB45C (-92.0) < 0x807CB450 (0.0)` fold were all re-read from the
/// raw words; `0x800656C0`'s second argument is the `extsb`-widened byte.
pub unsafe fn scan_child_status(this: usize, out: usize) -> u32 {
    platform::write_u32(out, 0);

    let bias = platform::read_f32(crate::platform::rel(0x807C_B45C)); // -92.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_B450)); // 0.0
    let mut count = 0u32;
    let mut node = DaLiftRemoconMain::at(this).rider_list_head() as usize;

    while node != 0 {
        let actor = DaRemoconBalanceNode::at(node).unk_4() as usize;
        let kind = DaRemoconBalanceActor::at(actor).unk_38c();
        if kind == 1 || kind == 2 {
            count += 1;
            let flags = DaRemoconBalanceActor::at(actor).unk_10d4();
            if DaRemoconBalance::at(this).flash_flags() & 0x80 == 0 && flags & 0x2 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 1);
            }
            if flags & 0x20 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 2);
            }
            if flags & 0x40 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 4);
            }
        } else if kind == 3 {
            if abi_call2!(0x8006_EF40, actor + 0x1EC, 0) != 0 {
                let height = DaRemoconBalanceNode::at(node).unk_24() + bias;
                DaRemoconBalanceActor::at(actor).set_unk_459((height < zero) as u8);

                let id = DaRemoconBalanceActor::at(actor).unk_8();
                if id == 0x85 {
                    DaRemoconBalanceActor::at(actor).set_unk_34a(DaRemoconBalanceActor::at(actor).unk_34a() | 4);
                } else {
                    // observed: the C tests 0x193, then 0x191, then 0x3C.
                    let flag =
                        if id == 0x193 || id == 0x191 || id == 0x3C { 1 } else { 0 };
                    abi_call3!(
                        0x8006_56C0,
                        actor,
                        DaLiftRemoconMain::at(this).rider_slot() as i32 as u32,
                        flag
                    );
                }
            }
        } else if kind == 0
            && DaRemoconBalanceActor::at(actor).unk_8() == 0x19B
            && abi_call2!(0x8006_EF40, actor + 0x1EC, 0) != 0
        {
            DaRemoconBalanceActor::at(actor).set_unk_34a(DaRemoconBalanceActor::at(actor).unk_34a() | 4);
        }

        node = DaRemoconBalanceNode::at(node).unk_c() as usize;
    }

    count
}

/// Applies the offset of one model node (`body`, `tire_R`, `tire_L`) to a
/// transform handle.
///
/// # Original
/// - Ghidra: `FUN_806cf400` at `0x806CF400` (452 bytes)
/// - Symbol: `daRemoconBalance_c::nodeCallbackA_c::timingA(u32, nw4r::g3d::ChrAnmResult*, nw4r::g3d::ResMdl)`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cf400_FUN_806cf400.c`
///
/// # Arguments
/// * `this` - object whose `+4` word points at the configuration block that
///   holds the signed 16-bit angles at `+0x100`, `+0x102`, `+0x104` and `+0x656`.
/// * `_unused` - never read.
/// * `transform` - handle passed to the position accessors `0x80241710`
///   (read) and `0x80241AA0` (write).
/// * `model` - handle resolved through `0x8023B300` into a structure whose
///   `+8` word is an offset to the node name.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the model node position, adds an angle-derived delta to one component
/// and writes it back. `body` adjusts the second component, `tire_R`/`tire_L`
/// the first.
///
/// # Safety
/// `this+4` and the strings at `0x807FA5DC`/`0x807FA5E4`/`0x807FA5EC` must be
/// readable, and `transform` must be a live position handle.
///
/// # Confidence
/// high - the three node names, the offsets `0x100`/`0x102`/`0x104`/`0x656`,
/// the `-90`/`16384` angle-to-degree scaling (`(-90 * v) / 16384`, truncating
/// toward zero, with the sign of `v` flipped for `tire_L`) and the two
/// component slots are all literal. The `extsh`/`neg` pair at `0x806CF54C` is a
/// field-order quirk of the scratch decoder (`extsh r3,r0`, `neg r4,r3`); the
/// values used are the sign-extended halfword, not the pointer.
pub unsafe fn da_remocon_balance_c_node_callback_a_timing_a(this: usize, _unused: usize, transform: usize, model: usize) {
    // unknown: 0x8023B300 resolves the model handle; `+8` is the offset of the
    // resource name, or 0 when the handle has none.
    let node = abi_call1!(0x8023_B300, model) as usize;
    let offset = DaRemoconBalanceNode::at(node).unk_8() as usize;
    let name = if offset != 0 { node + offset } else { 0 };

    // unknown: 0x802E1AB4 is a string comparison; 0 means equal.
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5DCu32)) == 0 {
        let config = FBase::at(this).params() as usize;
        // observed: the original also loads the signed halfwords at `+0x100`
        // and `+0x102` into a stack record that is never read again.
        let angle = DaRemoconBalanceConfig::at(config).unk_104() as i32;
        // observed: `(-90 * angle) / 16384`, truncated toward zero, then
        // converted to f32 (the `0x43300000` magic-double pair).
        let delta = ((-90 * angle) / 16384) as f32;

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8024_1710, transform, position.as_mut_ptr() as u32);
        position[1] += delta;
        abi_call2!(0x8024_1AA0, transform, position.as_ptr() as u32);
    }

    // observed: the node name is re-read before the two tyre comparisons.
    let offset = DaRemoconBalanceNode::at(node).unk_8() as usize;
    let name = if offset != 0 { node + offset } else { 0 };
    let mut kind = 0u32;
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5E4u32)) == 0 {
        kind = 1;
    } else if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5ECu32)) == 0 {
        kind = 2;
    }

    if kind != 0 {
        let config = FBase::at(this).params() as usize;
        let raw = DaRemoconBalanceConfig::at(config).unk_656() as i32;
        // observed: `neg` + `extsh`, i.e. the 16-bit negation `tire_L` needs.
        let angle = if kind == 2 { (-raw) as i16 as i32 } else { raw };
        let delta = ((-90 * angle) / 16384) as f32;

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8024_1710, transform, position.as_mut_ptr() as u32);
        position[0] += delta;
        abi_call2!(0x8024_1AA0, transform, position.as_ptr() as u32);
    }
}


/// Constructs a `daRemoconBalance_c` (`0x668` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), installs the temporary class vtable `0x803073C0`,
/// initialises the resource holder at `+0x3D0`, then publishes the final
/// vtables `0x807FA668`, `0x807FA768` and `0x807FA750`, the self pointers at
/// `+0x458`/`+0x460`, and the embedded motion blocks at `+0x488`, `+0x4C8`,
/// `+0x508` and `+0x548`.
///
/// # Original
/// `FUN_806CE9A0`, `0x806CE9A0`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce9a0_FUN_806ce9a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls base and sub-object constructors, and writes the
/// object fields listed above.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name comes from the symbol map
/// (`daRemoconBalance_c_classInit`).
pub unsafe fn class_init_806ce9a0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x668) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, 0x8030_73C0);
        // unknown: 0x800DB130 initialises a resource/transform sub-object.
        abi_call1!(0x800D_B130, actor + DaLiftRemoconMain::OFFSET_RIDE_CTR);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_A668));
        DaRemoconBalance::at(actor).set_visible_part_link(crate::platform::rel(0x807F_A768));
        DaRemoconBalance::at(actor).set_visible_part_link_owner(actor as u32);
        DaRemoconBalance::at(actor).set_box_part_link(crate::platform::rel(0x807F_A750));
        DaRemoconBalance::at(actor).set_box_part_link_owner(actor as u32);
        abi_call1!(0x8006_9020, actor + DaRemoconBalance::OFFSET_RESOURCE_ACCESSOR);
        DaRemoconBalance::at(actor).set_brres_holder(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + DaRemoconBalance::OFFSET_VISIBLE_PART);
        abi_call1!(0x8016_9CD0, actor + DaRemoconBalance::OFFSET_BOX_PART);
        abi_call1!(0x8016_9CD0, actor + DaRemoconBalance::OFFSET_LINE_PART);
        // unknown: 0x80168D10 initialises a fixed six-word sub-object.
        abi_call1!(0x8016_8D10, actor + DaRemoconBalance::OFFSET_VISIBLE_ANIM);
        DaRemoconBalance::at(actor).set_visible_anim(crate::platform::rel(0x807E_3E98));
        DaRemoconBalance::at(actor).set_visible_anim_block(0x8032_95D8);
        DaRemoconBalance::at(actor).set_unk_584(0);
        DaRemoconBalance::at(actor).set_unk_588(0);
        abi_call1!(0x8016_A5E0, actor + 0x58C);
        DaRemoconBalance::at(actor).set_visible_anim_block(0x8032_9548);
        DaRemoconBalance::at(actor).set_unk_5a8(0);
        DaRemoconBalance::at(actor).set_box_anim_block(0x8032_95D8);
        DaRemoconBalance::at(actor).set_unk_5b0(0);
        DaRemoconBalance::at(actor).set_unk_5b4(0);
        abi_call1!(0x8016_A5E0, actor + 0x5B8);
        DaRemoconBalance::at(actor).set_box_anim_block(0x8032_9548);
        DaRemoconBalance::at(actor).set_unk_5d4(0);
    }
    actor
}

/// Stores a target actor pointer in `+0x5EC`.
///
/// # Original
/// `FUN_806CFF80`, `0x806CFF80`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cff80_FUN_806cff80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor.
/// * `target` - word to copy; the C's pointer type is `undefined4 *`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the first word of `target` to `actor + 0x5EC`.
///
/// # Safety
/// `target` must point to at least one readable word.
///
/// # Confidence
/// high - the single load/store is explicit.
pub unsafe fn set_target_actor_806cff80(actor: usize, target: usize) {
    DaRemoconBalance::at(actor).set_target_id(ActUnk806cfb30Target::at(target).unk_0());
}

/// Finds the actor of type `0x1CF` for the `remo_lift_up` attachment.
///
/// # Original
/// `FUN_806CFF90`, `0x806CFF90`, 56 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cff90_FUN_806cff90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The actor pointer, or `0`.
///
/// # Side effects
/// Calls the actor lookup `0x80162D50(0x1CF, 0)`.
///
/// # Safety
/// The actor manager must be initialised.
///
/// # Confidence
/// high - the type id and the null result are explicit.
pub unsafe fn find_target_actor() -> usize {
    let actor = abi_call2!(0x8016_2D50, 0x1CF, 0);
    if actor == 0 {
        0
    } else {
        actor as usize
    }
}

/// Reads the current target's height minus the actor's offset.
///
/// # Original
/// `FUN_806D0230`, `0x806D0230`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d0230_FUN_806d0230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; target selector `+0x5EC`.
/// * `out` - receives the target Y minus the constant at `0x807CB49C`.
///
/// # Returns
/// `1` when the target exists, `0` otherwise (and `out` is left untouched).
///
/// # Side effects
/// Writes one float through `out`.
///
/// # Safety
/// `out` must be valid whenever a target exists.
///
/// # Confidence
/// high - the null gate and the single subtraction are explicit.
pub unsafe fn get_target_height_offset(actor: usize, out: *mut f32) -> u32 {
    let target = abi_call1!(0x8016_2D00, DaRemoconBalance::at(actor).target_id()) as usize;
    if target != 0 {
        // observed: `stfs` through r4, a guest address.
        platform::write_f32(
            out as usize,
            DBaseActor::at(target).pos().y() - platform::read_f32(crate::platform::rel(0x807C_B49C)),
        );
        1
    } else {
        0
    }
}

/// Advances a two-phase timer between zero and a caller-supplied limit.
///
/// # Original
/// `FUN_806D0510`, `0x806D0510`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d0510_FUN_806d0510.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; enable word `+0x5E8`, timer `+0x650`,
///   direction byte `+0x664`.
/// * `step` - signed increment per tick.
/// * `limit` - positive end value of the up phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the timer/flag when `+0x5E8` is zero; otherwise adds `step` until
/// `limit`, then subtracts until zero.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both phases, the clamp and the early returns are explicit.
pub unsafe fn advance_sway(actor: usize, step: i16, limit: i32) {
    if DaRemoconBalance::at(actor).sway_enable() == 0 {
        DaRemoconBalance::at(actor).set_sway_angle((0) as i16);
        DaRemoconBalance::at(actor).set_sway_dir(0);
        return;
    }

    if DaRemoconBalance::at(actor).sway_dir() == 0 {
        let next = (DaRemoconBalance::at(actor).sway_angle()).wrapping_add(step);
        DaRemoconBalance::at(actor).set_sway_angle((next as u16) as i16);
        if (next as i32) < limit {
            return;
        }
        DaRemoconBalance::at(actor).set_sway_angle((limit as i16 as u16) as i16);
        DaRemoconBalance::at(actor).set_sway_dir(1);
        return;
    }

    let next = (DaRemoconBalance::at(actor).sway_angle()).wrapping_sub(step);
    DaRemoconBalance::at(actor).set_sway_angle((next as u16) as i16);
    if next > 0 {
        return;
    }
    DaRemoconBalance::at(actor).set_sway_angle((0) as i16);
    DaRemoconBalance::at(actor).set_sway_dir(0);
}

/// Gates the ride and plays the achievement sound once the slot is free.
///
/// # Original
/// `FUN_806D05C0`, `0x806D05C0`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d05c0_FUN_806d05c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; timer word `+0x608`, counter `+0x610`,
///   flag `+0x648`.
/// * `slot` - rider slot; `-1` means no rider.
///
/// # Returns
/// `1` when the gate is open, `0` when it is still closed.
///
/// # Side effects
/// When the gate is open and `slot != -1`, clears `+0x610`/`+0x648`, starts the
/// character animation `0x800B3750(slot, 0xC, 0x14)` and posts sound `0x2A7`
/// with `0x80198C30`.
///
/// # Safety
/// `actor` must be live and the sound system initialised.
///
/// # Confidence
/// high - the two gates, the sound constants and every store are explicit.
pub unsafe fn open_ride_gate(actor: usize, slot: i8) -> u32 {
    if DaRemoconBalance::at(actor).ride_gate_timer() != 0 && slot >= 0 {
        // 0x80043A30 gates the timer clear; r3 = actor, r4 = slot (extsb).
        if platform::call2(0x8004_3A30, actor as u32, slot as i32 as u32) != 0 {
            DaRemoconBalance::at(actor).set_ride_gate_timer(0);
        }
    }

    if DaRemoconBalance::at(actor).ride_gate_timer() == 0 {
        if slot != -1 {
            DaRemoconBalance::at(actor).set_ride_tick_count((0) as i32);
            abi_call3!(0x800B_3750, slot as i32 as u32, 0x0C, 0x14);
            DaRemoconBalance::at(actor).set_achievement_pending(0);
            let handle = abi_call1!(0x8006_9530, slot as i32 as u32);
            let sound = platform::read_u32(0x8042_9D60);
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                sound,
                0x2A7,
                position.as_mut_ptr() as u32,
                handle
            );
        }
        1
    } else {
        0
    }
}

/// Starts the achievement effect, then runs [`spawn_slot_effect`].
///
/// # Original
/// `FUN_806D06A0`, `0x806D06A0`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d06a0_FUN_806d06a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; rider byte `+0x430`, flag `+0x648`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x648`, posts sound `0x2A6` with `0x80198C30`, and calls
/// [`spawn_slot_effect`].
///
/// # Safety
/// `actor` must be live and the sound system initialised.
///
/// # Confidence
/// medium - the sound sequence is explicit.
pub unsafe fn start_achievement(actor: usize) {
    DaRemoconBalance::at(actor).set_achievement_pending(1);
    let slot = DaLiftRemoconMain::at(actor).rider_slot();
    let handle = abi_call1!(0x8006_9530, slot as i32 as u32);
    let sound = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x2A6,
        position.as_mut_ptr() as u32,
        handle
    );
    // partial: 0x806D0590 decodes to halt_baddata in the export.
    abi_call1!(crate::platform::rel(0x806D_0590), actor);
}

/// Counts two ticks after the achievement, then releases the rider pose.
///
/// # Original
/// `FUN_806D0720`, `0x806D0720`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d0720_FUN_806d0720.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; counter `+0x610`, rider byte `+0x430`,
///   flag `+0x648`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments `+0x610`; after the second tick calls
/// `0x800B3720(slot, 0xC, 0)`, clears `+0x648` and pins the counter at `2`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the counter, the comparison and the three writes are explicit.
pub unsafe fn tick_achievement(actor: usize) {
    let next = DaRemoconBalance::at(actor).ride_tick_count() + 1;
    DaRemoconBalance::at(actor).set_ride_tick_count(next);
    if next > 1 {
        abi_call3!(
            0x800B_3720,
            DaLiftRemoconMain::at(actor).rider_slot() as i32 as u32,
            0x0C,
            0
        );
        DaRemoconBalance::at(actor).set_achievement_pending(0);
        DaRemoconBalance::at(actor).set_ride_tick_count((2) as i32);
    }
}

/// Retargets the lift to a newly spawned `0x1CF` actor and picks its state.
///
/// # Original
/// `FUN_806D0820`, `0x806D0820`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d0820_FUN_806d0820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; variant `+0x63C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When [`find_target_actor`] finds a target, stores it with [`set_target_actor_806cff80`] and
/// switches to `0x8082D550` (variant 2) or `0x8082D510`.
///
/// # Safety
/// `actor` must be live and the actor manager initialised.
///
/// # Confidence
/// high - both paths and the two state objects are explicit.
pub unsafe fn retarget_to_target(actor: usize) {
    let target = crate::platform::in_frame(crate::platform::rel(0x806C_FF90u32), || find_target_actor());
    if target != 0 {
        set_target_actor_806cff80(actor, target);
        if DaRemoconBalance::at(actor).variant() == 2 {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D550));
        } else {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D510));
        }
    }
}

// ---------------------------------------------------------------------------
// `remo_lift` / `remo_lift_line` lifts and their BRRES loaders
// (0x806D12F0..0x806E9E90)
// ---------------------------------------------------------------------------
//
// `remo_lift` and `remo_lift_line` are rope/line lift actors. The first owns a
// `0x560`-byte object and loads `g3d/remo_lift.brres`; the second owns a
// `0x650`-byte object and loads `g3d/remo_lift_line.brres`. Both reuse the same
// NW4R model/clip binding sequence as the wave-27 `remo_lift_up` actor. The
// remaining bodies load single-pane lift models (`lift_suisha`, `lift_tenbin`,
// `lift_kinoko_yoko`, `lift_spin_kinoko`, the `lift_zen_*` family,
// `cube_kinoko` and `block_light`).

/// Releases one `remo_lift` actor and optionally frees its storage.
///
/// # Original
/// `FUN_806D12F0`, `0x806D12F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d12f0_FUN_806d12f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the object storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`. Both are the established destructor/free helpers used by the
/// other registered actors in this module.
///
/// # Safety
/// `actor` must be a live object of this family; `free` must reflect whether
/// the allocation is heap-owned.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn release_remo_lift(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Returns a clamped angle derived from the byte at `+0x430`.
///
/// The signed byte is floored at `0`, then `0x800B3980(f1, f2, value)` is called
/// with the two floats at `0x807CB40C`/`0x807CB410`. The 16-bit result is
/// clamped to `[-1280, 1280]`.
///
/// # Original
/// - Ghidra: `FUN_806cfe60` at `0x806CFE60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cfe60_FUN_806cfe60.c`
///
/// # Arguments
/// * `this` - actor with the signed step byte at `+0x430`.
///
/// # Returns
/// The clamped 16-bit value, sign-extended into `u32`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the floor, the constant pair, the call and both clamp bounds are
/// literal; `0x800B3980`'s scale contract is inferred.
pub unsafe fn pose_angle_from_slot(this: usize) -> u32 {
    let signed = DaLiftRemoconMain::at(this).rider_slot();
    let value = if signed < 0 { 0i32 } else { signed as i32 };
    let table = crate::platform::rel(0x807C_B408usize);
    let result = call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(table + 4),
        platform::read_f32(table + 8),
        value as u32,
    );
    let narrowed = result as u16 as i16 as i32;
    if narrowed < -0x500 {
        (-0x500i32) as u32
    } else if narrowed > 0x500 {
        0x500u32
    } else {
        result
    }
}

/// Ages the flash timer and returns its high flag.
///
/// When bit 0 of `flags` is set, the timer at `+0x663` restarts at `0x78` and
/// bit 7 of `+0x665` is set. A non-zero timer is decremented; when it reaches
/// zero, bit 7 of `+0x665` is cleared. The return value is that bit.
///
/// # Original
/// - Ghidra: `FUN_806cfed0` at `0x806CFED0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cfed0_FUN_806cfed0.c`
///
/// # Arguments
/// * `this` - actor: timer `+0x663`, flag byte `+0x665`.
/// * `flags` - only bit 0 is read.
///
/// # Returns
/// `1` while bit 7 of `+0x665` is set, else `0`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three stores, the decrement and both bit operations are literal.
pub unsafe fn tick_flash_timer(this: usize, flags: u32) -> u8 {
    if flags & 1 != 0 {
        DaRemoconBalance::at(this).set_flash_timer(0x78);
        DaRemoconBalance::at(this).set_flash_flags(DaRemoconBalance::at(this).flash_flags() | 0x80);
    }
    let timer = DaRemoconBalance::at(this).flash_timer();
    if timer != 0 {
        let next = timer.wrapping_sub(1);
        DaRemoconBalance::at(this).set_flash_timer(next);
        if next == 0 {
            DaRemoconBalance::at(this).set_flash_flags(DaRemoconBalance::at(this).flash_flags() & 0x7F);
        }
    }
    (DaRemoconBalance::at(this).flash_flags() >> 7) & 1
}

/// Advances the halfword at `+0x104` through `0x8015F2E0` while the timer runs.
///
/// The current `i16` is copied to a ten-halfword stack buffer; while
/// `*(u8*)(this+0x663) < 0x3C` the buffer is passed to
/// `0x8015F2E0(buffer, param, 1, 0x80)`. The (possibly updated) value is
/// written back and returned.
///
/// # Original
/// - Ghidra: `FUN_806cff20` at `0x806CFF20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cff20_FUN_806cff20.c`
///
/// # Arguments
/// * `this` - actor: angle at `+0x104`, timer at `+0x663`.
/// * `param` - second argument of `0x8015F2E0`.
///
/// # Returns
/// The updated halfword, sign-extended.
///
/// # Safety
/// `this` must be live and `0x8015F2E0` must accept a two-byte record.
///
/// # Confidence
/// medium - the load, guard, call and store are literal; the callee's contract
/// is `// unknown:`.
pub unsafe fn advance_pitch(this: usize, param: u32) -> i32 {
    let mut buffer = crate::platform::GuestLocal::new( [0i16; 10]); // observed: `short local_18[10]`
    buffer[0] = DBaseActor::at(this).angle().z();
    if DaRemoconBalance::at(this).flash_timer() < 0x3C {
        abi_call4!(
            0x8015_F2E0,
            buffer.as_mut_ptr() as u32,
            param,
            1u32,
            0x80u32
        );
    }
    DBaseActor::at(this).angle().set_z((buffer[0] as u16) as i16);
    buffer[0] as i32
}

/// Per-frame `execute` of the `remo_lift_up` lift.
///
/// Reads the four-slot rider mask and the `0x806CFB30` flag word, keeps the
/// rider slot `+0x430` in sync with them, republishes the rider pose, drives the
/// horizontal lean `+0xE8` toward the pose-derived target and, while no rider is
/// aboard, runs the four-state settle machine that moves the lift body `+0xB0`
/// onto the target height `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_806d09b0` at `0x806D09B0` (1,508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d09b0_FUN_806d09b0.c`
///
/// # Arguments
/// * `this` - `remo_lift_up` actor; the field map is in
///   `docs/SPEC_WAVE142_BASES.md` (`+0x430` slot, `+0x5EC` target selector,
///   `+0x608` ride gate, `+0x628..+0x665` lift state block).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the rider slot, the ride gate, the lean velocity `+0xE8`, the lift
/// height `+0xB0`, the two `+0x5D8`/`+0x65A` pose words, the `0x2B0`/`0x2B1`
/// sounds and the `0x2A6` achievement sound through `0x806D06A0`. Runs the
/// shared `0x806D0780` tail on both paths.
///
/// # Safety
/// `this` must be a live lift actor and `0x800441E0`'s rider table must be
/// initialised. `0x80162D00` is dereferenced without a null guard, exactly as
/// the C does.
///
/// # Confidence
/// medium - every branch, store and constant is literal; the flag bits written
/// by `0x806CFB30` are named from their consumers and `0x806D0780` is claimed by
/// address only.
pub unsafe fn execute_806d09b0(this: usize) {
    let mut rider_out = crate::platform::GuestLocal::new( [0u8; 4]); // observed: `char local_88[4]`
    let mut flags = crate::platform::GuestLocal::<u32>::new( 0u32); // observed: `uint local_84`
    let mut target_position = [0u32; 3]; // observed: `local_68/64/60`

    let mask = abi_call2!(0x8004_41E0, this, rider_out.as_mut_ptr()) as u8;
    abi_call2!(crate::platform::rel(0x806C_FB30), this, (flags.as_mut_ptr() as *mut u32) as u32);

    let mut slot = DaLiftRemoconMain::at(this).rider_slot();
    if mask == 0 {
        if crate::platform::in_frame(crate::platform::rel(0x806D_05C0u32), || open_ride_gate(this, slot)) != 0 {
            DaLiftRemoconMain::at(this).set_rider_slot((0xFF as u8) as i8);
            slot = -1;
        }
    } else {
        // observed: the C reads the mask table before testing `slot != -1`, so a
        // -1 slot indexes one byte below the table (0x807CB4A7, which is 0).
        let slot_bit = platform::read_u8((crate::platform::rel(0x807C_B4A8i64) + slot as i64) as u32 as usize);
        if (mask & slot_bit) == 0 && slot != -1 && crate::platform::in_frame(crate::platform::rel(0x806D_05C0u32), || open_ride_gate(this, slot)) != 0 {
            DaLiftRemoconMain::at(this).set_rider_slot((0xFF as u8) as i8);
            slot = -1;
        }
        if slot < 0 {
            DaLiftRemoconMain::at(this).set_rider_slot((rider_out[0]) as i8);
            slot = rider_out[0] as i8;
            if slot >= 0 {
                crate::platform::in_frame(crate::platform::rel(0x806D_06A0u32), || start_achievement(this)); // achievement sound 0x2A6
            }
        }
        if slot == rider_out[0] as i8 {
            DaRemoconBalance::at(this).set_ride_gate_timer(1);
        }
    }

    if slot < 0 {
        // Settle path: the lift has no rider.
        crate::platform::in_frame(crate::platform::rel(0x806C_FF20u32), || advance_pitch(this, 0));
        DaRemoconBalance::at(this).set_flash_timer(0);
        DaRemoconBalance::at(this).set_flash_flags(DaRemoconBalance::at(this).flash_flags() & 0x7F);
        DaRemoconBalance::at(this).set_contact_hit(0);
        if DaRemoconBalance::at(this).ride_active() != 0 {
            let state = DaRemoconBalance::at(this).settle_phase();
            if state == 0 {
                let target = abi_call1!(0x8016_2D00, DaRemoconBalance::at(this).target_id()) as usize;
                target_position[0] = DBaseActor::at(target).pos().x().to_bits();
                target_position[1] = DBaseActor::at(target).pos().y().to_bits();
                target_position[2] = DBaseActor::at(target).pos().z().to_bits();
                // observed: f1 = the target's y (`lfs f1,0xB0(r3)` just before).
                call_f32_u32x2(crate::platform::rel(0x806C_FFD0), DBaseActor::at(target).pos().y(), this as u32, *flags);
                if DaRemoconBalance::at(this).pose_hold_timer() == 0 {
                    DaRemoconBalance::at(this).set_settle_phase(1);
                }
            } else if state == 1 {
                abi_call2!(crate::platform::rel(0x806D_0410), this, 0);
                let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
                let sound_object = platform::read_u32(0x8042_9D60);
                let sound_actor_id = ActUnk806cfb30::at(this).unk_0();
                abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
                abi_call5!(
                    0x8019_9390,
                    sound_object,
                    0x2B0,
                    sound_actor_id,
                    position.as_mut_ptr(),
                    0
                );
                advance_sway(this, 0x40, 0x180);
            } else if state == 2 {
                let current = DBaseActor::at(this).pos().y();
                let direction = (DaRemoconBalance::at(this).target_height() < current) as usize;
                let step = crate::game::layouts::Rel807CB4B0Record::at(crate::platform::rel(0x807C_B4B0)).entry(direction);
                let angle = crate::game::layouts::Rel807CB4B8Record::at(crate::platform::rel(0x807C_B4B8)).entry(direction) as i16;
                DBaseActor::at(this).speed().set_y(step);
                DBaseActor::at(this).pos().set_y(current + step);
                DaRemoconBalance::at(this).set_tire_angle(((DaRemoconBalance::at(this).tire_angle())
                        .wrapping_add(angle)) as i16);
                advance_sway(this, 0x40, 0x180);
                let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
                let sound_object = platform::read_u32(0x8042_9D60);
                let sound_actor_id = ActUnk806cfb30::at(this).unk_0();
                abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
                abi_call5!(
                    0x8019_9390,
                    sound_object,
                    0x2B0,
                    sound_actor_id,
                    position.as_mut_ptr(),
                    0
                );
                let reached = if direction == 0 {
                    DaRemoconBalance::at(this).target_height() < DBaseActor::at(this).pos().y()
                } else {
                    DBaseActor::at(this).pos().y() < DaRemoconBalance::at(this).target_height()
                };
                if reached {
                    ActUnk806cfb30::at(this).set_unk_b0(DaRemoconBalance::at(this).target_height());
                    DaRemoconBalance::at(this).set_settle_phase(4);
                    DaRemoconBalance::at(this).set_height_pending(0);
                    DaRemoconBalance::at(this).set_pose_latched(DaRemoconBalance::at(this).pose_target());
                }
            } else if state == 4 {
                abi_call2!(crate::platform::rel(0x806D_0410), this, 1);
                advance_sway(this, 4, 0xC0);
            }
        }
    } else {
        // Ride path: a rider is aboard.
        DaRemoconBalance::at(this).set_unk_628(10);
        DaRemoconBalance::at(this).set_ride_active(1);
        DaRemoconBalance::at(this).set_settle_phase(0);
        DaRemoconBalance::at(this).set_pose_hold_timer(0x1E);

        // observed: the two negations leave the unsigned 16-bit pose value that
        // the `0x43300000` conversion turns into `v`; 1280.0 is `0x500`.
        let inner = crate::platform::in_frame(crate::platform::rel(0x806C_FE60u32), || pose_angle_from_slot(this)) as u16 as i16;
        let wrapped = crate::platform::in_frame(crate::platform::rel(0x806C_FF20u32), || advance_pitch(this, (0i32 - inner as i32) as u32)) as u16 as i16;
        // observed 0x806D0AF4..0x806D0B08: `neg r0,r3` / `extsh r3,r0` / `xoris 0x8000`
        // against `43300000_80000000` - a signed 16-bit value, not a wrapped u32.
        let v = (0i32 - wrapped as i32) as i16 as i32 as f32;
        let target = v / 1280.0;
        let step = v * platform::read_f32(crate::platform::rel(0x807C_B418)) / 1280.0;
        DaRemoconBalance::at(this).set_previous_lean(DBaseActor::at(this).speed().x());

        if *flags & 2 == 0 {
            if *flags & 4 == 0 {
                let arrived = call_f32x2_u32(
                    0x8015_F470,
                    target,
                    step.abs(),
                    (this + DBaseActor::OFFSET_SPEED) as u32,
                );
                if arrived == 0 && step == platform::read_f32(crate::platform::rel(0x807C_B450)) {
                    call_f32x2_u32(
                        0x8015_F470,
                        target,
                        platform::read_f32(crate::platform::rel(0x807C_B4BC)),
                        (this + DBaseActor::OFFSET_SPEED) as u32,
                    );
                }
                DBaseActor::at(this).speed_target().set_x(platform::read_f32(crate::platform::rel(0x807C_B420)));
                let limit = platform::read_f32(crate::platform::rel(0x807C_B420));
                let mut lean = DBaseActor::at(this).speed().x();
                if lean > limit {
                    lean = limit;
                } else if lean < -limit {
                    lean = -limit;
                }
                DBaseActor::at(this).speed().set_x(lean);
            } else if target > platform::read_f32(crate::platform::rel(0x807C_B450)) {
                DBaseActor::at(this).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_B450)));
            }
        } else if target < platform::read_f32(crate::platform::rel(0x807C_B450)) {
            DBaseActor::at(this).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_B450)));
        }

        let previous_x = DBaseActor::at(this).pos().x();
        let lean = DBaseActor::at(this).speed().x();
        let moving = lean != platform::read_f32(crate::platform::rel(0x807C_B450));
        let new_x = previous_x + lean;
        DBaseActor::at(this).pos().set_x(new_x);
        if moving && new_x != DBaseActor::at(this).prev_pos().x() {
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            let sound_object = platform::read_u32(0x8042_9D60);
            let sound_actor_id = ActUnk806cfb30::at(this).unk_0();
            abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
            let scaled = (platform::read_f32(crate::platform::rel(0x807C_B4C0)) * lean) as i32 as i16;
            abi_call6!(
                0x8019_95A0,
                sound_object,
                0x2B1,
                sound_actor_id,
                position.as_mut_ptr(),
                scaled as i32 as u32,
                0
            );
        }

        let previous_lean = DaRemoconBalance::at(this).previous_lean();
        if (lean < platform::read_f32(crate::platform::rel(0x807C_B450))
            && previous_lean > platform::read_f32(crate::platform::rel(0x807C_B450)))
            || (lean > platform::read_f32(crate::platform::rel(0x807C_B450))
                && previous_lean < platform::read_f32(crate::platform::rel(0x807C_B450)))
        {
            crate::platform::in_frame(crate::platform::rel(0x806D_0720u32), || tick_achievement(this));
        }

        // observed: the C dereferences the 0x80162D00 result without a null
        // guard, so the three position reads are kept unconditional.
        let target_actor = abi_call1!(0x8016_2D00, DaRemoconBalance::at(this).target_id()) as usize;
        target_position[0] = DBaseActor::at(target_actor).pos().x().to_bits();
        target_position[1] = DBaseActor::at(target_actor).pos().y().to_bits();
        target_position[2] = DBaseActor::at(target_actor).pos().z().to_bits();
        let target_height = DBaseActor::at(target_actor).pos().y();
        let ground = DBaseActor::at(this).pos().y();
        DBaseActor::at(this).pos().set_y(target_height);
        let hit = abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);
        DBaseActor::at(this).pos().set_y(ground);
        call_f32_u32x2(crate::platform::rel(0x806C_FFD0), target_height, this as u32, *flags);

        if hit != 0 {
            DBaseActor::at(this).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_B450)));
            if DaRemoconBalance::at(this).contact_hit() == 0 && DaRemoconBalance::at(this).contact_cooldown() == 0 {
                DaRemoconBalance::at(this).set_contact_cooldown(60);
                abi_call2!(0x8004_39B0, this, mask);
                DaRemoconBalance::at(this).set_pose_latched(DaRemoconBalance::at(this).pose_target());
            }
        }
        let angle = platform::read_f32(crate::platform::rel(0x807C_B4C4)) * DBaseActor::at(this).speed().x();
        DaRemoconBalance::at(this).set_contact_hit(hit);
        DaRemoconBalance::at(this).set_roll_angle(((DaRemoconBalance::at(this).roll_angle()).wrapping_add(angle as i32 as i16)) as i16);
    }

    abi_call1!(crate::platform::rel(0x806D_0780), this);
    let _ = target_position; // observed: the C keeps the target copy in stack slots only.
}

/// Spawns effect kind `5` from the signed `+0x430` id.
///
/// # Original
/// - Ghidra: `FUN_806d0590` at `0x806D0590` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d0590_FUN_806d0590.c`
///
/// # Arguments
/// * `this` - object with the signed id at `+0x430`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x800D8B00(*(0x8042A008), id, 5, 2, 0, 0)`.
///
/// # Safety
/// The global pool must be live.
///
/// # Confidence
/// high - `lbz`+`extsb`, the four literals and the tail branch are literal.
pub unsafe fn spawn_slot_effect(this: usize) -> u32 {
    let id = DaLiftRemoconMain::at(this).rider_slot() as i32;
    abi_call6!(
        0x800D_8B00,
        platform::read_u32(0x8042_A008),
        id as u32,
        5,
        2,
        0,
        0
    )
}

/// Tests whether a window around `center` lies inside the scene's ground band.
///
/// Loads the scene object pointer from `0x80429E00` and checks both edges of the
/// band: the low edge `scene + 0x3C` must be at least `center - half` and the
/// high edge `scene + 0x3C - (scene + 0x44)` must be at most `center + half`.
///
/// # Original
/// - Ghidra: `FUN_806d00e0` at `0x806D00E0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d00e0_FUN_806d00e0.c`
///
/// # Arguments
/// * `center` - centre value (Ghidra types it `double`; `fsubs`/`fadds` make it
///   a single-precision value).
/// * `half` - half width of the window.
///
/// # Returns
/// `1` when both band tests hold, `0` otherwise.
///
/// # Side effects
/// Reads the scene pointer at `0x80429E00` and the two floats at `+0x3C`/`+0x44`.
///
/// # Safety
/// `0x80429E00` must point to the live scene object.
///
/// # Confidence
/// high - the pointer load, both `lfs` offsets, the `fsubs`/`fadds` operands and
/// the two folded `fcmpo`+`cror` window tests are explicit; only the meaning of
/// the two scene floats is `// inferred:` from the sibling band test in
/// [`big_hana_mgr_advance_state_on_clock`].
pub unsafe fn in_scene_band(center: f32, half: f32) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let low = DBgParameter::at(scene).y();
    let high = DBgParameter::at(scene).height();
    if (center - half) <= low && (low - high) <= (center + half) {
        1
    } else {
        0
    }
}

/// Releases the player slot named at `+0x430` and raises id `0xC` for it.
///
/// When the signed slot byte is `-1` the pending word at `+0x648` is cleared.
/// Otherwise, while that word is set, the scene's per-player record at
/// `0x8042A320 + slot * 0x23C` is inspected: the slot is released when its
/// `+0x381` gate byte is zero or its `+0x368` state word is `0xC`. The release
/// is the tail branch into `0x800B3600(slot, 0xC)`.
///
/// # Original
/// - Ghidra: `FUN_806d0780` at `0x806D0780` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d0780_FUN_806d0780.c`
///
/// # Arguments
/// * `this` - actor holding the slot byte at `+0x430` and the pending word at
///   `+0x648`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0x648`; may call `0x800B3600(slot, 0xC)`.
///
/// # Safety
/// `this` must be live and the scene table at `0x8042A320` initialised.
///
/// # Confidence
/// high - Ghidra's `halt_baddata` is the `b 0x800B3600` tail branch at
/// `0x806D07F4`, which resumes the same `+0x381`/`+0x368` gate shape already
/// translated in [`signal_lift_spin_player_slots_806df770`]; the stride `0x23C`, the offsets and the id are
/// literal.
pub unsafe fn release_rider_slot(this: usize) {
    let slot = DaLiftRemoconMain::at(this).rider_slot();
    let mut release = false;
    if slot == -1 {
        DaRemoconBalance::at(this).set_achievement_pending(0);
    } else if DaRemoconBalance::at(this).achievement_pending() != 0 {
        let players = platform::read_u32(0x8042_A320) as usize;
        let record = players + slot as i32 as usize * 0x23C;
        if DaRemoconBalanceRecord::at(record as usize).unk_381() == 0 {
            release = true;
        } else if DaRemoconBalanceRecord::at(record as usize).unk_368() == 0xC {
            release = true;
        }
    }
    if release {
        abi_call2!(0x800B_3600, slot as i32 as u32, 0xC);
    }
}

/// Clamps the actor's height against the scene's vertical window.
///
/// Reads the scene pointer at `0x80429E00`, takes the ceiling `+0x3C` and the
/// window height `+0x44` (floor = ceiling - height). If `y - step` is above the
/// ceiling, `y` becomes `ceiling + step`. Then, if [`get_target_height_offset`] gives a
/// target, `y + step` is below the floor and `floor - step` is below the target,
/// `y` becomes `floor - step`.
///
/// # Original
/// - Ghidra: `FUN_806d02a0` at 0x806D02A0 (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d02a0_FUN_806d02a0.c`
///
/// # Arguments
/// * `this` - actor; height at `+0xB0`.
/// * `step` - per-tick height increment.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xB0` twice; calls [`get_target_height_offset`].
///
/// # Safety
/// `this` must be live and the scene pointer non-null with a readable
/// `+0x3C`/`+0x44` pair.
///
/// # Confidence
/// high - the ceiling test, the window subtraction and both clamps were
/// re-read from the raw words (`fcmpo` + `bc 4,0`/`bc 4,1` folds, both
/// `fsubs`/`fadds` pairs), and the scene dereference is the same
/// `0x80429E00`-pointer pattern already used in this module.
pub unsafe fn clamp_height_to_band(this: usize, step: f32) {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let ceiling = DBgParameter::at(scene).y();
    let window = ceiling - DBgParameter::at(scene).height();

    if DBaseActor::at(this).pos().y() - step > ceiling {
        DBaseActor::at(this).pos().set_y(ceiling + step);
    }

    let target = crate::platform::GuestLocal::new(0.0f32);
    if crate::platform::in_frame(crate::platform::rel(0x806D_0230u32), || get_target_height_offset(this, target.as_mut_ptr())) != 0
        && DBaseActor::at(this).pos().y() + step < window
        && window - step < *target
    {
        DBaseActor::at(this).pos().set_y(window - step);
    }
}

/// Advances the lift height toward the lowest player and reports its phase.
///
/// Asks `0x806D0130` for the lowest eligible player height, subtracts the
/// constant 16.0 and clamps it against the lower bound at `+0x5F4`. When the
/// lower bound was hit the result is phase `2`, otherwise phase `1`. The target
/// from [`get_target_height_offset`] caps the stored height from above.
///
/// # Original
/// - Ghidra: `FUN_806d0350` at 0x806D0350 (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d0350_FUN_806d0350.c`
///
/// # Arguments
/// * `this` - lift actor; height `+0x630`, lower bound `+0x5F4`.
///
/// # Returns
/// `0` when no player height was found, `1` when it was used as-is, `2` when
/// the lower-bound clamp fired.
///
/// # Side effects
/// Writes `+0x630`, calls `0x806D0130` and [`get_target_height_offset`].
///
/// # Safety
/// `this` must be live and the player table behind `0x806D0130` initialised.
///
/// # Confidence
/// high - the `frsp`/`fcmpo` sequence, the `-16.0` subtraction, the bound clamp
/// and the two return constants were re-read from the raw words; the
/// `fcmpo`+`cror` fold at `0x806D03CC` is the `out <= cur` case.
pub unsafe fn update_target_height(this: usize) -> u32 {
    let value = crate::platform::in_frame(crate::platform::rel(0x806D_0130u32), || lowest_player_height(this));
    DaRemoconBalance::at(this).set_target_height(value);
    if value != platform::read_f32(crate::platform::rel(0x807C_B450)) {
        let floor = DaRemoconBalance::at(this).spawn_y();
        let adjusted = value - platform::read_f32(crate::platform::rel(0x807C_B468));
        DaRemoconBalance::at(this).set_target_height(adjusted);

        let mut clamped = false;
        if adjusted < floor {
            DaRemoconBalance::at(this).set_target_height(floor);
            clamped = true;
        }

        let target = crate::platform::GuestLocal::new(0.0f32);
        if crate::platform::in_frame(crate::platform::rel(0x806D_0230u32), || get_target_height_offset(this, target.as_mut_ptr())) != 0 {
            if *target <= DaRemoconBalance::at(this).target_height() {
                DaRemoconBalance::at(this).set_target_height(*target);
            }
            return if clamped { 2 } else { 1 };
        }
    }
    0
}

/// Per-frame rider pass: adopts the reported slot and releases it when needed.
///
/// Fills the rider report through `0x800441E0`, counts the attached riders with
/// [`scan_child_status`], adopts the reported slot byte (`-1` clears it, any other
/// value only replaces an unset byte), and when the count reaches the byte at
/// `+0x65E` with a valid slot, plays the achievement cue through
/// [`start_achievement`] and switches the interface at `+0x394` to `0x8082D550`.
/// Always finishes with [`release_rider_slot`] and a 4-per-tick timer step of `0xC0`.
///
/// # Original
/// - Ghidra: `FUN_806d08d0` at 0x806D08D0 (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d08d0_FUN_806d08d0.c`
///
/// # Arguments
/// * `this` - lift actor; slot byte `+0x430`, target count `+0x65E`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x430`, may call `0x806D06A0` and the `+0x394` virtual slot `0x18`,
/// then runs `0x806D0780` and `0x806D0510(this, 4, 0xC0)`.
///
/// # Safety
/// `this` must be live, the rider report writable and the interface object
/// valid.
///
/// # Confidence
/// high - the body is the same rider-pass shape as [`execute_state_wait_806d3b60`], and the
/// `cmp`/`extsb` sign gates plus the `0x65E <= count` test were re-read from the
/// raw words.
pub unsafe fn update_rider_pass(this: usize) {
    let mut report = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 4]);
    abi_call2!(0x8004_41E0, this, report.as_mut_ptr());
    let mut flags = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0xC, 0u32);
    let count = crate::platform::call2(
        crate::platform::rel(0x806C_FB30usize),
        this as u32,
        (flags.as_mut_ptr() as *mut u32) as u32,
    );

    let slot = report[0] as i8;
    if slot < 0 {
        DaLiftRemoconMain::at(this).set_rider_slot((0xFF as u8) as i8);
    } else if (DaLiftRemoconMain::at(this).rider_slot()) < 0 {
        DaLiftRemoconMain::at(this).set_rider_slot((slot as u8) as i8);
    }

    if (count as i32) >= DaRemoconBalance::at(this).required_rider_count() as i32
        && (DaLiftRemoconMain::at(this).rider_slot()) >= 0
    {
        crate::platform::call1(crate::platform::rel(0x806D_06A0usize), this as u32);
        vmethod1(
            this + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_D550),
        );
    }

    release_rider_slot(this);
    advance_sway(this, 4, 0xC0);
}

/// Returns the lowest height among the active players inside the scene band.
///
/// Called by [`update_target_height`] and [`update_settle_phase`] to steer the lift height.
///
/// # Original
/// - Ghidra: `FUN_806d0130` at `0x806D0130` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d0130_FUN_806d0130.c`
///
/// # Arguments
/// * `this` - forwarded in `r3`. `0x806D00E0` overwrites `r3` with the scene
///   pointer before reading the band limits, so the value is ABI-only; the
///   prototype is therefore kept as one word.
///
/// # Returns
/// The minimum player `+0xB0` whose band test succeeds, or `0.0` when no player
/// qualifies.
///
/// # Side effects
/// Reads the active mask at `0x80429CA8` and up to four players through
/// `0x8005F900`/`0x80070CB0`.
///
/// # Safety
/// The player manager and the scene pointer at `0x80429E00` must be live.
///
/// # Confidence
/// high - the mask scan (`lbz 0x80429CA8`, `and.`, `rlwinm ...,1,24,30`), the
/// `fcmpo f30,f31` first-sample branch and the folded `<=` minimum test were
/// re-read from the raw words. `0x802DCD70`/`0x802DCDBC` are save/restore
/// fragments, not semantic calls.
pub unsafe fn lowest_player_height(this: usize) -> f32 {
    let _ = this; // r3 is dead at 0x806D00E0, which replaces it with the scene.
    let threshold = platform::read_f32(crate::platform::rel(0x807C_B450)); // 0.0
    let active = platform::read_u8(0x8042_9CA8);

    let mut lowest = threshold;
    let initial = lowest;

    for index in 0..4u32 {
        if (active as u32 & (1u32 << index)) != 0 {
            let player = abi_call1!(0x8005_F900, index) as usize;
            if abi_call1!(0x8007_0CB0, player + DActor::OFFSET_BC) != 0 {
                let height = DBaseActor::at(player).pos().y();
                if in_scene_band(height, threshold) != 0 {
                    if lowest == initial {
                        lowest = height;
                    } else if height <= lowest {
                        lowest = height;
                    }
                }
            }
        }
    }
    lowest
}

/// Per-tick lift-height gate for the "stand on the lift" state.
///
/// # Original
/// - Ghidra: `FUN_806d0410` at `0x806D0410` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d0410_FUN_806d0410.c`
///
/// # Arguments
/// * `this` - lift actor; height `+0xB0`, pending flag `+0x640`, phase byte
///   `+0x65C`.
/// * `flag` - `1` for the rider-driven path, any other value for the fallback
///   path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xB0` (through [`clamp_height_to_band`]), `+0x640` and `+0x65C`.
///
/// # Safety
/// `this` must be live and the scene band readable.
///
/// # Confidence
/// high - the two `bc` gates, the |Δ| < `0x807CB46C` (160.0) early return, the
/// `0x807CB4A0` (18.0) step and both phase assignments were re-read from the
/// raw words.
pub unsafe fn update_settle_phase(this: usize, flag: u32) {
    let step = platform::read_f32(crate::platform::rel(0x807C_B4A0)); // 18.0

    if in_scene_band(DBaseActor::at(this).pos().y(), step) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806D_02A0u32), || clamp_height_to_band(this, step));
        if flag == 1 {
            DaRemoconBalance::at(this).set_height_pending(1);
        }
        return;
    }

    if flag == 1 && DaRemoconBalance::at(this).height_pending() == 0 {
        let lowest = crate::platform::in_frame(crate::platform::rel(0x806D_0130u32), || lowest_player_height(this));
        let delta = (lowest - DBaseActor::at(this).pos().y()).abs();
        if delta < platform::read_f32(crate::platform::rel(0x807C_B46C)) {
            // 160.0
            return;
        }
    }

    let phase = crate::platform::in_frame(crate::platform::rel(0x806D_0350u32), || update_target_height(this));
    if phase != 0 {
        DaRemoconBalance::at(this).set_height_pending(0);
        if flag == 1 {
            if phase == 1 || phase == 2 {
                DaRemoconBalance::at(this).set_settle_phase(2);
            }
        } else {
            DaRemoconBalance::at(this).set_settle_phase(2);
        }
    }
}

/// Steps the rider-lift height toward a target and fires the landing cue.
///
/// Samples the `0x807CB490` table with the low byte returned by
/// `0x806CFED0(this, flags)`, adds it to `+0xB0`, stores it at `+0xEC` and
/// compares the result with `target - 64.0`. Below the limit it plays sound
/// `0x2AF`, bumps `+0x656` by the `0x807CB498` halfword table and advances the
/// lift state with `0x806D0510(this, 0x40, 0x180)`; otherwise it clamps
/// `+0xB0`, optionally copies `+0x5E6` into `+0x5D8`, and calls
/// `0x806D0510(this, 4, 0xC0)`.
///
/// # Original
/// - Ghidra: `FUN_806cffd0` at `0x806cffd0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cffd0_FUN_806cffd0.c`
///
/// # Arguments
/// * `target` - reference height (arrives in `f1`).
/// * `this` - lift actor; `+0xAC` position, `+0xB0` height, `+0xBC`/`+0xEC`
///   helpers, `+0x656`/`+0x5D8`/`+0x5E6` halfwords.
/// * `flags` - forwarded unchanged to `0x806CFED0` (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x806CFED0`, one `0x8006A4B0` + `0x80199390` on the landing path, and
/// one `0x806D0510`.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D60` valid on the
/// landing path.
///
/// # Confidence
/// high - the call sites (`0x806D09B0`, and `call_f32_u32x2` in this file)
/// prove the `(f32, r3, r4)` argument order, the `(idx & 0xFF)`-scaled
/// `0x807CB490`/`0x807CB498` tables, `0x807CB49C` = 64.0 and the `cror 2,1,2`
/// fold `height >= target - 64.0` for the settle path. `0x806CFED0` returns
/// the sign bit at `+0x665`, and `0x807CB498` holds `{768, -768}` as `i16`.
pub unsafe fn step_settle_height(target: f32, this: usize, flags: u32) {
    let index = abi_call2!(crate::platform::rel(0x806C_FED0), this, flags) as u8;
    let sample = crate::game::layouts::Rel807CB490Record::at(crate::platform::rel(0x807C_B490)).entry(index as usize);
    let height = DBaseActor::at(this).pos().y() + sample;
    DBaseActor::at(this).speed().set_y(sample);
    DBaseActor::at(this).pos().set_y(height);

    let limit = target - platform::read_f32(crate::platform::rel(0x807C_B49C));
    if height < limit {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x2AF,
            ActUnk806cfb30::at(this).unk_0(),
            position.as_mut_ptr(),
            0
        );

        let step = crate::game::layouts::Rel807CB498Record::at(crate::platform::rel(0x807C_B498)).entry(index as usize) as i16;
        let angle = (DaRemoconBalance::at(this).tire_angle()).wrapping_add(step);
        DaRemoconBalance::at(this).set_tire_angle((angle as u16) as i16);
        abi_call3!(crate::platform::rel(0x806D_0510), this, 0x40, 0x180);
    } else {
        DBaseActor::at(this).pos().set_y(limit);
        if limit != DBaseActor::at(this).prev_pos().y() {
            DaRemoconBalance::at(this).set_pose_latched(DaRemoconBalance::at(this).pose_target());
        }
        abi_call3!(crate::platform::rel(0x806D_0510), this, 4, 0xC0);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d1410` at `0x806D1410` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1410_FUN_806d1410.c`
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
pub unsafe fn dispatch_interface_18_806d1410(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d1440` at `0x806D1440` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1440_FUN_806d1440.c`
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
pub unsafe fn dispatch_interface_24(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
