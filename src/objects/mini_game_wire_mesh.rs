//! `daMiniGameWireMesh_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads `g3d/MG_RotatePanel.brres` and its rotating-panel animation.
///
/// # Original
/// `FUN_806FB3E0`, `0x806FB3E0`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fb3e0_FUN_806fb3e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mini-game panel object; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, animation `+0x8D0`, number `+0x8CC`, motion `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `MG_RotatePanel`, attaches the number animation,
/// starts the clip at `0x807CC3B8` and starts the actor motion with
/// `0x8008C440(..., 3)`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the strings, the animation block and the tail motion call are
/// explicit.
pub unsafe fn fn_806fb3e0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_2D10u32),
        crate::platform::rel(0x8080_2CF4u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x8080_2D10u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        model_binding.as_mut_ptr() as u32,
        actor + 0x524,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);

    let number = abi_call2!(0x8023_A200, actor + 0x540, crate::platform::rel(0x8080_2D10u32));
    platform::write_u32(actor + 0x8CC, number);
    let mut number_model = crate::platform::GuestLocal::new( [model]);
    let mut number_source = crate::platform::GuestLocal::new( [number]);
    abi_call6!(
        0x8016_6830,
        actor + 0x8D0,
        number_model.as_mut_ptr() as u32,
        number_source.as_mut_ptr() as u32,
        actor + 0x524,
        0,
        1
    );
    let mut number_slot = crate::platform::GuestLocal::new( [number]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x8D0,
        actor + 0x544,
        number_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x8D0) as u32);

    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x524);
    abi_call4!(0x8008_C440, actor + 0x148, actor, crate::platform::rel(0x807C_C38Cu32), 3);
}

/// Records one player's panel offset when its capture probe succeeds.
///
/// Looks up the player object with `0x8005F900(index)` and runs the probe
/// `0x801336E0(player, actor + 0xAC)`. On success it stamps the panel scale
/// word `0x807CC3B8` into the player's `+0x10C` and `+0xE8..+0xF0`, stores the
/// relative position `player - actor` for each axis into the `0x10`-stride
/// component arrays at `+0x744`/`+0x754`/`+0x764`, and copies the player's
/// character byte `+0x1035` into `+0x8C0` together with the active flag
/// `+0x8C4 = 1`.
///
/// # Original
/// - Ghidra: `FUN_806fb130` at `0x806FB130` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb130_FUN_806fb130.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
/// * `index` - player slot, 0..3.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's scale/position fields and the panel's per-player flags.
///
/// # Safety
/// `index` must be a live player slot and both objects writable at the cited
/// offsets.
///
/// # Confidence
/// medium - every store is literal; the stride-`0x10` component arrays are
/// `// inferred:` from the three offsets `+0x744`/`+0x754`/`+0x764`.
pub unsafe fn fn_806fb130(actor: usize, index: u8) {
    let player = abi_call1!(0x8005_F900, index as u32) as usize;
    let accepted = abi_call2!(0x8013_36E0, player, actor + 0xAC);
    if accepted == 0 {
        return;
    }

    let scale = platform::read_f32(crate::platform::rel(0x807C_C3B8));
    platform::write_f32(player + 0x10C, scale);
    platform::write_f32(player + 0xE8, scale);
    platform::write_f32(player + 0xEC, scale);
    platform::write_f32(player + 0xF0, scale);

    let offset = actor + index as usize * 4;
    platform::write_f32(
        offset + 0x744,
        platform::read_f32(player + 0xAC) - platform::read_f32(actor + 0xAC),
    );
    platform::write_f32(
        offset + 0x754,
        platform::read_f32(player + 0xB0) - platform::read_f32(actor + 0xB0),
    );
    platform::write_f32(
        offset + 0x764,
        platform::read_f32(player + 0xB4) - platform::read_f32(actor + 0xB4),
    );

    let flag = actor + index as usize;
    platform::write_u8(flag + 0x8C0, platform::read_u8(player + 0x1035));
    platform::write_u8(flag + 0x8C4, 1);
}

