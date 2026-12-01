//! `daEnPairObjChild_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80adab80(this: usize) -> usize {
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
/// The record search [`fn_80ada570`] gates the whole body; [`fn_80ada5d0`]
/// copies the three spawn fields and yields the nibble that
/// [`fn_80ada6f0`] turns into the extent block. `0x800BFC60` then receives a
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
pub unsafe fn fn_80adac20(this: usize) {
    let record = fn_80ada570(this);
    if record == 0 {
        return;
    }

    let mut index = crate::platform::GuestLocal::<u32>::new( 0);
    fn_80ada5d0(this, record, (index.as_mut_ptr() as *mut u32) as usize);

    let dx = W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9A);
    let dy = W95_CELL_PITCH as f64 * w95_signed_byte(this + 0x4B9B);
    fn_80ada6f0(dx, dy, this, *index);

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
        platform::read_u32(vtable + 0xD4) as usize,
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
/// [`fn_80ada640`] installs the rectangle animator, the actor's `+0x284`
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
pub unsafe fn fn_80adad80(this: usize) {
    fn_80ada640(this);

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
pub unsafe fn fn_80adae60(this: usize) {
    let partner = call1(W95_FN_80162D00, platform::read_u32(this + 0x524)) as usize;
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
            platform::read_u32(vtable + 0xD4) as usize,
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
pub unsafe fn fn_80adaf50(this: usize) {
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_640(0xFFFF_FFFF);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_63c(0);
    crate::game::layouts::DaEnPairObjChild::at(this as usize).set_unk_644(crate::platform::rel(W95_DESC_80ADA9E0));
    call1(W95_FN_8007F950, (this + 0x548) as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x28C) as usize, this as u32);
}

/// Mirror of [`fn_80adae60`] with the two state words exchanged.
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
/// exactly as in [`fn_80adae60`].
pub unsafe fn fn_80adafc0(this: usize) {
    let partner = call1(W95_FN_80162D00, platform::read_u32(this + 0x524)) as usize;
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
            platform::read_u32(vtable + 0xD4) as usize,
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
