//! `daMiniGameGunBatteryMgrObj_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnkDaMiniGameGunBatteryMgrObjCEntry, FBase};
use crate::game::layouts::{PlUnk80429f50};
use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaMiniGameGunBatteryMgrObj};
use crate::game::layouts::{DBg, DaMiniGameGunBatteryMgrObjEntry, DaMiniGameGunBatteryMgrObjRecord, Unk80429FD8};


/// Constructs the `0xF4`-byte object allocated by [`class_init_806f8aa0`].
///
/// Runs the actor base constructor, installs class vtable `0x80802608`, clears
/// the word at `+0x70` and `+0x74`, sets `+0x78` to `-1`, and initialises three
/// 12-byte entries at `+0x7C`, `+0x88` and `+0x94`. It then builds the
/// interface group at `+0xA0..+0xB4`, the NW4R interface wrapper at `+0xB8`,
/// and replaces the interface vtable with `0x80802658`.
///
/// # Original
/// `FUN_806F8B90`, `0x806F8B90`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f8b90_FUN_806f8b90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420` and `0x8015FC90`; writes `+0x60`, `+0x70..+0x94`,
/// `+0xA0..+0xB4`.
///
/// # Safety
/// `actor` must point to at least `0xF4` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - the body is explicit; the class identity is `// unknown:`.
pub unsafe fn da_mini_game_gun_battery_mgr_obj_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x8080_2608));
    platform::write_u8(actor + DBaseActor::OFFSET_ACTOR_LINK_PREV, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_actor_link_next(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_actor_link_owner(0xFFFF_FFFF);
    // observed: three 12-byte entries are cleared from +0x7C up to +0xA0.
    let mut entry = actor + DBaseActor::OFFSET_MATRIX;
    while entry < actor + DaMiniGameGunBatteryMgrObj::OFFSET_UNK_A0 {
        ActUnkDaMiniGameGunBatteryMgrObjCEntry::at(entry as usize).set_unk_0(0);
        DaMiniGameGunBatteryMgrObjEntry::at(entry as usize).set_unk_4(0);
        DaMiniGameGunBatteryMgrObjEntry::at(entry as usize).set_unk_8(0xFFFF_FFFF);
        entry += 0x0C;
    }
    DaMiniGameGunBatteryMgrObj::at(actor).set_unk_a0(crate::platform::rel(0x8080_2688));
    DaMiniGameGunBatteryMgrObj::at(actor).set_unk_a4(crate::platform::rel(0x807D_1018));
    DaMiniGameGunBatteryMgrObj::at(actor).set_unk_a8(crate::platform::rel(0x8080_26B8));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::platform::rel(0x8080_26D0)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(actor as u32));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(0));
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DBaseActor::OFFSET_PREV_POS,
        actor + DaMiniGameGunBatteryMgrObj::OFFSET_UNK_A4,
        actor + DaMiniGameGunBatteryMgrObj::OFFSET_UNK_A8,
        crate::platform::rel(0x8082_ECB0u32)
    );
    DaMiniGameGunBatteryMgrObj::at(actor).set_unk_a0(crate::platform::rel(0x8080_2658));
    actor
}

/// Resets the object's state word and restarts its timer.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f8dd0` at `0x806F8DD0` (88 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::create()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8dd0_FUN_806f8dd0.c`
///
/// # Arguments
/// - `actor`: live object; flag `+0xE0`, timer base `+0xE4`, timestamp
///   `+0xE8`, state `+0xDC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Clears `+0xE0`, `+0xE4`, `+0xEC` and `+0xF0`, stores the value returned by
/// `0x8005FEF0` at `+0xE8`, and writes state `7` at `+0xDC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stores are literal; `0x8005FEF0` takes no arguments and its
/// role (a fresh frame/time base) is `// inferred:` from the field name only.
pub unsafe fn create_806f8dd0(actor: usize) -> u32 {
    platform::write_u8(actor + DBaseActor::OFFSET_SCALE + 0x4, 0);
    DBaseActor::at(actor).scale().set_z(f32::from_bits(0));
    let stamp = call0_ret(0x8005_FEF0);
    DBaseActor::at(actor).speed().set_x(f32::from_bits(stamp));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(0));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(0));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(7));
    1
}

