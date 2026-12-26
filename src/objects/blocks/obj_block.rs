//! `daEnObjBlock_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{BlockContactRecord, BlockItemRequest};
use crate::game::layouts::{ActUnk80ad3c10};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnBlockMain, DaEnObjBlock};
use crate::game::layouts::{DaEnObjBlockHolder, DaPlBase};


// --- 136c.2 `0x80AD47E0` carrier acquire and switch --------------------------

/// Acquires the `0x1E9` carrier record and enters the carrier state.
///
/// [`W154_FN_80037060`] scans the `0x1E9` registry for the record whose
/// `(word >> 4) & 0xF` matches `+0x71C`, writes `+0x6BC` and the three
/// `+0x700..+0x708` offsets, and answers `1` on success. On success the actor
/// enters `0x80B76630`; on failure nothing changes.
///
/// # Original
/// - Ghidra: `FUN_80ad47e0` at `0x80AD47E0` (80 bytes)
/// - Symbol: `daEnObjBlock_c::executeState_SerchRailID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad47e0_FUN_80ad47e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x71C` the record selector and
///   `+0x6F4..+0x6FC` the reference position the helper subtracts.
///
/// # Side effects
/// May write `+0x6BC`, `+0x700..+0x708` and dispatch one BSS state object.
///
/// # Safety
/// The `0x1E9` registry must be initialised.
///
/// # Confidence
/// medium - the guard and the state word are literal; `0x80037060` has no
/// export row, so its `0x1E9` scan is decoded from the `main.dol` image and the
/// role of the matched record is inferred from the caller family.
pub unsafe fn execute_state_serch_rail_id_80ad47e0(this: usize) {
    if call1(W154_FN_80037060, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B76630));
    }
}

// --- 136c.3 `0x80AD4850` carrier acquire, `0x1C0` variant --------------------

/// Acquires the `0x1C0` carrier record and enters the carrier state.
///
/// The same shape as [`execute_state_serch_rail_id_80ad47e0`], but the scan helper is
/// [`W154_FN_80037110`]: it matches `word >> 24` against `+0x71C`, writes
/// `+0x6BC`, `+0x70C` and `+0x720`, and answers `1` on success.
///
/// # Original
/// - Ghidra: `FUN_80ad4850` at `0x80AD4850` (80 bytes)
/// - Symbol: `daEnObjBlock_c::executeState_SerchObjPolID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4850_FUN_80ad4850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x71C` the record selector.
///
/// # Side effects
/// May write `+0x6BC`, `+0x70C`, `+0x720` and dispatch one BSS state object.
///
/// # Safety
/// The `0x1C0` registry must be initialised.
///
/// # Confidence
/// medium - the guard and the state word are literal; `0x80037110` is decoded
/// from the `main.dol` image and the record role is inferred from the caller.
pub unsafe fn execute_state_serch_obj_pol_id_80ad4850(this: usize) {
    if call1(W154_FN_80037110, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B76630));
    }
}

// --- 136c.4 `0x80AD48C0` carrier mode dispatch -------------------------------

/// Runs one of the two carrier steps selected by `+0x84C`.
///
/// Mode `4` runs [`enter_popped`] (the `+0x664/+0x662` kill gate); every other
/// value runs [`handle_obj_block_contact_80ad3d50`] (the bubble step). `0x80021780` validates the
/// actor afterwards.
///
/// # Original
/// - Ghidra: `FUN_80ad48c0` at `0x80AD48C0` (72 bytes)
/// - Symbol: `daEnObjBlock_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad48c0_FUN_80ad48c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x84C` the mode word.
///
/// # Side effects
/// Whichever step runs plus the post-step validator.
///
/// # Safety
/// The actor must be fully constructed; both callees are already translated.
///
/// # Confidence
/// high - the `== 4` select, both call targets and the shared tail are literal.
pub unsafe fn execute_state_wait_80ad48c0(this: usize) {
    if DaEnObjBlock::at(this).state_phase() == 4 {
        crate::platform::in_frame(crate::platform::rel(0x80AD_4000u32), || enter_popped(this));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80AD_3D50u32), || handle_obj_block_contact_80ad3d50(this));
    }
    call1(W133_FN_80021780, this as u32);
}


