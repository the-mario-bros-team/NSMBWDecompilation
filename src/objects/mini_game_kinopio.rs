//! `daMiniGameKinopio_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


/// Finishes the mini-game gun battery setup after the model is bound.
///
/// Mirrors the spawn position into `+0x63C..+0x644`, applies the two motion
/// times from `0x807CC360`/`0x807CC358`, updates the animation block at
/// `+0x60C`, and restarts the sound at `0x8042A4A8` with argument `1`.
///
/// # Original
/// `FUN_806FA270`, `0x806FA270`, 160 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fa270_FUN_806fa270.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - manager object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x63C..+0x644`, updates the `+0x60C` animation, and calls
/// `0x8019BED0`.
///
/// # Safety
/// `actor` and the sound manager at `0x8042A4A8` must be live.
///
/// # Confidence
/// medium - the calls are explicit; the class attribution is `// inferred:`
/// from the adjacent state table.
pub unsafe fn fn_806fa270(actor: usize) {
    let motion_time = platform::read_f32(crate::platform::rel(0x807C_C360));
    platform::write_u32(actor + 0x63C, DBaseActor::at(actor).pos().x().to_bits());
    platform::write_u32(actor + 0x640, DBaseActor::at(actor).pos().y().to_bits());
    platform::write_u32(actor + 0x644, DBaseActor::at(actor).pos().z().to_bits());

    // observed: the C prints `(double)` for these f32 constants; 0x80166EF0
    // and 0x80166F10 load single-precision values.
    call_f32_u32x2(0x8016_6EF0, motion_time, (actor + 0x60C) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C358)),
        (actor + 0x60C) as u32,
        0,
    );
    abi_call3!(0x8016_6F40, actor + 0x60C, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        motion_time,
        (actor + 0x590) as u32,
        (actor + 0x60C) as u32,
    );
    // unknown: 0x8019BED0 restarts a sound/sequence on the global manager.
    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 1);
}

// ---------------------------------------------------------------------------
// Wave 113: mini-game panel window (0x806FA310..0x806FD6E0)
//
// The class is unnamed in the export; its strings (`Wm_mg_itemget_*`,
// `Wm_mg_panelmiss*`, `uWm_mg_cursor_2d`) identify it as the panel-match
// window of the mini-game mode. The 0x908-byte object owns
//   +0x524  NW4R layout accessor        +0x544  layout/animation block
//   +0x58C  second animation block      +0x5AC  third animation block
//   +0x5F8  8 x 0xC ring                +0x658  6 x 0xC ring
//   +0x6E8  0x11 slot pointers          +0x700  slot counter
//   +0x8B0  match timer (u32)           +0x8B4  angle (s16)
//   +0x8B8  player index                +0x8C0/+0x8C4 per-player flags
//   +0x8D0  pane animation              +0x8FC..+0x8FF one-shot flags
// The global panel manager is `0x8082F078`; its 19-slot record array starts at
// +0x74 (stride 0x10) and its counters live at +0x1D8..+0x1E8.
// ---------------------------------------------------------------------------

/// Finishes a panel state by closing the three animation blocks.
///
/// When the manager object at `0x8042A440` reports mode `1`, the class vtable
/// at `+0x60` is dispatched with slot `0xD4` and the command string
/// `0x8082EDC8`; afterwards the animations at `+0x60C`, `+0x550` and `+0x590`
/// are stepped through their slot `+0x14`/`+0x1C`.
///
/// # Original
/// - Ghidra: `FUN_806fa310` at `0x806FA310` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fa310_FUN_806fa310.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the slot-`0xD4` handler conditionally and advances three animations.
///
/// # Safety
/// `actor` must be live, `0x8042A440` must hold a manager pointer, and the
/// class vtable at `+0x60` must contain slot `0xD4`.
///
/// # Confidence
/// medium - every call and offset is literal; the meaning of the mode query is
/// `// unknown:`, and `+0x550`/`+0x590` are named from their use elsewhere.
pub unsafe fn fn_806fa310(actor: usize) {
    // unknown: the pointer at 0x8042A440 exposes a slot +0x10 that returns a
    // mode/owner count. Ghidra prints `countLeadingZeros(x - 1) >> 5 != 0`,
    // which is its form of `x == 1`.
    let manager = ptr_at(0x8042_A440);
    let mode = vmethod0(manager, 0x10) as i32;
    if mode == 1 {
        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EDC8u32));
    }

    vmethod0(actor + 0x60C, 0x14);
    vmethod0(actor + 0x550, 0x1C);
    vmethod0(actor + 0x590, 0x1C);
}

