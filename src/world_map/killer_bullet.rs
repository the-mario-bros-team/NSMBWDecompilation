//! `daWmKillerBullet_c`: the Bullet Bill of the map that is launched at the
//! player (`killer` model), 27 functions.
//!
//! Start at [`da_wm_killer_bullet_create_model`] (it loads the models). The fields are typed by the
//! [`DaWmKillerBullet`] view of guest memory
//! (`layouts/worldmap/daWmKillerBullet_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmKillerBullet, FBase, Rec80769040Entry, Rec80769290Entry, Rec807694b0Candidate, Rec807698a0Record, WmKillerBulletUnk1b4, WmKillerBulletUnk1fc};
use super::engine::*;

/// Data table at `0x8081_6088`, indexed by `place_bullet_by_variant_80768a80`.
const TBL_80816088: usize = 0x8081_6088;

/// `"killer"`
const STR_KILLER: usize = 0x8081_6180;
/// `"g3d/killer.brres"`
const STR_G3D_KILLER_BRRES: usize = 0x8081_616C;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_6188;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_6198;
/// `"skl_root"`
const STR_SKL_ROOT: usize = 0x8081_61A8;
/// `daWmKillerBullet_c`'s vtable.
const VTABLE: u32 = 0x8081_61C0;


/// Constructs the launcher shell.
///
/// # Original
/// - Ghidra: `FUN_80768800` at `0x80768800` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768800_FUN_80768800.c`
///
/// # Arguments
/// * `actor` - storage for the new launcher.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x8016A2F0`; installs vtable
/// `0x808161C0` at `+0x60` and clears `+0x1D4`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the vtable, the two helper calls and the store are literal.
pub unsafe fn da_wm_killer_bullet_ctor(actor: usize) -> usize {
    let killer_bullet = DaWmKillerBullet::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmKillerBullet::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, killer_bullet.heap_allocator_addr());
    abi_call1!(SMDL_CT, killer_bullet.model_addr());
    killer_bullet.set_unk_1d4(0);
    actor
}


/// Places the launcher according to its variant.
///
/// Variant 0 binds the live projectile found by [`find_projectile_by_owner_807694b0`] and copies its
/// position; variants 1 and 2 teleport to the recorded `0x80832720` point,
/// reset the colour and (variant 2) pick the entry from the `0x80816088`
/// table and arm the projectile through [`arm_projectile_start_effect_80769170`].
///
/// # Original
/// - Ghidra: `FUN_80768A80` at `0x80768A80` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768a80_FUN_80768a80.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`stop_launcher_effect_80768f50`], [`find_projectile_by_owner_807694b0`], [`copy_cannon_muzzle_to_bullet_80769590`], `0x800F6410`,
/// [`arm_projectile_start_effect_80769170`]; writes position, colour and `+0x10C`/`+0x1EC..+0x1F4`.
///
/// # Safety
/// `actor` must be live and the projectile list initialised.
///
/// # Confidence
/// medium - the three branches are literal; the `0x80832720` record and the
/// `0x80816088` stride table have inferred roles.
pub unsafe fn place_bullet_by_variant_80768a80(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8076_8F50u32), || stop_launcher_effect_80768f50(actor));

    match fbase.params() >> 16 {
        0 => {
            let projectile = crate::platform::in_frame(crate::platform::rel(0x8076_94B0u32), || find_projectile_by_owner_807694b0(actor));
            killer_bullet.set_unk_1b4(projectile);
            crate::platform::in_frame(crate::platform::rel(0x8076_9590u32), || copy_cannon_muzzle_to_bullet_80769590(actor));
        }
        1 => {
            abi_call2!(0x800F_6410, actor, crate::platform::rel(0x8083_2720u32));
            body.pos().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_272C))));
            body.pos().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_2730))));
            body.pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_2734))));
            let colour = platform::read_u32(crate::platform::rel(0x8081_602C));
            body.scale().set_x(f32::from_bits(colour));
            body.scale().set_y(f32::from_bits(colour));
            body.scale().set_z(f32::from_bits(colour));
        }
        2 => {
            abi_call2!(0x800F_6410, actor, crate::platform::rel(0x8083_2720u32));
            body.pos().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_272C))));
            body.pos().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_2730))));
            body.pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x8083_2734))));
            let colour = platform::read_u32(crate::platform::rel(0x8081_602C));
            body.scale().set_x(f32::from_bits(colour));
            body.scale().set_y(f32::from_bits(colour));
            body.scale().set_z(f32::from_bits(colour));

            let index = platform::read_u32(crate::platform::rel(0x8083_2738));
            body.set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(TBL_80816088) + index as usize * 0x18)));
            killer_bullet.set_unk_1ec(platform::read_u32(crate::platform::rel(0x8083_272C)));
            killer_bullet.set_unk_1f0(platform::read_u32(crate::platform::rel(0x8083_2730)));
            killer_bullet.set_unk_1f4(platform::read_u32(crate::platform::rel(0x8083_2734)));
            crate::platform::in_frame(crate::platform::rel(0x8076_9170u32), || arm_projectile_start_effect_80769170(actor));
        }
        _ => {}
    }
}

/// Destroys or hides the launcher when it can no longer fire.
///
/// # Original
/// - Ghidra: `FUN_80768CF0` at `0x80768CF0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768cf0_FUN_80768cf0.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// When the fire state is neither `0` nor `1`, or the launcher is variant 1,
/// runs virtual `+0x14` on the model at `+0x1A4` and calls `0x800F6920`.
///
/// # Safety
/// `actor` and the model at `+0x1A4` must be live.
///
/// # Confidence
/// high - both conditions and the two calls are literal.
pub unsafe fn destroy_or_hide_launcher_80768cf0(actor: usize) -> u32 {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let fbase = FBase::at(actor);
    let state = killer_bullet.unk_1b0();
    if (state != 0 && state != 1) || fbase.params() >> 16 == 1 {
        // observed: `lwzu r12,0x1a4(r3)`: the object is embedded at `+0x1A4`.
        vmethod0(actor + 0x1A4, 0x14);
        abi_call2!(0x800F_6920, actor, 1);
    }
    1
}

