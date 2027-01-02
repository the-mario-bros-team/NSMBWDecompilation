//! `daPlyIce_c`: 10 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaPlyIceC};
use crate::game::layouts::{DActor, DBaseActor, DaPlyIce};
use crate::game::worldmap::*;


/// Copies the actor position and angles into the layout transform, then
/// commits it.
///
/// Calls `0x80064AF0(+0xAC, +0x100, 1)` (the position/angle preprocessing
/// helper), then `0x801C0BD0(x, y - 4.0, z, +0x7C)` to build the base
/// transform. The angle halfwords at `+0x100`, `+0x102`, `+0x104` are applied
/// through `0x8016ECB0`, `0x8016EDD0` and `0x8016EEF0`; the order is
/// `+0x102`, `+0x100`, `+0x104`, matching the Ghidra temporary order. Finally
/// `0x8016A170`, `0x8016A150` and `0x8016A1A0` bind the transform to the
/// `+0x3B4` layout and virtual slot `+0x14` commits it.
///
/// # Original
/// - Ghidra: `FUN_8014B060` at `0x8014B060` (204 bytes)
/// - Symbol: `daPlyIce_c::draw()`
/// - Evidence: `work/ghidra/main-gb/export/8014b060_FUN_8014b060.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// `1` in `r3`, as in the original.
///
/// # Side effects
/// Writes the layout transform at `+0x7C`, the copied scale at `+0x508`, and
/// invokes one virtual method on the `+0x3B4` layout object.
///
/// # Safety
/// `player + 0x7C` and `player + 0x3B4` must be valid NW4R layout objects and
/// the helpers must accept the pointers shown.
///
/// # Confidence
/// high for the call order and arguments (they are explicit in the evidence);
/// medium for the "layout transform" naming.
pub unsafe fn wm_player_update_transform(player: usize) -> u32 {
    platform::call3(
        FUN_80064AF0,
        (player + 0xAC) as u32,
        (player + 0x100) as u32,
        1,
    );
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        DBaseActor::at(player).pos().x() as f64,
        (read_f32(R2_567C_NEG4) + DBaseActor::at(player).pos().y()) as f64,
        DBaseActor::at(player).pos().z() as f64,
        (player + 0x7C) as u32,
    );
    // observed: each halfword is copied to a stack slot and passed by address;
    // the big-endian bytes are built explicitly so the host layout does not
    // leak into the callee read.
    let angle_z = crate::platform::GuestLocal::new( ((DBaseActor::at(player).angle().y()) as u16).to_be_bytes());
    platform::call2(FUN_8016EDD0, (player + 0x7C) as u32, angle_z.as_ptr() as u32);
    let angle_x = crate::platform::GuestLocal::new( ((DBaseActor::at(player).angle().x()) as u16).to_be_bytes());
    platform::call2(FUN_8016ECB0, (player + 0x7C) as u32, angle_x.as_ptr() as u32);
    let angle_y = crate::platform::GuestLocal::new( ((DBaseActor::at(player).angle().z()) as u16).to_be_bytes());
    platform::call2(FUN_8016EEF0, (player + 0x7C) as u32, angle_y.as_ptr() as u32);
    platform::call2(FUN_8016A170, (player + 0x3B4) as u32, (player + 0x7C) as u32);
    platform::call2(FUN_8016A150, (player + 0x3B4) as u32, (player + 0x508) as u32);
    platform::call2(FUN_8016A1A0, (player + 0x3B4) as u32, 0);
    let _ = vcall0(player + 0x3B4, 0x14);
    1
}

