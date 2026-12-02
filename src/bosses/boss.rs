//! `dEnBoss_c`: 16 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8009A960
// ---------------------------------------------------------------------------

/// Releases an object through `0x8015F800` and frees it when a size is given.
///
/// # Original
/// - Ghidra: `FUN_8009a960` at `0x8009A960` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009a960_FUN_8009a960.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2)) {
///   FUN_802b9280(param_1); } return param_1;`
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `size`: byte size; the delete only happens when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `size > 0`, `0x802B9280` ([`DELETE_ONE`]).
///
/// # Safety
/// A non-null `this` must be a live heap object of the class that installs the
/// `0x80308A80` vtable (`0x8009AEC0`) and `size` its allocation size.
///
/// # Confidence
/// high - the null guard, the comma-sequenced call and the free condition are
/// literal; the export drops the callee's arguments.
pub unsafe fn fn_8009a960(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009AAA0
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` parent links looking for a positive child query.
///
/// # Original
/// - Ghidra: `FUN_8009aaa0` at `0x8009AAA0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009aaa0_FUN_8009aaa0.c`
/// - observed: five copies of
///   `iVar1 = (**(code **)(**(int **)(param_1 + 0x30) + 0xc))();` each followed
///   by `param_1 = *(int *)(param_1 + 0x30);` when the result is zero, and the
///   recursive tail `param_1 = FUN_8009aaa0(*(undefined4 *)(param_1 + 0x30));`
///
/// # Arguments
/// - `this`: node whose parent chain is scanned.
///
/// # Returns
/// The first node whose parent's vtable slot `+0x0C` returned non-zero, or the
/// result of the recursive continuation after five links.
///
/// # Side effects
/// Calls vtable slot `+0x0C` on each visited parent.
///
/// # Safety
/// Every visited `+0x30` link must be null-or-readable with a readable vtable;
/// the recursion is unbounded in the original and is unbounded here.
///
/// # Confidence
/// high - the five unrolled levels, the `+0x0C` slot and the recursive tail are
/// literal.
pub unsafe fn fn_8009aaa0(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let parent = read_u32(node + 0x30) as usize;
        let vtable = read_u32(parent) as usize;
        if platform::call1(read_u32(vtable + 0x0C) as usize, parent as u32) != 0 {
            return node;
        }
        node = parent;
    }
    platform::in_frame(0x8009_AAA0u32, || fn_8009aaa0(read_u32(node + 0x30) as usize))
}

// ---------------------------------------------------------------------------
// 0x8009AB80
// ---------------------------------------------------------------------------

/// Compares the tail of one path with the tail of the object's path.
///
/// Both strings are truncated after their last `:` (`0x3A`) and compared with
/// `0x802E1AB4`; equal tails yield `true`.
///
/// # Original
/// - Ghidra: `FUN_8009ab80` at `0x8009AB80` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ab80_FUN_8009ab80.c`
/// - observed: `FUN_802e1c40(param_2,0x3a)`, the virtual call
///   `(**(code **)(*param_1 + 0x20))(param_1)`, a second `FUN_802e1c40`, then
///   `FUN_802e1ab4(iVar1 + 1,param_2)` and `return iVar1 == 0;`
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its path string.
/// - `path`: candidate path.
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Side effects
/// Calls the virtual path getter and the two string helpers.
///
/// # Safety
/// `this` must be a live object with a readable vtable and a callable `+0x20`
/// slot; `path` must be a readable NUL-terminated string.
///
/// # Confidence
/// high - this is the same body as [`fn_800b0690`] at a different address.
pub unsafe fn fn_8009ab80(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = read_u32(this) as usize;
    let object_path = platform::call1(read_u32(vtable + 0x20) as usize, this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x800983C0
// ---------------------------------------------------------------------------

/// Constructs the course-actor subclass: base object, vtable, list head and
/// the three tail members.
///
/// # Original
/// - Ghidra: `FUN_800983c0` at `0x800983C0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800983c0_FUN_800983c0.c`
/// - observed: the base-constructor call, `*(param_1 + 0x60) = &DAT_80311f88;`,
///   `FUN_80069020(param_1 + 0x524)`, `+0x540 = 0`, the
///   `FUN_80197300(+0x544,0,manager->+0x5BC)` list init, the two `r2-0x6E58`/
///   `-0x6E54` words stored at `+0x5A8`/`+0x5B0`/`+0x5B4`, the two vtable
///   installs on `+0x544`, `FUN_802dc9a0(+0x5B8,&LAB_80046470,0x80046490,8,6)`,
///   `FUN_80275570(+0x544,0,4)`, `+0x598 = 6`, `+0x59C = 1`, and the three tail
///   clears `+0x5F0` (u16), `+0x5F4`, `+0x5F8`; returns `param_1`.
///
/// # Arguments
/// - `this`: storage of the object being constructed (at least `0x5FC` bytes).
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs three vtables, initialises one list header and one callback pair,
/// and writes fourteen words/bytes.
///
/// # Safety
/// `this` must be writable through `+0x5FC`; the manager behind
/// [`W84_G_RESOURCE_MANAGER`] must be live.
///
/// # Confidence
/// medium - every store and call is literal, but the base constructor is printed
/// as `FUN_80094e80()` without its receiver. `r3` still holds `this` at the call
/// site, so the body passes it explicitly and marks the two `sdata2` words as
/// re-read slots rather than hard-coded values.
pub unsafe fn fn_800983c0(this: usize) -> usize {
    // observed: `FUN_80094e80();` with `r3 = param_1`. The wave-69 body
    // [`fn_80094e80`] takes no arguments, so the address call is used here to
    // keep the receiver in `r3` exactly as the original does.
    platform::call1(0x8009_4E80, this as u32);
    write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, W84_VT_80311F88 as u32);
    platform::call1(0x8006_9020, (this + 0x524) as u32);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_540(0);
    let list = this + 0x544;
    let manager = read_u32(W84_G_RESOURCE_MANAGER) as usize;
    platform::call3(
        0x8019_7300,
        list as u32,
        0,
        read_u32(manager + 0x5BC),
    );
    let vec_a = read_u32(W84_W_VEC_A);
    let vec_b = read_u32(W84_W_VEC_B);
    write_u32(list, W84_VT_80308A40 as u32);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5a8(f32::from_bits(vec_a));
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5ac(0);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5b0(vec_a);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5b4(f32::from_bits(vec_b));
    platform::call5(
        0x802D_C9A0,
        (this + 0x5B8) as u32,
        0x8004_6470,
        0x8004_6490,
        8,
        6,
    );
    platform::call3(0x8027_5570, list as u32, 0, 4);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_598(6);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_59c(1);
    write_u32(list, W84_VT_80312318 as u32);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5f0(0);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5f4(0);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_5f8(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800985B0
// ---------------------------------------------------------------------------

/// Full destructor of the course-actor subclass.
///
/// # Original
/// - Ghidra: `FUN_800985b0` at `0x800985B0` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800985b0_FUN_800985b0.c`
/// - observed: the `param_1 != 0` guard, the trivial `param_1 + 0x544 != 0`
///   test around `FUN_802dca98(param_1 + 0x5b8,...,8,6)` /
///   `FUN_80197380(param_1 + 0x544,0)`, then
///   `FUN_80069060(param_1 + 0x524,0xffffffff)`, `FUN_80095130(param_1,0)`,
///   the `0 < param_2` guard around `FUN_80162920(param_1)` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: object to destroy.
/// - `size`: when positive, the storage is released by `0x80162920`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Unregisters two callback pairs, releases the `+0x524` and `+0x544` members,
/// runs the `Wm` teardown `0x80095130`, and frees when `size > 0`.
///
/// # Safety
/// `this` must be null or a live object of at least `0x5FC` bytes.
///
/// # Confidence
/// high - all five calls and the free guard are literal; the nested
/// `+0x544 != 0` test is a compiler artefact (an address is never null) and is
/// kept as a comment instead of a branch.
pub unsafe fn fn_800985b0(this: usize, size: i32) -> usize {
    if this != 0 {
        // observed: `if (param_1 + 0x544 != 0)` - always true, so the pair is
        // unconditional.
        platform::call4(0x802D_CA98, (this + 0x5B8) as u32, 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, (this + 0x544) as u32, 0);
        platform::call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        platform::call2(0x8009_5130, this as u32, 0);
        if size > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80098700
// ---------------------------------------------------------------------------

/// Re-initialises the `+0x524` list and runs two of its refresh callbacks.
///
/// # Original
/// - Ghidra: `FUN_80098700` at `0x80098700` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80098700_FUN_80098700.c`
/// - observed: `FUN_8016a960(param_1 + 0x524,0xffffffff,DAT_80377c48,0,0x20,0);`
///   then the two virtual calls at `*(param_1 + 0x60) + 0x2cc` and `+0x2d0`
///   and `FUN_8016a9b0(param_1 + 0x524);`.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable.
///
/// # Side effects
/// Six-argument list reset, two `+0x2CC`/`+0x2D0` callbacks and one
/// `0x8016A9B0` finaliser.
///
/// # Safety
/// `this + 0x60` must hold a live vtable; `+0x524` must be an initialised list.
///
/// # Confidence
/// high - the six call-site arguments and both slots are literal.
pub unsafe fn fn_80098700(this: usize) {
    platform::call6(
        0x8016_A960,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W84_DAT_80377C48 as usize),
        0,
        0x20,
        0,
    );
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call1(read_u32(vtable + 0x2CC) as usize, this as u32);
    platform::call1(read_u32(vtable + 0x2D0) as usize, this as u32);
    platform::call1(0x8016_A9B0, (this + 0x524) as u32);
}

// ---------------------------------------------------------------------------
// 0x80098830
// ---------------------------------------------------------------------------

/// One frame of the course-actor state machine, gated on the base update.
///
/// # Original
/// - Ghidra: `FUN_80098830` at `0x80098830` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80098830_FUN_80098830.c`
/// - observed: `iVar1 = FUN_80095240();`, the `iVar1 == 0` early return,
///   the `0 < *(int *)(param_1 + 0x540)` countdown that calls vtable `+0x2e0`
///   when it reaches zero and `+0x2dc` otherwise, the
///   `+0x5f4 != 0` / `(*(r13-0x5678)+0x30 & 2) == 0` clear, and `return 1`.
///
/// # Arguments
/// - `this`: actor; `+0x540` is a countdown and `+0x5F4` a latch.
///
/// # Returns
/// `0` when the base update [`fn_80095240`] reported "not alive", else `1`.
///
/// # Side effects
/// Decrements `+0x540`, dispatches one of two vtable callbacks, and may clear
/// `+0x5F4`.
///
/// # Safety
/// `this` must be a live `Wm` actor and `r13-0x5678` must hold the input-state
/// object.
///
/// # Confidence
/// high - the guard, the countdown and both dispatch slots are literal; the
/// base-update receiver is printed without arguments but is restored from the
/// callee's own signature.
pub unsafe fn fn_80098830(this: usize) -> u32 {
    if platform::in_frame(0x8009_5240u32, || fn_80095240(this)) == 0 {
        return 0;
    }
    if (crate::game::layouts::DEnBoss::at(this as usize).unk_540() as i32) > 0 {
        let next = (crate::game::layouts::DEnBoss::at(this as usize).unk_540() as i32) - 1;
        crate::game::layouts::DEnBoss::at(this as usize).set_unk_540(next as u32);
        let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if next < 1 {
            platform::call1(read_u32(vtable + 0x2E0) as usize, this as u32);
        } else {
            platform::call1(read_u32(vtable + 0x2DC) as usize, this as u32);
        }
    }
    if crate::game::layouts::DEnBoss::at(this as usize).unk_5f4() != 0 {
        let input = read_u32(W69_G_INPUT_STATE) as usize;
        if read_u32(input + 0x30) & 2 == 0 {
            crate::game::layouts::DEnBoss::at(this as usize).set_unk_5f4(0);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80098AD0
// ---------------------------------------------------------------------------

/// Tests whether the actor's interface reports the "allowed" tag.
///
/// # Original
/// - Ghidra: `FUN_80098ad0` at `0x80098AD0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80098ad0_FUN_80098ad0.c`
/// - observed: the `+0x5f4 == 0` guard, `lwzu r12,r3,0x394` (loads the vtable
///   word and advances `r3` to `this + 0x394`), the virtual `+0x28` call
///   dispatched with `r3 = this + 0x394` itself, the virtual `+0x14` call on
///   its result with `&DAT_803576b4`, the `(int)(-uVar3 | uVar3) < 0` sign test
///   (i.e. `uVar3 > 0`) and the tail call `FUN_80070cb0(param_1 + 0x1ec)`.
///
/// # Arguments
/// - `this`: actor; `+0x394` is the interface sub-object whose first word is
///   its vtable (the sub-object address itself is the callee argument), and
///   `+0x1EC` the probe record.
///
/// # Returns
/// `0` when the latch is set or the tag is not positive, else the word
/// returned by `0x80070CB0`.
///
/// # Side effects
/// Two virtual calls and one `0x80070CB0` probe.
///
/// # Safety
/// `this + 0x394` must hold a sub-object whose vtable has a `+0x28` slot, and
/// that result must be a live object with a `+0x14` slot.
///
/// # Confidence
/// high - the guard, both slots, the descriptor and the sign test are literal.
pub unsafe fn fn_80098ad0(this: usize) -> u32 {
    if crate::game::layouts::DEnBoss::at(this as usize).unk_5f4() != 0 {
        return 0;
    }
    let interface = this + 0x394;
    let vtable = read_u32(interface) as usize;
    let object = platform::call1(read_u32(vtable + 0x28) as usize, interface as u32) as usize;
    let object_vtable = read_u32(object) as usize;
    let tag = platform::call2(
        read_u32(object_vtable + 0x14) as usize,
        object as u32,
        W84_DESC_803576B4 as u32,
    ) as i32;
    // `neg`/`or`/`rlwinm. 1,31,31` is `tag != 0`; only a zero goes on to the ground probe.
    if tag != 0 {
        return 0;
    }
    platform::call1(0x8007_0CB0, (this + 0x1EC) as u32)
}

// ---------------------------------------------------------------------------
// 0x80098D90
// ---------------------------------------------------------------------------

/// Advanced one frame of the subclass: drains the `+0x5F8` source and drives the
/// `+0x60` vtable state callbacks.
///
/// # Original
/// - Ghidra: `FUN_80098d90` at `0x80098D90` (476 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80098d90_FUN_80098d90.c`
/// - observed: the `r2-0x3498` byte switch, the
///   `(**(code **)(*piVar5 + 0x20))` amount query and
///   `piVar5[1] -= amount` / `+0x3c` release pair, the `+0x2ec` count store into
///   `+0x540`, the `+0x2d8` callback, the `+0x5F8[+4] < 1` two-arm tail: the
///   `+0x34c`/`+0x360`/`+0x384` callbacks plus the `0x8005CB60(handle,
///   *name)` sound submit and the `+0x2f8(this,param_2)`/`+0x330` pair, or the
///   `+0x350`/`+0x35c`/`+0x2f4`/`+0x32c` callbacks.
///
/// # Arguments
/// - `this`: actor of at least `0x5FC` bytes.
/// - `other`: the second object handed to the `+0x2F4`/`+0x2F8` callbacks.
///
/// # Side effects
/// Writes the source count, the `+0x540` countdown, and dispatches up to eight
/// virtual callbacks plus one sound submission.
///
/// # Safety
/// `+0x60` and `+0x5F8` must hold live vtable-bearing objects; `other + 0x60`
/// must too for the name query.
///
/// # Confidence
/// medium - all offsets, slots and the `900` (`0x384`) slot are literal; the
/// role of the `r2-0x3498` byte and of the `+0x540` count is `// inferred:`
/// from the two branches they select.
pub unsafe fn fn_80098d90(this: usize, other: usize) {
    let source = crate::game::layouts::DEnBoss::at(this as usize).unk_5f8() as usize;
    if read_u8(W84_B_DRAIN_MODE) == 0 {
        let source_vtable = read_u32(source) as usize;
        let amount = platform::call1(read_u32(source_vtable + 0x20) as usize, source as u32) as i32;
        let before = read_i32(source + 4);
        write_u32(source + 4, before.wrapping_sub(amount) as u32);
        if before.wrapping_sub(amount) > 0 {
            platform::call2(
                read_u32(source_vtable + 0x3C) as usize,
                source as u32,
                amount as u32,
            );
        }
    } else {
        write_u32(source + 4, 0);
    }
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let count = platform::call1(read_u32(vtable + 0x2EC) as usize, this as u32);
    crate::game::layouts::DEnBoss::at(this as usize).set_unk_540(count);
    platform::call1(read_u32(vtable + 0x2D8) as usize, this as u32);
    let source = crate::game::layouts::DEnBoss::at(this as usize).unk_5f8() as usize;
    if read_i32(source + 4) < 1 {
        platform::call1(read_u32(vtable + 0x34C) as usize, this as u32);
        platform::call1(read_u32(vtable + 0x360) as usize, this as u32);
        platform::call1(read_u32(vtable + 0x384) as usize, this as u32);
        write_u32(source + 4, 0);
        platform::call1(read_u32(vtable + 0x2F0) as usize, this as u32);
        let handle = read_u32(W84_G_SOUND_MANAGER);
        let other_vtable = read_u32(other + 0x60) as usize;
        let name = platform::call1(read_u32(other_vtable + 0x6C) as usize, other as u32) as usize;
        // `lbz` then `extsb r4`: the byte goes signed.
        platform::call2(0x8005_CB60, handle, read_u8(name) as i8 as i32 as u32);
        platform::call2(read_u32(vtable + 0x2F8) as usize, this as u32, other as u32);
        platform::call1(read_u32(vtable + 0x330) as usize, this as u32);
    } else {
        platform::call1(read_u32(vtable + 0x350) as usize, this as u32);
        platform::call1(read_u32(vtable + 0x35C) as usize, this as u32);
        platform::call2(read_u32(vtable + 0x2F4) as usize, this as u32, other as u32);
        platform::call1(read_u32(vtable + 0x32C) as usize, this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8009AC40 / 0x8009AC70
// ---------------------------------------------------------------------------

/// Forwards two arguments to `0x802DCBFC`, duplicating the second in the
/// third position.
///
/// # Original
/// - Ghidra: `FUN_8009ac40` at `0x8009AC40` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ac40_FUN_8009ac40.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; this body has no other statements.
///
/// # Safety
/// The callee must accept the three integer arguments.
///
/// # Confidence
/// high - the single call and its exact argument order are literal.
pub unsafe fn fn_8009ac40(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Identical sibling of [`fn_8009ac40`].
///
/// # Original
/// - Ghidra: `FUN_8009ac70` at `0x8009AC70` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009ac70_FUN_8009ac70.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// Same contract as [`fn_8009ac40`].
///
/// # Confidence
/// high - the export is byte-for-byte the same call.
pub unsafe fn fn_8009ac70(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x80099F80
// ---------------------------------------------------------------------------

/// Tail-dispatches to the `+0x16C` slot of the actor's own vtable.
///
/// Ghidra cannot recover the indirect jump and prints the whole body as
/// `(**(code **)(*(int *)(param_1 + 0x60) + 0x16c))();`. The slot is taken from
/// the vtable at `+0x60` and `this` is still in `r3` when control transfers, so
/// the dispatch is reproduced as a one-argument call.
///
/// # Original
/// - Ghidra: `FUN_80099f80` at `0x80099F80` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80099f80_FUN_80099f80.c`
/// - observed: `/* WARNING: Could not recover jumptable at 0x80099f8c. Too many
///   branches */` and the `(**(code **)(*(int *)(param_1 + 0x60) + 0x16c))();`
///   expression.
/// - inferred: the jump is a virtual-method tail call that forwards `r3`.
///
/// # Arguments
/// - `this`: object whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing (the callee's result, if any, is discarded).
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// `this + 0x60` must hold a live vtable and slot `+0x16C` must be a code
/// address taking one word.
///
/// # Confidence
/// low - the slot expression is literal but Ghidra calls the transfer an
/// unrecovered jump table, so the call/return shape is inferred.
pub unsafe fn fn_80099f80(this: usize) {
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call1(read_u32(vtable + 0x16C) as usize, this as u32);
}

// ---------------------------------------------------------------------------
// 0x80099FA0
// ---------------------------------------------------------------------------

/// Tail-dispatches to the `+0x170` slot of the actor's own vtable.
///
/// Same shape as [`fn_80099f80`] with the neighbouring slot.
///
/// # Original
/// - Ghidra: `FUN_80099fa0` at `0x80099FA0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80099fa0_FUN_80099fa0.c`
/// - observed: the unrecovered-jumptable warning at `0x80099fac` and
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x170))();`.
///
/// # Arguments
/// - `this`: object whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// Same contract as [`fn_80099f80`] for slot `+0x170`.
///
/// # Confidence
/// low - identical inference to [`fn_80099f80`].
pub unsafe fn fn_80099fa0(this: usize) {
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call1(read_u32(vtable + 0x170) as usize, this as u32);
}

// ---------------------------------------------------------------------------
// 0x80099FE0
// ---------------------------------------------------------------------------

/// Tail-dispatches to the `+0x16C` slot of a second class's vtable.
///
/// Byte-identical to [`fn_80099f80`]; it sits 0x60 bytes later, so it is the
/// same method of a sibling class.
///
/// # Original
/// - Ghidra: `FUN_80099fe0` at `0x80099FE0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80099fe0_FUN_80099fe0.c`
/// - observed: the unrecovered-jumptable warning at `0x80099fec` and
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x16c))();`.
///
/// # Arguments
/// - `this`: object whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// Same contract as [`fn_80099f80`].
///
/// # Confidence
/// low - identical inference to [`fn_80099f80`].
pub unsafe fn fn_80099fe0(this: usize) {
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call1(read_u32(vtable + 0x16C) as usize, this as u32);
}

// ---------------------------------------------------------------------------
// 0x8009A000
// ---------------------------------------------------------------------------

/// Tail-dispatches to the `+0x170` slot of a second class's vtable.
///
/// Byte-identical to [`fn_80099fa0`].
///
/// # Original
/// - Ghidra: `FUN_8009a000` at `0x8009A000` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009a000_FUN_8009a000.c`
/// - observed: the unrecovered-jumptable warning at `0x8009a00c` and
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x170))();`.
///
/// # Arguments
/// - `this`: object whose `+0x60` word is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the target slot does.
///
/// # Safety
/// Same contract as [`fn_80099f80`] for slot `+0x170`.
///
/// # Confidence
/// low - identical inference to [`fn_80099f80`].
pub unsafe fn fn_8009a000(this: usize) {
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call1(read_u32(vtable + 0x170) as usize, this as u32);
}

// ---------------------------------------------------------------------------
// 0x80098900
// ---------------------------------------------------------------------------

/// Re-targets the `Wm` actor's ground effect after a mode-`2` event.
///
/// In mode `2` the actor's world position is normalised into two screen words
/// (`0x8006A4B0`) and stored at `+0x5E8`/`+0x5EC`. The four `+0x544` slots are
/// then scanned through `0x80275560`; the first slot with a positive value
/// selects the render block behind `+0x5B8` records, whose count is `+0x598`.
/// For every live record the state mask of its id (`+0x9C`) is fetched from
/// the `r13-0x51F8` manager with `0x80196660`, and the mask bits drive four
/// actions: the ground lerp `0x80267420` (bit `0`), the byte store
/// `0x80267390` with the `0x80275780` layer word (bit `3`), and the single
/// word store `0x802674C0` (bit `2`). Finally the generic mode handler
/// [`fn_80095480`] runs with the same arguments.
///
/// # Original
/// - Ghidra: `FUN_80098900` at `0x80098900` (464 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80098900_FUN_80098900.c`
/// - observed: `uVar8 = FUN_802dcd74(); iVar1 = (int)((ulonglong)uVar8 >> 0x20);`
///   (the save helper's `r3`/`r4` pair is `this`/`mode`), the `== 2` guard,
///   `FUN_8006a4b0(&local_48,iVar1 + 0xac)`, the two `+0x5E8`/`+0x5EC` stores,
///   the `FUN_80275560(iVar1 + 0x544,iVar5)` scan, `FUN_8019ece0(...)`, the
///   `*(uint *)(iVar1 + 0x598)` record walk with `*(int *)(iVar5 + 0x5b8)`,
///   `uVar3 = ~FUN_80196660(...)`, the `&1`/`&8`/`&2` tests with the
///   `*(r13-0x51d8)+0x14` (`== 3`, `== 2 && +0x10 == 3`) gate, and
///   `FUN_80095480(iVar1,(int)uVar8)`.
/// - observed: `FUN_8019ece0` and `FUN_80196660` are printed with an `f1`
///   argument that neither callee reads (the first one's result is discarded,
///   the second one's prototype starts at `r3`), so the `f1` value is not
///   modelled; the arguments the export does print are kept.
/// - observed: `FUN_80267420(dVar7,obj,0)` and `FUN_802674C0(dVar7,obj)` print
///   their `f1` value separately from the two integer arguments, which is why
///   they are called with `call1_f64_ptr2`/`call1_f64_ptr`.
///
/// # Arguments
/// - `this`: `r3`, the `Wm` actor.
/// - `mode`: `r4`, the event id; only `2` runs the retarget pass.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5E8`/`+0x5EC` and the per-record words `+0x98`, `+0xA0..+0xAC`,
/// `+0xB4`; calls [`fn_80095480`] with the same arguments.
///
/// # Safety
/// `this` must be a live `Wm` actor whose `+0x5B8` record pointers are null or
/// live, and the `r13-0x51F8` manager must be initialised.
///
/// # Confidence
/// medium - the mask tests, the loop bounds, all offsets and the call order are
/// literal; the `f1` inputs of the two lerp callees are restored from the
/// preceding loads, and the two helper calls keep only the arguments their own
/// exports declare.
pub unsafe fn fn_80098900(this: usize, mode: u32) {
    if mode == 2 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::call2(
            W113_CALL_8006A4B0,
            point.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        crate::game::layouts::DEnBoss::at(this as usize).set_unk_5e8(point[0]);
        crate::game::layouts::DEnBoss::at(this as usize).set_unk_5ec(point[1]);

        let mut slot = 0u32;
        while slot < 4 {
            let found =
                platform::call2(W113_CALL_80275560, (this + 0x544) as u32, slot) as i32;
            if found > 0 {
                platform::call4(
                    W113_CALL_8019ECE0,
                    crate::game::layouts::DEnBoss::at(this as usize).unk_5a0(),
                    (this + 0x5A8) as u32,
                    (this + 0x5E8) as u32,
                    0,
                );
                let manager = read_u32(W113_G_51F8);
                let count = crate::game::layouts::DEnBoss::at(this as usize).unk_598() as usize;
                let mut index = 0usize;
                while index < count {
                    let object = read_u32(this + 0x5B8 + index * 8) as usize;
                    if object != 0 {
                        let mask = !platform::call2(
                            W113_CALL_80196660,
                            manager,
                            read_u32(object + 0x9C),
                        );
                        if mask & 1 == 0 {
                            let state = read_u32(W113_G_51D8) as usize;
                            let kind = read_u32(state + 0x14);
                            if kind == 3 || (kind == 2 && read_u32(state + 0x10) == 3) {
                                let value = crate::game::layouts::DEnBoss::at(this as usize).unk_5a8() as f64;
                                call1_f64_ptr2(W113_CALL_80267420, value, object as u32, 0);
                            }
                        } else {
                            let value = crate::game::layouts::DEnBoss::at(this as usize).unk_5a8() as f64;
                            call1_f64_ptr2(W113_CALL_80267420, value, object as u32, 0);
                        }
                        if mask & 8 != 0 {
                            // observed: the export's `0xFFFFFFFF` fallback is
                            // unreachable here because the record is non-null.
                            let id = read_u32(object + 0x9C);
                            let mut out = crate::platform::GuestLocal::new( [0u32; 8]);
                            platform::call3(
                                W113_CALL_80275780,
                                read_u32(manager as usize + 0x100),
                                id,
                                out.as_mut_ptr() as u32,
                            );
                            let offset = crate::game::layouts::DEnBoss::at(this as usize).unk_5ac() as i32;
                            // `lwz r0,0x1C(r1)` with the record at `r1+0x10`: its
                            // fourth word, added as a full word (`add r4,r0,r4`).
                            let layer = if offset < 0 {
                                out[3].wrapping_add(offset as u32)
                            } else {
                                out[3]
                            };
                            platform::call2(
                                W113_CALL_80267390,
                                object as u32,
                                layer,
                            );
                        }
                        if mask & 2 != 0 {
                            call1_f64_ptr(
                                W113_CALL_802674C0,
                                crate::game::layouts::DEnBoss::at(this as usize).unk_5b4() as f64,
                                object as u32,
                            );
                        }
                    }
                    index += 1;
                }
                break;
            }
            slot += 1;
        }
    }
    fn_80095480(this, mode);
}
