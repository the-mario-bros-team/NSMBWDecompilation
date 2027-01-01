//! `daFlagObj_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{DAcPy, DActor, DBaseActor, DaFlagObj, DaPlBase, SFlagBoundsS, SSelectionRecordS, SStageInfoS, SStageObjectS};
use crate::game::bases::*;


/// Refreshes one mapped-pad slot from the two `0x8042A078` mask words.
///
/// The object's `+0x3D0`/`+0x3D4` words hold the previous frame's mask of the
/// two controller halves. When the queried `0x802DD1EC` mask matches (or, for
/// `+0x3EF != 0`, does not match), the cached words are refreshed and the
/// `0x800E41C0` pad handler is re-issued with the `+0x3EC` channel and the low
/// byte of `+0x3E4`; slot `0` also advances the pad state through
/// `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_8067e320` at `0x8067E320` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067e320_FUN_8067e320.c`
///
/// # Arguments
/// * `this` - pad object; `+0x3D0`/`+0x3D4` current mask, `+0x3D8`/`+0x3DC`
///   cached mask, `+0x3E0` state, `+0x3E4` repeat timer, `+0x3EC` channel,
///   `+0x3ED` query slot, `+0x3EE` invert bit, `+0x3EF` match mode.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cached mask, the repeat timer and the pad handler state.
///
/// # Safety
/// `this` must be a live pad object; `0x8042A078` must hold the mask table
/// pointer.
///
/// # Confidence
/// medium - the masks, shifts, branch structure and handler arguments are
/// literal; `0x802DD1EC` is declared `(0,1,slot) -> u64` and its two halves are
/// named by their use, and `0x800E41C0` is an unclaimed `main.dol` pad call.
pub unsafe fn da_flag_obj_execute_state_chnge_swich_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let state = flag_obj.unk_3e0();
    let slot = (state >> 4) & 0xF;
    let mask0 = SSelectionRecordS::at(masks).unk_0();
    let mask1 = SSelectionRecordS::at(masks as usize).hi();
    let pressed0 = flag_obj.unk_3d0() & mask0;
    let pressed1 = flag_obj.unk_3d4() & mask1;
    let invert = flag_obj.unk_3ee() ^ 1;

    // observed: the 64-bit result's low half pairs with mask[1], the high half
    // with mask[0].
    let query = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
    let mask = query(0, 1, flag_obj.unk_3ed() as u32);
    let low = mask as u32;
    let high = (mask >> 32) as u32;

    let active = if flag_obj.unk_3ef() == 0 {
        mask1 & low != 0 || mask0 & high != 0
    } else {
        mask1 & low == 0 && mask0 & high == 0
    };

    if active {
        if flag_obj.unk_3dc() != pressed1
            || flag_obj.unk_3d8() != pressed0
        {
            flag_obj.set_unk_3dc(pressed1);
            flag_obj.set_unk_3d8(pressed0);
            let repeat = (flag_obj.unk_3e4() & 0xFF) as u32;
            let channel = flag_obj.unk_3ec() as u32;
            if state & 1 == 0 {
                platform::call7(
                    0x800E_41C0,
                    masks as u32,
                    channel,
                    repeat,
                    1,
                    invert as u32,
                    0,
                    0,
                );
            } else {
                platform::call7(
                    0x800E_41C0,
                    masks as u32,
                    channel,
                    repeat,
                    0,
                    invert as u32,
                    0,
                    0,
                );
            }
            if slot == 0 {
                abi_call1!(0x8016_2510, this);
            }
        }
    } else {
        if slot == 2
            && (flag_obj.unk_3dc() != pressed1
                || flag_obj.unk_3d8() != pressed0)
        {
            let channel = flag_obj.unk_3ec() as u32;
            let repeat = (flag_obj.unk_3e4() & 0xFF) as u32;
            if state & 1 == 0 {
                platform::call7(
                    0x800E_41C0,
                    masks as u32,
                    channel,
                    repeat,
                    0,
                    invert as u32,
                    0,
                    0,
                );
            } else {
                platform::call7(
                    0x800E_41C0,
                    masks as u32,
                    channel,
                    repeat,
                    1,
                    invert as u32,
                    0,
                    0,
                );
            }
        }
        flag_obj.set_unk_3dc(pressed1);
        flag_obj.set_unk_3d8(pressed0);
    }
}

