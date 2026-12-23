//! `daEnOP_c`: 18 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Restores the three words at `+0x6D0..+0x6D8`, steps the holder and calls
/// virtual slot `+0x288`.
///
/// # Original
/// - Ghidra: `FUN_80ad5c40` at `0x80AD5C40` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5c40_FUN_80ad5c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; words at `+0x6D0..+0x6D8`, holder at `+0x5DC`.
///
/// # Side effects
/// Three word copies, one holder step and one virtual call.
///
/// # Safety
/// The vtable at `+0x60` and the holder must be valid.
///
/// # Confidence
/// medium - the stores are literal; the roles of the three source words are
/// not established.
pub unsafe fn da_en_op_initialize_state_vanish(this: usize) {
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d0(platform::read_u32(crate::platform::rel(EN65_DAT_80B5C238) as usize));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d4(platform::read_u32(crate::platform::rel(EN65_DAT_80B5C23C) as usize));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d8(platform::read_u32(crate::platform::rel(EN65_PTR_80B5C240) as usize));
    call1(EN65_FN_8007F950, (this + 0x5DC) as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x288) as usize, this as u32);
}

// --- 132b.8 `0x80AD5CD0` contact-mask gate and two-state emitter burst ------

/// Mask-gated contact handler of the `0x4D40`-class container.
///
/// The two contact words `+0x358`/`+0x35C` are ANDed with the two masks behind
/// `0x8042A078`; when neither intersects, the body returns immediately.
/// Otherwise [`fn_80ad54a0`] integrates the sway, the class vtable slot `+0x280`
/// applies `16.0 * (s8)+0x4C2C` and `16.0 * (s8)+0x4C2D` as its two floats, and
/// the `+4` variant nibble selects one of two emitter states: bits 12-15 zero
/// returns after dispatching `0x80B766B0`; otherwise the `+0x564` display node
/// is stopped (bit 27 clear) or started (bit 27 set) before dispatching
/// `0x80B76730`.
///
/// # Original
/// - Ghidra: `FUN_80ad5cd0` at `0x80AD5CD0` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5cd0_FUN_80ad5cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x4D40`-class container; `+0x358`/`+0x35C` contact words,
///   `+0x4C2C`/`+0x4C2D` side bytes, `+0x564` display node, `+0x60` vtable.
///
/// # Side effects
/// Integrates the sway, applies two side offsets, starts or stops one display
/// node and dispatches one of the two state objects.
///
/// # Safety
/// `this`, its vtable and the mask pointer at `0x8042A078` must be live.
///
/// # Confidence
/// high - the mask read through the pointer, both `s8` side values and the
/// nibble/bit tests are literal in the export.
pub unsafe fn da_en_op_execute_state_vanish(this: usize) {
    let masks = platform::read_u32(0x8042_A078) as usize;
    let first = platform::read_u32(this + 0x358) & platform::read_u32(masks);
    let second = platform::read_u32(this + 0x35C) & platform::read_u32(masks + 4);
    if (first | second) == 0 {
        return;
    }

    platform::in_frame(crate::platform::rel(0x80AD_54A0u32), || fn_80ad54a0(this));
    let scale = read_f32(crate::platform::rel(0x80B3_0964));
    let side_left = scale * (crate::game::layouts::DaEnOP::at(this as usize).unk_4c2c() as i8 as f32);
    let side_right = scale * (crate::game::layouts::DaEnOP::at(this as usize).unk_4c2d() as i8 as f32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call3_f64_f64(
        platform::read_u32(vtable + 0x280) as usize,
        side_left as f64,
        side_right as f64,
        this as u32,
    );

    let word = platform::read_u32(this + 4);
    if (word >> 12) & 0xF == 0 {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_66B0),
        );
    } else if (word >> 27) & 1 == 0 {
        call1(W150_FN_800D79B0, (this + 0x564) as u32);
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_6730),
        );
    } else {
        call1(W150_FN_800D7980, (this + 0x564) as u32);
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_6730),
        );
    }
}