/// Loads the launcher's `killer` model and `character_SV` frame.
///
/// # Original
/// - Ghidra: `FUN_80768D70` at `0x80768D70` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768d70_FUN_80768d70.c`
///
/// # Arguments
/// * `actor` - the launcher object; arena at `+0x188`, model at `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the arena, loads `killer`/`g3d_killer.brres`, creates the model,
/// calls `0x800F2A30`, frees the arena and attaches the `character_SV` frame
/// through `0x800F6710`.
///
/// # Safety
/// `actor` must be writable and the stage archive loaded.
///
/// # Confidence
/// high - all three resource strings and every call are literal.
pub unsafe fn da_wm_killer_bullet_create_model(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        killer_bullet.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_KILLER),
        crate::platform::rel(STR_G3D_KILLER_BRRES)
    )]);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, holder.as_mut_ptr() as u32, crate::platform::rel(STR_KILLER))]);
    abi_call6!(
        SMDL_CREATE,
        killer_bullet.model_addr(),
        model.as_mut_ptr() as u32,
        killer_bullet.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A30, killer_bullet.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, killer_bullet.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        actor,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Applies the launcher transform with the model-derived scale bias.
///
/// Adds `0x807CF034 * model[+0xC]` to the three colour words and then builds
/// the matrix from `+0xAC..+0xB4` plus the `+0x100` angles.
///
/// # Original
/// - Ghidra: `FUN_80768E40` at `0x80768E40` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768e40_FUN_80768e40.c`
///
/// # Arguments
/// * `actor` - the launcher object; model at `+0x1FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150`,
/// `0x8016A1A0`; reads the model's `+0xC`.
///
/// # Safety
/// `actor` and the model at `+0x1FC` must be live.
///
/// # Confidence
/// medium - the arithmetic is literal; the meaning of the model `+0xC` scale
/// field and of `0x807CF034` are inferred.
pub unsafe fn da_wm_killer_bullet_calc_model(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let model = killer_bullet.unk_1fc() as usize;
    let model_obj = WmKillerBulletUnk1fc::at(model);
    let scale = platform::read_f32(crate::platform::rel(0x807C_F034)) * model_obj.unk_c();

    let mut colour = crate::platform::GuestLocal::new( [
        body.scale().x() + scale,
        body.scale().y() + scale,
        body.scale().z() + scale,
    ]);

    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = body.angle().x() as u16;
    y[0] = body.angle().y() as u16;
    z[0] = body.angle().z() as u16;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, killer_bullet.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, killer_bullet.model_addr(), colour.as_mut_ptr() as u32);
    abi_call2!(SCN_LEAF_CALC, killer_bullet.model_addr(), 0);
}

/// Stops the launcher's active effect and clears its fire state.
///
/// # Original
/// - Ghidra: `FUN_80768F50` at `0x80768F50` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768f50_FUN_80768f50.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1E4` is non-negative, calls `0x801034E0` and resets it to `-1`;
/// always clears `+0x1B0`.
///
/// # Safety
/// `actor` and the effect manager at `0x8042A26C` must be live.
///
/// # Confidence
/// high - the guard, the call and both stores are literal.
pub unsafe fn stop_launcher_effect_80768f50(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    if killer_bullet.unk_1e4() >= 0 {
        abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), (killer_bullet.unk_1e4() as u32));
        killer_bullet.set_unk_1e4(-1);
    }
    killer_bullet.set_unk_1b0(0);
}

/// Re-arms the projectile when the launcher is idle.
///
/// # Original
/// - Ghidra: `FUN_80768FA0` at `0x80768FA0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768fa0_FUN_80768fa0.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For variant 0 only, calls [`forward_to_check_cannon_can_fire_807695f0`] and then [`wait_for_cannon_to_fire_80769040`] when the
/// projectile is available.
///
/// # Safety
/// `actor` and its projectile pointer must be valid.
///
/// # Confidence
/// high - the variant guard and the two calls are literal.
pub unsafe fn wait_for_cannon_if_can_arm_80768fa0(actor: usize) {
    let fbase = FBase::at(actor);
    if fbase.params() >> 16 == 0 && forward_to_check_cannon_can_fire_807695f0(actor) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8076_9040u32), || wait_for_cannon_to_fire_80769040(actor));
    }
}

/// Enters the "fired" state and notifies the projectile.
///
/// # Original
/// - Ghidra: `FUN_80768FF0` at `0x80768FF0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768ff0_FUN_80768ff0.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1B0 = 4` and calls `0x80769F00` (outside this lane).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the state store is literal; Ghidra lost the argument list of
/// `0x80769F00`, which the neighbouring call sites show takes `actor`.
pub unsafe fn set_unk_1b0_and_call_80769f00_80768ff0(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    killer_bullet.set_unk_1b0(4);
    abi_call1!(crate::platform::rel(0x8076_9F00), actor);
}