/// Rebuilds the map object's matrix, model binding and sound state.
///
/// When `0x80162590(object)` returns an owner, the helper writes the
/// `1.1f`/`0.5f` scale to `+0x508..+0x510`, builds the five float pairs used
/// by `0x8007FAD0`, installs the `0x568` texture id, binds the model and
/// starts the two sound components. With no owner it simply resets
/// `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_8014A960` at `0x8014A960` (396 bytes)
/// - Symbol: `daPlyIce_c::create()`
/// - Evidence: `work/ghidra/main-gb/export/8014a960_FUN_8014a960.c`
///
/// # Arguments
/// * `object` - map object built by [`wm_map_object_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the scale and matrix fields, rebinds `+0x3B4`/`+0x3F8`, and starts
/// the sound object at `+0x520`.
///
/// # Safety
/// `object` must be a live map object and the layout pointers at `+0x3B4`,
/// `+0x3F8` and `+0x424` must be initialised.
///
/// # Confidence
/// high - the arithmetic, stack array and call order are explicit. The dropped
/// argument of `0x8014AAF0` is passed as `object` because it is the only live
/// object in `r3` at that point.
pub unsafe fn wm_map_object_refresh(object: usize) -> u32 {
    platform::call1(FUN_8014AAF0, object as u32);
    if platform::call1(FUN_80162590, object as u32) == 0 {
        platform::call1(FUN_80162510, object as u32);
        return 1;
    }
    let one = read_f32(R2_5688_1_1);
    DaPlyIce::at(object).set_unk_508(one);
    DaPlyIce::at(object).set_unk_50c(one);
    DaPlyIce::at(object).set_unk_510(one);
    let half = read_f32(R2_5684_HALF);
    let g0 = read_f32(G_80358B6C);
    let g1 = read_f32(G_80358B70);
    let mut values = crate::platform::GuestLocal::new( [0.0f32; 8]);
    values[0] = g0 * one * half;
                          // local_40
    // 0x8014AA10: f2 = r2-0x567C + g1*one*half is the centre offset and is stored to
    // +0xD4 only. 0x8014AA28/0x8014AA3C: the word at sp+0x14 is f0 = -(g1*one*half) + f2.
    let centre_y = read_f32(R2_567C_NEG4) + g1 * one * half;
    let low = -g1 * one * half + centre_y;
    values[1] = low; // local_3c
    values[2] = -values[0];
                               // local_38
    values[3] = g1 * one * half + centre_y;
              // local_34
    values[4] = values[0];
                                // local_30
    values[5] = low;
             // local_2c
    values[6] = values[2];
                                // local_28
    values[7] = values[3];
                                // local_24
    let zero = platform::read_u32(R2_5680_ZERO);
    DBaseActor::at(object).center_offset().set_x(f32::from_bits(zero));
    DBaseActor::at(object).center_offset().set_z(f32::from_bits(zero));
    DBaseActor::at(object).center_offset().set_y(centre_y);
    // 0x8007FAD0 reads param_3[0..1] and param_4[0..1]; the original passes
    // &local_38 (values[2]) and &local_40 (values[0]).
    let bind = crate::platform::guest_fn!(FUN_8007FAD0, fn(usize, usize, usize, usize, usize, usize, usize, u32, u8, u32));
    bind(
        object + 0x424,
        object,
        values.as_ptr().add(2) as usize,
        values.as_ptr() as usize,
        FUN_8014B000,
        FUN_8014B020,
        FUN_8014B040,
        1,
        DActor::at(object).layer(),
        0,
    );
    DaPlyIce::at(object).set_unk_4f4(0x568);
    platform::call1(FUN_8007F900, (object + 0x424) as u32);
    platform::call3(FUN_80167B60, (object + 0x3F8) as u32, 0, 0);
    let model = crate::platform::guest_fn!(FUN_80169F80, fn(f64, usize, usize));
    model(
        read_f32(R2_568C_ONE) as f64,
        object + 0x3B4,
        object + 0x3F8,
    );
    platform::call3(FUN_800B80E0, (object + 0x520) as u32, 1, 0);
    platform::call2(FUN_800B8250, (object + 0x520) as u32, 0);
    platform::call2(FUN_800B8250, (object + 0x520) as u32, 1);
    DaPlyIce::at(object).set_unk_514(read_f32(R2_5698_180) as u32);
    1
}