/// Four-state pad auto-repeat: press edge, hold, release edge, idle.
///
/// `+0x3EA` selects the phase. The body counts the `+0x3E4` repeat timer down,
/// samples the `0x802DD1EC` mask and re-issues the `0x800E41C0` pad handler with
/// the channel at `+0x3EB`, advancing it until `+0x3EC` is exhausted and then
/// either advancing the pad state or returning to idle.
///
/// # Original
/// - Ghidra: `FUN_8067eaf0` at `0x8067EAF0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067eaf0_FUN_8067eaf0.c`
///
/// # Arguments
/// * `this` - pad object; `+0x3E4` timer, `+0x3E6` repeat period, `+0x3EA`
///   phase, `+0x3EB` channel cursor, `+0x3EC` last channel, `+0x3EE` handoff
///   mode, `+0x3F1` query slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the phase, timer, channel cursor and the pad handler state.
///
/// # Safety
/// `this` must be a live pad object; `0x8042A078` must hold the mask pointer.
///
/// # Confidence
/// medium - all four phases and both `0x800E41C0` call shapes are literal;
/// `0x802DD1EC` and `0x800E41C0` are unclaimed `main.dol` interfaces named by
/// their argument shape.
pub unsafe fn da_flag_obj_execute_state_renzoku_on_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);

    if flag_obj.unk_3e4() != 0 {
        flag_obj.set_unk_3e4(flag_obj.unk_3e4().wrapping_sub(1));
    }

    let phase = flag_obj.unk_3ea();
    if phase == 0 {
        let query = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
        let mask = query(0, 1, flag_obj.unk_3f1() as u32);
        let masks = platform::read_u32(0x8042_A078) as usize;
        let mask0 = SSelectionRecordS::at(masks).unk_0();
        let mask1 = SSelectionRecordS::at(masks).hi();
        if mask1 & mask as u32 != 0 || mask0 & (mask >> 32) as u32 != 0 {
            flag_obj.set_unk_3ea(1);
            flag_obj.set_unk_3e4(flag_obj.unk_3e6());
            flag_obj.set_unk_3eb(flag_obj.unk_3f1().wrapping_add(1));
        }
    } else if phase == 1 {
        if flag_obj.unk_3e4() == 0 {
            flag_obj.set_unk_3e4(flag_obj.unk_3e6());
            platform::call7(
                0x800E_41C0,
                platform::read_u32(0x8042_A078),
                flag_obj.unk_3eb() as u32,
                0,
                1,
                0,
                0,
                0,
            );
            let next = flag_obj.unk_3eb().wrapping_add(1);
            flag_obj.set_unk_3eb(next);
            if flag_obj.unk_3ec() < next {
                if flag_obj.unk_3ee() == 0 {
                    abi_call1!(0x8016_2510, this);
                } else {
                    flag_obj.set_unk_3ea(2);
                }
            }
        }
    } else if phase == 2 {
        let query = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
        let mask = query(0, 1, flag_obj.unk_3f1() as u32);
        let masks = platform::read_u32(0x8042_A078) as usize;
        let mask0 = SSelectionRecordS::at(masks).unk_0();
        let mask1 = SSelectionRecordS::at(masks).hi();
        if mask1 & mask as u32 == 0 && mask0 & (mask >> 32) as u32 == 0 {
            flag_obj.set_unk_3ea(3);
            flag_obj.set_unk_3e4(flag_obj.unk_3e6());
            flag_obj.set_unk_3eb(flag_obj.unk_3f1().wrapping_add(1));
        }
    } else if flag_obj.unk_3e4() == 0 {
        flag_obj.set_unk_3e4(flag_obj.unk_3e6());
        platform::call7(
            0x800E_41C0,
            platform::read_u32(0x8042_A078),
            flag_obj.unk_3eb() as u32,
            0,
            0,
            0,
            0,
            0,
        );
        let next = flag_obj.unk_3eb().wrapping_add(1);
        flag_obj.set_unk_3eb(next);
        if flag_obj.unk_3ec() < next {
            flag_obj.set_unk_3ea(0);
        }
    }
}

