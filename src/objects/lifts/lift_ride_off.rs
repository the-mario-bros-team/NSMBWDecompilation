//! `daLiftRideOff_c`: 47 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806d5290Flag, ActUnk806d5290Id, ActUnk806d5290Node, ActUnk806d5290Record, ActUnk806d5290Slot, ActUnk806d5290Weight};
use crate::game::layouts::{ActUnk806d5680};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaLiftRideOff};
use crate::game::layouts::{DaLiftRideOffChain, DaLiftRideOffNode, DaLiftRideOffPanel, DaLiftRideOffRecord, DaLiftRideOffSlot};
use crate::game::layouts::{DaLiftRideOffItem};


/// Switches state when a rider joins the chain.
///
/// # Original
/// - Ghidra: `FUN_806d6e90` at `0x806D6E90` (88 bytes)
/// - Symbol: `daLiftRideOff_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6e90_FUN_806d6e90.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, then switches to `0x8082D7D0` when
/// [`check_ride_off_record_children_806d6890`] reports a rider.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the prolog, the gate and the state object are literal.
pub unsafe fn execute_state_wait_806d6e90(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    if check_ride_off_record_children_806d6890(actor) != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D7D0));
    }
}

/// Rising-count state: redraws the panel and switches when the count grows.
///
/// # Original
/// - Ghidra: `FUN_806d6f20` at `0x806D6F20` (128 bytes)
/// - Symbol: `daLiftRideOff_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6f20_FUN_806d6f20.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; previous count `+0xF0A`, cached count
///   `+0xF0B`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, recomputes the count with
/// [`sum_ride_off_rider_load_806d6b70`], redraws through `0x806D6680`, switches to `0x8082D810` when
/// the count increased, and caches the new count byte.
///
/// # Safety
/// `actor` must be live and the number panel constructed.
///
/// # Confidence
/// medium - the comparison and the three stores are literal; the redraw callee
/// `0x806D6680` is only identifiable as the panel updater from its `+0xF0B`
/// read.
pub unsafe fn execute_state_move_806d6f20(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    let count = crate::platform::in_frame(crate::platform::rel(0x806D_6B70u32), || sum_ride_off_rider_load_806d6b70(actor));
    let previous = DaLiftRideOff::at(actor).previous_count();
    abi_call2!(crate::platform::rel(0x806D_6680), actor, count);
    if (previous as u32) < count {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D810));
    }
    DaLiftRideOff::at(actor).set_cached_count(count as u8);
}

/// Falling-count state: redraws the panel and switches when the count drops.
///
/// # Original
/// - Ghidra: `FUN_806d6fd0` at `0x806D6FD0` (128 bytes)
/// - Symbol: `daLiftRideOff_c::executeState_Stop()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6fd0_FUN_806d6fd0.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; previous count `+0xF0A`, cached count
///   `+0xF0B`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the frame prolog `0x8006CD40`, recomputes the count with
/// [`sum_ride_off_rider_load_806d6b70`], redraws through `0x806D6680`, switches to `0x8082D7D0` when
/// `count <= previous`, and caches the new count byte.
///
/// # Safety
/// `actor` must be live and the number panel constructed.
///
/// # Confidence
/// medium - identical to [`execute_state_move_806d6f20`] except for the sense of the
/// comparison and the target state; both are literal.
pub unsafe fn execute_state_stop(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);
    let count = crate::platform::call1(crate::platform::rel(0x806D_6B70usize), actor as u32);
    let previous = DaLiftRideOff::at(actor).previous_count();
    abi_call2!(crate::platform::rel(0x806D_6680), actor, count);
    if count <= previous as u32 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_D7D0),
        );
    }
    DaLiftRideOff::at(actor).set_cached_count(count as u8);
}


/// Loads the `lift_number_ship` model, ridden mark, number pane and warning
/// animation.
///
/// # Original
/// `FUN_806D5680`, `0x806D5680`, 392 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d5680_FUN_806d5680.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D4`, resource `+0x3F0`, model
///   `+0x3F4`, clip `+0x434`, animation `+0x46C`, warning animation `+0x498`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_number_ship_807fb0bc` from
/// `s_g3d_lift_number_ship_brres_807fb0a0`, binds the model with priority
/// `0x12B`, adds the `ridden` pointer at `0x807CB6A8`, binds the
/// `s_lift_number_807fb0d0` animation, and binds the `s_warning_807fb0e0`
/// animation into `+0x498`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - all strings, offsets and five binding calls are explicit.
pub unsafe fn load_ride_off_resources_806d5680(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_B0BCu32),
        crate::platform::rel(0x807F_B0A0u32)
    );
    DaLiftRideOff::at(actor).set_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftRideOff::OFFSET_RESOURCE, crate::platform::rel(0x807F_B0BCu32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F4,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x12B,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);

    let mark = abi_call2!(
        0x8023_A0B0,
        actor + DaLiftRideOff::OFFSET_RESOURCE,
        platform::read_u32(crate::platform::rel(0x807C_B6A8))
    );
    let mut model_source = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_source = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + DaLiftRideOff::OFFSET_CLIP_BLOCK,
        model_source.as_mut_ptr() as u32,
        mark_source.as_mut_ptr() as u32,
        actor + 0x3D4,
        0
    );

    let number = abi_call2!(0x8023_A200, actor + DaLiftRideOff::OFFSET_RESOURCE, crate::platform::rel(0x807F_B0D0u32));
    // observed: `local_30 = number`, `local_2c = model`, `local_28 = mark`;
    // the overlapping pointers therefore expose [model, mark] and
    // [number, model, mark].
    let mut number_source = crate::platform::GuestLocal::new( [model, mark]);
    let mut number_record = crate::platform::GuestLocal::new( [number, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + DaLiftRideOff::OFFSET_NUMBER_ANIMATION,
        number_source.as_mut_ptr() as u32,
        number_record.as_mut_ptr() as u32,
        actor + 0x3D4,
        0,
        1
    );
    let mut number_slot = crate::platform::GuestLocal::new( [number]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaLiftRideOff::OFFSET_NUMBER_ANIMATION,
        actor + 0x3F4,
        number_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x3F4, 0x18, (actor + DaLiftRideOff::OFFSET_NUMBER_ANIMATION) as u32);

    let warning = abi_call2!(0x8023_A190, actor + DaLiftRideOff::OFFSET_RESOURCE, crate::platform::rel(0x807F_B0E0u32));
    let mut warning_binding = crate::platform::GuestLocal::new( [model]);
    let mut warning_source = crate::platform::GuestLocal::new( [warning]);
    abi_call6!(
        0x8016_5C30,
        actor + DaLiftRideOff::OFFSET_WARNING_CLIP,
        warning_binding.as_mut_ptr() as u32,
        warning_source.as_mut_ptr() as u32,
        actor + 0x3D4,
        0,
        1
    );
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}

/// Allocates and constructs the `0xF10`-byte number-panel lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d5290` at `0x806D5290` (276 bytes)
/// - Symbol: `daLiftRideOff_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5290_FUN_806d5290.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806d5290(void)`.
///
/// # Returns
/// The new object, or `0` when the `0xF10`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, installs the vtable
/// `0x807FB0E8` at `+0x60`, initialises the model holders at `+0x3D4`,
/// `+0x3F4` and `+0x434`/`+0x478`/`+0x4A4`, builds the nine-element `0x5C`-byte
/// motion array at `+0xBB4` through `0x802DC9A0`, and stores the self pointer
/// at `+0xEF4`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store and call argument is explicit. The class
/// identity is `// unknown:`; the `0xF10` size and the field layout come from
/// the sibling `0x5C`-stride actor at `0x806F0140`.
pub unsafe fn class_init_806d5290() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xF10) as usize;
    if actor != 0 {
        // observed: the export prints `func_0x80066fc0()` with no argument;
        // r3 still holds the new object, which is what the sibling
        // constructors in this file pass.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_B0E8));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        DaLiftRideOff::at(actor).set_resource(0);
        abi_call1!(0x8016_9CD0, actor + 0x3F4);
        abi_call1!(0x8016_8D10, actor + DaLiftRideOff::OFFSET_CLIP_BLOCK);
        DaLiftRideOff::at(actor).set_clip_block(crate::platform::rel(0x807E_3E98));
        DaLiftRideOff::at(actor).set_number_animation(0x8032_95D8);
        DaLiftRideOff::at(actor).set_unk_470(0);
        DaLiftRideOff::at(actor).set_unk_474(0);
        abi_call1!(0x8016_A5E0, actor + 0x478);
        DaLiftRideOff::at(actor).set_number_animation(0x8032_9548);
        DaLiftRideOff::at(actor).set_unk_494(0);
        DaLiftRideOff::at(actor).set_warning_clip(0x8032_95D8);
        DaLiftRideOff::at(actor).set_unk_49c(0);
        DaLiftRideOff::at(actor).set_unk_4a0(0);
        abi_call1!(0x8016_A5E0, actor + 0x4A4);
        DaLiftRideOff::at(actor).set_warning_clip(0x8032_9518);
        DaLiftRideOff::at(actor).set_unk_4c0(0);
        // observed: nine 0x5C-byte records built by the main.dol array helper.
        abi_call5!(
            0x802D_C9A0,
            actor + 0xBB4,
            0x800D_B450,
            crate::platform::rel(0x8069_48F0u32),
            0x5C,
            9
        );
        DaLiftRideOff::at(actor).set_unk_ef0(crate::platform::rel(0x807F_B1C8));
        DaLiftRideOff::at(actor).set_self_pointer(actor as u32);
    }
    actor
}

