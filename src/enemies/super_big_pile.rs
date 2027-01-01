//! `daEnSuperBigPile_c`: 8 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


// ---------------------------------------------------------------------------
// Per-frame step
// ---------------------------------------------------------------------------

use super::common_ag::*;
use crate::game::layouts::{DaEnSuperBigPile, SuperBigPileNode};

/// Runs one frame of the `togezo` scene: query, member teardown, position
/// refresh, dispatch.
///
/// Sequence, in original order:
/// 1. `(*vtable[0x2E0])()` with `this` in `r3`; the result is stored at
///    `+0x694`;
/// 2. `(*vtable[0x10])()` of the member object at `+0x394` (its vptr is at
///    `+0x394`, so the receiver is `this + 0x394`);
/// 3. [`da_en_super_big_pile_rolling`];
/// 4. [`da_en_super_big_pile_calc_mdl`];
/// 5. `(*vtable[0x2CC])()` with `this` in `r3`.
///
/// # Original
/// - Ghidra: `FUN_8003ccc0` at `0x8003CCC0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003ccc0_FUN_8003ccc0.c`
/// - observed: the only `bclr` is at `0x8003CD34`, so the extent is `0x78`
///   (120 bytes) and matches `functions.tsv` exactly.
///
/// # Arguments
/// - `this`: the scene; vtable at `+0x60`, member object at `+0x394`, result
///   slot at `+0x694`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Three virtual calls, one member virtual call and whatever steps 3 and 4 do;
/// `+0x694` is overwritten.
///
/// # Safety
/// `+0x60` must hold a live vtable with slots `+0x2E0`/`+0x2CC`, and `+0x394`
/// must be a live member object whose own vptr is readable and has slot
/// `+0x10`.
///
/// # Confidence
/// high - the three `lwz r12,0x60(r31)` + `lwz r12,<slot>(r12)` + `bcctr`
/// groups, the `addi r3,r31,916` receiver of the `+0x394` call, the two `bl`
/// to the neighbouring bodies and the literal `li r3,1` are all explicit.
pub unsafe fn da_en_super_big_pile_execute(this: usize) -> u32 {
    let query = vtable_method(this, 0x60, 0x2E0);
    crate::game::layouts::DaEnSuperBigPile::at(this as usize)
        .set_unk_694(platform::call1(query, p32(this)));

    let reset = vtable_method(this + 0x394, 0x00, 0x10);
    platform::call1(reset, p32(this + crate::enemies::common_ag::STATE_MGR));

    crate::platform::call1(0x8003_CF40usize, this as u32);
    crate::platform::call1(0x8003_CE20usize, this as u32);

    let dispatch = vtable_method(this, 0x60, 0x2CC);
    platform::call1(dispatch, p32(this));
    1
}

// ---------------------------------------------------------------------------
// Sprite-record refresh
// ---------------------------------------------------------------------------