/// Waits for or consumes the live projectile.
///
/// When the projectile is gone the launcher clears `+0x204` and resets through
/// [`stop_launcher_effect_80768f50`]; otherwise it copies the projectile position through
/// [`copy_cannon_muzzle_to_bullet_80769590`], enters state `1` with the countdown taken from the variant
/// table at [`get_params_80769600`], stops the effect and calls `0x800F6CB0`.
///
/// # Original
/// - Ghidra: `FUN_80769040` at `0x80769040` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769040_FUN_80769040.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`forward_to_check_cannon_can_fire_807695f0`], [`stop_launcher_effect_80768f50`], [`copy_cannon_muzzle_to_bullet_80769590`],
/// [`get_params_80769600`], `0x801034E0` and `0x800F6CB0`; writes `+0x204`, `+0x1B0`,
/// `+0x1B8`, `+0x1E4`.
///
/// # Safety
/// `actor`, its projectile and the effect manager must be live.
///
/// # Confidence
/// medium - the branch tree is literal; the float-to-int countdown and the
/// role of `0x800F6CB0` are inferred.
pub unsafe fn wait_for_cannon_to_fire_80769040(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    if forward_to_check_cannon_can_fire_807695f0(actor) == 0 {
        killer_bullet.set_unk_204(0);
        crate::platform::in_frame(crate::platform::rel(0x8076_8F50u32), || stop_launcher_effect_80768f50(actor));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8076_9590u32), || copy_cannon_muzzle_to_bullet_80769590(actor));
        let entry = get_params_80769600(actor);
        let countdown = Rec80769040Entry::at(entry).unk_14();
        killer_bullet.set_unk_1b0(1);
        killer_bullet.set_unk_1b8(countdown as i32);
        if killer_bullet.unk_1e4() >= 0 {
            abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), (killer_bullet.unk_1e4() as u32));
            killer_bullet.set_unk_1e4(-1);
        }
        abi_call1!(0x800F_6CB0, actor);
    }
}

/// Arms the projectile and starts its `skl_root` effect.
///
/// # Original
/// - Ghidra: `FUN_80769170` at `0x80769170` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769170_FUN_80769170.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1C0`, loads the countdown from `0x80816076` into `+0x1B8`, sets
/// state `+0x1B0 = 3`, and starts effect `0x14` on `skl_root` through
/// `0x80103410`; stores the handle at `+0x1E4`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - the effect id and the `skl_root` string are literal.
pub unsafe fn arm_projectile_start_effect_80769170(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    killer_bullet.set_unk_1c0((0) as i32);
    // observed 0x807691B0: `lha r4,0x4e(r4)` -> the signed halfword at
    // 0x80816076 (`0x000A` = 10, the fuse countdown).
    killer_bullet.set_unk_1b8(((platform::read_u16(crate::platform::rel(0x8081_6076)) as i16 as i32) as u32) as i32);
    killer_bullet.set_unk_1b0(3);
    let handle = abi_call6!(
        0x8010_3410,
        platform::read_u32(0x8042_A26C),
        0x14,
        killer_bullet.model_addr(),
        crate::platform::rel(STR_SKL_ROOT),
        body.angle().addr,
        body.scale().addr
    );
    killer_bullet.set_unk_1e4((handle) as i32);
}

/// Advances the launcher's fusing phase.
///
/// While `+0x1B8` is positive it only decrements the countdown. At zero it
/// updates the motion, compares the model speed against `0x80816028`, drops
/// the effect when the speed exceeds the threshold and finally runs the
/// projectile's proximity state machine through `0x807699D0`.
///
/// # Original
/// - Ghidra: `FUN_807691E0` at `0x807691E0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807691e0_FUN_807691e0.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CC00`, `0x8006CD40`, `0x801C1650`, `0x802BE470`,
/// `0x801034E0` and `0x807699D0`; may clear `+0x124` and `+0x1E4`.
///
/// # Safety
/// `actor`, its projectile and the effect manager must be live.
///
/// # Confidence
/// medium - all calls are explicit; the speed threshold semantic is inferred
/// from the `ABS` comparison.
pub unsafe fn advance_delayed_bullet_flight_807691e0(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    if killer_bullet.unk_1b8() < 1 {
        platform::call1(D_BASE_ACTOR_CALC_SPEED, actor as u32);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, actor);
        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, body.pos().addr, (actor + 0x1EC) as u32);
        let speed = call_f32_f32(MATH_F32_SQRT, squared);
        if platform::read_f32(crate::platform::rel(0x8081_6028)) < speed.abs() {
            let slot = killer_bullet.unk_1e4();
            if slot >= 0 {
                // observed: r4 still holds the +0x1E4 slot, which 0x801034E0
                // indexes by.
                abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), slot);
                killer_bullet.set_unk_1e4(-1);
            }
            body.set_draw_enabled(false);
        }
        abi_call1!(crate::platform::rel(0x8076_99D0), actor);
    } else {
        killer_bullet.set_unk_1b8(killer_bullet.unk_1b8() - 1);
    }
}

/// Starts the projectile detonation sequence.
///
/// Copies the variant table entry to `+0x10C`, resets the colour, enters state
/// `2`, records the launcher type in the projectile's `+0x20C`, aims the
/// projectile at its spawn point and triggers the burst and countdown.
///
/// # Original
/// - Ghidra: `FUN_80769290` at `0x80769290` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769290_FUN_80769290.c`
///
/// # Arguments
/// * `actor` - the launcher object; projectile at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`get_params_80769600`], `0x800F6410`, [`play_projectile_burst_807683e0`]; writes `+0x10C`,
/// `+0xDC..+0xE4`, `+0x1B0`, `+0x1BC`, `+0x1C0`, `+0x1CC`, `+0x1E8`, `+0x1F9`
/// and the projectile's `+0x20C`.
///
/// # Safety
/// `actor` and the projectile at `+0x1B4` must be live.
///
/// # Confidence
/// medium - the stores are literal; the `+0x10C` table entry and the aim
/// vector roles are inferred.
pub unsafe fn launch_bullet_from_cannon_80769290(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let entry = get_params_80769600(actor);
    body.set_forward_speed(f32::from_bits(Rec80769290Entry::at(entry).unk_c()));

    let colour = platform::read_u32(crate::platform::rel(0x8081_602C));
    body.scale().set_x(f32::from_bits(colour));
    body.scale().set_y(f32::from_bits(colour));
    body.scale().set_z(f32::from_bits(colour));
    killer_bullet.set_unk_1b0(2);
    killer_bullet.set_unk_1bc(0);
    killer_bullet.set_unk_1c0((0) as i32);
    killer_bullet.set_unk_1cc((0) as i32);

    let projectile = killer_bullet.unk_1b4() as usize;
    let bullet_1b4 = WmKillerBulletUnk1b4::at(projectile);
    bullet_1b4.set_unk_20c((fbase.params() & 0xFF) as i32);
    killer_bullet.set_unk_1f8(0);

    let delta = crate::platform::GuestLocal::new( [
        bullet_1b4.unk_1f8() - body.pos().x(),
        bullet_1b4.unk_1fc() - body.pos().y(),
        bullet_1b4.unk_200() - body.pos().z(),
    ]);
    abi_call2!(0x800F_6410, actor, delta.as_ptr() as u32);

    crate::platform::in_frame(crate::platform::rel(0x8076_83E0u32), || play_projectile_burst_807683e0(projectile));
    killer_bullet.set_unk_1e8(10);
    killer_bullet.set_unk_1f9(1);
}

