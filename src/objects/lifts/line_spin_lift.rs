//! `daLineSpinLift_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806eab20OutHeld, ActUnk806eab20OutMask, ActUnk806eab20OutSlot, ActUnk806eab20State};
use crate::game::layouts::{FBase};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaLineSpinLift};
use crate::game::layouts::{DaLineSpinLiftBlock, DaLineSpinLiftOther, DaLineSpinLiftState};
use crate::game::layouts::{DaLineSpinLiftEntry};


/// Sets the bolt position from its second mover and raises the release event.
///
/// # Original
/// - Ghidra: `FUN_806eb540` at `0x806EB540` (156 bytes)
/// - Symbol: `daLineSpinLift_c::executeState_Fall()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb540_FUN_806eb540.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x604` with `0x800C1230`/`0x800C12B0`, writes its two
/// words to `+0xAC`/`+0xB0`, and fires state event `0x8082E648` on `+0x394`
/// when the owner object at `+0x670` has no `0x80358E50` binding.
///
/// # Safety
/// `actor`, its mover and the `+0x670` object must be live.
///
/// # Confidence
/// high - the two mover calls, the two word copies and the virtual chain are
/// explicit.
pub unsafe fn execute_state_fall_806eb540(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x604);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x604);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(position[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(position[1]));

    let owner = vmethod0(actor + 0x670, 0x28) as usize;
    if vmethod1(owner, 0x10, 0x8035_8E50) == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_E648));
    }
}

/// Refreshes the bolt pad latches and raises the carried-item event.
///
/// # Original
/// - Ghidra: `FUN_806eb600` at `0x806EB600` (132 bytes)
/// - Symbol: `daLineSpinLift_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb600_FUN_806eb600.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`build_line_spin_masks_806eae50`] into two locals, feeds the masks to [`feed_line_spin_latches_806eb060`],
/// and fires state event `0x8082E688` on `+0x394` when the scan returns `2`.
///
/// # Safety
/// `actor` and its rider list must be live.
///
/// # Confidence
/// high - the scan, the latch update and the event are explicit.
pub unsafe fn execute_state_wait_806eb600(actor: usize) {
    let mut slot = crate::platform::GuestLocal::at_frame_unwritten(8, [0u16; 2]);
    let mut mask = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0x10, 0u32);
    let mut held = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0xC, 0u32);
    let result = (crate::platform::call4(
        crate::platform::rel(0x806E_AE50usize),
        actor as u32,
        slot.as_mut_ptr() as u32,
        (mask.as_mut_ptr() as *mut u32) as u32,
        (held.as_mut_ptr() as *mut u32) as u32,
    ) as i32);
    crate::platform::call3(
        crate::platform::rel(0x806E_B060usize),
        actor as u32,
        *mask as u32,
        *held as u32,
    );
    if result == 2 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_E688),
        );
    }
}