/// Writes the scene position and angle triple into the sprite record at
/// `+0x7C` and rebinds the record at `+0x544`.
///
/// Sequence, in original order: virtual slot `+0x2C0` (receiver `this`), then
/// virtual slot `+0x2D0` with `r3 = &position` and `r4 = this` (it fills the
/// three `f32` at `this + 0x1C..0x24` of the frame). The three `u16` angles at
/// `+0x100..+0x104` are copied to the stack and `0x80064AF0(position, angles,
/// 1)` normalises them **in place**; the normalised values are then read back
/// and written into the sprite record through `0x8016EEF0` (`+0x104`),
/// `0x8016EDD0` (`+0x102`) and `0x8016ECB0` (`+0x100`) - reverse order, exactly
/// as in [`da_en_big_pile_calc_mdl`]. Finally `0x8016A170(+0x544, +0x7C)`,
/// `0x8016A150(+0x544, +0xDC)` and `0x8016A1A0(+0x544, 0)` rebind the emitter.
///
/// # Original
/// - Ghidra: `FUN_8003ce20` at `0x8003CE20` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003ce20_FUN_8003ce20.c`
/// - observed: the terminal `bclr` is at `0x8003CF08` and ends at
///   `0x8003CF0C`, so the extent is `0xEC` (236 bytes) and matches
///   `functions.tsv` exactly.
///
/// # Arguments
/// - `this`: the scene; angle source `+0x100..+0x104`, sprite record `+0x7C`,
///   second source record `+0xDC`, emitter `+0x544`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls, one three-operand normaliser, the position emitter
/// `0x801C0BD0` and five record-binding calls.
///
/// # Safety
/// `+0x60` must hold a live vtable with slots `+0x2C0`/`+0x2D0`; the `+0x7C`
/// sprite record and the `+0x544` emitter must be live.
///
/// # Confidence
/// high - every load, store, stack slot and call operand is literal
/// (`addi r3,r1,28` for the position, `addi r4,r1,20` for the angles, the
/// `lhz` read-back of `0x18`/`0x16`/`0x14` after `0x80064AF0`). The roles of
/// the two virtual slots are `// inferred:` from the `f32 x3` output shape and
/// from the twin sequence in [`da_en_big_pile_calc_mdl`].
pub unsafe fn da_en_super_big_pile_calc_mdl(this: usize) {
    let super_big_pile = DaEnSuperBigPile::at(this);
    platform::call1(vtable_method(this, 0x60, 0x2C0), p32(this));

    let mut position = crate::platform::GuestLocal::new([0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call2(
        vtable_method(this, 0x60, 0x2D0),
        p32(position_ptr),
        p32(this),
    );

    let mut angles = crate::platform::GuestLocal::new([
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    let angles_ptr = angles.as_mut_ptr() as usize;
    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);

    // observed: the angles are re-read *after* `0x80064AF0`, which normalises
    // the triple in place, and the three setters take them in reverse order.
    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(super_big_pile.unk_7c_addr() as usize),
    );

    let mut third = crate::platform::GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(super_big_pile.unk_7c_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );
    let mut second = crate::platform::GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(super_big_pile.unk_7c_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );
    let mut first = crate::platform::GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(super_big_pile.unk_7c_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(super_big_pile.unk_544_addr() as usize), p32(super_big_pile.unk_7c_addr() as usize));
    platform::call2(SCN_LEAF_SET_SCALE, p32(super_big_pile.unk_544_addr() as usize), p32(super_big_pile.unk_dc_addr() as usize));
    platform::call2(SCN_LEAF_CALC, p32(super_big_pile.unk_544_addr() as usize), 0);
}

// ---------------------------------------------------------------------------
// Angle integration
// ---------------------------------------------------------------------------

/// Advances the `i16` angle at `+0x102` by `rate * count`, clamped at `0xA00`.
///
/// Sequence (observed): `f31 = (*vtable[0x2C8])(this)`, then
/// `count = (i16)(*vtable[0x2E4])(this)`. The count is converted through the
/// signed `int -> double` idiom (`lis 0x4330` / `xoris 0x8000` / `lfd` of the
/// `2^52` constant at `r2 - 0x79E0`), so it is the *signed* `i16` value. The
/// product `rate * (f32)count` is truncated toward zero (`fctiwz`) and
/// truncated again to `i16` (`extsh`), then clamped: values above `0xA00`
/// (2560) become `0xA00`; there is no negative clamp. The clamped step is added
/// to the `i16` at `+0x102` with a 16-bit store (`sth`), so the field wraps.
///
/// # Original
/// - Ghidra: `FUN_8003cf40` at `0x8003CF40` (16 bytes in `functions.tsv`)
/// - Evidence: `work/ghidra/main-gb/export/8003cf40_FUN_8003cf40.c`
/// - observed: the `functions.tsv` size of `16` is a **prologue artefact** of
///   the `main` analysis. The prologue starts at `0x8003CF40`, the terminal
///   `bclr` is at `0x8003CFE8` and the next body begins at `0x8003CFEC`, so the
///   real extent is `0xAC` (172 bytes); the `main-gb` export lists exactly
///   `172` and its decompile covers the whole body. The four-byte artefact is
///   why the Ghidra listing also prints unreachable blocks and `GQR` noise
///   (`ldexpf`, `unaff_GQR0`) that are not instructions of this body.
///
/// # Arguments
/// - `this`: the scene; vtable at `+0x60`, angle field `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls; one read-modify-write of `+0x102`.
///
/// # Safety
/// `+0x60` must hold a live vtable whose `+0x2C8` slot returns `f32` and whose
/// `+0x2E4` slot accepts `this` and returns a `u32` whose low half is the count.
///
/// # Confidence
/// high - the two `bcctr` groups, `extsh`, the `0x4330`/`xoris` conversion
/// idiom, `fctiwz`, `cmpi 0xa00` with its `li r3,0xa00`, `lha 0x102` /
/// `add` / `sth 0x102` are all literal. The only modelled detail is `fctiwz`
/// versus Rust's saturating `as i32`, which can differ only for products
/// outside the `i32` range.
pub unsafe fn da_en_super_big_pile_rolling(this: usize) {
    let query = crate::platform::guest_fn!(vtable_method(this, 0x60, 0x2C8), fn(u32) -> f32);
    let rate = query(p32(this));

    let count_method = vtable_method(this, 0x60, 0x2E4);
    let count = platform::call1(count_method, p32(this)) as u16 as i16;

    let scaled = (rate * count as f32) as i32 as i16;
    let step: i16 = if scaled > 0xA00 { 0xA00 } else { scaled };

    let current = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_add(step) as u16) as i16);
}