/// Applies the per-player panel angles for every captured player.
///
/// For each of the four slots with `+0x8C4 != 0` it evaluates the angle
/// scaling helper `0x806FB540(offset_x, actor, angle)` and pushes the result
/// into that player's `0x80133860(player, +0x8B4)` call.
///
/// # Original
/// - Ghidra: `FUN_806fb880` at `0x806FB880` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb880_FUN_806fb880.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806FB540` and `0x80133860` once per active player.
///
/// # Safety
/// `actor` must be live; the callee `0x806FB540` is the paired-single angle
/// helper whose own decompilation is unreadable, so it stays an address call
/// with the `f32` ABI the call site uses.
///
/// # Confidence
/// medium - the loop and both call sites are literal; the first argument of
/// `0x806FB540` is the `f32` at `+0x744` and its result is discarded.
pub unsafe fn fn_806fb880(actor: usize) {
    // observed: 0x806FB540 takes (f32, panel, s16 angle) and returns f32; the
    // export declares it `double` only because the REL has no prototype.
    let scale_angle = crate::platform::guest_fn!(crate::platform::rel(0x806F_B540usize), fn(f32, u32, u32) -> f32);
    for index in 0..4usize {
        if platform::read_u8(actor + index + 0x8C4) == 0 {
            continue;
        }
        let player = abi_call1!(0x8005_F900, index as u32);
        let _ = scale_angle(
            platform::read_f32(actor + index * 4 + 0x744),
            actor as u32,
            platform::read_u16(actor + 0x102) as u32,
        );
        abi_call2!(
            0x8013_3860,
            player,
            platform::read_u16(actor + 0x8B4) as i16 as i32 as u32
        );
    }
}

/// Clears the per-player angle override for every captured player.
///
/// # Original
/// - Ghidra: `FUN_806fb910` at `0x806FB910` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb910_FUN_806fb910.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801339E0(player, +0x8B4)` for each slot whose `+0x8C4` flag is set.
///
/// # Safety
/// `actor` must be live and the player table initialised.
///
/// # Confidence
/// high - the loop bound, the flag test and the call are literal.
pub unsafe fn fn_806fb910(actor: usize) {
    for index in 0..4usize {
        if platform::read_u8(actor + index + 0x8C4) == 0 {
            continue;
        }
        let player = abi_call1!(0x8005_F900, index as u32);
        abi_call2!(
            0x8013_39E0,
            player,
            platform::read_u16(actor + 0x8B4) as i16 as i32 as u32
        );
    }
}

/// Starts a panel round: clears the timer and flags, plays cue `0x5EA` and
/// notifies the global panel manager.
///
/// # Original
/// - Ghidra: `FUN_806fb9d0` at `0x806FB9D0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb9d0_FUN_806fb9d0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x8B0`, `+0x8B4` and the four `+0x8BC..+0x8BF` flag bytes, plays
/// sound `0x5EA` at the panel position, and (when `0x8082F078` is set) marks
/// the manager slot `player * 0x10 + 0x7D` and calls `0x806FD440(manager, 0)`.
///
/// # Safety
/// `actor` must be live and the sound manager and panel manager initialised.
///
/// # Confidence
/// high - every store, the cue id and the manager writes are literal.
pub unsafe fn fn_806fb9d0(actor: usize) {
    platform::write_u16(actor + 0x8B4, 0);
    platform::write_u32(actor + 0x8B0, 0);
    platform::write_u8(actor + 0x8BC, 0);
    platform::write_u8(actor + 0x8BD, 0);
    platform::write_u8(actor + 0x8BE, 0);
    platform::write_u8(actor + 0x8BF, 0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x5EA,
        sample.as_ptr() as u32,
        0
    );

    let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
    if manager != 0 {
        platform::write_u8(actor + 0x8FC, 1);
        let slot = manager + (platform::read_u32(actor + 4) & 0xFF) as usize * 0x10;
        platform::write_u8(slot + 0x7D, 1);
        fn_806fd440(manager, 0);
    }
}

