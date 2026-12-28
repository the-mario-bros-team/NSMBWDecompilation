//! `daLiftRemoconSeesaw_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806d1ef0};
use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaLiftRemoconSeesaw};
use crate::game::layouts::{DaPlBase};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaLiftRemoconSeesawRecord};


/// Constructs the `0x560`-byte `remo_lift` actor in place.
///
/// # Original
/// `FUN_806D15A0`, `0x806D15A0`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d15a0_FUN_806d15a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object (at least `0x560` bytes).
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the base constructor, installs the temporary vtable `0x803073C0` and
/// then `0x807FAA14`, the interface table `0x807FAAF8`, the self pointer at
/// `+0x458`, the model accessor at `+0x460`, the NW4R model/clip blocks at
/// `+0x480`/`+0x4C0`, and the animation block at `+0x508`.
///
/// # Safety
/// `actor` must point to writable `0x560`-byte storage and the main.dol
/// constructors must be available.
///
/// # Confidence
/// high - every store and constructor call is explicit.
pub unsafe fn da_lift_remocon_seesaw_c(actor: usize) -> usize {
    abi_call1!(0x8006_6FC0, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, 0x8030_73C0);
    abi_call1!(0x800D_B130, actor + 0x3D0);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_AA14));
    DaLiftRemoconSeesaw::at(actor).set_shared_table(crate::platform::rel(0x807F_AAF8));
    DaLiftRemoconSeesaw::at(actor).set_self_pointer(actor as u32);
    abi_call1!(0x8006_9020, actor + 0x460);
    DaLiftRemoconSeesaw::at(actor).set_brres_resource(0);
    abi_call1!(0x8016_9CD0, actor + 0x480);
    abi_call1!(0x8016_8D10, actor + DaLiftRemoconSeesaw::OFFSET_CLIP);
    DaLiftRemoconSeesaw::at(actor).set_clip(crate::platform::rel(0x807E_3E98));
    DaLiftRemoconSeesaw::at(actor).set_anim_handle(0);
    DaLiftRemoconSeesaw::at(actor).set_animation(0x8032_95D8);
    DaLiftRemoconSeesaw::at(actor).set_unk_500(0);
    DaLiftRemoconSeesaw::at(actor).set_unk_504(0);
    abi_call1!(0x8016_A5E0, actor + 0x508);
    DaLiftRemoconSeesaw::at(actor).set_unk_524(0);
    DaLiftRemoconSeesaw::at(actor).set_animation(0x8032_9548);
    actor
}

/// Resets the `+0x3D0` sub-object and reports success.
///
/// # Original
/// `FUN_806D18C0`, `0x806D18C0`, 40 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d18c0_FUN_806d18c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800DAED0` on the `+0x3D0` sub-object.
///
/// # Safety
/// `actor + 0x3D0` must be an initialised sub-object.
///
/// # Confidence
/// high - the single call and constant return are explicit.
pub unsafe fn forward_to_d_ride_ctr_release_806d18c0(actor: usize) -> u32 {
    abi_call1!(0x800D_AED0, actor + 0x3D0);
    1
}

/// Rebuilds the `+0x7C` transform and pushes it into the model and colour
/// blocks of the `remo_lift` actor.
///
/// # Original
/// `FUN_806D1A90`, `0x806D1A90`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1a90_FUN_806d1a90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; position floats `+0xAC..+0xB4`, yaw
///   `+0x104`, matrix `+0x7C`, model `+0x480`, colour `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds `+0x7C` with `0x801C0BD0`, applies the yaw halfword with
/// `0x8016EEF0`, copies the matrix into the model with `0x8016A170`, applies
/// the colour with `0x8016A150`, and runs the model update `0x8016A1A0(_, 0)`.
///
/// # Safety
/// `actor` must be live and the two sub-objects initialised.
///
/// # Confidence
/// high - all four calls and the five source offsets are explicit.
pub unsafe fn update_remo_lift_transform_806d1a90(actor: usize) {
    let matrix = actor + DBaseActor::OFFSET_MATRIX;
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        matrix as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, matrix, yaw.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + 0x480, matrix);
    abi_call2!(0x8016_A150, actor + 0x480, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x480, 0);
}

