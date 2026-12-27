//! `daYoshiEgg_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DaYoshiEgg};
use crate::game::bases::*;


/// Selects one egg animation clip by index.
///
/// # Original
/// - Ghidra: `FUN_807a3ec0` at `0x807A3EC0` (152 bytes)
/// - Symbol: `daYoshiEgg_c::playAnimation(int)`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3ec0_FUN_807a3ec0.c`
///
/// # Arguments
/// * `actor` - egg actor; resource `+0x540`, model `+0x544`, clip `+0x584`.
/// * `index` - selects the pane name from `0x8081C6D4` and the blend word
///   from `0x807D0440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the clip, sets its time to `0x807D0420`, and stores `index` in
/// `+0x5EC`.
///
/// # Safety
/// `actor` must be live and `index` must address the exported tables.
///
/// # Confidence
/// high - both tables and the two constants are literal.
pub unsafe fn da_yoshi_egg_play_animation(actor: usize, index: u32) {
    let name = platform::read_u32(crate::platform::rel(0x8081_C6D4) + index as usize * 4);
    let binding = abi_call2!(0x8023_A0B0, actor + 0x540, name);
    let mut clip = crate::platform::GuestLocal::new( [binding]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        clip.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x807D_0440) + index as usize * 4)
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807D_0420)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807D_0420)),
        (actor + 0x584) as u32,
    );
    DaYoshiEgg::at(actor).set_unk_5ec(index);
}

/// Returns the egg actor's drop height for its current colour.
///
/// # Original
/// - Ghidra: `FUN_807a3f60` at `0x807A3F60` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3f60_FUN_807a3f60.c`
///
/// # Arguments
/// * `actor` - egg actor; colour byte `+0x38F`.
///
/// # Returns
/// `0x807D044C` for colour 1, otherwise `0x807D0450`. Ghidra prints `double`
/// because the prototype is missing; the constants are single precision.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both constants and the byte test are literal.
pub unsafe fn select_egg_float_by_layer_807a3f60(actor: usize) -> f32 {
    if crate::game::layouts::DActor::at(actor as usize).layer() == 1 {
        platform::read_f32(crate::platform::rel(0x807D_044C))
    } else {
        platform::read_f32(crate::platform::rel(0x807D_0450))
    }
}