/// Refreshes the pad word only while every pressed button is mapped.
///
/// If both `+0x3D0`/`+0x3D4` words survive the `0x8042A078` mask unchanged, the
/// body treats the frame as a normal mapped press: the cached words are
/// refreshed and `0x800E41C0` is issued (with the press flag inverted by the
/// `+0x3E0` low bit). An unmapped press takes the `+0x3E0 >> 4 == 2` path.
///
/// # Original
/// - Ghidra: `FUN_8067de40` at `0x8067DE40` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067de40_FUN_8067de40.c`
///
/// # Arguments
/// * `this` - pad object; `+0x3D0`/`+0x3D4` current mask, `+0x3D8`/`+0x3DC`
///   cached mask, `+0x3E0` state, `+0x3EC` channel.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cached mask and the pad handler state.
///
/// # Safety
/// `this` must be live; `0x8042A078` must hold the mask pointer.
///
/// # Confidence
/// medium - both branches and the handler arguments are literal; the two
/// `0x800E41C0`/`0x80162510` callees are `main.dol` pad routines known by shape.
pub unsafe fn da_flag_obj_execute_state_swich4and_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let state = flag_obj.unk_3e0();
    let slot = (state >> 4) & 0xF;
    let pressed0 = flag_obj.unk_3d0() & SSelectionRecordS::at(masks).unk_0();
    let pressed1 = flag_obj.unk_3d4() & SSelectionRecordS::at(masks as usize).hi();

    if pressed1 == flag_obj.unk_3d4()
        && pressed0 == flag_obj.unk_3d0()
    {
        if flag_obj.unk_3dc() != pressed1
            || flag_obj.unk_3d8() != pressed0
        {
            flag_obj.set_unk_3dc(pressed1);
            flag_obj.set_unk_3d8(pressed0);
            let channel = flag_obj.unk_3ec() as u32;
            platform::call7(
                0x800E_41C0,
                masks as u32,
                channel,
                0,
                (state & 1 == 0) as u32,
                0,
                0,
                0,
            );
            if slot == 0 {
                abi_call1!(0x8016_2510, this);
            }
        }
    } else {
        if slot == 2
            && (flag_obj.unk_3dc() != pressed1
                || flag_obj.unk_3d8() != pressed0)
        {
            let channel = flag_obj.unk_3ec() as u32;
            platform::call7(
                0x800E_41C0,
                masks as u32,
                channel,
                0,
                (state & 1 != 0) as u32,
                0,
                0,
                0,
            );
        }
        flag_obj.set_unk_3dc(pressed1);
        flag_obj.set_unk_3d8(pressed0);
    }
}

/// Refreshes the pad word only after the mask has been released.
///
/// The twin of [`da_flag_obj_execute_state_swich4and_move`] with the sense of the empty-mask test flipped:
/// an empty press mask takes the `+0x3E0 >> 4 == 2` path and only the released
/// frame at slot `2` issues `0x800E41C0`.
///
/// # Original
/// - Ghidra: `FUN_8067dfd0` at `0x8067DFD0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067dfd0_FUN_8067dfd0.c`
///
/// # Arguments
/// * `this` - pad object; same layout as [`da_flag_obj_execute_state_swich4and_move`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cached mask and the pad handler state.
///
/// # Safety
/// `this` must be live; `0x8042A078` must hold the mask pointer.
///
/// # Confidence
/// medium - both branches and the handler arguments are literal; the callees
/// are `main.dol` pad routines known by shape.
pub unsafe fn da_flag_obj_execute_state_swich4or_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);
    let masks = platform::read_u32(0x8042_A078) as usize;
    let state = flag_obj.unk_3e0();
    let slot = (state >> 4) & 0xF;
    let pressed0 = flag_obj.unk_3d0() & SSelectionRecordS::at(masks).unk_0();
    let pressed1 = flag_obj.unk_3d4() & SSelectionRecordS::at(masks as usize).hi();

    if pressed1 == 0 && pressed0 == 0 {
        if slot == 2
            && (flag_obj.unk_3dc() != pressed1
                || flag_obj.unk_3d8() != pressed0)
        {
            let channel = flag_obj.unk_3ec() as u32;
            platform::call7(
                0x800E_41C0,
                masks as u32,
                channel,
                0,
                (state & 1 != 0) as u32,
                0,
                0,
                0,
            );
        }
        flag_obj.set_unk_3dc(pressed1);
        flag_obj.set_unk_3d8(pressed0);
    } else if flag_obj.unk_3dc() != pressed1
        || flag_obj.unk_3d8() != pressed0
    {
        flag_obj.set_unk_3dc(pressed1);
        flag_obj.set_unk_3d8(pressed0);
        let channel = flag_obj.unk_3ec() as u32;
        platform::call7(
            0x800E_41C0,
            masks as u32,
            channel,
            0,
            (state & 1 == 0) as u32,
            0,
            0,
            0,
        );
        if slot == 0 {
            abi_call1!(0x8016_2510, this);
        }
    }
}