/// Advances the bolt's carried-item state and its mover position.
///
/// # Original
/// - Ghidra: `FUN_806eb6b0` at `0x806EB6B0` (464 bytes)
/// - Symbol: `daLineSpinLift_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb6b0_FUN_806eb6b0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Scans the riders with [`build_line_spin_masks_806eae50`] and [`feed_line_spin_latches_806eb060`]. On a carried
/// item (`2`) it snaps the speed `+0x6F0` to `+0x6F4`, otherwise it ramps the
/// speed by `0x807CBED4`, clamps it to `+0x6F8` and `0x807CBE98`. Both paths
/// write `+0x66E`, retime the mover `+0x604` with `0x800C1510`, and copy its
/// position to `+0xAC`/`+0xB0`; the first frame of a new state also adjusts
/// the halfword `+0x102` and emits `0x2BE`/`0x2BF` through `0x80199390`.
///
/// # Safety
/// `actor`, its rider list and its mover must be live; the sound manager at
/// `0x80429D60` must be initialised.
///
/// # Confidence
/// medium - the arithmetic, the two clamps and the four calls are explicit;
/// `0x80199390`'s owner word and event ids are kept by address, and the
/// `ldexpf` noise around the float fields is the paired-single artifact.
pub unsafe fn execute_state_move_806eb6b0(actor: usize) {
    let flag = DaLineSpinLift::at(actor).suppress_event();
    let mut slot = crate::platform::GuestLocal::at_frame_unwritten(8, [0u16; 2]);
    let mut mask = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0x10, 0u32);
    let mut held = crate::platform::GuestLocal::<u32>::at_frame_unwritten(0xC, 0u32);
    let mut position = crate::platform::GuestLocal::new([0f32; 2]);
    let mut out = crate::platform::GuestLocal::new([0f32; 2]);

    let result = (crate::platform::call4(
        crate::platform::rel(0x806E_AE50usize),
        actor as u32,
        slot.as_mut_ptr() as u32,
        (mask.as_mut_ptr() as *mut u32) as u32,
        (held.as_mut_ptr() as *mut u32) as u32,
    ) as i32);
    crate::platform::call3(
        crate::platform::rel(0x806E_B060usize),
        actor as u32,
        *mask as u32,
        *held as u32,
    );

    if result == 2 {
        let speed = DaLineSpinLift::at(actor).carried_speed();
        DaLineSpinLift::at(actor).set_carry_speed(speed);
        if flag == 0 {
            let owner_word = FBase::at(actor).id();
            crate::game::layouts::DBaseActor::at(actor as usize)
                .angle()
                .set_y(
                    ((crate::game::layouts::DBaseActor::at(actor as usize)
                        .angle()
                        .y() as u16)
                        .wrapping_sub(slot[0])) as i16,
                );
            abi_call2!(
                0x8006_A4B0,
                position.as_mut_ptr() as u32,
                actor + DBaseActor::OFFSET_POS
            );
            abi_call5!(
                0x8019_9390,
                platform::read_u32(0x8042_9D60),
                0x2BE,
                owner_word,
                position.as_mut_ptr() as u32,
                0
            );
        }
        DaLineSpinLift::at(actor).set_suppress_event(0);
        call_f32_u32(0x800C_1510, speed, (actor + 0x604) as u32);
    } else {
        let mut speed = DaLineSpinLift::at(actor).carry_speed()
            + platform::read_f32(crate::platform::rel(0x807C_BED4));
        let floor = DaLineSpinLift::at(actor).speed_floor();
        if speed <= floor {
            speed = floor;
        }
        if flag == 0 {
            let owner_word = FBase::at(actor).id();
            crate::game::layouts::DBaseActor::at(actor as usize)
                .angle()
                .set_y(
                    ((crate::game::layouts::DBaseActor::at(actor as usize)
                        .angle()
                        .y() as u16)
                        .wrapping_sub(0x333)) as i16,
                );
            abi_call2!(
                0x8006_A4B0,
                position.as_mut_ptr() as u32,
                actor + DBaseActor::OFFSET_POS
            );
            abi_call5!(
                0x8019_9390,
                platform::read_u32(0x8042_9D60),
                0x2BF,
                owner_word,
                position.as_mut_ptr() as u32,
                0
            );
        } else if platform::read_f32(crate::platform::rel(0x807C_BE98)) <= speed {
            speed = platform::read_f32(crate::platform::rel(0x807C_BE98));
        }
        DaLineSpinLift::at(actor).set_carry_speed(speed);
        DaLineSpinLift::at(actor).set_suppress_event(0);
        call_f32_u32(0x800C_1510, speed, (actor + 0x604) as u32);
    }

    abi_call1!(0x800C_1230, actor + 0x604);
    abi_call2!(0x800C_12B0, out.as_mut_ptr() as u32, actor + 0x604);
    crate::game::layouts::DBaseActor::at(actor as usize)
        .pos()
        .set_x(out[0]);
    crate::game::layouts::DBaseActor::at(actor as usize)
        .pos()
        .set_y(out[1]);
}