/// Spawns one `Wm_ob_eggbreak_*` effect under the egg actor.
///
/// # Original
/// - Ghidra: `FUN_807a3f90` at `0x807A3F90` (104 bytes)
/// - Symbol: `daYoshiEgg_c::spawnEggBreakEffect()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3f90_FUN_807a3f90.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, colour index `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position with the Y offset `0x807D041C` and calls `0x8016C890`
/// with the colour's `Wm_ob_eggbreak_*` name from `0x8081C730`.
///
/// # Safety
/// `actor` must be live and the effect manager ready.
///
/// # Confidence
/// high - the pointer table, the offset and the call shape are literal.
pub unsafe fn da_yoshi_egg_spawn_egg_break_effect(actor: usize) {
    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y() + platform::read_f32(crate::platform::rel(0x807D_041C)),
        DBaseActor::at(actor).pos().z(),
    ]);
    let name = platform::read_u32(
        crate::platform::rel(0x8081_C730) + (DaYoshiEgg::at(actor).unk_5f8()) as i32 as usize * 4,
    );
    abi_call5!(
        0x8016_C890,
        name,
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Spawns the egg-break burst and releases the actor's contact state.
///
/// # Original
/// - Ghidra: `FUN_807a4000` at `0x807A4000` (108 bytes)
/// - Symbol: `daYoshiEgg_c::hatchYoshi()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4000_FUN_807a4000.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, colour index `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_yoshi_egg_spawn_egg_break_effect`], then `0x8005E9A0` with the effect id from
/// `0x807D0458`, then `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the restored `this` argument and both callees are explicit.
pub unsafe fn da_yoshi_egg_hatch_yoshi(actor: usize) {
    da_yoshi_egg_spawn_egg_break_effect(actor);
    // observed 0x807A402C `addi r3,r1,8`: the original's `r1+8` slot.
    let position = crate::platform::GuestLocal::at_frame(8, [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    abi_call3!(
        0x8005_E9A0,
        position.as_ptr() as u32,
        platform::read_u32(
            crate::platform::rel(0x807D_0458) + (DaYoshiEgg::at(actor).unk_5f8()) as i32 as usize * 4
        ),
        0
    );
    abi_call1!(0x8016_2510, actor);
}

/// Chooses the egg actor's damage reaction from the attacking character.
///
/// # Original
/// - Ghidra: `FUN_807a4070` at `0x807A4070` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4070_FUN_807a4070.c`
///
/// # Arguments
/// * `actor` - egg actor; reaction `+0x600`, extra flag `+0x604`, attack
///   state `+0x608`.
/// * `attacker` - actor that touched the egg.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x600` (reaction id) and sometimes `+0x604`. For a fresh hit it
/// maps the attacker's power-up mode (`+0x1090`) through `0x807D0468`; for a
/// repeated hit it uses the stage at `0x807D047C`.
///
/// # Safety
/// `attacker` must be a live actor or null; `0x8005F900` resolves it.
///
/// # Confidence
/// high - both tables, the mode mapping and the flags are literal.
pub unsafe fn choose_egg_spawn_param_by_powerup_807a4070(actor: usize, attacker: u32) {
    if attacker == 0xF {
        DaYoshiEgg::at(actor).set_unk_600(8);
        return;
    }
    let state = DaYoshiEgg::at(actor).unk_608();
    if state == 0 {
        let other = abi_call1!(0x8005_F900, attacker);
        if other == 0 {
            DaYoshiEgg::at(actor).set_unk_600(8);
            return;
        }
        // The low byte of the word (`0x807A40B4 lwz`, `0x807A40BC extsb`).
        let character = crate::game::layouts::DaPlBase::at(other as usize).powerup() as u8 as i8 as i32;
        let index = match character {
            1 => 1,
            2 => 2,
            6 => 3,
            value if ((value - 4) as u32 & 0xFF) < 2 => 4,
            _ => 0,
        };
        DaYoshiEgg::at(actor).set_unk_600(platform::read_u32(crate::platform::rel(0x807D_0468) + index as usize * 4));
        return;
    }

    let slot = if state < 4 {
        DaYoshiEgg::at(actor).set_unk_604(1);
        0
    } else if state < 6 {
        0
    } else if state < 9 {
        1
    } else {
        2
    };
    DaYoshiEgg::at(actor).set_unk_600(platform::read_u32(crate::platform::rel(0x807D_047C) + (slot as usize & 0xFF) * 4));
}

/// Spawns the egg actor's bounce effect at its current position.
///
/// # Original
/// - Ghidra: `FUN_807a4190` at `0x807A4190` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4190_FUN_807a4190.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, reaction `+0x600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064610` with category `0x3C` and the reaction word ORed with
/// `0x04000000`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the category, mask and call shape are literal.
pub unsafe fn spawn_egg_actor_0x3c_807a4190(actor: usize) {
    // observed 0x807A41A4 `addi r5,r1,8`: the original's `r1+8` slot;
    // 0x8006CA70 keeps its address in 0x80429D98.
    let position = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    abi_call5!(
        0x8006_4610,
        0x3C,
        DaYoshiEgg::at(actor).unk_600() | 0x0400_0000,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Runs the egg actor's bounce reaction and releases contact.
///
/// # Original
/// - Ghidra: `FUN_807a41f0` at `0x807A41F0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a41f0_FUN_807a41f0.c`
///
/// # Arguments
/// * `actor` - egg actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_yoshi_egg_spawn_egg_break_effect`], [`spawn_egg_actor_0x3c_807a4190`] and `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three calls are literal and the dropped `this` is restored.
pub unsafe fn break_egg_spawn_actor_and_delete_807a41f0(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x807A_3F90u32), || da_yoshi_egg_spawn_egg_break_effect(actor));
    crate::platform::in_frame(crate::platform::rel(0x807A_4190u32), || spawn_egg_actor_0x3c_807a4190(actor));
    abi_call1!(0x8016_2510, actor);
}

/// Runs the egg actor's heavy-hit reaction and releases contact.
///
/// # Original
/// - Ghidra: `FUN_807a4230` at `0x807A4230` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4230_FUN_807a4230.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, colour byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_yoshi_egg_spawn_egg_break_effect`], then `0x80066740` with the shared actor manager
/// `0x80429D40`, the position, kind `5` and the colour byte, then
/// `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the manager address, kind and colour byte are literal.
pub unsafe fn break_egg_call_80066740_and_delete_807a4230(actor: usize) {
    da_yoshi_egg_spawn_egg_break_effect(actor);
    abi_call4!(
        0x8006_6740,
        platform::read_u32(0x8042_9D40),
        actor + 0xAC,
        5,
        crate::game::layouts::DActor::at(actor as usize).layer()
    );
    abi_call1!(0x8016_2510, actor);
}

/// Runs the egg actor's first break phase.
///
/// # Original
/// - Ghidra: `FUN_807a42b0` at `0x807A42B0` (128 bytes)
/// - Symbol: `daYoshiEgg_c::executeState_UpMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a42b0_FUN_807a42b0.c`
///
/// # Arguments
/// * `actor` - egg actor; model `+0x544`, clip `+0x584`, Y `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs model virtual `+0x1C`. When the clip reports finished, snaps Y to
/// [`select_egg_float_by_layer_807a3f60`], selects animation 2 and dispatches `0x80833220` on the
/// class vtable at `+0x60`.
///
/// # Safety
/// `actor` must be live and the model/clip initialised.
///
/// # Confidence
/// high - the clip query, the snap and the dispatch target are literal.
pub unsafe fn da_yoshi_egg_execute_state_up_move(actor: usize) {
    vmethod0(actor + 0x544, 0x1C);
    if abi_call1!(0x8016_9020, actor + 0x584) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(select_egg_float_by_layer_807a3f60(actor));
        da_yoshi_egg_play_animation(actor, 2);
        let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8083_3220u32));
    }
}

