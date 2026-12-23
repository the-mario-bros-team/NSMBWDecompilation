//! `daLiftRemoconXline_c`: 23 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaLiftRemoconXline, FBase};
use crate::game::layouts::{DBg, DBgParameter, DaLiftRemoconXlineChild, DaPlBase, Unk80429F7C};
use crate::game::layouts::{DaLiftRemoconXlineNode, DaLiftRemoconXlineRecord};


/// Constructs the `0x778`-byte `remo_lift_line` actor in place.
///
/// # Original
/// `FUN_806D2870`, `0x806D2870`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d2870_FUN_806d2870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object (at least `0x778` bytes).
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the base constructor, installs the temporary vtable `0x803073C0` and
/// then `0x807FAC38`, the interface table `0x807FAD20`, the self pointer at
/// `+0x458`, the model accessor at `+0x460`, the NW4R blocks at
/// `+0x480`/`+0x4C0`, the animation block at `+0x508`, the spark-loop block at
/// `+0x528` and the motion block at `+0x65C`.
///
/// # Safety
/// `actor` must point to writable `0x778`-byte storage and the main.dol
/// constructors must be available.
///
/// # Confidence
/// high - every store and constructor call is explicit. The class name is
/// `// inferred:` from the BRRES loader at `0x806D31B0`.
pub unsafe fn da_lift_remocon_xline_c(actor: usize) -> usize {
    abi_call1!(0x8006_6FC0, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, 0x8030_73C0);
    abi_call1!(0x800D_B130, actor + 0x3D0);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_AC38));
    DaLiftRemoconXline::at(actor).set_shared_table(crate::platform::rel(0x807F_AD20));
    DaLiftRemoconXline::at(actor).set_self_pointer(actor as u32);
    abi_call1!(0x8006_9020, actor + 0x460);
    DaLiftRemoconXline::at(actor).set_unk_47c(0);
    abi_call1!(0x8016_9CD0, actor + 0x480);
    abi_call1!(0x8016_8D10, actor + DaLiftRemoconXline::OFFSET_CLIP);
    DaLiftRemoconXline::at(actor).set_clip(crate::platform::rel(0x807E_3E98));
    DaLiftRemoconXline::at(actor).set_unk_4f8(0);
    DaLiftRemoconXline::at(actor).set_animation(0x8032_95D8);
    DaLiftRemoconXline::at(actor).set_unk_500(0);
    DaLiftRemoconXline::at(actor).set_unk_504(0);
    abi_call1!(0x8016_A5E0, actor + 0x508);
    DaLiftRemoconXline::at(actor).set_animation(0x8032_9548);
    DaLiftRemoconXline::at(actor).set_unk_524(0);
    abi_call1!(0x802D_7AA0, actor + DaLiftRemoconXline::OFFSET_SPARK_EFFECT);
    DaLiftRemoconXline::at(actor).set_unk_63c(0);
    DaLiftRemoconXline::at(actor).set_spark_effect(0x8032_9958);
    DaLiftRemoconXline::at(actor).set_unk_640(0);
    DaLiftRemoconXline::at(actor).set_unk_644(0);
    DaLiftRemoconXline::at(actor).set_unk_645(0);
    DaLiftRemoconXline::at(actor).set_unk_648(0);
    DaLiftRemoconXline::at(actor).set_unk_64c(0);
    abi_call1!(0x800C_0D70, actor + 0x65C);
    actor
}

/// Rebuilds the `remo_lift_line` transform and caches its translation.
///
/// # Original
/// `FUN_806D2F80`, `0x806D2F80`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d2f80_FUN_806d2f80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift_line` actor; position `+0xAC..+0xB4`, yaw
///   `+0x104`, matrix `+0x7C`, model `+0x480`, colour `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the matrix and model like the `remo_lift` pose update, then calls
/// `0x80168180` to sample the model transform and stores its three translation
/// words at `+0x650..+0x658`.
///
/// # Safety
/// `actor` must be live and the model block initialised.
///
/// # Confidence
/// high - the transform chain and the three cached words are explicit;
/// `0x80168180` is the same transform sampler used by the wave-25 lifts.
pub unsafe fn update_remo_xline_transform_806d2f80(actor: usize) {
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

    // observed: the C's `auStack_40[12]` plus `local_34`/`local_24`/`local_14`
    // form a 0x30-byte matrix whose row translations are at +0x0C/+0x1C/+0x2C.
    let mut transform = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call3!(0x8016_8180, actor + 0x480, 0, transform.as_mut_ptr() as u32);
    DaLiftRemoconXline::at(actor).spark_position().set_x(f32::from_bits(transform[3]));
    DaLiftRemoconXline::at(actor).spark_position().set_y(f32::from_bits(transform[7]));
    DaLiftRemoconXline::at(actor).spark_position().set_z(f32::from_bits(transform[11]));
}