/// Finds the projectile whose owner byte matches the launcher's `+0x800` slot.
///
/// # Original
/// - Ghidra: `FUN_807694B0` at `0x807694B0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807694b0_FUN_807694b0.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// The matching `0x275` actor pointer, or `0`.
///
/// # Side effects
/// Walks the actor list through `0x8006C500`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - the list walk and the byte comparison are literal.
pub unsafe fn find_projectile_by_owner_807694b0(actor: usize) -> u32 {
    let fbase = FBase::at(actor);
    let wanted = fbase.params() >> 8 & 0xFF;
    let mut candidate = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x275, 0);
    loop {
        if candidate == 0 {
            return 0;
        }
        if Rec807694b0Candidate::at(candidate as usize).unk_4() & 0xFF == wanted {
            return candidate;
        }
        candidate = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x275, candidate);
    }
}

/// Aims the launcher at the player from the projectile offset.
///
/// # Original
/// - Ghidra: `FUN_80769520` at `0x80769520` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769520_FUN_80769520.c`
///
/// # Arguments
/// * `actor` - the launcher object; projectile at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F6410` with the vector from the projectile to the player.
///
/// # Safety
/// The player at `0x8042A1A0` and the projectile must be live.
///
/// # Confidence
/// medium - the subtraction is literal; the two constant words are kept as
/// raw bits because Ghidra typed them `undefined4`.
pub unsafe fn face_bullet_toward_player_80769520(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(player);
    let projectile = killer_bullet.unk_1b4() as usize;
    let bullet_1b4 = WmKillerBulletUnk1b4::at(projectile);
    let mut vector = crate::platform::GuestLocal::new( [0u32; 3]);
    vector[0] = (demo.unk_ac() - bullet_1b4.unk_ac())
        .to_bits();
    vector[1] = platform::read_u32(crate::platform::rel(0x807C_EFF4));
    vector[2] = platform::read_u32(crate::platform::rel(0x807C_EFF4));
    abi_call2!(0x800F_6410, actor, vector.as_ptr() as u32);
}

/// Copies the projectile position and colour onto the launcher.
///
/// # Original
/// - Ghidra: `FUN_80769590` at `0x80769590` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769590_FUN_80769590.c`
///
/// # Arguments
/// * `actor` - the launcher object; projectile at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0x1EC..+0x1F4` to `+0xAC..+0xB4`, writes the `0x807CF038` colour
/// to `+0xDC..+0xE4` and calls [`face_bullet_toward_player_80769520`].
///
/// # Safety
/// `actor` and the projectile must be live.
///
/// # Confidence
/// high - the copy chain and the colour store are literal.
pub unsafe fn copy_cannon_muzzle_to_bullet_80769590(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let projectile = killer_bullet.unk_1b4() as usize;
    let bullet_1b4 = WmKillerBulletUnk1b4::at(projectile);
    body.pos().set_x(f32::from_bits(bullet_1b4.unk_1ec()));
    body.pos().set_y(f32::from_bits(bullet_1b4.unk_1f0()));
    body.pos().set_z(f32::from_bits(bullet_1b4.unk_1f4()));
    let colour = platform::read_u32(crate::platform::rel(0x807C_F038));
    body.scale().set_x(f32::from_bits(colour));
    body.scale().set_y(f32::from_bits(colour));
    body.scale().set_z(f32::from_bits(colour));
    crate::platform::in_frame(crate::platform::rel(0x8076_9520u32), || face_bullet_toward_player_80769520(actor));
}

/// Returns whether the launcher's projectile may arm.
///
/// # Original
/// - Ghidra: `FUN_807695F0` at `0x807695F0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807695f0_FUN_807695f0.c`
///
/// # Arguments
/// * `actor` - the launcher object; projectile at `+0x1B4`.
///
/// # Returns
/// The projectile's eligibility result from [`check_cannon_can_fire_80768590`] with
/// `immediate = 0`.
///
/// # Side effects
/// Calls [`check_cannon_can_fire_80768590`].
///
/// # Safety
/// The projectile pointer must be live.
///
/// # Confidence
/// high - the single call and the `0` argument are literal.
pub unsafe fn forward_to_check_cannon_can_fire_807695f0(actor: usize) -> u32 {
    let killer_bullet = DaWmKillerBullet::at(actor);
    check_cannon_can_fire_80768590(killer_bullet.unk_1b4() as usize, 0)
}

/// Points at the launcher's per-variant parameter block.
///
/// # Original
/// - Ghidra: `FUN_80769600` at `0x80769600` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769600_FUN_80769600.c`
///
/// # Arguments
/// * `actor` - the launcher object.
///
/// # Returns
/// `0x8081607C + (type & 0xFF) * 0x18`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The caller must treat the result as a read-only six-word record.
///
/// # Confidence
/// high - the base address, mask and stride are literal.
pub unsafe fn get_params_80769600(actor: usize) -> usize {
    let fbase = FBase::at(actor);
    crate::platform::rel(0x8081_607C) + (fbase.params() & 0xFF) as usize * 0x18
}

// ---------------------------------------------------------------------------
// Killer-launcher throw tail and the `cobKinopio` actor
// (0x80769620..0x8076B4A0, wave 61)
// ---------------------------------------------------------------------------

