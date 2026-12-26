//! `daEnPairObjParent_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;


/// Reacts to the two contact masks and starts the matching ride record.
///
/// The gate needs `(+0x35C & 0x8042A07C) != 0` or `(+0x358 & 0x8042A078) != 0`.
/// A zero spawn nibble selects `0x80B76B28`; otherwise bit 19 selects
/// `0x800D7980` and its absence `0x800D79B0`, both followed by the position
/// copy and the `0x80B76BE8` state.
///
/// # Original
/// - Ghidra: `FUN_80adb940` at `0x80ADB940` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb940_FUN_80adb940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Side effects
/// May start one ride record, copy two words and change state.
///
/// # Safety
/// The two `main.dol` masks must be readable and the class vtable valid.
///
/// # Confidence
/// high - both masks, all three branches and the state words are literal.
pub unsafe fn da_en_pair_obj_parent_execute_state_vanish(this: usize) {
    let mask_high = platform::read_u32(platform::read_u32(W95_MASK_8042A078) as usize + 4);
    let mask_low = platform::read_u32(platform::read_u32(W95_MASK_8042A078) as usize);
    if crate::game::layouts::DaEnPairObjParent::at(this).word_35c() & mask_high == 0
        && crate::game::layouts::DaEnPairObjParent::at(this).word_358() & mask_low == 0
    {
        return;
    }

    let word = crate::game::layouts::DaEnPairObjParent::at(this).word_4();
    if (word >> 4) & 0xF == 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W95_NAME_80B76B28),
        );
        return;
    }

    if (word >> 0x13) & 1 == 0 {
        call1(W95_FN_800D79B0, (this + 0x52C) as u32);
    } else {
        call1(W95_FN_800D7980, (this + 0x52C) as u32);
    }
    crate::game::layouts::DaEnPairObjParent::at(this).set_word_524(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
    crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        this as u32,
        crate::platform::rel(W95_NAME_80B76BE8),
    );
}

/// Keeps the ride record alive while the actor is still carried.
///
/// When bit 21 of `+4` is set **and** one of the two contact masks still
/// matches, the body returns without doing anything; otherwise `0x800D7820`
/// re-arms the `+0x52C` record and the `+0x588`/`+0x58C` pair is copied into
/// the position words.
///
/// # Original
/// - Ghidra: `FUN_80adbb30` at `0x80ADBB30` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adbb30_FUN_80adbb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Side effects
/// May re-arm the ride record and copy two words.
///
/// # Safety
/// The two `main.dol` masks must be readable and the record block valid.
///
/// # Confidence
/// high - both masks and the early-out condition are literal.
pub unsafe fn da_en_pair_obj_parent_execute_state_move_normal(this: usize) {
    let carried = (crate::game::layouts::DaEnPairObjParent::at(this).word_4() >> 0x15) & 1 != 0;
    if carried {
        let parent = crate::game::layouts::DaEnPairObjParent::at(this);
        let mask = platform::read_u32(W95_MASK_8042A078) as usize;
        let first = parent.word_358() & platform::read_u32(mask);
        let second = parent.word_35c() & platform::read_u32(mask + 4);
        if first | second != 0 {
            return;
        }
    }
    call1(W95_FN_800D7820, (this + 0x52C) as u32);
    crate::game::layouts::DaEnPairObjParent::at(this).set_word_524(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
    crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
}


/// Constructs the `0x5A8`-byte ride actor and its three holder words.
///
/// The base constructor runs, `0x80B5E8A8` becomes the class vtable, `+0x524`
/// is seeded with the zero word at `0x80B30A80` and the `+0x52C..+0x538` slots
/// receive the four holder words `0x80B575B8`, `0x80B56E48`, `0x80B575E8` and
/// `0x80B57600`. `+0x53C` points at the `+0x52C` block itself and
/// `0x8015FC90(+0x544, +0x530, +0x534, 0x80377A04)` links the controller; the
/// first holder word is then rewound to `0x80B57588` and the `+0x5A4` byte
/// cleared.
///
/// # Original
/// - Ghidra: `FUN_80adb650` at `0x80ADB650` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb650_FUN_80adb650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5A8` bytes and initialises the holder chain.
///
/// # Safety
/// The allocator, the base constructor and `0x8015FC90` must be callable.
///
/// # Confidence
/// high - the size, the five holder words, the controller address and the
/// `+0x52C` self-pointer are all literal.
pub unsafe fn da_en_pair_obj_parent_c_class_init() -> usize {
    let actor = call1(W95_FN_801628C0, 0x5A8) as usize;
    if actor != 0 {
        call1(W95_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W95_VT_80B5E8A8));
        platform::write_u32(actor + 0x524, 0);
        platform::write_u32(actor + 0x52C, crate::platform::rel(W95_DATA_80B575B8));
        platform::write_u32(actor + 0x530, crate::platform::rel(W95_DATA_80B56E48));
        platform::write_u32(actor + 0x534, crate::platform::rel(W95_DATA_80B575E8));
        platform::write_u32(actor + 0x538, crate::platform::rel(W95_DATA_80B57600));
        platform::write_u32(actor + 0x53C, (actor + 0x52C) as u32);
        platform::write_u32(actor + 0x540, 0);
        call4(
            W95_FN_8015FC90,
            (actor + 0x544) as u32,
            (actor + 0x530) as u32,
            (actor + 0x534) as u32,
            W95_DESC_80377A04,
        );
        platform::write_u32(actor + 0x52C, crate::platform::rel(W95_DATA_80B57588));
        platform::write_u8(actor + 0x5A4, 0);
    }
    actor
}

