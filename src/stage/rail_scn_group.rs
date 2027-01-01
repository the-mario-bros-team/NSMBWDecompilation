//! `dRailScnGroup_c`: 3 functions.
//!
//! Moved from `src/game/actor.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DRailScnGroup};
use crate::game::actor::*;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;


// ===========================================================================
// 2. Object construction
// ===========================================================================

/// Constructor: runs the base constructor, then installs the vtable and a
/// class flag.
///
/// The body forwards its three arguments to `0x80258710` (which stores two of
/// them at `+0xDC`/`+0xE0`), writes `&DAT_802FE448` at `+0x00`, and rewrites
/// the flag word at `+0xCC`: clear bit 30 (`0x40000000`), set bit 29
/// (`0x20000000`).
///
/// # Original
/// - Ghidra: `FUN_8000F460` at `0x8000F460` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f460_FUN_8000f460.c`
///
/// # Arguments
/// * `this` - new object.
/// * `a`, `b`, `c` - forwarded to `0x80258710`; `b`/`c` are stored at
///   `+0xDC`/`+0xE0` by that constructor.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x80258710`; three word stores (vtable + flag word).
///
/// # Safety
/// `this` must be a valid object of at least `0xD0` bytes.
///
/// # Confidence
/// high for the stores; medium for the vtable's class identity (no RTTI name
/// is available in the image).
pub unsafe fn d_rail_scn_group_construct(this: usize, a: u32, b: u32, c: u32) -> u32 {
    let rail_scn_group = DRailScnGroup::at(this);
    // observed 0x8000F474: `bl 0x80258710` with r4..r6 still holding the
    // incoming arguments.
    call4(FN_80258710, this as u32, a, b, c);

    // observed 0x8000F478..0x8000F484.
    rail_scn_group.set_unk_0(VTABLE_802FE448);

    // observed 0x8000F488..0x8000F490:
    //   oris  r0,r0,0x2000      ; set   0x20000000
    //   rlwinm r0,r0,0,2,0      ; clear 0x40000000
    let flags = rail_scn_group.unk_cc();
    rail_scn_group.set_unk_cc((flags & 0xBFFF_FFFF) | 0x2000_0000);

    this as u32
}

/// Allocates and constructs a variable-size object through the owner's
/// allocator, then applies a label.
///
/// The size is `index * 4 + 0xE8` bytes (232 + 4 per index); the object is
/// constructed by [`d_rail_scn_group_construct`] with `(owner, new + 0xE8, index)` as the
/// forwarded arguments, which places the per-index array right after the
/// fixed 0xE8-byte header. On success the label is applied with `0x80257640`.
///
/// # Original
/// - Ghidra: `FUN_8000F4B0` at `0x8000F4B0` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f4b0_FUN_8000f4b0.c`
///
/// # Arguments
/// * `owner` - object owning the allocator at `[owner+0x14]`.
/// * `size_out` - optional pointer (0 = none); receives the requested size.
/// * `index` - count-like selector; also forwarded to the constructor.
/// * `label` - word applied to the new object with `0x80257640`.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// One virtual call to allocator slot `+0x14` (`alloc(owner, size, 4)`), the
/// constructor, then `0x80257640`.
///
/// # Safety
/// `owner` must be valid and `[owner+0x14]` a valid allocator object with a
/// readable vtable; `size_out` either 0 or writable.
///
/// # Confidence
/// medium - allocation math and call order are exact; the allocator
/// interface is inferred from the virtual slot.
pub unsafe fn d_rail_scn_group_construct_f4b0(owner: usize, size_out: u32, index: i32, label: u32) -> u32 {
    // observed 0x8000F4B8: `rlwinm r7,r5,2,0,29` then `addi r0,r7,0xEB` and
    // `rlwinm r0,r0,0,0,29` - the mask is a no-op because 0xE8 is aligned.
    let size = (index as u32).wrapping_mul(4).wrapping_add(0xE8);

    if size_out != 0 {
        platform::write_u32(size_out as usize, size);
    }

    // observed 0x8000F4F0..0x8000F508: load allocator from [owner+0x14], take
    // vtable slot +0x14, call it as `(allocator, size, 4)`.
    let allocator = DRailScnGroup::at(owner).unk_14();
    let vtable = SVtableObjectS::at(allocator as usize).vtable();
    let allocate = platform::read_u32(vtable as usize + 0x14);

    let memory = call3(allocate as usize, allocator, size, 4);
    if memory == 0 {
        return 0;
    }

    // observed 0x8000F52C..0x8000F534: constructor(owner, new+0xE8, index).
    let object = crate::platform::in_frame(0x8000_F460, || d_rail_scn_group_construct(
        memory as usize,
        owner as u32,
        memory.wrapping_add(0xE8),
        index as u32,
    ));

    // observed 0x8000F538..0x8000F548.
    if object != 0 {
        call2(FN_80257640, object, label);
    }

    object
}

