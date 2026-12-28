//! `daEnemyIce_c`: 19 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;


/// Rebuilds the ice object's layout from its position and three angles.
///
/// Copies `+0xAC..+0xB4` and the three halfwords at `+0x100`, `+0x102`,
/// `+0x104`, converts the pair with `0x80064AF0`, installs the translation with
/// `0x801C0BD0` (three doubles), writes the three angles through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, commits the layout into
/// `+0x3F0` and finally revises the positions with `0x80115100`.
///
/// # Original
/// - Ghidra: `FUN_80114ED0` at `0x80114ED0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80114ed0_FUN_80114ed0.c`
///
/// # Arguments
/// * `object` - ice map object built by [`da_enemy_ice_c_class_init`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the layout at `+0x7C` and `+0x3F0` and calls `0x80115100`.
///
/// # Safety
/// `object` must be live and its `+0x3F0` layout initialised.
///
/// # Confidence
/// high - every store and call is literal; the `f64` widening of `0x801C0BD0`
/// follows the EABI, matching the existing `call_f64_f64_f64_u32` helper.
pub unsafe fn da_enemy_ice_calc_mdl(object: usize) {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = read_f32(object + 0xAC);
    position[1] = read_f32(object + 0xB0);
    position[2] = read_f32(object + 0xB4);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = platform::read_u16(object + 0x100);
    angles[1] = platform::read_u16(object + 0x102);
    angles[2] = platform::read_u16(object + 0x104);
    platform::call3(
        FUN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    let layout = object + 0x7C;
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        layout as u32,
    );
    // observed: each helper receives one halfword copied to its own stack slot.
    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = angles[1];
    platform::call2(FUN_8016EDD0, layout as u32, angle.as_ptr() as u32);
    angle[0] = angles[0];
    platform::call2(FUN_8016ECB0, layout as u32, angle.as_ptr() as u32);
    angle[0] = angles[2];
    platform::call2(FUN_8016EEF0, layout as u32, angle.as_ptr() as u32);
    platform::call2(FUN_8016A170, (object + 0x3F0) as u32, layout as u32);
    platform::call2(FUN_8016A150, (object + 0x3F0) as u32, (object + 0xDC) as u32);
    platform::call2(FUN_8016A1A0, (object + 0x3F0) as u32, 0);
    platform::call1(FUN_80115100, object as u32);
}

/// Adds the object's three offsets to the shared position at `0x80162590`.
///
/// # Original
/// - Ghidra: `FUN_80114FC0` at `0x80114FC0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80114fc0_FUN_80114fc0.c`
///
/// # Arguments
/// * `object` - ice map object; `+0x550`, `+0x554`, `+0x558` are the offsets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4` of the object returned by
/// `0x80162590` (the shared camera/entity).
///
/// # Safety
/// `0x80162590` must return a live object with those fields.
///
/// # Confidence
/// high - the three reads, three adds and three stores are literal.
pub unsafe fn da_enemy_ice_update_pos(object: usize) {
    // observed 0x80114FD4: `bl 0x80162590` with r3 = object; the three stores go to
    // the object (`0x80114FF8/0x80115000/0x80115004` are `r31`-relative), using the
    // target's previous values.
    let target = platform::call1(FUN_80162590, object as u32) as usize;
    let y = read_f32(target + 0xB0);
    let x = read_f32(target + 0xAC);
    write_f32(object + 0xB4, read_f32(target + 0xB4) + read_f32(object + 0x558));
    write_f32(object + 0xB0, y + read_f32(object + 0x554));
    write_f32(object + 0xAC, x + read_f32(object + 0x550));
}