/// Clears both digit indices of one three-byte digit record.
///
/// # Original
/// - Ghidra: `FUN_806d53f0` at `0x806D53F0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d53f0_FUN_806d53f0.c`
///
/// # Arguments
/// * `record` - three-byte digit record at `+0x784 + index * 3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xFF` to both index bytes; the timer byte is untouched.
///
/// # Safety
/// `record` must be writable for two bytes.
///
/// # Confidence
/// high - two literal byte stores.
pub unsafe fn set_bytes_0_and_1_to_ff_806d53f0(record: usize) {
    ActUnk806d5290Record::at(record).set_unk_0(0xFF);
    DaLiftRideOffRecord::at(record).set_unk_1(0xFF);
}

/// Arms one digit record with a target index.
///
/// # Original
/// - Ghidra: `FUN_806d5400` at `0x806D5400` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5400_FUN_806d5400.c`
///
/// # Arguments
/// * `record` - three-byte digit record.
/// * `index` - value written to both index bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `index` to the current and previous index bytes and clears the timer.
///
/// # Safety
/// `record` must be writable for three bytes.
///
/// # Confidence
/// high - three literal byte stores.
pub unsafe fn init_record_with_index_806d5400(record: usize, index: u8) {
    ActUnk806d5290Record::at(record).set_unk_0(index);
    DaLiftRideOffRecord::at(record).set_unk_1(index);
    DaLiftRideOffRecord::at(record).set_unk_2(0);
}

/// Tests whether a digit record still has a valid current index.
///
/// # Original
/// - Ghidra: `FUN_806d5420` at `0x806D5420` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5420_FUN_806d5420.c`
///
/// # Arguments
/// * `record` - three-byte digit record.
///
/// # Returns
/// 1 when the current index is below 8; otherwise `1` when the
/// previous index is below 8, else 0.
///
/// # Side effects
/// None.
///
/// # Safety
/// `record` must be readable for two bytes.
///
/// # Confidence
/// high - the comparison and the arithmetic shift are literal.
pub unsafe fn check_ride_off_digit_806d5420(record: usize) -> u32 {
    if ActUnk806d5290Record::at(record).unk_0() < 8 {
        return 1;
    }
    // observed 0x806D543C: `rlwinm r3,r0,1,31,31` returns 1 when record[1] < 8
    // (sign bit rotated into bit 0), not 0xFFFF_FFFF.
    (((DaLiftRideOffRecord::at(record).unk_1() as i32 - 8) as u32) >> 31)
}

/// Advances one digit record by one frame.
///
/// # Original
/// - Ghidra: `FUN_806d5450` at `0x806D5450` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5450_FUN_806d5450.c`
///
/// # Arguments
/// * `record` - three-byte digit record.
/// * `panels` - base of the eight `0x58`-byte flat panels at `+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the timer byte is zero, hides the panel at the current index (or
/// both panels when the indices differ), then moves the current index up and
/// the previous index down. The timer is armed to 4 and decremented once.
///
/// # Safety
/// `record` must be writable and `panels` must hold eight live panel objects.
///
/// # Confidence
/// medium - all offsets, the `0x58` stride and the index arithmetic are
/// literal; `0x800D81D0` is an unprototyped panel setter and the first
/// [`check_ride_off_digit_806d5420`] call omits its argument in the export.
pub unsafe fn advance_ride_off_digit_806d5450(record: usize, panels: usize) {
    if check_ride_off_digit_806d5420(record) != 0 {
        if DaLiftRideOffRecord::at(record).unk_2() == 0 {
            let current = ActUnk806d5290Record::at(record).unk_0() as usize;
            let previous = DaLiftRideOffRecord::at(record).unk_1() as usize;
            let step = platform::read_f32(crate::platform::rel(0x807C_B684));
            if current == previous {
                call_f32_u32(0x800D_81D0, step, (panels + current * 0x58) as u32);
            } else {
                if current < 8 {
                    call_f32_u32(0x800D_81D0, step, (panels + current * 0x58) as u32);
                }
                if previous < 8 {
                    call_f32_u32(0x800D_81D0, step, (panels + previous * 0x58) as u32);
                }
            }
            if ActUnk806d5290Record::at(record).unk_0() < 8 {
                ActUnk806d5290Record::at(record).set_unk_0(ActUnk806d5290Record::at(record).unk_0() + 1);
            }
            if DaLiftRideOffRecord::at(record).unk_1() < 8 {
                DaLiftRideOffRecord::at(record).set_unk_1(DaLiftRideOffRecord::at(record).unk_1() - 1);
            }
            DaLiftRideOffRecord::at(record).set_unk_2(4);
        }
        DaLiftRideOffRecord::at(record).set_unk_2(DaLiftRideOffRecord::at(record).unk_2() - 1);
    }
}

/// Clears one eight-byte ridden slot.
///
/// # Original
/// - Ghidra: `FUN_806d5540` at `0x806D5540` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5540_FUN_806d5540.c`
///
/// # Arguments
/// * `slot` - eight-byte record at `+0x7B4 + index * 8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the u32 id and the one-byte counter at `+4`.
///
/// # Safety
/// `slot` must be writable for five bytes.
///
/// # Confidence
/// high - the two literal stores are explicit.
pub unsafe fn clear_word_0_and_byte_4_806d5540(slot: usize) {
    ActUnk806d5290Slot::at(slot).set_unk_0(0);
    DaLiftRideOffSlot::at(slot).set_unk_4(0);
}

/// Ages one ridden slot by one frame.
///
/// # Original
/// - Ghidra: `FUN_806d5550` at `0x806D5550` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5550_FUN_806d5550.c`
///
/// # Arguments
/// * `slot` - eight-byte ridden record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the signed counter at `+4` when it is non-zero.
///
/// # Safety
/// `slot` must be writable.
///
/// # Confidence
/// high - the guard and the single decrement are literal.
pub unsafe fn age_ride_off_slot_806d5550(slot: usize) {
    if DaLiftRideOffSlot::at(slot).unk_4() != 0 {
        DaLiftRideOffSlot::at(slot).set_unk_4(DaLiftRideOffSlot::at(slot).unk_4() - 1);
    }
}

/// Claims one ridden slot with a 30-frame life.
///
/// # Original
/// - Ghidra: `FUN_806d5570` at `0x806D5570` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5570_FUN_806d5570.c`
///
/// # Arguments
/// * `slot` - eight-byte ridden record.
/// * `id` - owner/actor id stored in the first word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `id` and arms the counter to `0x1E` (30 frames).
///
/// # Safety
/// `slot` must be writable for five bytes.
///
/// # Confidence
/// high - the two stores are literal.
pub unsafe fn claim_ride_off_slot_806d5570(slot: usize, id: u32) {
    ActUnk806d5290Slot::at(slot).set_unk_0(id);
    DaLiftRideOffSlot::at(slot).set_unk_4(0x1E);
}

/// Reports whether a ridden slot has expired.
///
/// # Original
/// - Ghidra: `FUN_806d5580` at `0x806D5580` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5580_FUN_806d5580.c`
///
/// # Arguments
/// * `slot` - eight-byte ridden record.
///
/// # Returns
/// 1 when the counter byte at `+4` is non-zero, else 0.
///
/// # Side effects
/// None.
///
/// # Safety
/// `slot` must be readable.
///
/// # Confidence
/// high - the negate-and-shift is the compiler's `byte != 0` test.
pub unsafe fn is_field_4_nonzero_806d5580(slot: usize) -> u32 {
    let counter = DaLiftRideOffSlot::at(slot).unk_4() as u32;
    // observed: `-(uint)b >> 31`, i.e. the sign bit of `-b`.
    (0u32.wrapping_sub(counter)) >> 31
}