/// Loads `g3d/remo_lift.brres` and binds its pane, change mark and animation.
///
/// # Original
/// `FUN_806D1B10`, `0x806D1B10`, 440 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1b10_FUN_806d1b10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; accessor `+0x460`, resource `+0x47C`,
///   model `+0x480`, clip `+0x4C0`, animation `+0x4FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_remo_lift_807fa9ec` from `s_g3d_remo_lift_brres_807fa9d8`, binds
/// the model with priority `0x23`, adds the `change_mark` node, binds the
/// animation with the shared table `+0x454`, and leaves the resource accessor
/// in the released state.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the change-mark pane and every binding call are
/// explicit.
pub unsafe fn load_remo_lift_resources_806d1b10(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x460,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_A9ECu32),
        crate::platform::rel(0x807F_A9D8u32)
    );
    DaLiftRemoconSeesaw::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftRemoconSeesaw::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_A9ECu32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x480,
        model_slot.as_mut_ptr() as u32,
        actor + 0x460,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x480);
    abi_call2!(0x8016_A000, actor + 0x480, actor + DaLiftRemoconSeesaw::OFFSET_SHARED_TABLE);

    let mark = abi_call2!(0x8023_A0B0, actor + DaLiftRemoconSeesaw::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_A9F8u32));
    // observed: `&local_2C` and `&local_30` overlap in the C; the visible
    // words are reconstructed as [model, model] and [mark, model].
    let mut model_pair = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_pair = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + DaLiftRemoconSeesaw::OFFSET_CLIP,
        model_pair.as_mut_ptr() as u32,
        mark_pair.as_mut_ptr() as u32,
        actor + 0x460,
        0
    );
    let mut mark_slot = crate::platform::GuestLocal::new( [mark]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLiftRemoconSeesaw::OFFSET_CLIP,
        actor + 0x480,
        mark_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B510)),
        (actor + 0x480) as u32,
        (actor + DaLiftRemoconSeesaw::OFFSET_CLIP) as u32,
    );

    let animated = abi_call2!(0x8023_A200, actor + DaLiftRemoconSeesaw::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_A9ECu32));
    DaLiftRemoconSeesaw::at(actor).set_anim_handle(animated);
    let mut animated_pair = crate::platform::GuestLocal::new( [model, mark]);
    let mut animated_record = crate::platform::GuestLocal::new( [animated, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION,
        animated_pair.as_mut_ptr() as u32,
        animated_record.as_mut_ptr() as u32,
        actor + 0x460,
        0,
        1
    );
    let mut animated_slot = crate::platform::GuestLocal::new( [DaLiftRemoconSeesaw::at(actor).anim_handle()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION,
        actor + 0x480,
        animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x480, 0x18, (actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION) as u32);
    let home = platform::read_f32(crate::platform::rel(0x807C_B51C));
    call_f32_u32x2(0x8016_6EF0, home, (actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION) as u32, 0);
    abi_call1!(0x8006_90E0, actor + 0x460);
}

/// Spawns the `Wm_en_burst_s` burst at the lift position.
///
/// # Original
/// `FUN_806D1CD0`, `0x806D1CD0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1cd0_FUN_806d1cd0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the effect spawner `0x8016C890` with the
/// `s_Wm_en_burst_s_807faa04` name and a three-word position whose Z comes from
/// the REL constant `0x807CB538`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the string, position fields and spawn call are explicit.
pub unsafe fn spawn_remo_lift_burst_806d1cd0(actor: usize) {
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_B538)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_AA04u32),
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Tracks which player rides the `remo_lift` and advances its animation.
///
/// # Original
/// `FUN_806D1D30`, `0x806D1D30`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1d30_FUN_806d1d30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; rider byte `+0x430`, previous count
///   `+0x554`, transition word `+0x538`, animation `+0x4FC`, model `+0x480`,
///   clip `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the rider's player object through `0x8005F900`, derives the rider
/// count from `player + 0x14D4`, starts or stops the animation, spawns the
/// burst through [`spawn_remo_lift_burst_806d1cd0`] on transitions, and clears `+0x538` when
/// `0x80169020` reports the clip finished.
///
/// # Safety
/// `actor` must be live; when `+0x430 != -1` the player table must contain that
/// slot.
///
/// # Confidence
/// medium - all branches and stores are explicit; `0x8005F900` prints no
/// argument in this C file, so the rider byte is passed as the slot
/// (`// observed:` the same convention as `0x806CF700` and `0x806517C0`).
pub unsafe fn track_remo_lift_rider_806d1d30(actor: usize) {
    let rider = DaLiftRemoconSeesaw::at(actor).rider_slot();
    let mut count = 0u32;
    if rider != -1 {
        // observed: the C drops the index argument of 0x8005F900.
        let player = abi_call1!(0x8005_F900, rider as i32 as u32) as usize;
        let raw = DaPlBase::at(player).unk_14d4() as u8 as i8;
        count = raw.wrapping_add(1) as u32;
    }

    let previous = DaLiftRemoconSeesaw::at(actor).previous_rider_count();
    if previous as i32 != count as i32 {
        if previous == 0 {
            DaLiftRemoconSeesaw::at(actor).set_unk_4f4(1);
            DaLiftRemoconSeesaw::at(actor).set_transition(1);
            crate::platform::in_frame(crate::platform::rel(0x806D_1CD0u32), || spawn_remo_lift_burst_806d1cd0(actor));
        } else if count == 0 {
            DaLiftRemoconSeesaw::at(actor).set_unk_4f4(3);
            DaLiftRemoconSeesaw::at(actor).set_transition(2);
            crate::platform::in_frame(crate::platform::rel(0x806D_1CD0u32), || spawn_remo_lift_burst_806d1cd0(actor));
        }
    }

    if DaLiftRemoconSeesaw::at(actor).transition() != 2 {
        // observed: `CONCAT44(0x43300000, count ^ 0x80000000)` minus the double
        // at 0x807CB530 is the compiler's unsigned-int-to-double conversion.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
            - read_f64(crate::platform::rel(0x807C_B530));
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION) as u32, 0);
    }
    DaLiftRemoconSeesaw::at(actor).set_previous_rider_count((count as u8) as i8);

    if DaLiftRemoconSeesaw::at(actor).transition() != 0 {
        vmethod0(actor + 0x480, 0x1C);
        if abi_call1!(0x8016_9020, actor + DaLiftRemoconSeesaw::OFFSET_CLIP) != 0 {
            if DaLiftRemoconSeesaw::at(actor).transition() == 2 {
                let home = platform::read_f32(crate::platform::rel(0x807C_B51C));
                call_f32_u32x2(0x8016_6EF0, home, (actor + DaLiftRemoconSeesaw::OFFSET_ANIMATION) as u32, 0);
            }
            DaLiftRemoconSeesaw::at(actor).set_transition(0);
        }
    }
}

