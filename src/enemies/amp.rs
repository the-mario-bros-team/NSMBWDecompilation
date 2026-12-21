//! `daEnBirikyu_c`: 18 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Replays the `body_wait` clip on the `+0x584` holder and snaps its first
/// frame into the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a1a200` at `0x80A1A200` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a200_FUN_80a1a200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `0` and commits one frame.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight and the two commits are literal.
pub unsafe fn fn_80a1a200(this: usize) {
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B37900) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN116_DAT_80B2B4F8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN116_DAT_80B2B4F8)) as f64,
        (this + 0x584) as u32,
    );
}

/// Per-frame step of the `0xD` state: advances the `+0x544` clip and asks the
/// `+0x5F4` effect owner to play `Wm_en_birikyu`.
///
/// # Original
/// - Ghidra: `FUN_80a1a290` at `0x80A1A290` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a290_FUN_80a1a290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One virtual call on `+0x544`, the [`fn_80a19ee0`] bob step, and the `+0xA0`
/// slot of `+0x5F4` with the effect name and the `+0x5E8` matrix.
///
/// # Safety
/// `this` must be live and both holders constructed.
///
/// # Confidence
/// high - the effect name, the slot and the matrix argument are literal.
pub unsafe fn fn_80a1a290(this: usize) {
    let clip_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(clip_vtable + 0x1C) as usize, (this + 0x544) as u32);
    fn_80a19ee0(this);
    let effect_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_5f4() as usize;
    call6(
        platform::read_u32(effect_vtable + 0xA0) as usize,
        (this + 0x5F4) as u32,
        crate::platform::rel(EN116_STR_80B37CE8) as u32,
        0,
        (this + 0x5E8) as u32,
        0,
        0,
    );
}

/// Replays the `body_stop` clip, seeds the `+0x71C` countdown with `0x78` and
/// clears bit `3` of the `+0x38E` flags.
///
/// # Original
/// - Ghidra: `FUN_80a1a300` at `0x80A1A300` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a300_FUN_80a1a300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `1`, writes `+0x71C` and `+0x38E`.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight, the countdown and the mask are literal.
pub unsafe fn fn_80a1a300(this: usize) {
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B3790C) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN116_DAT_80B2B4F8)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN116_DAT_80B2B4F8)) as f64,
        (this + 0x584) as u32,
    );
    crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_71c(0x78);
    crate::game::layouts::DActor::at(this as usize).set_exec_stop_mask(crate::game::layouts::DActor::at(this as usize).exec_stop_mask() & 0xF7);
}

/// Per-frame step of the `0x1E` state: counts down `+0x71C` and leaves the
/// state through the `+0x2C` selector of the `+0x394` node.
///
/// # Original
/// - Ghidra: `FUN_80a1a3a0` at `0x80A1A3A0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a3a0_FUN_80a1a3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Advances `+0x544`, writes `+0x71C` and, on expiry, calls the `+0xD4` state
/// slot with the selector result.
///
/// # Safety
/// `this` must be live and both node interfaces must be valid.
///
/// # Confidence
/// medium - the export prints the [`fn_80a19ee0`] call without its receiver;
/// the register still holds `this`, so it is passed explicitly.
pub unsafe fn fn_80a1a3a0(this: usize) {
    // inferred: the export drops the argument of FUN_80a19ee0; r3 holds `this`.
    fn_80a19ee0(this);
    let clip_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(clip_vtable + 0x1C) as usize, (this + 0x544) as u32);
    if call1(FN_80169020, (this + 0x584) as u32) != 0 {
        let remaining = (crate::game::layouts::DaEnBirikyu::at(this as usize).unk_71c() as i32) - 1;
        crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_71c((remaining) as u32);
        if remaining == 0 {
            let node_vtable = platform::read_u32(this + 0x394) as usize;
            let state = call1(
                platform::read_u32(node_vtable + 0x2C) as usize,
                (this + 0x394) as u32,
            );
            let own = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(platform::read_u32(own + 0xD4) as usize, this as u32, state);
        }
    }
}