/// Writes the current transform of the actor into its `+0x3F4` model holder.
///
/// # Original
/// - Ghidra: `FUN_806d58b0` at `0x806D58B0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d58b0_FUN_806d58b0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `+0x7C` matrix from the position at `+0xAC` and the three angle
/// halfwords at `+0x100..+0x104` (only the Z angle is copied out), then
/// rebinds the model transform and the snapshot at `+0xDC`.
///
/// # Safety
/// `actor` must be live and the model holder at `+0x3F4` initialised.
///
/// # Confidence
/// high - every call and offset matches the `kazan_rock` transform writer in
/// this file; the float arguments are single precision.
pub unsafe fn update_ride_off_transform_806d58b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(0x14, [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::at_frame(0xC, [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    // lfs passes even signaling NaNs to the matrix call without quieting them.
    #[cfg(feature = "guest-memory")]
    {
        let xyz = [position[0], position[1], position[2]]
            .map(|v| f64::from_bits(guest_cpu::fp::single_to_double(v.to_bits())));
        crate::platform::call_registers(0x801C_0BD0, &[(actor + DBaseActor::OFFSET_MATRIX) as u32], &xyz)
            .expect("guest call failed");
    }
    #[cfg(not(feature = "guest-memory"))]
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: only the third angle halfword is copied to the local.
    let mut angle_z = crate::platform::GuestLocal::at_frame(8, [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + 0x3F4, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F4, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F4, 0);
}

/// Builds a panel animation from a name table entry.
///
/// Binds the animation named by `0x807CB6A8[index]` to the clip at `+0x434`,
/// then applies the two float parameters to the transform pair at
/// `+0x3F4`/`+0x434`.
///
/// # Original
/// - Ghidra: `FUN_806d5810` at `0x806D5810` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5810_FUN_806d5810.c`
///
/// # Arguments
/// * `first` - first float parameter; Ghidra prints the incoming `f1` as an
///   eight-byte `param_1` because of the paired-single spill.
/// * `second` - second float parameter (`f2`).
/// * `actor` - live number-panel actor (Ghidra's `param_3`).
/// * `index` - entry in the pointer table at `0x807CB6A8`.
/// * `blend` - fourth argument of the `0x801651F0` clip binder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates one animation object, stores it in the `0x434` clip block and
/// updates the `+0x3F4` model transform.
///
/// # Safety
/// `actor` must be live, `index` must be in range for the table, and the
/// animation/model helpers must be available.
///
/// # Confidence
/// medium - the call order, offsets and table base are literal; the role of
/// the two float parameters and of the name table is inferred from the
/// `0x8016xxxx` transform pair.
pub unsafe fn build_ride_off_panel_animation_806d5810(first: f32, second: f32, actor: usize, index: usize, blend: u32) {
    let mut animation = crate::platform::GuestLocal::new( [0u32; 4]);
    animation[0] = abi_call2!(
        0x8023_A0B0,
        actor + DaLiftRideOff::OFFSET_RESOURCE,
        crate::game::layouts::Rel807CB6A8Record::at(crate::platform::rel(0x807C_B6A8)).entry(index)
    );
    // observed: only element 0 of the 16-byte stack block is written.
    abi_call4!(
        0x8016_51F0,
        actor + DaLiftRideOff::OFFSET_CLIP_BLOCK,
        actor + 0x3F4,
        animation.as_mut_ptr() as u32,
        blend
    );
    call_f32_u32x2(
        0x8016_9F80,
        first,
        (actor + 0x3F4) as u32,
        (actor + DaLiftRideOff::OFFSET_CLIP_BLOCK) as u32,
    );
    call_f32_u32(0x8016_80E0, second, (actor + DaLiftRideOff::OFFSET_CLIP_BLOCK) as u32);
}

/// Clears all sixteen digit records.
///
/// # Original
/// - Ghidra: `FUN_806d5bb0` at `0x806D5BB0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5bb0_FUN_806d5bb0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`set_bytes_0_and_1_to_ff_806d53f0`] for each record in `+0x784..+0x7B4` (stride 3).
///
/// # Safety
/// `actor` must own the digit array.
///
/// # Confidence
/// high - the loop bounds and the helper call are literal.
pub unsafe fn clear_ride_off_digit_records_806d5bb0(actor: usize) {
    let mut record = actor + 0x784;
    loop {
        set_bytes_0_and_1_to_ff_806d53f0(record);
        record += 3;
        if record >= actor + 0x7B4 {
            break;
        }
    }
}

/// Advances all sixteen digit records by one frame.
///
/// # Original
/// - Ghidra: `FUN_806d5c00` at `0x806D5C00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5c00_FUN_806d5c00.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`advance_ride_off_digit_806d5450`] for each digit record, passing the flat panel base
/// `+0x4C4`.
///
/// # Safety
/// `actor` must own both arrays.
///
/// # Confidence
/// high - the loop bounds, the stride and the panel base are literal.
pub unsafe fn advance_ride_off_digits_806d5c00(actor: usize) {
    let mut record = actor + 0x784;
    loop {
        crate::platform::in_frame(crate::platform::rel(0x806D_5450u32), || advance_ride_off_digit_806d5450(record, actor + 0x4C4));
        record += 3;
        if record >= actor + 0x7B4 {
            break;
        }
    }
}

/// Arms the first free digit record and plays the roll sound.
///
/// # Original
/// - Ghidra: `FUN_806d5c60` at `0x806D5C60` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5c60_FUN_806d5c60.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
/// * `index` - target digit index written into the first free record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Arms the first record whose current index is still valid and posts sound
/// `0x2AA` at the actor position through `0x8006A4B0`/`0x80198C30`.
///
/// # Safety
/// `actor` must be live and audio initialised.
///
/// # Confidence
/// high - the scan, the helper calls and the sound id are literal; the
/// eight-byte stack buffer is what the export declares.
pub unsafe fn arm_ride_off_digit_806d5c60(actor: usize, index: u8) {
    let mut record = actor + 0x784;
    loop {
        if check_ride_off_digit_806d5420(record) == 0 {
            init_record_with_index_806d5400(record, index);
            break;
        }
        record += 3;
        if record >= actor + 0x7B4 {
            break;
        }
    }

    let sound = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(0x8019_8C30, sound, 0x2AA, position.as_ptr() as u32, 0);
}

/// Clears all 128 ridden slots.
///
/// # Original
/// - Ghidra: `FUN_806d5d00` at `0x806D5D00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5d00_FUN_806d5d00.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`clear_word_0_and_byte_4_806d5540`] for each slot in `+0x7B4..+0xBB4` (stride 8).
///
/// # Safety
/// `actor` must own the slot ring.
///
/// # Confidence
/// high - the loop bounds and stride are literal.
pub unsafe fn clear_ride_off_slots_806d5d00(actor: usize) {
    let mut slot = actor + 0x7B4;
    loop {
        clear_word_0_and_byte_4_806d5540(slot);
        slot += 8;
        if slot >= actor + 0xBB4 {
            break;
        }
    }
}

/// Ages all 128 ridden slots by one frame.
///
/// # Original
/// - Ghidra: `FUN_806d5d50` at `0x806D5D50` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5d50_FUN_806d5d50.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`age_ride_off_slot_806d5550`] for each slot in `+0x7B4..+0xBB4`.
///
/// # Safety
/// `actor` must own the slot ring.
///
/// # Confidence
/// high - the loop bounds and stride are literal.
pub unsafe fn age_ride_off_slots_806d5d50(actor: usize) {
    let mut slot = actor + 0x7B4;
    loop {
        age_ride_off_slot_806d5550(slot);
        slot += 8;
        if slot >= actor + 0xBB4 {
            break;
        }
    }
}

/// Refreshes the ridden slot owned by `id`.
///
/// # Original
/// - Ghidra: `FUN_806d5da0` at `0x806D5DA0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5da0_FUN_806d5da0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
/// * `id` - owner id to look for; 0 matches nothing.
///
/// # Returns
/// 1 when a live slot with that id was refreshed, else 0.
///
/// # Side effects
/// Rearms the matching slot to 30 frames.
///
/// # Safety
/// `actor` must own the slot ring.
///
/// # Confidence
/// high - the list walk, the counter store and both returns are literal.
pub unsafe fn refresh_ride_off_slot_806d5da0(actor: usize, id: u32) -> u32 {
    if id != 0 {
        let mut slot = actor + 0x7B4;
        loop {
            if is_field_4_nonzero_806d5580(slot) != 0 && id == ActUnk806d5290Slot::at(slot as usize).unk_0() {
                DaLiftRideOffSlot::at(slot as usize).set_unk_4(0x1E);
                return 1;
            }
            slot += 8;
            if slot >= actor + 0xBB4 {
                break;
            }
        }
    }
    0
}

/// Claims the first free ridden slot for `id`.
///
/// # Original
/// - Ghidra: `FUN_806d5e30` at `0x806D5E30` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5e30_FUN_806d5e30.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
/// * `id` - owner id to store; 0 matches nothing.
///
/// # Returns
/// 1 when a free slot was claimed, else 0.
///
/// # Side effects
/// Writes the id and arms the counter through [`claim_ride_off_slot_806d5570`].
///
/// # Safety
/// `actor` must own the slot ring.
///
/// # Confidence
/// high - the scan, the helper call and both returns are literal.
pub unsafe fn claim_ride_off_slot_806d5e30(actor: usize, id: u32) -> u32 {
    if id != 0 {
        let mut slot = actor + 0x7B4;
        loop {
            if is_field_4_nonzero_806d5580(slot) == 0 {
                claim_ride_off_slot_806d5570(slot, id);
                return 1;
            }
            slot += 8;
            if slot >= actor + 0xBB4 {
                break;
            }
        }
    }
    0
}

/// Counts the live ridden slots.
///
/// # Original
/// - Ghidra: `FUN_806d5eb0` at `0x806D5EB0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5eb0_FUN_806d5eb0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Number of slots whose counter byte at `+4` is non-zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must own the slot ring.
///
/// # Confidence
/// high - the accumulation loop is literal.
pub unsafe fn count_ride_off_live_slots_806d5eb0(actor: usize) -> i32 {
    let mut count = 0;
    let mut slot = actor + 0x7B4;
    loop {
        if is_field_4_nonzero_806d5580(slot) != 0 {
            count += 1;
        }
        slot += 8;
        if slot >= actor + 0xBB4 {
            break;
        }
    }
    count
}

/// Initialises the nine `0x5C`-byte motion records.
///
/// # Original
/// - Ghidra: `FUN_806d5f20` at `0x806D5F20` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5f20_FUN_806d5f20.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `mr r24,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the actor under construction, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each record at `+0xBB4..+0xEF0`: copies the global colour byte
/// `0x80429D28` to `+0x4A`, sets `+0x45` to 3, runs the `0x800DB530` motion
/// setup with four equal scale floats, and sets `+0x47` to 10 and `+0x3C` to 4.
///
/// # Safety
/// Must run on the target with the actor under construction.
///
/// # Confidence
/// high - the prolog/epilog pair and every store match the sibling actor at
/// `0x806F0140`, which uses the same `0x5C` record layout.
pub unsafe fn init_ride_off_ride_colliders_806d5f20(actor: usize) {
    let mut record = actor + 0xBB4;
    loop {
        let unit = platform::read_f32(crate::platform::rel(0x807C_B688));
        platform::write_u8(record + DaLiftRideOffRecord::OFFSET_UNK_48 + 0x2, platform::read_u8(0x8042_9D28));
        platform::write_u8(record + DaLiftRideOffRecord::OFFSET_UNK_44 + 0x1, 3);
        call_f32x4_u32x2(
            0x800D_B530,
            unit,
            unit,
            unit,
            unit,
            record as u32,
            actor as u32,
        );
        platform::write_u8(record + DaLiftRideOffRecord::OFFSET_UNK_44 + 0x3, 10);
        DaLiftRideOffRecord::at(record as usize).set_unk_3c(f32::from_bits(4));
        record += 0x5C;
        if record >= actor + DaLiftRideOff::OFFSET_UNK_EF0 {
            break;
        }
    }
}

/// Resets the nine `0x5C`-byte motion records.
///
/// # Original
/// - Ghidra: `FUN_806d61c0` at `0x806D61C0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d61c0_FUN_806d61c0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80` for each record in `+0xBB4..+0xEF0`.
///
/// # Safety
/// `actor` must own the motion array.
///
/// # Confidence
/// high - the loop bounds and the helper address are literal.
pub unsafe fn call_800dae80_on_ride_off_records_806d61c0(actor: usize) {
    let mut record = actor + 0xBB4;
    loop {
        abi_call1!(0x800D_AE80, record);
        record += 0x5C;
        if record >= actor + DaLiftRideOff::OFFSET_UNK_EF0 {
            break;
        }
    }
}

/// Runs the virtual teardown of every motion record.
///
/// # Original
/// - Ghidra: `FUN_806d6210` at `0x806D6210` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6210_FUN_806d6210.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0xC` with `this = record` for each record in
/// `+0xBB4..+0xEF0`.
///
/// # Safety
/// Each record must hold a valid vtable.
///
/// # Confidence
/// high - the indirect call and the loop bounds are literal.
pub unsafe fn call_vfunc_0c_on_ride_off_records_806d6210(actor: usize) {
    let mut record = actor + 0xBB4;
    loop {
        vmethod0(record, 0xC);
        record += 0x5C;
        if record >= actor + DaLiftRideOff::OFFSET_UNK_EF0 {
            break;
        }
    }
}

/// Releases the nine `0x5C`-byte motion records.
///
/// # Original
/// - Ghidra: `FUN_806d6270` at `0x806D6270` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6270_FUN_806d6270.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0` for each record in `+0xBB4..+0xEF0`.
///
/// # Safety
/// `actor` must own the motion array.
///
/// # Confidence
/// high - the loop bounds and the helper address are literal.
pub unsafe fn release_ride_off_ride_colliders_806d6270(actor: usize) {
    let mut record = actor + 0xBB4;
    loop {
        abi_call1!(0x800D_AED0, record);
        record += 0x5C;
        if record >= actor + DaLiftRideOff::OFFSET_UNK_EF0 {
            break;
        }
    }
}

/// Tests whether the actor is outside the visible X/Y bounds.
///
/// # Original
/// - Ghidra: `FUN_806d64d0` at `0x806D64D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d64d0_FUN_806d64d0.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// `true` when either `+0xAC` or `+0xB0` lies outside the inclusive range
/// `[0x807CB6FC, 0x807CB700]`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four comparisons and the two bound constants are literal.
pub unsafe fn test_ride_off_out_of_bounds_806d64d0(actor: usize) -> bool {
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    if x < platform::read_f32(crate::platform::rel(0x807C_B6FC)) {
        return true;
    }
    if platform::read_f32(crate::platform::rel(0x807C_B700)) < x {
        return true;
    }
    if y < platform::read_f32(crate::platform::rel(0x807C_B6FC)) {
        return true;
    }
    platform::read_f32(crate::platform::rel(0x807C_B700)) < y
}

/// Drives the two model holders' virtual update slots.
///
/// # Original
/// - Ghidra: `FUN_806d6610` at `0x806D6610` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6610_FUN_806d6610.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0xF04` is set, calls slot `+0x1C` of the `+0x3F4` model holder.
/// When `+0xF05` is set, calls slot `+0x14` of the `+0x498` holder with
/// `this = actor + 0x498`.
///
/// # Safety
/// Both holders must be live when their flag byte is set.
///
/// # Confidence
/// medium - the flags and both slots are literal; the first indirect call is
/// printed without arguments and r3 is assumed to still hold `actor`.
pub unsafe fn update_ride_off_models_806d6610(actor: usize) {
    if DaLiftRideOff::at(actor).model_redraw_flag() != 0 {
        vmethod0(actor + 0x3F4, 0x1C);
    }
    if DaLiftRideOff::at(actor).warning_flag() != 0 {
        vmethod0(actor + DaLiftRideOff::OFFSET_WARNING_CLIP, 0x14);
    }
}

/// Reports whether any motion record has a live child.
///
/// # Original
/// - Ghidra: `FUN_806d6890` at `0x806D6890` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6890_FUN_806d6890.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// 1 when some record's child list contains a node with a non-zero word at
/// `+4`, else 0.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must own the motion array and the child lists must be valid.
///
/// # Confidence
/// high - the nested walk and the two offsets are literal.
pub unsafe fn check_ride_off_record_children_806d6890(actor: usize) -> u32 {
    let mut record = actor + 0xBB4;
    loop {
        let mut node = DaLiftRideOffRecord::at(record as usize).unk_10() as usize;
        while node != 0 {
            if DaLiftRideOffNode::at(node).unk_4() != 0 {
                return 1;
            }
            node = DaLiftRideOffNode::at(node).unk_c() as usize;
        }
        record += 0x5C;
        if record >= actor + DaLiftRideOff::OFFSET_UNK_EF0 {
            break;
        }
    }
    0
}

/// Searches a word array for one id.
///
/// # Original
/// - Ghidra: `FUN_806d68e0` at `0x806D68E0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d68e0_FUN_806d68e0.c`
///
/// # Arguments
/// * `needle` - id to look for; 0 is rejected.
/// * `array` - base of the word array.
/// * `count` - element count; more than `0x7F` is rejected.
///
/// # Returns
/// 1 when the id is present. The two bound failures also return 1 in the C, so
/// 1 does not always mean "found".
///
/// # Side effects
/// None.
///
/// # Safety
/// `array` must be readable for `count` words.
///
/// # Confidence
/// medium - the bounds, the ids and the comparison are literal; only the
/// rounded-up word count of the unrolled loop is folded back into an element
/// loop.
pub unsafe fn contains_ride_off_id_806d68e0(needle: usize, array: usize, count: u32) -> u32 {
    if count > 0x7F {
        return 1;
    }
    if needle == 0 {
        return 1;
    }
    let mut index = 0;
    while index < count {
        if platform::read_u32(array + index as usize * 4) as usize == needle {
            return 1;
        }
        index += 1;
    }
    0
}

/// Runs one frame of the number-panel actor.
///
/// # Original
/// - Ghidra: `FUN_806d6d50` at `0x806D6D50` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6d50_FUN_806d6d50.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Refreshes the holders ([`update_ride_off_models_806d6610`]), runs the score pass
/// `0x806D62C0`, updates the `+0x394` model, and while the actor stays inside
/// the visible bounds refreshes the digit timers, the panel animations, the
/// motion records and the ridden ring. Outside the bounds it posts the
/// deactivate request `0x80064D10(actor, 1)`.
///
/// # Safety
/// `actor` must be live and every holder/sub-object initialised.
///
/// # Confidence
/// medium - the call order and argument is literal, but four callees
/// (`0x806D62C0`, `0x806D6530`, `0x806D65A0`, `0x806D5FB0`) decompile with
/// unrecovered GQR state and are invoked by address without a body.
pub unsafe fn step_ride_off_panel_806d6d50(actor: usize) -> u32 {
    // Rust helpers run inside their own original frame (`in_frame`), as the
    // `bl`s did, so their guest callees see the same stack.
    platform::in_frame(crate::platform::rel(0x806D_6610u32), || update_ride_off_models_806d6610(actor));
    abi_call1!(crate::platform::rel(0x806D_62C0), actor);
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);

    if !platform::in_frame(crate::platform::rel(0x806D_64D0u32), || test_ride_off_out_of_bounds_806d64d0(actor)) {
        abi_call1!(crate::platform::rel(0x806D_6530), actor);
        abi_call1!(crate::platform::rel(0x806D_65A0), actor);
        platform::in_frame(crate::platform::rel(0x806D_5C00u32), || advance_ride_off_digits_806d5c00(actor));
        abi_call1!(crate::platform::rel(0x806D_5A90), actor);
        platform::in_frame(crate::platform::rel(0x806D_58B0u32), || update_ride_off_transform_806d58b0(actor));
        abi_call1!(crate::platform::rel(0x806D_5FB0), actor);
        platform::in_frame(crate::platform::rel(0x806D_6210u32), || call_vfunc_0c_on_ride_off_records_806d6210(actor));
        platform::in_frame(crate::platform::rel(0x806D_5D50u32), || age_ride_off_slots_806d5d50(actor));
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
    }
    1
}

/// Advances the `+0x3F4` model holder.
///
/// # Original
/// - Ghidra: `FUN_806d6e00` at `0x806D6E00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6e00_FUN_806d6e00.c`
///
/// # Arguments
/// * `actor` - live number-panel actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls vtable slot `+0x14` of the `+0x3F4` model holder.
///
/// # Safety
/// The `+0x3F4` holder must be live.
///
/// # Confidence
/// medium - the slot and the constant return are literal; the export prints the
/// indirect call without arguments, so `r3` is assumed to still hold `actor`.
pub unsafe fn call_member_3f4_slot_14_806d6e00(actor: usize) -> u32 {
    vmethod0(actor + 0x3F4, 0x14);
    1
}

/// Sums a per-rider load over the nine motion records and adds the live slot
/// count.
///
/// # Original
/// - Ghidra: `FUN_806d6b70` at `0x806D6B70` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6b70_FUN_806d6b70.c`
///
/// # Arguments
/// * `actor` - number-panel lift actor; nine `0x5C`-stride records from `+0xBB4`
///   to `+0xEF0`, each with a rider chain at `+0x10`.
///
/// # Returns
/// The clamped load accumulator plus [`count_ride_off_live_slots_806d5eb0`]'s live-slot count.
///
/// # Side effects
/// Walks every rider chain with `0x806D6950`, which accumulates into the
/// `0x80`-clamped weight word and fills a 512-byte id list on the stack. Only
/// the weight (the C's `local_218[0]`) is read back here.
///
/// # Safety
/// `actor` must be live and the nine motion records constructed.
///
/// # Confidence
/// medium - the loop bounds, stride and accumulator are literal; the weight/id
/// split inside `0x806D6950` is inferred from its `param_3`/`param_4` use.
pub unsafe fn sum_ride_off_rider_load_806d6b70(actor: usize) -> u32 {
    let mut weight = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut ids = crate::platform::GuestLocal::new( [0u8; 512]);
    let end = actor + DaLiftRideOff::OFFSET_UNK_EF0;
    let mut record = actor + 0xBB4;
    // The id count travels in `r7` (`mr r7,r3` after each call); the weight
    // word at `r1+8` is written only by the callee.
    let mut count = 0u32;

    loop {
        let mut node = DaLiftRideOffRecord::at(record as usize).unk_10() as usize;
        while node != 0 {
            count = abi_call5!(
                crate::platform::rel(0x806D_6950),
                actor,
                DaLiftRideOffNode::at(node).unk_4(),
                weight.as_mut_ptr() as u32,
                ids.as_mut_ptr() as u32,
                count
            );
            node = DaLiftRideOffNode::at(node).unk_c() as usize;
        }
        record += 0x5C;
        if record >= end {
            break;
        }
    }

    weight[0] + crate::platform::in_frame(crate::platform::rel(0x806D_5EB0u32), || count_ride_off_live_slots_806d5eb0(actor)) as u32
}

/// Full destructor of the `0xF10`-byte number-panel lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d7050` at `0x806D7050` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7050_FUN_806d7050.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Destroys the nine `0x5C`-byte motion records at `+0xBB4` through
/// `0x802DCA98`, releases `+0x498`, `+0x46C`, `+0x434`, `+0x3F4` and `+0x3D4`,
/// runs the base destructor `0x800671B0` and frees through `0x80162920`.
///
/// # Safety
/// `actor` must be a live object of the `0xF10` family.
///
/// # Confidence
/// high - every release call, offset and element count is literal. The C's three
/// `param_1 + offset != 0` tests are redundant with the outer null guard and are
/// folded into it.
pub unsafe fn destroy_ride_off_806d7050(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(
            0x802D_CA98,
            actor + 0xBB4,
            crate::platform::rel(0x8069_48F0u32),
            0x5C,
            9
        );
        abi_call2!(
            0x8016_5E70,
            actor + DaLiftRideOff::OFFSET_WARNING_CLIP,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8016_6A70,
            actor + DaLiftRideOff::OFFSET_NUMBER_ANIMATION,
            0xFFFF_FFFF
        );
        if (actor as u32).wrapping_add(0x434) != 0 {
            abi_call2!(0x8016_8D80, actor + DaLiftRideOff::OFFSET_CLIP_BLOCK, 0);
        }
        abi_call2!(0x8016_9D20, actor + 0x3F4, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x3D4, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Releases one lift actor of the `0x5A0`-byte copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806d73f0` at `0x806D73F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d73f0_FUN_806d73f0.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of this family.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_state_object_806d73f0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Initialises the eight `0x58`-byte records at `+0x4C4` for the first panel.
///
/// # Original
/// - Ghidra: `FUN_806d5970` at `0x806D5970` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5970_FUN_806d5970.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `addi r25,r3,0x4C4` right after it is the actor, and the epilogue
///   `bl` passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the panel actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every record from `+0x4C4` up to `+0x784` it writes six floats from
/// `0x807CB6C0..0x807CB6D4`, the seven halfword presets
/// `0x80`/`0x300`/`0x40`/`0x20`/`2`/`8`/`0x80`, and calls `0x80088DD0`.
///
/// # Safety
/// `actor` must be a live panel actor of this family.
///
/// # Confidence
/// medium - all stores are literal; the six constants are float globals loaded
/// through the paired-single prologue, so they are written as `f32` reads.
pub unsafe fn init_ride_off_records_806d5970(actor: usize) {
    let mut record = actor + 0x4C4;
    while record < actor + 0x784 {
        DaLiftRideOffRecord::at(record as usize).set_unk_3c(platform::read_f32(crate::platform::rel(0x807C_B6C0)));
        DaLiftRideOffRecord::at(record as usize).set_unk_40(platform::read_f32(crate::platform::rel(0x807C_B6C4)));
        DaLiftRideOffRecord::at(record as usize).set_unk_44(platform::read_f32(crate::platform::rel(0x807C_B6C8)));
        DaLiftRideOffRecord::at(record as usize).set_unk_48(platform::read_f32(crate::platform::rel(0x807C_B6CC)));
        DaLiftRideOffRecord::at(record as usize).set_unk_4c(platform::read_f32(crate::platform::rel(0x807C_B6D0)));
        DaLiftRideOffRecord::at(record as usize).set_unk_50(platform::read_f32(crate::platform::rel(0x807C_B6D4)));
        DaLiftRideOffRecord::at(record as usize).set_unk_54(0x80);
        DaLiftRideOffRecord::at(record as usize).set_unk_56(0x300);
        DaLiftRideOffRecord::at(record as usize).set_unk_26(0x40);
        DaLiftRideOffRecord::at(record as usize).set_unk_1c(0x20);
        DaLiftRideOffRecord::at(record as usize).set_unk_1e(2);
        DaLiftRideOffRecord::at(record as usize).set_unk_22(8);
        DaLiftRideOffRecord::at(record as usize).set_unk_24(0x80);
        abi_call1!(0x8008_8DD0, record);
        record += 0x58;
    }
}

/// Initialises the eight `0x58`-byte records at `+0x4C4` for the second panel.
///
/// # Original
/// - Ghidra: `FUN_806d5a90` at `0x806D5A90` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5a90_FUN_806d5a90.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `addi r25,r3,0x4C4` right after it is the actor, and the epilogue
///   `bl` passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the panel actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`init_ride_off_records_806d5970`] except that each record is finished with
/// `0x80088E80` instead of `0x80088DD0`.
///
/// # Safety
/// `actor` must be a live panel actor of this family.
///
/// # Confidence
/// medium - the two bodies differ only in the finishing call, which the export
/// prints literally.
pub unsafe fn init_ride_off_panels_806d5a90(actor: usize) {
    let mut record = actor + 0x4C4;
    while record < actor + 0x784 {
        DaLiftRideOffRecord::at(record as usize).set_unk_3c(platform::read_f32(crate::platform::rel(0x807C_B6C0)));
        DaLiftRideOffRecord::at(record as usize).set_unk_40(platform::read_f32(crate::platform::rel(0x807C_B6C4)));
        DaLiftRideOffRecord::at(record as usize).set_unk_44(platform::read_f32(crate::platform::rel(0x807C_B6C8)));
        DaLiftRideOffRecord::at(record as usize).set_unk_48(platform::read_f32(crate::platform::rel(0x807C_B6CC)));
        DaLiftRideOffRecord::at(record as usize).set_unk_4c(platform::read_f32(crate::platform::rel(0x807C_B6D0)));
        DaLiftRideOffRecord::at(record as usize).set_unk_50(platform::read_f32(crate::platform::rel(0x807C_B6D4)));
        DaLiftRideOffRecord::at(record as usize).set_unk_54(0x80);
        DaLiftRideOffRecord::at(record as usize).set_unk_56(0x300);
        DaLiftRideOffRecord::at(record as usize).set_unk_26(0x40);
        DaLiftRideOffRecord::at(record as usize).set_unk_1c(0x20);
        DaLiftRideOffRecord::at(record as usize).set_unk_1e(2);
        DaLiftRideOffRecord::at(record as usize).set_unk_22(8);
        DaLiftRideOffRecord::at(record as usize).set_unk_24(0x80);
        abi_call1!(0x8008_8E80, record);
        record += 0x58;
    }
}

/// Advances the aim/tilt phase and stores the quantised sine.
///
/// # Original
/// - Ghidra: `FUN_806d65a0` at `0x806D65A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d65a0_FUN_806d65a0.c`
///
/// # Arguments
/// * `this` - object with phase `+0xF02` and output `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to the phase halfword and writes
/// `(u16)(i32)(sin(phase/256) * 128.0)` into `+0x104`.
///
/// # Safety
/// `this` must be writable over `+0xF02..+0x106`.
///
/// # Confidence
/// high - straight-line arithmetic with one sin call; the `fctiwz` truncation
/// is written as an `as i32` cast.
pub unsafe fn advance_ride_off_tilt_806d65a0(this: usize) {
    let phase = DaLiftRideOff::at(this).tilt_phase().wrapping_add(0x200);
    DaLiftRideOff::at(this).set_tilt_phase(phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B704)),
    );
    // observed: `fmuls` by 128.0, `fctiwz`, then `lwz` of the low word.
    DBaseActor::at(this).angle().set_z(((sine * platform::read_f32(crate::platform::rel(0x807C_B6BC))) as i32 as u16) as i16);
}

/// Oscillates the base height around `+0xEF8` with amplitude `2.0`.
///
/// # Original
/// - Ghidra: `FUN_806d6530` at `0x806D6530` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6530_FUN_806d6530.c`
///
/// # Arguments
/// * `this` - object with phase `+0xF00`, centre height `+0xEF8` and height
///   output `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x100` from the phase halfword and writes
/// `+0xEF8 + 2.0 * sin(phase/256)` into `+0xB0`.
///
/// # Safety
/// `this` must be writable over `+0xF00..+0xB4`.
///
/// # Confidence
/// high - the same oscillator as [`nice_boat_oscillate_base_height`] on the next slot pair.
pub unsafe fn oscillate_ride_off_height_806d6530(this: usize) {
    let phase = DaLiftRideOff::at(this).bob_phase().wrapping_sub(0x100);
    DaLiftRideOff::at(this).set_bob_phase(phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B704)),
    );
    ActUnk806d5680::at(this).set_unk_b0(DaLiftRideOff::at(this).base_height() + platform::read_f32(crate::platform::rel(0x807C_B6B8)) * sine);
}

/// Runs `0x806D6270` and reports success.
///
/// # Original
/// - Ghidra: `FUN_806d6e30` at `0x806D6E30` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6e30_FUN_806d6e30.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x806D6270(this)`.
///
/// # Safety
/// `this` must be valid for the callee.
///
/// # Confidence
/// high - the call, `li r3,1` and the frame restore are literal.
pub unsafe fn release_ride_off_ride_colliders_thunk_806d6e30(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x806D_6270), this);
    1
}

