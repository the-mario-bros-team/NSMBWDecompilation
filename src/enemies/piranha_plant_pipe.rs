//! `daEnDpakkun_c`: 7 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// Binds `"dokan_attack"` into the `+0x544` model and hides the `+0x584` record.
///
/// Four steps, all literal:
/// 1. `0x8023A0B0(this + 0x540, "dokan_attack")` looks the animation up in the
///    archive and the result word is copied to a stack slot;
/// 2. `0x801651F0(this + 0x584, this + 0x544, &word, 0)` binds it to the model;
/// 3. `0x80169F80(scale, this + 0x544, this + 0x584)` applies the caller's
///    scale to the model with the secondary record;
/// 4. `0x801680E0(1.0, this + 0x584)` sets the record scale and
///    `0x80168FE0(0.0, this + 0x584)` sets its alpha to zero, i.e. the actor
///    becomes ready but invisible.
///
/// # Original
/// - Ghidra: `FUN_8002be60` at `0x8002BE60` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002be60_FUN_8002be60.c`
/// - observed: the wave-205 size list carries 24 bytes for this address, a
///   prologue artefact; `functions.tsv` and the prologue/`blr` extent
///   (`0x8002BE60..0x8002BEEC`) both give the real 140 bytes.
///
/// # Arguments
/// - `this`: the actor (in `r3`); archive at `+0x540`, model at `+0x544`,
///   record at `+0x584`.
/// - `scale`: the `f32` handed to `0x80169F80` in `f1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds one animation, writes the model transform and zeroes the alpha.
///
/// # Safety
/// `this` must be a live actor whose archive/records were built; `scale` is
/// forwarded unchanged.
///
/// # Confidence
/// high - every operand is visible in the disassembly. Ghidra's `unaff_r2` /
/// GQR `ldexpf` noise is the usual float-save artefact: the two constants are
/// plain `lfs` loads from `r2 - 0x7C98` (`1.0`) and `r2 - 0x7C94` (`0.0`).
pub unsafe fn da_en_dpakkun_set_attack_anm(this: usize, scale: f32) {
    // 0x8023A0B0(this + 0x540, "dokan_attack"), result copied to a stack word.
    let mut animation = crate::platform::GuestLocal::new(platform::call2(FN_8023A0B0, p32(this + 0x540), p32(S_DOKAN_ATTACK_B)));

    // 0x801651F0(record, model, &animation, 0).
    platform::call4(
        FN_801651F0,
        p32(this + 0x584),
        p32(this + 0x544),
        p32(animation.as_mut_ptr() as usize),
        0,
    );

    // 0x80169F80(scale, model, record).
    call_f32_2u(FN_80169F80, scale, p32(this + 0x544), p32(this + 0x584));

    // 0x801680E0(1.0, record): scale.
    call_f32_1u(
        FN_801680E0,
        platform::read_f32(F32_SDA2_7C98_B),
        p32(this + 0x584),
    );

    // 0x80168FE0(0.0, record): alpha.
    call_f32_1u(
        FN_80168FE0,
        platform::read_f32(F32_SDA2_7C94_B),
        p32(this + 0x584),
    );
}

/// Actor destructor: tears down all five members and optionally frees `this`.
///
/// `+0x600` (animation player) with flag `-1`, then `+0x584` (model record)
/// with flag `0`, then `+0x544` (animation record) and `+0x524` (layout
/// buffer) with flag `-1`, then the shared base through `0x80095130(this, 0)`.
/// A positive `flag` finally releases the object through `0x80162920`. This is
/// the same sequence as [`da_en_dpakkun_base_destruct`], and the return value is `this`.
///
/// # Original
/// - Ghidra: `FUN_8002c370` at `0x8002C370` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002c370_FUN_8002c370.c`
/// - observed: the disassembly repeats the null test (`41820044` right after
///   `41820058` on the same `cr0` bits), so the duplicate arm is dead; it is
///   not reproduced here.
///
/// # Arguments
/// - `this`: the actor (may be null).
/// - `flag`: delete flag; `> 0` releases the object after teardown.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Five destructor calls and, on a positive flag, one `0x80162920` release.
///
/// # Safety
/// `this` must be null or a live actor; every member must have been built by
/// the matching constructor.
///
/// # Confidence
/// high - the guard, the four flags and the call order are literal.
pub unsafe fn da_en_dpakkun_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8008C260, p32(this + 0x600), 0xFFFF_FFFF);
        // observed: the original tests the computed member address, so the
        // inner call is skipped only for the degenerate `this == -0x584`.
        if this + 0x584 != 0 {
            platform::call2(FN_80168D80, p32(this + 0x584), 0);
        }
        platform::call2(FN_80169D20, p32(this + 0x544), 0xFFFF_FFFF);
        platform::call2(FN_80069060, p32(this + 0x524), 0xFFFF_FFFF);
        platform::call2(FN_80095130, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_80162920, p32(this));
        }
    }
    this
}

