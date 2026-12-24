//! `daEndingMain_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, AgSceneInfo, DBase, DaEndingMain, EndingMainCursor, EndingMainScene, EndingMainSpawned};

/// Ticks the `daYoshiEgg_c` exit timer and dispatches when it reaches zero.
///
/// Decrements `+0x3FC` when non-zero. At exactly 8 it calls `0x800B5150`; at
/// zero it dispatches state `0x808332A0` through the interface at `+0x394`.
///
/// # Original
/// `FUN_807A5B20`, `0x807A5B20`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5b20_FUN_807a5b20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, calls `0x800B5150`, and may dispatch through `+0x394`.
///
/// # Safety
/// `actor` and the interface at `+0x394` must be live.
///
/// # Confidence
/// high - both timer comparisons and the dispatch descriptor are explicit.
pub unsafe fn da_ending_main_execute_state_demo_start_wait(actor: usize) {
    if crate::game::layouts::DaEndingMain::at(actor as usize).unk_3fc() != 0 {
        crate::game::layouts::DaEndingMain::at(actor as usize).set_unk_3fc(crate::game::layouts::DaEndingMain::at(actor as usize).unk_3fc() - 1);
    }
    if crate::game::layouts::DaEndingMain::at(actor as usize).unk_3fc() == 8 {
        platform::call0(0x800B_5150);
    }
    if crate::game::layouts::DaEndingMain::at(actor as usize).unk_3fc() == 0 {
        vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8083_32A0));
    }
}

/// Advances the `daYoshiEgg_c` rotation and counts completed turns.
///
/// Adds the angular step at `+0xEC` to the accumulator at `+0x3F0`. When the
/// accumulator reaches the full-turn constant at `0x807D0540`, it wraps by
/// subtracting that constant, calls the untranslated spawn-record tick
/// `0x807A58E0` with `actor`, increments the turn counter at `+0x404`, and
/// dispatches state `0x808332E0` once the target at `+0x400` is reached.
///
/// # Original
/// `FUN_807A5BC0`, `0x807A5BC0`, 140 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5bc0_FUN_807a5bc0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F0`, `+0x404`; calls `0x807A58E0`; may dispatch through
/// `+0x394`.
///
/// # Safety
/// `actor`, its interface at `+0x394` and the untranslated `0x807A58E0` must
/// be valid.
///
/// # Confidence
/// high - the arithmetic, wrap constant and counter are explicit. The C prints
/// `FUN_807a58e0()` without arguments, but that body clearly consumes `r3`, so
/// the Rust passes `actor`.
pub unsafe fn da_ending_main_execute_state_block_create(actor: usize) {
    let full_turn = platform::read_f32(crate::platform::rel(0x807D_0540));
    let mut angle = crate::game::layouts::DaEndingMain::at(actor as usize).unk_3f0()
        + crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
    crate::game::layouts::DaEndingMain::at(actor as usize).set_unk_3f0(angle);

    if full_turn <= angle {
        angle -= full_turn;
        crate::game::layouts::DaEndingMain::at(actor as usize).set_unk_3f0(angle);

        // unknown: 0x807A58E0 is the untranslated spawn-record tick; Ghidra
        // drops its `this` argument.
        abi_call1!(crate::platform::rel(0x807A_58E0), actor);

        let count = (crate::game::layouts::DaEndingMain::at(actor as usize).unk_404() as i32) + 1;
        crate::game::layouts::DaEndingMain::at(actor as usize).set_unk_404(count as u32);
        if crate::game::layouts::DaEndingMain::at(actor as usize).unk_400() <= count {
            vmethod1(actor + STATE_MGR, 0x18, crate::platform::rel(0x8083_32E0));
        }
    }
}