/// Redraws the number-panel count and flips the `warning` pane when the count
/// crosses the five-rider threshold.
///
/// Lazily seeds the 5-entry sound-id table `0x8082_D840` (`0x2B6..0x2BA`) and its
/// `0x8082_D854` guard byte, restarts the digit animation when the count byte
/// `+0xF0B` changed, clamps the visible count `+0x46C` to five, and switches the
/// `+0x498` warning clip on or off depending on which side of five the old and
/// new counts lie.
///
/// # Original
/// - Ghidra: `FUN_806d6680` at `0x806D_6680` (516 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6680_FUN_806d6680.c`
/// - Raw words: `bl 0x802D_CD74` is the `_savegpr` fragment, so `r3` (`this`) and
///   `r4` (`index`) survive; `cmpl cr0,r4,r27` / `bc 12,2` is the "count
///   unchanged" exit and `cmpli ...,0x5` / `bc 4,0` is the unsigned `< 5` split.
///
/// # Arguments
/// * `this` - live number-panel actor: count byte `+0xF0B`, redraw flag `+0xF04`,
///   warning flag `+0xF05`, position `+0xAC`, string block `+0x3F0/+0x3F4`,
///   warning clip `+0x498` and visible count float `+0x46C`.
/// * `index` - new rider count; ``0x8019_8C30`` sounds are only posted below 5.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x8082_D840` table on first use, restarts the digit animation
/// through [`build_ride_off_panel_animation_806d5810`], posts sounds `0x2B6..0x2BA` or `0x2BB`, updates
/// `+0x46C`, and binds/unbinds the `warning` clip via `0x8016_5FD0`.
///
/// # Safety
/// `this` must be live, `0x8042_9D60` must hold the sound manager, and the
/// `+0x3F4` object must have a valid vtable when the warning clip is bound.
///
/// # Confidence
/// high - every branch, offset, table entry and id is literal; only the
/// `0x8016_5FD0` clip binder and the two `0x8016xxxx` animation calls are
/// unnamed.
pub unsafe fn redraw_ride_off_count_806d6680(this: usize, index: u32) {
    // observed: 0x802D_CD74 / 0x802D_CDC0 are the compiler save/restore
    // fragments, not calls; the incoming r3/r4 are used unchanged.
    if platform::read_u8(crate::platform::rel(0x8082_D854)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_D840), 0x2B6);
        platform::write_u32(crate::platform::rel(0x8082_D844), 0x2B7);
        platform::write_u32(crate::platform::rel(0x8082_D848), 0x2B8);
        platform::write_u32(crate::platform::rel(0x8082_D84C), 0x2B9);
        platform::write_u32(crate::platform::rel(0x8082_D850), 0x2BA);
        platform::write_u8(crate::platform::rel(0x8082_D854), 1);
    }

    let previous = DaLiftRideOff::at(this).cached_count() as u32;
    if index != previous {
        if index < 5 {
            crate::platform::in_frame(crate::platform::rel(0x806D_5810u32), || build_ride_off_panel_animation_806d5810(
                platform::read_f32(crate::platform::rel(0x807C_B6B4)),
                platform::read_f32(crate::platform::rel(0x807C_B6B0)),
                this,
                0,
                1,
            ));
        } else {
            crate::platform::in_frame(crate::platform::rel(0x806D_5810u32), || build_ride_off_panel_animation_806d5810(
                platform::read_f32(crate::platform::rel(0x807C_B6B4)),
                platform::read_f32(crate::platform::rel(0x807C_B6B0)),
                this,
                1,
                1,
            ));
        }
        DaLiftRideOff::at(this).set_model_redraw_flag(1);
        if index < 5 {
            // unknown: 0x8006_A4B0 copies the three-float position at +0xAC
            // into the stack sample consumed by the sound call.
            let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
            let sound = platform::read_u32(0x8042_9D60); // 806D6754, before the conversion
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                sound,
                crate::game::layouts::Rel8082D840Record::at(crate::platform::rel(0x8082_D840)).entry(index as usize),
                position.as_mut_ptr() as u32,
                0
            );
        }
    }

    if index >= 5 {
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        // 806D678C, 806D6790: owner id and sound object are read before the conversion.
        let owner = ActUnk806d5680::at(this).unk_0();
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_9390,
            sound,
            0x2BB,
            owner,
            position.as_mut_ptr() as u32,
            0
        );
    }

    // observed: `mr r3,r31` / `bc 4,1` keeps the count when it is <= 5, else
    // `li r3,5`; the 2^52 magic at 0x807C_B708 converts it to f32.
    let clamped = if index > 5 { 5 } else { index };
    call_f32_u32x2(0x8016_6EF0, clamped as f32, (this + DaLiftRideOff::OFFSET_NUMBER_ANIMATION) as u32, 0);

    if index >= 5 {
        if previous < 5 {
            // observed: the `warning` string at 0x807F_B0E0 is looked up in the
            // +0x3F0 block and the resulting clip handle is bound to +0x498.
            let warning = abi_call2!(0x8023_A190, this + DaLiftRideOff::OFFSET_RESOURCE, crate::platform::rel(0x807F_B0E0u32));
            let mut warning_slot = crate::platform::GuestLocal::new( [warning; 1]);
            abi_call5!(
                0x8016_5FD0,
                this + DaLiftRideOff::OFFSET_WARNING_CLIP,
                this + 0x3F4,
                warning_slot.as_mut_ptr() as u32,
                0,
                0
            );
            vmethod1(this + 0x3F4, 0x18, (this + DaLiftRideOff::OFFSET_WARNING_CLIP) as u32);
            DaLiftRideOff::at(this).set_warning_flag(1);
        }
    } else if previous >= 5 {
        abi_call2!(0x8016_6110, this + DaLiftRideOff::OFFSET_WARNING_CLIP, 0);
        DaLiftRideOff::at(this).set_warning_flag(0);
    }
}