/// Adds to one 12-byte record's counter pair.
///
/// The record base is `+0x74`, so `index` selects a record at
/// `base + index * 0xC + 0x74`; its first counter gains `delta` and its second
/// counter gains one.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f8eb0` at `0x806F8EB0` (36 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::hitBalloon( int player, int lives )`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8eb0_FUN_806f8eb0.c`
///
/// # Arguments
/// - `base`: object whose record array starts at `+0x74`.
/// - `index`: record index.
/// - `delta`: amount added to the record's first counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record + 0x74` and `record + 0x78`.
///
/// # Safety
/// `base` must be live and `index` must stay inside the record array.
///
/// # Confidence
/// high - both read-modify-writes and the stride are literal.
pub unsafe fn hit_balloon(base: usize, index: u32, delta: i32) {
    let record = base + index as usize * 0xC;
    DaMiniGameGunBatteryMgrObjRecord::at(record).set_unk_74(DaMiniGameGunBatteryMgrObjRecord::at(record as usize).unk_74() + delta);
    DaMiniGameGunBatteryMgrObjRecord::at(record).set_unk_78(DaMiniGameGunBatteryMgrObjRecord::at(record as usize).unk_78() + 1);
}

/// Releases `this` through `0x802B9280` when it is not null and `free` is positive,
/// and returns it.
pub unsafe fn free_when_flagged_806f8d50(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Second copy of the plain state-object free helper.
///
/// # Original
/// - Ghidra: `FUN_806F8D90` at `0x806F8D90` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8d90_FUN_806f8d90.c`
///
/// # Arguments
/// * `this` - object, or `0`.
/// * `free` - when positive, the storage is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Optionally calls `0x802B9280`.
///
/// # Safety
/// Same as [`free_when_flagged_806f8d50`].
///
/// # Confidence
/// medium - identical body to [`free_when_flagged_806f8d50`], with the same dropped argument
/// in the export.
pub unsafe fn free_when_flagged_806f8d90(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Credits the four per-player counts to their owners.
///
/// For each of the four 0x0C-byte records at `+0x74`, looks up the player with
/// `0x8005F900(slot)`; when the player exists and the record's count is
/// positive, asks the player's `+0x6C` virtual for its id byte and credits the
/// count with `0x80060460`.
///
/// # Original
/// - Ghidra: `FUN_806F8EE0` at `0x806F8EE0` (140 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::addResultRest()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8ee0_FUN_806f8ee0.c`
///
/// # Arguments
/// * `actor` - manager whose per-player records start at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four credits through `0x80060460`; no local stores.
///
/// # Safety
/// The player table and the four records must be live.
///
/// # Confidence
/// medium - the loop, stride and both calls are literal; the credit role of
/// `0x80060460` is `// inferred:` from the count argument, and the `+0x6C`
/// virtual is printed without its `this`, which is supplied here.
pub unsafe fn add_result_rest(actor: usize) {
    let mut record = actor;
    for slot in 0..4u32 {
        let player = abi_call1!(0x8005_F900, slot);
        if player != 0 {
            let count = DBaseActor::at(record as usize).actor_link_next() as i32;
            if count > 0 {
                let id = actor_method0(player as usize, 0x6C) as usize;
                // observed: `(int)*pcVar2` sign-extends the id byte.
                let id_value = platform::read_u8(id + FBase::OFFSET_ID) as i8 as i32 as u32;
                abi_call3!(0x8006_0460, id_value, count, 0);
            }
        }
        record += 0x0C;
    }
}

/// Decrements the shared timeout and reports the button mask.
///
/// Steps `+0xF0` down by one and, when either bit `0x100` or bit `0x800` of the
/// active player record's flags is set and the timeout has expired, clamps the
/// timer to `0` and reports `1`.
///
/// # Original
/// - Ghidra: `FUN_806F8F70` at `0x806F8F70` (72 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::checkMessageClose()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8f70_FUN_806f8f70.c`
///
/// # Arguments
/// * `actor` - manager whose countdown is `+0xF0`.
///
/// # Returns
/// `1` when the timeout expired with a qualifying mask, otherwise `0`.
///
/// # Side effects
/// Writes `+0xF0` (twice on the expiry path).
///
/// # Safety
/// The global record array at `0x80429F50` must be live.
///
/// # Confidence
/// medium - the decrement, mask and clamp are literal; the record chain
/// `0x80429F50 -> +4 -> +0x1C` is `// inferred:` from the identical chain in
/// `character_change_select_base_execute_state_select_wait`, and the `0x100`/`0x800` bits are kept unnamed.
pub unsafe fn check_message_close(actor: usize) -> u32 {
    let timer = DBaseActor::at(actor).speed().z().to_bits() as i32 - 1;
    DBaseActor::at(actor).speed().set_z(f32::from_bits(timer as u32));
    // observed: 0x80429F50 holds the player-record pointer array; entry +4 is
    // the record whose flags live at +0x1C (same chain as character_change_select_base_execute_state_select_wait).
    let records = platform::read_u32(0x8042_9F50) as usize;
    let record = PlUnk80429f50::at(records).unk_4() as usize;
    let flags = DaMiniGameGunBatteryMgrObjRecord::at(record).unk_1c();
    let mut expired = 0u32;
    if (flags & 0x100 != 0 || flags & 0x800 != 0) && timer < 1 {
        DBaseActor::at(actor).speed().set_z(0.0);
        expired = 1;
    }
    expired
}

/// Arms the shared timeout.
///
/// # Original
/// - Ghidra: `FUN_806F8FC0` at `0x806F8FC0` (8 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::setMessageCloseWait( int value )`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8fc0_FUN_806f8fc0.c`
///
/// # Arguments
/// * `actor` - manager whose countdown is `+0xF0`.
/// * `frames` - new timeout value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xF0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - a single store.
pub unsafe fn set_message_close_wait(actor: usize, frames: u32) {
    DBaseActor::at(actor).speed().set_z(f32::from_bits(frames));
}

/// Resets the manager to its idle state and clears the global flags.
///
/// Clears the state word `+0xEC`, the state id `+0xDC` and the flag `+0xE0`,
/// then resets the player state through `0x8005C930` and sets byte `+0x1D` of
/// the global object at `0x80429FD8`.
///
/// # Original
/// - Ghidra: `FUN_806F9010` at `0x806F9010` (72 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::initializeState_ShowRule()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9010_FUN_806f9010.c`
///
/// # Arguments
/// * `actor` - manager; state `+0xDC`, timer `+0xEC`, flag `+0xE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three local stores, one player-state reset and one global byte store.
///
/// # Safety
/// The player state at `0x80429C94` and the object at `0x80429FD8` must be live.
///
/// # Confidence
/// medium - every store is literal; the two main.dol objects are read as
/// pointers because the export spells them `_DAT_80429c94`/`_DAT_80429fd8`
/// (Ghidra's "reference by value" marker).
pub unsafe fn initialize_state_show_rule(actor: usize) {
    DBaseActor::at(actor).speed().set_y(f32::from_bits(0));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(0));
    platform::write_u8(actor + DBaseActor::OFFSET_SCALE + 0x4, 0);
    abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
    let global = platform::read_u32(0x8042_9FD8) as usize;
    Unk80429FD8::at(global).set_unk_1d(1);
}

/// Drives the manager's five-state pre-round sequence.
///
/// State `0` counts `+0xEC` down and advances when one player is present; state
/// `1` waits for the layout swap and arms `+0xEC` with `0x1E0`; state `2` waits
/// for the board to settle, plays cue `0x5DC` and arms a `0x2D`-frame timer;
/// state `3` waits for that timer or for [`check_message_close`] and plays `0x5DA` or
/// `0x5DB`; state `4` dispatches descriptor `0x8082ECF0` once the board reports
/// idle and moves to state `5`.
///
/// # Original
/// - Ghidra: `FUN_806F9060` at `0x806F9060` (464 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::executeState_ShowRule()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9060_FUN_806f9060.c`
///
/// # Arguments
/// * `actor` - manager; state `+0xDC`, timer `+0xEC`, interface `+0xA0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state and timer words, plays three sound cues, resets the board
/// through `0x800B4920`/`0x800B49E0` and dispatches one state event.
///
/// # Safety
/// The manager, its `+0xA0` interface and the main.dol audio managers must be
/// live.
///
/// # Confidence
/// medium - every state, timer, cue and event is literal; the roles of the
/// `0x800B48F0`-family board calls are `// unknown:`, and
/// `0x8042A440 + 0x10` is a player-count query whose exact meaning is
/// `// inferred:` from `da_battle_game_execute_state_demo_start_wait`.
pub unsafe fn execute_state_show_rule_806f9060(actor: usize) {
    let state = DBaseActor::at(actor).scale().x().to_bits() as i32;
    if state == 0 {
        let timer = DBaseActor::at(actor).speed().y().to_bits() as i32 - 1;
        DBaseActor::at(actor).speed().set_y(f32::from_bits(timer as u32));
        if timer < 1 {
            let manager = platform::read_u32(0x8042_A440) as usize;
            let value = vmethod0(manager, 0x10) as i32;
            // observed: `countLeadingZeros(value - 1) >> 5` is the `value == 1`
            // test, spelled the way Ghidra prints it.
            if value.wrapping_sub(1).leading_zeros() >> 5 != 0 {
                // unknown: 0x800B48F0 starts the board sequence.
                platform::call0(0x800B_48F0);
                DBaseActor::at(actor).speed().set_y(f32::from_bits(0x96));
                DBaseActor::at(actor).scale().set_x(f32::from_bits(1));
            }
        }
    } else if state == 1 {
        let timer = DBaseActor::at(actor).speed().y().to_bits() as i32 - 1;
        DBaseActor::at(actor).speed().set_y(f32::from_bits(timer as u32));
        if timer < 1 {
            // unknown: 0x800B49B0 finishes the board reveal.
            platform::call0(0x800B_49B0);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(0));
            DBaseActor::at(actor).scale().set_x(f32::from_bits(2));
        }
    } else if state == 2 {
        // unknown: 0x800B4980 reports whether the board is still moving.
        if call0_ret(0x800B_4980) == 0 {
            // unknown: 0x800B4920 resets the board for the next phase.
            platform::call0(0x800B_4920);
            abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 2);
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x5DC,
                1
            );
            set_message_close_wait(actor, 0x2D);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(0x1E0));
            DBaseActor::at(actor).scale().set_x(f32::from_bits(3));
        }
    } else if state == 3 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits((DBaseActor::at(actor).speed().y().to_bits() as i32 - 1) as u32));
        // observed: Ghidra prints the callee without arguments; the manager is
        // still in r3, so the this pointer is passed here.
        let result = check_message_close(actor);
        if (DBaseActor::at(actor).speed().y().to_bits() as i32) < 1 || result != 0 {
            let cue = if result != 0 { 0x5DA } else { 0x5DB };
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                cue,
                1
            );
            // unknown: 0x800B49E0 closes the board phase.
            platform::call0(0x800B_49E0);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(0));
            DBaseActor::at(actor).scale().set_x(f32::from_bits(4));
        }
    } else if state == 4 && call0_ret(0x800B_4980) == 0 {
        vmethod1(actor + DaMiniGameGunBatteryMgrObj::OFFSET_UNK_A0, 0x18, crate::platform::rel(0x8082_ECF0));
        DBaseActor::at(actor).scale().set_x(f32::from_bits(5));
    }
}