/// Tests whether any live actor of the given kind overlaps a stage rectangle.
///
/// The rectangle is produced by `0x8008E890(stage, this[+0x3EE], &rect)`: its
/// four floats are `x`, `y`, `width` and `height`, so the body tests
/// `x..x+width` and `y-height..y`. It walks the `kind 2` actor chain from
/// `0x80162DB0(2, previous)` and returns `1` when the chain ends without a
/// blocker, `0` as soon as one actor is kind `3`, has no `+0x364 & 10` flag and
/// lies inside the rectangle.
///
/// # Original
/// - Ghidra: `FUN_8067e500` at `0x8067E500` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067e500_FUN_8067e500.c`
///
/// # Arguments
/// * `this` - query object; only `+0x3EE` (stage query selector) is read.
///
/// # Returns
/// `1` when no blocking actor is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// None beyond the engine calls.
///
/// # Safety
/// The stage table at `0x80429E98`, the actor chain and `0x8008E890` must be
/// valid.
///
/// # Confidence
/// medium - the rectangle math and every comparison are literal; `0x8008E890`
/// and `0x80162DB0` are `main.dol` actor/stage interfaces named by shape.
pub unsafe fn flag_obj_any_actor_overlaps_rect(this: usize) -> u32 {
    let stage_index =
        SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as usize;
    let mut stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    if SStageObjectS::at(stage as usize).valid() == 0 {
        stage = 0;
    }

    let mut rect = crate::platform::GuestLocal::new( [0.0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage,
        DaFlagObj::at(this).unk_3ee() as u32,
        rect.as_mut_ptr() as u32
    );

    let x_max = rect[0] + rect[2];
    let y_min = rect[1] - rect[3];
    let mut previous = 0usize;
    loop {
        let actor = abi_call2!(0x8016_2DB0, 2, previous as u32) as usize;
        if actor == 0 {
            return 1;
        }
        let outside = DActor::at(actor as usize).kind() != 3
            || DActor::at(actor as usize).unk_364() & 10 != 0
            // observed 0x8067E5A4..0x8067E5D0: inside needs all four compares true, so a NaN is outside.
            || !(rect[0] <= DBaseActor::at(actor as usize).pos().x())
            || !(DBaseActor::at(actor as usize).pos().x() <= x_max)
            || !(DBaseActor::at(actor as usize).pos().y() <= rect[1])
            || !(y_min <= DBaseActor::at(actor as usize).pos().y());
        if !outside {
            return 0;
        }
        previous = actor;
    }
}

/// Builds the seven-bit presence/layer mask and refreshes the animation slot.
///
/// The mask always has bit 0 ("unused marker") or bits 1/2/3 from the height,
/// rider and anchor tests. A full `0x0F` mask drives `0x800E41C0` and retires
/// the actor when the layer nibble is zero; any other mask only refreshes the
/// animation slot when the layer nibble is two.
///
/// # Original
/// - Ghidra: `FUN_8067e640` at `0x8067E640` (1,160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067e640_FUN_8067e640.c`
///
/// # Arguments
/// * `this` - actor; flags word `+0x3E0`, id byte `+0x3EC`, marker bytes
///   `+0x3ED..+0x3F1`, layer words `+0x3D0`/`+0x3D4`.
///
/// # Returns
/// Nothing; the mask never escapes the function.
///
/// # Side effects
/// Calls `0x800E41C0` with the two-word mask table and retires the actor through
/// `0x80162510` when block A agrees. No field of `this` is written.
///
/// # Safety
/// `this` must be live; `0x80429E98`, `0x8042A1C8`, `0x8042A078`, `0x80429CA8`
/// and `0x80429CA0` must be initialised.
///
/// # Confidence
/// medium - every mask bit, comparison and call argument is literal. The layer
/// nibble and the "active" bit are read from `+0x3E0`, and the two mask words
/// from `+0x3D0`/`+0x3D4`, which differs from the field map in
/// `docs/SPEC_WAVE142_BASES.md`; the raw words confirm the export.
pub unsafe fn da_flag_obj_execute_state_if_swich_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);
    let mut mask = 0u32;
    let mut riders = 0u32;
    let mut heights = crate::platform::GuestLocal::new( [0u8; 56]); // observed: `undefined1 auStack_38[56]`

    if flag_obj.unk_3ed() as i8 == -1 {
        mask = 1;
    } else {
        let index = SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as usize;
        let mut entry = platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
        if SStageObjectS::at(entry as usize).valid() == 0 {
            entry = 0;
        }
        abi_call3!(
            0x8008_E890,
            entry,
            flag_obj.unk_3ed() as i32,
            heights.as_mut_ptr()
        );
        for slot in 0..4u32 {
            let player = abi_call1!(0x8005_F900, slot);
            if player != 0 {
                let vtable = platform::read_u32(player as usize + DAcPy::OFFSET_VPTR) as usize;
                let info = abi_call1!(ptr_at(vtable + 0x6C), player) as usize;
                let bit = platform::read_u8(info) as u32;
                if platform::read_u8(0x8042_9CA8) as u32 & 1u32.wrapping_shl(bit) != 0 {
                    let result = abi_call3!(
                        crate::platform::rel(0x8067_DCF0),
                        this,
                        player,
                        heights.as_mut_ptr()
                    );
                    if result & 0xFF != 0 {
                        mask |= result;
                        riders |= 1u32.wrapping_shl(slot);
                    }
                }
            }
        }
    }

    if flag_obj.unk_3ee() == 0xFF {
        mask |= 2;
    } else if abi_call1!(crate::platform::rel(0x8067_E500), this) != 0 {
        mask |= 2;
    }

    if flag_obj.unk_3ef() == 0 {
        mask |= 4;
    } else if flag_obj.unk_3f1() == 0 {
        if platform::read_i32(0x8042_9CA0) < 2 {
            let probe = abi_call1!(crate::platform::rel(0x8067_DC50), this) as usize;
            let index = flag_obj.unk_3ef();
            if index < 7 {
                if platform::read_u16(crate::platform::rel(0x807C_9610) + (index as usize - 1) * 2) as u32
                    == DaPlBase::at(probe as usize).powerup()
                {
                    mask |= 4;
                }
            } else {
                let vtable = platform::read_u32(probe + DAcPy::OFFSET_VPTR) as usize;
                if abi_call1!(ptr_at(vtable + vslot::DA_PL_BASE_GET_UNK_1070), probe) != 0 {
                    mask |= 4;
                }
            }
        } else {
            for slot in 0..4u32 {
                let player = abi_call1!(0x8005_F900, slot);
                if player != 0
                    && crate::game::layouts::RecDaFlagObjExecuteStateIfSwichMoveBlock::at(crate::platform::rel(0x807C_960E)).unk_0(flag_obj.unk_3ef() as usize) as u32
                        == DaPlBase::at(player as usize).powerup()
                {
                    mask |= 4;
                }
            }
        }
    } else {
        let wanted = flag_obj.unk_3f1().wrapping_sub(1);
        if platform::read_i32(0x8042_9CA0) < 2 {
            let probe = abi_call1!(crate::platform::rel(0x8067_DC50), this) as usize;
            if flag_obj.unk_3ef() < 7 {
                let vtable = platform::read_u32(probe + DAcPy::OFFSET_VPTR) as usize;
                let info = abi_call1!(ptr_at(vtable + 0x6C), probe) as usize;
                // observed 0x8067E844/0x8067E84C: `lbz` + `extsb` + `cmp`, so the
                // byte is compared as a signed char against the zero-extended
                // `+0x3F1 - 1`.
                if wanted as i32 == platform::read_u8(info) as i8 as i32
                    && platform::read_u16(
                        crate::platform::rel(0x807C_9610)
                            + (flag_obj.unk_3ef() as usize - 1) * 2,
                    ) as u32
                        == DaPlBase::at(probe as usize).powerup()
                {
                    mask |= 4;
                }
            } else {
                let vtable = platform::read_u32(probe + DAcPy::OFFSET_VPTR) as usize;
                if abi_call1!(ptr_at(vtable + vslot::DA_PL_BASE_GET_UNK_1070), probe) != 0 {
                    mask |= 4;
                }
            }
        } else {
            for slot in 0..4u32 {
                let player = abi_call1!(0x8005_F900, slot);
                if player != 0 {
                    let vtable = platform::read_u32(player as usize + DAcPy::OFFSET_VPTR) as usize;
                    let info = abi_call1!(ptr_at(vtable + 0x6C), player) as usize;
                    // observed 0x8067E7BC/0x8067E7C0: `lbz` + `extsb` + `cmp`.
                    if wanted as i32 == platform::read_u8(info) as i8 as i32
                        && crate::game::layouts::RecDaFlagObjExecuteStateIfSwichMoveBlock::at(crate::platform::rel(0x807C_960E)).unk_0(flag_obj.unk_3ef() as usize) as u32
                            == DaPlBase::at(player as usize).powerup()
                    {
                        mask |= 4;
                    }
                }
            }
        }
    }

    if flag_obj.unk_3f0() == 0 {
        mask |= 8;
    } else if mask & 1 != 0 {
        for slot in 0..4u32 {
            if riders & 1u32.wrapping_shl(slot) != 0 {
                let player = abi_call1!(0x8005_F900, slot);
                if player != 0 {
                    let result = abi_call3!(
                        crate::platform::rel(0x8067_DD60),
                        this,
                        player,
                        flag_obj.unk_3f0()
                    );
                    mask = (mask | result) & 0xFF;
                }
            }
        }
    }

    mask &= 0xFF;
    let flags = flag_obj.unk_3e0();
    let layer = (flags >> 4) & 0xF;
    let table = platform::read_u32(0x8042_A078) as usize;
    let first = flag_obj.unk_3d0() & SSelectionRecordS::at(table).unk_0();
    let second = flag_obj.unk_3d4() & SSelectionRecordS::at(table as usize).hi();

    if mask == 0x0F {
        let mut done = false;
        if flags & 1 == 0 {
            if first == 0 && second == 0 {
                call_u32x9(
                    0x800E_41C0,
                    table as u32,
                    flag_obj.unk_3ec() as u32,
                    0,
                    1,
                    0,
                    0,
                    0,
                    0,
                    0,
                );
                done = true;
            }
        } else if first != 0 || second != 0 {
            call_u32x9(
                0x800E_41C0,
                table as u32,
                flag_obj.unk_3ec() as u32,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            );
            done = true;
        }
        if layer == 0 && done {
            abi_call1!(0x8016_2510, this);
        }
    } else if layer == 2 {
        if flags & 1 == 0 {
            if first != 0 || second != 0 {
                call_u32x9(
                    0x800E_41C0,
                    table as u32,
                    flag_obj.unk_3ec() as u32,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                );
            }
        } else if first == 0 && second == 0 {
            call_u32x9(
                0x800E_41C0,
                table as u32,
                flag_obj.unk_3ec() as u32,
                0,
                1,
                0,
                0,
                0,
                0,
                0,
            );
        }
    }
}