/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_801151F0` at `0x801151F0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801151f0_FUN_801151f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None; the original body is a bare `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn da_enemy_ice_freeze_effect() {}
/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_80115200` at `0x80115200` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115200_FUN_80115200.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None; the original body is a bare `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn da_enemy_ice_revival_effect() {}
/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_80115210` at `0x80115210` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115210_FUN_80115210.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None; the original body is a bare `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn da_enemy_ice_melt_effect() {}
/// Empty virtual hook.
///
/// # Original
/// - Ghidra: `FUN_80115220` at `0x80115220` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115220_FUN_80115220.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None; the original body is a bare `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export body is empty.
pub unsafe fn da_enemy_ice_break_effect() {}
/// Per-frame wrapper: hook, virtual refresh, position add, layout update.
///
/// # Original
/// - Ghidra: `FUN_80115250` at `0x80115250` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115250_FUN_80115250.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801151F0`, virtual slot `+0x14` of the sub-object at `+0x434`,
/// `0x80114FC0` and `0x8007FDA0(+0x460)`.
///
/// # Safety
/// `object` must be live and the `+0x434` sub-object must have a vtable.
///
/// # Confidence
/// high - the four calls and the slot offset are literal.
pub unsafe fn da_enemy_ice_execute_state_freeze(object: usize) {
    platform::call1(FUN_801151F0, object as u32);
    let sub = object + 0x434;
    let vtable = platform::read_u32(sub);
    platform::call1(
        platform::read_u32(vtable.wrapping_add(0x14) as usize) as usize,
        sub as u32,
    );
    platform::call1(0x8011_4FC0, object as u32);
    platform::call1(FUN_8007FDA0, (object + 0x460) as u32);
}

/// Per-frame wrapper: hook plus layout reset.
///
/// # Original
/// - Ghidra: `FUN_801152A0` at `0x801152A0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801152a0_FUN_801152a0.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80115200` and `0x8007F950(+0x460)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the two calls are literal.
pub unsafe fn da_enemy_ice_initialize_state_revival(object: usize) {
    platform::call0(FUN_80115200);
    platform::call1(FUN_8007F950, (object + 0x460) as u32);
}

/// Per-frame wrapper: hook, ratio update, layout reset.
///
/// # Original
/// - Ghidra: `FUN_80115300` at `0x80115300` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115300_FUN_80115300.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80115210`, then `0x80115030` and `0x801150A0` (both untranslated
/// because they read `r2 - 0x5C40..`), then `0x8007F950(+0x460)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - the call order is literal but the two ratio helpers are only
/// recorded by address.
pub unsafe fn da_enemy_ice_initialize_state_melt(object: usize) {
    platform::call0(FUN_80115210);
    platform::call1(0x8011_5030, object as u32);
    platform::call1(0x8011_50A0, object as u32);
    platform::call1(FUN_8007F950, (object + 0x460) as u32);
}

/// Applies the stored per-frame motion to the shared position.
///
/// # Original
/// - Ghidra: `FUN_80115360` at `0x80115360` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115360_FUN_80115360.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40`, subtracts `+0x574`/`+0x578`/`+0x57C` from
/// `+0xDC`/`+0xE0`/`+0xE4`, and calls `0x80162510(object)` when the count word
/// at `*+0x580` is below one.
///
/// # Safety
/// `object` must be live and `+0x580` must point at a readable word.
///
/// # Confidence
/// high - the three subtractions and both guards are literal.
pub unsafe fn da_enemy_ice_execute_state_melt(object: usize) {
    // observed 0x80115374: `bl 0x8006CD40` with r3 = object (`0x8006CD40` reads and
    // writes `+0xE8`/`+0xF4`/`+0x11C` through it).
    platform::call1(FUN_8006CD40, object as u32);
    write_f32(object + 0xDC, read_f32(object + 0xDC) - read_f32(object + 0x574));
    write_f32(object + 0xE0, read_f32(object + 0xE0) - read_f32(object + 0x578));
    write_f32(object + 0xE4, read_f32(object + 0xE4) - read_f32(object + 0x57C));
    let counter = platform::read_u32(object + 0x580) as usize;
    if platform::read_i32(counter) < 1 {
        platform::call1(FUN_80162510, object as u32);
    }
}