/// Loads `g3d/remo_lift_line.brres` and binds its pane, mark and animation.
///
/// # Original
/// `FUN_806D31B0`, `0x806D31B0`, 440 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d31b0_FUN_806d31b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift_line` actor; accessor `+0x460`, resource
///   `+0x47C`, model `+0x480`, clip `+0x4C0`, animation `+0x4FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_remo_lift_line_807fabf8` from
/// `s_g3d_remo_lift_line_brres_807fabdc`, binds the model with priority
/// `0x23`, adds `s_change_mark_807fac08`, binds the animation with the shared
/// table `+0x454`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the mark and every binding call are explicit.
pub unsafe fn load_remo_xline_resources_806d31b0(actor: usize) {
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
        crate::platform::rel(0x807F_ABF8u32),
        crate::platform::rel(0x807F_ABDCu32)
    );
    crate::game::layouts::DaLiftRemoconXline::at(actor as usize).set_unk_47c(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftRemoconXline::OFFSET_UNK_47C, crate::platform::rel(0x807F_ABF8u32));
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
    abi_call2!(0x8016_A000, actor + 0x480, actor + DaLiftRemoconXline::OFFSET_SHARED_TABLE);

    let mark = abi_call2!(0x8023_A0B0, actor + DaLiftRemoconXline::OFFSET_UNK_47C, crate::platform::rel(0x807F_AC08u32));
    // observed: the same overlapping stack pair as 0x806D1B10.
    let mut model_pair = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_pair = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + DaLiftRemoconXline::OFFSET_CLIP,
        model_pair.as_mut_ptr() as u32,
        mark_pair.as_mut_ptr() as u32,
        actor + 0x460,
        0
    );
    let mut mark_slot = crate::platform::GuestLocal::new( [mark]);
    abi_call4!(
        0x8016_51F0,
        actor + DaLiftRemoconXline::OFFSET_CLIP,
        actor + 0x480,
        mark_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B5C0)),
        (actor + 0x480) as u32,
        (actor + DaLiftRemoconXline::OFFSET_CLIP) as u32,
    );

    let animated = abi_call2!(0x8023_A200, actor + DaLiftRemoconXline::OFFSET_UNK_47C, crate::platform::rel(0x807F_ABF8u32));
    crate::game::layouts::DaLiftRemoconXline::at(actor as usize).set_unk_4f8(animated);
    let mut animated_pair = crate::platform::GuestLocal::new( [model, mark]);
    let mut animated_record = crate::platform::GuestLocal::new( [animated, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + DaLiftRemoconXline::OFFSET_ANIMATION,
        animated_pair.as_mut_ptr() as u32,
        animated_record.as_mut_ptr() as u32,
        actor + 0x460,
        0,
        1
    );
    let mut animated_slot = crate::platform::GuestLocal::new( [crate::game::layouts::DaLiftRemoconXline::at(actor as usize).unk_4f8()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaLiftRemoconXline::OFFSET_ANIMATION,
        actor + 0x480,
        animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x480, 0x18, (actor + DaLiftRemoconXline::OFFSET_ANIMATION) as u32);
    let home = platform::read_f32(crate::platform::rel(0x807C_B5C8));
    call_f32_u32x2(0x8016_6EF0, home, (actor + DaLiftRemoconXline::OFFSET_ANIMATION) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + DaLiftRemoconXline::OFFSET_ANIMATION) as u32, 0);
    abi_call1!(0x8006_90E0, actor + 0x460);
}

/// Spawns the `Wm_en_burst_s` burst for the line lift.
///
/// # Original
/// `FUN_806D34B0`, `0x806D34B0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d34b0_FUN_806d34b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift_line` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016C890` with `s_Wm_en_burst_s_807fac14` and the position, whose
/// Z comes from `0x807CB5F8`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the string, position and spawn call are explicit.
pub unsafe fn spawn_remo_xline_burst_806d34b0(actor: usize) {
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_B5F8)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_AC14u32),
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Tracks the rider count and animation for the line lift.
///
/// # Original
/// `FUN_806D3540`, `0x806D3540`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d3540_FUN_806d3540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift_line` actor; rider byte `+0x430`, previous
///   count `+0x760`, transition word `+0x754`, animation `+0x4FC`, model
///   `+0x480`, clip `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors [`track_remo_lift_rider_806d1d30`] with the line actor's `+0x754`/`+0x760` fields and
/// the `0x807CB5E8`/`0x807CB5C8` constants; spawns the burst through
/// [`spawn_remo_xline_burst_806d34b0`] on count transitions.
///
/// # Safety
/// `actor` must be live; when `+0x430 != -1` the player table must contain that
/// slot.
///
/// # Confidence
/// medium - all branches, stores and constants are explicit; `0x8005F900`
/// prints no slot argument in this C file, so the rider byte is passed as the
/// slot.
pub unsafe fn track_remo_xline_rider_806d3540(actor: usize) {
    let rider = DaLiftRemoconXline::at(actor).unk_430() as i8;
    let mut count = 0u32;
    if rider != -1 {
        // observed: the C drops the index argument of 0x8005F900.
        let player = abi_call1!(0x8005_F900, rider as i32 as u32) as usize;
        let raw = DaPlBase::at(player).unk_14d4() as u8 as i8;
        count = raw.wrapping_add(1) as u32;
    }

    let previous = DaLiftRemoconXline::at(actor).previous_rider_count();
    if previous as i32 != count as i32 {
        if previous == 0 {
            DaLiftRemoconXline::at(actor).set_unk_4f4(1);
            DaLiftRemoconXline::at(actor).set_transition(1);
            crate::platform::in_frame(crate::platform::rel(0x806D_34B0u32), || spawn_remo_xline_burst_806d34b0(actor));
        } else if count == 0 {
            DaLiftRemoconXline::at(actor).set_unk_4f4(3);
            DaLiftRemoconXline::at(actor).set_transition(2);
            crate::platform::in_frame(crate::platform::rel(0x806D_34B0u32), || spawn_remo_xline_burst_806d34b0(actor));
        }
    }

    if DaLiftRemoconXline::at(actor).transition() != 2 {
        // observed: unsigned-int-to-double conversion, as in 0x806D1D30.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
            - read_f64(crate::platform::rel(0x807C_B5E8));
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + DaLiftRemoconXline::OFFSET_ANIMATION) as u32, 0);
    }
    DaLiftRemoconXline::at(actor).set_previous_rider_count((count as u8) as i8);

    if DaLiftRemoconXline::at(actor).transition() != 0 {
        vmethod0(actor + 0x480, 0x1C);
        if abi_call1!(0x8016_9020, actor + DaLiftRemoconXline::OFFSET_CLIP) != 0 {
            if DaLiftRemoconXline::at(actor).transition() == 2 {
                let home = platform::read_f32(crate::platform::rel(0x807C_B5C8));
                call_f32_u32x2(0x8016_6EF0, home, (actor + DaLiftRemoconXline::OFFSET_ANIMATION) as u32, 0);
            }
            DaLiftRemoconXline::at(actor).set_transition(0);
        }
    }
}