/// Selects the projectile slot that matches the launcher's variant.
///
/// # Original
/// - Ghidra: `FUN_80769620` at `0x80769620` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769620_FUN_80769620.c`
///
/// # Arguments
/// * `actor` - the launcher object; the live projectile is at `+0x1B4` and the
///   variant is the low byte of `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`check_slot_armed_80768350`] on the projectile with `9` for variant `0`, otherwise
/// `variant - 1`.
///
/// # Safety
/// `actor` and its projectile must be live.
///
/// # Confidence
/// high - the variant read, the `9` fallback and the call are literal.
pub unsafe fn check_cannon_slot_for_variant_80769620(actor: usize) -> u32 {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let fbase = FBase::at(actor);
    let variant = fbase.params() & 0xFF;
    let index = if variant == 0 { 9 } else { variant as i32 - 1 };
    check_slot_armed_80768350(killer_bullet.unk_1b4() as usize, index)
}

/// Resets all ten projectile slots and advances the armed slot.
///
/// # Original
/// - Ghidra: `FUN_80769640` at `0x80769640` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769640_FUN_80769640.c`
///
/// # Arguments
/// * `actor` - the launcher object; the live projectile is at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the "detonated" byte and selects every slot `0..10`, then advances the
/// projectile's `+0x20C` index (wrapping `9` back to `0`) and selects it.
///
/// # Safety
/// `actor` and its projectile must be live; the projectile's `+0x214` slot
/// array must hold ten valid slot objects.
///
/// # Confidence
/// medium - the ten-iteration loop and the wrap are literal; the role of the
/// `+0x20C` index as "next slot" is inferred from the wrap.
pub unsafe fn reset_slots_advance_armed_80769640(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let projectile = killer_bullet.unk_1b4() as usize;
    let bullet_1b4 = WmKillerBulletUnk1b4::at(projectile);
    for index in 0..10 {
        set_slot_flag_807683c0(projectile, index, 0);
        set_slot_byte_204_807683a0(projectile, index);
    }
    let current = bullet_1b4.unk_20c();
    let next = if current == 9 { 0 } else { current + 1 };
    set_slot_flag_807683c0(projectile, next, 1);
}

/// Arms the launcher when the player stands inside the throw zone.
///
/// # Original
/// - Ghidra: `FUN_807696d0` at `0x807696D0` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807696d0_FUN_807696d0.c`
///
/// # Arguments
/// * `actor` - the launcher object; armed flag at `+0x1D4`, effect handle at
///   `+0x1FC`, position at `+0xAC..+0xB4`, variant at `+0x04`, projectile at
///   `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the actor is not armed, tests the six-float zone record at
/// `0x80832740` ([`test_position_in_zone_807698a0`]) and the projectile distance
/// ([`check_bullet_near_cannon_80769e90`]), then the two script gates `0x801012F0`/`0x80101090`.
/// On success it sets `+0x1D4`, emits effect `0xF` through `0x80103390`, copies
/// the launcher position and variant into `0x80832720..0x8083273C`, stores the
/// projectile-relative offset and plays `0x801016B0`. When `0x80101090`
/// returns non-zero it hides the player through `0x80101230` and calls
/// [`set_unk_1b0_and_call_80769f00_80768ff0`].
///
/// # Safety
/// `actor` and the player at `0x8042A1A0` must be live.
///
/// # Confidence
/// medium - every guard, store and call is literal; the effect ids and the two
/// script gates have inferred roles.
pub unsafe fn trigger_bullet_encounter_in_zone_807696d0(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if killer_bullet.unk_1d4() != 0 {
        return;
    }

    let in_zone =
        test_position_in_zone_807698a0(actor, crate::platform::rel(0x8083_2740)) != 0 && crate::platform::in_frame(crate::platform::rel(0x8076_9E90u32), || check_bullet_near_cannon_80769e90(actor)) != 0;
    if !in_zone || call0_ret(0x8010_12F0) == 0 {
        return;
    }

    killer_bullet.set_unk_1d4(1);
    if call0_ret(0x8010_1090) == 0 {
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let demo = DWmDemoActor::at(player);
        let scale = platform::read_f32(crate::platform::rel(0x807C_F03C));
        let x = body.pos().x() + demo.unk_ac();
        let y = body.pos().y() + demo.unk_b0();
        let z = body.pos().z() + demo.unk_b4();
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        point[0] = (x * scale).to_bits();
        point[1] = (y * scale).to_bits();
        point[2] = (z * scale).to_bits();
        abi_call5!(
            D_WM_EFFECT_MANAGER_PLAY_EFFECT,
            platform::read_u32(0x8042_A26C),
            0xF,
            point.as_ptr() as u32,
            0,
            0
        );

        platform::write_u32(crate::platform::rel(0x8083_272C), body.pos().x().to_bits());
        platform::write_u32(crate::platform::rel(0x8083_2730), body.pos().y().to_bits());
        platform::write_u32(crate::platform::rel(0x8083_2734), body.pos().z().to_bits());
        platform::write_u32(crate::platform::rel(0x8083_2738), fbase.params() & 0xFF);
        platform::write_u32(crate::platform::rel(0x8083_273C), fbase.params() >> 8 & 0xFF);

        let projectile = killer_bullet.unk_1b4() as usize;
    let bullet_1b4 = WmKillerBulletUnk1b4::at(projectile);
        platform::write_u32(
            crate::platform::rel(0x8083_2728),
            (bullet_1b4.unk_200()
                - bullet_1b4.unk_b4())
                .to_bits(),
        );
        platform::write_u32(
            crate::platform::rel(0x8083_2724),
            (bullet_1b4.unk_1fc()
                - bullet_1b4.unk_b0())
                .to_bits(),
        );
        platform::write_u32(
            crate::platform::rel(0x8083_2720),
            (bullet_1b4.unk_1f8()
                - bullet_1b4.unk_ac())
                .to_bits(),
        );
        abi_call5!(0x8010_16B0, platform::read_u32(0x8042_A1AC), 0x28, 0, 0, 0x80);
    } else {
        abi_call2!(DA_WM_PLAYER_ATTACK_MAP_ENEMY, platform::read_u32(0x8042_A1A0), 1);
        set_unk_1b0_and_call_80769f00_80768ff0(actor);
    }
}