/// Deleting-destructor wrapper, twin of [`s_f_state_id_da_en_door_destruct`].
///
/// `0x8015F800(this, 0)` destroys the record, then `0x802B9280(this)` frees it
/// when `free > 0`; `this` is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_8002c7f0` at `0x8002C7F0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002c7f0_FUN_8002c7f0.c`
/// - observed: the second `4182000c` repeats the null test on unchanged `cr0`,
///   so the duplicate arm is dead.
///
/// # Arguments
/// * `this` - record to destroy; may be null.
/// * `free` - release flag; only values above zero free the record.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// As [`s_f_state_id_da_en_door_destruct`].
///
/// # Safety
/// As [`s_f_state_id_da_en_door_destruct`].
///
/// # Confidence
/// high - identical opcode stream to `0x8002BCC0` up to the extra dead branch.
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if free > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Walks up the `+0x30` child chain and returns the node whose child's virtual
/// `+0x0C` slot answers non-zero.
///
/// The original unrolls five probes:
///
/// ```text
/// lwz r3,0x30(r31) ; lwz r12,0(r3) ; lwz r12,0xc(r12) ; bcctr
/// cmpi cr0,3,r3,0   ; beq continue   ; b return_r31
/// ```
///
/// and, when all five answer zero, advances one more link and `bl`-calls
/// itself on it. The reconstruction keeps the same five probes and then makes
/// the same recursive call, so the search depth is unbounded exactly as in the
/// original.
///
/// # Original
/// - Ghidra: `FUN_8002c970` at `0x8002C970` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002c970_FUN_8002c970.c`
/// - observed: the export prints the nested `if` chain and the tail call
///   `param_1 = FUN_8002c970(*(param_1 + 0x30))`; the real extent ends at the
///   `blr` at `0x8002CA4C`, matching the `functions.tsv` 224 bytes.
///
/// # Arguments
/// - `node`: start of the chain.
///
/// # Returns
/// The first node for which `node[+0x30]->vtable[0x0C](node[+0x30])` is
/// non-zero, or, when five links answer zero first, the result of the same
/// search starting one link further along.
///
/// # Side effects
/// One virtual call per link visited; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word, and each of those
/// words must point at an object with a readable vtable.
///
/// # Confidence
/// high - word-for-word identical to [`s_f_state_virtual_id_da_en_dfpakkun_super_id`]; `fc.exe` on the two
/// disassemblies reports no differences.
///
/// # Note
/// The non-zero arm returns the *parent*, i.e. the predicate is evaluated on
/// the child but the parent is kept. The five probe sites are `0x8002C984`,
/// `0x8002C9A4`, `0x8002C9C4`, `0x8002C9E4` and `0x8002CA04`.
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let keep = platform::call1(vtable_method(child, 0, 0x0C), p32(child));
        if keep != 0 {
            return current;
        }
        current = child;
    }

    // Recursion head: the child of the fifth node, matching `lwz r3,0x30(r31)`
    // at `0x8002CA24` followed by `bl 0x8002c970`.
    let child = platform::read_u32(current + 0x30) as usize;
    platform::in_frame(0x8002_C970u32, || s_f_state_virtual_id_da_en_dpakkun_super_id(child))
}

/// Compares the tail of `name` after the first `':'` against this object's
/// current name, taken from virtual slot `+0x20`.
///
/// The argument is advanced past its separator only when a separator exists;
/// the object's name is *always* advanced by one, so a name without a `':'`
/// is compared from its second character onward. The two tails are then
/// compared through `0x802E1AB4` and equality is returned.
///
/// # Original
/// - Ghidra: `FUN_8002ca50` at `0x8002CA50` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ca50_FUN_8002ca50.c`
/// - observed: the export shows `iVar1 = FUN_802e1c40(param_2,0x3a)` with the
///   guard, the `+0x20` virtual call, and the unconditional
///   `FUN_802e1ab4(iVar1 + 1, param_2)`; `li r3,1` / `li r3,0` at
///   `0x8002CAB4`/`0x8002CABC` turn the compare result into the boolean.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns its name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when the two `':'` tails compare equal.
///
/// # Side effects
/// One virtual call through `+0x20`; no writes.
///
/// # Safety
/// `name` and the name returned by the virtual call must be readable
/// NUL-terminated strings.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_dfpakkun_is_same_name`] except for the three `bl`
/// displacements (`fc.exe` reports exactly those three words differing).
pub unsafe fn s_f_state_id_da_en_dpakkun_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(FN_802E1C40, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, current, 0x3A);
    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key as u32) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// The raw words are `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
/// `bl 0x802dcbfc`: the first operand travels in `r5` *and* selects the
/// interface descriptor `a + 0x18` in `r12`, while the second operand is
/// passed twice (`r3` and `r4`).
///
/// # Original
/// - Ghidra: `FUN_8002cb10` at `0x8002CB10` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cb10_FUN_8002cb10.c`
/// - observed: the decompiled body prints `FUN_802dcbfc(param_2, param_2,
///   param_1)` because the export drops the `r12` operand.
///
/// # Arguments
/// - `a`: object whose interface table lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` performs; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_dfpakkun_execute_state`] apart from the `bl` displacement.
///
/// # Note
/// `interface_call` models the `r12` selector directly; the `+0x18` interface
/// offset is the third argument.
pub unsafe fn s_f_state_id_da_en_dpakkun_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to `0x802DCBFC` with the interface at `a + 0x24`.
///
/// Twin of [`s_f_state_id_da_en_dpakkun_execute_state`]; the only difference is `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_8002cb40` at `0x8002CB40` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cb40_FUN_8002cb40.c`
///
/// # Arguments
/// - `a`: object whose interface table lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` performs; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_dfpakkun_finalize_state`] apart from the `bl` displacement.
pub unsafe fn s_f_state_id_da_en_dpakkun_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