/// Clamps the lift angle returned by the ground probe.
///
/// # Original
/// `FUN_806D1E70`, `0x806D1E70`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1e70_FUN_806d1e70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; rider byte `+0x430`.
///
/// # Returns
/// A signed angle clamped to `-0x1A2B..=0x1A2C`. The out-of-range low value is
/// sign-extended `-0x1A2C` (`0xFFFFE5D4`).
///
/// # Side effects
/// Calls `0x800B3980` with the REL floats `0x807CB4F0`/`0x807CB4F4` and the
/// rider index.
///
/// # Safety
/// `actor` must be live and `0x800B3980` must accept the two-float prototype.
///
/// # Confidence
/// medium - the two clamps and both constants are explicit; the float
/// prototype is `// inferred:` from the `(double)` casts in the C.
pub unsafe fn calculate_angle(actor: usize) -> u32 {
    let raw = call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_B4F0)),
        platform::read_f32(crate::platform::rel(0x807C_B4F4)),
        DaLiftRemoconSeesaw::at(actor).rider_slot() as i32 as u32,
    );
    let angle = raw as i16 as i32;
    if angle < 0x1A2C {
        if angle < -0x1A2B {
            0xFFFF_E5D4
        } else {
            raw
        }
    } else {
        0x1A2C
    }
}

// ---------------------------------------------------------------------------
// Wave 122: 0x806D bucket, part 1 (0x806D1670..0x806D5A90)
// ---------------------------------------------------------------------------

/// Release helper: frees a heap object only when the caller asks for it.
///
/// # Original
/// - Ghidra: `FUN_806d1670` at `0x806D1670` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1670_FUN_806d1670.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage is returned to the heap.
///
/// # Returns
/// The same `object` pointer, as the C does.
///
/// # Side effects
/// Calls `0x802B9280` (the main.dol deallocator used by every release helper in
/// this file) when `object != 0` and `free > 0`. The export prints the call with
/// no argument because the prototype is unknown; `r3` still holds `object`.
///
/// # Safety
/// `object` must be a live heap block of this family.
///
/// # Confidence
/// high - the two guards, the single call and the returned pointer are literal;
/// the shape matches [`destroy_state_id_806d4330`] without the interface teardown.
pub unsafe fn free_when_flagged_806d1670(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Scales the signed `+0x430` byte through `0x800B3980`.
///
/// # Original
/// - Ghidra: `FUN_806d1ed0` at `0x806D1ED0` (28 bytes)
/// - Symbol: `daLiftRemoconSeesaw_c::CalculateInitialAngle()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1ed0_FUN_806d1ed0.c`
///
/// # Arguments
/// * `this` - object with the signed byte at `+0x430`.
///
/// # Returns
/// The callee's value.
///
/// # Side effects
/// Tail-calls `0x800B3980(5.0, 1.0, value)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `lbz`+`extsb`, the two `lfs` constants (`5.0f32`,
/// `1.0f32`) and the tail branch are literal.
pub unsafe fn calculate_initial_angle(this: usize) -> u32 {
    let value = DaLiftRemoconSeesaw::at(this).rider_slot() as i32;
    call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_B4F0)),
        platform::read_f32(crate::platform::rel(0x807C_B4F4)),
        value as u32,
    )
}