/// Tests the launcher's position against a six-float zone record.
///
/// # Original
/// - Ghidra: `FUN_807698a0` at `0x807698A0` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807698a0_FUN_807698a0.c`
///
/// # Arguments
/// * `actor` - the launcher; position `+0xAC..+0xB4`, zone centre `+0xB8` /
///   `+0xC0`.
/// * `record` - address of six floats; entries `0`/`2` are one corner, entries
///   `3`/`5` the opposite corner on the same two axes.
///
/// # Returns
/// `1` when the actor lies inside the scaled rectangle, otherwise `0`. The
/// direction codes `2..5` computed inside are not part of the result.
///
/// # Side effects
/// None.
///
/// # Safety
/// `record` must point to six readable floats.
///
/// # Confidence
/// medium - the comparisons and the scaled tolerance are literal; the meaning of
/// the four direction codes is inferred from the axis they test.
pub unsafe fn test_position_in_zone_807698a0(actor: usize, record: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let x = body.pos().x();
    let z = body.pos().z();
    let mut direction = 6i32;

    if x == body.prev_pos().x() {
        let target_z = body.prev_pos().z();
        if z != target_z {
            direction = if z <= target_z { 3 } else { 2 };
        }
    } else if x <= body.prev_pos().x() {
        direction = 4;
    } else {
        direction = 5;
    }

    if direction == 6 {
        return 0;
    }

    let scale = platform::read_f32(crate::platform::rel(0x807C_F03C));
    let corner_x = platform::read_f32(record);
    let corner_z = Rec807698a0Record::at(record).unk_8();
    let center_x = (corner_x + Rec807698a0Record::at(record).unk_c()) * scale;
    let center_z = (corner_z + Rec807698a0Record::at(record).unk_14()) * scale;
    let tolerance_x = platform::read_f32(crate::platform::rel(0x8081_6030)) * scale + (center_x - corner_x).abs();
    let tolerance_z = platform::read_f32(crate::platform::rel(0x8081_6034)) * scale + (center_z - corner_z).abs();

    ((x - center_x).abs() < tolerance_x && (z - center_z).abs() < tolerance_z) as u32
}

/// Drives the launcher's four-state throw-meter machine.
///
/// # Original
/// - Ghidra: `FUN_807699d0` at `0x807699D0` (668 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807699d0_FUN_807699d0.c`
///
/// # Arguments
/// * `actor` - the launcher; effect handle `+0x1FC`, state `+0x1C0`, meter
///   `+0x1C4`, step `+0x1C6`, accumulator `+0x1C8`, hit count `+0x1CC`, side
///   `+0x1D0`, display value `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Touches the `0x1FC` effect handle through `0x801037C0` (its result is
/// discarded, so the exact operation is `// inferred:`), then runs one of the
/// four states: seed the meter, grow it and count hits, shrink it after a hit,
/// or slide it back to the side that was hit. Uses the constants
/// `0x80816042..0x8081604C`.
///
/// # Safety
/// `actor` must be live; the constant block must be readable.
///
/// # Confidence
/// medium - every branch and store is literal; the meter/step roles are
/// inferred from the arithmetic and the `+0x1C4` write to `+0x104`.
pub unsafe fn drive_bullet_roll_807699d0(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    abi_call1!(0x8010_37C0, killer_bullet.unk_1fc());

    let state = killer_bullet.unk_1c0();
    if state == 0 {
        killer_bullet.set_unk_1c4(platform::read_u16(crate::platform::rel(0x8081_6042)));
        killer_bullet.set_unk_1c0((1) as i32);
        killer_bullet.set_unk_1c8((0) as i32);
        killer_bullet.set_unk_1cc((0) as i32);
    } else if state == 1 {
        let mut value = killer_bullet.unk_1c4() as i16 as i32
            + platform::read_u16(crate::platform::rel(0x8081_6044)) as i16 as i32;
        let limit = platform::read_u16(crate::platform::rel(0x8081_6048)) as i16 as i32;
        if limit < value {
            value = limit;
        }
        killer_bullet.set_unk_1c4(value as u16);

        if add_bullet_roll_step_80769c70(actor, value as i16 as i32) {
            killer_bullet.set_unk_1cc(killer_bullet.unk_1cc() + 1);
        }
        if (platform::read_u16(crate::platform::rel(0x8081_604C)) as i16 as i32) < killer_bullet.unk_1cc()
            && (platform::read_u16(crate::platform::rel(0x8081_604A)) as i16)
                < (body.angle().z())
        {
            killer_bullet.set_unk_1c0((2) as i32);
            killer_bullet.set_unk_1c6(platform::read_u16(crate::platform::rel(0x8081_6044)));
        }
    } else if state == 2 {
        let step = (killer_bullet.unk_1c6() as i16 as i32) << 1;
        let current = killer_bullet.unk_1c4() as i16 as i32;
        if step < current {
            killer_bullet.set_unk_1c4((current - step) as u16);
        } else {
            killer_bullet.set_unk_1c4(0);
        }
        let value = killer_bullet.unk_1c4() as i16;
        add_bullet_roll_step_80769c70(actor, value as i32);
        if value == 0 {
            killer_bullet.set_unk_1d0((1) as i32);
            killer_bullet.set_unk_1c0((4) as i32);
        }
    } else if state == 3 {
        let step = (killer_bullet.unk_1c6() as i16 as i32) << 1;
        let current = killer_bullet.unk_1c4() as i16 as i32;
        if current < step {
            killer_bullet.set_unk_1c4((current + step) as u16);
        } else {
            killer_bullet.set_unk_1c4(0);
        }
        let value = killer_bullet.unk_1c4() as i16;
        add_bullet_roll_step_80769c70(actor, value as i32);
        if value == 0 {
            killer_bullet.set_unk_1d0((0) as i32);
            killer_bullet.set_unk_1c0((4) as i32);
        }
    } else if state == 4 {
        if killer_bullet.unk_1d0() == 1 {
            let mut value = killer_bullet.unk_1c4() as i16 as i32
                - platform::read_u16(crate::platform::rel(0x8081_6046)) as i16 as i32;
            killer_bullet.set_unk_1c4(value as u16);
            let limit = -(platform::read_u16(crate::platform::rel(0x8081_6048)) as i16 as i32);
            if value < limit {
                value = limit;
            }
            killer_bullet.set_unk_1c4(value as u16);
            add_bullet_roll_step_80769c70(actor, value);
            if (body.angle().z() as i32)
                < -(platform::read_u16(crate::platform::rel(0x8081_604A)) as i16 as i32)
            {
                killer_bullet.set_unk_1c0((3) as i32);
                killer_bullet.set_unk_1c6(platform::read_u16(crate::platform::rel(0x8081_6046)));
            }
        } else {
            let mut value = killer_bullet.unk_1c4() as i16 as i32
                + platform::read_u16(crate::platform::rel(0x8081_6046)) as i16 as i32;
            killer_bullet.set_unk_1c4(value as u16);
            let limit = platform::read_u16(crate::platform::rel(0x8081_6048)) as i16 as i32;
            if limit < value {
                value = limit;
            }
            killer_bullet.set_unk_1c4(value as u16);
            add_bullet_roll_step_80769c70(actor, value);
            if (platform::read_u16(crate::platform::rel(0x8081_604A)) as i16 as i32)
                < (body.angle().z() as i32)
            {
                killer_bullet.set_unk_1c0((2) as i32);
                killer_bullet.set_unk_1c6(platform::read_u16(crate::platform::rel(0x8081_6046)));
            }
        }
    }
}