/// Publishes the round result and moves the manager to its terminal state.
///
/// Stores the `0x807CC330` word and `0x0F` in the global event block at
/// `0x80429DD0 + 0x90110`, plays cue `0x5DD`, sets the `+0xE0` flag, resets the
/// player state with `0x8005CA50`, raises the `0x8019BED0` event `3` and clears
/// the state id.
///
/// # Original
/// - Ghidra: `FUN_806F9250` at `0x806F9250` (148 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::initializeState_Play()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9250_FUN_806f9250.c`
///
/// # Arguments
/// * `actor` - manager; flag `+0xE0`, state `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two global stores, one cue, one local flag, one player reset, one event and
/// one state clear.
///
/// # Safety
/// The globals at `0x80429DD0`, `0x80429C94`, `0x8042A488` and `0x8042A4A8`
/// must be live.
///
/// # Confidence
/// high - every write, cue and event id is literal; the two-word event block is
/// the same one `execute_state_wait_8074fa80` fills.
pub unsafe fn initialize_state_play_806f9250(actor: usize) {
    let word = platform::read_u32(crate::platform::rel(0x807C_C330));
    let event = platform::read_u32(0x8042_9DD0) as usize;
    DBg::at(event).set_unk_90114(0x0F);
    DBg::at(event).set_unk_90110(word);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5DD, 1);
    platform::write_u8(actor + DBaseActor::OFFSET_SCALE + 0x4, 1);
    abi_call2!(0x8005_CA50, platform::read_u32(0x8042_9C94), 0);
    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 3);
    DBaseActor::at(actor).scale().set_x(f32::from_bits(0));
}