/// Deleting-destructor forwarder of the `0x4C30` container at `0x80AD4DC0`.
///
/// # Original
/// - Ghidra: `FUN_80ad4dc0` at `0x80AD4DC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4dc0_FUN_80ad4dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and may call the heap release `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, the base-destructor call and the flag test are literal.
pub unsafe fn destroy_80ad4dc0(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN65_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80AD4EE0`.
///
/// # Original
/// - Ghidra: `FUN_80ad4ee0` at `0x80AD4EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4ee0_FUN_80ad4ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn call_interface_slot_18_80ad4ee0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80AD4F10`.
///
/// # Original
/// - Ghidra: `FUN_80ad4f10` at `0x80AD4F10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4f10_FUN_80ad4f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical literal reshuffle; target role unknown.
pub unsafe fn call_interface_slot_24_80ad4f10(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Bubble actor step: contact classification, animation switch and hit record.
///
/// # Original
/// - Ghidra: `FUN_80ad3d50` at `0x80AD3D50` (688 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad3d50_FUN_80ad3d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the bubble actor; `+0x84C`/`+0x854` are the collision pair,
///   `+0x68D/+0x694` the record bytes, `+0x81C` the collision box.
///
/// # Side effects
/// Raises the `8.0`-radius contact effect and the `+0x81C` collision layer,
/// selects one of the two `0x80352AF4`/`0x80352B34` animation tokens by class,
/// then submits the 24-byte record at `+0xAC..+0x71C` to `0x80022600`.
///
/// # Safety
/// The `+0x60` vtable, the `+0x394` owner object and the three `main.dol`
/// managers must be live.
///
/// # Confidence
/// high - the class test, the two animation tokens and the record layout are
/// literal; the `main.dol` pointers are operands only.
pub unsafe fn handle_obj_block_contact_80ad3d50(this: usize) {
    if w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B76630)) >= 0 {
        return;
    }
    let class = call1(W129_FN_800212C0, this as u32) & 0xFF;
    if class == 0 {
        return;
    }

    if DaEnObjBlock::at(this).state_phase() == 2 && DaEnObjBlock::at(this).sub_state() == 0 {
        if DaEnBlockMain::at(this).hit_mask() & 8 != 0 || class == 3 {
            // 0x80AD3DD0: the deciding-contact arm. `0x80087F40` reads this
            // 14-byte record directly (see
            // `work/ghidra/main-gb/export/80087f40_FUN_80087f40.c`: two floats
            // at +0, three bytes at +8..+0xB and a `u16` at +0xC), so the
            // whole structure is built here rather than passed as loose
            // arguments.
            let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 16]);
            let base = record.as_mut_ptr() as usize;
            write_f32(base, DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(W129_DAT_80B30920)));
            BlockContactRecord::at(base).set_unk_4(DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(W129_DAT_80B30920)));
            platform::write_u8(base + 8, DaEnBlockMain::at(this).move_dir());
            platform::write_u8(base + 9, 1);
            platform::write_u8(base + 10, 1);
            platform::write_u8(base + 11, DaEnBlockMain::at(this).hit_player());
            platform::write_u16(base + 12, 0);
            call2(
                W129_FN_80087F40,
                platform::read_u32(W129_PTR_80429E18),
                base as u32,
            );
            call5(
                W129_FN_800D0470,
                platform::read_u32(W129_PTR_80429FC8),
                (this + DaEnObjBlock::OFFSET_COLLISION_BOX) as u32,
                platform::read_u8(
                    platform::read_u32(W129_PTR_8042A1C8) as usize + 0x120E,
                ) as u32,
                3,
                DaEnObjBlock::at(this).contact_state(),
            );
            call1(W129_FN_8007F950, (this + 0x534) as u32);
            call2(W129_FN_80064D10, this as u32, 1);
            return;
        }
        DaEnObjBlock::at(this).set_sub_state(0x11);
    }

    ActUnk80ad3c10::at(this).set_unk_b4(DBaseActor::at(this).pos().z() + read_f32(crate::platform::rel(W129_DAT_80B30930)));

    if class == 1 {
        let vtable = platform::read_u32(this + DBase::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            W129_TOKEN_80352AF4,
        );
        DaEnBlockMain::at(this).set_foot_flags(2);
        DaEnBlockMain::at(this).set_unk_689(0);
    } else if class == 2 {
        let vtable = platform::read_u32(this + DBase::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            W129_TOKEN_80352B34,
        );
        DaEnBlockMain::at(this).set_foot_flags(1);
        DaEnBlockMain::at(this).set_unk_689(1);
    }

    let mut keep = call1(crate::platform::rel(W129_FN_80AD4220), this as u32) != 0;
    if DaEnObjBlock::at(this).state_phase() == 2 && DaEnObjBlock::at(this).sub_state() == 0x11 {
        keep = false;
    }
    if keep {
        call5(
            W129_FN_800D0470,
            platform::read_u32(W129_PTR_80429FC8),
            (this + DaEnObjBlock::OFFSET_COLLISION_BOX) as u32,
            platform::read_u8(platform::read_u32(W129_PTR_8042A1C8) as usize + 0x120E) as u32,
            0,
            DaEnObjBlock::at(this).contact_state(),
        );
    }

    call1(crate::platform::rel(W129_FN_80AD42B0), this as u32);

    // 0x80AD3F60: the 24-byte collision record.
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 6]);
    let base = record.as_mut_ptr() as usize;
    write_f32(base, DBaseActor::at(this).pos().x());
    BlockContactRecord::at(base).set_unk_4(DBaseActor::at(this).pos().y());
    BlockContactRecord::at(base).set_unk_8(DBaseActor::at(this).pos().z());
    BlockContactRecord::at(base).set_unk_c(DaEnBlockMain::at(this).hit_player());
    BlockContactRecord::at(base).set_unk_10(DaEnObjBlock::at(this).sub_state());
    BlockContactRecord::at(base).set_unk_14(0);
    let flag = DaEnObjBlock::at(this).raised_flag() != 0 && DaEnBlockMain::at(this).unk_689() == 0;
    BlockContactRecord::at(base).set_unk_15(flag as u8);
    BlockContactRecord::at(base).set_unk_16(0);
    if DaEnObjBlock::at(this).record_selector() != 0 {
        BlockContactRecord::at(base).set_unk_16((DaEnObjBlock::at(this).link_count() as u8).wrapping_add(1));
    }
    call2(W129_FN_80022600, this as u32, base as u32);
}

