//! `dEffWaterSplash_c`: 4 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DEffWaterSplash, SStageInfoS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80091FB0
// ---------------------------------------------------------------------------

/// Snaps the water-wave block to the ground and flips it once it settles.
///
/// # Original
/// - Ghidra: `FUN_80091fb0` at `0x80091FB0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091fb0_FUN_80091fb0.c`
/// - observed: calls `0x80092150(this)`, then virtual slot `+0xB0` of the
///   interface at `+0x68` with `(this+0x68, this+4, 0, this+0x28)`. If that
///   call returns zero, `+0x50` is set to `1` (the original tests
///   `countLeadingZeros(result) >> 5`, which is true only for zero).
///
/// # Arguments
/// - `this`: water-wave block object.
///
/// # Side effects
/// Calls the interface callback and writes `+0x50`.
///
/// # Safety
/// `this+0x68` must point at a live interface with a callable `+0xB0` slot.
///
/// # Confidence
/// medium - the indirect slot is explicit; the interface type is unknown.
pub unsafe fn stage_block_waterwave_step(this: usize) {
    stage_block_waterwave_ground_snap(this);
    let owner = this + DEffWaterSplash::OFFSET_UNK_68;
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let slot = read_u32(vtable + crate::game::vslot::D_EF_FOLLOW_EFFECT_FOLLOW) as usize;
    let result = platform::call4(
        slot,
        owner as u32,
        (this + DEffWaterSplash::OFFSET_UNK_4) as u32,
        0,
        (this + DEffWaterSplash::OFFSET_UNK_28) as u32,
    );
    if result == 0 {
        DEffWaterSplash::at(this).set_unk_50(1);
    }
}

// ---------------------------------------------------------------------------
// 0x80092030
// ---------------------------------------------------------------------------

/// Submits the water-wave effect selected by the block mode.
///
/// # Original
/// - Ghidra: `FUN_80092030` at `0x80092030` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092030_FUN_80092030.c`
/// - observed: in stage 7 area 2, mode 4 scales the three offsets at
///   `+0x28..+0x30` by `r2-0x6F38` (`0.6f`) and mode 5 becomes mode 4. Modes
///   6 and 7 call `0x8016C890(name, 0, &position, 0, &offset)`; every other
///   mode calls virtual slot `+0xA0` of `+0x68` with the same arguments plus
///   the interface as `r3`. The name comes from `0x803115C8[mode]`.
///
/// # Arguments
/// - `this`: water-wave block object.
///
/// # Returns
/// `1` when the direct `0x8016C890` path ran (modes 6/7), otherwise `0`.
///
/// # Side effects
/// May write `+0x60` (mode 5 -> 4) and calls the effect submitter.
///
/// # Safety
/// `this+0x68` must be live and the stage-info pointer readable.
///
/// # Confidence
/// medium - the mode/name selection is observed; the effect name table and the
/// interface slot are inferred from call sites.
pub unsafe fn stage_block_waterwave_effect(this: usize) -> u32 {
    let eff_water_splash = DEffWaterSplash::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        eff_water_splash.unk_4(),
        crate::game::layouts::RecStageBlockWaterwaveEffectThis::at(this as usize).unk_8(),
        eff_water_splash.unk_c(),
    ]);
    let mut offset = crate::platform::GuestLocal::new( [
        eff_water_splash.unk_28(),
        eff_water_splash.unk_2c(),
        eff_water_splash.unk_30(),
    ]);
    let info = read_u32(G_STAGE_INFO) as usize;
    if info != 0 && SStageInfoS::at(info as usize).stage_id() == 7 && SStageInfoS::at(info as usize).area_id() == 2 {
        if eff_water_splash.unk_60() == 4 {
            let scale = read_f32(W29_F_WATER_SCALE);
            offset[0] *= scale;
            offset[1] *= scale;
            offset[2] *= scale;
        }
        if eff_water_splash.unk_60() == 5 {
            crate::game::layouts::RecStageBlockWaterwaveEffectThis::at(this as usize).set_unk_60( 4);
        }
    }
    let mode = eff_water_splash.unk_60();
    let name = crate::game::layouts::GlbW29WaterwaveNamesAt803115c8::at(W29_WATERWAVE_NAMES as usize).unk_0(mode as usize);
    let direct = (mode as u32).wrapping_sub(6) <= 1;
    if !direct {
        let owner = this + DEffWaterSplash::OFFSET_UNK_68;
        let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
        let slot = read_u32(vtable + crate::game::vslot::D_EF_FOLLOW_EFFECT_CREATE_EFFECT) as usize;
        platform::call6(
            slot,
            owner as u32,
            name,
            0,
            position.as_mut_ptr() as u32,
            0,
            offset.as_mut_ptr() as u32,
        );
    } else {
        platform::call5(
            W29_EFFECT_PATH,
            name,
            0,
            position.as_mut_ptr() as u32,
            0,
            offset.as_mut_ptr() as u32,
        );
    }
    direct as u32
}