/// Runs the egg actor's timed break phase.
///
/// # Original
/// - Ghidra: `FUN_807a4360` at `0x807A4360` (240 bytes)
/// - Symbol: `daYoshiEgg_c::executeState_DownMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4360_FUN_807a4360.c`
///
/// # Arguments
/// * `actor` - egg actor; model `+0x544`, clip `+0x584`, timer `+0x60C`,
///   rotation `+0xE8`/`+0xEC`, Y `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks the timer and runs the shared collision update. At zero it snaps Y
/// and, on input bits 1/2 of `0x80096E60`, sets the rotation constants and
/// either dispatches state `0x80833220` or the `0x807D0488` spin word.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the timer, both input masks and every constant are literal.
pub unsafe fn da_yoshi_egg_execute_state_down_move(actor: usize) {
    vmethod0(actor + 0x544, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let mut timer = DaYoshiEgg::at(actor).unk_60c();
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        DaYoshiEgg::at(actor).set_unk_60c(timer);
    }
    if timer == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(select_egg_float_by_layer_807a3f60(actor));
        let inputs = abi_call1!(0x8009_6E60, actor);
        if inputs & 1 != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
            da_yoshi_egg_play_animation(actor, 2);
            let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
            abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8083_3220u32));
        }
        if inputs & 2 != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0488))));
        }
    }
}

/// Runs the egg actor's sinusoidal break phase.
///
/// # Original
/// - Ghidra: `FUN_807a4550` at `0x807A4550` (188 bytes)
/// - Symbol: `daYoshiEgg_c::initializeState_MultiJumpDown()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4550_FUN_807a4550.c`
///
/// # Arguments
/// * `actor` - egg actor; variant `+0x5F4`, facing byte `+0x348`, rotation
///   `+0xE8`/`+0xEC`, countdown `+0x60C`, flag `+0x60E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes either a sinusoidal X speed or the table value at `0x807D04B0`,
/// stores the `0x807D04B8`/`0x807D0418` constants, arms a 13-frame countdown
/// and selects animation 1.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the branch, the table index and every constant are literal; only
/// `0x800B2F10`'s single-precision trigonometric role is inferred from the
/// surrounding arithmetic.
pub unsafe fn da_yoshi_egg_initialize_state_multi_jump_down(actor: usize) {
    if DaYoshiEgg::at(actor).unk_5f4() == 0 {
        let mut x = platform::read_f32(crate::platform::rel(0x807D_0498))
            + call_f64_f32(0x800B_2F10, platform::read_f32(crate::platform::rel(0x807D_049C)) as f64);
        if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            x = -x;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_04B8))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(
                crate::platform::rel(0x807D_04B0) + crate::game::layouts::DActor::at(actor as usize).facing() as usize * 4
            )));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_04B8))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
    }
    DaYoshiEgg::at(actor).set_unk_60e(1);
    DaYoshiEgg::at(actor).set_unk_60c(0xD);
    da_yoshi_egg_play_animation(actor, 1);
}