// ---------------------------------------------------------------------------
// Release wrapper and child walk
// ---------------------------------------------------------------------------

/// Releases one record and frees it when the flag asks for it.
///
/// `0x8015F800(this, 0)` runs the release (it is itself a "release, then free
/// when `flags > 0`" wrapper, so it only releases here); when `flag > 0`,
/// `0x802B9280(this)` performs the actual free. The record pointer is returned
/// unchanged in every path, including the null one.
///
/// # Original
/// - Ghidra: `FUN_8003d890` at `0x8003D890` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003d890_FUN_8003d890.c`
/// - observed: the terminal `bclr` is at `0x8003D8E8` and ends at
///   `0x8003D8EC`, so the extent is `0x5C` (92 bytes) and matches
///   `functions.tsv` exactly.
///
/// # Arguments
/// - `this`: the record to release; may be null.
/// - `flag`: signed free request; the free runs only when it is `> 0`.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// One release call, plus one free call when `this` is non-null and `flag > 0`.
///
/// # Safety
/// `this` must be null or a live record whose vtable is the one `0x8015F800`
/// expects.
///
/// # Confidence
/// high - the `cmpi`/`beq` null guard, the `li r4,0` release call, the
/// `cmpi cr7,r31,0` + `bng` signed test and the `mr r3,r30` return are literal;
/// the body is instruction-identical to [`state_id_destroy_80037d20`].
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks up to five `+0x30` child links, stopping at the first node whose
/// virtual slot `+0x0C` answers non-zero, then recurses once.
///
/// Each level calls `(*vtable_of(*(node + 0x30))[0x0C])(*(node + 0x30))`; the
/// **parent** of the level that answers non-zero is returned. When all five
/// levels answer zero the walk recurses with the next child
/// (`s_f_state_virtual_id_da_en_super_big_pile_super_id(*(node + 0x30))`), so the whole thing is a bounded
/// tree-descent that prefers the deepest matching ancestor chain.
///
/// # Original
/// - Ghidra: `FUN_8003d9d0` at `0x8003D9D0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003d9d0_FUN_8003d9d0.c`
/// - observed: the terminal `bclr` is at `0x8003DAAC` and ends at
///   `0x8003DAB0`, so the extent is `0xE0` (224 bytes) and matches
///   `functions.tsv` exactly.
///
/// # Arguments
/// - `this`: starting node; `+0x30` is its child link.
///
/// # Returns
/// The node selected by the walk (possibly `this` itself).
///
/// # Side effects
/// Five to six indirect calls; recursion depth grows with the tree height.
///
/// # Safety
/// Every `+0x30` link must be a readable node with a readable vptr and a valid
/// `+0x0C` slot. Recursion assumes the tree is finite.
///
/// # Confidence
/// high - the five unrolled `lwz r3,0x30(...)` / `lwz r12,0x0(r3)` /
/// `lwz r12,0xc(r12)` / `bcctr` groups, the `lwz r31,0x30(r31)` advances at
/// `0x8003DA00`/`0x8003DA20`/`0x8003DA40`/`0x8003DA60` and the final
/// `bl 0x8003D9D0` at `0x8003DA88` are explicit. The meaning of the `+0x0C`
/// predicate is *not* proven and stays unnamed.
pub unsafe fn s_f_state_virtual_id_da_en_super_big_pile_super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = SuperBigPileNode::at(node as usize).unk_30() as usize;
        let method = vtable_method(child, 0x00, 0x0C);
        if platform::call1(method, p32(child)) != 0 {
            return node;
        }
        // 0x8003DA00: `+0x30` is loaded again after the probe.
        node = SuperBigPileNode::at(node as usize).unk_30() as usize;
    }
    platform::in_frame(0x8003_D9D0u32, || s_f_state_virtual_id_da_en_super_big_pile_super_id(node))
}

