//! `dCc_c`: 19 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DCc, DCcStageFieldsS, MVec2, SCcDataS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008D3D0 / 0x8008D820
// ---------------------------------------------------------------------------

/// Classifies a point against a 2-D segment ordered along x.
///
/// The two endpoints are `a` and `b` (each two floats). A point outside the
/// `a.x..b.x` span returns `0xFFFFFFFF`. Inside the span the segment's y at the
/// point's x is evaluated and the point is classified as `3` when it lies at
/// or above that line, `2` when below.
///
/// # Original
/// - Ghidra: `FUN_8008d3d0` at `0x8008D3D0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008d3d0_FUN_8008d3d0.c`
/// - observed: `if ((x < a[0]) || (b[0] < x)) return -1;` else
///   `y <= (float)((float)(x - a[0]) * (b[1]-a[1])) / (b[0]-a[0]) + a[1]`
///   selects `3`, otherwise `2`.
///
/// # Arguments
/// - `x`, `y`: query point (original parameters are doubles).
/// - `a`, `b`: addresses of two `[x, y]` float pairs.
///
/// # Returns
/// `0xFFFFFFFF` outside the x span, `3` above/on the line, `2` below it.
///
/// # Safety
/// `a` and `b` must each be readable for eight bytes.
///
/// # Confidence
/// medium - the branches and comparisons are observed; "segment side" is
/// inferred from the four call sites in `0x8008D460`, which pass pairs of
/// region corners.
pub unsafe fn segment_side_x(x: f64, y: f64, a: usize, b: usize) -> u32 {
    let m_vec2 = MVec2::at(a);
    let m_vec2_view = MVec2::at(b);
    let ax = m_vec2.x() as f64;
    let bx = m_vec2_view.x() as f64;
    if x < ax || bx < x {
        return 0xffff_ffff;
    }
    // observed: the interpolation is single precision, left to right:
    // ((x - a.x) * (b.y - a.y)) / (b.x - a.x) + a.y.
    let dx = (x - ax) as f32;
    let line = (dx * (m_vec2_view.y() - m_vec2.y())) / (m_vec2_view.x() - m_vec2.x())
        + m_vec2.y();
    if !((line as f64) < y) {
        3
    } else {
        2
    }
}

/// Classifies a point against a 2-D segment ordered along y.
///
/// The two endpoints are `a` and `b` (each two floats). A point outside the
/// `b.y..a.y` span returns `0xFFFFFFFF`. Inside the span the segment's x at the
/// point's y is evaluated; the return is `0` when that x is below the point's
/// x and `1` otherwise (the original computes this through
/// `countLeadingZeros` of the comparison result).
///
/// # Original
/// - Ghidra: `FUN_8008d820` at `0x8008D820` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008d820_FUN_8008d820.c`
/// - observed: `if ((a[1] < y) || (y < b[1])) return -1;` else
///   `uVar1 = countLeadingZeros((double)((y - b[1]) * (a[0]-b[0])) /
///   (a[1]-b[1]) + b[0] < x); return uVar1 >> 5;`.
///
/// # Arguments
/// - `x`, `y`: query point.
/// - `a`, `b`: addresses of two `[x, y]` float pairs.
///
/// # Returns
/// `0xFFFFFFFF` outside the y span, otherwise `0` or `1`.
///
/// # Safety
/// `a` and `b` must each be readable for eight bytes.
///
/// # Confidence
/// medium - the arithmetic and the leading-zero trick are observed; the
/// segment-side role is inferred from the call sites in `0x8008D8B0`.
pub unsafe fn segment_side_y(x: f64, y: f64, a: usize, b: usize) -> u32 {
    let m_vec2 = MVec2::at(a);
    let m_vec2_view = MVec2::at(b);
    let ay = m_vec2.y() as f64;
    let by = m_vec2_view.y() as f64;
    if ay < y || y < by {
        return 0xffff_ffff;
    }
    // observed: ((y - b.y) * (a.x - b.x)) / (a.y - b.y) + b.x, in f32.
    let dy = (y - by) as f32;
    let line = (dy * (m_vec2.x() - m_vec2_view.x())) / (m_vec2.y() - m_vec2_view.y())
        + m_vec2_view.x();
    let less = (line as f64) < x;
    (less as u32).leading_zeros() >> 5
}