/// Advances the panel match: heading, timer, miss stage and round completion.
///
/// The per-player index `+0x8B8` selects a step from the `s16` table at
/// `0x807CC3F4`; that step is added to the panel angle `+0x8B4` and to the
/// heading `+0x102`, and its converted value advances the round timer at
/// `+0x8B0`. Crossing `0x3FFF` fires the one-shot [`fn_806fbcc0`] animation;
/// crossing `0x71B`/`0x1FFF` sets miss stage `1`/`2` and writes the player
/// character byte `+0x1035` to `2`/`1` for the affected slots. The per-player
/// angles are then refreshed by [`fn_806fb880`] and the 0x11 slot helpers by
/// [`fn_806fb740`].
///
/// When the timer passes `0xFFFE` the round is reset: timer, four flags and the
/// heading are cleared, the manager slot is resolved with
/// [`fn_806fcff0`], the `Wm_mg_panelopen` effect is spawned at the panel
/// position if the manager resolved nothing, and the class vtable slot `0xD4`
/// is dispatched with `0x8082EE48`.
///
/// # Original
/// - Ghidra: `FUN_806fba90` at `0x806FBA90` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fba90_FUN_806fba90.c`
///
/// # Arguments
/// * `actor` - mini-game panel object. The export loses the incoming `this`
///   because the body opens with the `0x802DCD70` register-save helper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, heading and timer words, the per-player character bytes,
/// the four miss flags and the round flags, spawns one effect and dispatches
/// one virtual call.
///
/// # Safety
/// `actor` must be live, the player table initialised, and the class vtable at
/// `+0x60` must contain slot `0xD4`.
///
/// # Confidence
/// medium - every branch and store is literal; the meaning of `0x802DE514` is
/// `// unknown:` (it is applied to the signed step and accumulated into the
/// timer), and `0x806FB7C0`/`0x806FE170` stay address calls because their own
/// bodies are not reconstructed in this pass.
pub unsafe fn fn_806fba90(actor: usize) {
    let step = platform::read_u16(
        crate::platform::rel(0x807C_C3F4) + platform::read_u16(actor + 0x8B8) as usize * 2,
    ) as i16;

    let angle = (platform::read_u16(actor + 0x8B4) as i16).wrapping_add(step);
    platform::write_u16(actor + 0x8B4, angle as u16);
    let heading = (platform::read_u16(actor + 0x102) as i16).wrapping_add(step);
    platform::write_u16(actor + 0x102, heading as u16);

    // unknown: 0x802DE514 converts the signed step; the C adds its result to
    // the u32 timer at +0x8B0.
    let delta = abi_call1!(0x802D_E514, step as i32 as u32) as i32;
    let timer = (platform::read_u32(actor + 0x8B0) as i32).wrapping_add(delta) as u32;
    platform::write_u32(actor + 0x8B0, timer);

    let mut stage = u8::from(0x71B < timer);
    if 0x1FFF < timer {
        stage = 2;
    }

    if 0x3FFF < timer && platform::read_u8(actor + 0x8FD) == 0 {
        platform::write_u8(actor + 0x8FD, 1);
        fn_806fbcc0(actor);
    }

    if stage != 0 {
        for index in 0..4usize {
            if platform::read_u8(actor + index + 0x8C4) == 0
                || platform::read_u8(actor + index + 0x8BC) != 0
            {
                continue;
            }
            let player = abi_call1!(0x8005_F900, index as u32) as usize;
            if platform::read_u8(actor + index + 0x8C0) == 1 {
                platform::write_u8(player + 0x1035, 2);
                platform::write_u8(actor + index + 0x8BC, 1);
            } else if stage == 2 {
                platform::write_u8(player + 0x1035, 1);
                platform::write_u8(actor + index + 0x8BC, 1);
            }
        }
    }

    fn_806fb880(actor);
    // unknown: 0x806FB740 (120 bytes) walks the 0x11 slot pointers and calls
    // 0x806FB610 per slot; it is not reconstructed in this pass, so the two
    // arguments of the call site are passed by address.
    abi_call2!(crate::platform::rel(0x806F_B740), actor as u32, platform::read_u16(actor + 0x8B4) as u32);

    if 0xFFFE < platform::read_u32(actor + 0x8B0) {
        platform::write_u16(actor + 0x8B4, 0);
        platform::write_u32(actor + 0x8B0, 0);
        fn_806fb910(actor);
        // unknown: 0x806FB7C0 (272 bytes) also opens with the register-save
        // helper and its receiver cannot be recovered; call it by address.
        abi_call2!(
            crate::platform::rel(0x806F_B7C0),
            actor as u32,
            platform::read_u16(actor + 0x8B4) as u32
        );
        platform::write_u8(actor + 0x8BC, 0);
        platform::write_u8(actor + 0x8BD, 0);
        platform::write_u8(actor + 0x8BE, 0);
        platform::write_u8(actor + 0x8BF, 0);

        let heading = platform::read_u16(actor + 0x102) as i16 as i32;
        platform::write_u16(actor + 0x102, if heading < 0x4000 { 0 } else { 0x8000 });

        let mut resolved = 0u32;
        let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
        if manager != 0 {
            resolved = fn_806fcff0(manager, (platform::read_u32(actor + 4) & 0xFF) as usize);
            // unknown: 0x806FE170 resets the manager's round records.
            abi_call1!(crate::platform::rel(0x806F_E170), manager);
            fn_806fd440(manager, 1);
        }

        if resolved == 0 {
            let position = crate::platform::GuestLocal::new( [
                platform::read_u32(actor + 0xAC),
                platform::read_u32(actor + 0xB0),
                platform::read_u32(crate::platform::rel(0x807C_C3F8)),
            ]);
            abi_call5!(
                0x8016_C890,
                crate::platform::rel(0x8080_2D20u32),
                0,
                position.as_ptr() as u32,
                0,
                0
            );
        }

        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EE48u32));
    }
}