/// Counts down the hint screen's display timer and opens the exit dialog.
///
/// The word at `+0x3FC` is decremented while non-zero. Once it reaches zero the
/// function plays sound `(8, 3, 2, 1)`, raises the `+0x40C` exit flag and
/// forwards the interface descriptor `0x8083_3360` to the view object at
/// `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_807a5cc0` at `0x807A5CC0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a5cc0_FUN_807a5cc0.c`
///
/// # Arguments
/// * `this` - hint screen object; timer `+0x3FC`, exit flag `+0x40C`,
///   interface view `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC` and `+0x40C`, calls `0x8010_2260(8, 3, 2, 1)` and the
/// virtual slot `+0x18` of the view at `+0x394`.
///
/// # Safety
/// `this` must be a live screen and its view's vtable must hold a valid
/// function at `+0x18`.
///
/// # Confidence
/// high - the guarded decrement, the four sound arguments, the flag store and
/// the vtable slot are all literal in the raw words.
pub unsafe fn da_ending_main_execute_state_fade_start(this: usize) {
    if crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() != 0 {
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_3fc(crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() - 1);
    }
    if crate::game::layouts::DaEndingMain::at(this as usize).unk_3fc() == 0 {
        abi_call4!(0x8010_2260, 8, 3, 2, 1);
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_40c(1);
        let vtable = platform::read_u32(this + STATE_MGR) as usize;
        abi_call2!(ptr_at(vtable + 0x18), this + STATE_MGR, crate::platform::rel(0x8083_3360u32));
    }
}


/// Constructs the second, smaller `daYoshiEgg_c`-family actor.
///
/// Allocates `0x418` bytes, runs the shared base constructor `0x80066FC0`,
/// installs vtable `0x8081CE40`, and constructs the object at `+0x3D4` with
/// `0x8008F140`.
///
/// # Original
/// `FUN_807A55E0`, `0x807A55E0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a55e0_FUN_807a55e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls `0x80066FC0` and `0x8008F140`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit, but the class identity is inferred from the
/// adjacent `daYoshiEgg_c` registration strings; this constructor has no
/// string of its own.
pub unsafe fn da_ending_main_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x418) as usize;
    let ding_main = DaEndingMain::at(actor as usize);
    let fbase = DBase::at(actor as usize);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        fbase.set_unk_60(crate::platform::rel(0x8081_CE40));
        abi_call1!(0x8008_F140, ding_main.unk_3d4_addr() as usize);
    }
    actor
}

/// Spawns the object described by the `daYoshiEgg_c` spawn record.
///
/// Reads the spawn word through the pointer at `actor + 0x3E8`. When the top
/// nibble of that word is 2 it copies the incoming position, subtracts the
/// shared `Y` offset at `0x807D0550`, and calls `0x80064680` with id `0x26B`.
/// Otherwise it calls `0x80064680` with id `0x209` and, when an object is
/// returned, copies `actor + 0x404` to the new object's `+0x804`.
///
/// # Original
/// `FUN_807A5830`, `0x807A5830`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5830_FUN_807a5830.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - spawning `daYoshiEgg_c` object.
/// * `position` - three-word position vector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May create one actor and write its `+0x804` field.
///
/// # Safety
/// `actor`, the spawn record pointer at `+0x3E8`, and `position` must be
/// readable; `0x80064680` must be callable.
///
/// # Confidence
/// medium - control flow, ids and offsets are explicit; the `(float)` cast in
/// the C is a Ghidra type-recovery artifact for the float word at
/// `position + 4`, and the spawn-word category is inferred from the nibble
/// test.
pub unsafe fn ending_main_spawn_record_object_807a5830(actor: usize, position: usize) {
    let spawn_record = crate::game::layouts::DaEndingMain::at(actor as usize).unk_3e8() as usize;
    let spawn_word = platform::read_u32(spawn_record);

    if spawn_word >> 28 == 2 {
        let mut local_position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
        local_position[0] = platform::read_u32(position);
        local_position[1] = (platform::read_f32(position + 4)
            - platform::read_f32(crate::platform::rel(0x807D_0550)))
        .to_bits();
        local_position[2] = platform::read_u32(position + 8);

        abi_call6!(
            0x8006_4680,
            0x26B,
            actor,
            spawn_word,
            local_position.as_ptr() as u32,
            0,
            0
        );
    } else {
        let spawned = abi_call6!(
            0x8006_4680,
            0x209,
            actor,
            spawn_word,
            position,
            0,
            0
        ) as usize;
        let spawned_obj = EndingMainSpawned::at(spawned as usize);
        if spawned != 0 {
            spawned_obj.set_unk_804(crate::game::layouts::DaEndingMain::at(actor as usize).unk_404());
        }
    }
}