// ---------------------------------------------------------------------------
// Rider-list lift actor copies (0x806D39E0..0x806DB0B0)
// ---------------------------------------------------------------------------
//
// This window holds several instantiations of one small lift actor family. Every
// constructor in it builds the same skeleton:
//
// * the base constructor `0x80066FC0` plus an actor vtable at `+0x60`;
// * an NW4R child holder at `+0x3D4` (`0x80069020` reset, `0x80069060`
//   teardown);
// * a `0x40`-stride element array built by `0x802DC9A0` with the element
//   helpers `0x80169CD0` (init) and `0x80169D20` (destructor);
// * a second NW4R holder at `+0x508` (`0x800DB130` reset, `0x800DAE00` /
//   `0x800DAE80` / `0x800DAED0` teardown), widened with a `+0x57C` / `+0x56C`
//   motion block in the two largest copies;
// * an interface object at `+0x394` whose virtual `+0x18` switches state, and
//   the two player input masks `+0x358` / `+0x35C` gating those switches;
// * a rider chain walked through `+4` (rider) and `+0xC` (next) links.
//
// The class identity stays `// unknown:`: the constructors carry no string and
// no descriptor name, and the state objects they switch to (`0x8082D610`,
// `0x8082D690`, `0x8082D6D0`, `0x8082D7D0`, `0x8082D810`, `0x8082D868`,
// `0x8082D8A8`, `0x8082D928`, `0x8082D9A8`) are opaque data blobs. The sizes
// differ per copy (`0x590`, `0x5A0`, `0x5C0`, `0x5C8`, `0x608`), so each
// constructor is documented by its size and vtable rather than by a class name.
//
// The two burst helpers of the family (`0x806D4A20`, `0x806D7A30`) spawn
// `Wm_en_burst_ss` and are left untranslated: their exports are the
// paired-single failure class (`unaff_GQR0` + `ldexpf` + the `4 || 6` lane
// split) that wave 68 already recorded for `0x80651640`.

/// Plays the achievement cue and then calls the (truncated) settle body.
///
/// # Original
/// - Ghidra: `FUN_806d39e0` at `0x806D39E0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d39e0_FUN_806d39e0.c`
///
/// # Arguments
/// * `actor` - lift actor; rider byte `+0x430`, flag `+0x75C`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` at `+0x75C`, posts sound `0x2A6` through `0x80198C30` at the actor
/// position, then calls `0x806D38D0`, whose export is `halt_baddata`.
///
/// # Safety
/// `actor` must be live and the sound system initialised.
///
/// # Confidence
/// medium - the store, the handle lookup and the four sound arguments are
/// literal; the tail callee `0x806D38D0` cannot be reconstructed (`// partial:`
/// truncated export).
pub unsafe fn play_remo_xline_sound_and_shock_806d39e0(actor: usize) {
    DaLiftRemoconXline::at(actor).set_unk_75c(1);
    let slot = DaLiftRemoconXline::at(actor).unk_430() as i8;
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
    // partial: 0x806D38D0 decodes to halt_baddata in the export.
    abi_call1!(crate::platform::rel(0x806D_38D0), actor);
}

/// Counts two ticks after the achievement, then releases the rider animation.
///
/// # Original
/// - Ghidra: `FUN_806d3a60` at `0x806D3A60` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3a60_FUN_806d3a60.c`
///
/// # Arguments
/// * `actor` - lift actor; counter `+0x758`, rider byte `+0x430`, flag `+0x75C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments `+0x758`; after the second tick calls `0x800B3720(slot, 0xD, 0)`,
/// clears `+0x75C` and pins the counter at `2`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the counter, the comparison and the three writes are explicit; the
/// shape is identical to [`tick_achievement`] with animation id `0xD` instead of
/// `0xC`.
pub unsafe fn hide_remo_xline_fukidashi_after_ticks_806d3a60(actor: usize) {
    let next = DaLiftRemoconXline::at(actor).achievement_ticks() + 1;
    DaLiftRemoconXline::at(actor).set_achievement_ticks(next);
    if next > 1 {
        abi_call3!(
            0x800B_3720,
            DaLiftRemoconXline::at(actor).unk_430() as i8 as i32 as u32,
            0x0D,
            0
        );
        DaLiftRemoconXline::at(actor).set_unk_75c(0);
        DaLiftRemoconXline::at(actor).set_achievement_ticks(2);
    }
}