/// Plays the panel-open animation frame for the current player.
///
/// Maps the player variant from [`fn_806fc2a0`] to frames `1`..`9` (`0x13` when
/// the variant is unknown) and starts that frame on the pane animation at
/// `+0x8D0` with the speed `0x807CC3B8`.
///
/// # Original
/// - Ghidra: `FUN_806fbcc0` at `0x806FBCC0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbcc0_FUN_806fbcc0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80166EF0` with the converted frame index and `0x80166F10` with the
/// speed, both on `+0x8D0`.
///
/// # Safety
/// `actor` must be live and the `+0x8D0` animation initialised.
///
/// # Confidence
/// high - the nine-way mapping and both calls are literal. Ghidra prints the
/// frame conversion as the `0x43300000` double trick, which is a u32→f32 cast.
pub unsafe fn fn_806fbcc0(actor: usize) {
    let variant = fn_806fc2a0(actor);
    let frame = match variant {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        7 => 8,
        8 => 9,
        _ => 0x13,
    };

    call_f32_u32x2(0x8016_6EF0, frame as f32, (actor + 0x8D0) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
}

/// Dispatches the panel's close command through the class vtable.
///
/// # Original
/// - Ghidra: `FUN_806fbda0` at `0x806FBDA0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbda0_FUN_806fbda0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `0xD4` on the object at `+0x60` with `0x8082EEC8`.
///
/// # Safety
/// `actor` must be live and its class vtable initialised.
///
/// # Confidence
/// high - the single indirect call is literal. Ghidra warns that it treated an
/// indirect jump as a call, which is the ordinary tail dispatch through the
/// loaded slot.
pub unsafe fn fn_806fbda0(actor: usize) {
    let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
    abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EEC8u32));
}