/// Selects the player-panel layout for the current player count and mode.
///
/// Copies the spawn position `+0xAC..+0xB4` into `+0x63C..+0x644`, then picks a
/// layout index from the player-count word at `0x8042A220` and, for non-zero
/// counts, from the current character id returned by `0x800FB350`. Character
/// ids `4`..`6` combined with the byte `0x26` at `+0x120D` of the player table
/// select the `0x11`/`0x10`/`0x0F` variants; otherwise the plain
/// `3`/`2`/`1` variants are used. A player count of zero always selects `4`.
///
/// # Original
/// - Ghidra: `FUN_806fa3d0` at `0x806FA3D0` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fa3d0_FUN_806fa3d0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three copied position words and calls `0x800B4D70` with the
/// selected layout index.
///
/// # Safety
/// `actor` must be readable at `+0xAC..+0xB4`; the player table at
/// `0x8042A1C8` must be live.
///
/// # Confidence
/// medium - the branches and constants are literal; the role of the mode word
/// and of `0x800B4D70` is `// unknown:`.
pub unsafe fn fn_806fa3d0(actor: usize) {
    platform::write_u32(actor + 0x63C, DBaseActor::at(actor).pos().x().to_bits());
    platform::write_u32(actor + 0x640, DBaseActor::at(actor).pos().y().to_bits());
    platform::write_u32(actor + 0x644, DBaseActor::at(actor).pos().z().to_bits());

    let mut layout = 0xFFFF_FFFFu32;
    let mode = platform::read_u32(0x8042_A220);
    if mode == 0 {
        layout = 4;
    } else {
        // observed: the C re-calls 0x800FB350 for each comparison, so the three
        // character-id reads are three separate calls.
        let mut special = false;
        let first = call0_ret(0x800F_B350) as u8;
        if first == 4 {
            special = is_special_panel_character();
        } else {
            let second = call0_ret(0x800F_B350) as u8;
            if second == 5 {
                special = is_special_panel_character();
            } else {
                let third = call0_ret(0x800F_B350) as u8;
                if third == 6 {
                    special = is_special_panel_character();
                }
            }
        }

        // unknown: the mode word at 0x8042A220 selects one of three layout
        // families; the numbers are the pane variant indexes used by
        // 0x800B4D70.
        if mode == 1 {
            layout = if special { 0x11 } else { 3 };
        } else if mode == 2 {
            layout = if special { 0x10 } else { 2 };
        } else if mode == 3 {
            layout = if special { 0x0F } else { 1 };
        }
    }

    abi_call1!(0x800B_4D70, layout);
}

/// Stores the per-area panel variant and runs the panel's match timer.
///
/// Asks `0x80096240` for the archive/area variant at the panel position and
/// stores it at `+0x348`. The per-variant limit word from
/// `0x8042C1A4 + variant * 2` is pushed into the angle field at `+0x102` with
/// a `0x400` mask. The `+0x638` countdown is then decremented by
/// `0x807CC358`; when it is below that value the animation `+0x60C` is
/// restarted with `0x80166F30(0x807CC360, ...)` and the countdown reloaded
/// from `0x800B2F10(0x807CC368)`.
///
/// # Original
/// - Ghidra: `FUN_806fa500` at `0x806FA500` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fa500_FUN_806fa500.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x102` and `+0x638`, restarts `+0x60C` and advances the
/// three animations.
///
/// # Safety
/// `actor` must be live and both constant tables readable.
///
/// # Confidence
/// medium - the timer logic and the table lookup are literal; the float in the
/// two-argument `0x80166F10` call is not printed by Ghidra, so it reuses the
/// `0x807CC358` speed of the same branch (marked `// inferred:`).
pub unsafe fn fn_806fa500(actor: usize) {
    let variant = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor).set_facing(variant);
    let limit = platform::read_u16(0x8042_C1A4 + variant as usize * 2) as i16 as i32 as u32;
    abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 2, limit, 0x400);

    let speed = platform::read_f32(crate::platform::rel(0x807C_C358));
    if platform::read_f32(actor + 0x638) < speed {
        // inferred: the export prints this call as `0x80166F10(anim, 0)`; the
        // instruction stream loads f1 from 0x807CC358 like the else branch.
        call_f32_u32x2(0x8016_6F10, speed, (actor + 0x60C) as u32, 0);
        let started = call_f32_u32x2(
            0x8016_6F30,
            platform::read_f32(crate::platform::rel(0x807C_C360)),
            (actor + 0x60C) as u32,
            0,
        );
        if started != 0 {
            let reload = f32_of_f32(0x800B_2F10, platform::read_f32(crate::platform::rel(0x807C_C368)));
            platform::write_f32(actor + 0x638, reload);
        }
    } else {
        call_f32_u32x2(
            0x8016_6F10,
            platform::read_f32(crate::platform::rel(0x807C_C360)),
            (actor + 0x60C) as u32,
            0,
        );
        platform::write_f32(
            actor + 0x638,
            platform::read_f32(actor + 0x638) - platform::read_f32(crate::platform::rel(0x807C_C358)),
        );
    }

    vmethod0(actor + 0x60C, 0x14);
    vmethod0(actor + 0x550, 0x1C);
    vmethod0(actor + 0x590, 0x1C);
}


