//! `daEnPairObjChild_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;


/// Constructs the `0x4BA0`-byte one-way gate in place.
///
/// The base constructor runs first, the class vtable `0x80B5E240` is installed,
/// the `+0x548` helper is reset, the `+0x648` model block is opened and the
/// `+0x664` element pool is built as `2 x 0x2290` through
/// `0x802DC9A0(element, 0x80AD5050, 0x80AD51C0, 0x2290, 2)`. The handle at
/// `+0x524` starts empty.
///
/// # Original
/// - Ghidra: `FUN_80adab80` at `0x80ADAB80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adab80_FUN_80adab80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: memory of at least `0x4BA0` bytes.
///
/// # Returns
/// `this`, so the allocator can return it directly.
///
/// # Side effects
/// Installs the vtable and builds four embedded sub-objects.
///
/// # Safety
/// `this` must be a fresh, writable block of `0x4BA0` bytes; the element
/// constructor and destructor must be callable.
///
/// # Confidence
/// high - the size, the vtable and every call are literal.
pub unsafe fn da_en_pair_obj_child_da_en_pair_obj_child_c(this: usize) -> usize {
    call1(W95_FN_80094E80, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(W95_VT_80B5E240));
    call1(W95_FN_8007F7A0, (this + 0x548) as u32);
    call1(W95_FN_80069020, (this + 0x648) as u32);
    call5(
        W95_FN_802DC9A0,
        (this + 0x664) as u32,
        crate::platform::rel(W95_FN_80AD5050) as u32,
        crate::platform::rel(W95_FN_80AD51C0) as u32,
        0x2290,
        2,
    );
    platform::write_u32(this + 0x524, 0);
    this
}

/// Positions the gate from its counter-party record and enters the walk state.
///
/// The record search [`find_profile_1c0_by_param_top_byte_80ada570`] gates the whole body; [`copy_record_spawn_fields_80ada5d0`]
/// copies the three spawn fields and yields the nibble that
/// [`set_half_extents_and_visible_area_80ada6f0`] turns into the extent block. `0x800BFC60` then receives a
/// `0.0` scale, the `+0x648` model block, the signed `+0x4B9A`/`+0x4B9B`
/// cell offsets, the halfword answer of slot `+0x290` and the word answer of
/// slot `+0x294`. The body ends with the shared tail: state `0x80B76A90`, the
/// `0x80ADA6E0` hook, slot `+0x288`, and the `+0x4B84` position copy.
///
/// # Original
/// - Ghidra: `FUN_80adac20` at `0x80ADAC20` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adac20_FUN_80adac20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor; the record class byte is at `+0x4B98`.
///
/// # Side effects
/// Copies the record fields, fills the extent block, starts a state and copies
/// the `+0xAC..+0xB4` position into `+0x4B84..+0x4B8C`.
///
/// # Safety
/// A record must exist for the actor's class byte and the class vtable must be
/// readable.
///
/// # Confidence
/// medium - every store and call is literal; the two virtual slots' argument
/// lists are lost in the export, and `0x80ADA6E0` cannot be decompiled.
pub unsafe fn da_en_pair_obj_child_execute_state_searchparent(this: usize) {
    let record = platform::in_frame(crate::platform::rel(0x80AD_A570u32), || find_profile_1c0_by_param_top_byte_80ada570(this));
    if record == 0 {
        return;
    }

    let mut index = crate::platform::GuestLocal::<u32>::new( 0);
    copy_record_spawn_fields_80ada5d0(this, record, (index.as_mut_ptr() as *mut u32) as usize);

    let dx = W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9A);
    let dy = W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9B);
    set_half_extents_and_visible_area_80ada6f0(dx, dy, this, *index);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let wide = call1(platform::read_u32(vtable + 0x294) as usize, this as u32);
    let narrow = call1(platform::read_u32(vtable + 0x290) as usize, this as u32);
    w95_call6_f64(
        W95_FN_800BFC60,
        W95_ZERO_80B30A48 as f64,
        (this + 0x648) as u32,
        w95_signed_byte(this + 0x4B9A) as i32 as u32,
        w95_signed_byte(this + 0x4B9B) as i32 as u32,
        narrow & 0xFFFF,
        wide,
    );

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        this as u32,
        crate::platform::rel(W95_NAME_80B76A90),
    );
    // unknown: `0x80ADA6E0` decompiles to bad instruction data; it is called
    // with `this` by every step of this actor.
    call1(crate::platform::rel(W95_FN_80ADA6E0), this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x288) as usize, this as u32);

    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b84(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b88(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b8c(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
}

/// Second half of the gate's entry: animator, placement and descriptor swap.
///
/// [`init_bg_ctr_from_extent_box_80ada640`] installs the rectangle animator, the actor's `+0x284`
/// virtual slot receives the two cell offsets and `this`, and the descriptor
/// `{0, -1, 0x80ADAE40}` is written to `+0x63C..+0x644`.
///
/// # Original
/// - Ghidra: `FUN_80adad80` at `0x80ADAD80` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adad80_FUN_80adad80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor.
///
/// # Side effects
/// Builds the `+0x548` animator, calls one virtual slot and writes three words.
///
/// # Safety
/// The `+0x548` holder must be constructible and the class vtable readable.
///
/// # Confidence
/// medium - the three descriptor words were dumped from the image; the
/// `+0x284` slot's argument list is inferred from the two printed doubles and
/// the actor.
pub unsafe fn da_en_pair_obj_child_initialize_state_move(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AD_A640u32), || init_bg_ctr_from_extent_box_80ada640(this));

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call3_f64_f64(
        platform::read_u32(vtable + 0x284) as usize,
        W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9A),
        W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9B),
        this as u32,
    );

    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_640(0xFFFF_FFFF);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_63c(0);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_644(crate::platform::rel(W95_DESC_80ADAE40));
}