/// Per-frame rider pass: adopts the reported slot and switches state when the
/// attached-rider count reaches the target.
///
/// # Original
/// - Ghidra: `FUN_806d3b60` at `0x806D3B60` (152 bytes)
/// - Symbol: `daLiftRemoconXline_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3b60_FUN_806d3b60.c`
///
/// # Arguments
/// * `actor` - lift actor; rider byte `+0x430`, target count `+0x76A`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a 20-byte stack record through `0x800441E0`, counts the attached riders
/// with `0x806D3680`, adopts the reported slot byte (`-1` clears it, any other
/// value only replaces an unset byte), plays the achievement cue through
/// [`play_remo_xline_sound_and_shock_806d39e0`] and switches to `0x8082D610` when the count reaches
/// `+0x76A`; finally calls `0x806D3AC0`.
///
/// # Safety
/// `actor` must be live and the interface object valid.
///
/// # Confidence
/// medium - every call, offset and comparison is literal; the meaning of the
/// 20-byte record filled by `0x800441E0` and of `0x806D3AC0` is `// unknown:`.
pub unsafe fn execute_state_wait_806d3b60(actor: usize) {
    let mut report = crate::platform::GuestLocal::new( [0u8; 20]);
    abi_call2!(0x8004_41E0, actor, report.as_mut_ptr() as u32);
    let count = abi_call1!(crate::platform::rel(0x806D_3680), actor) as i32;
    let slot = report[0] as i8;
    if slot < 0 {
        crate::game::layouts::DaLiftRemoconXline::at(actor as usize).set_unk_430(0xFF);
    } else if (crate::game::layouts::DaLiftRemoconXline::at(actor as usize).unk_430() as i8) < 0 {
        crate::game::layouts::DaLiftRemoconXline::at(actor as usize).set_unk_430(slot as u8);
    }
    if (crate::game::layouts::DaLiftRemoconXline::at(actor as usize).unk_76a() as i32) <= count {
        crate::platform::in_frame(crate::platform::rel(0x806D_39E0u32), || play_remo_xline_sound_and_shock_806d39e0(actor));
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D610));
    }
    abi_call1!(crate::platform::rel(0x806D_3AC0), actor);
}

/// Spawns the `Wm_ob_cmnsparkloop` effect through the `+0x528` interface.
///
/// # Original
/// - Ghidra: `FUN_806d3510` at `0x806D3510` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3510_FUN_806d3510.c`
///
/// # Arguments
/// * `actor` - lift actor; effect interface `+0x528`, argument block `+0x650`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0xA0` of the object at `+0x528` with six arguments: the
/// interface itself, the effect name, one zero, the `+0x650` block and two final
/// zeroes.
///
/// # Safety
/// `actor` must be live and `+0x528` must hold a constructed effect interface.
///
/// # Confidence
/// medium - the six arguments and the virtual slot are literal, but Ghidra lost
/// the callee's jump table (`Too many branches`), so the argument roles stay
/// `// unknown:`.
pub unsafe fn spawn_spark_effect_806d3510(actor: usize) {
    let method = ptr_at(ptr_at(actor + DaLiftRemoconXline::OFFSET_SPARK_EFFECT) + 0xA0);
    abi_call6!(
        method,
        actor + DaLiftRemoconXline::OFFSET_SPARK_EFFECT,
        crate::platform::rel(0x807F_AC24u32), // observed: "Wm_ob_cmnsparkloop"
        0,
        actor + DaLiftRemoconXline::OFFSET_SPARK_POSITION,
        0,
        0
    );
}

/// Counts the riders attached to the actor's `+0x3E0` child list.
///
/// # Original
/// - Ghidra: `FUN_806d3680` at `0x806D3680` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3680_FUN_806d3680.c`
///
/// # Arguments
/// * `actor` - lift actor; child list head `+0x3E0`, height bias `+0x774`,
///   reported slot `+0x430`.
///
/// # Returns
/// The number of riders counted in the pass.
///
/// # Side effects
/// Walks the child chain (`+0x0C` next, `+0x04` actor) and classifies each child
/// by its `+0x38C` kind byte: kind `1` counts when virtual `+0xE0` of the child
/// vtable returns zero, and then posts animation `0x17` through `0x80056C70`;
/// kind `2` counts unconditionally; kind `3` counts only when
/// `0x8006EF40(child + 0x1EC, 0)` is non-zero, in which case the child's
/// `+0x459` byte receives the `node + 0x24 + actor + 0x774 < 0x807CB5C8` test
/// and `0x800656C0` is called with the actor's slot byte and a flag that is `1`
/// for kinds `0x193`, `0x191` and `0x3C`.
///
/// # Safety
/// `actor` and every node of the `+0x3E0` chain must be live.
///
/// # Confidence
/// medium - every offset, constant and call is literal; the export loads
/// `0x807CB5C8` and the sums through the paired-single prologue, so the
/// comparison is written in `f32`, which is the value the `lfs` pair produces.
pub unsafe fn count_remo_xline_riders_806d3680(actor: usize) -> i32 {
    let threshold = platform::read_f32(crate::platform::rel(0x807C_B5C8));
    let mut count = 0i32;
    let mut node = DaLiftRemoconXline::at(actor).child_list() as usize;
    while node != 0 {
        let child = DaLiftRemoconXlineNode::at(node).unk_4() as usize;
        let kind = DaLiftRemoconXlineChild::at(child).unk_38c();
        if kind == 1 {
            if actor_method0(child, 0xE0) == 0 {
                count += 1;
                abi_call2!(0x8005_6C70, child, 0x17);
            }
        } else if kind == 2 {
            count += 1;
        } else if kind == 3 && abi_call2!(0x8006_EF40, child + 0x1EC, 0) != 0 {
            let height =
                DaLiftRemoconXlineNode::at(node).unk_24() + DaLiftRemoconXline::at(actor).unk_774();
            DaLiftRemoconXlineChild::at(child).set_unk_459((height < threshold) as u8);

            // observed: the C tests 0x193, then 0x191, then 0x3C.
            let child_kind = DaLiftRemoconXlineChild::at(child).unk_8();
            let flag = if child_kind == 0x193 || child_kind == 0x191 || child_kind == 0x3C {
                1
            } else {
                0
            };
            abi_call3!(
                0x8006_56C0,
                child,
                DaLiftRemoconXline::at(actor).unk_430() as i8 as i32 as u32,
                flag
            );
        }
        node = DaLiftRemoconXlineNode::at(node).unk_c() as usize;
    }
    count
}