/// Allocating constructor of the `0x730`-byte actor that follows the
/// `daikonbou` binder's actor family.
///
/// The body builds the same four holder layers as [`fn_80a18280`] consumes
/// (`+0x524` parameters, `+0x544` animation, `+0x584` second animation,
/// `+0x5C8`/`+0x5F4` owner interfaces) and zeroes its `+0x708` state block.
///
/// # Original
/// - Ghidra: `FUN_80a19850` at `0x80A19850` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19850_FUN_80a19850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x730` bytes, builds five holder sub-objects and writes the
/// class vtable `0x80B37918` at `+0x60`.
///
/// # Safety
/// The heap and the base constructor `0x80094E80` must be usable.
///
/// # Confidence
/// medium - the size, the vtables, the holder offsets and every zero store are
/// literal; the holder roles are inherited from the binder that consumes them.
pub unsafe fn fn_80a19850() -> usize {
    let base = call1(FN_801628C0, 0x730) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(EN85_VT_80B37918) as u32);
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(EN85_VT_80B330E0) as u32);
        platform::write_u32(base + 0x5BC, EN85_WORD_803295D8 as u32);
        platform::write_u32(base + 0x5C0, 0);
        platform::write_u32(base + 0x5C4, 0);
        call1(FN_8016A5E0, (base + 0x5C8) as u32);
        platform::write_u32(base + 0x5BC, EN85_WORD_80329518 as u32);
        platform::write_u32(base + 0x5E4, 0);
        call1(FN_802D7AA0, (base + 0x5F4) as u32);
        platform::write_u32(base + 0x5F4, EN85_WORD_80329958 as u32);
        platform::write_u32(base + 0x708, 0);
        platform::write_u32(base + 0x70C, 0);
        platform::write_u8(base + 0x710, 0);
        platform::write_u8(base + 0x711, 0);
        platform::write_u32(base + 0x714, 0);
        platform::write_u32(base + 0x718, 0);
        platform::write_u32(base + 0x720, 0);
        platform::write_u32(base + 0x724, platform::read_u32(crate::platform::rel(EN85_WORD_80B2B4C0)));
    }
    base
}