/// Constructs a collision area in caller-provided storage.
///
/// Installs the vtable, clears the `+0x08`/`+0x10`/`+0x14` words, marks the
/// object unlinked, sets the default path flag and resets the contact state.
///
/// # Original
/// - Ghidra: `FUN_8008c200` at `0x8008C200` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c200_FUN_8008c200.c`
/// - observed: vtable `0x80310DF0`; `+0x10`, `+0x14`, `+0x08` and `+0xA2`
///   zero; `+0x9F = 1`; `+0xA0 = 0`; then `FUN_8008c2c0(this)`.
///
/// # Arguments
/// - `this`: address of at least 0xA3 writable bytes; the caller owns the
///   storage (0xA8 is the inferred aligned allocation size).
///
/// # Returns
/// `this`, for chaining.
///
/// # Side effects
/// Writes the vtable and the fields listed above, then resets `+0x50..+0x8C`.
///
/// # Safety
/// `this..this+0xA3` must be writable.
///
/// # Confidence
/// high - every store and the tail call are visible in the Ghidra body.
pub unsafe fn collision_area_construct(this: usize) -> usize {
    write_u32(this + DCc::OFFSET_VPTR, COLLISION_AREA_VTABLE as u32);
    crate::game::layouts::DCc::at(this as usize).set_unk_10(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_14(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_a2(0);
    DCc::at(this).set_unk_8(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_9f(1);
    crate::game::layouts::DCc::at(this as usize).set_unk_a0(0);
    platform::call1(COLLISION_AREA_RESET, this as u32);
    this
}

/// Destroys a collision area and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_8008c260` at `0x8008C260` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c260_FUN_8008c260.c`
/// - observed: if non-null, reinstall the vtable, call `FUN_8008c380(this)`,
///   then `FUN_802b9280(this, size)` when `size > 0`; return `this`.
///
/// # Arguments
/// - `this`: collision area, or `0`.
/// - `size`: byte size passed to the deleting destructor; `> 0` frees.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Unlinks the area and, when `size > 0`, releases its storage.
///
/// # Safety
/// A non-null `this` must be a live collision area and `size` must be the
/// allocation size when non-zero.
///
/// # Confidence
/// high - null test, unlink order and deleting-destructor shape are observed.
pub unsafe fn collision_area_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        write_u32(this + DCc::OFFSET_VPTR, COLLISION_AREA_VTABLE as u32);
        platform::call1(COLLISION_AREA_UNREGISTER, this as u32);
        if size > 0 {
            // observed: Ghidra prints `FUN_802b9280()` with no arguments; the
            // registers still hold `(this, size)` at the call site.
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

/// Clears the per-contact state of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c2c0` at `0x8008C2C0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c2c0_FUN_8008c2c0.c`
/// - observed: `+0x98`, `+0x9A`, `+0x9C` = 0; `+0xA1 &= ~2`; 16 dwords at
///   `+0x50, +0x70, +0x54, +0x74, ... +0x6C, +0x8C` are set to `0.0f`.
///
/// # Arguments
/// - `this`: collision area.
///
/// # Side effects
/// Writes the contact flags and the sixteen separation accumulators.
///
/// # Safety
/// `this..this+0xA3` must be writable.
///
/// # Confidence
/// high - the offset list and the `0.0f` source constant are observed.
pub unsafe fn collision_area_reset(this: usize) {
    crate::game::layouts::DCc::at(this as usize).set_unk_98(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_9a(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_9c(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_a1(crate::game::layouts::DCc::at(this as usize).unk_a1() & 0xfd);
    // observed: one global load feeds all sixteen accumulator stores.
    let zero = read_u32(F_COLLISION_ZERO);
    for offset in [
        DCc::OFFSET_UNK_50,
        DCc::OFFSET_UNK_70,
        DCc::OFFSET_UNK_50 + 4,
        DCc::OFFSET_UNK_70 + 4,
        DCc::OFFSET_UNK_50 + 8,
        DCc::OFFSET_UNK_70 + 8,
        DCc::OFFSET_UNK_50 + 12,
        DCc::OFFSET_UNK_70 + 12,
        DCc::OFFSET_UNK_50 + 16,
        DCc::OFFSET_UNK_70 + 16,
        DCc::OFFSET_UNK_50 + 20,
        DCc::OFFSET_UNK_70 + 20,
        DCc::OFFSET_UNK_50 + 24,
        DCc::OFFSET_UNK_70 + 24,
        DCc::OFFSET_UNK_50 + 28,
        DCc::OFFSET_UNK_70 + 28,
    ] {
        crate::game::layouts::RecCollisionAreaResetThis::at(this as usize).set_unk_0(offset, zero);
    }
}

/// Adds a collision area to the front of the global list.
///
/// # Original
/// - Ghidra: `FUN_8008c330` at `0x8008C330` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c330_FUN_8008c330.c`
/// - observed: if `+0xA2 != 0` return; `+0x10 = head`; `head = this`;
///   when the old head is null set `+0x14 = tail` and `tail = this`, otherwise
///   splice through `[old_head+0x14]`; finally `+0xA2 = 1`.
///
/// # Arguments
/// - `this`: collision area.
///
/// # Side effects
/// Writes the `r13-0x5820` head/tail slots and the object's list links.
///
/// # Safety
/// `this` must be a live collision area and the global list must be consistent.
///
/// # Confidence
/// high - all four list-pointer stores are observed.
pub unsafe fn collision_area_register(this: usize) {
    if crate::game::layouts::DCc::at(this as usize).unk_a2() != 0 {
        return;
    }
    let old_head = read_u32(G_COLLISION_AREA_HEAD) as usize;
    crate::game::layouts::DCc::at(this as usize).set_unk_10(old_head as u32);
    write_u32(G_COLLISION_AREA_HEAD, this as u32);
    if old_head == 0 {
        crate::game::layouts::DCc::at(this as usize).set_unk_14(read_u32(G_COLLISION_AREA_TAIL));
        write_u32(G_COLLISION_AREA_TAIL, this as u32);
    } else {
        crate::game::layouts::DCc::at(this as usize).set_unk_14(DCc::at(old_head).unk_14());
        DCc::at(old_head).set_unk_14(this as u32);
    }
    crate::game::layouts::DCc::at(this as usize).set_unk_a2(1);
}

/// Removes a collision area from the global list.
///
/// # Original
/// - Ghidra: `FUN_8008c380` at `0x8008C380` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c380_FUN_8008c380.c`
/// - observed: if `+0xA2 == 0` return; fix up the head/tail or the neighbour
///   links, clear `+0x10`/`+0x14`, then clear `+0xA2`.
///
/// # Arguments
/// - `this`: collision area.
///
/// # Side effects
/// Writes the global head/tail and both neighbour link fields.
///
/// # Safety
/// `this` must be linked or unlinked consistently with `+0xA2`.
///
/// # Confidence
/// high - each branch is a direct list unlink.
pub unsafe fn collision_area_unregister(this: usize) {
    if crate::game::layouts::DCc::at(this as usize).unk_a2() == 0 {
        return;
    }
    let prev = crate::game::layouts::DCc::at(this as usize).unk_10() as usize;
    let next = crate::game::layouts::DCc::at(this as usize).unk_14() as usize;
    if prev == 0 {
        write_u32(G_COLLISION_AREA_TAIL, next as u32);
    } else {
        DCc::at(prev).set_unk_14(next as u32);
    }
    if next == 0 {
        write_u32(G_COLLISION_AREA_HEAD, prev as u32);
    } else {
        DCc::at(next).set_unk_10(prev as u32);
    }
    crate::game::layouts::DCc::at(this as usize).set_unk_10(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_14(0);
    crate::game::layouts::DCc::at(this as usize).set_unk_a2(0);
}

/// Copies one external descriptor into a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c3e0` at `0x8008C3E0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c3e0_FUN_8008c3e0.c`
/// - observed: `+0x04 = owner`; `+0x1C..+0x28` = the four dwords at
///   descriptor `+0x00..+0x0C`; `+0x2C`/`+0x2D` = descriptor `+0x10`/
///   `+0x11`; `+0x30`/`+0x34` = descriptor `+0x14`/`+0x18`;
///   `+0x38` = the `u16` at `+0x1C`; `+0x3C` = the dword at `+0x20`;
///   `+0xA1 = 0`.
///
/// # Arguments
/// - `this`: collision area.
/// - `owner`: value stored in the owner slot (`+0x04`).
/// - `descriptor`: 0x24-byte source block, as a raw address.
///
/// # Side effects
/// Overwrites the geometric and callback fields of the area.
///
/// # Safety
/// `descriptor..descriptor+0x24` must be readable; `this` must be writable.
///
/// # Confidence
/// high - every field copy is explicit in the Ghidra body; the descriptor is
/// only known by offsets, not by a class name.
pub unsafe fn collision_area_set_descriptor(this: usize, owner: u32, descriptor: usize) {
    let cc_data = SCcDataS::at(descriptor);
    DCc::at(this).set_owner(owner);
    crate::game::layouts::DCc::at(this as usize).set_unk_1c(f32::from_bits(cc_data.unk_0()));
    crate::game::layouts::DCc::at(this as usize).set_unk_20(f32::from_bits(cc_data.unk_4()));
    crate::game::layouts::DCc::at(this as usize).set_unk_24(f32::from_bits(cc_data.unk_8()));
    crate::game::layouts::DCc::at(this as usize).set_unk_28(f32::from_bits(cc_data.unk_c()));
    crate::game::layouts::DCc::at(this as usize).set_unk_2c(cc_data.unk_10());
    crate::game::layouts::DCc::at(this as usize).set_unk_2d(cc_data.unk_11());
    crate::game::layouts::DCc::at(this as usize).set_unk_30(cc_data.unk_14());
    crate::game::layouts::DCc::at(this as usize).set_unk_34(cc_data.unk_18());
    crate::game::layouts::DCc::at(this as usize).set_unk_38(cc_data.unk_1c());
    crate::game::layouts::DCc::at(this as usize).set_unk_3c(cc_data.unk_20());
    crate::game::layouts::DCc::at(this as usize).set_unk_a1(0);
}

/// Initialises a collision area from a descriptor and a path flag.
///
/// # Original
/// - Ghidra: `FUN_8008c440` at `0x8008C440` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c440_FUN_8008c440.c`
/// - observed: `FUN_8008c3e0(this, owner, descriptor)` (registers preserved),
///   then `+0x9F = flag`.
///
/// # Arguments
/// - `this`: collision area.
/// - `owner`: owner value.
/// - `descriptor`: 0x24-byte source block.
/// - `flag`: value stored at `+0x9F`.
///
/// # Safety
/// The descriptor must be readable and `this` writable.
///
/// # Confidence
/// medium - the three forwarded arguments are not printed by Ghidra; they are
/// taken from the unchanged `r3`/`r4`/`r5` at the call site.
pub unsafe fn collision_area_init(this: usize, owner: u32, descriptor: usize, flag: u8) {
    platform::call3(
        COLLISION_AREA_SET_DESCRIPTOR,
        this as u32,
        owner,
        descriptor as u32,
    );
    crate::game::layouts::DCc::at(this as usize).set_unk_9f(flag);
}

/// Returns the right edge of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c4d0` at `0x8008C4D0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c4d0_FUN_8008c4d0.c`
/// - observed: `f32@+0x28 + f32@+0x20 + f32@([+0x04]+0xB0)`.
///
/// # Confidence
/// high - three loads and two adds; "right edge" is inferred from the sign of
/// the half extent in [`collision_area_min_x`].
pub unsafe fn collision_area_max_x(this: usize) -> f32 {
    crate::game::layouts::DCc::at(this as usize).unk_28() + crate::game::layouts::DCc::at(this as usize).unk_20() + DBaseActor::at(DCc::at(this).owner() as usize).pos().y()
}

/// Returns the left edge of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c4f0` at `0x8008C4F0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c4f0_FUN_8008c4f0.c`
/// - observed: `(f32@+0x20 + f32@([+0x04]+0xB0)) - f32@+0x28`.
///
/// # Confidence
/// high - the subtraction order is explicit.
pub unsafe fn collision_area_min_x(this: usize) -> f32 {
    (crate::game::layouts::DCc::at(this as usize).unk_20() + DBaseActor::at(DCc::at(this).owner() as usize).pos().y())
        - crate::game::layouts::DCc::at(this as usize).unk_28()
}

/// Returns the centre x of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c510` at `0x8008C510` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c510_FUN_8008c510.c`
/// - observed: `f32@+0x20 + f32@([+0x04]+0xB0)`.
///
/// # Confidence
/// high - one load pair and one add.
pub unsafe fn collision_area_center_x(this: usize) -> f32 {
    crate::game::layouts::DCc::at(this as usize).unk_20() + DBaseActor::at(DCc::at(this).owner() as usize).pos().y()
}

/// Returns the top edge of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c530` at `0x8008C530` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c530_FUN_8008c530.c`
/// - observed: `f32@+0x24 + f32@+0x1C + f32@([+0x04]+0xAC)`.
///
/// # Confidence
/// high - three loads and two adds.
pub unsafe fn collision_area_max_y(this: usize) -> f32 {
    crate::game::layouts::DCc::at(this as usize).unk_24() + crate::game::layouts::DCc::at(this as usize).unk_1c() + DBaseActor::at(DCc::at(this).owner() as usize).pos().x()
}

/// Returns the bottom edge of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c550` at `0x8008C550` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c550_FUN_8008c550.c`
/// - observed: `(f32@+0x1C + f32@([+0x04]+0xAC)) - f32@+0x24`.
///
/// # Confidence
/// high - the subtraction order is explicit.
pub unsafe fn collision_area_min_y(this: usize) -> f32 {
    (crate::game::layouts::DCc::at(this as usize).unk_1c() + DBaseActor::at(DCc::at(this).owner() as usize).pos().x())
        - crate::game::layouts::DCc::at(this as usize).unk_24()
}

/// Returns the centre y of a collision area.
///
/// # Original
/// - Ghidra: `FUN_8008c570` at `0x8008C570` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c570_FUN_8008c570.c`
/// - observed: `f32@+0x1C + f32@([+0x04]+0xAC)`.
///
/// # Confidence
/// high - one load pair and one add.
pub unsafe fn collision_area_center_y(this: usize) -> f32 {
    crate::game::layouts::DCc::at(this as usize).unk_1c() + DBaseActor::at(DCc::at(this).owner() as usize).pos().x()
}

/// Tests two collision areas and optionally records the contact masks.
///
/// This is the shape-dispatched overlap test. It rejects self/owner pairs,
/// checks the area's mask words, then calls the handler selected by the two
/// `+0x9E` shape bytes. When a handler reports a hit and `resolve != 0`, the
/// `0x40000` "already resolved" bits gate the `+0x98..+0x9C` mask updates and
/// the optional `+0x3C` callbacks. The result is whether the first area's
/// `+0x98` mask became non-zero.
///
/// # Original
/// - Ghidra: `FUN_8008c6e0` at `0x8008C6E0` (756 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008c6e0_FUN_8008c6e0.c`
/// - observed: the `0x80310DB0` table is indexed by
///   `b.+0x9E * 4 + a.+0x9E` and the handler gets `(a, b)`; callbacks at
///   `+0x3C` are called `(a, b)` first and `(b, a)` second; the default result
///   is `-(u16 a.+0x98) >> 31`.
///
/// # Arguments
/// - `a`: first collision area.
/// - `b`: second collision area.
/// - `resolve`: when `0`, a handler hit immediately returns `1`; when non-zero,
///   the masks/callbacks are updated first.
///
/// # Returns
/// `1` when the areas interacted, `0` otherwise.
///
/// # Side effects
/// May OR bits into `+0x98`/`+0x9A`/`+0x9C` of both areas and invoke both
/// optional callbacks.
///
/// # Safety
/// Both pointers must be live collision areas (fields through `+0xA2`) and the
/// handler selected by the shape bytes must accept `(area, area)`.
///
/// # Confidence
/// medium - the control flow and offsets are observed; the meaning of the mask
/// bits and the shape indices is inferred, and the class is unnamed.
pub unsafe fn collision_area_overlap(a: usize, b: usize, resolve: i32) -> u32 {
    let cc = DCc::at(a);
    let cc_view = DCc::at(b);
    if a == b {
        return 0;
    }
    if cc.owner() == cc_view.owner() {
        return 0;
    }
    if cc.owner() == cc_view.unk_8() {
        return 0;
    }
    if cc_view.owner() == cc.unk_8() {
        return 0;
    }
    if (cc_view.unk_a1() & 2) != 0 || (cc.unk_a1() & 2) != 0 {
        return 0;
    }
    if (cc_view.unk_9f() & cc.unk_9f()) == 0 {
        return 0;
    }
    if cc_view.unk_a0() != cc.unk_a0() {
        return 0;
    }
    let a_bit = 1u32.wrapping_shl(crate::game::layouts::RecCollisionAreaOverlapA::at(a as usize).unk_2c() >> 24);
    let a_in_b = cc_view.unk_30() & a_bit;
    let b_bit = 1u32.wrapping_shl(crate::game::layouts::RecCollisionAreaOverlapB::at(b as usize).unk_2c() >> 24);
    let b_34 = cc_view.unk_34();
    let b_38 = crate::game::layouts::RecCollisionAreaOverlapB::at(b as usize).unk_38();
    let b_callback = cc_view.unk_3c();
    let a_34 = cc.unk_34();
    let a_38 = crate::game::layouts::RecCollisionAreaOverlapA::at(a as usize).unk_38();
    let a_callback = cc.unk_3c();
    if a_in_b != 0 {
        let b_in_a = cc.unk_30() & b_bit;
        if b_in_a != 0 {
            let b_16_bit = 1u32.wrapping_shl((crate::game::layouts::RecCollisionAreaOverlapB::at(b as usize).unk_2c() >> 16) & 0xff);
            let a_16_bit = 1u32.wrapping_shl((crate::game::layouts::RecCollisionAreaOverlapA::at(a as usize).unk_2c() >> 16) & 0xff);
            if (a_in_b & 2) == 0 || (a_16_bit & b_34) != 0 {
                if (b_in_a & 2) == 0 || (b_16_bit & a_34) != 0 {
                    // observed 0x8008C884..0x8008C8B0: the row is `b.+0x9E`
                    // (`<< 4`), the column `a.+0x9E` (`<< 2`), and the handler
                    // gets `(r3 = a, r4 = b)`.
                    let index =
                        cc_view.unk_9e() as usize * 4 + cc.unk_9e() as usize;
                    let handler = crate::game::layouts::GlbCollisionDispatchTableAt80310db0::at(COLLISION_DISPATCH_TABLE as usize).unk_0(index) as usize;
                    let hit = platform::call2(handler, a as u32, b as u32);
                    if hit != 0 {
                        if resolve == 0 {
                            return 1;
                        }
                        if (a_38 & 0x40000) == 0 {
                            cc_view.set_unk_98(cc_view.unk_98() | a_bit as u16);
                            if (b_34 & a_16_bit) != 0 {
                                cc_view.set_unk_9c(cc_view.unk_9c() | (b_34 & a_16_bit) as u16);
                            }
                            if (b_16_bit & a_34) != 0 {
                                cc_view.set_unk_9a(cc_view.unk_9a() | (b_16_bit & a_34) as u16);
                            }
                        }
                        if (b_38 & 0x40000) == 0 {
                            cc.set_unk_98(cc.unk_98() | b_bit as u16);
                            if (b_34 & a_16_bit) != 0 {
                                cc.set_unk_9a(cc.unk_9a() | (b_34 & a_16_bit) as u16);
                            }
                            if (b_16_bit & a_34) != 0 {
                                cc.set_unk_9c(cc.unk_9c() | (b_16_bit & a_34) as u16);
                            }
                        }
                        // observed 0x8008C964..0x8008C9A8: `a`'s callback runs
                        // first.
                        if (b_38 & 0x40000) == 0 && a_callback != 0 {
                            platform::call2(a_callback as usize, a as u32, b as u32);
                        }
                        if (a_38 & 0x40000) == 0 && b_callback != 0 {
                            platform::call2(b_callback as usize, b as u32, a as u32);
                        }
                    }
                } else {
                    return 0;
                }
            } else {
                return 0;
            }
        }
    }
    // observed 0x8008C9AC: `lhz r3,0x98(r23)`, the first area's mask.
    (0u32.wrapping_sub(cc.unk_98() as u32)) >> 31
}

/// Separates two overlapping collision areas along their centre difference.
///
/// # Original
/// - Ghidra: `FUN_8008ca50` at `0x8008CA50` (328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008ca50_FUN_8008ca50.c`
/// - observed: centre distances are compared with `+0x24`/`+0x28` half
///   extents; the contact points are stored at `+0x90`/`+0x94`; `+0x38 & 1`
///   (on either area) with no type-8 area returns `1` without a push; the
///   push is `(extent - |distance|) * 0.5f`, negated when the distance is
///   negative, and is written to `+0x50`/`+0x70` of both areas using the other
///   area's `+0x2C` byte as the pair index.
///
/// # Arguments
/// - `a`, `b`: collision areas.
/// - `pa`, `pb`: addresses of two `f32` contact points (`[x, y]`).
///
/// # Returns
/// `1` when the areas overlapped and were handled, `0` otherwise.
///
/// # Side effects
/// Writes the contact points and up to four separation accumulators.
///
/// # Safety
/// `pa`/`pb` must be readable for eight bytes; both areas must be writable and
/// `+0x2C` must be in `0..=7` because it indexes the accumulator pairs.
///
/// # Confidence
/// high - all loads, stores and comparisons are explicit; the accumulator role
/// is inferred from the `+0x50`/`+0x70` pattern in `0x8008C2C0`.
pub unsafe fn collision_area_resolve(a: usize, b: usize, pa: usize, pb: usize) -> u32 {
    let m_vec2 = MVec2::at(pa);
    let m_vec2_view = MVec2::at(pb);
    let cc = DCc::at(a);
    let cc_stage_fields = DCcStageFieldsS::at(a);
    let cc_view = DCc::at(b);
    let cc_stage_fields_view = DCcStageFieldsS::at(b);
    let dx = m_vec2.x() - m_vec2_view.x();
    let width = cc.unk_24() + cc_view.unk_24();
    let dy = m_vec2.y() - m_vec2_view.y();
    let height = cc.unk_28() + cc_view.unk_28();
    if dx.abs() < width && dy.abs() < height {
        cc_stage_fields.set_unk_90(m_vec2.x());
        cc_stage_fields.set_unk_94(m_vec2.y());
        cc_stage_fields_view.set_unk_90(m_vec2_view.x());
        cc_stage_fields_view.set_unk_94(m_vec2_view.y());
        if ((cc.unk_38() & 1) != 0 || (cc_view.unk_38() & 1) != 0)
            && cc.unk_2c() != 8
            && cc_view.unk_2c() != 8
        {
            return 1;
        }
        let half = read_f32(F_COLLISION_HALF);
        let mut push_x = (width - dx.abs()) * half;
        if dx < read_f32(F_COLLISION_ZERO) {
            push_x = -push_x;
        }
        let mut push_y = (height - dy.abs()) * half;
        if dy < read_f32(F_COLLISION_ZERO) {
            push_y = -push_y;
        }
        let a_pair = cc.unk_2c() as usize;
        let b_pair = cc_view.unk_2c() as usize;
        crate::game::layouts::RecCollisionAreaResolveA::at(a as usize).set_unk_50(b_pair, push_x);
        crate::game::layouts::RecCollisionAreaResolveA::at(a as usize).set_unk_70(b_pair, push_y);
        crate::game::layouts::RecCollisionAreaResolveB::at(b as usize).set_unk_50(a_pair, -push_x);
        crate::game::layouts::RecCollisionAreaResolveB::at(b as usize).set_unk_70(a_pair, -push_y);
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8008D460 / 0x8008D8B0: collision-area overlap resolvers
// ---------------------------------------------------------------------------

/// Resolves the x-ordered overlap between two collision areas.
///
/// The first test rejects pairs whose y extents do not overlap. The three
/// corridor tests then compare the x offsets stored at `+0x40..+0x4C` with
/// the second area's x bounds, and two `segment_side_x` calls check the two
/// diagonals. On success both areas' `+0x50`/`+0x70` slots are zeroed and
/// their `+0x90`/`+0x94` centres copied, exactly like the original.
///
/// # Original
/// - Ghidra: `FUN_8008d460` at `0x8008D460` (952 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008d460_FUN_8008d460.c`
/// - observed: `if (a[+0x24]+b[+0x24] <= ABS(center_y(a)-center_y(b))) return 0;`
///   followed by the three guards and the `side != 3` / `side != 2` tests.
///
/// # Arguments
/// - `a`, `b`: 0x98-byte collision-area objects.
///
/// # Returns
/// `1` when the two areas overlap and the centres were recorded, `0` otherwise.
///
/// # Safety
/// Both areas must be readable/writable through their `+0x90` slots.
///
/// # Confidence
/// medium - the arithmetic is observed; the `3`/`2` side constants come from
/// [`segment_side_x`]'s documented return values, and the flag semantics are
/// inferred from the shared tail with `0x8008D8B0`.
pub unsafe fn stage_area_overlap_x(a: usize, b: usize) -> u32 {
    let collision_area_center_x = crate::platform::guest_fn!(0x8008_C510usize, fn(usize) -> f32);
    let collision_area_center_y = crate::platform::guest_fn!(0x8008_C570usize, fn(usize) -> f32);
    let collision_area_min_y = crate::platform::guest_fn!(0x8008_C550usize, fn(usize) -> f32);
    let collision_area_max_y = crate::platform::guest_fn!(0x8008_C530usize, fn(usize) -> f32);
    let segment_side_x =
        crate::platform::guest_fn!(0x8008_D3D0usize, fn(f64, f64, usize, usize) -> u32);
    let cc = DCc::at(a);
    let cc_stage_fields = DCcStageFieldsS::at(a);
    let cc_stage_fields_view = DCcStageFieldsS::at(b);
    let a_center_x = collision_area_center_x(a);
    let a_center_y = collision_area_center_y(a);
    let b_center_x = collision_area_center_x(b);
    let b_center_y = collision_area_center_y(b);
    if cc.unk_24() + DCc::at(b).unk_24() <= (a_center_y - b_center_y).abs() {
        return 0;
    }
    let b_min_y = collision_area_min_y(b) as f64;
    let b_max_y = collision_area_max_y(b) as f64;
    let b_max_x = crate::platform::guest_fn!(0x8008_C4D0usize, fn(usize) -> f32)(b) as f64;
    let b_min_x = crate::platform::guest_fn!(0x8008_C4F0usize, fn(usize) -> f32)(b) as f64;
    let edge0 = a_center_x + cc.unk_40();
    let edge1 = a_center_x + cc.unk_44();
    let edge2 = a_center_x + cc.unk_48();
    let edge3 = a_center_x + cc.unk_4c();
    let a_min_y = collision_area_min_y(a);
    let a_max_y = collision_area_max_y(a);
    // observed 0x8008D5BC/0x8008D5C8 `bc 4,0` and 0x8008D5DC/0x8008D5E8 `bc 4,1`:
    // a NaN on either side goes on to the next test, it does not return 0.
    if ((edge0 as f64) < b_min_x && (edge2 as f64) < b_min_x)
        || ((edge1 as f64) > b_max_x && (edge3 as f64) > b_max_x)
    {
        return 0;
    }
    // observed 0x8008D5F4..0x8008D610: when `a`'s y span lies inside `b`'s
    // (`cror 2,0,2` then `bc 12,2,0x8008D74C`) the segment tests are skipped
    // and the write-back tail is entered, i.e. this is a success fast path.
    let a_span_inside_b = b_min_y <= a_min_y as f64 && (a_max_y as f64) <= b_max_y;
    if !a_span_inside_b {
    let pair_a = crate::platform::GuestLocal::new( [a_min_y, edge0]);
    let pair_b = crate::platform::GuestLocal::new( [a_max_y, edge2]);
    if segment_side_x(b_min_y, b_min_x, pair_a.as_ptr() as usize, pair_b.as_ptr() as usize) != 3 {
        let second_a = crate::platform::GuestLocal::new( [a_min_y, edge0]);
        let second_b = crate::platform::GuestLocal::new( [a_max_y, edge2]);
        if segment_side_x(
            b_max_y,
            b_min_x,
            second_a.as_ptr() as usize,
            second_b.as_ptr() as usize,
        ) != 3
        {
            return 0;
        }
    }
    let pair_c = crate::platform::GuestLocal::new( [a_min_y, edge1]);
    let pair_d = crate::platform::GuestLocal::new( [a_max_y, edge3]);
    if segment_side_x(b_min_y, b_max_x, pair_c.as_ptr() as usize, pair_d.as_ptr() as usize) != 2 {
        let second_c = crate::platform::GuestLocal::new( [a_min_y, edge1]);
        let second_d = crate::platform::GuestLocal::new( [a_max_y, edge3]);
        if segment_side_x(
            b_max_y,
            b_max_x,
            second_c.as_ptr() as usize,
            second_d.as_ptr() as usize,
        ) != 2
        {
            return 0;
        }
    }
    }
    let zero = read_u32(F_COLLISION_ZERO);
    crate::game::layouts::RecStageAreaOverlapXA::at(a as usize).set_unk_50(crate::game::layouts::RecStageAreaOverlapXB::at(b as usize).unk_2c() as usize, zero);
    crate::game::layouts::RecStageAreaOverlapXA::at(a as usize).set_unk_70(crate::game::layouts::RecStageAreaOverlapXB::at(b as usize).unk_2c() as usize, zero);
    let a_cx = collision_area_center_x(a);
    let a_cy = collision_area_center_y(a);
    cc_stage_fields.set_unk_90(a_cy);
    cc_stage_fields.set_unk_94(a_cx);
    crate::game::layouts::RecStageAreaOverlapXB::at(b as usize).set_unk_50(cc.unk_2c() as usize, zero);
    crate::game::layouts::RecStageAreaOverlapXB::at(b as usize).set_unk_70(cc.unk_2c() as usize, zero);
    let b_cx = collision_area_center_x(b);
    let b_cy = collision_area_center_y(b);
    cc_stage_fields_view.set_unk_90(b_cy);
    cc_stage_fields_view.set_unk_94(b_cx);
    1
}

/// Resolves the y-ordered overlap between two collision areas.
///
/// This is the twin of [`stage_area_overlap_x`] for areas ordered along y: it
/// rejects pairs whose x extents do not overlap, runs the three corridor
/// tests against the y offsets at `+0x40..+0x4C`, and uses two
/// `segment_side_y` calls with the `0`/`1` side values.
///
/// # Original
/// - Ghidra: `FUN_8008d8b0` at `0x8008D8B0` (912 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008d8b0_FUN_8008d8b0.c`
/// - observed: `if (a[+0x28]+b[+0x28] <= ABS(center_x(a)-center_x(b))) return 0;`
///   then the mirrored guards, `side != 0` and `side != 1` tests, and the
///   same four-slot centre write-back.
///
/// # Arguments
/// - `a`, `b`: 0x98-byte collision-area objects.
///
/// # Returns
/// `1` when the two areas overlap and the centres were recorded, `0` otherwise.
///
/// # Safety
/// Both areas must be readable/writable through their `+0x90` slots.
///
/// # Confidence
/// medium - the arithmetic is observed; the side constants come from
/// [`segment_side_y`].
pub unsafe fn stage_area_overlap_y(a: usize, b: usize) -> u32 {
    let cc = DCc::at(a);
    let cc_stage_fields = DCcStageFieldsS::at(a);
    let cc_stage_fields_view = DCcStageFieldsS::at(b);
    let a_center_x = collision_area_center_x(a);
    let a_center_y = collision_area_center_y(a);
    let b_center_x = collision_area_center_x(b);
    let b_center_y = collision_area_center_y(b);
    if cc.unk_28() + DCc::at(b).unk_28() <= (a_center_x - b_center_x).abs() {
        return 0;
    }
    let b_min_y = collision_area_min_y(b) as f64;
    let b_max_y = collision_area_max_y(b) as f64;
    let b_max_x = collision_area_max_x(b) as f64;
    let b_min_x = collision_area_min_x(b) as f64;
    let edge0 = a_center_y + cc.unk_40();
    let edge1 = a_center_y + cc.unk_44();
    let edge2 = a_center_y + cc.unk_48();
    let edge3 = a_center_y + cc.unk_4c();
    let a_max_x = collision_area_max_x(a);
    let a_min_x = collision_area_min_x(a);
    let upper_overlap = (edge0 as f64) <= b_max_y || (edge2 as f64) <= b_max_y;
    let lower_overlap = b_min_y <= edge1 as f64 || b_min_y <= edge3 as f64;
    if !(upper_overlap && lower_overlap) {
        return 0;
    }
    // observed 0x8008DA34..0x8008DA50: `cror 2,0,2` then
    // `bc 12,2,0x8008DB84` — `a`'s x span inside `b`'s skips the segment
    // tests and enters the write-back tail, i.e. a success fast path.
    let a_span_inside_b = b_min_x <= a_min_x as f64 && (a_max_x as f64) <= b_max_x;
    if !a_span_inside_b {
    let pair_a = crate::platform::GuestLocal::new( [edge0, a_max_x]);
    let pair_b = crate::platform::GuestLocal::new( [edge2, a_min_x]);
    if segment_side_y(b_max_y, b_max_x, pair_a.as_ptr() as usize, pair_b.as_ptr() as usize) != 0 {
        let second_a = crate::platform::GuestLocal::new( [edge0, a_max_x]);
        let second_b = crate::platform::GuestLocal::new( [edge2, a_min_x]);
        if segment_side_y(
            b_max_y,
            b_min_x,
            second_a.as_ptr() as usize,
            second_b.as_ptr() as usize,
        ) != 0
        {
            return 0;
        }
    }
    let pair_c = crate::platform::GuestLocal::new( [edge1, a_max_x]);
    let pair_d = crate::platform::GuestLocal::new( [edge3, a_min_x]);
    if segment_side_y(b_min_y, b_max_x, pair_c.as_ptr() as usize, pair_d.as_ptr() as usize) != 1 {
        let second_c = crate::platform::GuestLocal::new( [edge1, a_max_x]);
        let second_d = crate::platform::GuestLocal::new( [edge3, a_min_x]);
        if segment_side_y(
            b_min_y,
            b_min_x,
            second_c.as_ptr() as usize,
            second_d.as_ptr() as usize,
        ) != 1
        {
            return 0;
        }
    }
    }
    let zero = read_u32(F_COLLISION_ZERO);
    crate::game::layouts::RecStageAreaOverlapYA::at(a as usize).set_unk_50(crate::game::layouts::RecStageAreaOverlapYB::at(b as usize).unk_2c() as usize, zero);
    crate::game::layouts::RecStageAreaOverlapYA::at(a as usize).set_unk_70(crate::game::layouts::RecStageAreaOverlapYB::at(b as usize).unk_2c() as usize, zero);
    let a_cx = collision_area_center_x(a);
    let a_cy = collision_area_center_y(a);
    cc_stage_fields.set_unk_90(a_cy);
    cc_stage_fields.set_unk_94(a_cx);
    crate::game::layouts::RecStageAreaOverlapYB::at(b as usize).set_unk_50(cc.unk_2c() as usize, zero);
    crate::game::layouts::RecStageAreaOverlapYB::at(b as usize).set_unk_70(cc.unk_2c() as usize, zero);
    let b_cx = collision_area_center_x(b);
    let b_cy = collision_area_center_y(b);
    cc_stage_fields_view.set_unk_90(b_cy);
    cc_stage_fields_view.set_unk_94(b_cx);
    1
}