/// Initialises the variant-selected `remo_lift` sibling actor body.
///
/// # Original
/// - Ghidra: `FUN_806d16b0` at `0x806D16B0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d16b0_FUN_806d16b0.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `lhz r0,0x8(r3)` +
///   `cmpli cr0,0,r0,0x1FD` (so `0x1FD` is the tall variant), and the constant
///   pool base is `lis r31,0x807D` / `addi r31,r31,-0x4B20` = `0x807CB4E0`.
///
/// # Arguments
/// * `this` - live actor; colour `+0xDC..+0xE4`, collision `+0x1EC`/`+0x3D0`,
///   vtable holder `+0x394`, bounding block `+0x318..+0x344`.
///
/// # Returns
/// `1`, the success value the export returns.
///
/// # Side effects
/// Loads the `remo_lift` parts ([`load_remo_lift_resources_806d1b10`]), runs `0x80043CA0`, writes the
/// colour word `0x807CB510` (1.0) to `+0xDC/+0xE0/+0xE4`, clears `+0x104` and
/// `+0x412`, sets `+0x430` to `0xFF`, copies the main.dol byte `0x80429D28` to
/// `+0x41A`, installs the bounding box at `+0x3D0` (height `148.0` when the
/// halfword at `+8` is `0x1FD`, else `116.0`), sets `+0x438` to `32.0 + height`,
/// `+0x434` to `3`, calls virtual `+0x18` of the `+0x394` holder with
/// `0x8082D590`, and lifts `+0x340`/`+0x344` by the main.dol float
/// `0x8042BB08`.
///
/// # Safety
/// `this` must be a writable actor with a live `+0x394` holder and a valid
/// vtable slot `+0x18`; `0x8042BB08` and `0x80429D28` must be readable.
///
/// # Confidence
/// high - every store, the variant test and all eight pool constants are literal
/// (`0x807CB510`=1.0, `0x807CB514`=148.0, `0x807CB518`=116.0,
/// `0x807CB51C`=0.0, `0x807CB520`=8.0, `0x807CB524`=32.0, `0x807CB528`=96.0,
/// `0x807CB52C`=80.0); `0x800DB180` itself has no export, so only its
/// argument pattern is reproduced (the file's `call_f64x5_u32x5` shim).
pub unsafe fn init_remo_lift_variant_806d16b0(this: usize) -> u32 {
    // observed: the variant flag is latched before the two setup calls.
    let tall = FBase::at(this).profile_name() == 0x1FD;

    crate::platform::in_frame(crate::platform::rel(0x806D_1B10u32), || load_remo_lift_resources_806d1b10(this));
    abi_call1!(0x8004_3CA0, this);

    let colour = platform::read_f32(crate::platform::rel(0x807C_B510));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(colour);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    DaLiftRemoconSeesaw::at(this).set_rider_slot((0xFF as u8) as i8);

    let height = if tall {
        platform::read_f32(crate::platform::rel(0x807C_B514))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_B518))
    };

    DaLiftRemoconSeesaw::at(this).set_unk_41a(platform::read_u8(0x8042_9D28));

    // unknown: 0x800DB180 installs the bounding box +0x3D0 from five floats
    // and five words; f1/f2 = 0.0, f3 = 8.0, f4/f5 = +/- the variant height.
    call_f64x5_u32x5(
        0x800D_B180,
        platform::read_f32(crate::platform::rel(0x807C_B51C)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B51C)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B520)) as f64,
        height as f64,
        -(height as f64),
        (this + DaLiftRemoconSeesaw::OFFSET_UNK_3D0) as u32,
        this as u32,
        0,
        1,
        0,
    );

    DaLiftRemoconSeesaw::at(this).set_unk_412(0);
    DaLiftRemoconSeesaw::at(this).set_unk_438(platform::read_f32(crate::platform::rel(0x807C_B524)) + height);
    DaLiftRemoconSeesaw::at(this).set_unk_434(3);
    DaLiftRemoconSeesaw::at(this).set_unk_43c(0);
    vmethod1(this + DaLiftRemoconSeesaw::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_D590));

    // observed: `lfs f2,0xffffbb08(r4)` with `lis r4,0x8043` is the main.dol
    // float 0x8042BB08, added to both upper bounds.
    let lift = platform::read_f32(0x8042_BB08);
    let zero = platform::read_f32(crate::platform::rel(0x807C_B51C));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(zero);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(zero);
    crate::game::layouts::DActor::at(this as usize).set_unk_340(platform::read_f32(crate::platform::rel(0x807C_B528)) + lift);
    crate::game::layouts::DActor::at(this as usize).set_unk_344(platform::read_f32(crate::platform::rel(0x807C_B52C)) + lift);
    1
}