/// Walks one rider/chain tree, appending unique ids and accumulating the
/// `0x80`-clamped weight.
///
/// Kind `0x19B` nodes contribute their own word and then descend through the
/// `+0x460` chain container; kind `0x1A1` nodes use their word and the `+0x4CC`
/// container. Nodes with neither kind are leaf actors: `+0x38C == 1` ones are
/// added, weighted through `0x8005_7CC0` and followed through the `+0x2A78`
/// handle, `+0x38C == 3` ones are only registered in the ridden-slot ring.
///
/// # Original
/// - Ghidra: `FUN_806d6950` at `0x806D_6950` (536 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d6950_FUN_806d6950.c`
/// - Raw words: `bl 0x802D_CD6C` is `_savegpr`, and `mr r27..r31` pins
///   `r3..r7`; `lwz r25,0xc(r25)` / `lwz r25,0x6c(r25)` are the chain head and
///   next link; `cmpli cr0,0,r0,0x80` / `bc 4,1` is the `> 0x80` clamp.
///
/// # Arguments
/// * `root` - number-panel actor used for the `0x806D_5DA0`/`0x806D_5E30` ring.
/// * `node` - current rider node; 0 returns immediately.
/// * `weight` - accumulator word, clamped to `0x80`.
/// * `ids` - output id list, `count` words already used.
/// * `count` - entries written so far, also the return value.
///
/// # Returns
/// The updated entry count.
///
/// # Side effects
/// Writes up to `count + 1` words into `ids`, writes `weight`, arms the ridden
/// slot ring through [`refresh_ride_off_slot_806d5da0`]/[`claim_ride_off_slot_806d5e30`], and recurses into chain
/// links and `0x8016_2D00`-resolved followers.
///
/// # Safety
/// `node` and every chain link must be readable, `ids` must have room for at
/// least `0x80` words, `weight` must be writable, and the `+0x60` vtable of a
/// kindless node must expose slot `0x6C`.
///
/// # Confidence
/// medium - the kinds, offsets, clamp and recursion are literal, but the
/// `param_3`/`param_4` roles (weight word first, id array second) are inferred
/// from [`sum_ride_off_rider_load_806d6b70`], and `0x8005_7CC0`/`0x8011_F3F0` have no Rust bodies.
pub unsafe fn collect_ride_off_riders_806d6950(
    root: usize,
    node: usize,
    weight: *mut u32,
    ids: *mut u32,
    count: u32,
) -> u32 {
    let mut count = count;
    if node == 0 {
        return count;
    }

    let mut chain = 0usize;
    let kind = DaLiftRideOffNode::at(node).unk_8();
    if kind == 0x19B {
        let id = ActUnk806d5290Node::at(node).unk_0();
        if contains_ride_off_id_806d68e0(id as usize, ids as usize, count) == 0 {
            platform::write_u32(ids as usize + count as usize * 4, id);
            chain = node + 0x460;
            count += 1;
            // unknown: 0x8011_F3F0 maps the node to the id used by the ring.
            let handle = abi_call1!(0x8011_F3F0, node);
            if crate::platform::in_frame(crate::platform::rel(0x806D_5DA0u32), || refresh_ride_off_slot_806d5da0(root, handle)) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x806D_5E30u32), || claim_ride_off_slot_806d5e30(root, handle));
            }
        }
    } else if kind == 0x1A1 {
        let id = ActUnk806d5290Node::at(node).unk_0();
        if contains_ride_off_id_806d68e0(id as usize, ids as usize, count) == 0 {
            platform::write_u32(ids as usize + count as usize * 4, id);
            chain = node + 0x4CC;
            count += 1;
            if crate::platform::in_frame(crate::platform::rel(0x806D_5DA0u32), || refresh_ride_off_slot_806d5da0(root, id)) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x806D_5E30u32), || claim_ride_off_slot_806d5e30(root, id));
            }
        }
    }

    if chain == 0 {
        let state = DaLiftRideOffNode::at(node).unk_38c();
        if state == 1 {
            // observed: vtable at +0x60, slot +0x6C returns a byte pointer
            // whose first byte is the rider count (accepted below 4).
            let table = actor_method0(node, 0x6C) as usize;
            if platform::read_u8(table) < 4 {
                let id = ActUnk806d5290Node::at(node).unk_0();
                if contains_ride_off_id_806d68e0(id as usize, ids as usize, count) == 0 {
                    platform::write_u32(ids as usize + count as usize * 4, id);
                    // unknown: 0x8005_7CC0 returns this rider's per-frame load.
                    let amount = abi_call1!(0x8005_7CC0, node);
                    let total = ActUnk806d5290Weight::at(weight as usize).unk_0().wrapping_add(amount);
                    ActUnk806d5290Weight::at(weight as usize).set_unk_0(total);
                    if total > 0x80 {
                        ActUnk806d5290Weight::at(weight as usize).set_unk_0(0x80);
                    }
                    let child = abi_call1!(
                        0x8016_2D00,
                        DaLiftRideOffNode::at(node).unk_2a78()
                    ) as usize;
                    count = crate::platform::in_frame(crate::platform::rel(0x806D_6950u32), || collect_ride_off_riders_806d6950(root, child, weight, ids, count + 1));
                }
            }
        } else if state == 3 {
            let id = ActUnk806d5290Node::at(node).unk_0();
            if crate::platform::in_frame(crate::platform::rel(0x806D_5DA0u32), || refresh_ride_off_slot_806d5da0(root, id)) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x806D_5E30u32), || claim_ride_off_slot_806d5e30(root, id));
            }
        }
    } else {
        let mut item = DaLiftRideOffChain::at(chain as usize).unk_c() as usize;
        while item != 0 {
            count = crate::platform::in_frame(crate::platform::rel(0x806D_6950u32), || collect_ride_off_riders_806d6950(
                root,
                DaLiftRideOffItem::at(item).unk_4() as usize,
                weight,
                ids,
                count,
            ));
            item = DaLiftRideOffItem::at(item).unk_6c() as usize;
        }
    }

    count
}