/// Mirrors the partner's position onto the gate and leaves when it vanishes.
///
/// The `+0x524` handle resolves to the counter-party object through
/// `0x80162D00`. Its `+0x524` offset is added to the actor's `+0x528` (or
/// `+0x52C` when `+0x4B99` is set) and written to `+0xAC`/`+0xB0`; its `+0x528`
/// word is copied to the `+0x544` animation slot. The partner's `+0x394`
/// helper object is then asked through slot `+0x14` whether it still carries
/// `0x80B76B68`; a non-zero answer switches the actor to `0x80B76AD0` before
/// the shared tail runs.
///
/// # Original
/// - Ghidra: `FUN_80adae60` at `0x80ADAE60` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adae60_FUN_80adae60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor.
///
/// # Side effects
/// Moves the actor, copies `+0x544`, may change state and copies the position
/// into `+0x4B84..+0x4B8C`.
///
/// # Safety
/// The `+0x524` handle must resolve and the partner's vtable must be readable.
///
/// # Confidence
/// medium - all offsets and both comparisons are literal; the receiver of the
/// partner's `+0x28` slot is `// inferred:` as the embedded object at `+0x394`.
pub unsafe fn da_en_pair_obj_child_execute_state_move(this: usize) {
    let partner = call1(W95_FN_80162D00, crate::game::layouts::DaEnPairObjChild::at(this).word_524()) as usize;
    if crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_4b99() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_528() + read_f32(partner + 0x524));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_52c() + read_f32(partner + 0x524));
    }
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_544(platform::read_u32(partner + 0x528));

    let holder_vtable = platform::read_u32(partner + 0x394) as usize;
    let holder = call1(
        platform::read_u32(holder_vtable + 0x28) as usize,
        (partner + 0x394) as u32,
    ) as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    let answer = call2(
        platform::read_u32(holder_vtable + 0x14) as usize,
        holder as u32,
        crate::platform::rel(W95_NAME_80B76B68),
    );
    if answer != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W95_NAME_80B76AD0),
        );
    }

    call1(crate::platform::rel(W95_FN_80ADA6E0), this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x288) as usize, this as u32);

    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b84(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b88(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b8c(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
}

/// Installs the second descriptor `{0, -1, 0x80ADA9E0}` and refreshes the gate.
///
/// The three words go to `+0x63C..+0x644`, `0x8007F950` re-fits the `+0x548`
/// rectangle and slot `+0x28C` runs last.
///
/// # Original
/// - Ghidra: `FUN_80adaf50` at `0x80ADAF50` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adaf50_FUN_80adaf50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor.
///
/// # Side effects
/// Three stores, one direct call and one virtual call.
///
/// # Safety
/// The `+0x548` holder must exist and the class vtable must be readable.
///
/// # Confidence
/// high - the three words, the refresh call and the slot are literal.
pub unsafe fn da_en_pair_obj_child_initialize_state_vanish(this: usize) {
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_640(0xFFFF_FFFF);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_63c(0);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_644(crate::platform::rel(W95_DESC_80ADA9E0));
    call1(W95_FN_8007F950, (this + 0x548) as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x28C) as usize, this as u32);
}

/// Mirror of [`da_en_pair_obj_child_execute_state_move`] with the two state words exchanged.
///
/// The partner lookup, the position add, the `+0x544` copy and the holder test
/// are identical; the difference is that this body switches to `0x80B76A90`
/// when the holder reports **zero**, i.e. when the partner has been released.
///
/// # Original
/// - Ghidra: `FUN_80adafc0` at `0x80ADAFC0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adafc0_FUN_80adafc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor.
///
/// # Side effects
/// Moves the actor, copies `+0x544`, may change state and copies the position
/// into `+0x4B84..+0x4B8C`.
///
/// # Safety
/// The `+0x524` handle must resolve and the partner's vtable must be readable.
///
/// # Confidence
/// medium - the negated test is literal; the holder receiver is `// inferred:`
/// exactly as in [`da_en_pair_obj_child_execute_state_move`].
pub unsafe fn da_en_pair_obj_child_execute_state_vanish(this: usize) {
    let partner = call1(W95_FN_80162D00, crate::game::layouts::DaEnPairObjChild::at(this).word_524()) as usize;
    if crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_4b99() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_528() + read_f32(partner + 0x524));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_52c() + read_f32(partner + 0x524));
    }
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_544(platform::read_u32(partner + 0x528));

    let holder_vtable = platform::read_u32(partner + 0x394) as usize;
    let holder = call1(
        platform::read_u32(holder_vtable + 0x28) as usize,
        (partner + 0x394) as u32,
    ) as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    let answer = call2(
        platform::read_u32(holder_vtable + 0x14) as usize,
        holder as u32,
        crate::platform::rel(W95_NAME_80B76B68),
    );
    if answer == 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W95_NAME_80B76A90),
        );
    }

    call1(crate::platform::rel(W95_FN_80ADA6E0), this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x288) as usize, this as u32);

    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b84(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b88(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b8c(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
}


/// Allocates and constructs one `daEnOnewayGate_c` actor (size `0x4BA0`).
///
/// The whole construction body is the local function `0x80ADAB80`, which
/// installs vtable `0x80B5E240`, an animation object at `+0x548`, a model at
/// `+0x648`, and a two-element `0x2290`-byte container with constructor
/// `0x80AD5050` and destructor `0x80AD51C0` at `+0x664`.
///
/// # Original
/// - Ghidra: `FUN_80ada320` at `0x80ADA320` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada320_FUN_80ada320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs `0x80ADAB80`.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]. The export declares this
/// function `void`, so the allocated pointer is not returned.
///
/// # Confidence
/// high - allocation size and the single local constructor call are explicit.
pub unsafe fn alloc_oneway_gate_actor() -> usize {
    let base = call1(FN_801628C0, 0x4BA0) as usize;
    if base != 0 {
        call1(crate::platform::rel(FN_80ADAB80), base as u32);
    }
    base // r3: the new actor (the constructor returns it), or 0
}

/// Finds the live `0x1C0`-byte record whose class byte matches `+0x4B98`.
///
/// `0x80162D50(0x1C0, previous)` walks the record chain; the actor's `+0x4B98`
/// byte is compared with the top byte of the record's `+4` word and the walk
/// stops on the first match. The spawn initialiser [`da_en_pair_obj_child_execute_state_searchparent`] uses the
/// answer to copy the record's `+0`/`+0x528`/`+0x5A1` fields into the actor.
///
/// # Original
/// - Ghidra: `FUN_80ada570` at `0x80ADA570` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada570_FUN_80ada570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor; only the byte at `+0x4B98` is read.
///
/// # Returns
/// The matching record, or `0` when the chain ends.
///
/// # Safety
/// The record chain must be walkable and `this + 0x4B98` readable.
///
/// # Confidence
/// high - the loop, the shift and the comparison are literal.
pub unsafe fn find_profile_1c0_by_param_top_byte_80ada570(this: usize) -> usize {
    let wanted = crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_4b98() as u32;
    let mut record = 0u32;
    loop {
        record = call2(W95_FN_80162D50, 0x1C0, record);
        if record == 0 {
            return 0;
        }
        if platform::read_u32(record as usize + 4) >> 24 == wanted {
            return record as usize;
        }
    }
}

/// Copies the counter-party record's three spawn fields onto the gate actor.
///
/// `record + 0` seeds the actor's `+0x524` handle, `record + 0x528` seeds the
/// `+0x544` animation slot, the byte at `record + 0x5A1` becomes the actor's
/// `+0x4B99` side flag, and the nibble `(record[1] >> 4) & 0xF` is written
/// through `out_index`.
///
/// # Original
/// - Ghidra: `FUN_80ada5d0` at `0x80ADA5D0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada5d0_FUN_80ada5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor.
/// - `record`: the record found by [`find_profile_1c0_by_param_top_byte_80ada570`].
/// - `out_index`: word-aligned destination of the nibble.
///
/// # Side effects
/// Three stores on the actor and one store through `out_index`.
///
/// # Safety
/// `record` must be the live `0x1C0`-byte record and `out_index` writable.
///
/// # Confidence
/// high - every offset and the shift mask are literal.
pub unsafe fn copy_record_spawn_fields_80ada5d0(this: usize, record: usize, out_index: usize) {
    crate::game::layouts::DaEnPairObjChild::at(this).set_word_524(platform::read_u32(record));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_544(platform::read_u32(record + 0x528));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_4b99(platform::read_u8(record + 0x5A1));
    platform::write_u32(
        out_index,
        (platform::read_u32(record + 4) >> 4) & 0xF,
    );
}

/// Seeds the `+0x534`..`+0x540` extent box and refreshes the class rectangle.
///
/// The two leading `f32` words are cleared, `first`/`-second` become the box
/// extents, and the actor's `+0x280` virtual slot is invoked with `this`. The
/// call site is a virtual table entry, so the argument list Ghidra lost is
/// assumed to be `this` alone.
///
/// # Original
/// - Ghidra: `FUN_80ada600` at `0x80ADA600` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada600_FUN_80ada600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: horizontal extent.
/// - `second`: vertical extent, stored negated.
/// - `this`: the gate actor.
///
/// # Side effects
/// Four stores at `+0x534..+0x540` and one virtual call.
///
/// # Safety
/// The class vtable must be readable at `+0x60`.
///
/// # Confidence
/// medium - the stores are literal; the receiver of the virtual call is
/// `// inferred:` because the export prints no arguments for it.
pub unsafe fn set_extent_box_and_call_slot_280_80ada600(first: f64, second: f64, this: usize) {
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_534(f32::from_bits(W95_ZERO_80B30A48));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_538(f32::from_bits(W95_ZERO_80B30A48));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_53c(first as f32);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_540(-second as f32);
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnPairObjChild::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x280) as usize, this as u32);
}

