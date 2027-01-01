//! `daRotObjsBase_c`: 16 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DActor, DBaseActor, DaRotObjsBase, FBase, SFStateVirtualID};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80062260 - null- and count-guarded one-shot release
// ---------------------------------------------------------------------------

/// Frees `handle` when it is non-null and `count` is positive; returns the
/// handle either way.
///
/// Unlike [`s_f_state_id_c_da_light_base_c_dt`] this body does not stage the handle through
/// `FUN_8015F800`: it tests `handle != 0 && count > 0` itself and calls the
/// free `0x802B9280(handle)` directly.
///
/// # Original
/// - Ghidra: `FUN_80062260` at `0x80062260` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062260_FUN_80062260.c`
///
/// # Arguments
/// - `handle`: object to release; `0` is accepted.
/// - `count`: signed count; only values `> 0` free the handle.
///
/// # Returns
/// `handle`, always.
///
/// # Confidence
/// high - both short-circuit tests and the single free call are literal.
/// Prologue 16 bytes, `blr` at `0x8006229C` (real body 60 bytes; 64 in
/// `functions.tsv` with the pad).
pub unsafe fn da_rot_objs_base_obj_bg_data_t_destruct(handle: usize, count: i32) -> usize {
    if handle != 0 && count > 0 {
        platform::call1(FN_802B9280_D, handle as u32);
    }
    handle
}

// ---------------------------------------------------------------------------
// 0x800622A0 - reset an object, optionally free it
// ---------------------------------------------------------------------------

/// Releases `this` through the base-class reset `0x800671B0` and, when
/// `destroy` is positive, frees the block. Returns `this` unchanged.
///
/// # Original
/// - Ghidra: `FUN_800622A0` at `0x800622A0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800622a0_FUN_800622a0.c`
///
/// # Arguments
/// - `this`: object to release; skipped entirely when `0`.
/// - `destroy`: freed when `> 0`, otherwise only reset.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// calls `0x800671B0(this, 0)` and, conditionally, `0x80162920(this)`.
///
/// # Safety
/// `this` must be null or a live object of this family.
///
/// # Confidence
/// high - the guard, the `0 < destroy` test and both call targets are literal;
/// both constants already exist in this file (`W72_MEMBER_RESET_800671B0`,
/// `W72_HEAP_FREE_80162920`).
pub unsafe fn da_rot_objs_base_destruct(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_MEMBER_RESET_800671B0, this as u32, 0);
        if destroy > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80062320 - first object of class 0x1A3 whose tag byte matches
// ---------------------------------------------------------------------------