/// Tweens the global event word and raises the result event.
///
/// Feeds the four single-precision constants `0x807CC334..0x807CC33C` and the
/// current event word to `0x8015F140`, stores the updated word back, and when
/// the two compared counters `+0xE4`/`+0xE8` are equal and positive dispatches
/// descriptor `0x8082ED30` on the manager interface.
///
/// # Original
/// - Ghidra: `FUN_806F92F0` at `0x806F92F0` (176 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::executeState_Play()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f92f0_FUN_806f92f0.c`
///
/// # Arguments
/// * `actor` - manager; counters `+0xE4`/`+0xE8`, interface `+0xA0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One global event-word update and one possible state dispatch.
///
/// # Safety
/// The event block at `0x80429DD0` and the interface at `+0xA0` must be live.
///
/// # Confidence
/// medium - the argument order and the event address are literal; the four
/// arguments print as `(double)` because `0x8015F140` has no prototype, so they
/// are passed as `f32` through the existing `call_f32x4_u32` wrapper (the same
/// idiom as `0x806EC420`).
pub unsafe fn execute_state_play_806f92f0(actor: usize) {
    let event = platform::read_u32(0x8042_9DD0) as usize;
    let mut word = crate::platform::GuestLocal::new( [0u32; 4]);
    word[0] = DBg::at(event).unk_90110();
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(crate::platform::rel(0x807C_C334)),
        platform::read_f32(crate::platform::rel(0x807C_C338)),
        platform::read_f32(crate::platform::rel(0x807C_C33C)),
        platform::read_f32(crate::platform::rel(0x807C_C33C)),
        word.as_mut_ptr() as u32,
    );
    DBg::at(event).set_unk_90110(word[0]);
    let left = DBaseActor::at(actor).scale().z().to_bits() as i32;
    let right = DBaseActor::at(actor).speed().x().to_bits() as i32;
    if left == right && left > 0 && right > 0 {
        vmethod1(actor + DaMiniGameGunBatteryMgrObj::OFFSET_UNK_A0, 0x18, crate::platform::rel(0x8082_ED30));
    }
}