/// Advances the `daYoshiEgg_c` input/release state machine.
///
/// The word at `+0x410` selects which bit of the `0x8006A220` result is
/// tested: state 0 -> bit 0, state 1 -> bit 1, state 2 -> bit 2, state 3 ->
/// bit 3, state 4 -> bit 4. On a match it calls the corresponding
/// `0x800B51C0`, `0x800B51F0`, `0x800B5220` or `0x800B5250` helper and
/// advances the state.
///
/// # Original
/// `FUN_807A5A00`, `0x807A5A00`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5a00_FUN_807a5a00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x410` and calls one of the four `0x800B51xx` helpers.
///
/// # Safety
/// `actor` must be live and `0x8006A220` callable.
///
/// # Confidence
/// high - the state ladder, bit masks and helper addresses are explicit.
pub unsafe fn ending_main_advance_state_410_on_result_bits_807a5a00(actor: usize) {
    let ding_main = DaEndingMain::at(actor);
    let state = ding_main.unk_410();

    if state == 0 {
        if call0_ret(0x8006_A220) & 1 != 0 {
            ding_main.set_unk_410(1);
        }
    } else if state == 1 {
        if call0_ret(0x8006_A220) & 2 != 0 {
            platform::call0(0x800B_51C0);
            ding_main.set_unk_410(2);
        }
    } else if state == 2 {
        if call0_ret(0x8006_A220) & 4 != 0 {
            platform::call0(0x800B_51F0);
            ding_main.set_unk_410(3);
        }
    } else if state == 3 {
        if call0_ret(0x8006_A220) & 8 != 0 {
            platform::call0(0x800B_5220);
            ding_main.set_unk_410(4);
        }
    } else if state == 4 && call0_ret(0x8006_A220) & 0x10 != 0 {
        platform::call0(0x800B_5250);
        ding_main.set_unk_410(5);
    }
}

// ---------------------------------------------------------------------------
// Lifecycle helpers and motion-set entries (0x807A61E0..0x807A7550)
// ---------------------------------------------------------------------------

/// Registered destructor for a two-word state object with a `+0x18` member.
///
/// # Original
/// - Ghidra: `FUN_807a61e0` at `0x807a61e0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a61e0_FUN_807a61e0.c`
///
/// # Arguments
/// * `state` - object to tear down, or `0`.
/// * `free` - free flag; the object is released only when positive.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object of this layout.
///
/// # Confidence
/// high - the standard registered-destructor shape is literal.
pub unsafe fn ending_main_state_dtor_807a61e0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Stops the `0x80102260(8,3,2,1)` sequence when `+0x408` is live and the
/// global flag `0x10` is set.
///
/// # Original
/// - Ghidra: `FUN_807a57f0` at `0x807A57F0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a57f0_FUN_807a57f0.c`
///
/// # Arguments
/// * `this` - object with the `+0x408` gate.
///
/// # Returns
/// The `0x80102260` result, or `0`.
///
/// # Side effects
/// The conditional four-argument call.
///
/// # Safety
/// `*(0x80429F50) + 4` must hold a live record with `+0x1C` flags.
///
/// # Confidence
/// high - both guards, the `0x10` mask, the `8/3/2/1` literals and the tail
/// branch are raw-byte verified.
pub unsafe fn ending_main_maybe_set_next_scene_807a57f0(this: usize) -> u32 {
    // observed: the early `blr`s leave `r3` as it was (`this`, then the
    // record's `+4` word).
    if crate::game::layouts::DaEndingMain::at(this as usize).unk_408() == 0 {
        return this as u32;
    }
    let record = platform::read_u32(0x8042_9F50) as usize;
    let info_record = AgContactRecord::at(record as usize);
    let info = info_record.owner();
    let rec_info = AgSceneInfo::at(info as usize);
    let flags = rec_info.unk_1c();
    if flags & 0x10 == 0 {
        return info;
    }
    platform::call4(D_SC_STAGE_SET_NEXT_SCENE, 8, 3, 2, 1)
}