/// Dispatches one of two per-state update paths, guarded by a class flag bit.
///
/// The first guard tests bit `kind-1` of the flag word at `+0xCC` using the
/// PowerPC `slw` shift semantics (count masked to 6 bits). If the bit is clear
/// and the entry count at `+0xE4` is non-zero:
///
/// * `kind == 5` calls the caller-supplied virtual object once with the two
///   flag bits at 29/30 as booleans;
/// * `kind == 6` flushes `0x7FF`, captures the current transform context,
///   builds a 48-byte block through `0x802540B0`, and walks the `+0xDC` pointer
///   array. Each entry receives four virtual calls (modes 2, 1, 4, 6); after
///   the first entry a local flag bit 2 suppresses the mode-2 call.
///
/// `_param_3` is not read by the original.
///
/// # Original
/// - Ghidra: `FUN_8000F570` at `0x8000F570` (428 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f570_FUN_8000f570.c`
///
/// # Arguments
/// * `this` - actor owning the flag word `+0xCC`, count `+0xE4` and pointer
///   array `+0xDC`.
/// * `kind` - selector; only `5` and `6` have bodies, `// inferred:` from the
///   two mode values and the two virtual call shapes.
/// * `_param_3` - unused by the original body.
/// * `vtable_owner` - object whose vtable slot `+0x0C` is used for `kind == 5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8024D5E0`, `0x80164B30`, `0x802540B0`, and up to four virtual
/// calls per entry through each entry's vtable slot `+0x0C`.
///
/// # Safety
/// `this+0xCC/+0xDC/+0xE4` must be readable; when the guard passes, the
/// `+0xDC` array must hold `+0xE4` valid object pointers whose first word is a
/// vtable with a function at `+0x0C`. `vtable_owner` must be valid for the
/// `kind == 5` branch.
///
/// # Confidence
/// high for the flow and all operands; medium for the `kind` values' meaning.
pub unsafe fn d_rail_scn_group_g3d_proc(
    this: usize,
    kind: u32,
    _param_3: u32,
    vtable_owner: usize,
) {
    let rail_scn_group = DRailScnGroup::at(this);
    let flags = rail_scn_group.unk_cc();

    // observed: `param_2 < 9 && ((1 << (param_2 - 1)) & flags) != 0`.
    // The PowerPC `slw` masks the count to six bits; a count >= 32 yields zero.
    let shift = kind.wrapping_sub(1) & 0x3F;
    let bit = if shift >= 32 { 0 } else { 1u32 << shift };
    let already_set = kind < 9 && (bit & flags) != 0;

    if already_set {
        return;
    }
    if rail_scn_group.unk_e4() == 0 {
        return;
    }

    // E1 keeps the camera at r1+8, flags at r1+12 and the 3x4 matrix
    // at r1+16. The camera call and all mode-4 callbacks share its bytes.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let context = locals.as_mut_ptr() as usize;
    let entry_flags = context + 4;
    let matrix = (context + 8) as u32;
    platform::write_u32(entry_flags, 0);

    if kind == 5 {
        // observed: `(**(code **)(*param_4 + 0x0C))(param_4, this,
        // (flags >> 29) & 1, (flags >> 30) & 1)`.
        let vtable = SVtableObjectS::at(vtable_owner as usize).vtable() as usize;
        let entry = platform::read_u32(vtable + 0x0C) as usize;
        platform::call4(
            entry,
            vtable_owner as u32,
            this as u32,
            (flags >> 0x1D) & 1,
            (flags >> 0x1E) & 1,
        );
        return;
    }

    if kind != 6 {
        return;
    }

    // observed: flush, capture the current context, then build the block.
    let _ = platform::call1(FN_8024D5E0, 0x7FF);
    platform::write_u32(context, call0_r(FN_80164B30));
    let _ = platform::call2(FN_802540B0, context as u32, matrix);

    let mut mode_flags = platform::read_u32(entry_flags);
    let count = rail_scn_group.unk_e4();
    let array = rail_scn_group.unk_dc() as usize;

    let mut index: u32 = 0;
    let mut offset: u32 = 0;
    while index < count {
        // observed: `piVar2 = *(int **)(*(int *)(this + 0xDC) + iVar4)`.
        let entry_object = crate::game::layouts::RecDRailScnGroupG3dProcArray::at(array as usize).unk_0(offset as usize) as usize;

        if (mode_flags & 4) == 0 {
            let vtable = SVtableObjectS::at(entry_object as usize).vtable() as usize;
            let call = platform::read_u32(vtable + 0x0C) as usize;
            platform::call4(call, entry_object as u32, 2, 0, 0);
        }

        let vtable = SVtableObjectS::at(entry_object as usize).vtable() as usize;
        let call = platform::read_u32(vtable + 0x0C) as usize;
        platform::call4(call, entry_object as u32, 1, 0, 0);

        let vtable = SVtableObjectS::at(entry_object as usize).vtable() as usize;
        let call = platform::read_u32(vtable + 0x0C) as usize;
        platform::call4(call, entry_object as u32, 4, 0, matrix);

        let vtable = SVtableObjectS::at(entry_object as usize).vtable() as usize;
        let call = platform::read_u32(vtable + 0x0C) as usize;
        platform::call4(call, entry_object as u32, 6, 0, entry_flags as u32);

        offset = offset.wrapping_add(4);
        mode_flags = platform::read_u32(entry_flags) | 4;
        platform::write_u32(entry_flags, mode_flags);
        index += 1;
    }
}