/// Installs the gate's rectangle animator from the `+0x534` box.
///
/// `0x8007FA40` receives the four `f32` extents, the `+0x548` holder, the
/// actor itself, the three text callbacks `0x80ADA350`/`0x80ADA3B0`/
/// `0x80ADA410`, the count `3` and two zero flags. The body then stores the
/// three step callbacks at `+0x594..+0x59C`, arms `+0x618` and enables the
/// animator through `0x8007F900`.
///
/// # Original
/// - Ghidra: `FUN_80ada640` at `0x80ADA640` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada640_FUN_80ada640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the gate actor; the box is at `+0x534..+0x540`.
///
/// # Side effects
/// Builds the `+0x548` animator and writes `0x594`..`0x59C` and `0x618`.
///
/// # Safety
/// The `+0x548` holder must be constructed and the callbacks executable.
///
/// # Confidence
/// high - the twelve arguments, the three callback words and the arm flag are
/// printed literally.
pub unsafe fn init_bg_ctr_from_extent_box_80ada640(this: usize) {
    call12_f64x4(
        W95_FN_8007FA40,
        crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_534() as f64,
        crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_538() as f64,
        crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_53c() as f64,
        crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_540() as f64,
        (this + 0x548) as u32,
        this as u32,
        crate::platform::rel(W95_DESC_80ADA350),
        crate::platform::rel(W95_DESC_80ADA3B0),
        crate::platform::rel(W95_DESC_80ADA410),
        3,
        0,
        0,
    );
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_594(crate::platform::rel(W95_DESC_80ADA4B0));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_598(crate::platform::rel(W95_DESC_80ADA4E0));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_59c(crate::platform::rel(W95_DESC_80ADA510));
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_618(1);
    call1(W95_FN_8007F900, (this + 0x548) as u32);
}