/// Rebuilds the nine-segment ridden trail of the number-panel actor.
///
/// The nine `0x5C`-byte records at `+0xBB4..+0xEF0` each receive one
/// two-point solve through `0x800DB590`: record `+0xBB4` gets a `0x1C`-long
/// lead-in, the records `+0xC10..+0xE38` follow the model nodes listed at
/// `0x807CB6A0`, and the last record `+0xE94` gets the trailing `0x1C`-long
/// run-out. Every node position is expressed relative to the actor by
/// subtracting `(x, y - 12.0, w)` before it enters the chain.
///
/// # Original
/// - Ghidra: `FUN_806d5fb0` at `0x806D5FB0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5fb0_FUN_806d5fb0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `lfs f0,0xB0(r3)` right after it consumes the incoming actor, and
///   the epilogue `bl` passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the trail actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168180`/`0x8016F130` once per node and `0x800DB590` nine times.
///
/// # Safety
/// The actor must own the trail records and must have its `+0x3F4` model
/// holder initialised.
///
/// # Confidence
/// high - the node list `0x807CB6A0` reads `01 02 04 05 07 08 0A 0B` (the
/// literal `1` preamble plus bytes `+1..+7`), the offsets are `12.0`
/// (`0x807C_B6EC`) and `28.0` (`0x807C_B6F0`), and the record bounds, stride
/// and 52-byte transform block match the sibling constructor [`init_ride_off_ride_colliders_806d5f20`].
/// The stacked `z` additions are computed but never consumed; they are omitted
/// here.
pub unsafe fn rebuild_ride_off_segments_806d5fb0(actor: usize) {

    let mut transform = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);

    // observed: the frame slots `+0x48..+0x50` hold the negated actor origin.
    let offset_x = -DBaseActor::at(actor).pos().x();
    let offset_y = platform::read_f32(crate::platform::rel(0x807C_B6EC)) - DBaseActor::at(actor).pos().y();

    abi_call3!(0x8016_8180, actor + 0x3F4, 1, transform.as_mut_ptr());
    abi_call2!(0x8016_F130, transform.as_mut_ptr(), sample.as_mut_ptr());
    let first_x = sample[0] + offset_x;
    let first_y = sample[1] + offset_y;

    // Record +0xBB4 spans (x - 28, y) -> (x, y).
    let mut from = crate::platform::GuestLocal::new( [first_x - platform::read_f32(crate::platform::rel(0x807C_B6F0)), first_y]);
    let mut to = crate::platform::GuestLocal::new( [first_x, first_y]);
    abi_call3!(
        0x800D_B590,
        actor + 0xBB4,
        from.as_mut_ptr(),
        to.as_mut_ptr()
    );

    let mut previous = [first_x, first_y];
    let mut record = actor + 0xC10;
    let mut index = 0usize;
    while index < 7 {
        let node = platform::read_u8(crate::platform::rel(0x807C_B6A1) + index);
        abi_call3!(0x8016_8180, actor + 0x3F4, node, transform.as_mut_ptr());
        abi_call2!(0x8016_F130, transform.as_mut_ptr(), sample.as_mut_ptr());
        let next = [sample[0] + offset_x, sample[1] + offset_y];

        let mut start = crate::platform::GuestLocal::new( [previous[0], previous[1]]);
        let mut end = crate::platform::GuestLocal::new( [next[0], next[1]]);
        abi_call3!(0x800D_B590, record, start.as_mut_ptr(), end.as_mut_ptr());
        previous = next;
        record += 0x5C;
        index += 1;
    }

    // Record +0xE94 spans (x, y) -> (x + 28, y).
    let mut from = crate::platform::GuestLocal::new( [previous[0], previous[1]]);
    let mut to = crate::platform::GuestLocal::new( [previous[0] + platform::read_f32(crate::platform::rel(0x807C_B6F0)), previous[1]]);
    abi_call3!(0x800D_B590, record, from.as_mut_ptr(), to.as_mut_ptr());
}