/// Compares the `':'`-tail of a name with the `':'`-tail of the object's own
/// current name.
///
/// Both strings are searched for `0x3A` (`':'`) with `0x802E1C40`; when the
/// search hits, the compared pointer advances past it. The object's name comes
/// from virtual slot `+0x20` (receiver `this` in `r3`). As in [`s_f_state_id_da_en_shell_is_same_name`],
/// the *object* side always advances by one byte even when the search returned
/// null, which is how the original behaves. The compare itself is
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_8003dab0` at `0x8003DAB0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003dab0_FUN_8003dab0.c`
/// - observed: the terminal `bclr` is at `0x8003DB34` and ends at
///   `0x8003DB38`, so the extent is `0x88` (136 bytes) and matches
///   `functions.tsv` exactly.
///
/// # Arguments
/// - `this`: object whose vptr is at `+0x00` and whose slot `+0x20` returns its
///   name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call; no writes.
///
/// # Safety
/// `name` and the name returned by slot `+0x20` must be readable C strings.
///
/// # Confidence
/// high for the instruction sequence (byte-identical to [`s_f_state_id_da_en_shell_is_same_name`]);
/// medium for the string roles of `0x802E1C40`/`0x802E1AB4`, which are
/// identified only from this call shape.
pub unsafe fn s_f_state_id_da_en_super_big_pile_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(STRRCHR, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0x00, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, current, 0x3A);
    platform::call2(STRCMP, tail.wrapping_add(1), key as u32) == 0
}

// ---------------------------------------------------------------------------
// `0x802DCBFC` adjustor thunks
// ---------------------------------------------------------------------------

/// Forwards `(b, b, a)` to the register-indirect dispatcher `0x802DCBFC` with
/// the descriptor `a + 0x18`.
///
/// Sequence (observed): `r5 = r3`, `r3 = r4` (so `r4` survives as the second
/// register argument and `r5` carries the first), `r12 = r5 + 0x18`, call.
/// Unlike the copy at `0x80037E40`, this thunk's `r12` descriptor is **live**:
/// `0x802DCBFC` reads its slot table from `r12`, so the descriptor is
/// `a + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8003db70` at `0x8003DB70` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003db70_FUN_8003db70.c`
/// - observed: the only `bclr` is at `0x8003DB9C`, so the extent is `0x30`
///   (48 bytes) and matches `functions.tsv` exactly.
///
/// # Arguments
/// - `a`: descriptor owner; its `+0x18` sub-object is the `r12` descriptor.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatched slot does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must be the dispatcher descriptor the original call site used,
/// and `b` must be valid for the selected slot.
///
/// # Confidence
/// medium - the operand permutation (`mr r5,r3` / `mr r3,r4`) and the `+0x18`
/// descriptor offset are literal; the callee has no recovered control flow and
/// `platform` has no helper that can load `r12`, so the descriptor is documented
/// rather than expressed.
pub unsafe fn s_f_state_id_da_en_super_big_pile_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to `0x802DCBFC` with the descriptor `a + 0x24`.
///
/// Byte-identical to [`s_f_state_id_da_en_super_big_pile_execute_state`] except for `addi r12,r5,36` at
/// `0x8003DBB4`.
///
/// # Original
/// - Ghidra: `FUN_8003dba0` at `0x8003DBA0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003dba0_FUN_8003dba0.c`
/// - observed: the only `bclr` is at `0x8003DBCC`, so the extent is `0x30`
///   (48 bytes) and matches `functions.tsv` exactly.
///
/// # Arguments
/// - `a`: descriptor owner; its `+0x24` sub-object is the `r12` descriptor.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatched slot does.
///
/// # Safety
/// Same caveat as [`s_f_state_id_da_en_super_big_pile_execute_state`] with the `+0x24` descriptor.
///
/// # Confidence
/// medium - literal operand shuffle and `+0x24` offset; `interface_call` models
/// the `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_super_big_pile_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