/// Runs the egg actor's button-mash break phase.
///
/// # Original
/// - Ghidra: `FUN_807a4680` at `0x807A4680` (184 bytes)
/// - Symbol: `daYoshiEgg_c::executeState_ItemMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4680_FUN_807a4680.c`
///
/// # Arguments
/// * `actor` - egg actor; model `+0x544`, rotation `+0xE8`/`+0xEC`, latch
///   byte `+0x60F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared collision update. On input bit 1 it either sets the
/// `0x807D04C8` spin word once or clears the rotation and dispatches
/// `0x80833220` on the next press.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch and all three constants are literal.
pub unsafe fn da_yoshi_egg_execute_state_item_move(actor: usize) {
    vmethod0(actor + 0x544, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    let inputs = abi_call1!(0x8009_6E60, actor);
    if inputs & 1 != 0 {
        if DaYoshiEgg::at(actor).unk_60f() == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_04C8))));
            DaYoshiEgg::at(actor).set_unk_60f(1);
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
            da_yoshi_egg_play_animation(actor, 2);
            let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
            abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8083_3220u32));
        }
    }
}

/// Queues the egg actor's break sound `0x25E`.
///
/// # Original
/// - Ghidra: `FUN_807a4740` at `0x807A4740` (80 bytes)
/// - Symbol: `daYoshiEgg_c::initializeState_ItemCreate()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4740_FUN_807a4740.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position through `0x8006A4B0` and queues sound `0x25E` through
/// `0x80198C30`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// high - the sound id and both calls are literal.
pub unsafe fn da_yoshi_egg_initialize_state_item_create(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x25E,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Runs the egg actor's final break phase and its three damage branches.
///
/// # Original
/// - Ghidra: `FUN_807a47a0` at `0x807A47A0` (216 bytes)
/// - Symbol: `daYoshiEgg_c::executeState_ItemCreate()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a47a0_FUN_807a47a0.c`
///
/// # Arguments
/// * `actor` - egg actor; model `+0x544`, clip `+0x584`, dispatch words
///   `+0x5FC`/`+0x604`, rotation `+0xE8`/`+0xEC`, latch `+0x60F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared collision update, applies the `0x807D04C8` spin word once
/// per press, and when the clip finishes calls [`da_yoshi_egg_hatch_yoshi`],
/// [`break_egg_spawn_actor_and_delete_807a41f0`] or [`break_egg_call_80066740_and_delete_807a4230`] according to `+0x5FC`/`+0x604`.
///
/// # Safety
/// `actor` must be live and the model/clip initialised.
///
/// # Confidence
/// high - all three branches and every constant are literal.
pub unsafe fn da_yoshi_egg_execute_state_item_create(actor: usize) {
    vmethod0(actor + 0x544, 0x1C);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    let inputs = abi_call1!(0x8009_6E60, actor);
    if inputs & 1 != 0 {
        if DaYoshiEgg::at(actor).unk_60f() == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_04C8))));
            DaYoshiEgg::at(actor).set_unk_60f(1);
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
        }
    }
    if abi_call1!(0x8016_9020, actor + 0x584) != 0 {
        if DaYoshiEgg::at(actor).unk_5fc() == 0 {
            da_yoshi_egg_hatch_yoshi(actor);
        } else if DaYoshiEgg::at(actor).unk_604() == 0 {
            break_egg_spawn_actor_and_delete_807a41f0(actor);
        } else {
            break_egg_call_80066740_and_delete_807a4230(actor);
        }
    }
}