/// Republished the two controller-mask words and, when they change, forwards
/// the per-channel extension id through `0x800E41C0`.
///
/// # Original
/// - Ghidra: `FUN_8067e160` at `0x8067E160` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067e160_FUN_8067e160.c`
///
/// # Arguments
/// * `this` - pad owner; source masks `+0x3D0`/`+0x3D4`, published words
///   `+0x3D8`/`+0x3DC`, flags `+0x3E0`, channel/extension bytes
///   `+0x3EC..+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3D8`/`+0x3DC`, may call `0x800E41C0`, and calls `0x80162510`
/// when the `+0x3E0 >> 4` nibble is clear.
///
/// # Safety
/// `this` must be live through `+0x3F0` and `0x8042A078` must hold the
/// two-word pad state table.
///
/// # Confidence
/// medium - the control flow, all offsets and all call targets are literal and
/// the `0x802DD1EC(0, 1, byte)` call is the `__ashldi3`-style 64-bit shift the
/// main.dol export at `0x802DD1EC` computes, so the mask is `1 << (+0x3EC & 63)`
/// split into its high/low words. `0x800B2EE0(4)` is a random number below 4
/// that picks one of the four `+0x3ED..+0x3F0` bytes. The source accumulator
/// `r7` is never set here (there is no `li` for it in the raw words): when all
/// four bytes are `0xFF` it still holds what `0x80161460` left in it, the high
/// word of the old random state times the multiplier.
/// `0x802DCD70`/`0x802DCDBC` are the `_savegpr`/`_restgpr` helpers and are not
/// emitted; `this` is the incoming `r3` that Ghidra lost behind them.
pub unsafe fn da_flag_obj_execute_state_rand_swich_move(this: usize) {
    let flag_obj = DaFlagObj::at(this);
    let table = platform::read_u32(0x8042_A078) as usize;
    let first = SSelectionRecordS::at(table).unk_0();
    let second = SSelectionRecordS::at(table as usize).hi();
    let new_low = flag_obj.unk_3d0() & first;
    let new_high = flag_obj.unk_3d4() & second;
    let half_select = (flag_obj.unk_3e0() >> 4) & 0xF;

    // observed: `0x802DD1EC(0, 1, n)` is the 64-bit `1 << (n & 63)`.
    let bit = 1u64 << (flag_obj.unk_3ec() & 0x3F);
    let low = bit as u32;
    let high = (bit >> 32) as u32;

    if second & low == 0 && first & high == 0 {
        flag_obj.set_unk_3dc(new_high);
        flag_obj.set_unk_3d8(new_low);
    } else if flag_obj.unk_3dc() != new_high
        || flag_obj.unk_3d8() != new_low
    {
        flag_obj.set_unk_3dc(new_high);
        flag_obj.set_unk_3d8(new_low);

        // `0x8016146C`: the `r7` that the random call leaves behind.
        let random_state = platform::read_u32(0x8042_9F44);
        let multiplier = platform::read_u32(0x8042_9448);
        let kind = abi_call1!(0x800B_2EE0, 4);
        let ext = [
            flag_obj.unk_3ed() as u32,
            flag_obj.unk_3ee() as u32,
            flag_obj.unk_3ef() as u32,
            flag_obj.unk_3f0() as u32,
        ];
        let mut channel = ((u64::from(random_state) * u64::from(multiplier)) >> 32) as u32;
        for candidate in ext {
            if candidate != 0xFF {
                channel = candidate;
            }
        }
        let by_kind = match kind {
            1 => ext[1],
            2 => ext[2],
            3 => ext[3],
            _ => ext[0],
        };
        if by_kind != 0xFF {
            channel = by_kind;
        }

        // `0x8067E284`/`0x8067E2AC`: the table pointer is loaded again after the random call.
        if flag_obj.unk_3e0() & 1 == 0 {
            platform::call7(0x800E_41C0, platform::read_u32(0x8042_A078), channel & 0xFF, 0, 1, 0, 0, 0);
        } else {
            platform::call7(0x800E_41C0, platform::read_u32(0x8042_A078), channel & 0xFF, 0, 0, 0, 0, 0);
        }

        if half_select == 0 {
            abi_call1!(0x8016_2510, this as u32);
        }
    }
}