/// Clears the lift timer and starts the release sound, or reports that the
/// timer is still running.
///
/// # Original
/// `FUN_806D21D0`, `0x806D21D0`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d21d0_FUN_806d21d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; timer `+0x52C`, countdown `+0x534`,
///   release flag `+0x53C`, position `+0xAC`.
/// * `riders` - rider/slot byte (`-1` = none).
///
/// # Returns
/// `1` after the timer is cleared (and possibly the sound posted), otherwise
/// `0` while `+0x52C` is still non-zero.
///
/// # Side effects
/// When `riders >= 0` and the gate at `0x80043A30` passes, it clears `+0x52C`.
/// Once `+0x52C` is zero and `riders != -1`, it calls `0x800B3750(riders, 0, 0x14)`,
/// posts sound `0x2A7` through `0x80198C30`, and resets `+0x534`/`+0x53C`.
///
/// # Safety
/// `actor` must be live and the sound system initialised.
///
/// # Confidence
/// high - the three-part condition, the sound call and both counter stores are
/// explicit.
pub unsafe fn clear_remo_lift_timer_806d21d0(actor: usize, riders: i8) -> u32 {
    if DaLiftRemoconSeesaw::at(actor).lift_timer() != 0 && riders >= 0 {
        // 0x80043A30 gates the timer clear; r3 = actor, r4 = riders (extsb).
        if platform::call2(0x8004_3A30, actor as u32, riders as i32 as u32) != 0 {
            DaLiftRemoconSeesaw::at(actor).set_lift_timer(0);
        }
    }

    if DaLiftRemoconSeesaw::at(actor).lift_timer() == 0 {
        if riders != -1 {
            DaLiftRemoconSeesaw::at(actor).set_tick_counter(0);
            abi_call3!(0x800B_3750, riders as i32 as u32, 0, 0x14);
            DaLiftRemoconSeesaw::at(actor).set_release_flag(0);
            let handle = abi_call1!(0x8006_9530, riders as i32 as u32);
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

/// Resets the `remo_lift` rider-selection state after a release.
///
/// # Original
/// `FUN_806D2330`, `0x806D2330`, 68 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d2330_FUN_806d2330.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the `+0x3D0` sub-object and clears `+0x556`, `+0x530`, `+0x54A` and
/// `+0x555`.
///
/// # Safety
/// `actor` must be live and `+0x3D0` initialised.
///
/// # Confidence
/// high - the call and four clears are explicit.
pub unsafe fn da_lift_remocon_seesaw_initialize_state_move(actor: usize) {
    abi_call1!(0x800D_AE80, actor + 0x3D0);
    DaLiftRemoconSeesaw::at(actor).set_move_wanted(0);
    DaLiftRemoconSeesaw::at(actor).set_move_active(0);
    DaLiftRemoconSeesaw::at(actor).set_beam_angle(0);
    DaLiftRemoconSeesaw::at(actor).set_unk_555(0);
}

/// Steps the `daLiftRemoconSeesaw_c` pointer angle toward its remote target.
///
/// The see-saw follows the Wii-remote pointer of the rider at `+0x430`. After a
/// three-frame debounce it computes the pointer angle through `0x806D1ED0`,
/// checks it against a `±910` band around the centre `+0x54C`, and then walks
/// the current angle `+0x54A` toward the clamped target (`±0x1A2C`) one `0x600`
/// quantum at a time. Each completed move plays cue `683` and rumbles every player in the
/// incoming mask. The angle
/// is mirrored, negated, into the model yaw `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_806d1ef0` at `0x806D1EF0` (684 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1ef0_FUN_806d1ef0.c`
///
/// # Arguments
/// * `this` - the see-saw; debounce `+0x552`, rider byte `+0x430`, latches
///   `+0x530`/`+0x556`/`+0x558`, angles `+0x54A..+0x550`, tick `+0x534`.
/// * `players` - 4-bit player mask from the caller's `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle words and the model yaw, plays cue `683` through
/// `0x80429D60` and issues up to four rumble calls through `0x8042A008`.
///
/// # Safety
/// `this` must be a live see-saw; `players` bits beyond the low four are
/// ignored by the loop bound.
///
/// # Confidence
/// high - every constant (`910`, `1536`, `560`, `3`, `8`, `683`), the three
/// state latches and both 16-bit clamps are literal. `observed:` the body
/// stores `r31` (the selected quantum index, not the target index) at
/// `+0x550`, and leaves it `0` on the already-moving path.
pub unsafe fn step_remocon_seesaw_angle_806d1ef0(this: usize, players: u32) {
    let debounce = DaLiftRemoconSeesaw::at(this).debounce();
    if debounce != 0 {
        DaLiftRemoconSeesaw::at(this).set_debounce(debounce - 1);
    }
    if DaLiftRemoconSeesaw::at(this).debounce() != 0 {
        return;
    }

    let mut want = false;
    let rider_present = (DaLiftRemoconSeesaw::at(this).rider_slot()) >= 0;
    if rider_present && DaLiftRemoconSeesaw::at(this).move_wanted() != 0 {
        want = true;
    } else if rider_present {
        let centre = DaLiftRemoconSeesaw::at(this).beam_centre();
        let hi = centre.wrapping_add(910);
        let lo = centre.wrapping_sub(910);
        let target = abi_call1!(crate::platform::rel(0x806D_1ED0), this) as u16 as i16;
        if DaLiftRemoconSeesaw::at(this).beam_centre() / 1536 == 0 {
            DaLiftRemoconSeesaw::at(this).set_move_wanted(1);
            want = true;
        }
        // want |= !(lo < target && target < hi)
        if hi <= target {
            DaLiftRemoconSeesaw::at(this).set_move_wanted(1);
            want = true;
        } else if lo < target {
            // in band: the latch is left alone
        } else {
            DaLiftRemoconSeesaw::at(this).set_move_wanted(1);
            want = true;
        }
    }
    // A vacant seat bypasses the rider latch and drives the beam toward zero.
    if rider_present && !want {
        return;
    }

    // Clamped target angle (-0x1A2B..0x1A2C) and its quantum index.
    let target_index = if rider_present {
        (crate::platform::in_frame(crate::platform::rel(0x806D_1E70u32), || calculate_angle(this)) as u16 as i16 as i32) / 1536
    } else {
        0
    } as i16;

    let mut latch = 0i16;
    let mut moved = false;
    if DaLiftRemoconSeesaw::at(this).move_active() != 0 {
        moved = true;
    } else {
        let q = ((DaLiftRemoconSeesaw::at(this).beam_angle() as i32) / 1536) as i16;
        latch = q;
        if target_index != q {
            let next = if target_index > q {
                q.wrapping_add(1)
            } else {
                q.wrapping_sub(1)
            };
            DaLiftRemoconSeesaw::at(this).set_move_active(1);
            DaLiftRemoconSeesaw::at(this).set_move_target((next.wrapping_mul(1536) as u16) as i16);
            latch = next;
            moved = true;
        } else if target_index != DaLiftRemoconSeesaw::at(this).target_quantum() {
            let n = DaLiftRemoconSeesaw::at(this).tick_counter().wrapping_add(1);
            DaLiftRemoconSeesaw::at(this).set_tick_counter(n);
            if n as i32 >= 8 {
                DaLiftRemoconSeesaw::at(this).set_tick_counter(8);
                abi_call3!(
                    0x800B_3720,
                    DaLiftRemoconSeesaw::at(this).rider_slot() as i32 as u32,
                    0,
                    0
                );
                DaLiftRemoconSeesaw::at(this).set_release_flag(0);
            }
        }
    }

    let rearm = DaLiftRemoconSeesaw::at(this).rumble_cooldown();
    DaLiftRemoconSeesaw::at(this).set_target_quantum((latch as u16) as i16);
    if rearm != 0 {
        DaLiftRemoconSeesaw::at(this).set_rumble_cooldown(rearm - 1);
    }

    if moved {
        let step = abi_call3!(
            0x8015_F4F0,
            this + DaLiftRemoconSeesaw::OFFSET_BEAM_ANGLE,
            DaLiftRemoconSeesaw::at(this).move_target() as i32 as u32,
            560
        );
        if step != 0 {
            DaLiftRemoconSeesaw::at(this).set_debounce(3);
            DaLiftRemoconSeesaw::at(this).set_move_active(0);
            let mut p = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
            // 0x806D20FC: the sound object is loaded before the conversion.
            let sound = platform::read_u32(0x8042_9D60);
            abi_call2!(0x8006_A4B0, (p.as_mut_ptr() as *mut [f32; 3]) as usize, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                sound,
                683,
                (p.as_ptr() as *const [f32; 3]) as usize,
                0
            );
            if (DaLiftRemoconSeesaw::at(this).rider_slot()) >= 0
                && DaLiftRemoconSeesaw::at(this).rumble_cooldown() == 0
            {
                DaLiftRemoconSeesaw::at(this).set_rumble_cooldown(4);
                let mut bit = 1u32;
                let mut i = 0u32;
                while i < 4 {
                    if players & bit != 0 {
                        abi_call6!(
                            0x800D_8B00,
                            platform::read_u32(0x8042_A008),
                            i,
                            9,
                            2,
                            0,
                            0
                        );
                    }
                    bit = (bit << 1) & 0xFE;
                    i += 1;
                }
            }
        }
    }

    ActUnk806d1ef0::at(this).set_unk_104((DaLiftRemoconSeesaw::at(this).beam_angle()).wrapping_neg() as u16);
}

/// Spawns effect kind `7` from the signed `+0x430` id.
///
/// # Original
/// - Ghidra: `FUN_806d21a0` at `0x806D21A0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d21a0_FUN_806d21a0.c`
///
/// # Arguments
/// * `this` - object with the signed id at `+0x430`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x800D8B00(*(0x8042A008), id, 7, 2, 0, 0)`.
///
/// # Safety
/// The global pool must be live.
///
/// # Confidence
/// high - `lbz`+`extsb`, the four literals and the tail branch are literal.
pub unsafe fn start_remo_lift_rider_shock_806d21a0(this: usize) -> u32 {
    let id = DaLiftRemoconSeesaw::at(this).rider_slot() as i32;
    abi_call6!(
        0x800D_8B00,
        platform::read_u32(0x8042_A008),
        id as u32,
        7,
        2,
        0,
        0
    )
}

/// Re-seats the `remo_lift` see-saw rider from the pointer presence mask, then
/// runs the see-saw update.
///
/// In plain English: "if the rider let go, or the seat bit for that rider is no
/// longer held, release the seat; if the seat is now empty, copy in whichever
/// rider the mask driver reports, re-centre the beam, post the mount cue `0x2A6`
/// and spawn the seat effect; then run the beam physics."
///
/// # Original
/// - Ghidra: `FUN_806d2390` at `0x806D2390` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d2390_FUN_806d2390.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `lbz r0,0x430(r30)` +
///   `lis r3,0x807D`/`addi r3,r3,-0x4AC0` (= `0x807CB540`) + `lbzx r0,r3,r4`,
///   the `extsb` before both `0x806D21D0` calls, `li r4,678` (`0x2A6`), and the
///   `lbz 0x8(r1)` reload of the driver byte.
/// - Caller: none inside the REL; it is reached through the actor vtable.
///
/// # Arguments
/// * `this` - live `remo_lift` see-saw; rider byte `+0x430`, model position
///   `+0xAC`, timer `+0x52C`, release flag `+0x53C`, centre `+0x54C`, latches
///   `+0x556`/`+0x52C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the mask driver `0x800441E0(this, &out)`, up to two `0x806D21D0`
/// release attempts, the centre probe [`calculate_initial_angle`], the mount cue
/// `0x80198C30(*(0x80429D60), 0x2A6, position, 0x80069530(rider))`, the seat
/// effect [`start_remo_lift_rider_shock_806d21a0`], `0x806D22B0(this)` and finally [`step_remocon_seesaw_angle_806d1ef0`] unless
/// the main.dol byte `*(0x80429D48) + 0xBCB` is non-zero.
///
/// # Safety
/// `this` must be a writable live actor and both main.dol globals readable.
///
/// # Confidence
/// high - every branch was re-checked against the raw words: `bc 4,2` (bne) at
/// `0x806D23C0` selects the `mask == 0` path, the table load is a byte load from
/// `0x807CB540` (which holds `[1,2,4,8,...]`, the slot-bit table) indexed by the
/// sign-extended `+0x430`, and the two `0x806D21D0` calls pass that same
/// sign-extended value, which is still live in `r4` (the export prints one
/// argument only because it does not track `r4`).
pub unsafe fn da_lift_remocon_seesaw_execute_state_move(this: usize) {
    // Stack slot at `r1+8`: the mask driver stores the driver's cached byte
    // there and returns the four-slot presence mask.
    let mut driver = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let presence = abi_call2!(0x8004_41E0, this, driver.as_mut_ptr() as u32) as u8;
    let rider = DaLiftRemoconSeesaw::at(this).rider_slot();

    if presence == 0 {
        if crate::platform::in_frame(crate::platform::rel(0x806D_21D0u32), || clear_remo_lift_timer_806d21d0(this, rider)) != 0 {
            DaLiftRemoconSeesaw::at(this).set_rider_slot((0xFF as u8) as i8);
        }
    } else {
        // observed: the byte load happens before the `!= -1` test, so the index
        // is used as-is; `-1` is guarded by the second half of the condition.
        let slot_bit = platform::read_u8(crate::platform::rel(0x807C_B540usize).wrapping_add(rider as i32 as usize));
        if presence & slot_bit == 0 && rider != -1 {
            if crate::platform::in_frame(crate::platform::rel(0x806D_21D0u32), || clear_remo_lift_timer_806d21d0(this, rider)) != 0 {
                DaLiftRemoconSeesaw::at(this).set_rider_slot((0xFF as u8) as i8);
            }
        }

        if (DaLiftRemoconSeesaw::at(this).rider_slot()) < 0 {
            DaLiftRemoconSeesaw::at(this).set_move_wanted(0);
            DaLiftRemoconSeesaw::at(this).set_rider_slot(platform::read_u8(driver.as_ptr() as usize) as i8);
            DaLiftRemoconSeesaw::at(this).set_beam_centre((calculate_initial_angle(this) as u16) as i16);
            DaLiftRemoconSeesaw::at(this).set_release_flag(1);
            let handle = abi_call1!(
                0x8006_9530,
                DaLiftRemoconSeesaw::at(this).rider_slot() as i32 as u32
            );
            let sound = platform::read_u32(0x8042_9D60);
            let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                sound,
                0x2A6,
                position.as_mut_ptr() as u32,
                handle
            );
            start_remo_lift_rider_shock_806d21a0(this);
        }

        let cached = platform::read_u8(driver.as_ptr() as usize) as i8;
        if DaLiftRemoconSeesaw::at(this).rider_slot() == cached {
            DaLiftRemoconSeesaw::at(this).set_lift_timer(1);
        }
    }

    abi_call1!(crate::platform::rel(0x806D_22B0), this);

    if platform::read_u8(platform::read_u32(0x8042_9D48) as usize + 0xBCB) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806D_1EF0u32), || step_remocon_seesaw_angle_806d1ef0(this, presence as u32));
    }
}