/// Constructs the `0x700`-byte bolt actor.
///
/// # Original
/// - Ghidra: `FUN_806eab20` at `0x806EAB20` (208 bytes)
/// - Symbol: `daLineSpinLift_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eab20_FUN_806eab20.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x700` bytes, runs the shared base constructor, installs vtable
/// `0x807FE2CC`, and builds the accessor `+0x3D4`, the `0x40`-byte array
/// `+0x3F4`, the model holder `+0x508`, the `0x60`-byte array `+0x534` and the
/// mover `+0x604`.
///
/// # Safety
/// The heap and `0x80066FC0` must be ready.
///
/// # Confidence
/// high - the size, the vtable and every sub-constructor are explicit.
pub unsafe fn class_init_806eab20() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x700) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        DaLineSpinLift::at(actor).set_unk_3d0(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_E2CC));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        DaLineSpinLift::at(actor).set_unk_3f0(0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3F4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3
        );
        abi_call1!(0x8016_A740, actor + 0x508);
        DaLineSpinLift::at(actor).set_bolt_resource(0);
        abi_call1!(0x8016_A2F0, actor + 0x528);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x534,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            2
        );
        abi_call1!(0x800C_0D70, actor + 0x604);
    }
    actor
}

/// Latches a player's pad button press and blocks it at the pad.
///
/// # Original
/// - Ghidra: `FUN_806eabf0` at `0x806EABF0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eabf0_FUN_806eabf0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - four-byte latch word at `+0x5F4 + index * 4`.
/// * `pad` - pad handle passed to `0x800B3600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x02` is clear, blocks trigger word `0x10` with `0x800B3600` and sets
/// `+0x02`.
///
/// # Safety
/// `state` must be writable and `pad` a live pad handle.
///
/// # Confidence
/// high - the guard, the call and the store are literal.
pub unsafe fn latch_line_spin_pad_806eabf0(state: usize, pad: usize) {
    if DaLineSpinLiftState::at(state).unk_2() == 0 {
        abi_call2!(0x800B_3600, pad, 0x10);
        DaLineSpinLiftState::at(state).set_unk_2(1);
    }
}

/// Releases a latched pad button.
///
/// # Original
/// - Ghidra: `FUN_806eac40` at `0x806EAC40` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eac40_FUN_806eac40.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - four-byte latch word.
/// * `pad` - pad handle passed to `0x800B3750`.
/// * `frames` - the incoming `r5`, which reaches `0x800B3750` untouched (its
///   third argument, forwarded on to `0x80157220`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x02` is set, releases trigger word `0x10` with `0x800B3750` and
/// clears `+0x02`.
///
/// # Safety
/// `state` must be writable and `pad` a live pad handle.
///
/// # Confidence
/// high - the guard, the call and the store are literal.
pub unsafe fn hide_player_balloon_temporarily_806eac40(state: usize, pad: usize, frames: u32) {
    if DaLineSpinLiftState::at(state).unk_2() != 0 {
        abi_call3!(0x800B_3750, pad, 0x10, frames);
        DaLineSpinLiftState::at(state).set_unk_2(0);
    }
}

/// Clears one four-byte pad latch word.
///
/// # Original
/// - Ghidra: `FUN_806eac90` at `0x806EAC90` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eac90_FUN_806eac90.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - four-byte latch word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four zero bytes.
///
/// # Safety
/// `state` must be writable.
///
/// # Confidence
/// high - all four stores are explicit.
pub unsafe fn clear_four_bytes_806eac90(state: usize) {
    ActUnk806eab20State::at(state).set_unk_0(0);
    DaLineSpinLiftState::at(state).set_unk_1(0);
    DaLineSpinLiftState::at(state).set_unk_2(0);
    DaLineSpinLiftState::at(state).set_unk_3(0);
}