/// Plays the panel-miss animation and its miss effect for the current player.
///
/// Frames `10`..`18` are selected from [`fn_806fc2a0`] (`0x13` for an unknown
/// variant) and started on `+0x8D0`; [`fn_806fbeb0`] then spawns the
/// `Wm_mg_panelmiss*` effect that belongs to that variant.
///
/// # Original
/// - Ghidra: `FUN_806fbdc0` at `0x806FBDC0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbdc0_FUN_806fbdc0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts an animation frame and spawns one `Wm_mg_panelmiss*` effect.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the nine-way mapping, the two animation calls and the tail call are
/// literal.
pub unsafe fn fn_806fbdc0(actor: usize) {
    let variant = fn_806fc2a0(actor);
    let frame = match variant {
        0 => 10,
        1 => 11,
        2 => 12,
        3 => 13,
        4 => 14,
        5 => 15,
        6 => 16,
        7 => 17,
        8 => 18,
        _ => 0x13,
    };

    call_f32_u32x2(0x8016_6EF0, frame as f32, (actor + 0x8D0) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    fn_806fbeb0(actor);
}

/// Spawns the `Wm_mg_itemget_*` / `Wm_mg_panelmiss*` effect for a player.
///
/// The effect name is selected from [`fn_806fc2a0`]: variants `0`..`6` map to
/// the seven character item-get effects, variant `7` to `Wm_mg_panelmiss` and
/// variant `8` to `Wm_mg_panelmiss02`. The default (impossible for this class)
/// passes a null name, exactly as the export does.
///
/// # Original
/// - Ghidra: `FUN_806fbeb0` at `0x806FBEB0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbeb0_FUN_806fbeb0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the selected effect at `(+0xAC, +0xB0, 0x807CC3F8)`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - all nine names, the string table addresses and the spawn call are
/// literal.
pub unsafe fn fn_806fbeb0(actor: usize) {
    let name = match fn_806fc2a0(actor) {
        0 => crate::platform::rel(0x8080_2D78u32),
        1 => crate::platform::rel(0x8080_2D8C),
        2 => crate::platform::rel(0x8080_2DA0),
        3 => crate::platform::rel(0x8080_2DB4),
        4 => crate::platform::rel(0x8080_2DC8),
        5 => crate::platform::rel(0x8080_2DDC),
        6 => crate::platform::rel(0x8080_2DF0),
        7 => crate::platform::rel(0x8080_2E08),
        8 => crate::platform::rel(0x8080_2E18),
        _ => 0,
    };

    let position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(crate::platform::rel(0x807C_C3F8)),
    ]);
    abi_call5!(0x8016_C890, name, 0, position.as_ptr() as u32, 0, 0);
}

/// Spawns the panel-miss effect that matches a miss stage.
///
/// Stage `7` uses `Wm_mg_panelmiss` (`0x80802E50`); every other stage uses
/// `Wm_mg_panelmiss02` (`0x80802E64`).
///
/// # Original
/// - Ghidra: `FUN_806fbf90` at `0x806FBF90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbf90_FUN_806fbf90.c`
///
/// # Arguments
/// * `actor` - mini-game panel object that owns the spawn position.
/// * `stage` - miss stage, `7` or `8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect at `(+0xAC, +0xB0, 0x807CC3F8)`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the branch, both names and the spawn call are literal.
pub unsafe fn fn_806fbf90(actor: usize, stage: u32) {
    let name = if stage == 7 {
        crate::platform::rel(0x8080_2E50u32)
    } else {
        crate::platform::rel(0x8080_2E64)
    };
    let position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(crate::platform::rel(0x807C_C3F8)),
    ]);
    abi_call5!(0x8016_C890, name, 0, position.as_ptr() as u32, 0, 0);
}