/// Turns the reported slot byte into a steering angle clamped to ±3000.
///
/// # Original
/// - Ghidra: `FUN_806d37d0` at `0x806D37D0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d37d0_FUN_806d37d0.c`
///
/// # Arguments
/// * `actor` - lift actor; reported slot byte `+0x430`.
///
/// # Returns
/// `0x800B3980(0x807CB5FC, 0x807CB600, slot)` as a `u32`; the caller uses the
/// low halfword. Values below `-3000` become `-3000` and values above `3000`
/// become `3000`.
///
/// # Side effects
/// None; the call is a pure query.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp bounds, both `f32` constants and the sign-extended slot byte
/// are literal.
pub unsafe fn compute_remo_xline_steering_806d37d0(actor: usize) -> u32 {
    let mut slot = DaLiftRemoconXline::at(actor).unk_430() as i8;
    if slot < 0 {
        slot = 0;
    }
    let raw = call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_B5FC)),
        platform::read_f32(crate::platform::rel(0x807C_B600)),
        slot as i32 as u32,
    );
    let measured = raw as i16;
    if measured < -3000 {
        0xFFFF_F448
    } else if measured > 3000 {
        3000
    } else {
        raw
    }
}

/// Adds a delta to the heading halfword at `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_806d3840` at `0x806D3840` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3840_FUN_806d3840.c`
///
/// # Arguments
/// * `actor` - lift actor; heading `+0x104`.
/// * `delta` - signed angle step.
///
/// # Returns
/// The new heading, sign-extended from the stored halfword.
///
/// # Side effects
/// Calls `0x8015F2E0(&heading, delta, 4, 0x1AC)`, which wraps the halfword around
/// the `0x1AC`-based angle range, then writes the result back to `+0x104`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the stack copy, the four call arguments and the write-back are
/// explicit.
pub unsafe fn rotate_remo_xline_heading_806d3840(actor: usize, delta: i16) -> i32 {
    let mut heading = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call4!(
        0x8015_F2E0,
        heading.as_mut_ptr() as u32,
        delta as i32 as u32,
        4,
        0x1AC
    );
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((heading[0]) as i16);
    heading[0] as i16 as i32
}

/// Tests whether a height lies inside the window held by `0x80429E00`.
///
/// # Original
/// - Ghidra: `FUN_806d3890` at `0x806D3890` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3890_FUN_806d3890.c`
///
/// # Arguments
/// * `value` - height to test.
///
/// # Returns
/// `1` when `base <= value <= base + span`, otherwise `0`, where `base` is the
/// `f32` at `+0x38` of the record whose pointer is at `0x80429E00`, and
/// `span` the `f32` at `+0x40`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80429E00` must be readable; the function reads two floats.
///
/// # Confidence
/// medium - both bounds and both comparisons are literal; the C declares the
/// argument `double`, but the value arrives in `f1` from an `lfs`, so it is a
/// single-precision height.
pub unsafe fn test_remo_xline_window_806d3890(value: f32) -> u32 {
    // `lwz r3,-0x6200(r3)`: `0x80429E00` holds a pointer to the record.
    let record = platform::read_u32(0x8042_9E00) as usize;
    let low = DBgParameter::at(record).x();
    let high = low + DBgParameter::at(record).width();
    (low <= value && value <= high) as u32
}