/// Restarts the manager sequence from state `0`.
///
/// Clears the state id and timer, resets the player state, runs the credit pass
/// [`add_result_rest`] and arms the timer with `0x2D` frames.
///
/// # Original
/// - Ghidra: `FUN_806F93B0` at `0x806F93B0` (84 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::initializeState_ShowResult()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f93b0_FUN_806f93b0.c`
///
/// # Arguments
/// * `actor` - manager; state `+0xDC`, timer `+0xEC`, timer `+0xF0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two local stores, one player reset, up to four credits and one timer store.
///
/// # Safety
/// The manager and the player state must be live.
///
/// # Confidence
/// high - the calls and stores are literal, and both callees are in this file.
pub unsafe fn initialize_state_show_result_806f93b0(actor: usize) {
    DBaseActor::at(actor).scale().set_x(f32::from_bits(0));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(0));
    abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
    crate::platform::in_frame(crate::platform::rel(0x806F_8EE0u32), || add_result_rest(actor));
    set_message_close_wait(actor, 0x2D);
}

/// Drives the manager's four-state result sequence.
///
/// State `0` counts `+0xEC` down and arms `0x50` frames; state `1` clears the
/// flag, tests the four per-player counts, plays cue `0x5FF` or `0x5FD` with
/// event `10` or `9` and arms `300` frames; state `2` waits for that timer or
/// [`check_message_close`], plays `0x5DA`/`0x5DB` and closes the board; state `3` calls
/// `0x80102260(3, 0, 0, 4)` once the board reports idle.
///
/// # Original
/// - Ghidra: `FUN_806F9410` at `0x806F9410` (488 bytes)
/// - Symbol: `daMiniGameGunBatteryMgrObj_c::executeState_ShowResult()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9410_FUN_806f9410.c`
///
/// # Arguments
/// * `actor` - manager; state `+0xDC`, timer `+0xEC`, flag `+0xE0`, four
///   per-player counts at `+0x74/+0x80/+0x8C/+0x98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state/timer/flag words, plays two cue pairs and starts one board
/// transition.
///
/// # Safety
/// The manager and the main.dol audio managers must be live.
///
/// # Confidence
/// medium - every state, count test, cue and event is literal; the roles of the
/// `0x800B4950`-family board calls are `// unknown:`, and the nested comparison
/// chain is folded to "any of the four counts is positive", which is the same
/// predicate.
pub unsafe fn execute_state_show_result_806f9410(actor: usize) {
    let state = DBaseActor::at(actor).scale().x().to_bits() as i32;
    if state == 0 {
        let timer = DBaseActor::at(actor).speed().y().to_bits() as i32 - 1;
        DBaseActor::at(actor).speed().set_y(f32::from_bits(timer as u32));
        if timer < 1 {
            DBaseActor::at(actor).scale().set_x(f32::from_bits(1));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(0x50));
        }
    } else if state == 1 {
        let timer = DBaseActor::at(actor).speed().y().to_bits() as i32 - 1;
        DBaseActor::at(actor).speed().set_y(f32::from_bits(timer as u32));
        if timer < 1 {
            platform::write_u8(actor + DBaseActor::OFFSET_SCALE + 0x4, 0);
            // unknown: 0x800B4950 ends the result tally.
            platform::call0(0x800B_4950);
            let any = (DBaseActor::at(actor).actor_link_next()) as i32 > 0
                || DaMiniGameGunBatteryMgrObj::at(actor).unk_80() > 0
                || DaMiniGameGunBatteryMgrObj::at(actor).unk_8c() > 0
                || DaMiniGameGunBatteryMgrObj::at(actor).unk_98() > 0;
            let (cue, event) = if any { (0x5FF, 10) } else { (0x5FD, 9) };
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                cue,
                1
            );
            abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), event);
            DBaseActor::at(actor).scale().set_x(f32::from_bits(2));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(300));
        }
    } else if state == 2 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits((DBaseActor::at(actor).speed().y().to_bits() as i32 - 1) as u32));
        // observed: the callee is printed without arguments; the manager is
        // still in r3, so the this pointer is passed here.
        let result = check_message_close(actor);
        if (DBaseActor::at(actor).speed().y().to_bits() as i32) < 1 || result != 0 {
            let cue = if result != 0 { 0x5DA } else { 0x5DB };
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                cue,
                1
            );
            // unknown: 0x800B4A10 closes the result phase.
            platform::call0(0x800B_4A10);
            DBaseActor::at(actor).scale().set_x(f32::from_bits(3));
        }
    } else if state == 3 && call0_ret(0x800B_4980) == 0 {
        // unknown: 0x80102260 is the shared screen-transition request.
        abi_call4!(0x8010_2260, 3, 0, 0, 4);
        DBaseActor::at(actor).scale().set_x(f32::from_bits(4));
    }
}