/// Releases the player slot named at `+0x430` and raises id `0` for it.
///
/// The sibling of [`release_rider_slot`] with the pending word at `+0x53C` and the
/// release id `0`: `-1` clears the pending word, otherwise the scene record at
/// `0x8042A320 + slot * 0x23C` is released when `+0x381` is zero or `+0x368`
/// equals `0`. Called at the end of the translated [`da_lift_remocon_seesaw_execute_state_move`].
///
/// # Original
/// - Ghidra: `FUN_806d22b0` at `0x806D22B0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d22b0_FUN_806d22b0.c`
///
/// # Arguments
/// * `this` - actor holding the slot byte at `+0x430` and the pending word at
///   `+0x53C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0x53C`; may call `0x800B3600(slot, 0)`.
///
/// # Safety
/// `this` must be live and the scene table at `0x8042A320` initialised.
///
/// # Confidence
/// high - the tail branch `b 0x800B3600` at `0x806D2324` and the `cmpwi
/// cr0,0,r0,0` gate are literal; [`da_lift_remocon_seesaw_execute_state_move`] names this address with a
/// single actor argument.
pub unsafe fn show_remo_lift_fukidashi_806d22b0(this: usize) {
    let slot = DaLiftRemoconSeesaw::at(this).rider_slot();
    let mut release = false;
    if slot == -1 {
        DaLiftRemoconSeesaw::at(this).set_release_flag(0);
    } else if DaLiftRemoconSeesaw::at(this).release_flag() != 0 {
        let players = platform::read_u32(0x8042_A320) as usize;
        let record = players + slot as i32 as usize * 0x23C;
        if DaLiftRemoconSeesawRecord::at(record as usize).unk_381() == 0 {
            release = true;
        } else if DaLiftRemoconSeesawRecord::at(record as usize).unk_368() == 0 {
            release = true;
        }
    }
    if release {
        abi_call2!(0x800B_3600, slot as i32 as u32, 0);
    }
}

/// Destroys a game::bases object and optionally frees it.
///
/// Third copy of the 88-byte destructor body ([`destroy_state_id_806cbaf0`],
/// [`destroy_state_id_806cced0`]): `0x8015F800(actor, 0)` under the non-null guard, then
/// `0x802B9280(actor)` while `free > 0`, returning the pointer.
///
/// # Original
/// - Ghidra: `FUN_806d26c0` at `0x806D26C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d26c0_FUN_806d26c0.c`
///
/// # Arguments
/// * `actor` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the raw words are identical to `0x806CBAF0` apart from the branch
/// displacements.
pub unsafe fn destroy_state_id_806d26c0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d27e0` at `0x806D27E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d27e0_FUN_806d27e0.c`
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
pub unsafe fn call_interface_slot_18_806d27e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d2810` at `0x806D2810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d2810_FUN_806d2810.c`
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
pub unsafe fn call_interface_slot_24_806d2810(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