/// Decodes the spawn word into the three ride states of the `0x5A8` actor.
///
/// Bit 3 of `+4` selects the "armed" state `0x80B76BA8`. Otherwise the nibble
/// `(word >> 4) & 0xF` selects "no record" (`0x80B76B28`) when zero, and the
/// ride state `0x80B76BE8` otherwise, after starting the spawn variant
/// `0x800D7980` (bit 19 set) or `0x800D7880` and copying `+0x588`/`+0x58C`
/// into the `+0x524`/`+0x528` position pair.
///
/// # Original
/// - Ghidra: `FUN_80adb720` at `0x80ADB720` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb720_FUN_80adb720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Side effects
/// Starts one spawn variant, copies two words and changes state.
///
/// # Safety
/// The class vtable must be readable and the spawn block at `+0x52C` valid.
///
/// # Confidence
/// high - all three bit tests and both state words are literal.
pub unsafe fn enter_state_from_spawn_word_80adb720(this: usize) {
    let word = crate::game::layouts::DaEnPairObjParent::at(this).word_4();
    if (word >> 3) & 1 == 0 {
        if (word >> 4) & 0xF == 0 {
            let vtable = platform::read_u32(this + crate::game::layouts::DaEnPairObjParent::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                this as u32,
                crate::platform::rel(W95_NAME_80B76B28),
            );
        } else {
            if (word >> 0x13) & 1 == 0 {
                call1(W95_FN_800D7880, (this + 0x52C) as u32);
            } else {
                call1(W95_FN_800D7980, (this + 0x52C) as u32);
            }
            crate::game::layouts::DaEnPairObjParent::at(this).set_word_524(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
            crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
            let vtable = platform::read_u32(this + crate::game::layouts::DaEnPairObjParent::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                this as u32,
                crate::platform::rel(W95_NAME_80B76BE8),
            );
        }
    } else {
        let vtable = platform::read_u32(this + crate::game::layouts::DaEnPairObjParent::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W95_NAME_80B76BA8),
        );
    }
}

/// Starts the ride record from the plain spawn word.
///
/// `0x800D77D0(+0x52C, nibble, two-bit, nibble, nibble, low-two-bits)` receives
/// the five fields packed into `+4`, the actor's `+0x588`/`+0x58C` are copied
/// into the `+0x524`/`+0x528` position pair, and the body reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80adb7e0` at `0x80ADB7E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb7e0_FUN_80adb7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5A8`-byte actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Starts one ride record and copies two words.
///
/// # Safety
/// The spawn block at `+0x52C` must be initialised.
///
/// # Confidence
/// high - the six arguments and the constant return are literal.
pub unsafe fn init_move_from_spawn_word_80adb7e0(this: usize) -> u32 {
    let word = crate::game::layouts::DaEnPairObjParent::at(this).word_4();
    call6(
        W95_FN_800D77D0,
        (this + 0x52C) as u32,
        (word >> 4) & 0xF,
        (word >> 0x10) & 3,
        (word >> 8) & 0xF,
        (word >> 0xC) & 0xF,
        word & 3,
    );
    crate::game::layouts::DaEnPairObjParent::at(this).set_word_524(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_588());
    crate::game::layouts::DaEnPairObjParent::at(this as usize).set_unk_528(crate::game::layouts::DaEnPairObjParent::at(this as usize).unk_58c());
    1
}

/// Third deleting destructor of this bucket, identical to [`s_f_state_virtual_id_da_en_oneway_gate_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80adbf70` at `0x80ADBF70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adbf70_FUN_80adbf70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - the body is byte-identical to [`s_f_state_virtual_id_da_en_oneway_gate_destruct`].
pub unsafe fn destruct_and_free_when_flagged_80adbf70(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W95_FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(W95_FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder in front of the `0x840` constructor.
///
/// # Original
/// - Ghidra: `FUN_80adc090` at `0x80ADC090` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc090_FUN_80adc090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn call_interface_slot_18_80adc090(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80adc0c0` at `0x80ADC0C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc0c0_FUN_80adc0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80adc090`].
pub unsafe fn call_interface_slot_24_80adc0c0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