/// Loads the `I_yoshi_egg` BRRES, its `wait` clip and the burst animation.
///
/// # Original
/// - Ghidra: `FUN_807a3d00` at `0x807A3D00` (444 bytes)
/// - Symbol: `daYoshiEgg_c::loadModel()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3d00_FUN_807a3d00.c`
///
/// # Arguments
/// * `actor` - egg actor; resource `+0x540`, model `+0x544`, clip `+0x584`,
///   animation `+0x5C0`, animation handle `+0x5BC`, layout `+0x524`, selector
///   word `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs the `+0x524` resource accessor, loads `g3d/I_yoshi_egg.brres`,
/// builds the model adapters and the `wait` animation, starts the clip at
/// `1.0`, then binds animation `0x807D0430[+0x5F8]` and sets its two blend
/// values to that entry and `0x807D0418` (`0.0`). Ghidra's paired-single
/// "dequantise" prologue is compiler noise: the body contains no `psq_l`.
///
/// # Safety
/// `actor` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - both strings, every offset and the `0x807D0418`/`0x807D0420`/
/// `0x807D0430` constants are literal.
pub unsafe fn da_yoshi_egg_load_model(actor: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is the
    // main.dol arena handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_C6ACu32), // observed: "I_yoshi_egg"
        crate::platform::rel(0x8081_C694u32), // observed: "g3d/I_yoshi_egg.brres"
    );
    DaYoshiEgg::at(actor).set_unk_540(holder);

    let model = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x8081_C6ACu32));
    // observed: the C's r1+0x08..r1+0x24 locals are adjacent words that the
    // callees see through overlapping pointers.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 7]); // 0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20
    scratch[4] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        scratch.elem_ptr(4) as u32,
        actor + 0x524,
        0x23,
        1,
        0,
    );
    abi_call1!(0x8006_4C10, actor + 0x544);

    let wait = abi_call2!(0x8023_A0B0, actor + 0x540, crate::platform::rel(0x8081_C6B8u32)); // "wait"
    scratch[2] = wait;
    scratch[3] = model;
    abi_call5!(
        0x8016_50D0,
        actor + 0x584,
        scratch.elem_ptr(3) as u32,
        scratch.elem_ptr(2) as u32,
        actor + 0x524,
        0,
    );
    scratch[6] = wait;
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        scratch.elem_ptr(6) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807D_0420)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    let animation = abi_call2!(0x8023_A200, actor + 0x540, crate::platform::rel(0x8081_C6ACu32));
    DaYoshiEgg::at(actor).set_unk_5bc(animation);
    scratch[0] = animation;
    scratch[1] = model;
    abi_call6!(
        0x8016_6830,
        actor + 0x5C0,
        scratch.elem_ptr(1) as u32,
        scratch.elem_ptr(0) as u32,
        actor + 0x524,
        0,
        1,
    );
    abi_call1!(0x8006_90E0, actor + 0x524);

    let blend = platform::read_f32(
        crate::platform::rel(0x807D_0430) + DaYoshiEgg::at(actor).unk_5f8() as usize * 4,
    );
    scratch[5] = DaYoshiEgg::at(actor).unk_5bc();
    abi_call5!(
        0x8016_6BD0,
        actor + 0x5C0,
        actor + 0x544,
        scratch.elem_ptr(5) as u32,
        0,
        1,
    );
    let method = ptr_at(ptr_at(actor + 0x544) + 0x18);
    abi_call2!(method, actor + 0x544, actor + 0x5C0);
    call_f32_u32x2(0x8016_6EF0, blend, (actor + 0x5C0) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807D_0418)),
        (actor + 0x5C0) as u32,
        0,
    );
}