/// Updates one player's latch from the pressed and held pad words.
///
/// # Original
/// - Ghidra: `FUN_806eacb0` at `0x806EACB0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eacb0_FUN_806eacb0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - four-byte latch word: pressed `+0`, held `+1`, blocked `+2`,
///   hold counter `+3`.
/// * `pad` - pad handle for the block/release calls.
/// * `pressed` - non-zero when the trigger was pressed this frame.
/// * `held` - non-zero when the trigger is being held.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// After two held frames the latch is blocked through `0x800B3720`; otherwise
/// the press/release edges go through `0x806EABF0`/`0x806EAC40` and the two
/// bytes `+0`/`+1` are refreshed.
///
/// # Safety
/// `state` must be writable and `pad` a live pad handle.
///
/// # Confidence
/// high - the counter guard, both edges and the two refresh stores are
/// explicit; `observed:` `li r5,60` before the `0x806EAC40` call, which
/// hands it on to `0x800B3750`.
pub unsafe fn update_line_spin_latch_806eacb0(state: usize, pad: usize, pressed: u32, held: u32) {
    if DaLineSpinLiftState::at(state).unk_3() < 2 {
        let mut proceed = true;
        if held != 0 && DaLineSpinLiftState::at(state).unk_1() == 0 {
            let counter = DaLineSpinLiftState::at(state).unk_3().wrapping_add(1);
            DaLineSpinLiftState::at(state).set_unk_3(counter);
            proceed = counter < 2;
        }

        if proceed {
            if pressed == 0 {
                if ActUnk806eab20State::at(state).unk_0() != 0 {
                    crate::platform::in_frame(crate::platform::rel(0x806E_AC40u32), || hide_player_balloon_temporarily_806eac40(state, pad, 60));
                }
            } else if ActUnk806eab20State::at(state).unk_0() == 0 {
                crate::platform::in_frame(crate::platform::rel(0x806E_ABF0u32), || latch_line_spin_pad_806eabf0(state, pad));
            }
            ActUnk806eab20State::at(state).set_unk_0((pressed != 0) as u8);
            DaLineSpinLiftState::at(state).set_unk_1((held != 0) as u8);
        } else {
            abi_call3!(0x800B_3720, pad, 0x10, 0);
            DaLineSpinLiftState::at(state).set_unk_2(0);
        }
    }
}

/// Loads `g3d/bolt.brres` and its single pane for the bolt actor.
///
/// # Original
/// - Ghidra: `FUN_806eada0` at `0x806EADA0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eada0_FUN_806eada0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor; accessor `+0x508`, resource
///   `+0x524`, model `+0x528`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/bolt.brres` at priority `0x20` through `0x8016A7F0`, loads it
/// with `0x800DF180`, resolves the pane at `0x807FE2C4`, binds the model with
/// `0x8016A3A0`, refreshes it and closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES string, the pane word and the whole bind sequence are
/// explicit.
pub unsafe fn load_line_spin_bolt_model_806eada0(actor: usize) {
    abi_call6!(
        0x8016_A7F0,
        actor + 0x508,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_E2C4u32),
        crate::platform::rel(0x807F_E2B4u32)
    );
    DaLineSpinLift::at(actor).set_bolt_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLineSpinLift::OFFSET_BOLT_RESOURCE, crate::platform::rel(0x807F_E2C4u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x528,
        model_slot.as_mut_ptr() as u32,
        actor + 0x508,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x528);
    abi_call1!(0x8016_A8E0, actor + 0x508);
}

