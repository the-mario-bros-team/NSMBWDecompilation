//! `daLightBase_c`: 12 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DActor, DActorStageFieldsS, DBaseActor, DaLightBase, FBase, SFStateVirtualID};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80061540 - selector dispatch onto the four class scans
// ---------------------------------------------------------------------------

/// Looks for the object a lamp hangs on: the selector picks which of four class
/// scans to run.
///
/// `0` scans class `0x1E9` for a matching low nibble of the word at `+0x04`,
/// `1` scans class `0x1C0` for a matching top byte of that word, `2` scans
/// class `0x1A3` for a matching byte `+0x39C`, `3` scans class `0x1A4` for a
/// matching byte `+0x3E2`. Any other kind returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80061540` at `0x80061540` (functions.tsv: 436 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061540_FUN_80061540.c`
/// - extent note: the real body is 80 bytes (`0x80061540..0x8006158C`, with the
///   `blr` at `0x80061588`); the exports of the four scans were merged into the
///   decompilation, which is what inflates the `functions.tsv` size. The body
///   below follows the disassembly: four `mr r3,r4` + `b <scan>` tail calls and
///   a `li r3,0`.
///
/// # Arguments
/// - `kind`: selector `0..=3`.
/// - `selector`: value forwarded unchanged to the chosen scan.
///
/// # Returns
/// The first matching object, or `0` for an unknown kind or an exhausted scan.
///
/// # Side effects
/// Whatever the chosen scan does (registry reads only).
///
/// # Safety
/// The four scan entry points must accept one argument and return a pointer or
/// `0`.
///
/// # Confidence
/// high - the four comparisons and the four tail branches are literal; all four
/// scans are translated in this module, so the dispatch is by direct call.
pub unsafe fn da_light_base_search_parent(kind: u32, selector: u32) -> usize {
    match kind {
        0 => find_obj_1e9_by_tag_nibble_800613c0(selector),
        1 => find_obj_1c0_by_tag_byte_80061420(selector),
        2 => find_obj_1a3_by_tag_byte_80061480(selector),
        3 => find_obj_1a4_by_tag_byte_800614e0(selector),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x80061590 - record the local offset to an anchor
// ---------------------------------------------------------------------------

/// Records the local offset from an anchor object, in the anchor's frame.
///
/// The mode byte at `+0x3E4` selects the offset convention:
///
/// * `0` - world delta: `this.x/y/z - anchor+0x3EC/+0x3F0/+0x3F4`;
/// * `1` - no delta: the three components copy this object's own position, and
///   the axis byte `+0x3E5` is copied from `anchor+0x5A1`;
/// * `2` / `3` - anchor-local: the three-float probe from [`FN_8006CED0_C`]
///   (`this` position plus its `+0xD0..+0xD8` bias) minus the anchor's
///   `+0xAC/+0xB0/+0xB4`.
///
/// In every case the anchor's first word is copied into `+0x3D0`.
///
/// # Original
/// - Ghidra: `FUN_80061590` at `0x80061590` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061590_FUN_80061590.c`
///
/// # Arguments
/// - `this`: object receiving the offset (`+0x3D0`..`+0x3DC`, `+0x3E5`).
/// - `anchor`: source object; only its position words and `+0x5A1` are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word copy plus three `f32` stores (and, for mode `1`, one byte copy).
///
/// # Safety
/// Both objects must be live; `this` writable through `+0x3E5`.
///
/// # Confidence
/// high - the disassembly is three `lfs`/`fsubs` triples and a `bl 0x8006CED0`
/// whose three-float result is used directly; the `(float)param_2[...]` casts in
/// the export are its `u32` typing of `lfs` words.
pub unsafe fn da_light_base_set_parent_info(this: usize, anchor: usize) {
    let actor_stage_fields = DActorStageFieldsS::at(anchor);
    let base_actor_view = DBaseActor::at(anchor);
    let light_base = DaLightBase::at(this);
    let base_actor = DBaseActor::at(this);
    let mode = light_base.unk_3e4();
    light_base.set_unk_3d0(FBase::at(anchor).id());

    match mode {
        0 => {
            light_base.set_unk_3d4(base_actor.pos().x() - actor_stage_fields.unk_3ec());
            light_base.set_unk_3d8(base_actor.pos().y() - actor_stage_fields.unk_3f0());
            light_base.set_unk_3dc(base_actor.pos().z() - actor_stage_fields.unk_3f4());
        }
        1 => {
            light_base.set_unk_3d4(base_actor.pos().x());
            light_base.set_unk_3d8(base_actor.pos().y());
            light_base.set_unk_3dc(base_actor.pos().z());
            light_base.set_unk_3e5(actor_stage_fields.unk_5a1());
        }
        2 | 3 => {
            let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
            platform::call2(FN_8006CED0_C, probe.as_mut_ptr() as u32, this as u32);
            light_base.set_unk_3d4(probe[0] - base_actor_view.pos().x());
            light_base.set_unk_3d8(probe[1] - base_actor_view.pos().y());
            light_base.set_unk_3dc(probe[2] - base_actor_view.pos().z());
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x800616A0 - place this object from the recorded offset
// ---------------------------------------------------------------------------

/// Re-applies the offset recorded by [`da_light_base_set_parent_info`], following an anchor.
///
/// The mode byte at `+0x3E4` selects the placement:
///
/// * `0` - `this.x/y/z = anchor.x/y/z + (+0x3D4/+0x3D8/+0x3DC)`;
/// * `1` - the axis byte `+0x3E5` picks a single axis: with `0` the X
///   component becomes `+0x3D4 + anchor+0x524`, otherwise the Y component
///   becomes `+0x3D8 + anchor+0x524`;
/// * `2` / `3` - a quarter turn is added to the anchor's signed `+0x104`
///   facing angle, stored at `+0x3E0`, and the X/Y offset is rotated into the
///   world:
///   `x = ax + (ox*cos - oy*sin) - this+0xD0`,
///   `y = ay + (ox*sin + oy*cos) - this+0xD4`,
///   `z = this.z - this+0xD8`.
///
/// # Original
/// - Ghidra: `FUN_800616A0` at `0x800616A0` (384 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800616a0_FUN_800616a0.c`
/// - size note: a lane target list quoted 16 bytes for this address, but the
///   prologue (`stwu r1,-0x40`) and the `blr` at `0x8006181C` confirm the
///   `functions.tsv` extent `0x800616A0..0x80061820` = 384 bytes; the body
///   follows the 384-byte extent.
///
/// # Arguments
/// - `this`: object being placed; supplies the mode, the offset and the three
///   `+0xD0..+0xD8` biases.
/// - `anchor`: source object; supplies the position, the angle and (mode `1`)
///   the scalar at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this.x/y/z`, and in mode `2`/`3` also the angle at `+0x3E0`.
///
/// # Safety
/// Both objects must be live and `this` writable through `+0x3DC`.
///
/// # Confidence
/// high - Ghidra's `GQR`/`ldexpf`/`CONCAT22` noise is the compiler widening of
/// the signed 16-bit angle for `psq_l`; the surrounding `lfs`/`fmuls`/`fadds`
/// sequence gives the two rotation terms directly. The sine/cosine identity is
/// the one established by the wave-103 and wave-210 lane-E bodies
/// (`0x80237C40` cosine, `0x80237BD0` sine); the `1/256` factor is the `lfs`
/// from `r2 - 0x75E0`.
pub unsafe fn da_light_base_rotation_move(this: usize, anchor: usize) {
    let actor_stage_fields = DActorStageFieldsS::at(anchor);
    let base_actor_view = DBaseActor::at(anchor);
    let light_base = DaLightBase::at(this);
    let base_actor = DBaseActor::at(this);
    let mode = light_base.unk_3e4();

    match mode {
        0 => {
            base_actor.pos().set_x(base_actor_view.pos().x() + light_base.unk_3d4());
            base_actor.pos().set_y(base_actor_view.pos().y() + light_base.unk_3d8());
            base_actor.pos().set_z(base_actor_view.pos().z() + light_base.unk_3dc());
        }
        1 => {
            if light_base.unk_3e5() == 0 {
                base_actor.pos().set_x(light_base.unk_3d4() + actor_stage_fields.unk_524());
            } else {
                base_actor.pos().set_y(light_base.unk_3d8() + actor_stage_fields.unk_524());
            }
        }
        2 | 3 => {
            let angle = ((base_actor_view.angle().z() as u16) as i16).wrapping_add(0x4000);
            light_base.set_unk_3e0(angle as u16);

            let unit = platform::read_f32(F32_ANGLE_UNIT_8042BAA0_C);
            // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
            let theta = angle as u16 as f32 * unit;
            let cosine = w103_sin_cos(W103_COS_80237C40, theta);
            let sine = w103_sin_cos(W103_SIN_80237BD0, theta);

            let offset_x = light_base.unk_3d4();
            let offset_y = light_base.unk_3d8();
            let anchor_x = base_actor_view.pos().x();
            let anchor_y = base_actor_view.pos().y();

            base_actor.pos().set_z(base_actor.pos().z() - base_actor.center_offset().z());
            base_actor.pos().set_x((anchor_x + (offset_x * cosine - offset_y * sine)) - base_actor.center_offset().x());
            base_actor.pos().set_y((anchor_y + (offset_x * sine + offset_y * cosine)) - base_actor.center_offset().y());
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x800618B0 - notify the owner once this object is registered
// ---------------------------------------------------------------------------

/// Calls the owner's virtual slot `+0xE0` when this object is marked registered,
/// and always reports success.
///
/// The byte at `+0x3E2` is the "registered / active" tag set by the sibling
/// initialiser `0x80061820` (lane E's registry scans also key on it); the
/// vtable pointer lives at `+0x60` and the method receives `this`.
///
/// # Original
/// - Ghidra: `FUN_800618B0` at `0x800618B0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800618b0_FUN_800618b0.c`
///
/// # Arguments
/// - `this`: object with the tag byte at `+0x3E2` and the owner vtable at
///   `+0x60`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// At most one virtual call through `[[this+0x60]+0xE0]`.
///
/// # Safety
/// When `+0x3E2` is non-zero, `this+0x60` must hold a vtable whose `+0xE0`
/// entry accepts `this` as its only argument.
///
/// # Confidence
/// high - the load/`mtspr ctr`/`bcctr` sequence is the plain one-argument
/// vtable dispatch, and `r3` is untouched, so the callee receives `this`.
pub unsafe fn da_light_base_draw(this: usize) -> u32 {
    if DaLightBase::at(this).unk_3e2() != 0 {
        let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + 0xE0) as usize;
        platform::call1(method, this as u32);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80061950 - resolve and latch the `(kind, id)` anchor actor
// ---------------------------------------------------------------------------

/// Looks up the actor named by the object's `+0x3E4` kind and `+0x3E3` id and,
/// when one is found, latches it into the anchor record.
///
/// The lookup is [`FN_80061540_D`]: kind `0..3` selects a different actor table
/// (`0x1E9`/`0x1C0`/`0x1A3`/`0x1A4`) and the id is compared against the
/// matching field of each candidate. A hit is then handed to
/// [`FN_80061590_D`] (store the anchor and, for kind `0`, the offset between
/// this object's position and the found actor's) and [`FN_800616A0_D`] (apply
/// that record).
///
/// # Original
/// - Ghidra: `FUN_80061950` at `0x80061950` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061950_FUN_80061950.c`
///
/// # Arguments
/// - `object`: anchor owner. `+0x3E4` is the `u8` kind, `+0x3E3` the `u8` id.
///
/// # Returns
/// The found actor pointer, or `0` when no actor matches. The result is
/// returned in `r3` after the two `void` helpers, so it survives them.
///
/// # Side effects
/// On a hit: copies the actor word to `+0x3D0`, refreshes `+0x3D4..+0x3DC`,
/// and copies the anchor batch over the object's position fields.
///
/// # Confidence
/// high - the two byte loads, the swapped `(kind, id)` argument order, the
/// `!= 0` gate and both calls are literal. Prologue 16 bytes, `blr` at
/// `0x800619B0` (real body 96 bytes; the `functions.tsv` 100 includes the
/// 4-byte alignment pad).
pub unsafe fn da_light_base_set_parent_info_1950(object: usize) -> u32 {
    let light_base = DaLightBase::at(object);
    let kind = light_base.unk_3e4() as u32;
    let id = light_base.unk_3e3() as u32;
    let found = platform::call2(FN_80061540_D, kind, id);
    if found != 0 {
        platform::call2(FN_80061590_D, object as u32, found);
        platform::call2(FN_800616A0_D, object as u32, found);
    }
    found
}

// ---------------------------------------------------------------------------
// 0x80061A80 - re-resolve the anchor and notify the `+0x394` object
// ---------------------------------------------------------------------------

/// Re-runs [`da_light_base_set_parent_info_1950`] and, when an actor was found, calls the object's
/// `+0x394` interface method `+0x18` with `(object + 0x394, &DAT_80355D0C)`.
///
/// # Original
/// - Ghidra: `FUN_80061A80` at `0x80061A80` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061a80_FUN_80061a80.c`
///
/// # Arguments
/// - `object`: anchor owner; `+0x394` holds the interface object whose first
///   word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The `+0x18` method receives the address of the zero-initialised BSS global
/// `0x80355D0C`.
///
/// # Confidence
/// high - the vtable load, the `+0x18` slot, the `object + 0x394` receiver and
/// the `0x80355D0C` argument are literal. Prologue 16 bytes, `blr` at
/// `0x80061ACC` (real body 76 bytes; 80 in `functions.tsv` with the pad).
pub unsafe fn da_light_base_execute_state_search_id(object: usize) {
    if crate::platform::in_frame(0x8006_1950, || da_light_base_set_parent_info_1950(object)) != 0 {
        let receiver = object + DaLightBase::OFFSET_UNK_394;
        let vtable = SVtableObjectS::at(receiver as usize).vtable() as usize;
        let method = platform::read_u32(vtable + 0x18) as usize;
        platform::call2(method, receiver as u32, DAT_80355D0C_D as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x80061D50 - null- and count-guarded handle teardown
// ---------------------------------------------------------------------------

/// Releases `handle` when it is non-null and `count` is positive.
///
/// `FUN_8015F800(handle, 0)` performs its own `handle != 0 && count > 0` gate
/// (with `count = 0` it is a no-op that returns `handle`); the explicit
/// `count > 0` test then calls the free `0x802B9280(handle)`.
///
/// # Original
/// - Ghidra: `FUN_80061D50` at `0x80061D50` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061d50_FUN_80061d50.c`
///
/// # Arguments
/// - `handle`: object to release; `0` is accepted.
/// - `count`: signed count; only values `> 0` free the handle.
///
/// # Returns
/// `handle` unchanged, including the null case.
///
/// # Confidence
/// high - both guards and both calls are literal. Prologue 16 bytes, `blr` at
/// `0x80061DA4` (real body 84 bytes; 88 in `functions.tsv` with the pad).
pub unsafe fn s_f_state_id_c_da_light_base_c_dt(handle: usize, count: i32) -> usize {
    if handle != 0 {
        platform::call2(FN_8015F800_D, handle as u32, 0);
        if count > 0 {
            platform::call1(FN_802B9280_D, handle as u32);
        }
    }
    handle
}

// ---------------------------------------------------------------------------
// 0x80061DB0 - twin of 0x80061D50 with a duplicated null test
// ---------------------------------------------------------------------------

/// Releases `handle` when it is non-null and `count` is positive, testing the
/// handle twice.
///
/// The second null test at `0x80061DD4` is emitted by the original compiler:
/// the source was a nested `if (handle != 0) { ... }` around the release
/// helper, which itself carries the same test. The observable behaviour
/// matches [`s_f_state_id_c_da_light_base_c_dt`]; the extra branch is kept so the body mirrors the
/// instruction stream.
///
/// # Original
/// - Ghidra: `FUN_80061DB0` at `0x80061DB0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061db0_FUN_80061db0.c`
///
/// # Arguments
/// - `handle`: object to release; `0` is accepted.
/// - `count`: signed count; only values `> 0` free the handle.
///
/// # Returns
/// `handle` unchanged, including the null case.
///
/// # Confidence
/// high - the duplicated guard at `0x80061DD0`/`0x80061DD4`, the
/// `FUN_8015F800(handle, 0)` call and the `count > 0` free are literal.
/// Prologue 16 bytes, `blr` at `0x80061E08` (real body 88 bytes; 92 in
/// `functions.tsv` with the pad).
pub unsafe fn s_f_state_virtual_id_c_da_light_base_c_dt(handle: usize, count: i32) -> usize {
    if handle != 0 {
        if handle != 0 {
            platform::call2(FN_8015F800_D, handle as u32, 0);
        }
        if count > 0 {
            platform::call1(FN_802B9280_D, handle as u32);
        }
    }
    handle
}

// ---------------------------------------------------------------------------
// 0x80061EF0 - five-deep `+0x30` chain walker
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links looking for a node whose `vtable[3]`
/// predicate is false, then recurses once on the next link.
///
/// Each stage loads `node = *(parent + 0x30)`, then calls
/// `(*(u32 *)node)[0xC](node)`.
///
/// * any non-zero result returns that stage's parent node;
/// * after five zero results the walker recurses on `node->+0x30` and returns
///   the recursive result (the original uses a real `bl`, so this is a tail of
///   the chain, not a loop).
///
/// # Original
/// - Ghidra: `FUN_80061EF0` at `0x80061EF0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061ef0_FUN_80061ef0.c`
///
/// # Arguments
/// - `object`: first parent; `+0x30` is the sub-object link.
///
/// # Returns
/// The first parent whose child's `vtable[3]` predicate is non-zero, or the
/// result of the recursive walk from the fifth child.
///
/// # Confidence
/// high - five identical stages with distinct branch targets are literal; the
/// vtable is the object's first word (not `+0x60`) at slot `+0xC`. Prologue
/// 16 bytes, `blr` at `0x80061FCC` (real body 220 bytes; 224 in
/// `functions.tsv` with the pad).
pub unsafe fn s_f_state_virtual_id_c_da_light_base_c_super_id(object: usize) -> usize {
    let mut parent = object;
    let mut stage = 0u32;
    while stage < 5 {
        let child = SFStateVirtualID::at(parent as usize).unk_30() as usize;
        let vtable = SVtableObjectS::at(child as usize).vtable() as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return parent;
        }
        // 0x80061F20: `+0x30` is loaded again after the probe.
        parent = SFStateVirtualID::at(parent as usize).unk_30() as usize;
        stage += 1;
    }
    // 0x80061FA4: the recursion gets the fifth child, the last one tested.
    crate::platform::in_frame(0x8006_1EF0, || s_f_state_virtual_id_c_da_light_base_c_super_id(parent))
}

// ---------------------------------------------------------------------------
// 0x80061FD0 - compare the name suffix after the last ':'
// ---------------------------------------------------------------------------

/// Reports whether the object's `vtable[8]` name has the same text after its
/// last `':'` as `name` does after its last `':'`.
///
/// Both sides go through `strrchr(s, ':')` and add one. When the reference
/// string contains no colon the original keeps the whole string; when the
/// object's own name contains no colon it passes `0 + 1` to `strcmp` without a
/// guard (the export shows the bare `iVar1 + 1`, so that path is preserved).
///
/// # Original
/// - Ghidra: `FUN_80061FD0` at `0x80061FD0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80061fd0_FUN_80061fd0.c`
///
/// # Arguments
/// - `object`: interface-like object whose first word is the vtable; slot
///   `+0x20` returns the `char *` name.
/// - `name`: reference C string.
///
/// # Returns
/// `true` when `strcmp` reports equality.
///
/// # Side effects
/// Only the two string reads and the vtable call.
///
/// # Confidence
/// high - the `0x3A` separator, both `strrchr` calls, the `+1` adjustments and
/// the `strcmp(...) == 0` result are literal. Prologue 16 bytes, `blr` at
/// `0x80062054` (real body 132 bytes; 136 in `functions.tsv` with the pad).
pub unsafe fn s_f_state_id_c_da_light_base_c_is_same_name(object: usize, name: usize) -> bool {
    let mut reference = name;
    let colon = platform::call2(FN_802E1C40_D, name as u32, 0x3A) as usize;
    if colon != 0 {
        reference = colon + 1;
    }
    let vtable = SVtableObjectS::at(object as usize).vtable() as usize;
    let method = platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_DA_LIGHT_BASE_GET_NAME) as usize;
    let own_name = platform::call1(method, object as u32) as usize;
    let own_colon = platform::call2(FN_802E1C40_D, own_name as u32, 0x3A) as usize;
    let diff = platform::call2(FN_802E1AB4_D, (own_colon + 1) as u32, reference as u32) as i32;
    diff == 0
}

// ---------------------------------------------------------------------------
// 0x80062090 - invoke the member pointer at `owner + 0x18`
// ---------------------------------------------------------------------------

/// Invokes the pointer-to-member function embedded at `owner + 0x18` with
/// `object` as the receiver and `owner` as a trailing argument.
///
/// The original sets `r12 = owner + 0x18` (the 12-byte PMF record), `r3 = r4 =
/// object` and `r5 = owner`, then calls the thunk `0x802DCBFC`; see
/// [`invoke_pmf_d`].
///
/// # Original
/// - Ghidra: `FUN_80062090` at `0x80062090` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80062090_FUN_80062090.c`
///
/// # Arguments
/// - `owner`: object holding the member pointer at `+0x18`; also passed as the
///   third argument.
/// - `object`: receiver (`r3`/`r4`).
///
/// # Returns
/// Nothing; the thunk tail-calls the target and the result is discarded.
///
/// # Confidence
/// medium - the register setup and the `0x802DCBFC` call are literal, but the
/// `r12` member-pointer convention had to be reimplemented; the symptom that
/// `r12` is the only difference from `0x800620C0` (`+0x24`) confirms the two
/// are consecutive PMF slots. Prologue 16 bytes, `blr` at `0x800620BC`
/// (real body 44 bytes; 48 in `functions.tsv` with the pad).
pub unsafe fn s_f_state_id_c_da_light_base_c_execute_state(owner: usize, object: usize) {
    invoke_pmf_d(owner + 0x18, object, object as u32, owner as u32);
}

// ---------------------------------------------------------------------------
// 0x800620C0 - invoke the member pointer at `owner + 0x24`
// ---------------------------------------------------------------------------

/// Invokes the pointer-to-member function embedded at `owner + 0x24`; the
/// twin of [`s_f_state_id_c_da_light_base_c_execute_state`] for the next PMF slot.
///
/// # Original
/// - Ghidra: `FUN_800620C0` at `0x800620C0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800620c0_FUN_800620c0.c`
///
/// # Arguments
/// - `owner`: object holding the member pointer at `+0x24`.
/// - `object`: receiver (`r3`/`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - same reimplemented `r12` member-pointer convention as
/// [`s_f_state_id_c_da_light_base_c_execute_state`]; the only difference in the image is `+0x18` vs `+0x24`.
/// Prologue 16 bytes, `blr` at `0x800620EC` (real body 44 bytes; 48 in
/// `functions.tsv` with the pad).
pub unsafe fn s_f_state_id_c_da_light_base_c_finalize_state(owner: usize, object: usize) {
    invoke_pmf_d(owner + 0x24, object, object as u32, owner as u32);
}