/// Advances the panel match without the miss-stage character writes.
///
/// Identical to [`fn_806fba90`] except that the step table is `0x807CC3FC`,
/// the miss effects are not spawned, and a completed round notifies the global
/// manager by setting its slot flag instead of resolving a slot.
///
/// # Original
/// - Ghidra: `FUN_806fc020` at `0x806FC020` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc020_FUN_806fc020.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, heading, timer and round flags, calls the two slot
/// helpers and (when the manager exists) marks `+0x8FC` and the manager slot.
///
/// # Safety
/// `actor` must be live and the class vtable at `+0x60` must contain slot
/// `0xD4`.
///
/// # Confidence
/// medium - every branch and store is literal; `0x802DE514` keeps its
/// `// unknown:` conversion role from [`fn_806fba90`].
pub unsafe fn fn_806fc020(actor: usize) {
    let step = platform::read_u16(
        crate::platform::rel(0x807C_C3FC) + platform::read_u16(actor + 0x8B8) as usize * 2,
    ) as i16;

    let angle = (platform::read_u16(actor + 0x8B4) as i16).wrapping_add(step);
    platform::write_u16(actor + 0x8B4, angle as u16);
    let heading = (platform::read_u16(actor + 0x102) as i16).wrapping_add(step);
    platform::write_u16(actor + 0x102, heading as u16);

    let delta = abi_call1!(0x802D_E514, step as i32 as u32) as i32;
    let timer = (platform::read_u32(actor + 0x8B0) as i32).wrapping_add(delta) as u32;
    platform::write_u32(actor + 0x8B0, timer);

    if 0x3FFF < timer && platform::read_u8(actor + 0x8FD) == 0 {
        platform::write_u8(actor + 0x8FD, 1);
        fn_806fbcc0(actor);
    }

    fn_806fb880(actor);
    // unknown: 0x806FB740 (120 bytes) walks the 0x11 slot pointers and calls
    // 0x806FB610 per slot; it is not reconstructed in this pass, so the two
    // arguments of the call site are passed by address.
    abi_call2!(crate::platform::rel(0x806F_B740), actor as u32, platform::read_u16(actor + 0x8B4) as u32);

    if 0xFFFE < platform::read_u32(actor + 0x8B0) {
        platform::write_u16(actor + 0x8B4, 0);
        platform::write_u32(actor + 0x8B0, 0);
        fn_806fb910(actor);
        // unknown: 0x806FB7C0 keeps its address call; see fn_806fba90.
        abi_call2!(
            crate::platform::rel(0x806F_B7C0),
            actor as u32,
            platform::read_u16(actor + 0x8B4) as u32
        );
        platform::write_u8(actor + 0x8BC, 0);
        platform::write_u8(actor + 0x8BD, 0);
        platform::write_u8(actor + 0x8BE, 0);
        platform::write_u8(actor + 0x8BF, 0);

        let heading = platform::read_u16(actor + 0x102) as i16 as i32;
        platform::write_u16(actor + 0x102, if heading < 0x4000 { 0 } else { 0x8000 });

        let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
        if manager != 0 {
            platform::write_u8(actor + 0x8FC, 1);
            let slot = manager + (platform::read_u32(actor + 4) & 0xFF) as usize * 0x10;
            platform::write_u8(slot + 0x7D, 1);
        }

        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EF08u32));
    }
}

/// Waits for the manager to accept the panel and then closes it.
///
/// State `+0x360 == 1` hands the player id and variant to
/// [`fn_806fcf90`](0x806FCF90) and advances to state `2`; in state `2` the
/// manager's byte `+0x1D4` gates the close dispatch with `0x8082EE48`.
///
/// # Original
/// - Ghidra: `FUN_806fc1a0` at `0x806FC1A0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc1a0_FUN_806fc1a0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object; state word `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806FCF90` once, writes `+0x360 = 2`, and may dispatch the close
/// command.
///
/// # Safety
/// `actor` must be live and the manager at `0x8082F078` initialised before the
/// second state is entered.
///
/// # Confidence
/// medium - the state tests and both calls are literal; the manager byte
/// `+0x1D4` is `// unknown:` beyond being a completion flag.
pub unsafe fn fn_806fc1a0(actor: usize) {
    let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
    if platform::read_u32(actor + 0x360) == 1 {
        if manager != 0 {
            let player = platform::read_u32(actor + 4) & 0xFF;
            let variant = fn_806fc2a0(actor);
            abi_call4!(crate::platform::rel(0x806F_CF90), manager, actor, player, variant);
            platform::write_u32(actor + 0x360, 2);
        }
    } else if platform::read_u32(actor + 0x360) == 2
        && platform::read_u8(manager + 0x1D4) != 0
    {
        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EE48u32));
    }
}

// ---------------------------------------------------------------------------
// Wave 136: class-B bodies of `docs/SPEC_WAVE135_BASES.md` (0x80608D10..0x8078B120)
// ---------------------------------------------------------------------------

