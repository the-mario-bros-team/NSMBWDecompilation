//! `daEnOPNeedleUD_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the `0x4D88`-byte variant of the container.
///
/// The header is shared again, but the two tails differ: the `+0x4C30` region
/// is a two-element `0xA4`-byte array created through `0x802DC9A0` with
/// `0x8008C200`/`0x8008C260` as element constructor and destructor, and
/// `+0x4D78` is a two-element `8`-byte array whose constructor is the bare
/// `blr` stub `0x80A2FC30` and whose destructor is `0x80A00240`.
///
/// # Original
/// - Ghidra: `FUN_80ad69a0` at `0x80AD69A0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad69a0_FUN_80ad69a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4D88` bytes, initialises the shared header and both arrays.
///
/// # Safety
/// The allocator, the sub-object initialisers and the array helper must be
/// callable.
///
/// # Confidence
/// high - the size, both array descriptors and the final vtable are literal.
pub unsafe fn da_en_op_needle_ud_c_class_init() -> usize {
    let actor = call1(EN80_FN_801628C0, 0x4D88) as usize;
    if actor != 0 {
        call1(EN80_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5C250));
        call1(EN80_FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(EN80_FN_8016A2F0, (actor + 0x544) as u32);
        platform::write_u32(actor + 0x560, 0);
        platform::write_u32(actor + 0x564, crate::platform::rel(EN80_PTR_80B575B8));
        platform::write_u32(actor + 0x568, crate::platform::rel(EN80_PTR_80B56E48));
        platform::write_u32(actor + 0x56C, crate::platform::rel(EN80_PTR_80B575E8));
        platform::write_u32(actor + 0x570, crate::platform::rel(EN80_PTR_80B57600));
        platform::write_u32(actor + 0x574, (actor + 0x564) as u32);
        platform::write_u32(actor + 0x578, 0);
        call4(
            EN80_FN_8015FC90,
            (actor + 0x57C) as u32,
            (actor + 0x568) as u32,
            (actor + 0x56C) as u32,
            EN80_CB_80377A04,
        );
        platform::write_u32(actor + 0x564, crate::platform::rel(EN80_PTR_80B57588));
        call1(EN80_FN_8007F7A0, (actor + 0x5DC) as u32);
        call1(EN80_FN_80069020, (actor + 0x6DC) as u32);
        call5(
            EN80_FN_802DC9A0,
            (actor + 0x6F8) as u32,
            crate::platform::rel(EN65_FN_80AD5050),
            crate::platform::rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5C738));
        call5(
            EN80_FN_802DC9A0,
            (actor + 0x4C30) as u32,
            EN80_FN_8008C200 as u32,
            EN80_FN_8008C260 as u32,
            0xA4,
            2,
        );
        call5(
            EN80_FN_802DC9A0,
            (actor + 0x4D78) as u32,
            crate::platform::rel(0x80A2_FC30),
            crate::platform::rel(0x80A0_0240),
            8,
            2,
        );
    }
    actor
}

/// Steps the height word of the first node from the actor's side byte.
///
/// The side byte at `+0x4C2C` is sign-extended through the export's
/// `2^52 + 2^31` magic and scaled by `16.0f`, then written to `+0x4D20` with
/// `0.0f` in `+0x4D24` (the C stores the zero *after* computing the product,
/// so the read of the magic double happens first). The node at `+0x4CD4` is
/// then stepped through virtual slot `+0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80ad6ed0` at `0x80AD6ED0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6ed0_FUN_80ad6ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x4D40` instance; side byte `+0x4C2C`, node `+0x4CD4`,
///   model scale `+0x5C0`.
///
/// # Side effects
/// Writes `+0x4D20`/`+0x4D24` and runs one node virtual step.
///
/// # Safety
/// The node's vtable must be readable and its slot `+0x0C` callable.
///
/// # Confidence
/// medium - every offset and the scale are literal; the receiver of the
/// argument-less virtual call is `// inferred:` from the node it is taken from.
pub unsafe fn fn_80ad6ed0(this: usize) {
    let scale = read_f32(crate::platform::rel(EN80_DAT_80B309D4));
    let signed = platform::read_u8(this + 0x4C2C) as i8 as f32;
    platform::write_u32(this + 0x4D24, read_f32(crate::platform::rel(EN80_DAT_80B309C4)).to_bits());
    write_f32(this + 0x4D20, scale * signed + read_f32(this + 0x5C0));
    let node = (this + 0x4CD4) as u32;
    let vtable = platform::read_u32(node as usize) as usize;
    call1(platform::read_u32(vtable + 0x0C) as usize, node);
}

/// Second height step; it stores the raw model scale and drops the offset.
///
/// Here `+0x4D24` receives the word at `+0x5C0` unchanged and `+0x4D20`
/// receives only `16.0f * signed_byte(+0x4C2C)`.
///
/// # Original
/// - Ghidra: `FUN_80ad6f50` at `0x80AD6F50` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6f50_FUN_80ad6f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - `0x4D40` instance; side byte `+0x4C2C`, node `+0x4CD4`.
///
/// # Side effects
/// Writes `+0x4D20`/`+0x4D24` and runs one node virtual step.
///
/// # Safety
/// The node's vtable must be readable and its slot `+0x0C` callable.
///
/// # Confidence
/// medium - the stores are literal; the argument-less virtual call's receiver
/// is `// inferred:` from the node address it is read from.
pub unsafe fn fn_80ad6f50(this: usize) {
    let signed = platform::read_u8(this + 0x4C2C) as i8 as f32;
    platform::write_u32(this + 0x4D24, platform::read_u32(this + 0x5C0));
    write_f32(this + 0x4D20, read_f32(crate::platform::rel(EN80_DAT_80B309D4)) * signed);
    let node = (this + 0x4CD4) as u32;
    let vtable = platform::read_u32(node as usize) as usize;
    call1(platform::read_u32(vtable + 0x0C) as usize, node);
}