// ---------------------------------------------------------------------------
// 0x80092150
// ---------------------------------------------------------------------------

/// Probes downward for the water-wave ground surface.
///
/// # Original
/// - Ghidra: `FUN_80092150` at `0x80092150` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092150_FUN_80092150.c`
/// - observed: starts at `y - 8.0f` (`r2-0x6F30`) and retries up to five times,
///   adding `4.0f` (`r2-0x6F2C`) per attempt, through `0x80075270(x, y,
///   flags, &result)`. Status `1`/`3` writes the resulting y back at `+0x08`;
///   status `2` stops without writing. The result word starts at
///   `r2-0x6F34` (`0.0f`).
/// - observed: the `unaff_GQR0`/`ldexpf` guards around the loads are treated as
///   load-format artefacts; the arithmetic is single precision.
///
/// # Arguments
/// - `this`: water-wave block object.
///
/// # Side effects
/// Writes `+0x08` when the probe returns a finite surface.
///
/// # Safety
/// `this+0x04..+0x08` must be readable/writable; the probe must be callable.
///
/// # Confidence
/// medium - the retry loop is literal; the probe status meanings are inferred
/// from the branch structure.
pub unsafe fn stage_block_waterwave_ground_snap(this: usize) {
    let eff_water_splash = DEffWaterSplash::at(this);
    let mut result = crate::platform::GuestLocal::new( [read_u32(W29_F_PROBE_ZERO), 0, 0, 0]);
    let step = read_f32(W29_F_GROUND_STEP) as f64;
    let mut y = eff_water_splash.unk_8() - read_f32(W29_F_GROUND_FIRST);
    let mut retry = 0;
    loop {
        let probe_y = y as f64;
        let status = call_f32x2_u32x2(
            0x8007_5270,
            crate::game::layouts::RecStageBlockWaterwaveGroundSnapThis::at(this as usize).unk_4(),
            y,
            eff_water_splash.unk_64() & 0xFF,
            result.as_mut_ptr() as u32,
        );
        if status != 0 {
            if status != 2 {
                eff_water_splash.set_unk_8(f32::from_bits(result[0]));
            }
            break;
        }
        retry += 1;
        y = (probe_y + step) as f32;
        if retry >= 5 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80092200
// ---------------------------------------------------------------------------

/// Destroying destructor of a block variant.
///
/// # Original
/// - Ghidra: `FUN_80092200` at `0x80092200` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80092200_FUN_80092200.c`
/// - observed: releases the `+0x68` subobject, reinstalls
///   `&DAT_8031133C`, unlinks the list node at `+0x54`, and releases the object
///   when the size argument is positive.
///
/// # Arguments
/// - `this`: object to destroy.
/// - `size`: when positive, call `0x802B9280(this)`.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a live block object and `this+0x68` a constructed subobject.
///
/// # Confidence
/// high - the destructor sequence is literal.
pub unsafe fn stage_block_variant_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        if this + DEffWaterSplash::OFFSET_UNK_68 != 0 {
            platform::call2(W29_SUBOBJECT_DTOR, (this + DEffWaterSplash::OFFSET_UNK_68) as u32, 0);
        }
        if this != 0 {
            DEffWaterSplash::at(this).set_unk_0(STAGE_BLOCK_VTABLE as u32);
            platform::call2(LIST_REMOVE, STAGE_BLOCK_LIST as u32, (this + DEffWaterSplash::OFFSET_UNK_54) as u32);
        }
        if size > 0 {
            platform::call1(DELETE_ONE, this as u32);
        }
    }
    this
}