/// Per-frame wrapper: hook plus layout reset.
///
/// # Original
/// - Ghidra: `FUN_801153E0` at `0x801153E0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801153e0_FUN_801153e0.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80115220` and `0x8007F950(+0x460)`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the two calls are literal.
pub unsafe fn da_enemy_ice_initialize_state_break(object: usize) {
    platform::call0(FUN_80115220);
    platform::call1(FUN_8007F950, (object + 0x460) as u32);
}
/// Resets the background and publishes the initial placement.
///
/// Calls the reset hook, clears the `+0x434` placement record, applies `1.0`
/// through `0x80169F80`, sets `+0x584` from status bit `8`, refreshes the
/// `+0x3F0` object and posts the `0x80375340` event through `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_80114BA0` at `0x80114BA0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80114ba0_FUN_80114ba0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// `1` - the successful-init convention used by the callers.
///
/// # Side effects
/// Calls `0x80114C40`, `0x80167B60`, `0x80169F80`, `0x80114ED0` and one
/// `+0x394` vtable slot; writes `+0x584`.
///
/// # Safety
/// `object`, its `+0x394` component and its `+0x434`/`+0x3F0` sub-objects must
/// be live.
///
/// # Confidence
/// medium - all calls and the flag store are literal, but Ghidra prints
/// `0x80114C40()` with no argument even though the object is still in `r3`.
pub unsafe fn da_enemy_ice_create(object: usize) -> u32 {
    // observed 0x80114BB4: `bl 0x80114C40` with r3 still the incoming object.
    platform::call1(W89_FUN_80114C40, object as u32);
    platform::call3(W89_FUN_80167B60, (object + 0x434) as u32, 0, 0);
    let place = crate::platform::guest_fn!(W89_FUN_80169F80, fn(f64, u32, u32));
    place(
        read_f32(W89_R2_5C50_ONE) as f64,
        (object + 0x3F0) as u32,
        (object + 0x434) as u32,
    );
    let flags = platform::read_u32(object + 4);
    platform::write_u32(object + 0x584, u32::from((flags >> 8) & 1 == 0));
    platform::call1(W89_FUN_80114ED0, object as u32);
    let name = object + 0x394;
    let vtable = platform::read_u32(name) as usize;
    let entry = platform::read_u32(vtable + 0x18) as usize;
    platform::call2(entry, name as u32, W89_DATA_80375340 as u32);
    1
}

/// Recomputes the three display extents from the shared integer counter.
///
/// The counter is the `uint` reached through `+0x580`; it is converted with
/// the compiler's unsigned-to-double bias pair and used as the divisor, with
/// `100.0` substituted for a zero counter.
///
/// # Original
/// - Ghidra: `FUN_80115030` at `0x80115030` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115030_FUN_80115030.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x574`, `+0x578` and `+0x57C`.
///
/// # Safety
/// `object + 0x580` must point at a readable counter.
///
/// # Confidence
/// high - the bias pair, the zero guard and the three divisions are literal.
pub unsafe fn da_enemy_ice_calc_melt_scale_rate(object: usize) {
    let counter_ptr = platform::read_u32(object + 0x580) as usize;
    let counter = platform::read_u32(counter_ptr);
    let mut divisor = (unsigned_to_double(counter) - read_f64(W89_R2_5C40_BIAS)) as f32;
    if divisor == read_f32(W89_R2_5C48_ZERO) {
        divisor = read_f32(W89_R2_5C44_100);
    }
    write_f32(object + 0x574, read_f32(object + 0xDC) / divisor);
    write_f32(object + 0x578, read_f32(object + 0xE0) / divisor);
    write_f32(object + 0x57C, read_f32(object + 0xE4) / divisor);
}