// ---------------------------------------------------------------------------
// Wave 16: allocator wrappers and their in-place model constructors
// ---------------------------------------------------------------------------

/// Allocates `0xF4` bytes and constructs a model/effect object.
///
/// # Original
/// `FUN_806F8AA0`, `0x806F8AA0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f8aa0_FUN_806f8aa0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0xF4` bytes from `0x801628C0` and calls [`da_mini_game_gun_battery_mgr_obj_c`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn class_init_806f8aa0() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0xF4) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x806F_8B90u32), || da_mini_game_gun_battery_mgr_obj_c(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}


/// Registers the three `daMiniGameGunBatteryMgrObj_c` states.
///
/// All three descriptors use the state vtable `0x80802864`, the destructor
/// `0x806F9B40`, and consecutive parameter blocks starting at `0x80802768`
/// (stride `0x24`). The state strings are truncated in the export, so only
/// their addresses are recorded.
///
/// # Original
/// `FUN_806F98C0`, `0x806F98C0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f98c0_FUN_806f98c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds three state descriptors at `0x8082ECB0..0x8082ED30` and pushes their
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the descriptor layout, parameter blocks and vtable are explicit; the
/// class prefix is visible even though Ghidra truncates the state suffix.
pub unsafe fn register_gun_battery_states_806f98c0() {
    register_state_desc(
        crate::platform::rel(0x8082_ECB0),
        crate::platform::rel(0x8080_27D4),
        crate::platform::rel(0x8080_2864),
        crate::platform::rel(0x8080_2768),
        crate::platform::rel(0x806F_9B40),
        crate::platform::rel(0x8082_ECA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_ECF0),
        crate::platform::rel(0x8080_2804),
        crate::platform::rel(0x8080_2864),
        crate::platform::rel(0x8080_278C),
        crate::platform::rel(0x806F_9B40),
        crate::platform::rel(0x8082_ECE0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_ED30),
        crate::platform::rel(0x8080_2830),
        crate::platform::rel(0x8080_2864),
        crate::platform::rel(0x8080_27B0),
        crate::platform::rel(0x806F_9B40),
        crate::platform::rel(0x8082_ED20),
    );
}