/// Plays the map object's exit cue, posts a sound event and releases its owner.
///
/// When `0x80162590(object)` returns an owner, the owner's virtual slot
/// `+0x6C` supplies a character byte for the sound call. The 16-byte stack
/// record filled by `0x8006A4B0` is posted through `0x80198C30`, then the
/// object clears bit `2` of `+0x520` and stops the two sound components.
///
/// # Original
/// - Ghidra: `FUN_8014AE30` at `0x8014AE30` (188 bytes)
/// - Symbol: `daPlyIce_c::setDamageBreakIce()`
/// - Evidence: `work/ghidra/main-gb/export/8014ae30_FUN_8014ae30.c`
///
/// # Arguments
/// * `object` - live map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays a character sound, posts event id `0x26C`, clears `+0x520` bit 2 and
/// releases the owner.
///
/// # Safety
/// The owner returned by `0x80162590` must have a readable vtable; the sound
/// words in SDA must be initialised.
///
/// # Confidence
/// high - every call, flag clear and field offset is explicit.
pub unsafe fn wm_map_object_exit_effect(object: usize) {
    let owner = platform::call1(FUN_80162590, object as u32);
    if owner != 0 {
        let name = vcall60_0(owner as usize, 0x6C) as usize;
        platform::call5(
            FUN_800D8BB0,
            platform::read_u32(SDA_5678_WORD),
            platform::read_u8(name) as i8 as i32 as u32,
            4,
            0,
            0,
        );
    }
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        (object + 0xAC) as u32,
    );
    platform::call4(
        FUN_80198C30,
        platform::read_u32(SDA_5920_WORD),
        0x26C,
        record.as_ptr() as u32,
        0,
    );
    DaPlyIce::at(object).set_unk_520(DaPlyIce::at(object).unk_520() & 0xFFFF_FFFD);
    platform::call2(FUN_800B8250, (object + 0x520) as u32, 2);
    platform::call1(FUN_800B82D0, (object + 0x520) as u32);
    platform::call1(FUN_80162510, object as u32);
}

/// Second exit path: additionally calls `0x80139460(owner)` before the cue.
///
/// # Original
/// - Ghidra: `FUN_8014AEF0` at `0x8014AEF0` (200 bytes)
/// - Symbol: `daPlyIce_c::setRevivalBreakIce()`
/// - Evidence: `work/ghidra/main-gb/export/8014aef0_FUN_8014aef0.c`
///
/// # Arguments
/// * `object` - live map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the mode-3 reset, then the same sound, event and release sequence as
/// [`wm_map_object_exit_effect`].
///
/// # Safety
/// Same requirements as [`wm_map_object_exit_effect`].
///
/// # Confidence
/// high - identical to `0x8014AE30` apart from the explicit reset call.
pub unsafe fn wm_map_object_exit_effect_b(object: usize) {
    let owner = platform::call1(FUN_80162590, object as u32);
    if owner != 0 {
        platform::call1(FUN_80139460, owner);
        let name = vcall60_0(owner as usize, 0x6C) as usize;
        platform::call5(
            FUN_800D8BB0,
            platform::read_u32(SDA_5678_WORD),
            platform::read_u8(name) as i8 as i32 as u32,
            4,
            0,
            0,
        );
    }
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        (object + 0xAC) as u32,
    );
    platform::call4(
        FUN_80198C30,
        platform::read_u32(SDA_5920_WORD),
        0x26C,
        record.as_ptr() as u32,
        0,
    );
    DaPlyIce::at(object).set_unk_520(DaPlyIce::at(object).unk_520() & 0xFFFF_FFFD);
    platform::call2(FUN_800B8250, (object + 0x520) as u32, 2);
    platform::call1(FUN_800B82D0, (object + 0x520) as u32);
    platform::call1(FUN_80162510, object as u32);
}

/// Runs [`wm_map_object_exit_effect`] only when the `0xE` bits of `+0x4FC`
/// are set, and returns that test.
///
/// # Original
/// - Ghidra: `FUN_8014AFC0` at `0x8014AFC0` (56 bytes)
/// - Symbol: `daPlyIce_c::callBackCommon(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8014afc0_FUN_8014afc0.c`
///
/// # Arguments
/// * `object` - live map object.
///
/// # Returns
/// `true` when any of bits `1..3` of `+0x4FC` is set.
///
/// # Side effects
/// May run the full exit path.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the mask test and conditional call are explicit. The dropped `r3`
/// argument of `0x8014AE30` is passed as `object`.
pub unsafe fn wm_map_object_exit_if_flagged(object: usize) -> bool {
    let flagged = (DaPlyIceC::at(object).unk_4fc() & 0xE) != 0;
    if flagged {
        wm_map_object_exit_effect(object);
    }
    flagged
}