/// Adds a signed step to the 16-bit meter accumulator with a single wrap.
///
/// # Original
/// - Ghidra: `FUN_80769c70` at `0x80769C70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769c70_FUN_80769c70.c`
///
/// # Arguments
/// * `actor` - the launcher; word accumulator `+0x1C8`, displayed halfword
///   `+0x104`.
/// * `step` - signed increment.
///
/// # Returns
/// `true` when the pre-wrap total exceeded `0xFFFF`.
///
/// # Side effects
/// Writes `+0x1C8` (subtracting `0xFFFF` once on wrap) and the low halfword of
/// the result to `+0x104`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the add, the single wrap and the halfword store are literal.
pub unsafe fn add_bullet_roll_step_80769c70(actor: usize, step: i32) -> bool {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let total = killer_bullet.unk_1c8().wrapping_add(step);
    killer_bullet.set_unk_1c8(total);
    if total > 0xFFFF {
        killer_bullet.set_unk_1c8(total - 0xFFFF);
    }
    body.angle().set_z((killer_bullet.unk_1c8()) as i16);
    total > 0xFFFF
}

/// Handles the launcher's throw and pause buttons.
///
/// # Original
/// - Ghidra: `FUN_80769cb0` at `0x80769CB0` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769cb0_FUN_80769cb0.c`
///
/// # Arguments
/// * `actor` - the launcher.
/// * `button` - button id; `-1` is no input, `0x56` is the throw/pause button,
///   `0x59` is the second throw button, `0x9A` a face button.
/// * `pressed` - non-zero for the press edge.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Gated by vtable slot `+0x64`. On `0x56` it stops the `+0x1FC` effect and
/// advances the vtable `+0x68` transition; on `0x59` it calls
/// [`start_jump_and_end_effect_80769f00`] for variant `1` or the transition otherwise; on `0x9A` it
/// rewrites `+0x205`; every other button sets `+0x139`.
///
/// # Safety
/// `actor` must hold a live vtable at `+0x60`.
///
/// # Confidence
/// medium - all guards and calls are literal; the button ids and the meaning of
/// the `+0x205` bit expression are inferred.
pub unsafe fn handle_bullet_cut_80769cb0(actor: usize, button: i32, pressed: i32) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if button == -1 {
        return;
    }
    let vtable = platform::read_u32(actor + DaWmKillerBullet::OFFSET_VPTR) as usize;
    if abi_call1!(platform::read_u32(vtable + 0x64) as usize, actor) != 0 {
        return;
    }

    if pressed != 0 {
        if button == 0x56 {
            if killer_bullet.unk_1d4() != 0 {
                call_f32_u32x3(
                    0x8010_38F0,
                    platform::read_f32(crate::platform::rel(0x807C_EFF4)),
                    killer_bullet.unk_1fc(),
                    1,
                    0xFFFF_FFFF,
                );
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    100,
                    body.pos().addr,
                    1
                );
            }
        } else if button == 0x59 {
            if fbase.params() >> 16 == 1 {
                crate::platform::in_frame(crate::platform::rel(0x8076_9F00u32), || start_jump_and_end_effect_80769f00(actor));
            } else {
                abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
            }
        } else if button == 0x9A {
            let value = abi_call1!(0x8010_1630, platform::read_u32(0x8042_A1AC)) as i32;
            let byte = (((value as u32).wrapping_neg() >> 24) as u8
                | ((value as u32) >> 24) as u8)
                >> 7;
            killer_bullet.set_unk_205(byte);
        }
    }

    if button == 0x56 {
        if killer_bullet.unk_1d4() == 0 {
            abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
        } else {
            let stopped = abi_call1!(0x8010_37C0, killer_bullet.unk_1fc());
            if stopped != 0 {
                call_f32_u32x3(
                    0x8010_38F0,
                    platform::read_f32(crate::platform::rel(0x807C_EFF4)),
                    killer_bullet.unk_1fc(),
                    0,
                    0xFFFF_FFFF,
                );
                abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
            }
        }
    } else if button == 0x59 {
        if fbase.params() >> 16 == 1 && crate::platform::in_frame(crate::platform::rel(0x8076_9FF0u32), || finish_jump_with_burst_80769ff0(actor)) != 0 {
            body.set_draw_enabled(false);
            abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Returns whether the projectile is inside the throw distance threshold.
///
/// # Original
/// - Ghidra: `FUN_80769e90` at `0x80769E90` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769e90_FUN_80769e90.c`
///
/// # Arguments
/// * `actor` - the launcher; live projectile at `+0x1B4`, position `+0xAC`.
///
/// # Returns
/// `0` when the projectile pointer is null, otherwise the result of the
/// `0x802BE470` distance compare against `0x807CEFCC`.
///
/// # Side effects
/// Calls `0x801C1650` with the two position pointers.
///
/// # Safety
/// Both position blocks must be readable. `0x802BE470` takes the squared
/// distance `0x801C1650` leaves in `f1`.
///
/// # Confidence
/// high - the null guard, the `f1` hand-off and the compare are literal.
pub unsafe fn check_bullet_near_cannon_80769e90(actor: usize) -> u32 {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let projectile = killer_bullet.unk_1b4() as usize;
    if projectile == 0 {
        return 0;
    }
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call_u32x2_f32(0x801C_1650, body.pos().addr, (projectile + 0xAC) as u32);
    let length = call_f32_f32(MATH_F32_SQRT, squared);
    (length < platform::read_f32(crate::platform::rel(0x807C_EFCC))) as u32
}

/// Spawns the pickup effect and resets the launcher's effect handle.
///
/// # Original
/// - Ghidra: `FUN_80769f00` at `0x80769F00` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769f00_FUN_80769f00.c`
///
/// # Arguments
/// * `actor` - the launcher; position `+0xAC..+0xB4`, scale `+0xDC`, effect
///   handle `+0x1E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns `0x800F69F0` at the offset point, saves and restores the three angle
/// halfwords `+0x106..+0x10A` around `0x800F6410`, and stops the `+0x1E4`
/// effect through `0x801034E0` when it is live.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call and the save/restore are literal; the `0x800F69F0` role is
/// inferred from its eight arguments and the following transform copy.
pub unsafe fn start_jump_and_end_effect_80769f00(actor: usize) {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = (body.pos().x() + platform::read_f32(crate::platform::rel(0x8081_6058)))
        .to_bits();
    point[1] = (body.pos().y() + platform::read_f32(crate::platform::rel(0x8081_605C)))
        .to_bits();
    point[2] = body.pos().z().to_bits();

    let scale = body.scale().x();
    call_f32x3_u32x5(
        0x800F_69F0,
        platform::read_f32(crate::platform::rel(0x8081_6064)),
        scale * platform::read_f32(crate::platform::rel(0x8081_606C)),
        scale * platform::read_f32(crate::platform::rel(0x8081_6070)),
        actor as u32,
        point.as_ptr() as u32,
        0,
        // observed 0x80769F54: `lha r6,0x40(r8)` with r8 = 0x80816028 -> the
        // signed halfword at 0x80816068 (`0x002D` = 45).
        (platform::read_u16(crate::platform::rel(0x8081_6068)) as i16 as i32) as u32,
        0x8037_7DE0,
    );

    let x = body.move_angle().x() as u16;
    let y = body.move_angle().y() as u16;
    let z = body.move_angle().z() as u16;
    abi_call2!(0x800F_6410, actor, crate::platform::rel(0x8083_2720u32));
    body.move_angle().set_x((x) as i16);
    body.move_angle().set_y((y) as i16);
    body.move_angle().set_z((z) as i16);

    if killer_bullet.unk_1e4() >= 0 {
        abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), (killer_bullet.unk_1e4() as u32));
        killer_bullet.set_unk_1e4(-1);
    }
}