/// Allocating constructor of the `0x4C30`-byte container.
///
/// # Original
/// - Ghidra: `FUN_80ad4f40` at `0x80AD4F40` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4f40_FUN_80ad4f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4C30` bytes, installs the class vtable `0x80B5C250` at `+0x60`,
/// initialises the `+0x524` model block and the `+0x544` pool, fills four
/// sub-object words at `+0x564..+0x574`, initialises the `+0x57C` sub-object,
/// then creates the `+0x5DC` holder, the `+0x6DC` model block and the
/// `0x2290`-element `+0x6F8` container with `2` slots.
///
/// # Safety
/// The allocator and every sub-object initialiser must be available.
///
/// # Confidence
/// high - the size, all offsets, the vtable stores and the container call are
/// literal.
pub unsafe fn da_en_op_c_class_init() -> usize {
    let base = call1(EN65_FN_801628C0, 0x4C30) as usize;
    if base != 0 {
        call1(EN65_FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(EN65_VT_80B5C250));
        call1(EN65_FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(EN65_FN_8016A2F0, (base + 0x544) as u32);
        platform::write_u32(base + 0x560, 0);
        platform::write_u32(base + 0x564, crate::platform::rel(EN65_PTR_80B575B8));
        platform::write_u32(base + 0x568, crate::platform::rel(EN65_PTR_80B56E48));
        platform::write_u32(base + 0x56C, crate::platform::rel(EN65_PTR_80B575E8));
        platform::write_u32(base + 0x570, crate::platform::rel(EN65_PTR_80B57600));
        platform::write_u32(base + 0x574, (base + 0x564) as u32);
        platform::write_u32(base + 0x578, 0);
        call4(
            EN65_FN_8015FC90,
            (base + 0x57C) as u32,
            (base + 0x568) as u32,
            (base + 0x56C) as u32,
            EN65_FN_80377A04,
        );
        platform::write_u32(base + 0x564, crate::platform::rel(EN65_PTR_80B57588));
        call1(EN65_FN_8007F7A0, (base + 0x5DC) as u32);
        call1(EN65_FN_80069020, (base + 0x6DC) as u32);
        call5(
            EN65_FN_802DC9A0,
            (base + 0x6F8) as u32,
            crate::platform::rel(EN65_FN_80AD5050),
            crate::platform::rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
    }
    base
}

/// Creates the three fixed-capacity arrays of `0x84`-byte elements.
///
/// # Original
/// - Ghidra: `FUN_80ad5050` at `0x80AD5050` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5050_FUN_80ad5050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `elements` - start of the element storage (`9` slots at `+0x000`).
///
/// # Returns
/// `elements`.
///
/// # Side effects
/// Calls `0x802DC9A0` three times: `9` slots at `+0x000`, `0x36` slots at
/// `+0x4A4` and `4` slots at `+0x207C`, all with the element
/// constructor/destructor pair `0x80AD50E0`/`0x80AD5150`.
///
/// # Safety
/// The storage must hold `9 + 0x36 + 4` elements of `0x84` bytes.
///
/// # Confidence
/// high - the three calls and their slot counts are literal.
pub unsafe fn fn_80ad5050(elements: usize) -> usize {
    call5(
        EN65_FN_802DC9A0,
        elements as u32,
        crate::platform::rel(EN65_FN_80AD50E0),
        crate::platform::rel(EN65_FN_80AD5150),
        0x84,
        9,
    );
    call5(
        EN65_FN_802DC9A0,
        (elements + 0x4A4) as u32,
        crate::platform::rel(EN65_FN_80AD50E0),
        crate::platform::rel(EN65_FN_80AD5150),
        0x84,
        0x36,
    );
    call5(
        EN65_FN_802DC9A0,
        (elements + 0x207C) as u32,
        crate::platform::rel(EN65_FN_80AD50E0),
        crate::platform::rel(EN65_FN_80AD5150),
        0x84,
        4,
    );
    elements
}

/// Element constructor: animation object, `+0x40` sub-object, `+0x4C` pool.
///
/// # Original
/// - Ghidra: `FUN_80ad50e0` at `0x80AD50E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad50e0_FUN_80ad50e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element` - `0x84`-byte element to initialise.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Initialises the animation object at `+0x00`, installs the interim vtable
/// `0x803295D8` at `+0x40`, clears `+0x44`/`+0x48`, initialises the `+0x4C`
/// pool, clears `+0x68`, then installs the final vtable `0x80329548`.
///
/// # Safety
/// `element` must point to `0x84` writable bytes.
///
/// # Confidence
/// medium - every store is literal, but the export prints no argument for
/// `0x80169CD0`; the element itself is used as the receiver (inferred from the
/// matching `0x80169D20(element)` in the destructor).
pub unsafe fn fn_80ad50e0(element: usize) -> usize {
    // inferred: r3 still holds the element; Ghidra dropped the argument.
    call1(EN65_FN_80169CD0, element as u32);
    platform::write_u32(element + 0x40, EN65_VT_803295D8);
    platform::write_u32(element + 0x44, 0);
    platform::write_u32(element + 0x48, 0);
    call1(EN65_FN_8016A5E0, (element + 0x4C) as u32);
    platform::write_u32(element + 0x68, 0);
    platform::write_u32(element + 0x40, EN65_VT_80329548);
    element
}

/// Element destructor.
///
/// # Original
/// - Ghidra: `FUN_80ad5150` at `0x80AD5150` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5150_FUN_80ad5150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element` - element to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Destroys the `+0x40` sub-object and the animation object at `+0x00`, then
/// may call the heap release `0x802B9280`.
///
/// # Safety
/// `element` must be null or a live element.
///
/// # Confidence
/// high - the two destructor calls and the flag test are literal.
pub unsafe fn fn_80ad5150(element: usize, flags: i32) -> usize {
    if element != 0 {
        call2(EN65_FN_80166A70, (element + 0x40) as u32, 0xFFFF_FFFF);
        call2(EN65_FN_80169D20, element as u32, 0xFFFF_FFFF);
        if flags > 0 {
            call1(EN65_FN_802B9280, element as u32);
        }
    }
    element
}

/// Destroys the three element arrays.
///
/// # Original
/// - Ghidra: `FUN_80ad51c0` at `0x80AD51C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad51c0_FUN_80ad51c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `elements` - start of the element storage.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `elements`.
///
/// # Side effects
/// Calls `0x802DCA98` on the `4`-slot array at `+0x207C`, the `0x36`-slot
/// array at `+0x4A4` and the `9`-slot array at `+0x000`, in that order.
///
/// # Safety
/// The storage must match the one built by [`fn_80ad5050`].
///
/// # Confidence
/// high - the three calls, their order and their counts are literal.
pub unsafe fn fn_80ad51c0(elements: usize, flags: i32) -> usize {
    if elements != 0 {
        call4(
            EN65_FN_802DCA98,
            (elements + 0x207C) as u32,
            crate::platform::rel(EN65_FN_80AD5150),
            0x84,
            4,
        );
        call4(
            EN65_FN_802DCA98,
            (elements + 0x4A4) as u32,
            crate::platform::rel(EN65_FN_80AD5150),
            0x84,
            0x36,
        );
        call4(EN65_FN_802DCA98, elements as u32, crate::platform::rel(EN65_FN_80AD5150), 0x84, 9);
        if flags > 0 {
            call1(EN65_FN_802B9280, elements as u32);
        }
    }
    elements
}

/// Stores half-extents into the `+0x550..+0x55C` rectangle.
///
/// # Original
/// - Ghidra: `FUN_80ad5480` at `0x80AD5480` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5480_FUN_80ad5480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - extent along the first axis.
/// - `second` - extent along the second axis; negated when stored.
/// - `this` - object holding the rectangle.
///
/// # Side effects
/// Writes `0.0` to `+0x550`/`+0x554`, `first` to `+0x558` and `-second` to
/// `+0x55C`.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - four stores and the `0.0` word are literal; the caller passes
/// computed `double` values.
pub unsafe fn fn_80ad5480(first: f64, second: f64, this: usize) {
    let neutral = platform::read_u32(crate::platform::rel(EN65_DAT_80B30958));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_550(f32::from_bits(neutral));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_554(f32::from_bits(neutral));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_558(first as f32);
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_55c((-second) as f32);
}

/// Builds the four-point rectangle, installs the three callbacks and enables
/// the `+0x5DC` holder.
///
/// # Original
/// - Ghidra: `FUN_80ad54a0` at `0x80AD54A0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad54a0_FUN_80ad54a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; rectangle at `+0x550`, side byte at `+0x5D9`, offset at
///   `+0x5C0`, holder at `+0x5DC`.
///
/// # Side effects
/// Expands the rectangle on one axis by the `+0x5C0` offset (chosen by the
/// `+0x5D9` byte), installs the animator through `0x8007FA40`, writes the
/// three callbacks `0x80AD53C0`/`0x80AD53F0`/`0x80AD5420` into
/// `+0x628..+0x630`, sets `+0x6AC = 1` and enables the holder.
///
/// # Safety
/// All holders and the callback addresses must be valid.
///
/// # Confidence
/// medium - every store and the call shape are literal, but the roles of the
/// three callbacks and of the two axis pairs are inferred from the offsets.
pub unsafe fn fn_80ad54a0(this: usize) {
    let offset = crate::game::layouts::DaEnOP::at(this as usize).unk_5c0() as f64;
    let mut first = crate::game::layouts::DaEnOP::at(this as usize).unk_550() as f64;
    let mut second = crate::game::layouts::DaEnOP::at(this as usize).unk_554() as f64;
    let mut third = crate::game::layouts::DaEnOP::at(this as usize).unk_558() as f64;
    let mut fourth = crate::game::layouts::DaEnOP::at(this as usize).unk_55c() as f64;
    if crate::game::layouts::DaEnOP::at(this as usize).unk_5d9() == 0 {
        first = (first + offset) as f32 as f64;
        third = (third + offset) as f32 as f64;
    } else {
        second = (second + offset) as f32 as f64;
        fourth = (fourth + offset) as f32 as f64;
    }
    call12_f64x4(
        EN65_FN_8007FA40,
        first,
        second,
        third,
        fourth,
        (this + 0x5DC) as u32,
        this as u32,
        crate::platform::rel(EN65_FN_80AD5260),
        crate::platform::rel(EN65_FN_80AD52C0),
        crate::platform::rel(EN65_FN_80AD5320),
        3,
        0,
        0,
    );
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_628(crate::platform::rel(EN65_LAB_80AD53C0));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_62c(crate::platform::rel(EN65_LAB_80AD53F0));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_630(crate::platform::rel(EN65_LAB_80AD5420));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6ac(1);
    call1(EN65_FN_8007F900, (this + 0x5DC) as u32);
}

/// Stores the `+0x6C0..+0x6CC` rectangle scaled by `0.5`.
///
/// # Original
/// - Ghidra: `FUN_80ad5570` at `0x80AD5570` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5570_FUN_80ad5570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - extent along the first axis.
/// - `second` - extent along the second axis.
/// - `this` - object holding the rectangle.
///
/// # Side effects
/// Writes `0.0` to `+0x6C0`/`+0x6C4` and `0.5 * first`/`0.5 * second` to
/// `+0x6C8`/`+0x6CC`.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - the `0.0` and `0.5` words were read from the image and the four
/// stores are literal.
pub unsafe fn fn_80ad5570(first: f64, second: f64, this: usize) {
    let neutral = platform::read_u32(crate::platform::rel(EN65_DAT_80B30958));
    let half = platform::read_f32(crate::platform::rel(EN65_DAT_80B3095C)) as f64;
    platform::write_u32(this + 0x6C0, neutral);
    platform::write_u32(this + 0x6C4, neutral);
    platform::write_f32(this + 0x6C8, (half * first) as f32);
    platform::write_f32(this + 0x6CC, (half * second) as f32);
}

/// Switches the `+0x564` sub-object between its two controller states.
///
/// # Original
/// - Ghidra: `FUN_80ad55a0` at `0x80AD55A0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad55a0_FUN_80ad55a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; spawn word at `+0x04`, sub-object at `+0x564`, vtable at
///   `+0x60`.
///
/// # Side effects
/// With lane nibble `(word >> 12) & 0xF == 0` it only switches state to
/// `0x80B766B0`. Otherwise it selects the controller arm through
/// `0x800D7880`/`0x800D7980` (by bit 27 of the spawn word) and switches to
/// `0x80B76730`.
///
/// # Safety
/// The vtable and the sub-object must be valid.
///
/// # Confidence
/// high - both bit fields, the two writers and the two state addresses are
/// literal.
pub unsafe fn fn_80ad55a0(this: usize) {
    let spawn_word = crate::game::layouts::FBase::at(this as usize).params();
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    if ((spawn_word >> 0x0C) & 0xF) == 0 {
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN65_STATE_80B766B0),
        );
        return;
    }
    if ((spawn_word >> 0x1B) & 1) == 0 {
        call1(EN65_FN_800D7880, (this + 0x564) as u32);
    } else {
        call1(EN65_FN_800D7980, (this + 0x564) as u32);
    }
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        crate::platform::rel(EN65_STATE_80B76730),
    );
}