/// Spawns the next group of course objects from the cursor at `+0x3E8`.
///
/// The cursor points at a header word followed by a count. A header of
/// `0xFFFFFFFF` just advances the cursor by four bytes. Otherwise the body
/// builds the spawn position `x = 8 + 16 * header + scene[0x38]`,
/// `y = angle + scene[0x3C] - scene[0x44] - 8`, `z = 500` (the angle is the
/// actor's `+0x3F0`), advances the cursor by eight, and calls `0x807A5830`
/// once per record, stepping the position by `16.0` each time.
///
/// # Original
/// - Ghidra: `FUN_807a58e0` at `0x807A58E0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a58e0_FUN_807a58e0.c`
/// - Raw words: `mr r29,r3`; `lwz r6,0x3E8(r3)`; `addis r0,r4,1` +
///   `cmpli ... 0xFFFF` (the `-1` header test); `lwz r8,-0x6200(0x8043)`;
///   `lfs r0,0x3F0(r3)`; `fadds`/`fsubs`/`fsubs`; the `stw r5,0x18(r1)` +
///   `stw r5word,0x1C(r1)` + `lfd` magic pair; `fmuls f0,f31,f0`;
///   `lfs r3,0x34(r7)` / `lfs r0,0x38(r7)` / `lfs r31,0x20(r7)` with
///   `r7 = 0x807D0520`; `lwz r31,0x4(r6)` count; `bl 0x807A5830`;
///   `fadds f0,f0,f31` on the loop position.
///
/// # Arguments
/// * `this` - live egg actor; cursor at `+0x3E8`, angle at `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `[this+0x3E8]` and calls `0x807A5830` for every record.
///
/// # Safety
/// The cursor chain and the scene `0x80429E00` must be valid; `0x807A5830`
/// must accept `(actor, position)`.
///
/// # Confidence
/// high - the constants are literal floats: `0x807D0540 = 16.0`,
/// `0x807D0554 = 8.0`, `0x807D0558 = 500.0`, `0x807D0548 = 2^52` (the
/// unsigned-int-to-float magic) and `r8+0x38/0x3C/0x44` are scene floats.
/// The export prints the word conversion as a double subtract although the raw
/// opcode at `0x807A5988`/`0x807A598C` is `fsubs`/`fmuls`; the value is the
/// unsigned header word scaled by `16.0`.
pub unsafe fn ending_main_spawn_next_cursor_group_807a58e0(this: usize) {
    let mut cursor = crate::game::layouts::DaEndingMain::at(this as usize).unk_3e8() as usize;
    let header = platform::read_u32(cursor);

    if header == 0xFFFF_FFFF {
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_3e8((cursor + 4) as u32);
        return;
    }

    let mut position = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    let angle = crate::game::layouts::DaEndingMain::at(this as usize).unk_3f0();
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let scene_obj = EndingMainScene::at(scene as usize);
    position[0] = 8.0
        + header as f32 * platform::read_f32(crate::platform::rel(0x807D_0540))
        + scene_obj.unk_38();
    position[1] = ((angle + scene_obj.unk_3c())
        - scene_obj.unk_44())
        - platform::read_f32(crate::platform::rel(0x807D_0554));
    position[2] = platform::read_f32(crate::platform::rel(0x807D_0558));

    let count = EndingMainCursor::at(cursor as usize).unk_4() as i32;
    crate::game::layouts::DaEndingMain::at(this as usize).set_unk_3e8((cursor + 8) as u32);

    let mut index = 0i32;
    while index < count {
        let position_ptr = position.as_mut_ptr() as usize;
        platform::in_frame(crate::platform::rel(0x807A_5830u32), || ending_main_spawn_record_object_807a5830(this, position_ptr));
        position[0] += platform::read_f32(crate::platform::rel(0x807D_0540));
        let cursor = crate::game::layouts::DaEndingMain::at(this as usize).unk_3e8();
        crate::game::layouts::DaEndingMain::at(this as usize).set_unk_3e8(cursor + 4);
        index += 1;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807a6300` at `0x807A6300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6300_FUN_807a6300.c`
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
/// - Ghidra: `FUN_807a6300` at `0x807A6300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6300_FUN_807a6300.c`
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
pub unsafe fn s_f_state_id_da_ending_main_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a6330` at `0x807A6330` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6330_FUN_807a6330.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a6330` at `0x807A6330` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6330_FUN_807a6330.c`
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
pub unsafe fn s_f_state_id_da_ending_main_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `DemoStartWait`, entry: loads the timer `+0x3FC` from the constant at
/// `0x807D0528`, truncated to an integer.
///
/// # Original
/// - Address: `0x807A5AE0` (`d_basesNP`), 36 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_ending_main_initialize_state_demo_start_wait(this: usize) {
    let frames = crate::platform::read_f32(crate::platform::rel(0x807D_0528));
    crate::platform::write_u32(this + 0x3FC, frames as i32 as u32);
}