/// Destroys one registered `daMiniGameGunBatteryMgrObj_c` state object.
///
/// # Original
/// `FUN_806F9B40`, `0x806F9B40`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f9b40_FUN_806f9b40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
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
/// high - standard registered-state destructor shape.
pub unsafe fn destruct_and_free_when_flagged_806f9b40(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards an interface-dispatch request through `first + 0x18`.
///
/// Same four-instruction setup as [`call_interface_slot_18_806f8a10`]: `mr r5,r3`, `mr r3,r4`,
/// `addi r12,r5,24`, `bl 0x802DCBFC`. Its sibling [`call_interface_slot_c_806f9890`] forwards the
/// neighbouring descriptor at `first + 0xC`, and the registration helper
/// [`register_gun_battery_states_806f98c0`] follows directly below.
///
/// # Original
/// - Ghidra: `FUN_806F9860` at `0x806F9860` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9860_FUN_806f9860.c`
///
/// # Arguments
/// * `first` - interface base; `first + 0x18` holds the descriptor triple.
/// * `second` - receiver arriving in `r4`, which becomes the dispatch `r3`.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` survives the wrapper unchanged.
///
/// # Side effects
/// Runs the interface method selected by the `first + 0x18` descriptor.
///
/// # Safety
/// `first + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is callable with `second` as its receiver.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,24` / `bl 0x802DCBFC` are the
/// entire body, and the branch displacement resolves to the shipped dispatcher.
pub unsafe fn call_interface_slot_18_806f9860(first: usize, second: usize) {
    crate::game::bases::interface_call_thunk::<u32>(first, second as u32, 0x18);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// Sits next to [`call_interface_slot_18_806f9860`], which is the same 48-byte shape but dispatches
/// the descriptor at `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f9890` at `0x806F9890` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f9890_FUN_806f9890.c`
///
/// Raw words:
///
/// ```text
/// 806f9898  mr   r5,r3          ; r5 = interface base (param_1)
/// 806f989c  mr   r3,r4          ; r3 = receiver (param_2)
/// 806f98a4  addi r12,r5,0xc     ; descriptor at param_1 + 0xc
/// 806f98a8  bl   0x802dcbfc
/// ```
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Nothing; the dispatcher's `r3` is not propagated, matching the `void`
/// Ghidra signature (`ori r0,r0,0` then `blr`).
///
/// # Side effects
/// Dispatches the interface method once through the shipped `0x802DCBFC`
/// dispatcher.
///
/// # Safety
/// `interface + 0xC` must hold a valid `{self_adjust, index, table}` descriptor
/// and the object's vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole body, so
/// the descriptor is `interface + 0xC` and the receiver is the `r4` argument;
/// the callee is the shipped dispatcher.
pub unsafe fn call_interface_slot_c_806f9890(interface: usize, object: u32) {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC);
}