/// Releases an actor object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8067F350` at `0x8067F350` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067f350_FUN_8067f350.c`
///
/// # Arguments
/// * `actor` - actor pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`destruct_and_free_when_flagged_8067d140`].
pub unsafe fn flag_obj_release_actor(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Kills the actor when no player carries the same variant byte.
///
/// # Original
/// - Ghidra: `FUN_8067ecc0` at `0x8067ECC0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ecc0_FUN_8067ecc0.c`
///
/// # Arguments
/// * `this` - actor killed through `0x80064D10(this, 0)` on mismatch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the word at `0x80429CA0`; when it is `1` the masked player from
/// [`flag_obj_find_player_by_mask`] is compared, otherwise player slots `0..3` are scanned
/// through `0x8005F900`. May call `0x80064D10`.
///
/// # Safety
/// `this` and every resolved player must be live.
///
/// # Confidence
/// high - the mode split, the four-slot scan and both kill calls are literal.
pub unsafe fn flag_obj_kill_if_no_matching_player(this: usize) {
    let variant = DActor::at(this).unk_349();
    if platform::read_u32(0x8042_9CA0) == 1 {
        let player = crate::platform::in_frame(crate::platform::rel(0x8067_DC50u32), || flag_obj_find_player_by_mask());
        if variant != DActor::at(player as usize).unk_349() {
            abi_call2!(0x8006_4D10, this, 0);
        }
    } else {
        let mut found = false;
        for index in 0..4u32 {
            let player = abi_call1!(0x8005_F900, index) as usize;
            if player != 0 && variant == DActor::at(player as usize).unk_349() {
                found = true;
            }
        }
        if !found {
            abi_call2!(0x8006_4D10, this, 0);
        }
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8067f470` at `0x8067F470` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f470_FUN_8067f470.c`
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
/// - Ghidra: `FUN_8067f470` at `0x8067F470` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f470_FUN_8067f470.c`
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
pub unsafe fn call_interface_slot_18_8067f470(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067f4a0` at `0x8067F4A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f4a0_FUN_8067f4a0.c`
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
/// - Ghidra: `FUN_8067f4a0` at `0x8067F4A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f4a0_FUN_8067f4a0.c`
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
pub unsafe fn call_interface_slot_24_8067f4a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Finds the first player whose character bit is set in the global mask.
///
/// Walks player slots `0` through `3`, resolving each through `0x8005F900` and
/// asking virtual slot `0x6C` of the player's `+0x60` vtable for a byte pointer.
/// The first player whose bit is set in the mask byte at `0x80429CA8` is
/// returned; when none matches, slot `0` is resolved and returned.
///
/// # Original
/// - Ghidra: `FUN_8067dc50` at `0x8067DC50` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067dc50_FUN_8067dc50.c`
///
/// # Arguments
/// None; the player table and the mask are global.
///
/// # Returns
/// A player object in `r3`.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// medium - the loop bound, the mask test and the virtual slot are literal; the
/// slot's meaning (character id) is inferred.
pub unsafe fn flag_obj_find_player_by_mask() -> usize {
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player == 0 {
            continue;
        }

        // unknown: slot 0x6C of the player vtable returns a byte pointer.
        let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
        let handle = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
        let id = platform::read_u8(handle);

        // observed: `slw r0,1,id` masks the shift count to five bits, so the
        // Rust shift uses `id & 31` rather than panicking on a large id.
        if (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << (id & 31))) != 0 {
            return player;
        }
    }
    abi_call1!(0x8005_F900, 0) as usize
}

/// Answers a three-way mode query about an actor's `+0x1EC` sub-object.
///
/// Mode `1` returns `8` when `0x80070CB0(actor+0x1EC)` is non-zero; mode `2`
/// returns `8` when it is zero; mode `3` returns `8` when
/// `0x80056CF0(actor, 0x33)` is non-zero. Every other mode returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8067dd60` at `0x8067DD60` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067dd60_FUN_8067dd60.c`
///
/// # Arguments
/// * `_this` - unused receiver; the raw stream never reads `r3`.
/// * `actor` - object probed at `+0x1EC` (and passed to the mode-3 query).
/// * `mode` - query selector `1`, `2` or `3`.
///
/// # Returns
/// `8` or `0` in `r3`.
///
/// # Side effects
/// One external call on the selected path; no writes.
///
/// # Safety
/// `actor` must be a live object.
///
/// # Confidence
/// medium - all three arms and the return values are literal; the meaning of `8`
/// and of the two probes is not described by this REL.
pub unsafe fn flag_obj_query_mode_1ec(_this: usize, actor: usize, mode: i32) -> u32 {
    if mode == 1 {
        if abi_call1!(0x8007_0CB0, actor + DActor::OFFSET_BC) != 0 {
            return 8;
        }
    } else if mode == 2 {
        if abi_call1!(0x8007_0CB0, actor + DActor::OFFSET_BC) == 0 {
            return 8;
        }
    } else if mode == 3 && abi_call2!(0x8005_6CF0, actor, 0x33) != 0 {
        return 8;
    }
    0
}

/// Tests whether an actor's `(x, y)` lies inside an axis-aligned box.
///
/// The box is five floats: `{left, top, width, height}` read from `box + 0`,
/// `+4`, `+8`, `+0xC`. The object is accepted when
/// `left <= x <= left + width` and `top - height <= y <= top`, where `x`/`y`
/// come from the actor's `+0xAC`/`+0xB0`. A null object or a null-free miss
/// returns `0`; `r3` (the first argument) is never read.
///
/// # Original
/// - Ghidra: `FUN_8067dcf0` at `0x8067DCF0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067dcf0_FUN_8067dcf0.c`
///
/// # Arguments
/// * `_owner` - unused first argument.
/// * `object` - tested actor, or null; position `+0xAC`/`+0xB0`.
/// * `bounds` - four floats `{left, top, width, height}`.
///
/// # Returns
/// `1` when the point is inside the box, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `bounds` must point to four readable floats; `object` is null-tested.
///
/// # Confidence
/// high - the null test, four `fcmpo` pairs and both constant returns are
/// literal. `observed:` Ghidra prints the y inequalities reversed
/// (`top <= y` and `y <= top - height`); the raw words are
/// `fcmpo cr0,f2,f0` + `cror 2,1,2` at `0x8067DD30` and `fcmpo cr0,f0,f1` +
/// `cror 2,1,2` at `0x8067DD3C`, i.e. `box[1] >= y` and `y >= box[1] - box[3]`.
pub unsafe fn flag_obj_point_in_box(_owner: usize, object: usize, bounds: usize) -> u32 {
    let flag_bounds = SFlagBoundsS::at(bounds);
    let base_actor = DBaseActor::at(object);
    if object != 0 {
        let x = base_actor.pos().x();
        let y = base_actor.pos().y();
        let left = flag_bounds.unk_0();
        let top = flag_bounds.unk_4();
        let right = left + flag_bounds.unk_8();
        let bottom = top - flag_bounds.unk_c();
        if left <= x && x <= right && y <= top && bottom <= y {
            return 1;
        }
    }
    0
}