/// Fills the half-extent block of the gate from the spawn nibble.
///
/// The four words `+0x62C..+0x638` hold `0.5 * first`, `-0.5 * second`,
/// `0.5 * first`, `0.5 * second`: the symmetric box around the centre. The
/// `+0x318`/`+0x31C` angle pair is `768.0` and `768.0 + 32.0 * index`, with the
/// two swapped when the `+0x4B99` side byte is set. `+0x320`/`+0x324` receive
/// the raw `0x43000000`/`0xC3000000` words and `+0xD0..+0xD8` the same
/// half-extent triple with a zero third component.
///
/// # Original
/// - Ghidra: `FUN_80ada6f0` at `0x80ADA6F0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada6f0_FUN_80ada6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: box width in world units.
/// - `second`: box depth in world units.
/// - `this`: the gate actor.
/// - `index`: spawn nibble `0..15` that selects the angle step.
///
/// # Side effects
/// Nine stores in the `+0x62C`, `+0x318` and `+0xD0` blocks.
///
/// # Safety
/// `this` must be a constructed gate actor.
///
/// # Confidence
/// medium - all constants were dumped from the image; the `2^52`-bias
/// conversion is reproduced as a plain `u32 as f64`, which is its meaning.
pub unsafe fn set_half_extents_and_visible_area_80ada6f0(first: f64, second: f64, this: usize, index: u32) {
    let half = W95_EXTENT_SCALE as f64;
    crate::game::layouts::DaEnPairObjChild::at(this).set_word_62c_f32((first * half) as f32);
    crate::game::layouts::DaEnPairObjChild::at(this).set_word_630_f32((-second * half) as f32);
    crate::game::layouts::DaEnPairObjChild::at(this).set_word_634_f32((first * half) as f32);
    crate::game::layouts::DaEnPairObjChild::at(this).set_word_638_f32((second * half) as f32);

    let stepped = W95_ANGLE_BASE + W95_ANGLE_STEP * index as f32;
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(f32::from_bits(W95_WORD_80B30A50));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(f32::from_bits(W95_WORD_80B30A54));
    if crate::game::layouts::DaEnPairObjChild::at(this as usize).unk_4b99() == 0 {
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(W95_ANGLE_BASE);
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(stepped);
    } else {
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(W95_ANGLE_BASE);
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(stepped);
    }

    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(f32::from_bits(W95_ZERO_80B30A48));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x((first * half) as f32);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y((-second * half) as f32);
}