/// Scans the bolt's rider list and builds the player masks for one frame.
///
/// # Original
/// - Ghidra: `FUN_806eae50` at `0x806EAE50` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eae50_FUN_806eae50.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor; rider list at `+0x5A4`.
/// * `out_slot` - two-byte output for the best rider slot.
/// * `out_mask` - output word receiving the active player bits.
/// * `out_held` - output word receiving the bits of riders carrying an item.
///
/// # Returns
/// `2` when at least one candidate passes the carry test `0x8005_6CF0(other, 0x2B)`, `1`
/// when a candidate was seen but none carried an item, `0` when the list held
/// no candidate.
///
/// # Side effects
/// Writes the three outputs, ORs into `out_mask`/`out_held`, calls
/// `0x80128E60(distance, rider)` per candidate and compares the `+0x2520`
/// halfwords through `0x802DE514`.
///
/// # Safety
/// `actor` and every rider must be live; the three output pointers must be
/// writable.
///
/// # Confidence
/// medium - the loop, the two ability tests (`0x32`/`0x45`), the bit ORs and
/// the return value are explicit; `0x802DCD60`/`0x802DCDAC` are compiler
/// save/restore fragments whose return aliases `out_slot`, and the role of
/// `0x802DE514` is `// inferred:` from the compare-then-replace shape.
pub unsafe fn build_line_spin_masks_806eae50(actor: usize, out_slot: u32, out_mask: u32, out_held: u32) -> i32 {
    let out_slot = out_slot as usize;
    let out_mask = out_mask as usize;
    let out_held = out_held as usize;

    let mut best_slot = 0i16;
    let mut result = 0i32;

    let mut entry = DaLineSpinLift::at(actor).rider_list_head() as usize;
    while entry != 0 {
        let other = DaLineSpinLiftEntry::at(entry).unk_4() as usize;
        if DActor::at(other).kind() == 1 {
            let character = platform::read_u8(actor_method0(other, 0x6C) as usize);
            // observed 0x806EAEB0 `extsb r24` + 0x806EAEB4 `cmpli 4` + `bc 4,0`: the
            // unsigned compare rejects 0x80..0xFF, so the byte < 4 test is the guard.
            if character < 4
                && abi_call2!(0x8005_6CF0, other, 0x32) == 0
                && abi_call2!(0x8005_6CF0, other, 0x45) == 0
            {
                let bit = 1u32 << (character as u32 & 0x1F);
                ActUnk806eab20OutMask::at(out_mask).set_unk_0(ActUnk806eab20OutMask::at(out_mask).unk_0() | bit);
                call_f32_u32(0x8012_8E60, DBaseActor::at(actor).pos().x(), other as u32);

                if abi_call2!(0x8005_6CF0, other, 0x2B) != 0 {
                    let carried = DaLineSpinLiftOther::at(other).unk_2520();
                    if abi_call1!(0x802D_E514, best_slot as i32 as u32)
                        <= abi_call1!(0x802D_E514, carried as i32 as u32)
                    {
                        best_slot = carried;
                    }
                    result = 2;
                    ActUnk806eab20OutHeld::at(out_held).set_unk_0(ActUnk806eab20OutHeld::at(out_held).unk_0() | bit);
                }
                if result == 0 {
                    result = 1;
                }
            }
        }
        entry = DaLineSpinLiftEntry::at(entry).unk_c() as usize;
    }

    ActUnk806eab20OutSlot::at(out_slot).set_unk_0(best_slot as u16);
    result
}

/// Notifies every rider on the bolt that it did something.
///
/// # Original
/// - Ghidra: `FUN_806eaf80` at `0x806EAF80` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eaf80_FUN_806eaf80.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor; two `0x60`-byte blocks at
///   `+0x534` and `+0x594`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the list at each block's `+0x10` and calls `0x80056370(rider, actor,
/// 9)` for every live rider (`+0x38C == 1`).
///
/// # Safety
/// `actor` and its rider lists must be live.
///
/// # Confidence
/// high - the two nested loops and the argument triple are explicit.
pub unsafe fn notify_line_spin_riders_806eaf80(actor: usize) {
    let mut block = actor + 0x534;
    while block < actor + 0x5F4 {
        let mut entry = DaLineSpinLiftBlock::at(block as usize).unk_10() as usize;
        while entry != 0 {
            let other = DaLineSpinLiftEntry::at(entry).unk_4() as usize;
            if DActor::at(other).kind() == 1 {
                abi_call3!(0x8005_6370, other, actor, 9);
            }
            entry = DaLineSpinLiftEntry::at(entry).unk_c() as usize;
        }
        block += 0x60;
    }
}

/// Clears the bolt's four pad latches.
///
/// # Original
/// - Ghidra: `FUN_806eb010` at `0x806EB010` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb010_FUN_806eb010.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`clear_four_bytes_806eac90`] on the four words at `+0x5F4..+0x604`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the four-step loop bounds are explicit.
pub unsafe fn clear_line_spin_latches_806eb010(actor: usize) {
    let mut state = actor + 0x5F4;
    while state < actor + 0x604 {
        clear_four_bytes_806eac90(state);
        state += 4;
    }
}

/// Feeds the frame's pressed and held masks into the four pad latches.
///
/// # Original
/// - Ghidra: `FUN_806eb060` at `0x806EB060` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb060_FUN_806eb060.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
/// * `pressed` - four-bit pressed mask, bit `n` for player `n`.
/// * `held` - four-bit held mask.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`update_line_spin_latch_806eacb0`] four times, passing the slot index as the pad handle
/// exactly as the C does.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the shift/mask sequence and the four iterations are explicit.
pub unsafe fn feed_line_spin_latches_806eb060(actor: usize, pressed: u32, held: u32) {
    let mut pressed = pressed;
    let mut held = held;
    let mut state = actor + 0x5F4;
    let mut index = 0usize;
    while index < 4 {
        crate::platform::in_frame(crate::platform::rel(0x806E_ACB0u32), || update_line_spin_latch_806eacb0(state, index, pressed & 1, held & 1));
        index += 1;
        pressed >>= 1;
        held >>= 1;
        state += 4;
    }
}