/// Stops the charge effect and clears the armed flags.
///
/// # Original
/// - Ghidra: `FUN_80769ff0` at `0x80769FF0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80769ff0_FUN_80769ff0.c`
///
/// # Arguments
/// * `actor` - the launcher; armed flag `+0x1D4`, timer halfwords `+0x100` and
///   `+0x106`.
///
/// # Returns
/// `1` when the `0x800F6AB0` release test succeeded, otherwise `0`.
///
/// # Side effects
/// Calls `0x800F64E0`, clears `+0x1D4`/`+0x100`/`+0x106`, then emits effect
/// `0xE` and sound `0x56` when the release test passes.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stores and the two emission calls are literal; the return value
/// is recovered from the caller, because the C prints a `void` body.
pub unsafe fn finish_jump_with_burst_80769ff0(actor: usize) -> u32 {
    let killer_bullet = DaWmKillerBullet::at(actor);
    let body = DBaseActor::at(actor);
    abi_call3!(
        D_WM_DEMO_ACTOR_ROT_DIRECTION_X,
        actor,
        // observed 0x8076A010: `lha r4,0x4c(r4)` -> the signed halfword at
        // 0x80816074 (`0x0BB8` = 3000, an angle delta).
        (platform::read_u16(crate::platform::rel(0x8081_6074)) as i16 as i32) as u32,
        1
    );
    let released = abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor);
    if released != 0 {
        killer_bullet.set_unk_1d4(0);
        body.angle().set_x(0);
        body.move_angle().set_x(0);
        abi_call5!(
            D_WM_EFFECT_MANAGER_PLAY_EFFECT,
            platform::read_u32(0x8042_A26C),
            0xE,
            body.pos().addr,
            0,
            0
        );
        abi_call4!(
            D_WM_SE_MANAGER_PLAY_SOUND,
            platform::read_u32(0x8042_A27C),
            0x56,
            body.pos().addr,
            1
        );
    }
    u32::from(released != 0)
}