/// Loads the ice map object's model and layout records.
///
/// # Original
/// - Ghidra: `FUN_8014AAF0` at `0x8014AAF0` (252 bytes)
/// - Symbol: `daPlyIce_c::createModel()`
/// - Evidence: `work/ghidra/main-gb/export/8014aaf0_FUN_8014aaf0.c`
///
/// # Arguments
/// * `object` - ice map object; `+0x394` is its name/transform record,
///   `+0x3B0`/`+0x3B4` receive the archive and model and `+0x3F4`/`+0x3F8` the
///   layout.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the `"g3d_ice_brres"` archive through the `r13 - 0x5648` loader,
/// builds the `0x20`-byte model record and the layout record, then closes the
/// `+0x394` name component.
///
/// # Safety
/// `object` must be live and the archive loader global must be initialised.
///
/// # Confidence
/// medium - every call and offset is literal; this is the `+0x3B0` variant of
/// wave 94's `+0x3EC` loader and the two `r13 - 0x62E8`/`- 0x62E4` name slots
/// are read as word pointers.
pub unsafe fn da_ply_ice_create_model(object: usize) {
    platform::call5(
        W94_FUN_800690C0,
        (object + 0x394) as u32,
        0xFFFF_FFFF,
        W89_DATA_80377C48 as u32,
        0,
        0x20,
    );
    let loader = platform::read_u32(W89_SDA_5648) as usize;
    let archive = platform::call3(
        W89_FUN_800DF180,
        (loader + 4) as u32,
        W101_SDA_62E0 as u32,
        W101_STR_80326624 as u32,
    );
    DaPlyIce::at(object).set_unk_3b0(archive);
    let model = platform::call2(
        W94_FUN_80239E30,
        (object + 0x3B0) as u32,
        platform::read_u32(W101_SDA_62E8),
    );
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call6(
        W94_FUN_80169D90,
        (object + 0x3B4) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        (object + 0x394) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W94_FUN_80064BF0, (object + 0x3B4) as u32);
    let layout = platform::call2(
        W94_FUN_8023A270,
        (object + 0x3B0) as u32,
        platform::read_u32(W101_SDA_62E4),
    );
    DaPlyIce::at(object).set_unk_3f4(layout);
    let mut layout_word = crate::platform::GuestLocal::new( layout);
    platform::call6(
        W94_FUN_80167420,
        (object + 0x3F8) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((layout_word.as_mut_ptr() as *mut u32)) as u32,
        (object + 0x394) as u32,
        0,
        1,
    );
    let mut layout_copy = crate::platform::GuestLocal::new( DaPlyIce::at(object).unk_3f4());
    platform::call5(
        W94_FUN_80167800,
        (object + 0x3F8) as u32,
        (object + 0x3B4) as u32,
        ((layout_copy.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );
    platform::call1(W94_FUN_8016A8E0, (object + 0x394) as u32);
}

/// Forwards to the shared map-object exit path.
///
/// # Original
/// - Ghidra: `FUN_8014B000` at `0x8014B000` (32 bytes)
/// - Symbol: `daPlyIce_c::callBackFoot(dActor_c*, dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8014b000_FUN_8014b000.c`
///
/// # Arguments
/// * `this` - map object; Ghidra prints the call as `FUN_8014AFC0()` with the
///   pointer still in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`wm_map_object_exit_if_flagged`] on `this`.
///
/// # Safety
/// `this` must be a live map object.
///
/// # Confidence
/// medium - the body is one call, but the argument is implicit in the export.
pub unsafe fn da_ply_ice_call_back_foot(this: usize) {
    platform::call1(W101_FUN_8014AFC0, this as u32);
}

/// Forwards to the shared map-object exit path.
///
/// # Original
/// - Ghidra: `FUN_8014B020` at `0x8014B020` (32 bytes)
/// - Symbol: `daPlyIce_c::callBackHead(dActor_c*, dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8014b020_FUN_8014b020.c`
///
/// # Arguments
/// * `this` - map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`wm_map_object_exit_if_flagged`] on `this`.
///
/// # Safety
/// `this` must be a live map object.
///
/// # Confidence
/// medium - the body is one call, but the argument is implicit in the export.
pub unsafe fn da_ply_ice_call_back_head(this: usize) {
    platform::call1(W101_FUN_8014AFC0, this as u32);
}

/// Forwards to the shared map-object exit path.
///
/// # Original
/// - Ghidra: `FUN_8014B040` at `0x8014B040` (32 bytes)
/// - Symbol: `daPlyIce_c::callBackWall(dActor_c*, dActor_c*, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8014b040_FUN_8014b040.c`
///
/// # Arguments
/// * `this` - map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`wm_map_object_exit_if_flagged`] on `this`.
///
/// # Safety
/// `this` must be a live map object.
///
/// # Confidence
/// medium - the body is one call, but the argument is implicit in the export.
pub unsafe fn da_ply_ice_call_back_wall(this: usize) {
    platform::call1(W101_FUN_8014AFC0, this as u32);
}

/// The ice around a frozen player: shakes break it (counter at `+0x518`).
///
/// While the owner's `+0xEA4` sub-object reports nothing, the body just calls
/// the mode-3 reset at `0x8014AEF0`. Otherwise the flash word `+0x514` is
/// converted with the signed-to-double idiom and mapped to `1.0` (below `30`),
/// `0.5` (below `90`) or `0.0`; the first entry plays the `+0x6C` character
/// sound once and bumps `+0x518`, the third one retires the object. The chosen
/// value is finally applied through `0x801393D0` and the owner's position is
/// copied from `0x80139420`.
///
/// # Original
/// - Ghidra: `FUN_8014AC10` at `0x8014AC10` (412 bytes)
/// - Symbol: `daPlyIce_c::executeAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014ac10_FUN_8014ac10.c`
///
/// # Arguments
/// - `object`: the ice object with `+0xAC..+0xB4`, `+0x514`,
///   `+0x518` and `+0x51C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three position words, the timer and the counter; may play a
/// character sound and request the exit path.
///
/// # Safety
/// The owner returned by `0x80162590` must be live and carry a readable `+0x60`
/// vtable.
///
/// # Confidence
/// medium - every threshold and store is literal; the `+0x514` bit roles and
/// the sound id `6` are inferred.
pub unsafe fn da_ply_ice_execute_action(object: usize) {
    let owner = platform::call1(FUN_80162590, object as u32);
    if owner == 0 {
        platform::call1(FUN_80162510, object as u32);
        return;
    }
    let owner = owner as usize;
    let flags = DaPlyIce::at(object).unk_514();
    let elapsed = signed_to_double(flags as i32, W107_R2_5670_BIAS) as f32;
    let mut step = read_f32(R2_5680_ZERO);
    if read_f32(W107_R2_5690_30) <= elapsed {
        if elapsed < read_f32(W107_R2_5694_90) {
            step = read_f32(R2_5684_HALF);
        }
    } else {
        step = read_f32(R2_568C_ONE);
    }

    if flags == 0 {
        platform::call1(W93_FUN_8014AEF0, object as u32);
        return;
    }

    if platform::call1(FUN_8005E780, (owner + 0xEA4) as u32) != 0 {
        if DaPlyIce::at(object).unk_51c() == 0 {
            let audio = platform::read_u32(SDA_5678_WORD);
            let name = vcall60_0(owner, 0x6C) as usize;
            platform::call5(
                FUN_800D8BB0,
                audio,
                platform::read_u8(name) as i8 as i32 as u32,
                6,
                0,
                0,
            );
        }
        let count = DaPlyIce::at(object).unk_518().wrapping_add(1);
        DaPlyIce::at(object).set_unk_51c(10);
        DaPlyIce::at(object).set_unk_518(count);
        if count as i32 >= 3 {
            platform::call1(W93_FUN_8014AEF0, object as u32);
            return;
        }
    }
    if DaPlyIce::at(object).unk_51c() != 0 {
        step = read_f32(W107_R2_5678_1_5);
    }
    if DaPlyIce::at(object).unk_514() & 2 != 0 {
        step = -step;
    }
    call_f64_u32(W107_FUN_801393D0, step as f64, owner as u32);
    let position = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
    platform::call2(
        W107_FUN_80139420,
        position.as_mut_ptr() as u32,
        owner as u32,
    );
    DBaseActor::at(object).pos().set_x(position[0]);
    DBaseActor::at(object).pos().set_y(position[1]);
    DBaseActor::at(object).pos().set_z(position[2]);
}