/// Destroys a panel record and optionally releases its storage.
///
/// # Original
/// - Ghidra: `FUN_806fa9b0` at `0x806FA9B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fa9b0_FUN_806fa9b0.c`
///
/// # Arguments
/// * `object` - panel record, or `0`.
/// * `free` - when positive the record's memory is released.
///
/// # Returns
/// `object`, so the caller can chain the result.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live panel record.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn fn_806fa9b0(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806faad0` at `0x806FAAD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806faad0_FUN_806faad0.c`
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
/// - Ghidra: `FUN_806faad0` at `0x806FAAD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806faad0_FUN_806faad0.c`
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
pub unsafe fn fn_806faad0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806fab00` at `0x806FAB00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fab00_FUN_806fab00.c`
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
pub unsafe fn fn_806fab00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Initialises a `daMiniGameGunBatteryMgrObj_c` manager after model loading.
///
/// Runs the model/part initialiser [`fn_806f9e20`], then copies the three
/// speed words at `0x807CC358` into `+0xDC..+0xE4`, asks `0x80096240` for the
/// manager's archive index, and stores the per-index limit word from
/// `0x8042C1A4 + index * 2`. It finishes by copying the movement words at
/// `0x807CC35C..0x807CC364`, mirroring the spawn position into `+0x63C..+0x644`,
/// and dispatching virtual slot `0xD4` with the name `0x8082ED88`.
///
/// # Original
/// `FUN_806F9D50`, `0x806F9D50`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f9d50_FUN_806f9d50.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daMiniGameGunBatteryMgrObj_c` manager object.
///
/// # Returns
/// The constant `1` (the C function returns `1` on every path).
///
/// # Side effects
/// Writes the transform/speed fields and calls [`fn_806f9e20`], `0x80096240`
/// and a virtual method.
///
/// # Safety
/// `actor` must be a live manager and its vtable must contain slot `0xD4`.
///
/// # Confidence
/// medium - every call and store is explicit; the class name is `// inferred:`
/// from the adjacent `daMiniGameGunBatteryMgrObj_c` state table.
pub unsafe fn fn_806f9d50(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x806F_9E20u32), || fn_806f9e20(actor));

    let speed = platform::read_u32(crate::platform::rel(0x807C_C358));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(speed));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(speed));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(speed));

    let index = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    let limit = platform::read_u16(0x8042_C1A4 + index as usize * 2);
    DActor::at(actor).set_facing(index);
    DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C35C))));
    DBaseActor::at(actor).angle().set_y((limit) as i16);

    let forward = platform::read_u32(crate::platform::rel(0x807C_C360));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(forward));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C364))));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(forward));
    DActor::at(actor).set_unk_36d(2);
    platform::write_u32(actor + 0x63C, DBaseActor::at(actor).pos().x().to_bits());
    platform::write_u32(actor + 0x640, DBaseActor::at(actor).pos().y().to_bits());
    platform::write_u32(actor + 0x644, platform::read_u32(crate::platform::rel(0x807C_C35C)));

    // observed: the C dispatches through the class vtable stored at actor +0x60
    // (not the object's first word), slot +0xD4, with (actor, 0x8082ED88).
    let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
    abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_ED88u32));
    1
}