/// Releases every bolt pad latch.
///
/// # Original
/// - Ghidra: `FUN_806eb0e0` at `0x806EB0E0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb0e0_FUN_806eb0e0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`hide_player_balloon_temporarily_806eac40`] on the four latch words at `+0x5F4..+0x604`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the four-step loop is explicit; `observed:` `li r5,60` is passed as
/// the third word, which `0x806EAC40` hands on to `0x800B3750`.
pub unsafe fn release_line_spin_latches_806eb0e0(actor: usize) {
    let mut state = actor + 0x5F4;
    let mut index = 0usize;
    while index < 4 {
        crate::platform::in_frame(crate::platform::rel(0x806E_AC40u32), || hide_player_balloon_temporarily_806eac40(state, index, 60));
        index += 1;
        state += 4;
    }
}

/// Destroys the `0x700`-byte bolt actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806eb880` at `0x806EB880` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb880_FUN_806eb880.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live bolt actor.
/// * `free_flag` - when positive, the block is also released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the two `0x8015F9F0` blocks `+0x6C8`/`+0x68C`, the `0x802DCA98`
/// arrays `+0x604` (7×8), `+0x534` (2×0x60) and `+0x3F4` (3×0x40), the model
/// holders `+0x528`/`+0x508`, the accessor `+0x3D4` and the base object
/// `0x800671B0`, then frees with `0x80162920`.
///
/// # Safety
/// `this` must be a live bolt actor and not freed twice.
///
/// # Confidence
/// high - every release call and both array descriptors are explicit;
/// `observed:` the C's `param_1 != -0xNNN` forms are the `+0xNNN != 0` guards
/// and are constant-true on a live object.
pub unsafe fn destroy_line_spin_bolt_806eb880(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x604) != 0 {
            if (this as u32).wrapping_add(0x670) != 0 {
                if (this as u32).wrapping_add(0x6B0) != 0 && (this as u32).wrapping_add(0x6C8) != 0
                {
                    abi_call2!(0x8015_F9F0, this + 0x6C8, 0);
                }
                if (this as u32).wrapping_add(0x674) != 0 && (this as u32).wrapping_add(0x68C) != 0
                {
                    abi_call2!(0x8015_F9F0, this + 0x68C, 0);
                }
            }
            abi_call4!(
                0x802D_CA98,
                this + 0x604,
                crate::platform::rel(0x8060_1D10u32),
                8,
                7
            );
        }
        abi_call4!(
            0x802D_CA98,
            this + 0x534,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            2
        );
        abi_call2!(0x8016_A340, this + 0x528, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, this + 0x508, 0xFFFF_FFFF);
        if (this as u32).wrapping_add(0x3D4) != 0 {
            abi_call4!(0x802D_CA98, this + 0x3F4, 0x8016_9D20, 0x40, 3);
            abi_call2!(0x8006_9060, this + 0x3D4, 0xFFFF_FFFF);
        }
        abi_call2!(0x8006_71B0, this, 0);
        if free_flag > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Destroys a small helper block and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806ebc40` at `0x806EBC40` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebc40_FUN_806ebc40.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - block that starts with the `0x8015F800` base object.
/// * `free_flag` - when positive, the block is also released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive flag, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live block of the matching class.
///
/// # Confidence
/// high - the guard, the base destructor and the conditional free are literal.
pub unsafe fn destroy_state_object_806ebc40(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free_flag > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ebd60` at `0x806EBD60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebd60_FUN_806ebd60.c`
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
pub unsafe fn call_interface_slot_18_806ebd60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ebd90` at `0x806EBD90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebd90_FUN_806ebd90.c`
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
pub unsafe fn call_interface_slot_24_806ebd90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