/// Ages the per-node re-arm counters and tallies the nearby ridden actors.
///
/// The four bytes at `+0xF06..+0xFA9` count down first. Then every `0x5C`
/// motion record's `+0x10` list is walked; each linked actor whose `+0x38C`
/// class byte is `1` or `2` and whose virtual `+0x6C` id byte is below `4` is
/// bucketed by its `+0xAC` distance into eight `48.0`-wide bands starting at
/// `-192.0`. When `other` is class `1` and its id slot is still empty, the
/// band is passed to [`arm_ride_off_digit_806d5c60`], which arms the first free digit
/// record, and the slot is set
/// to `4`. The eight band counters end up at `+0x3A` of the eight `0x58`-byte
/// panel records from `+0x4C4`.
///
/// # Original
/// - Ghidra: `FUN_806d62c0` at `0x806D62C0` (528 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d62c0_FUN_806d62c0.c`
///
/// # Arguments
/// * `this` - live number-panel lift actor (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the four `+0xF06..+0xF0A` bytes, walks every motion list, may
/// call [`arm_ride_off_digit_806d5c60`] and `0x80056CF0`, and rewrites the eight counter bytes.
/// Ends with the restore helper `0x802DCDAC`.
///
/// # Safety
/// `this` must own the motion records and the panel array, and each list node
/// must point at a live actor with a valid `+0x60` vtable.
///
/// # Confidence
/// high - the thresholds `-192.0` (`0x807C_B6F4`) and `48.0` (`0x807C_B6F8`),
/// the seven `0x5C` records, the eight `0x58` panels and the `0x1C`/`4`
/// constants are literal; the `mfcr`/`rlwinm r0,r0,1,31,31` pair was checked to
/// extract the `fcmpo` LT bit (the following `beq` tests the `.`-form result),
/// so the band test is `dx < threshold`.
pub unsafe fn tally_ride_off_nearby_riders_806d62c0(this: usize) {
    let mut slot = this + 0xF06;
    while slot < this + DaLiftRideOff::OFFSET_PREVIOUS_COUNT {
        let value = platform::read_u8(slot + ActUnk806d5290Slot::OFFSET_UNK_0);
        if value != 0 {
            platform::write_u8(slot + ActUnk806d5290Slot::OFFSET_UNK_0, value - 1);
        }
        slot += 1;
    }

    let mut counts = [0u8; 8];
    let base = platform::read_f32(crate::platform::rel(0x807C_B6F4));
    let step = platform::read_f32(crate::platform::rel(0x807C_B6F8));

    let mut record = this + 0xBB4;
    while record < this + DaLiftRideOff::OFFSET_UNK_EF0 {
        let mut node = DaLiftRideOffRecord::at(record as usize).unk_10() as usize;
        while node != 0 {
            let actor = DaLiftRideOffNode::at(node).unk_4() as usize;
            let class = DActor::at(actor).kind();
            let mut target = 0usize;
            if class == 1 || class == 2 {
                let id = actor_method0(actor, 0x6C) as usize;
                if ActUnk806d5290Id::at(id).unk_0() < 4 {
                    target = actor;
                }
            }
            if target != 0 {
                let dx = DBaseActor::at(target).pos().x() - DBaseActor::at(this).pos().x();
                let mut band = 0usize;
                let mut threshold = base;
                loop {
                    threshold += step;
                    if dx < threshold {
                        counts[band] += 1;
                        break;
                    }
                    band += 1;
                    if band >= 7 {
                        break;
                    }
                }
                if band == 7 {
                    counts[7] += 1;
                }
                if DActor::at(target).kind() == 1 {
                    let id = actor_method0(target, 0x6C) as usize;
                    // observed: `extsb` then an unsigned compare, so only the
                    // bytes `0..4` reach the body.
                    let index = ActUnk806d5290Id::at(id).unk_0();
                    if index < 4 {
                        let flag = this + index as usize + 0xF06;
                        if ActUnk806d5290Flag::at(flag).unk_0() == 0
                            && abi_call2!(0x8005_6CF0, target, 0x1C) != 0
                        {
                            crate::platform::in_frame(crate::platform::rel(0x806D_5C60u32), || arm_ride_off_digit_806d5c60(this, band as u8));
                            ActUnk806d5290Flag::at(flag).set_unk_0(4);
                        }
                    }
                }
            }
            node = DaLiftRideOffNode::at(node).unk_c() as usize;
        }
        record += 0x5C;
    }

    let mut panel = this + 0x4C4;
    let mut index = 0usize;
    while index < 8 {
        DaLiftRideOffPanel::at(panel as usize).set_unk_3a(counts[index]);
        panel += 0x58;
        index += 1;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d7510` at `0x806D7510` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7510_FUN_806d7510.c`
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
pub unsafe fn call_interface_slot_18_806d7510(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d7540` at `0x806D7540` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7540_FUN_806d7540.c`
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
pub unsafe fn call_interface_slot_24_806d7540(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