/// Publishes the current position into `+0x4C18..+0x4C20` with the side offset
/// applied.
///
/// # Original
/// - Ghidra: `FUN_80ad5630` at `0x80AD5630` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5630_FUN_80ad5630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; position at `+0xAC`, side byte at `+0x5D9`, offset at
///   `+0x5C0`.
///
/// # Side effects
/// Writes the possibly offset `x`/`z` pair and the unchanged `y` word.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// high - the axis selection and the three stores are literal.
pub unsafe fn fn_80ad5630(this: usize) {
    let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let mut z = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let offset = crate::game::layouts::DaEnOP::at(this as usize).unk_5c0();
    if crate::game::layouts::DaEnOP::at(this as usize).unk_5d9() == 0 {
        x += offset;
    } else {
        z += offset;
    }
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c18(x);
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c1c(z);
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c20(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
}

/// Updates the `+0x5DC` holder with the corner pair computed from the
/// rectangle and the side offset.
///
/// # Original
/// - Ghidra: `FUN_80ad5690` at `0x80AD5690` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5690_FUN_80ad5690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object; rectangle at `+0x550`, corner defaults at
///   `+0x65C..+0x668`, side byte at `+0x5D9`, offset at `+0x5C0`.
///
/// # Side effects
/// Builds two 2-float corners (one axis replaced by the offset rectangle when
/// the side byte is zero, the other otherwise), passes them to `0x8007FCC0`
/// and commits the holder with `0x8007FDA0`.
///
/// # Safety
/// The rectangle, the defaults and the holder must be valid.
///
/// # Confidence
/// high - the branch and the two vector arguments are literal; only the
/// holder-call roles are inferred from the call shape.
pub unsafe fn fn_80ad5690(this: usize) {
    let offset = crate::game::layouts::DaEnOP::at(this as usize).unk_5c0();
    let mut first_x = crate::game::layouts::DaEnOP::at(this as usize).unk_65c();
    let mut first_y = crate::game::layouts::DaEnOP::at(this as usize).unk_660();
    let mut second_x = crate::game::layouts::DaEnOP::at(this as usize).unk_664();
    let mut second_y = crate::game::layouts::DaEnOP::at(this as usize).unk_668();
    if crate::game::layouts::DaEnOP::at(this as usize).unk_5d9() == 0 {
        first_x = crate::game::layouts::DaEnOP::at(this as usize).unk_550() + offset;
        second_x = crate::game::layouts::DaEnOP::at(this as usize).unk_558() + offset;
    } else {
        first_y = crate::game::layouts::DaEnOP::at(this as usize).unk_554() + offset;
        second_y = crate::game::layouts::DaEnOP::at(this as usize).unk_55c() + offset;
    }
    let first = crate::platform::GuestLocal::new( [first_x, first_y]);
    let second = crate::platform::GuestLocal::new( [second_x, second_y]);
    call4(
        EN65_FN_8007FCC0,
        (this + 0x5DC) as u32,
        first.as_ptr() as u32,
        second.as_ptr() as u32,
        0,
    );
    call1(EN65_FN_8007FDA0, (this + 0x5DC) as u32);
}

/// Full destructor of the `0x4C30` container.
///
/// # Original
/// - Ghidra: `FUN_80ad5e70` at `0x80AD5E70` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad5e70_FUN_80ad5e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the `0x2290 x 2` container at `+0x6F8` with the array destructor
/// `0x80AD51C0`, the `+0x6DC` model block, the `+0x5DC` holder, releases the
/// `+0x57C` sub-object, destroys the `+0x544` pool and the `+0x524` model
/// block, runs the base teardown and may release the allocation.
///
/// # Safety
/// `this` must be a live object of this class.
///
/// # Confidence
/// high - every teardown call and the release flag are literal.
pub unsafe fn fn_80ad5e70(this: usize, flags: i32) -> usize {
    if this != 0 {
        // observed: the export tests `this + 0x6DC`, which is always non-null.
        if this + 0x6DC != 0 {
            call4(
                EN65_FN_802DCA98,
                (this + 0x6F8) as u32,
                crate::platform::rel(EN65_FN_80AD51C0),
                0x2290,
                2,
            );
            call2(EN65_FN_80069060, (this + 0x6DC) as u32, 0xFFFF_FFFF);
        }
        call2(EN65_FN_8007F810, (this + 0x5DC) as u32, 0xFFFF_FFFF);
        // observed: two guards, a null `this` check (`-0x564`) and `+0x57C`.
        if this != 0usize.wrapping_sub(0x564) && this + 0x57C != 0 {
            call2(EN65_FN_8015F9F0, (this + 0x57C) as u32, 0);
        }
        call2(EN65_FN_8016A340, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(EN65_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(EN65_FN_80095130, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_80162920, this as u32);
        }
    }
    this
}

/// Deleting-destructor copy of the `0x4C30` family.
///
/// # Original
/// - Ghidra: `FUN_80ad6200` at `0x80AD6200` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6200_FUN_80ad6200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy; may be null.
/// - `flags` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `this`, as the deleting-destructor convention requires.
///
/// # Side effects
/// Runs the base destructor and, for `flags > 0`, frees the object.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, the base call and the guarded release are literal.
pub unsafe fn s_f_state_virtual_id_da_en_op_destruct(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN80_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN80_FN_802B9280, this as u32);
        }
    }
    this
}