/// Steps both node heights of a larger sibling of the `0x4D40` class.
///
/// The first node at `+0x4D78` gets `0.0f` in `+0x4DC4` and the model word in
/// `+0x4DC8`; the second at `+0x4DD8` gets the `16.0f` side offset in
/// `+0x4E24` and the raw model word in `+0x4E28`. Each node is then stepped
/// through virtual slot `+0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80ad7260` at `0x80AD7260` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad7260_FUN_80ad7260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor with nodes at `+0x4D78`/`+0x4DD8`, side byte `+0x4C2C`
///   and model word `+0x5C0`.
///
/// # Side effects
/// Four word stores and two virtual steps.
///
/// # Safety
/// Both node vtables must be readable and their slot `+0x0C` callable.
///
/// # Confidence
/// medium - the offsets are literal; the owner class and the first node's
/// receiver are `// inferred:`.
pub unsafe fn fn_80ad7260(this: usize) {
    platform::write_u32(this + 0x4DC4, read_f32(crate::platform::rel(EN80_DAT_80B309C4)).to_bits());
    platform::write_u32(this + 0x4DC8, platform::read_u32(this + 0x5C0));
    let first = (this + 0x4D78) as u32;
    let first_vtable = platform::read_u32(first as usize) as usize;
    call1(platform::read_u32(first_vtable + 0x0C) as usize, first);

    let signed = platform::read_u8(this + 0x4C2C) as i8 as f32;
    platform::write_u32(this + 0x4E28, platform::read_u32(this + 0x5C0));
    write_f32(this + 0x4E24, read_f32(crate::platform::rel(EN80_DAT_80B309D4)) * signed);
    let second = (this + 0x4DD8) as u32;
    let second_vtable = platform::read_u32(second as usize) as usize;
    call1(platform::read_u32(second_vtable + 0x0C) as usize, second);
}

/// Scale/range installer of the `0x4C30` container actor.
///
/// # Original
/// - Ghidra: `FUN_80ad7310` at `0x80AD7310` (148 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ad7310_FUN_80ad7310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x4C30` is the range object and `+0x4C4C..+0x4C58`
///   its four fields.
/// - `scale`: the incoming `f1`, halved by `0x80B309B4`.
///
/// # Side effects
/// Installs the range on `+0x4C30`, writes `(0.5 * scale, 4.0, 0.5 * scale -
/// 1.0, 5.0)`, flushes it, then writes the two `+0x4CD4` fields.
///
/// # Safety
/// The `+0x4C30` range object must be live.
///
/// # Confidence
/// high - the halving multiply, the four stores and the flush are literal.
pub unsafe fn fn_80ad7310(this: usize, scale: f32) {
    let value = scale * read_f32(crate::platform::rel(W130_DAT_80B309B4));
    call3(
        W130_FN_8008C3E0,
        (this + 0x4C30) as u32,
        this as u32,
        crate::platform::rel(W130_DAT_80B30988) as u32,
    );
    write_f32(this + 0x4C4C, value);
    platform::write_u32(this + 0x4C50, platform::read_u32(crate::platform::rel(W130_DAT_80B309CC)));
    write_f32(this + 0x4C54, value - read_f32(crate::platform::rel(W130_DAT_80B309E0)));
    platform::write_u32(this + 0x4C58, platform::read_u32(crate::platform::rel(W130_DAT_80B309C0)));
    call1(W130_FN_8008C330, (this + 0x4C30) as u32);
    write_f32(this + 0x4CD4, value);
    platform::write_u32(this + 0x4CD8, platform::read_u32(crate::platform::rel(W130_DAT_80B309CC)));
}

/// Resets the `+0x4CD4` motion block through the ten-argument builder.
///
/// # Original
/// - Ghidra: `FUN_80ad6ca0` at `0x80AD6CA0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6ca0_FUN_80ad6ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x4CD4` is the motion record.
///
/// # Side effects
/// `0x800DB180(0,0,0,0,-22, this+0x4CD4, this, 0, 1, 0)` followed by
/// `0x800DAE80(this+0x4CD4)`.
///
/// # Safety
/// `this` must be live and both `main.dol` helpers callable.
///
/// # Confidence
/// medium - every register is set by this body, but both callees are
/// `main.dol` and unexported; their contracts come from the wave-130/133 notes.
pub unsafe fn fn_80ad6ca0(this: usize) {
    let zero = read_f32(crate::platform::rel(W137_DAT_80B309C4)) as f64;
    let neg22 = read_f32(crate::platform::rel(W137_DAT_80B309C8)) as f64;
    // The five `fmr` moves copy f1 into f2..f4, so the first four floats are the
    // same 0.0 word.
    let _ = w101_call10_f64x5(
        W137_FN_800DB180,
        zero,
        zero,
        zero,
        zero,
        neg22,
        (this + 0x4CD4) as u32,
        this as u32,
        0,
        1,
        0,
    );
    let _ = call1(W137_FN_800DAE80, (this + 0x4CD4) as u32);
}