/// Recomputes the depth extent and the vertical origin.
///
/// Same counter and zero guard as [`da_enemy_ice_calc_melt_scale_rate`]; the new `+0xEC` value is
/// `0.5 * +0x548 / counter`, while `+0xE8` and `+0xF0` are zeroed.
///
/// # Original
/// - Ghidra: `FUN_801150A0` at `0x801150A0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801150a0_FUN_801150a0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `object + 0x580` must point at a readable counter.
///
/// # Confidence
/// high - the three stores and the bias pair are literal.
pub unsafe fn da_enemy_ice_calc_melt_speed(object: usize) {
    let counter_ptr = platform::read_u32(object + 0x580) as usize;
    let counter = platform::read_u32(counter_ptr);
    let mut divisor = (unsigned_to_double(counter) - read_f64(W89_R2_5C40_BIAS)) as f32;
    if divisor == read_f32(W89_R2_5C48_ZERO) {
        divisor = read_f32(W89_R2_5C44_100);
    }
    let scale = read_f32(W89_R2_5C4C_HALF);
    platform::write_u32(object + 0xE8, platform::read_u32(W89_R2_5C48_ZERO));
    platform::write_u32(object + 0xF0, platform::read_u32(W89_R2_5C48_ZERO));
    write_f32(object + 0xEC, (scale * read_f32(object + 0x548)) / divisor);
}

/// Releases a background object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80115910` at `0x80115910` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115910_FUN_80115910.c`
///
/// # Arguments
/// * `object` - object to release; `0` is allowed.
/// * `free` - when positive, the allocator free runs after the release.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, for a positive `free`, `0x802B9280`.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_id_da_enemy_ice_destruct(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(FUN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(FUN_802B9280, object as u32);
        }
    }
    object
}

/// Forwards two words to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80115A30` at `0x80115A30` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115a30_FUN_80115a30.c`
///
/// # Arguments
/// * `a` - third argument of `0x802DCBFC`.
/// * `b` - first and second argument of `0x802DCBFC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(b, b, a)`.
///
/// # Safety
/// `0x802DCBFC` must accept these three words.
///
/// # Confidence
/// high - the body is a single tail call.
pub unsafe fn s_f_state_id_da_enemy_ice_execute_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x18, b, a);
}