/// Runs the egg actor's sine break phase.
///
/// # Original
/// - Ghidra: `FUN_807a4450` at `0x807A4450` (216 bytes)
/// - Symbol: `daYoshiEgg_c::initializeState_MultiJumpUp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4450_FUN_807a4450.c`
/// - Raw words: `lwz r0,0x5F4(r3)`; `lfs f1,0xDC(0x807D)` + `bl 0x800B2F10`,
///   `lfs f0,0xD8` + `fadds f31,f0,f1`, `lbz 0x348` + `fneg`;
///   `lfs f1,0xE4` + `bl 0x800B2F10`, `lfs f2,0xE0` + `fadds`;
///   the `lfsx`/`lfs` else arm at `0xD0`/`0xE8`, and the `0x58` (`0.0`) store;
///   `stb 1,0x60E` + `sth 0xD,0x60C` + `bl 0x807A3EC0`.
///
/// # Arguments
/// * `actor` - egg actor; variant `+0x5F4`, facing byte `+0x348`, rotation
///   `+0xE8`/`+0xEC`/`+0xF0`, flag `+0x60E`, countdown `+0x60C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes either the sinusoidal X speed or the `0x807D0490` table value, stores
/// the `0x807D04A8`/`0x807D0418` constants, arms a 13-frame countdown and
/// selects animation `1`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the branch and every constant are literal, and the raw `lfs`/
/// `fadds` pairs are single precision (hence `call_f32_f32` rather than the
/// `f64` spelling used by the twin [`da_yoshi_egg_initialize_state_multi_jump_down`]); only `0x800B2F10`'s
/// trigonometric role is `// inferred:` from the surrounding arithmetic.
pub unsafe fn da_yoshi_egg_initialize_state_multi_jump_up(actor: usize) {
    if DaYoshiEgg::at(actor).unk_5f4() == 0 {
        let mut x = platform::read_f32(crate::platform::rel(0x807D_0498))
            + call_f32_f32(0x800B_2F10, platform::read_f32(crate::platform::rel(0x807D_049C)));
        if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            x = -x;
        }
        // 0x807A44B8: all three speeds are stored after the second draw.
        let random_y = call_f32_f32(0x800B_2F10, platform::read_f32(crate::platform::rel(0x807D_04A4)));
        let y = platform::read_f32(crate::platform::rel(0x807D_04A0)) + random_y;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(y);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0490) + crate::game::layouts::DActor::at(actor as usize).facing() as usize * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_04A8))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0418))));
    }
    DaYoshiEgg::at(actor).set_unk_60e(1);
    DaYoshiEgg::at(actor).set_unk_60c(0xD);
    da_yoshi_egg_play_animation(actor, 1);
}

/// Constructs the egg actor and its model/effect holders.
///
/// # Original
/// - Ghidra: `FUN_807a3880` at `0x807A3880` (188 bytes)
/// - Symbol: `daYoshiEgg_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3880_FUN_807a3880.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates `0x610` bytes, runs the base constructor `0x80094E80`, installs
/// vtable `0x8081C740`, initialises the `+0x524` model accessor, the
/// `+0x544` model, the `+0x584` clip and the `+0x5CC` effect controller, and
/// writes the two interface vtables `0x803295D8`/`0x80329548`.
///
/// # Safety
/// The allocator, the base constructor and the NW4R sub-object constructors
/// must be initialised.
///
/// # Confidence
/// high - the size, the vtables and every offset are literal.
pub unsafe fn da_yoshi_egg_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x610) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, actor);
        platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x8081_C740));
        abi_call1!(0x8006_9020, actor + 0x524);
        DaYoshiEgg::at(actor).set_unk_540(0);
        abi_call1!(0x8016_9CD0, actor + 0x544);
        abi_call1!(0x8016_8D10, actor + 0x584);
        DaYoshiEgg::at(actor).set_unk_584(crate::platform::rel(0x807E_3E98));
        DaYoshiEgg::at(actor).set_unk_5bc(0);
        DaYoshiEgg::at(actor).set_unk_5c0(0x8032_95D8);
        DaYoshiEgg::at(actor).set_unk_5c4(0);
        DaYoshiEgg::at(actor).set_unk_5c8(0);
        abi_call1!(0x8016_A5E0, actor + 0x5CC);
        DaYoshiEgg::at(actor).set_unk_5c0(0x8032_9548);
        DaYoshiEgg::at(actor).set_unk_5e8(0);
    }
    actor
}