/// Latches the actor's slot and plays the achievement cue once per slot.
///
/// # Original
/// - Ghidra: `FUN_806d3900` at `0x806D3900` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3900_FUN_806d3900.c`
///
/// # Arguments
/// * `actor` - lift actor; latch `+0x750`, countdown `+0x758`, flag `+0x75C`.
/// * `slot` - reported player slot byte, or `-1`.
///
/// # Returns
/// `1` when the latch was empty (so the caller may adopt the slot), else `0`.
///
/// # Side effects
/// Clears `+0x750` when it is set, the slot is valid and `0x80043A30` agrees;
/// when the latch is clear and `slot` is not `-1`, it also clears
/// `+0x758`/`+0x75C`, calls
/// `0x800B3750(slot, 0xD, 0x14)`, and posts sound `0x2A7` through `0x80198C30`
/// with the handle from `0x80069530` and a position copied by `0x8006A4B0`.
///
/// # Safety
/// `actor` must be live; `slot` must be a valid player index when not `-1`.
///
/// # Confidence
/// high - every branch, store, constant and call argument is literal.
pub unsafe fn hide_remo_xline_fukidashi_806d3900(actor: usize, slot: i8) -> u32 {
    if DaLiftRemoconXline::at(actor).unk_750() != 0 && slot >= 0 && platform::call2(0x8004_3A30, actor as u32, slot as i32 as u32) != 0 {
        DaLiftRemoconXline::at(actor).set_unk_750(0);
    }
    if DaLiftRemoconXline::at(actor).unk_750() == 0 {
        if slot != -1 {
            DaLiftRemoconXline::at(actor).set_achievement_ticks(0);
            abi_call3!(0x800B_3750, slot as i32 as u32, 0x0D, 0x14);
            DaLiftRemoconXline::at(actor).set_unk_75c(0);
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

/// Steers the rider's turn rate from the slot byte and the player mask.
///
/// # Original
/// - Ghidra: `FUN_806d3c20` at `0x806D3C20` (784 bytes)
/// - Symbol: `daLiftRemoconXline_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3c20_FUN_806d3c20.c`
///
/// # Arguments
/// * `this` - ridden actor: slot byte `+0x430`, heading `+0x104`, turn rate
///   `+0xE8`, limit `+0xF4`, gate `+0x772`, latches `+0x750`/`+0x762`/`+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Latches the driver slot from the `0x800441E0` mask, computes the requested
/// rate from the signed heading (`0.071`/`1.35` over `3000`), clamps it to
/// `±(0.2 + 1.35)` and converts it into the `1024.0`-scaled angle word.
///
/// # Safety
/// `this` must be a live actor; the byte table at `0x807CB608` and the
/// `0x43300000_80000000` constants must be readable.
///
/// # Confidence
/// high - the two `2^52 + 2^31` conversions, the `0.0001`/`0.016` rate floor and
/// the `0x807CB608` bit-mask table are literal; the second `0x806D3900` call
/// receives the leftover `extsb` slot byte as its `r4`.
pub unsafe fn execute_state_move_806d3c20(this: usize) {
    let mut slot_out = crate::platform::GuestLocal::<u8>::new( 0u8);
    let mask = abi_call2!(
        0x8004_41E0,
        this,
        ((slot_out.as_mut_ptr() as *mut u8)) as u32
    ) as u8;
    abi_call1!(crate::platform::rel(0x806D_3680), this);

    if mask == 0 {
        if abi_call2!(
            crate::platform::rel(0x806D_3900),
            this,
            (crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8 as i32) as u32
        ) != 0
        {
            crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_430(0xFF);
        }
    } else {
        let slot = crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8;
        let bit = platform::read_u8((crate::platform::rel(0x807C_B608u32) as isize + slot as isize) as usize);
        if (mask & bit) == 0
            && slot != -1
            && abi_call2!(crate::platform::rel(0x806D_3900), this, slot as i32 as u32) != 0
        {
            crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_430(0xFF);
        }
        if (crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8) < 0 {
            crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_430(*slot_out);
            abi_call1!(crate::platform::rel(0x806D_39E0), this);
        }
        if crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8 == *slot_out as i8 {
            crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_750(1);
        }
    }

    if (crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8) < 0 || crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_772() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_B5C8)));
        abi_call2!(crate::platform::rel(0x806D_3840), this, 0);
        return;
    }

    let angle = abi_call1!(crate::platform::rel(0x806D_37D0), this) as u16 as i16;
    let previous = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
    let step = abi_call2!(crate::platform::rel(0x806D_3840), this, (-(angle as i32)) as u32) as u16 as i16;
    if (step > 0xB9F && previous < 0xBA1) || (step < -0xB9F && previous > -0xBA1) {
        abi_call2!(0x8004_39B0, this, mask as u32);
        abi_call1!(crate::platform::rel(0x806D_3A60), this);
    }

    let magnitude = (-(step as i32)) as i32 as f32;
    let three_thousand = 3000.0f32;
    let rate = (magnitude * platform::read_f32(crate::platform::rel(0x807C_B59C))) / three_thousand;
    let requested = (magnitude * platform::read_f32(crate::platform::rel(0x807C_B5A4))) / three_thousand;
    let zero = platform::read_f32(crate::platform::rel(0x807C_B5C8));
    let floor = platform::read_f32(crate::platform::rel(0x807C_B5A0));
    let mut fraction = rate.abs();
    if fraction < platform::read_f32(crate::platform::rel(0x807C_B610)) {
        fraction = zero;
    }
    if ((rate < zero && zero < requested) || (zero < rate && requested < zero))
        && fraction < floor
    {
        fraction = floor;
    }
    if call_f32x2_u32(0x8015_F470, requested, fraction.abs(), (this + DBaseActor::OFFSET_SPEED) as u32) == 0
        && fraction == zero
    {
        call_f32x2_u32(0x8015_F470, requested, floor, (this + DBaseActor::OFFSET_SPEED) as u32);
    }

    let limit =
        platform::read_f32(crate::platform::rel(0x807C_B614)) + platform::read_f32(crate::platform::rel(0x807C_B5A4));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(limit);
    if crate::game::layouts::DBaseActor::at(this as usize).speed().x() > limit {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(limit);
    } else if crate::game::layouts::DBaseActor::at(this as usize).speed().x() < -limit {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-limit);
    }

    let scaled = (crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_B618))) as i32;
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_764(scaled as u16);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_762((crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_762() as i16).wrapping_add(scaled as i16) as u16);
    abi_call1!(crate::platform::rel(0x806D_3AC0), this);
}