/// Water-surface state predicate of the `0x854`-state actor.
///
/// # Original
/// - Ghidra: `FUN_80ad4220` at `0x80AD4220` (136 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad4220_FUN_80ad4220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x854` is its state word and `+0x81C` the queried
///   object.
///
/// # Returns
/// `1` unless the query in state `10` returns a value outside `{2, 3}`.
///
/// # Side effects
/// In state `10`, writes `0x10` when the query returns `3` and `1` when it
/// returns `2`.
///
/// # Safety
/// The manager at `0x8042A0D0` and the `+0x81C` object must be live.
///
/// # Confidence
/// high - the state guard, the two-entry window and both writes are literal.
pub unsafe fn advance_obj_block_substate_80ad4220(this: usize) -> u32 {
    if DaEnObjBlock::at(this).sub_state() != 10 {
        return 1;
    }
    let result = call4(
        W130_FN_800E76A0,
        platform::read_u32(W130_PTR_EXT_8042A0D0),
        (this + DaEnObjBlock::OFFSET_COLLISION_BOX) as u32,
        0,
        0,
    );
    if result == 2 || result == 3 {
        DaEnObjBlock::at(this).set_sub_state(if result == 3 { 0x10 } else { 1 });
        1
    } else {
        0
    }
}

/// Rail position copy of the `0x4C30` container actor.
///
/// # Original
/// - Ghidra: `FUN_80ad3ce0` at `0x80AD3CE0` (108 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad3ce0_FUN_80ad3ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x840` is the rail offset, `+0x728` the rail object
///   and `+0x61C` the ground height.
///
/// # Side effects
/// Sets the rail offset, samples the rail into `+0xAC`/`+0xB0`, and subtracts
/// `5.0` from the height before adding `+0x61C`.
///
/// # Safety
/// The `+0x728` rail must be live.
///
/// # Confidence
/// high - the offset call, the sample and the two stores are literal.
pub unsafe fn sample_rail_position(this: usize) {
    call2_f64(
        W130_FN_800C1510,
        DaEnObjBlock::at(this).rail_offset() as f64,
        (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32,
    );
    call1(W130_FN_800C1230, (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(W130_FN_800C12B0, sample.as_mut_ptr() as u32, (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32);
    DBaseActor::at(this).pos().set_x(f32::from_bits(sample[0]));
    ActUnk80ad3c10::at(this).set_unk_b0((f32::from_bits(sample[1]) - read_f32(crate::platform::rel(W130_DAT_80B30948))) + DaEnObjBlock::at(this).bias_y());
}

/// State callback of the `+0x854` machine: rewrites the position z and the
/// four flags, then dispatches one of four state tokens.
///
/// # Original
/// - Ghidra: `FUN_80ad4420` at `0x80AD4420` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4420_FUN_80ad4420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x834` is the source z, `+0x675..+0x678` the four
///   flags, `+0x84C` the state phase and `+0x854` the sub-state index.
/// - `mode`: incoming `r4`; only the sub-state `10` arm reads it.
///
/// # Side effects
/// Copies `+0x834` into `+0xB4`, clears the four flags, dispatches through
/// `+0x60` slot `+0xD4`, and on the default arm writes `+0x84C = 3`,
/// `+0x6A0 = 50`, the six pad callbacks and the masked `+0x604` word.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - every branch and store is literal; `+0x84C`/`+0x854` roles are
/// inferred from the compared values and the six function-pointer stores.
pub unsafe fn dispatch_obj_block_state_80ad4420(this: usize, mode: i32) {
    // 0x80AD4440: the store order is fixed: z first, then the four bytes.
    ActUnk80ad3c10::at(this).set_unk_b4(DaEnObjBlock::at(this).source_z());
    platform::write_u8(this + DaEnBlockMain::OFFSET_FOOT_HANDLED, 0);
    DaEnObjBlock::at(this).set_unk_676(0);
    DaEnObjBlock::at(this).set_unk_677(0);
    DaEnObjBlock::at(this).set_unk_678(0);

    if DaEnObjBlock::at(this).state_phase() == 2 && DaEnObjBlock::at(this).sub_state() == 0 {
        w130_state_call(this, W131_TOKEN_80353970);
        return;
    }

    call1(crate::platform::rel(W131_FN_80AD42E0), this as u32);

    match DaEnObjBlock::at(this).sub_state() {
        // 0x80AD44B8: leave state 17.
        17 => {
            w130_state_call(this, crate::platform::rel(W131_TOKEN_80B76630));
            DaEnObjBlock::at(this).set_sub_state(0);
            return;
        }
        // 0x80AD44F0 / 0x80AD4510: state 10 branches on `mode`.
        10 => {
            if mode == 1 {
                w130_state_call(this, W131_TOKEN_80352B74);
            } else {
                w130_state_call(this, crate::platform::rel(W131_TOKEN_80B76630));
            }
            return;
        }
        _ => {}
    }

    // 0x80AD451C: default arm.
    w130_state_call(this, crate::platform::rel(W131_TOKEN_80B76670));
    let flags = DaEnObjBlock::at(this).flags();
    DaEnObjBlock::at(this).set_state_phase(3);
    DaEnObjBlock::at(this).set_unk_6a0(50);
    DaEnObjBlock::at(this).set_unk_6d0(W131_FN_80021140);
    DaEnObjBlock::at(this).set_unk_6d4(W131_FN_80021150);
    DaEnObjBlock::at(this).set_unk_6d8(W131_FN_80021160);
    DaEnObjBlock::at(this).set_unk_574(W131_FN_80021140);
    DaEnObjBlock::at(this).set_unk_578(W131_FN_80021150);
    DaEnObjBlock::at(this).set_unk_57c(W131_FN_80021160);
    // 0x80AD4544 `rlwinm. r0,r0,0,22,22`: bit 22 selects which bit is cleared.
    if flags & 0x200 != 0 {
        DaEnObjBlock::at(this).set_flags(flags & !0x200);
    } else {
        DaEnObjBlock::at(this).set_flags(flags & !0x80);
    }
}

/// Reports (or clears) a contact-pad record for the `+0x854` state callback.
///
/// # Original
/// - Ghidra: `FUN_80ad42e0` at `0x80AD42E0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad42e0_FUN_80ad42e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` the report position, `+0x694` a byte
///   kind, `+0x854` the pad state word, `+0x858`/`+0x689` the raised-arm gate,
///   `+0x718`/`+0x71C` a count pair and `+0x848`/`+0x850` two state words.
///
/// # Side effects
/// Writes the 23-byte record and passes it to `0x80022780` or `0x800226D0`;
/// returns without writing anything when `0x80022770` reports "no hit".
///
/// # Safety
/// The actor must be a live pad owner for the two record sinks.
///
/// # Confidence
/// medium - the record layout, the two-arm gate and the state-2/4 override are
/// literal; the meaning of the flag/count bytes is inferred.
pub unsafe fn create_block_item_80ad42e0(this: usize) {
    if call2(
        W132_FN_80022770,
        this as u32,
        DaEnObjBlock::at(this).sub_state(),
    ) as u8
        != 0
    {
        return;
    }

    let pad = call1(W132_FN_80022390, this as u32);
    let raised_state = DaEnObjBlock::at(this).raised_flag();
    let mut flag = raised_state != 0;

    let mut record = crate::platform::GuestLocal::new( [0u8; 24]);
    let base = record.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(this).pos().x().to_bits());
    let y = DBaseActor::at(this).pos().y();
    BlockItemRequest::at(base).set_unk_8(DBaseActor::at(this).pos().z().to_bits());
    BlockItemRequest::at(base).set_unk_c(DaEnBlockMain::at(this).hit_player());
    // observed 0x80AD4348: the record's `+0x10` word is the pad state at
    // `+0x854` (re-read after `0x80022390`), not the `+0x858` gate word.
    BlockItemRequest::at(base).set_unk_10(DaEnObjBlock::at(this).sub_state());
    BlockItemRequest::at(base).set_unk_14(0);

    let mut reported_y = y;
    if raised_state != 0 && DaEnBlockMain::at(this).unk_689() == 0 {
        BlockItemRequest::at(base).set_unk_15(1);
        reported_y += read_f32(crate::platform::rel(W132_DAT_80B3094C));
        flag = false;
    } else {
        BlockItemRequest::at(base).set_unk_15(0);
    }
    BlockItemRequest::at(base).set_unk_4(reported_y.to_bits());

    BlockItemRequest::at(base).set_unk_16(0);
    if DaEnObjBlock::at(this).record_selector() != 0 {
        let count = DaEnObjBlock::at(this).link_count() as u8;
        BlockItemRequest::at(base).set_unk_16(count.wrapping_add(1));
    }

    if DaEnObjBlock::at(this).contact_mode() == 1 || pad != 0 {
        flag = true;
    }
    let state = DaEnObjBlock::at(this).contact_state();
    if state == 2 || state == 4 {
        flag = false;
    }

    if flag {
        call4(W132_FN_80022780, this as u32, base as u32, pad, 0);
    } else {
        call3(W132_FN_800226D0, this as u32, base as u32, pad);
    }
}

/// Seeds and commits the three-key value track at `+0x728`.
///
/// # Original
/// - Ghidra: `FUN_80ad3c10` at `0x80AD3C10` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad3c10_FUN_80ad3c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC`/`+0xB0` seed the base pair, `+0x728` is the
///   track.
///
/// # Side effects
/// Sets the base pair with a `0.0` first value, pushes the keys `4.0` and
/// `-4.0` (both from `amp = 16.0`) and commits the track.
///
/// # Safety
/// The track at `+0x728` must be a live value-track object.
///
/// # Confidence
/// high - the amplitude, the scale, the bias and both key values are literal;
/// `fmuls` takes its third operand from bits 21-25, which is what makes the two
/// keys `4.0` and `-4.0` rather than `4.0` and `4.0 * 0.0`.
pub unsafe fn seed_track(this: usize) {
    let amp = read_f32(crate::platform::rel(W134_DAT_80B3093C));
    let zero = read_f32(crate::platform::rel(W134_DAT_80B3092C));

    let mut pair = crate::platform::GuestLocal::new( [DBaseActor::at(this).pos().x(), DBaseActor::at(this).pos().y()]);
    let _ = call5_f64(
        W134_FN_800C10F0,
        zero as f64,
        (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32,
        pair.as_mut_ptr() as u32,
        0,
        0,
    );

    let scale = read_f32(crate::platform::rel(W134_DAT_80B30940));
    let bias = read_f32(crate::platform::rel(W134_DAT_80B30944));
    let mut key = crate::platform::GuestLocal::new( [amp * scale - bias, zero]);
    let _ = call3(
        W134_FN_800C1560,
        (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32,
        key.as_mut_ptr() as u32,
        1,
    );
    key[0] = bias + (-amp) * scale;
    let _ = call3(
        W134_FN_800C1560,
        (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32,
        key.as_mut_ptr() as u32,
        2,
    );
    let _ = call1(W134_FN_800C1580, (this + DaEnObjBlock::OFFSET_RAIL_TRACK) as u32);
}

/// State transition while `+0x84C` is `0` or `2`.
///
/// # Original
/// - Ghidra: `FUN_80ad42b0` at `0x80AD42B0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad42b0_FUN_80ad42b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x84C` is the gate word, `+0x854` the transition
///   record and `+0x694` the signed mode byte.
///
/// # Side effects
/// Tail-branches to `0x80022100` with `r3 = this`, `r4 = this + 0x854` and
/// `r5 = (i8)*(u8*)(this+0x694)`.
///
/// # Safety
/// The actor and its transition record must be live.
///
/// # Confidence
/// high - the two signed compares and the three call arguments are literal.
pub unsafe fn advance_record_state_if_phase_0_or_2_80ad42b0(this: usize) {
    let mode = DaEnObjBlock::at(this).state_phase();
    // observed: `beq` accepts 0, the second `cmpwi` accepts 2, `bnelr` rejects
    // every other value.
    if mode != 0 && mode != 2 {
        return;
    }

    let byte = DaEnBlockMain::at(this).hit_player() as i8 as i32 as u32;
    let _ = crate::ui::hud::advance_transition_record_state_80022100(this as u32, this + DaEnObjBlock::OFFSET_SUB_STATE, byte);
}

// --- 130b.4 `0x80AD4000` `+0x664/+0x662` kill gate ---------------------------

/// One-shot transition that turns the bubble actor into its "popped" state.
///
/// The gate requires the `+0x664` timer to be zero, the `+0x662` counter to be
/// non-zero and `+0x68C` to be clear. The body then enters `0x80352AF4`, writes
/// the five short timing/flag fields, unregisters the collision area and the
/// `+0x534` list, re-anchors the `+0x814` record to the current cell, writes
/// the `+0x698` position record, pokes the current player with id `0x273`, and
/// submits both the 24-byte actor record and the effect record.
///
/// # Original
/// - Ghidra: `FUN_80ad4000` at `0x80AD4000` (532 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4000_FUN_80ad4000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the bubble actor; `+0x664`/`+0x662` gate words, `+0x68C` guard,
///   `+0x694` spawn id, `+0x718`/`+0x71C` link pair, `+0x81C` effect record.
///
/// # Side effects
/// Writes the five gate fields, the `+0x698` record, the 24-byte stack record
/// and one effect request; may dispatch one player interface call.
///
/// # Safety
/// `this` and the `0x80429DD0`/`0x80429FC8`/`0x8042A1C8` globals must be live.
///
/// # Confidence
/// high - the gate, the five stores, both record writes and the `0x273` player
/// call are literal; the `+0x6A8` y is negated after the `16.0` add.
pub unsafe fn enter_popped(this: usize) {
    if DaEnObjBlock::at(this).pop_timer() != 0 {
        return;
    }
    if DaEnObjBlock::at(this).pop_counter() == 0 {
        return;
    }
    if DaEnObjBlock::at(this).unk_68c() != 0 {
        return;
    }

    switch_state(this, 0x8035_2AF4);
    DaEnBlockMain::at(this).set_foot_flags(2);
    DaEnBlockMain::at(this).set_move_dir(2);
    DaEnBlockMain::at(this).set_unk_689(0);
    DaEnObjBlock::at(this).set_pop_timer(0x10);
    DaEnObjBlock::at(this).set_state_phase(3);

    call1(0x8008_C380, (this + DActor::OFFSET_CC) as u32);
    call1(0x8007_F900, (this + 0x534) as u32);

    w148_relink(DAT_80429DD0, this + DaEnObjBlock::OFFSET_CELL_LINK);
    call2(
        0x8001_4820,
        call2(
            0x8007_8520,
            DaEnObjBlock::at(this).cell_link(),
            0,
        ),
        (this + 0x698) as u32,
    );

    DaEnObjBlock::at(this).set_unk_6a0(50);
    DaEnObjBlock::at(this).set_unk_6a4(DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(0x80B3_0920)));
    DaEnObjBlock::at(this).set_unk_6a8(-(DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(0x80B3_093C))));

    if DaEnBlockMain::at(this).hit_player() as i8 != -1 {
        // observed 0x80AD4114..0x80AD4134: r3 = the `extsb`'d byte
        // (`daPyMng_c::getCtrlPlayer(int)`).
        let player = platform::call1(
            0x8005_FB90,
            DaEnBlockMain::at(this).hit_player() as i8 as i32 as u32,
        ) as usize;
        if player != 0 {
            call4(
                0x8005_7EE0,
                player as u32,
                0x273,
                if DaPlBase::at(player).powerup() == 3 {
                    1
                } else {
                    0
                },
                0,
            );
        }
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 6]);
    let base = record.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(this).pos().x().to_bits());
    BlockItemRequest::at(base).set_unk_4(DBaseActor::at(this).pos().y().to_bits());
    BlockItemRequest::at(base).set_unk_8(DBaseActor::at(this).pos().z().to_bits());
    BlockItemRequest::at(base).set_unk_c(DaEnBlockMain::at(this).hit_player());
    BlockItemRequest::at(base).set_unk_10(DaEnObjBlock::at(this).sub_state());
    BlockItemRequest::at(base).set_unk_14(0);
    BlockItemRequest::at(base).set_unk_15((DaEnObjBlock::at(this).raised_flag() != 0) as u8);
    if DaEnObjBlock::at(this).record_selector() != 0 {
        BlockItemRequest::at(base).set_unk_16((DaEnObjBlock::at(this).link_count().wrapping_add(1)) as u8);
    } else {
        BlockItemRequest::at(base).set_unk_16(0);
    }
    call2(0x8002_2600, this as u32, base as u32);

    call5(
        0x800D_0470,
        platform::read_u32(0x8042_9FC8),
        (this + DaEnObjBlock::OFFSET_COLLISION_BOX) as u32,
        platform::read_u8(
            (platform::read_u32(DAT_8042A1C8) as usize).wrapping_add(0x120E),
        ) as u32,
        0,
        DaEnObjBlock::at(this).contact_state(),
    );
}

// --- 136b.3 `0x80AD45E0` carrier/rail offset commit --------------------------

/// Commits the holder-relative carrier offset into the actor position.
///
/// Both the `+0x71C` gate word and the `+0x6BC` holder id must be non-zero.
/// [`FN_80162D00`] resolves the id; when it fails, [`FN_80162510`] marks the
/// actor and the body keeps using the null holder, so a live handle is an
/// invariant. The holder position `+0xAC/+0xB0/+0xB4` plus the `+0x700..+0x708`
/// offset forms `x/y/z`; `+0xAC` becomes `x + +0x618`, `+0xB0` becomes
/// `y + +0x61C`, `+0xB4` becomes the constant `500.0`, `+0x83C` the y delta
/// against the previous commit, and `+0x830` becomes `z + +0x620`.
///
/// # Original
/// - Ghidra: `FUN_80ad45e0` at `0x80AD45E0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad45e0_FUN_80ad45e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `obj_door_obake` carrier; `+0x6BC` the holder id, `+0x700`..
///   `+0x708` the holder-relative offset, `+0x618`/`+0x61C`/`+0x620` the
///   per-axis bias, `+0x828`/`+0x82C`/`+0x830` the last committed point.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0xB4`, `+0x828`, `+0x82C`, `+0x830` and `+0x83C`.
///
/// # Safety
/// The holder id must resolve to a live object; the three scratch vectors the
/// compiler spilled at `r1+0x08`/`r1+0x14` are dead and are not modelled.
///
/// # Confidence
/// high - the gate, the lookup argument, all seven stores and `500.0` are
/// literal. The Ghidra export drops the `+0x620` term of the last store; the
/// raw stream at `0x80AD4674` (`fadds f3,f4,f3`) and `0x80AD46A4` keeps it.
pub unsafe fn commit_holder_offset(this: usize) {
    if DaEnObjBlock::at(this).record_selector() == 0 || DaEnObjBlock::at(this).holder_id() == 0 {
        return;
    }
    let holder = call1(FN_80162D00, DaEnObjBlock::at(this).holder_id()) as usize;
    if holder == 0 {
        call1(FN_80162510, this as u32);
    }

    let hx = DBaseActor::at(holder).pos().x();
    let hy = DBaseActor::at(holder).pos().y();
    let hz = DBaseActor::at(holder).pos().z();

    let x = hx + DaEnObjBlock::at(this).holder_offset_x();
    let y = hy + DaEnObjBlock::at(this).holder_offset_y();
    let z = hz + DaEnObjBlock::at(this).holder_offset_z();

    DBaseActor::at(this).pos().set_x(x + DaEnObjBlock::at(this).bias_x());
    ActUnk80ad3c10::at(this).set_unk_b0(y + DaEnObjBlock::at(this).bias_y());
    DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W154_F32_80B30924)));
    DaEnObjBlock::at(this).set_y_delta(DaEnObjBlock::at(this).last_point_y() - y);
    DaEnObjBlock::at(this).set_last_point_x(x);
    DaEnObjBlock::at(this).set_last_point_y(y);
    DaEnObjBlock::at(this).set_last_point_z(z + DaEnObjBlock::at(this).bias_z());
}