/// First 48-byte argument-swapping forwarder of the `0x80AD6200` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80ad6320` at `0x80AD6320` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6320_FUN_80ad6320.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established, and the hidden `r12` this-adjust is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_op_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte forwarder, identical to [`s_f_state_id_da_en_op_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80ad6350` at `0x80AD6350` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6350_FUN_80ad6350.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_op_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_op_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// 9-cell grid spawn.
///
/// # Original
/// - Ghidra: `FUN_80ad5760` at `0x80AD5760` (500 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad5760_FUN_80ad5760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned grid actor; `+4` is the task word, `+0x564` the grid
///   parameters, `+0x4C2C`/`+0x4C2D` the column/row counts, `+0x6DC` the cell
///   emitter and `+0x6D0..+0x6D8` the copied three-word block.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes `+0xB4 = -256`, installs the five nibble parameters, clamps both
/// counts to at least 2, derives the two grid extents, runs the three spawn
/// helpers and the `+0x280` vtable call, writes the `0x80B3096*`/`0x80B30970`
/// offsets, copies the `0x80B5C22C` block and emits the cell record through
/// `0x800BFC60`.
///
/// # Safety
/// The `+0x60` vtable and its `+0x280`/`+0x28C`/`+0x290` slots must be live.
///
/// # Confidence
/// high - every shift, clamp and constant is literal; the two `psq_st qr0`
/// pairs only spill `f31`/`f30`.
pub unsafe fn fn_80ad5760(this: usize) -> i32 {
    let task = platform::read_u32(this + 4);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(W130_DAT_80B30960)));
    call6(
        W130_FN_800D77D0,
        (this + 0x564) as u32,
        (task >> 12) & 0xF,
        (task >> 24) & 3,
        (task >> 16) & 0xF,
        (task >> 20) & 0xF,
        (task >> 8) & 3,
    );

    // 0x80AD57C0: `((task & 0xF) + 1)` clamped to a minimum of two columns.
    let columns = ((task & 0xF) + 1) as u8;
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c2c(columns);
    if (columns as i8 as i32) < 2 {
        crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c2c(2);
    }
    // 0x80AD57E4: the same clamp for the row count from bits 4..7.
    let rows = (((task >> 4) & 0xF) + 1) as u8;
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c2d(rows);
    if (rows as i8 as i32) < 2 {
        crate::game::layouts::DaEnOP::at(this as usize).set_unk_4c2d(2);
    }

    // 0x80AD580C: the two extents are `16 * count`.
    let cell = read_f32(crate::platform::rel(W130_DAT_80B30964));
    let extent_x = cell * crate::game::layouts::DaEnOP::at(this as usize).unk_4c2c() as i8 as f32;
    let extent_z = cell * crate::game::layouts::DaEnOP::at(this as usize).unk_4c2d() as i8 as f32;
    call3_f64_f64(crate::platform::rel(W130_FN_80AD5480), extent_x as f64, extent_z as f64, this as u32);
    call1(crate::platform::rel(W130_FN_80AD54A0), this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    let _ = call3_f64_f64(
        platform::read_u32(vtable + 0x280) as usize,
        extent_x as f64,
        extent_z as f64,
        this as u32,
    );
    call3_f64_f64(crate::platform::rel(W130_FN_80AD5570), extent_x as f64, extent_z as f64, this as u32);

    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(W130_DAT_80B30968)));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(W130_DAT_80B3096C)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(W130_DAT_80B30970)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(W130_DAT_80B30970)));

    // 0x80AD58C0: 12-byte block copied from the in-REL data word triple.
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d0(platform::read_u32(crate::platform::rel(W130_DAT_80B5C22C)));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d4(platform::read_u32(crate::platform::rel(W130_DAT_80B5C230)));
    crate::game::layouts::DaEnOP::at(this as usize).set_unk_6d8(platform::read_u32(crate::platform::rel(W130_DAT_80B5C234)));

    // 0x80AD58E4: `0x290` first, then `0x28C` (the export's order).
    let vtable = platform::read_u32(this + crate::game::layouts::DaEnOP::OFFSET_VPTR) as usize;
    let cells = call1(platform::read_u32(vtable + 0x290) as usize, this as u32);
    let kind = call1(platform::read_u32(vtable + 0x28C) as usize, this as u32) & 0xFFFF;
    let _ = w130_call6_f64(
        W130_FN_800BFC60,
        read_f32(crate::platform::rel(W130_DAT_80B30958)) as f64,
        (this + 0x6DC) as u32,
        crate::game::layouts::DaEnOP::at(this as usize).unk_4c2c() as i8 as i32 as u32,
        crate::game::layouts::DaEnOP::at(this as usize).unk_4c2d() as i8 as i32 as u32,
        kind,
        cells,
    );
    1
}