/// Initialises the `Wm_ob_cmnsparkloop` world-map object from its spawn word.
///
/// Reads the packed parameter word `+0x04` (loop count in bits 0..3, variant A
/// in bits 4..5, bit 8, variant B in bits 12..13, timer nibble in bits 16..19,
/// veto bit 20), seeds the three `1.0` phase words and the loop scale `+0x774`,
/// installs the phase/loop block through `0x800DB180`, then publishes the
/// variant bytes, the timer halfwords and the 3D loop arcs. Returns `1` on
/// success or `2` when the veto bit is set and `[0x80429F7C]+0xAF4` is negative.
///
/// # Original
/// - Ghidra: `FUN_806d29c0` at `0x806D29C0` (724 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d29c0_FUN_806d29c0.c`
///
/// # Arguments
/// * `this` - `Wm_ob_cmnsparkloop` object; vtable `0x807FAC38`, spawn word
///   `+0x004`, loop block `+0x65C`, message interface `+0x394`.
///
/// # Returns
/// `1` when the spawn completed, `2` when the negative-veto arm fired.
///
/// # Side effects
/// Writes the whole variant block, both loop arcs, and posts `0x8082D5D0` or
/// `0x8082D610` through vtable slot `+0x18`.
///
/// # Safety
/// `this` must be a freshly allocated `0x778`-byte object and `0x80429F7C` must
/// hold the global stage object.
///
/// # Confidence
/// high - every bit extraction, constant and store is literal; the four
/// `0x800DB180` floats are `0.0`, `0.0`, `8.0` and `-loop` read from
/// `0x807CB574`/`0x807CB578`/`0x807CB5C4`, and both BSS messages are static.
pub unsafe fn create_remo_line_lift_806d29c0(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x806D_31B0), this);
    abi_call1!(0x8004_3CA0, this);

    let packed = FBase::at(this).params();

    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(1.0);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(1.0);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(1.0);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_748(0);

    // observed: bits 0..3 through the standard biased u32 ladder; the value is
    // at most 15 so the round trip is exact.
    let count = (packed & 0xF) as f32;
    let span = platform::read_f32(crate::platform::rel(0x807C_B5AC))
        * (platform::read_f32(crate::platform::rel(0x807C_B5A8)) + count);
    // observed: `lfd` of the doubles 0.5 (0x807C_B5B0) and 4.0 (0x807C_B5B8),
    // `fneg`/`fmul`/`fsub` in double, then `frsp`.
    let scale = read_f64(crate::platform::rel(0x807C_B5B0)) * -(span as f64)
        - read_f64(crate::platform::rel(0x807C_B5B8));
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_774(scale as f32);

    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_41a(platform::read_u8(0x8042_9D28));

    // observed: f5 = `frsp f5,f0` (the stored +0x774) and f4 = `fneg f4,f5`
    // (0x806D2A7C..0x806D2A84); both reach 0x800DB180.
    let rounded = scale as f32 as f64;
    crate::platform::guest_fn!(
        0x800D_B180usize,
        fn(f64, f64, f64, f64, f64, u32, u32, u32, u32, u32)
    )(
        platform::read_f32(crate::platform::rel(0x807C_B574)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B578)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B5C4)) as f64,
        -rounded,
        rounded,
        (this + 0x3D0) as u32,
        this as u32,
        0u32,
        1u32,
        0u32,
    );

    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_438(crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_774());
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_434(1);

    if (packed & 0x10_0000) != 0 {
        let global = platform::read_u32(0x8042_9F7C) as usize;
        if Unk80429F7C::at(global).unk_af4() < 0 {
            return 2;
        }
    }

    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_430(0xFF);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_43c(0);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_B5C8)));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_B5C8)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(platform::read_f32(crate::platform::rel(0x807C_B5CC)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(platform::read_f32(crate::platform::rel(0x807C_B5AC)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    abi_call1!(0x800D_AE80, this + 0x3D0);

    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_770(crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_770() & 0x7F);

    let variant_a = (packed >> 4) & 3;
    if variant_a == 0 {
        crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76a(1);
    } else if variant_a == 1 {
        crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76a(platform::read_u32(0x8042_9CA0) as u8);
    }
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_748((packed >> 8) & 1);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76e(0);

    let variant_b = (packed >> 12) & 3;
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76b(variant_b as u8);
    if variant_b == 2 {
        crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76c(1);
    } else if variant_b == 3 {
        crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76c(platform::read_u32(0x8042_9CA0) as u8);
    }

    let mut nibble = (packed >> 16) & 0xF;
    if nibble == 0 {
        nibble = 5;
    }
    let half = (nibble << 6) as u16;
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_766(half);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_768(half);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76d(0);
    crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_76f(0);

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
    ]);
    call_f32_u32x4(
        0x800C_10F0,
        platform::read_f32(crate::platform::rel(0x807C_B5C8)),
        (this + 0x65C) as u32,
        position.as_mut_ptr() as u32,
        1u32,
        0u32,
    );

    let mut arc = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_B5C8)), 0.0f32]);
    arc[1] = span * platform::read_f32(crate::platform::rel(0x807C_B5D0)) - platform::read_f32(crate::platform::rel(0x807C_B5D4));
    abi_call3!(0x800C_1560, this + 0x65C, arc.as_mut_ptr(), 1u32);
    arc[1] = platform::read_f32(crate::platform::rel(0x807C_B5D4)) - span * platform::read_f32(crate::platform::rel(0x807C_B5D0));
    abi_call3!(0x800C_1560, this + 0x65C, arc.as_mut_ptr(), 2u32);
    abi_call1!(0x800C_1580, this + 0x65C);

    if variant_a == 2 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D610));
    } else {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D5D0));
    }
    1
}