/// Loads the `MG_kinopio` model parts for a mini-game gun battery manager.
///
/// The C body starts with the `0x802DCD74` register-save thunk, which makes
/// Ghidra lose the incoming `this` argument and reuse the thunk's return value
/// as the object pointer. This translation restores the `actor` argument.
///
/// The function creates the resource accessor at `+0x52C`, loads
/// `g3d/MG_kinopio.brres` and binds the `KDB_model`/`KDH_model` parts at
/// `+0x550`/`+0x590`, loads `g3d/model.brres` and binds `P_rcha` at `+0x54C`,
/// then builds the animation pairs at `+0x5D0` and `+0x60C` and the `PH_wait`
/// part at `+0x608`.
///
/// # Original
/// `FUN_806F9E20`, `0x806F9E20`, 436 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f9e20_FUN_806f9e20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - manager object whose model fields are initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates resource handles, builds model-part adapters and animation
/// objects, and writes `+0x52C..+0x638`.
///
/// # Safety
/// `actor` must be a live manager and the archive/resource system must be
/// initialised.
///
/// # Confidence
/// medium - every call and offset is explicit; the class attribution is
/// `// inferred:` from the adjacent state table, and the dropped `this` is
/// recorded above.
pub unsafe fn fn_806f9e20(actor: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is a
    // main.dol allocator/arena handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x52C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let kdb_holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_28F0u32),
        crate::platform::rel(0x8080_28D8u32),
    );
    platform::write_u32(actor + 0x548, kdb_holder);

    let kdb_model = abi_call2!(0x8023_9E30, actor + 0x548, crate::platform::rel(0x8080_28FCu32));
    // observed: the C declares `local_20[8]` and initialises only element 0.
    let mut kdb_binding = crate::platform::GuestLocal::new( [0u32; 8]);
    kdb_binding[0] = kdb_model;
    // unknown: 0x80169D90 constructs one model-part adapter.
    abi_call6!(
        0x8016_9D90,
        actor + 0x550,
        (kdb_binding.as_mut_ptr() as *mut u32) as u32,
        actor + 0x52C,
        0x23,
        1,
        0,
    );
    abi_call1!(0x8006_4BC0, actor + 0x550);
    abi_call2!(0x8016_A000, actor + 0x550, actor + 0x524);

    let kdh_model = abi_call2!(0x8023_9E30, actor + 0x548, crate::platform::rel(0x8080_2908u32));
    let mut kdh_binding = crate::platform::GuestLocal::new( [kdh_model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x590,
        (kdh_binding.as_mut_ptr() as *mut u32) as u32,
        actor + 0x52C,
        0x23,
        1,
        0,
    );
    abi_call1!(0x8006_4BC0, actor + 0x590);

    let rcha_holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_2928u32),
        crate::platform::rel(0x8080_2918u32),
    );
    platform::write_u32(actor + 0x54C, rcha_holder);
    let rcha_model = abi_call2!(0x8023_A0B0, actor + 0x54C, crate::platform::rel(0x8080_2930u32));

    // observed: the C passes &local_28 and &local_2c, which are overlapping
    // two-word views of the same local block [rcha, kdb, kdh].
    let mut models_2c = crate::platform::GuestLocal::new( [rcha_model, kdb_model, kdh_model]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x5D0,
        (models_2c.as_mut_ptr().add(1) as *mut u32) as u32,
        (models_2c.as_mut_ptr().add(0) as *mut u32) as u32,
        actor + 0x52C,
        0,
    );

    let mut model_30 = crate::platform::GuestLocal::new( rcha_model);
    abi_call4!(
        0x8016_51F0,
        actor + 0x5D0,
        actor + 0x550,
        (model_30.as_mut_ptr() as *mut u32) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C358)),
        (actor + 0x550) as u32,
        (actor + 0x5D0) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C358)),
        (actor + 0x5D0) as u32,
    );

    let ph_wait = abi_call2!(0x8023_A200, actor + 0x548, crate::platform::rel(0x8080_2938u32));
    platform::write_u32(actor + 0x608, ph_wait);

    // observed: the C passes &local_34 and &local_38, two overlapping two-word
    // views of the same block [ph_wait, kdh, rcha].
    let mut models_38 = crate::platform::GuestLocal::new( [ph_wait, kdh_model, rcha_model]);
    abi_call6!(
        0x8016_6830,
        actor + 0x60C,
        (models_38.as_mut_ptr().add(1) as *mut u32) as u32,
        (models_38.as_mut_ptr().add(0) as *mut u32) as u32,
        actor + 0x52C,
        0,
        1,
    );

    platform::write_u32(actor + 0x638, platform::read_u32(crate::platform::rel(0x807C_C360)));
    abi_call1!(0x8006_90E0, actor + 0x52C);
}