/// Scales a damped "lean" factor around `1.0` from an absolute angle code.
///
/// Takes `|code|` through the `0x4000` half-period fold, converts the resulting
/// signed halfword to `f32`, scales it by `value * 0.1 / 16384 * 0.0625`, and
/// then either subtracts that from `1.0` (when the flag word at `+0x8B8` is
/// clear) or adds it.
///
/// # Original
/// - Ghidra: `FUN_806fb540` at `0x806FB540` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb540_FUN_806fb540.c`
///
/// # Arguments
/// * `this` - actor: only the `u16` flag at `+0x8B8` is read.
/// * `code` - signed angle code handed to the `abs` helper in `r3`.
/// * `value` - scale factor multiplied into the lean amount.
///
/// # Returns
/// The lean factor in `f1`: `1.0 - x` or `1.0 + x`.
///
/// # Side effects
/// One call to the compiler `abs` helper at `0x802DE514`; no memory writes.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - all 50 words decode; the fold, the `0x4330` ladder, both constants and
/// both arms are literal in the export.
pub unsafe fn fn_806fb540(this: usize, code: i32, value: f32) -> f32 {
    // observed: 0x802DE514 is the compiler's `abs(i32)` helper (`((x >> 31) ^ x)
    // - (x >> 31)`), re-decoded from main.elf.
    let absolute = abi_call1!(0x802D_E514, code) as i32;
    // observed: `extsh` narrows the result before the half-period fold.
    let mut folded = absolute as i16 as i32;
    if folded > 0x4000 {
        // observed: `lis 1` / `addi -0x8000` / `subf` / `extsh`.
        folded = (0x8000 - folded) as i16 as i32;
    }
    // observed: the 0x43300000 ladder is the signed-int -> double conversion;
    // the pool cell at 0x807CC3E8 is 2^52 + 2^31.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (folded as u32 as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_C3E8));
    let mut scale = 0.1f32 * converted as f32; // observed: 0x807CC3DC
    scale /= 16384.0; // observed: 0x807CC3E0 (the half-period as a float)
    scale *= value;
    scale *= 0.0625; // observed: 0x807CC3E4

    if crate::game::layouts::DaMiniGameWireMesh::at(this as usize).unk_8b8() == 0 {
        1.0 - scale // observed: 0x807CC3B4
    } else {
        1.0 + scale
    }
}

/// Positions slot `index` of a segmented base object and copies the derived
/// radius/height into the resolved child.
///
/// # Original
/// - Ghidra: `FUN_806fb610` at `0x806FB610` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb610_FUN_806fb610.c`
///
/// # Arguments
/// * `this` - parent table object; `+0x6E8`, `+0x884`, `+0x774`, `+0x7FC`,
///   `+0x738` and `+0x740` must be valid for the given index.
/// * `angle` - 1/65536-turn angle added to the slot's stored base angle.
/// * `index` - slot selector, expected `0..N`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162D00` (handle lookup) and [`fn_806fb540`] (lean scale), and
/// writes the child's `+0x102`, `+0xAC`, `+0xB4` and `+0xDC..+0xE4`.
///
/// # Safety
/// `this` must be a live table object and every looked-up handle must resolve to
/// a writable child.
///
/// # Confidence
/// high - all offsets, both trig calls and the save/restore helpers are literal;
/// `0x80162D00` and `0x806FB540` are already translated.
pub unsafe fn fn_806fb610(this: usize, angle: i16, index: i32) {
    let word_offset = (index as u32).wrapping_mul(4) as usize;
    let handle = platform::read_u32(this + 0x6E8 + word_offset);
    let target = abi_call1!(0x8016_2D00, handle) as usize;
    if target == 0 {
        return;
    }

    // observed: `lha` at the halfword table then a 32-bit add; the store keeps
    // the low halfword.
    let base = platform::read_u16(this + 0x884 + (index as u32).wrapping_mul(2) as usize) as i16;
    platform::write_u16(target + 0x102, base.wrapping_add(angle) as u16);

    let a = platform::read_f32(this + 0x774 + word_offset);
    let b = platform::read_f32(this + 0x7FC + word_offset);

    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_C3F0));
    let radians = (angle as u16) as f32 * inverse256;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);

    platform::write_f32(
        target + 0xAC,
        crate::game::layouts::DaMiniGameWireMesh::at(this as usize).unk_738() + cosine * a + sine * b,
    );
    platform::write_f32(
        target + 0xB4,
        crate::game::layouts::DaMiniGameWireMesh::at(this as usize).unk_740() + (cosine * b - sine * a),
    );

    // observed: the lean helper is given `this`, not `target`, and the angle it
    // receives is `this[0x102]`.
    let code = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32;
    let value = fn_806fb540(this, code, a);
    platform::write_f32(target + 0xDC, value);
    platform::write_f32(target + 0xE0, value);
    platform::write_f32(target + 0xE4, value);
}