/// Second deleting destructor of the gate class, identical to [`s_f_state_virtual_id_da_en_oneway_gate_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80adb3d0` at `0x80ADB3D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb3d0_FUN_80adb3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed actor of this class.
///
/// # Confidence
/// high - the body is byte-identical to [`s_f_state_virtual_id_da_en_oneway_gate_destruct`].
pub unsafe fn destruct_and_free_when_flagged_80adb3d0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W95_FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(W95_FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder of the gate's second destructor copy.
///
/// # Original
/// - Ghidra: `FUN_80adb4f0` at `0x80ADB4F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb4f0_FUN_80adb4f0.c`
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
pub unsafe fn call_interface_slot_18_80adb4f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80adb520` at `0x80ADB520` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb520_FUN_80adb520.c`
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
/// low - same literal reshuffle as [`call_interface_slot_18_80adb4f0`].
pub unsafe fn call_interface_slot_24_80adb520(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Updates the `+0x548` collision block.
///
/// # Original
/// - Ghidra: `FUN_80ada6e0` at `0x80ADA6E0` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada6e0_FUN_80ada6e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x548` is the collision block.
///
/// # Side effects
/// Calls the ledgered `d_bg_ctr_calc(this + 0x548)`.
///
/// # Safety
/// The block must be initialised.
///
/// # Confidence
/// high - the offset and the import addend `0x8007FDA0` are literal, and
/// `0x8007FDA0` is the ledgered collision-block update in `game::stage`.
pub unsafe fn forward_to_d_bg_ctr_calc_80ada6e0(this: usize) {
    let _ = call1(W140_FN_8007FDA0, (this + 0x548) as u32);
}