// --- 136b.7 `0x80AD46C0` carrier/rail frame step -----------------------------

/// Advances the carrier frame: either the height wrap or the direct y step.
///
/// The `+0x71C`/`+0x6BC` gates and the [`FN_80162D00`] / [`FN_80162510`]
/// holder resolution are shared with [`commit_holder_offset`]. The holder's `+0x524`
/// offset is the per-frame step. When `+0x720` is zero, `+0x81C + step` is
/// wrapped by `0x80101AA0` into the camera height window, `+0xAC` takes the
/// result, `+0xB0` becomes `+0x820 + +0x61C` and `+0x838` the frame delta
/// against the saved x. Otherwise `+0x838` is cleared and `+0xB0` becomes
/// `+0x61C + +0x820 + step`; x is untouched.
///
/// # Original
/// - Ghidra: `FUN_80ad46c0` at `0x80AD46C0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad46c0_FUN_80ad46c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier; `+0x524` on the holder is the step, `+0x720` the arm
///   selector, `+0x81C`/`+0x820` the per-axis offsets, `+0x838` the delta.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0x838`.
///
/// # Safety
/// The holder must resolve; the height-wrap helper needs the stage camera
/// window that `main.dol` maintains.
///
/// # Confidence
/// high - both arms, the one float constant and the widened wrap call are
/// literal.
pub unsafe fn advance_frame(this: usize) {
    if DaEnObjBlock::at(this).record_selector() == 0 || DaEnObjBlock::at(this).holder_id() == 0 {
        return;
    }
    let holder = call1(FN_80162D00, DaEnObjBlock::at(this).holder_id()) as usize;
    if holder == 0 {
        call1(FN_80162510, this as u32);
    }
    let step = DaEnObjBlockHolder::at(holder).unk_524();

    if DaEnObjBlock::at(this).arm_selector() == 0 {
        let previous = DBaseActor::at(this).pos().x();
        // observed: `fadds` then `bl` then `frsp`/`stfs`; the helper takes and
        // returns an `f64`, so the single add is widened and rounded back.
        let wrapped = call1_f64_ret_f64(
            FN_80101AA0,
            (DaEnObjBlock::at(this).collision_box() + step) as f64,
        ) as f32;
        DBaseActor::at(this).pos().set_x(wrapped);
        ActUnk80ad3c10::at(this).set_unk_b0(DaEnObjBlock::at(this).frame_offset_y() + DaEnObjBlock::at(this).bias_y());
        DaEnObjBlock::at(this).set_frame_delta_x(wrapped - previous);
    } else {
        DaEnObjBlock::at(this).set_frame_delta_x(read_f32(crate::platform::rel(W154_F32_80B3092C)));
        ActUnk80ad3c10::at(this).set_unk_b0(DaEnObjBlock::at(this).bias_y() + DaEnObjBlock::at(this).frame_offset_y() + step);
    }
}
