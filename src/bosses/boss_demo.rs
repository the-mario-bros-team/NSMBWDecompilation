//! `daBossDemo_c`: 5 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecSFStateVirtualIdDaBossDemoSuperIdParent};
use crate::ui::hud::*;


/// Releases one wipe record and returns it.
///
/// When `this` is non-null the embedded destructor `0x8015F800(this, 0)` runs;
/// when `flag` is greater than zero the storage is then returned to the
/// allocator through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8001d710` at `0x8001D710` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001d710_FUN_8001d710.c`
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the embedded destructor and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - the null guard, destructor call and free guard are literal.
pub unsafe fn s_f_state_virtual_id_da_boss_demo_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Walks up to five links of the `+0x30` animation chain.
///
/// At each level the object's child is probed through virtual slot `+0xC`; a
/// non-zero answer returns the parent object. If all five probes answer zero,
/// the body recurses on the last child's `+0x30`.
///
/// # Original
/// - Ghidra: `FUN_8001d850` at `0x8001D850` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001d850_FUN_8001d850.c`
///
/// # Arguments
/// - `this`: head of the animation chain.
///
/// # Returns
/// The first object whose child answered non-zero, or the recursive result.
///
/// # Side effects
/// Calls virtual slot `+0xC` up to five times per level.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a vtable; the chain must
/// eventually end (the original has the same recursion).
///
/// # Confidence
/// high - the five unrolled probes and the tail recursion are literal; only the
/// meaning of slot `+0xC` is inferred.
/// Walks up to five `+0x30` child links, probing virtual slot `+0xC` of each
/// child until one answers.
///
/// # Original
/// - Ghidra: `FUN_8001d850` at `0x8001D850` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/main-gb/export/8001d850_FUN_8001d850.c`
///
/// # Arguments
/// * `this` - head node whose `+0x30` chain is walked.
///
/// # Returns
/// The parent of the first child whose slot `+0xC` answers non-zero, or the
/// fourth child when all five fail.
///
/// # Side effects
/// Five virtual probes; a tail recursion when the fifth child is null.
///
/// # Safety
/// Every visited node and its `+0x30` child must be live.
///
/// # Confidence
/// high - the five unrolled probes pass `r3 = [node+0x30]` to slot `+0xC`,
/// and the failure path returns `r31` (the fourth child) unless the fifth
/// child is null, in which case it recurses with that child.
pub unsafe fn s_f_state_virtual_id_da_boss_demo_super_id(this: usize) -> usize {
    let mut parent = this;
    for _ in 0..4 {
        let child = RecSFStateVirtualIdDaBossDemoSuperIdParent::at(parent).unk_30() as usize;
        let test = vtable_method(parent, 0x30, 0xC);
        if platform::call1(test, p32(child)) != 0 {
            return parent;
        }
        parent = child;
    }
    let child = RecSFStateVirtualIdDaBossDemoSuperIdParent::at(parent).unk_30() as usize;
    let test = vtable_method(parent, 0x30, 0xC);
    if platform::call1(test, p32(child)) != 0 {
        return parent;
    }
    if child != 0 {
        return parent;
    }
    platform::in_frame(0x8001_D850u32, || s_f_state_virtual_id_da_boss_demo_super_id(child))
}

/// Compares a name against the object's own name after the first `':'`.
///
/// # Original
/// - Ghidra: `FUN_8001d930` at `0x8001D930` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/main-gb/export/8001d930_FUN_8001d930.c`
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x20` yields its own name.
/// * `name` - candidate name.
///
/// # Returns
/// `true` when both tails match through `0x802E1AB4`.
///
/// # Side effects
/// Two `strchr` calls and one `strcmp`.
///
/// # Safety
/// Both strings must be NUL-terminated and readable.
///
/// # Confidence
/// high - the `':'` search, the tail advance and the comparison are literal.
pub unsafe fn s_f_state_id_da_boss_demo_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(FN_802E1C40, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, current, 0x3A);
    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key as u32) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_8001d9f0` at `0x8001D9F0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001d9f0_FUN_8001d9f0.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - the operand permutation is literal, the callee is unresolved.
pub unsafe fn s_f_state_id_da_boss_demo_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Second copy of the `0x802DCBFC` forwarding thunk.
///
/// # Original
/// - Ghidra: `FUN_8001da20` at `0x8001DA20` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001da20_FUN_8001da20.c`
///
/// # Arguments
/// - `a`: first source operand.
/// - `b`: second source operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_boss_demo_execute_state`].
pub unsafe fn s_f_state_id_da_boss_demo_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