/// First state normaliser of the `0x630`-byte actor block.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a1a9f0` at `0x80A1A9F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a9f0_FUN_80a1a9f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80a1a9f0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80a1a9f0`].
///
/// # Original
/// - Ghidra: `FUN_80a1aa50` at `0x80A1AA50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aa50_FUN_80a1aa50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same two calls as [`fn_80a1a9f0`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80a1a9f0`].
pub unsafe fn fn_80a1aa50(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80357BF4` in the `main.dol` data
/// section. The constant producer of the `0x630`-byte actor block.
///
/// # Original
/// - Ghidra: `FUN_80a1aab0` at `0x80A1AAB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aab0_FUN_80a1aab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80a1aab0() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The export shows five unrolled checks followed by a self-recursion; that is
/// the compiler's form of the plain loop below, exactly as in
/// [`fn_80a11360`].
///
/// # Original
/// - Ghidra: `FUN_80a1aba0` at `0x80A1ABA0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aba0_FUN_80a1aba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the two dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80a1aba0(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a1ac80` at `0x80A1AC80` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ac80_FUN_80a1ac80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp` pair, exactly as recorded for [`fn_80a11440`].
pub unsafe fn fn_80a1ac80(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// First deleting-destructor forwarder of the `0x630`-byte actor block.
///
/// # Original
/// - Ghidra: `FUN_80a1ad40` at `0x80A1AD40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ad40_FUN_80a1ad40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state object passed as the third word.
/// - `object`: object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// low - the visible call is exact, but the hidden `r12` operand is not
/// modelled, the same limitation recorded for the wave-99 forwarders.
pub unsafe fn fn_80a1ad40(state: u32, object: u32) {
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Second, byte-identical copy of [`fn_80a1ad40`].
///
/// # Original
/// - Ghidra: `FUN_80a1ad70` at `0x80A1AD70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ad70_FUN_80a1ad70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state object passed as the third word.
/// - `object`: object passed twice.
///
/// # Side effects
/// Tail-jumps through `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a1ad40`].
///
/// # Confidence
/// low - body matches [`fn_80a1ad40`] byte for byte; the hidden operand is not
/// modelled.
pub unsafe fn fn_80a1ad70(state: u32, object: u32) {
    // observed: same modelled r12 this-adjust convention as fn_80a1ad40.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

/// Binds the `bilikyu` model, its node and its two animation holders, starts
/// the `body_wait` clip and commits the first frame of the actor.
///
/// # Original
/// - Ghidra: `FUN_80a19a70` at `0x80A19A70` (352 bytes)
/// - Extent: `0x80A19A70..0x80A19BD0` (352 bytes), closing `blr` at `0x80A19BCC`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19a70_FUN_80a19a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor, already constructed.
///
/// # Side effects
/// Writes `+0x540` (model), `+0x544` (matrix holder), `+0x584` (clip holder)
/// and `+0x5BC` (second animation holder); all four holders then advance one
/// frame through `0x80166310`.
///
/// # Safety
/// `this` must be the freshly constructed object and the archive manager block
/// at `0x8042A038` must already be initialised.
///
/// # Confidence
/// high - the loader, both node names, the clip names and every holder call are
/// literal in the export.
pub unsafe fn fn_80a19a70(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(EN116_STR_80B378F8) as u32,
        crate::platform::rel(EN116_STR_80B378E4) as u32,
    );
    crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_540(model);
    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B378F8) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x128,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x544) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B37900) as u32);
    let mut pair = crate::platform::GuestLocal::new( [node, clip]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (this + 0x584) as u32,
        pair.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    let anim = call2(FN_8023A190, (this + 0x540) as u32, crate::platform::rel(EN116_STR_80B378F8) as u32);
    let mut anim_pair = crate::platform::GuestLocal::new( [node, anim]);
    let mut anim_word = crate::platform::GuestLocal::new( [anim]);
    call6(
        FN_80165C30,
        (this + 0x5BC) as u32,
        anim_pair.as_mut_ptr() as u32,
        anim_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let hold_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_544() as usize;
    call2(
        platform::read_u32(hold_vtable + 0x18) as usize,
        (this + 0x544) as u32,
        (this + 0x5BC) as u32,
    );
    let mut single = crate::platform::GuestLocal::new( [anim]);
    call5(
        FN_80165FD0,
        (this + 0x5BC) as u32,
        (this + 0x544) as u32,
        single.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80166310,
        read_f32(crate::platform::rel(EN116_DAT_80B2B4F8)) as f64,
        (this + 0x5BC) as u32,
        0,
    );
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Retires the actor: refreshes the matrix, releases the clip holder and either
/// plays the `0x1CE` impact or resets the `+0x5BC` animation holder.
///
/// The `+0x390` byte selects the path: when it is zero and the node does *not*
/// currently sit in the `0x80358004` (`InIceLump`) state, the effect is emitted
/// at the actor position and `+0x5BC` is reset through its own `+0x14` slot.
/// Every other case falls through to `0x801662F0(1.0, +0x5BC, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a19bd0` at `0x80A19BD0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19bd0_FUN_80a19bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being retired.
///
/// # Returns
/// The constant `1` the engine expects from a retired actor.
///
/// # Side effects
/// Two virtual calls on `+0x394`, one on `+0x5BC`, the `0x1CE` effect and the
/// base teardown `0x80064F50`.
///
/// # Safety
/// `this` must be live and its `+0x394` node must have a valid vtable.
///
/// # Confidence
/// high - the `(int)(-x | x)` test is Ghidra's `x == 0` idiom, and every other
/// call and store is literal.
pub unsafe fn fn_80a19bd0(this: usize) -> u32 {
    let node_offset = this + 0x394;
    let vtable = platform::read_u32(node_offset) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, node_offset as u32);
    platform::in_frame(crate::platform::rel(0x80A1_9DF0u32), || fn_80a19df0(this));
    let mut released = false;
    if platform::read_u8(this + 0x390) == 0 {
        let node = call1(platform::read_u32(vtable + 0x28) as usize, node_offset as u32);
        let node_vtable = platform::read_u32(node as usize) as usize;
        let state = call2(
            platform::read_u32(node_vtable + 0x14) as usize,
            node,
            STATE_80358004 as u32,
        );
        if state == 0 {
            let id = platform::read_u32(this);
            let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call5(
                EN116_FN_80198660,
                platform::read_u32(DAT_80429D5C),
                0x1CE,
                id,
                point.as_ptr() as u32,
                0,
            );
            let hold_vtable = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_5bc() as usize;
            call1(
                platform::read_u32(hold_vtable + 0x14) as usize,
                (this + 0x5BC) as u32,
            );
            released = true;
        }
    }
    if !released {
        call3_f64(
            FN_801662F0,
            read_f32(crate::platform::rel(EN116_DAT_80B2B4C0)) as f64,
            (this + 0x5BC) as u32,
            0,
        );
    }
    call2(FN_80064F50, this as u32, 0);
    1
}

/// Rebuilds the actor matrix from its position, the `+0x724` bob offset and the
/// three angles, commits it to the `+0x544` holder and advances the animation.
///
/// # Original
/// - Ghidra: `FUN_80a19df0` at `0x80A19DF0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19df0_FUN_80a19df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, submits it to `+0x544` together with the
/// reference vector at `+0xDC`, then runs [`fn_80a19f30`].
///
/// # Safety
/// `this` must be live and its `+0x544` holder constructed.
///
/// # Confidence
/// high - the four position words, the three angle words and the five holder
/// calls are literal; `0x80064AF0` is the same rotation helper used by
/// [`fn_80a00940`].
pub unsafe fn fn_80a19df0(this: usize) {
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DaEnBirikyu::at(this as usize).unk_724();
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        y.to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let angles = [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ];
    let mut rotated = crate::platform::GuestLocal::new( angles);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotated.as_mut_ptr() as u32,
        1,
    );

    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        FN_801C0BD0,
        x as f64,
        y as f64,
        z as f64,
        (this + 0x7C) as u32,
    );

    // observed: 0x8016EDD0 receives the middle angle, 0x8016ECB0 the first and
    // 0x8016EEF0 the third, exactly as in fn_80a00940.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (this + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (this + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (this + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x544) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80A1_9F30u32), || fn_80a19f30(this));
}