/// Walks class `0x1A3` and returns the first object whose byte at `+0x39C`
/// equals `tag`, or `0` when the walk runs out.
///
/// # Original
/// - Ghidra: `FUN_80062320` at `0x80062320` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062320_FUN_80062320.c`
///
/// # Arguments
/// - `tag`: value compared against the zero-extended byte at `+0x39C`.
///
/// # Returns
/// The matching object, or `0`.
///
/// # Side effects
/// Reads through the registry iterator; writes nothing.
///
/// # Safety
/// Every object the iterator returns must be readable at `+0x39C`.
///
/// # Confidence
/// high - Ghidra's `do`/`while` is the `for` of the disassembly: iterate,
/// bail on `0`, compare, repeat.
pub unsafe fn da_rot_objs_base_search_parent_center_a(tag: u32) -> usize {
    let mut object = 0u32;
    loop {
        object = platform::call2(FN_80162D50_E, 0x1A3, object);
        if object == 0 {
            return 0;
        }
        if tag == DaRotObjsBase::at(object as usize).unk_39c() as u32 {
            return object as usize;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80062380 - first object of class 0x1A4 whose tag byte matches
// ---------------------------------------------------------------------------

/// Walks class `0x1A4` and returns the first object whose byte at `+0x3E2`
/// equals `tag`, or `0` when the walk runs out.
///
/// # Original
/// - Ghidra: `FUN_80062380` at `0x80062380` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062380_FUN_80062380.c`
///
/// # Arguments
/// - `tag`: value compared against the zero-extended byte at `+0x3E2`.
///
/// # Returns
/// The matching object, or `0`.
///
/// # Side effects
/// Reads through the registry iterator; writes nothing.
///
/// # Safety
/// Every object the iterator returns must be readable at `+0x3E2`.
///
/// # Confidence
/// high - same body as [`da_rot_objs_base_search_parent_center_a`] with the class word and byte offset
/// changed.
pub unsafe fn da_rot_objs_base_search_parent_center_b(tag: u32) -> usize {
    let mut object = 0u32;
    loop {
        object = platform::call2(FN_80162D50_E, 0x1A4, object);
        if object == 0 {
            return 0;
        }
        if tag == DaRotObjsBase::at(object as usize).unk_3e2() as u32 {
            return object as usize;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800623E0 - either registry scan, in order of preference
// ---------------------------------------------------------------------------

/// Prefers the `0x1A3` scan and falls back to the `0x1A4` scan.
///
/// # Original
/// - Ghidra: `FUN_800623E0` at `0x800623E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800623e0_FUN_800623e0.c`
///
/// # Arguments
/// - `tag`: selector passed unchanged to both scans.
///
/// # Returns
/// The first object found by either scan, or `0`.
///
/// # Side effects
/// None beyond the two scans.
///
/// # Safety
/// Same as [`da_rot_objs_base_search_parent_center_a`] / [`da_rot_objs_base_search_parent_center_b`].
///
/// # Confidence
/// high - Ghidra prints `FUN_80062320()` with no argument and a `void`
/// result, but the disassembly keeps `r3` live into both calls and hands the
/// callee's `r3` back, so the tag is forwarded and the result returned. The
/// caller [`da_rot_objs_base_set_parent_info_2520`] tests that result for zero, which only makes sense
/// with the pointer returned.
pub unsafe fn da_rot_objs_base_search_parent(tag: u32) -> usize {
    let found = crate::platform::in_frame(0x8006_2320, || da_rot_objs_base_search_parent_center_a(tag));
    if found == 0 {
        crate::platform::in_frame(0x8006_2380, || da_rot_objs_base_search_parent_center_b(tag))
    } else {
        found
    }
}

// ---------------------------------------------------------------------------
// 0x80062420 - record the local offset to a source actor
// ---------------------------------------------------------------------------

/// Stores `this`'s position minus `source`'s position in `+0x3D0`/`+0x3D4` and
/// copies `source`'s first word into `+0x3D8`.
///
/// # Original
/// - Ghidra: `FUN_80062420` at `0x80062420` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062420_FUN_80062420.c`
///
/// # Arguments
/// - `this`: object receiving the offset and the id word.
/// - `source`: object whose position and id word are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3D0` (X delta), `+0x3D4` (Y delta) and `+0x3D8` (id word).
///
/// # Safety
/// Both objects must be live; `this` must be writable through `+0x3D8`.
///
/// # Confidence
/// high - four `lfs`, two `fsubs`, one `lwz`/`stw` pair and two `stfs`; every
/// operand address is literal. Ghidra prints the two source floats as integer
/// words (`param_2[0x2b]`, `param_2[0x2c]`), which is only its `f32`/`u32`
/// typing choice.
pub unsafe fn da_rot_objs_base_set_parent_info(this: usize, source: usize) {
    let base_actor_view = DBaseActor::at(source);
    let base_actor = DBaseActor::at(this);
    let rot_objs_base = DaRotObjsBase::at(this);
    let offset_x = base_actor.pos().x() - base_actor_view.pos().x();
    let offset_y = base_actor.pos().y() - base_actor_view.pos().y();
    let id = FBase::at(source).id();
    rot_objs_base.set_unk_3d0(offset_x);
    rot_objs_base.set_unk_3d4(offset_y);
    rot_objs_base.set_unk_3d8(id);
}

// ---------------------------------------------------------------------------
// 0x80062450 - rotate the recorded offset by the source angle and place this
// ---------------------------------------------------------------------------

/// Takes `source`'s facing angle plus a quarter turn, stores it on `this`, and
/// places `this` at `source`'s position plus the `+0x3D0`/`+0x3D4` offset
/// rotated by that angle.
///
/// # Original
/// - Ghidra: `FUN_80062450` at `0x80062450` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062450_FUN_80062450.c`
/// - Extent note: `functions.tsv` says 196 bytes and the prologue/bclr confirm
///   it (`0x80062450..0x80062514`); a lane target list quoted 20, which is
///   wrong for this address.
///
/// # Arguments
/// - `this`: object being placed; supplies the local offset.
/// - `source`: anchor object; supplies the angle and the world position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this + 0x104` (angle), `this + 0xAC` (world X) and `this + 0xB0`
/// (world Y).
///
/// # Safety
/// Both objects must be live and `this` writable through `+0xB0`.
///
/// # Confidence
/// high - the export's `ldexpf`/`GQR`/`CONCAT22` noise is the compiler's
/// `psq_l` widening of the signed 16-bit angle; the logic is the five
/// instructions around it: `angle = src[+0x104] + 0x4000`, `theta = angle *
/// (1/256)`, then `x' = srcX + (ox*cos - oy*sin)`, `y' = srcY + (ox*sin +
/// oy*cos)` with `0x80237C40` = cosine and `0x80237BD0` = sine (both proven by
/// `crate::engine::display`, which calls the same pair the same way). The
/// `1/256` factor is the `lfs` from `r2 - 0x75C8`, whose word in the image is
/// `0x3B800000`.
pub unsafe fn da_rot_objs_base_rotation_move(this: usize, source: usize) {
    let base_actor_view = DBaseActor::at(source);
    let rot_objs_base = DaRotObjsBase::at(this);
    let base_actor = DBaseActor::at(this);
    let angle = ((base_actor_view.angle().z() as u16) as i16).wrapping_add(0x4000);
    crate::game::layouts::RecDaRotObjsBaseRotationMoveThis::at(this as usize).set_angle( angle as u16);

    let unit = platform::read_f32(F32_ANGLE_UNIT_8042BAB8_E);
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let theta = angle as u16 as f32 * unit;
    let cosine = call_f64_E(FN_COS_80237C40_E, theta as f64) as f32;
    let sine = call_f64_E(FN_SIN_80237BD0_E, theta as f64) as f32;

    let offset_x = rot_objs_base.unk_3d0();
    let offset_y = rot_objs_base.unk_3d4();
    let source_x = base_actor_view.pos().x();
    let source_y = base_actor_view.pos().y();

    base_actor.pos().set_x(source_x + (offset_x * cosine - offset_y * sine));
    base_actor.pos().set_y(source_y + (offset_x * sine + offset_y * cosine));
}

// ---------------------------------------------------------------------------
// 0x80062520 - find a tag holder, remember the offset, place, notify
// ---------------------------------------------------------------------------

/// Resolves a tag through [`da_rot_objs_base_search_parent`], and on success records the local
/// offset ([`da_rot_objs_base_set_parent_info`]), places `this` ([`da_rot_objs_base_rotation_move`]) and notifies the
/// interface whose vtable sits at `this + 0x394`.
///
/// # Original
/// - Ghidra: `FUN_80062520` at `0x80062520` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062520_FUN_80062520.c`
///
/// # Arguments
/// - `this`: object being placed; also owns the `+0x394` interface.
/// - `tag`: selector forwarded to [`da_rot_objs_base_search_parent`].
///
/// # Returns
/// The resolved source object, or `0` when the tag is not present (in which
/// case nothing is written).
///
/// # Side effects
/// The three writes of [`da_rot_objs_base_set_parent_info`] / [`da_rot_objs_base_rotation_move`], then interface call
/// `(+0x394)->vtable[+0x18](this + 0x394, 0x80355D8C)`.
///
/// # Safety
/// `this + 0x394` must hold a live vtable pointer whenever a source is found.
///
/// # Confidence
/// high - the dispatch is the plain `lwz r12,0x394(r30)` / `lwz r12,0x18(r12)`
/// / `bcctr` idiom, i.e. [`call_interface_slot`] with the object at
/// `this + 0x394`.
pub unsafe fn da_rot_objs_base_set_parent_info_2520(this: usize, tag: u32) -> usize {
    let source = crate::platform::in_frame(0x8006_23E0, || da_rot_objs_base_search_parent(tag));
    if source != 0 {
        da_rot_objs_base_set_parent_info(this, source);
        crate::platform::in_frame(0x8006_2450, || da_rot_objs_base_rotation_move(this, source));
        call_interface_slot(this + DaRotObjsBase::OFFSET_UNK_394, 0x18, S_INTERFACE_ARG_80355D8C_E as u32);
    }
    source
}

// ---------------------------------------------------------------------------
// 0x800625A0 - re-place this on the actor remembered in +0x3D8
// ---------------------------------------------------------------------------

/// Resolves the id word stored in `+0x3D8` and, when it is still live,
/// re-applies [`da_rot_objs_base_rotation_move`].
///
/// # Original
/// - Ghidra: `FUN_800625A0` at `0x800625A0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800625a0_FUN_800625a0.c`
///
/// # Arguments
/// - `this`: object holding the remembered id and the local offset.
///
/// # Returns
/// The resolved object, or `0`.
///
/// # Side effects
/// [`da_rot_objs_base_rotation_move`]'s three writes when the id resolves.
///
/// # Safety
/// The resolved object must be live; `this` must be writable through `+0xB0`.
///
/// # Confidence
/// high - one `lwz` of `+0x3D8`, one lookup, one guarded tail call; the return
/// value is the callee's `r3`, which Ghidra already types as the result.
pub unsafe fn da_rot_objs_base_rotation_move_25a0(this: usize) -> usize {
    let source = platform::call1(FN_80162D00_E, DaRotObjsBase::at(this).unk_3d8()) as usize;
    if source != 0 {
        crate::platform::in_frame(0x8006_2450, || da_rot_objs_base_rotation_move(this, source));
    }
    source
}

// ---------------------------------------------------------------------------
// 0x80062610 - gate on virtual +0xE0 and bind the variant
// ---------------------------------------------------------------------------

/// Binds the model variant selected by the low byte of the spawn parameter
/// word, after a virtual `+0xE0` gate.
///
/// Sequence (observed):
/// 1. call the class vtable slot `+0xE0` with `this`; when it returns `0`, the
///    function returns `0` and writes nothing;
/// 2. otherwise the model handle at `+0x3D8` is cleared and the low byte of
///    `+0x04` is copied to the variant byte at `+0x3E8`;
/// 3. `0x80062520(this, params & 0xFF)` resolves and binds that variant; when it
///    fails, the model context `+0x394` receives the empty descriptor
///    `0x80355D4C` through its `+0x18` slot;
/// 4. returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80062610` at `0x80062610` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062610_FUN_80062610.c`
/// - observed: `blr` at `0x80062698`, so the 140-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor. `+0x04` is the spawn parameter word, `+0x3D8` the current
///   model handle, `+0x3E8` the variant byte, `+0x394` the model context.
///
/// # Returns
/// `0` when the virtual gate refuses, otherwise `1`.
///
/// # Side effects
/// One virtual call on `+0x60`, two stores, the variant bind, and possibly one
/// virtual call on `+0x394`.
///
/// # Safety
/// `this` must be a live actor with a callable `+0x60`/`+0x394` vtable;
/// `0x80062520`'s resource tables must be initialised.
///
/// # Confidence
/// high - the gate, the two stores and the fallback call are all explicit in
/// the instruction stream (`bcctr` on `+0xE0`, `stb` of `params & 0xFF`).
pub unsafe fn da_rot_objs_base_create(this: usize) -> u32 {
    let rot_objs_base = DaRotObjsBase::at(this);
    let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
    let gate = platform::read_u32(vtable + 0xE0) as usize;
    if platform::call1(gate, this as u32) == 0 {
        return 0;
    }

    let params = FBase::at(this).params();
    rot_objs_base.set_unk_3d8(0);
    rot_objs_base.set_unk_3e8(params as u8);

    if platform::call2(FN_80062520_F, this as u32, params & 0xFF) == 0 {
        let context = this + DaRotObjsBase::OFFSET_UNK_394;
        let context_vtable = SVtableObjectS::at(context as usize).vtable() as usize;
        let bind = platform::read_u32(context_vtable + 0x18) as usize;
        platform::call2(bind, context as u32, DAT_80355D4C_F as u32);
    }

    1
}

// ---------------------------------------------------------------------------
// 0x80062B60 / 0x80062BC0 - the (ptr, count) release pair
// ---------------------------------------------------------------------------

/// Releases an object: teardown hook, then `operator delete` when asked.
///
/// # Original
/// - Ghidra: `FUN_80062B60` at `0x80062B60` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062b60_FUN_80062b60.c`
/// - observed: `blr` at `0x80062BB4`, so the 88-byte size is the real extent.
///
/// # Arguments
/// - `this`: object to release; `0` is accepted and simply returned.
/// - `count`: when strictly positive the object is also handed to the default
///   deallocator; `0` or less leaves it allocated.
///
/// # Returns
/// `this`, unchanged, so callers can chain the release.
///
/// # Side effects
/// `0x8015F800(this, 0)` for every non-null object and, for positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// A non-null `this` must be an object accepted by both callees.
///
/// # Confidence
/// high - the null test, the unsigned-free comparison and the two calls are the
/// whole body; this is the same shape as `s_f_state_virtual_id_da_en_shell_destruct` in `crate::ui::hud`.
pub unsafe fn s_f_state_id_c_da_rot_objs_base_c_dt(this: u32, count: i32) -> u32 {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this, 0);
        if count > 0 {
            platform::call1(DEALLOC_802B9280, this);
        }
    }
    this
}

/// Second copy of [`s_f_state_id_c_da_rot_objs_base_c_dt`].
///
/// # Original
/// - Ghidra: `FUN_80062BC0` at `0x80062BC0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062bc0_FUN_80062bc0.c`
/// - observed: `blr` at `0x80062C18`, so the 92-byte size is the real extent.
///
/// # Arguments
/// Same as [`s_f_state_id_c_da_rot_objs_base_c_dt`].
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same as [`s_f_state_id_c_da_rot_objs_base_c_dt`].
///
/// # Safety
/// Same as [`s_f_state_id_c_da_rot_objs_base_c_dt`].
///
/// # Confidence
/// high - the two copies differ only by one dead `beq` at `0x80062BE0`, which
/// re-uses the flags of the `cmpi` at `0x80062BC8` and can never be taken (the
/// extra four bytes explain the 92-byte size). Behaviour is identical.
pub unsafe fn s_f_state_virtual_id_c_da_rot_objs_base_c_dt(this: u32, count: i32) -> u32 {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this, 0);
        if count > 0 {
            platform::call1(DEALLOC_802B9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80062D00 - five-child probe, then recurse
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` children, stopping at the first one whose virtual
/// slot `+0x0C` reports success, and recurses one level when all five fail.
///
/// This is a byte-identical twin of [`state_virtual_id_super_id_80044ff0`]: five unrolled probes and
/// the same recursion, with the parent of the probed child returned.
///
/// # Original
/// - Ghidra: `FUN_80062D00` at `0x80062D00` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062d00_FUN_80062d00.c`
/// - observed: `blr` at `0x80062DDC`, so the 224-byte size is the real extent.
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The node whose child probe succeeded, otherwise the deeper recursion's result.
///
/// # Side effects
/// One virtual `+0xC` call per probed child; nothing is written.
///
/// # Safety
/// Every reachable node must be readable at `+0x30` and each child must hold a
/// vtable pointer whose `+0xC` entry is callable with the child as `r3`.
///
/// # Confidence
/// high - the disassembly shows `lwz r3, 0x30(rN)` before every `bcctr`, so the
/// receiver of each virtual call is directly observed rather than inferred.
pub unsafe fn s_f_state_virtual_id_c_da_rot_objs_base_c_super_id(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0;
    // observed: five unrolled probes, each advancing to the child it tested.
    while probe < 5 {
        let child = SFStateVirtualID::at(node as usize).unk_30() as usize;
        let vtable = SVtableObjectS::at(child as usize).vtable() as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return node;
        }
        // 0x80062D30: `+0x30` is loaded again after the probe.
        node = SFStateVirtualID::at(node as usize).unk_30() as usize;
        probe += 1;
    }
    crate::platform::in_frame(0x8006_2D00, || s_f_state_virtual_id_c_da_rot_objs_base_c_super_id(node))
}

// ---------------------------------------------------------------------------
// 0x80062DE0 - compare the object's name with a path, ignoring the prefix
// ---------------------------------------------------------------------------

/// Compares the text after the last `:` of the object's virtual name with the
/// text after the last `:` of `path`.
///
/// Byte-identical twin of [`state_id_is_same_name_800450d0`]: the receiver's first word is the
/// vtable pointer, the name comes from slot `+0x20`, and the two suffixes are
/// compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80062DE0` at `0x80062DE0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062de0_FUN_80062de0.c`
/// - observed: `blr` at `0x80062E64`, so the 136-byte size is the real extent.
///
/// # Arguments
/// - `object`: object whose first word is a vtable pointer.
/// - `path`: NUL-terminated `prefix:suffix` string.
///
/// # Returns
/// `true` when both suffixes are byte-identical.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// `object` must be live with slot `+0x20` returning a NUL-terminated name;
/// both strings must contain a `:` because the original adds one to the
/// `strrchr` result without testing it.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` and the `strcmp == 0` test are
/// literal and both callees are already translated in
/// [`crate::engine::main_loop`].
pub unsafe fn s_f_state_id_c_da_rot_objs_base_c_is_same_name(object: usize, path: u32) -> bool {
    let mut other = path as usize;
    let colon = crate::engine::main_loop::strrchr(other, 0x3A);
    if colon != 0 {
        other = colon + 1;
    }
    let vtable = SVtableObjectS::at(object as usize).vtable() as usize;
    let method = platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_DA_ROT_OBJS_BASE_GET_NAME) as usize;
    let name = platform::call1(method, object as u32) as usize;
    let name_colon = crate::engine::main_loop::strrchr(name, 0x3A);
    crate::engine::main_loop::strcmp_802e1ab4(name_colon + 1, other) == 0
}

// ---------------------------------------------------------------------------
// 0x80062EA0 / 0x80062ED0 - pointer-to-member forwarders
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder: calls `0x802DCBFC` with `second` duplicated and
/// the member descriptor at `first + 0x18` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_80062EA0` at `0x80062EA0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062ea0_FUN_80062ea0.c`
/// - observed: `blr` at `0x80062ECC`, so the 48-byte size is the real extent.
/// - observed: the body is `mr r5,r3; mr r3,r4; addi r12,r5,0x18;
///   bl 0x802DCBFC`, with `r4` left untouched, i.e. the call is
///   `0x802DCBFC(second, second, first)` and the hidden descriptor is
///   `first + 0x18`.
///
/// # Arguments
/// - `first`: the state/object word whose `+0x18` member descriptor is used.
/// - `second`: the object word, passed first and second.
///
/// # Returns
/// Nothing; the export declares the callee `void`.
///
/// # Side effects
/// One tail call to `0x802DCBFC`.
///
/// # Safety
/// Same requirements as the shared forwarder target; the hidden `r12`
/// this-adjust pointer cannot be set by `platform::call3`.
///
/// # Confidence
/// high - the argument reshuffle and the `+0x18` descriptor offset are
/// literal; `interface_call3` resolves that descriptor and forwards
/// `(second, second, first)` to the dispatched slot.
pub unsafe fn s_f_state_id_c_da_rot_objs_base_c_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second pointer-to-member forwarder, descriptor at `first + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80062ED0` at `0x80062ED0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062ed0_FUN_80062ed0.c`
/// - observed: `blr` at `0x80062EFC`, so the 48-byte size is the real extent.
/// - observed: byte-identical to [`s_f_state_id_c_da_rot_objs_base_c_execute_state`] except `addi r12,r5,0x24`.
///
/// # Arguments
/// Same as [`s_f_state_id_c_da_rot_objs_base_c_execute_state`]; the member descriptor is at `first + 0x24`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One tail call to `0x802DCBFC`.
///
/// # Safety
/// Same as [`s_f_state_id_c_da_rot_objs_base_c_execute_state`].
///
/// # Confidence
/// high - the argument reshuffle and the `+0x24` descriptor offset are
/// literal; `interface_call3` resolves that descriptor and forwards the same
/// register window.
pub unsafe fn s_f_state_id_c_da_rot_objs_base_c_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