/// Re-aims every live child slot of the table object.
///
/// Walks the 17 handle words at `this + 0x6E8` (stride 4). The first zero
/// handle stops the walk, otherwise [`fn_806fb610`] is called for that slot.
///
/// # Original
/// - Ghidra: `FUN_806fb740` at `0x806F_B740` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb740_FUN_806fb740.c`
///
/// # Arguments
/// * `this` - table object; handle array at `+0x6E8`.
/// * `angle` - angle forwarded unchanged to every live child.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 17 calls to [`fn_806fb610`]; stops as soon as a handle word is zero.
///
/// # Safety
/// `this` must be live and the 17 handle words readable; each resolved handle
/// must satisfy [`fn_806fb610`]'s requirements.
///
/// # Confidence
/// high - the loop bound `0x11`, the `+0x6E8` base, the 4-byte stride and the
/// zero-handle early exit are all read from the raw words; the callee is
/// already translated.
pub unsafe fn fn_806fb740(this: usize, angle: i16) {
    let mut index = 0u32;
    while index < 0x11 {
        if platform::read_u32(this + 0x6E8 + index as usize * 4) == 0 {
            return;
        }
        fn_806fb610(this, angle, index as i32);
        index += 1;
    }
}

/// Re-aims and re-colours every live child slot after a round reset.
///
/// Walks the 17 handle words at `+0x6E8` (stride 4); the matching signed base
/// angle is at `+0x884` (stride 2) and the slot scale is the float at `+0x840`
/// (stride 4). Every handle that resolves through `0x80162D00` gets its
/// `+0x102` angle set to `base + heading`, its `+0xB0` scale copied, its
/// `+0x524` word cleared, three `1.0` factors written to `+0xDC..+0xE4` and the
/// callback `0x80095950` installed at `+0x184`. The pass ends with the global
/// flush `0x80044AC0(0)`.
///
/// # Original
/// - Ghidra: `FUN_806fb7c0` at `0x806FB7C0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fb7c0_FUN_806fb7c0.c`
///
/// # Arguments
/// * `this` - table object; handles `+0x6E8`, base angles `+0x884`, scales
///   `+0x840`.
/// * `heading` - 32-bit angle added to every slot's signed base angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 17 child writes and the trailing `0x80044AC0(0)` flush.
///
/// # Safety
/// `this` must be live, the 17 handles readable, and each resolved child
/// writable.
///
/// # Confidence
/// high - the `0x11` bound, all three strides, the `1.0` constant at
/// `0x807CC3B4`, the callback address `0x80095950` and the flush call are read
/// from the raw words; the two arguments match both existing call sites in
/// [`fn_806fba90`]/[`fn_806fc020`], which pass `this` and the `+0x8B4` angle.
pub unsafe fn fn_806fb7c0(this: usize, heading: i32) {
    let one = platform::read_f32(crate::platform::rel(0x807C_C3B4));
    for index in 0..0x11usize {
        if platform::read_u32(this + 0x6E8 + index * 4) == 0 {
            continue;
        }
        let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x6E8 + index * 4)) as usize;
        if target == 0 {
            continue;
        }
        let base = platform::read_u16(this + 0x884 + index * 2) as i16;
        platform::write_u16(target + 0x102, (base as i32).wrapping_add(heading) as u16);
        platform::write_f32(target + 0xB0, platform::read_f32(this + 0x840 + index * 4));
        platform::write_u32(target + 0x524, 0);
        platform::write_f32(target + 0xDC, one);
        platform::write_f32(target + 0xE0, one);
        platform::write_f32(target + 0xE4, one);
        platform::write_u32(target + 0x184, 0x8009_5950);
    }
    abi_call1!(0x8004_4AC0, 0);
}