/// Steps the `+0x724` bob offset up or down from the `+0x720` frame counter.
///
/// Bits `0x20` of the counter choose the direction; the magnitude is the
/// constant at `0x80B2B500` on every frame.
///
/// # Original
/// - Ghidra: `FUN_80a19ee0` at `0x80A19EE0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19ee0_FUN_80a19ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x720` counter and `+0x724` offset are stepped.
///
/// # Side effects
/// Increments `+0x720` and writes `+0x724`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the counter, the `0x20` mask and both branches are literal.
pub unsafe fn fn_80a19ee0(this: usize) {
    let count = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_720().wrapping_add(1);
    crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_720(count);
    let step = read_f32(crate::platform::rel(EN116_DAT_80B2B500));
    let offset = crate::game::layouts::DaEnBirikyu::at(this as usize).unk_724();
    if count & 0x20 != 0 {
        crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_724(offset - step);
    } else {
        crate::game::layouts::DaEnBirikyu::at(this as usize).set_unk_724(offset + step);
    }
}

/// Reads animation matrix `0` of the `+0x544` holder and copies it to `+0x5E8`.
///
/// # Original
/// - Ghidra: `FUN_80a19f30` at `0x80A19F30` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19f30_FUN_80a19f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Fills the 52-byte scratch matrix and writes the same 52 bytes at `+0x5E8`.
///
/// # Safety
/// `this` must be live and its `+0x544` holder constructed.
///
/// # Confidence
/// high - the slot index, the holder and the destination are literal.
pub unsafe fn fn_80a19f30(this: usize) {
    call1(FN_80168400, (this + 0x544) as u32);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        FN_80168180,
        (this + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_mut_ptr() as u32,
        (this + 0x5E8) as u32,
    );
}

/// Contact callback: switches the actor to the "hit by player" state when the
/// `+0x394` node carries the `0x80B6F558` name and the attacker reports a `9`
/// contact.
///
/// # Original
/// - Ghidra: `FUN_80a1a150` at `0x80A1A150` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a150_FUN_80a1a150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the hit actor.
/// - `value`: second contact argument; unused by the body.
/// - `record`: two-word contact record; word `+0x4` is the attacking actor.
///
/// # Side effects
/// Calls the `+0x3F4` contact slot of the attacker's `+0x60` interface and then
/// the `+0xD4` state slot of this actor.
///
/// # Safety
/// `this`, `record` and the attacker interface must be valid.
///
/// # Confidence
/// high - the name test, the `9` contact id and the state store are literal.
pub unsafe fn fn_80a1a150(this: usize, _value: u32, record: usize) {
    let vtable = platform::read_u32(this + 0x394) as usize;
    let node = call1(
        platform::read_u32(vtable + 0x28) as usize,
        (this + 0x394) as u32,
    );
    let node_vtable = platform::read_u32(node as usize) as usize;
    let name = call2(
        platform::read_u32(node_vtable + 0x14) as usize,
        node,
        crate::platform::rel(EN116_DAT_80B6F558) as u32,
    );
    if name != 0 {
        let attacker = platform::read_u32(record + 4) as usize;
        let interface = platform::read_u32(attacker + 0x60) as usize;
        let hit = call3(
            platform::read_u32(interface + 0x3F4) as usize,
            attacker as u32,
            this as u32,
            9,
        );
        if hit != 0 {
            let own = platform::read_u32(this + crate::game::layouts::DaEnBirikyu::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(own + 0xD4) as usize,
                this as u32,
                crate::platform::rel(EN116_STATE_80B6F598) as u32,
            );
        }
    }
}