/// Second entry point identical to [`s_f_state_id_da_enemy_ice_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80115A60` at `0x80115A60` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115a60_FUN_80115a60.c`
///
/// # Arguments
/// * `a` - third argument of `0x802DCBFC`.
/// * `b` - first and second argument of `0x802DCBFC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(b, b, a)`.
///
/// # Safety
/// `0x802DCBFC` must accept these three words.
///
/// # Confidence
/// high - byte-identical body to [`s_f_state_id_da_enemy_ice_execute_state`].
pub unsafe fn s_f_state_id_da_enemy_ice_finalize_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x24, b, a);
}
/// Binds the ice archive and its three model records into an object.
///
/// Initialises the `+0x3D0` node, loads `g3d_ice_brres` into `+0x3EC`, creates
/// the `ice_A1` model selected by the `+0x04` nibble, builds the `+0x3F0`
/// record and the `+0x434` layout, then finishes the node.
///
/// # Original
/// - Ghidra: `FUN_80114C40` at `0x80114C40` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80114c40_FUN_80114c40.c`
///
/// # Arguments
/// * `object` - ice map object; `+0x04` nibble selects the `ice_A1` variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x80169D90`,
/// `0x80064BF0`, `0x8023A270`, `0x80167420`, `0x80167800` and `0x8016A8E0`;
/// writes `+0x3EC`, `+0x3F0`, `+0x430` and `+0x434`.
///
/// # Safety
/// `object` must be live and the archive loader record at `r13 - 0x5648` must
/// be initialised.
///
/// # Confidence
/// medium - every call and store is literal; the record sizes (`0x20`) and the
/// stack-record roles are taken from the export, the two `ice_A1` tables are
/// named from the file names in `main.elf`.
pub unsafe fn da_enemy_ice_create_mdl(object: usize) {
    let index = platform::read_u32(object + 4) as usize & 0xF;
    platform::call5(
        W94_FUN_800690C0,
        (object + 0x3D0) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W89_DATA_80377C48 as usize),
        0,
        0x20,
    );
    let loader = platform::read_u32(W89_SDA_5648) as usize;
    let archive = platform::call3(
        W89_FUN_800DF180,
        (loader + 4) as u32,
        W94_SDA_6388_TABLE as u32,
        W94_ICE_80323858 as u32,
    );
    platform::write_u32(object + 0x3EC, archive);
    let model = platform::call2(
        W94_FUN_80239E30,
        (object + 0x3EC) as u32,
        platform::read_u32(W94_ICE_80323828 + index * 4),
    );
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call6(
        W94_FUN_80169D90,
        (object + 0x3F0) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        (object + 0x3D0) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W94_FUN_80064BF0, (object + 0x3F0) as u32);
    let layout = platform::call2(
        W94_FUN_8023A270,
        (object + 0x3EC) as u32,
        platform::read_u32(W94_ICE_80323840 + index * 4),
    );
    platform::write_u32(object + 0x430, layout);
    let mut layout_word = crate::platform::GuestLocal::new( layout);
    platform::call6(
        W94_FUN_80167420,
        (object + 0x434) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((layout_word.as_mut_ptr() as *mut u32)) as u32,
        (object + 0x3D0) as u32,
        0,
        1,
    );
    let mut bound = crate::platform::GuestLocal::new( platform::read_u32(object + 0x430));
    platform::call5(
        W94_FUN_80167800,
        (object + 0x434) as u32,
        (object + 0x3F0) as u32,
        ((bound.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );
    platform::call1(W94_FUN_8016A8E0, (object + 0x3D0) as u32);
}

/// Rebuilds the ice model's six-float placement from the `ice_inside` record.
///
/// Looks up the `ice_inside` entry for the `+0x04` nibble through the
/// `0x80168400`/`0x8023B200` pair, feeds its `+0x0C` word to `0x80168180`,
/// then writes the `+0x55C..+0x570` two-row placement and applies the
/// `0x548`-scaled half width to the back row.
///
/// # Original
/// - Ghidra: `FUN_80115100` at `0x80115100` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115100_FUN_80115100.c`
///
/// # Arguments
/// * `object` - ice map object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168400`, `0x8023B200`, `0x80168180`; writes `+0x55C..+0x570`.
///
/// # Safety
/// `object` and its `+0x3F0` record must be live.
///
/// # Confidence
/// medium - the arithmetic and stores are literal; the `0x80168180` output is
/// a 3x4 matrix (0x30 bytes), of which the X and Y translations are used.
pub unsafe fn da_enemy_ice_calc_effect_pos(object: usize) {
    let mut key = crate::platform::GuestLocal::new( [0u32; 4]);
    key[0] = platform::call1(W94_FUN_80168400, (object + 0x3F0) as u32);
    // 8011512C loads the kind after the call.
    let index = platform::read_u32(object + 4) as usize & 0xF;
    let handle = platform::call2(
        W94_FUN_8023B200,
        key.as_ptr() as u32,
        platform::read_u32(W94_ICE_80323878 + index * 4),
    ) as usize;
    let value = if handle == 0 {
        0
    } else {
        platform::read_u32(handle + 0xC)
    };
    // `r1+0x18`: a 3x4 matrix, 0x30 bytes (0x801C0500 stores all of it).
    let mut record = crate::platform::GuestLocal::new( [0u8; 0x30]);
    platform::call3(
        W94_FUN_80168180,
        (object + 0x3F0) as u32,
        value,
        record.as_mut_ptr() as u32,
    );
    let near = read_f32(record.as_ptr() as usize + 0xC);
    let far = read_f32(record.as_ptr() as usize + 0x1C);
    // `fadds f3,+0xB4,+0x54C` first, then `fadds f4,10.0,f3`.
    let row = read_f32(W94_R2_5C38_TEN) + (read_f32(object + 0xB4) + read_f32(object + 0x54C));
    let spread = read_f32(W89_R2_5C4C_HALF) * read_f32(object + 0x548);
    platform::write_u32(object + 0x55C, near.to_bits());
    write_f32(object + 0x560, far);
    write_f32(object + 0x564, row);
    platform::write_u32(object + 0x568, near.to_bits());
    write_f32(object + 0x56C, far);
    write_f32(object + 0x570, row);
    if (platform::read_u32(object + 4) >> 4) & 1 != 0 {
        write_f32(object + 0x560, far + spread);
    }
    write_f32(object + 0x56C, read_f32(object + 0x56C) + spread);
}