/// Copies the egg actor transform into its model.
///
/// # Original
/// - Ghidra: `FUN_807a3c00` at `0x807A3C00` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3c00_FUN_807a3c00.c`
///
/// # Arguments
/// * `actor` - egg actor; position `+0xAC`, rotation `+0x100..+0x104`,
///   matrix `+0x7C`, scale `+0xDC`, model `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80064AF0`, rebuilds `+0x7C`, composes the scale block through
/// `0x801C0C60`/`0x801C0540`, writes the three rotation angles and binds the
/// matrix to the model.
///
/// # Safety
/// `actor` must be live and the `+0x544` model initialised.
///
/// # Confidence
/// high - the rotation/position copies and all four matrix calls are explicit.
pub unsafe fn egg_sync_transform_to_model_807a3c00(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x()) as u16,
        (DBaseActor::at(actor).angle().y()) as u16,
        (DBaseActor::at(actor).angle().z()) as u16,
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + 0x7C) as u32,
    );

    let mut scale = crate::platform::GuestLocal::new( [0u32; 13]);
    call_f32x3_u32(
        0x801C_0C60,
        DBaseActor::at(actor).scale().x(),
        DBaseActor::at(actor).scale().y(),
        DBaseActor::at(actor).scale().z(),
        scale.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        actor + 0x7C,
        scale.as_mut_ptr() as u32,
        actor + 0x7C
    );

    let mut rot_y = crate::platform::GuestLocal::new( rotation[1]);
    abi_call2!(0x8016_EDD0, actor + 0x7C, (rot_y.as_mut_ptr() as *mut u16) as u32);
    let mut rot_x = crate::platform::GuestLocal::new( rotation[0]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, (rot_x.as_mut_ptr() as *mut u16) as u32);
    let mut rot_z = crate::platform::GuestLocal::new( rotation[2]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, (rot_z.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + 0x544, actor + 0x7C);
    abi_call2!(0x8016_A1A0, actor + 0x544, 0);
}

/// Registers the six `daYoshiEgg_c` state descriptors.
///
/// Each descriptor uses vtable `0x8081CB7C`, nine parameter words from a
/// 0x24-byte block, callback [`destroy_state_descriptor_807a4de0`], and a node at
/// `descriptor - 0x10`.
///
/// # Original
/// `FUN_807A4930`, `0x807A4930`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4930_FUN_807a4930.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six 0x30-byte descriptors and six registry nodes. The
/// `0x802DCD74` / `0x802DCDC0` calls in the C are compiler save/restore
/// fragments and are omitted.
///
/// # Safety
/// The REL state data and the BSS descriptors must be readable/writable; run
/// once during boot.
///
/// # Confidence
/// high - all six state strings and every descriptor field are explicit.
pub unsafe fn register_six_egg_state_descs_807a4930() {
    // observed: StateID_UpMove.
    register_state_desc(
        crate::platform::rel(0x8083_30E0),
        crate::platform::rel(0x8081_CAB0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_C9D8),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_30D0),
    );
    // observed: StateID_DownMove.
    register_state_desc(
        crate::platform::rel(0x8083_3120),
        crate::platform::rel(0x8081_CAD0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_C9FC),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3110),
    );
    // observed: StateID_MultiJumpUp.
    register_state_desc(
        crate::platform::rel(0x8083_3160),
        crate::platform::rel(0x8081_CAF0),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA20),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3150),
    );
    // observed: StateID_MultiJumpDown.
    register_state_desc(
        crate::platform::rel(0x8083_31A0),
        crate::platform::rel(0x8081_CB14),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA44),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3190),
    );
    // observed: StateID_ItemMove.
    register_state_desc(
        crate::platform::rel(0x8083_31E0),
        crate::platform::rel(0x8081_CB38),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA68),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_31D0),
    );
    // observed: StateID_ItemCreate.
    register_state_desc(
        crate::platform::rel(0x8083_3220),
        crate::platform::rel(0x8081_CB58),
        crate::platform::rel(0x8081_CB7C),
        crate::platform::rel(0x8081_CA8C),
        crate::platform::rel(0x807A_4DE0),
        crate::platform::rel(0x8083_3210),
    );
}

/// Destroys one registered `daYoshiEgg_c` state descriptor.
///
/// # Original
/// `FUN_807A4DE0`, `0x807A4DE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4de0_FUN_807a4de0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or null.
/// * `free` - positive when the caller owns the descriptor storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-destructor shape.
pub unsafe fn destroy_state_descriptor_807a4de0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807a4f00` at `0x807A4F00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f00_FUN_807a4f00.c`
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
pub unsafe fn call_interface_slot_18_807a4f00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a4f30` at `0x807A4F30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a4f30_FUN_807a4f30.c`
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
pub unsafe fn call_interface_slot_24_807a4f30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