/// Spawns effect kind `5` from the signed `+0x430` id.
///
/// # Original
/// - Ghidra: `FUN_806d38d0` at `0x806D38D0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d38d0_FUN_806d38d0.c`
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
pub unsafe fn start_remo_xline_rider_shock_806d38d0(this: usize) -> u32 {
    let id = crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8 as i32;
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

/// Releases the player slot named at `+0x430` and raises id `0xD` for it.
///
/// The third variant of the slot-release gate: pending word at `+0x75C`, and
/// the scene record at `0x8042A320 + slot * 0x23C` is released when its
/// `+0x381` gate byte is zero or its `+0x368` state word is `0xD`.
///
/// # Original
/// - Ghidra: `FUN_806d3ac0` at `0x806D3AC0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d3ac0_FUN_806d3ac0.c`
///
/// # Arguments
/// * `this` - actor holding the slot byte at `+0x430` and the pending word at
///   `+0x75C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0x75C`; may call `0x800B3600(slot, 0xD)`.
///
/// # Safety
/// `this` must be live and the scene table at `0x8042A320` initialised.
///
/// # Confidence
/// high - the tail branch `b 0x800B3600` at `0x806D3B34` and the `cmpwi
/// cr0,0,r0,13` gate are literal.
pub unsafe fn show_remo_xline_fukidashi_806d3ac0(this: usize) {
    let slot = crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_430() as i8;
    let mut release = false;
    if slot == -1 {
        crate::game::layouts::DaLiftRemoconXline::at(this as usize).set_unk_75c(0);
    } else if crate::game::layouts::DaLiftRemoconXline::at(this as usize).unk_75c() != 0 {
        let players = platform::read_u32(0x8042_A320) as usize;
        let record = players + slot as i32 as usize * 0x23C;
        if DaLiftRemoconXlineRecord::at(record as usize).unk_381() == 0 {
            release = true;
        } else if DaLiftRemoconXlineRecord::at(record as usize).unk_368() == 0xD {
            release = true;
        }
    }
    if release {
        abi_call2!(0x800B_3600, slot as i32 as u32, 0xD);
    }
}

/// Queries the ground probe under the actor and stamps a hit panel.
///
/// Builds the two-word point `(+0xAC, +0xB0)` and calls `0x800EB930` with the
/// global collision owner, the layer byte `+0x38F` and four output slots. A
/// scene state of `3` at `+0x9002C` of the scene object whose pointer is at
/// `0x80429DD0` sets bit 1 and overrides the
/// returned height with the scene's `+0x8FEC4` value; when the height falls in
/// `[min(+0xBC, +0xB0), max(...))` the panel `(+0xAC, height, 6500.0)` is sent
/// to `0x80065DC0` with scale `1.3`.
///
/// # Original
/// - Ghidra: `FUN_806d3370` at `0x806D_3370` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806d3370_FUN_806d3370.c`
/// - Raw words: `stfs` of `+0xAC`/`+0xB0` to `r1+0x10`/`r1+0x14`; the
///   `0x800EB930` call takes `r3=0x8042A100`, `r4=&point`, `r5=r1+0x18`,
///   `r6=&height`, `r7=r1+0x8`, `r8=+0x38F`; `X31_954` is `extsb` on the
///   returned status; `fcmpo`/`cror` pairs fold to `min <= h < max`
///   (`806d3420..806d345c`); `lfs 0x807CB5F0` (`6500.0`) and
///   `lfs 0x807CB5F4` (`1.3`) are the panel z and the scale.
///
/// # Arguments
/// * `this` - live actor; point `+0xAC`/`+0xB0`, other edge `+0xBC`, layer
///   `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800EB930` with five writable stack slots and, on a hit, one
/// `0x80065DC0` panel.
///
/// # Safety
/// `this` must be live and the scene global at `0x80429DD0` loaded.
///
/// # Confidence
/// high - the argument list, both bounds, the `6500.0` panel depth and `1.3`
/// scale are literal. The probe's `f1` result is deliberately not modelled: the
/// only two reads of it (`flags == 2` and `flags == 3`) are both guarded by the
/// scene bit that reloads `f1` from `scene+0x8FEC4` first, so the value is dead.
pub unsafe fn splash_on_remo_xline_water_cross_806d3370(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
    ]);
    let mut extent = crate::platform::GuestLocal::new( [0f32; 2]);
    let mut height = crate::platform::GuestLocal::<f32>::new( 0f32);
    let mut scratch = crate::platform::GuestLocal::new( [0f32; 2]);
    let probe = abi_call6!(
        0x800E_B930,
        platform::read_u32(0x8042_A100),
        point.as_mut_ptr(),
        extent.as_mut_ptr(),
        (height.as_mut_ptr() as *mut f32),
        scratch.as_mut_ptr(),
        crate::game::layouts::DActor::at(this as usize).layer()
    );

    let mut flags = if (probe as u8 as i8) == 1 { 1u32 } else { 0u32 };

    let scene = platform::read_u32(0x8042_9DD0) as usize;
    let mut override_height = 0f32;
    if DBg::at(scene).unk_9002c() == 3 {
        override_height = DBg::at(scene).unk_8fec4();
        flags |= 2;
    }
    if flags == 2 {
        *height = override_height;
    } else if flags == 3 && *height <= override_height {
        *height = override_height;
    }

    if flags != 0 {
        let lower = crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y();
        let upper = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        if (lower <= *height && *height < upper) || (upper <= *height && *height < lower) {
            let panel = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                *height,
                platform::read_f32(crate::platform::rel(0x807C_B5F0)), // observed: 6500.0
            ]);
            call_f32_u32x2(
                0x8006_5DC0,
                platform::read_f32(crate::platform::rel(0x807C_B5F4)), // observed: 1.3
                this as u32,
                panel.as_ptr() as u32,
            );
        }
    }
}


/// Releases one lift actor of the `0x5C8`-byte copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806d4330` at `0x806D4330` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4330_FUN_806d4330.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of this family; `free` must reflect whether
/// the allocation is heap-owned.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_state_id_806d4330(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Allocates `0x778` bytes and runs the constructor at `0x806D2870`.
///
/// # Original
/// - Ghidra: `FUN_806d2840` at `0x806D2840` (48 bytes)
/// - Symbol: `daLiftRemoconXline_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d2840_FUN_806d2840.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x778)` and, when the result is non-null, calls
/// `0x806D2870` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x806D2870` must accept the
/// `0x778`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn class_init_806d2840() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x778) as usize;
    if object != 0 {
        abi_call1!(crate::platform::rel(0x806D_2870), object);
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d4450` at `0x806D4450` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4450_FUN_806d4450.c`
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
pub unsafe fn call_interface_slot_18_806d4450(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d4480` at `0x806D4480` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4480_FUN_806d4480.c`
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
pub unsafe fn call_interface_slot_24_806d4480(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
