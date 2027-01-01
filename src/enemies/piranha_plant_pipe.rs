//! daEnDpakkun_c: the piranha plant in a pipe, unit src/enemies/piranha_plant_pipe.rs (segment d_enemiesNP; the code is in main.elf).
//! Its destructor runs the dEn_c base teardown, so its base is dEn_c, and its fields follow the daEnDpakkunBase_c layout.
//! It owns an animation record, a model, a collision object and a heap.
//! The file holds the set-up of the attack animation, the destructor, the state record destructor, and the state-table helpers.
//! Start with da_en_dpakkun_set_attack_anm and da_en_dpakkun_destruct; the four state helpers are shared plumbing.

#![allow(unused_imports)]

use crate::game::layouts::{ChainNode};
use crate::game::layouts::{DaEnDpakkun};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{S_STATE_ID_DT, ANM_CHR_SET_ANM, BANM_SET_RATE, MDL_SET_ANM, RES_FILE_GET_RES_ANM_CHR, DL, STRCMP, STRRCHR, D_CC_DT, MDL_DT, FANM_DT, FANM_SET_FRAME, D_HEAP_ALLOCATOR_DT, D_EN_DT, F_BASE_DL};
use crate::ui::hud::*;


/// Looks up the attack animation by name in the archive, binds it to the model with the secondary
/// record, applies the scale to the model, sets the record scale to one and its frame to zero, so
/// that the actor is ready but invisible.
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
    let pipe = DaEnDpakkun::at(this);
    // 0x8023A0B0(this + 0x540, "dokan_attack"), result copied to a stack word.
    let mut animation = GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(pipe.pakkun_res_addr() as usize), p32(S_DOKAN_ATTACK_B)));

    // 0x801651F0(record, model, &animation, 0).
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(pipe.anim_addr() as usize),
        p32(pipe.model_addr() as usize),
        p32(animation.as_mut_ptr() as usize),
        0,
    );

    // 0x80169F80(scale, model, record).
    call_f32_2u(MDL_SET_ANM, scale, p32(pipe.model_addr() as usize), p32(pipe.anim_addr() as usize));

    // 0x801680E0(1.0, record): scale.
    call_f32_1u(
        BANM_SET_RATE,
        platform::read_f32(F32_SDA2_7C98_B),
        p32(pipe.anim_addr() as usize),
    );

    // 0x80168FE0(0.0, record): alpha.
    call_f32_1u(
        FANM_SET_FRAME,
        platform::read_f32(F32_SDA2_7C94_B),
        p32(pipe.anim_addr() as usize),
    );
}

/// Tears down the animation player, the record, the model and the heap in that order, then the
/// shared base, and releases the object when the flag is positive. Returns the object.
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
    let pipe = DaEnDpakkun::at(this);
    if this != 0 {
        platform::call2(D_CC_DT, p32(pipe.cc_addr() as usize), 0xFFFF_FFFF);
        // observed: the original tests the computed member address, so the
        // inner call is skipped only for the degenerate `this == -0x584`.
        if pipe.anim_addr() as usize != 0 {
            platform::call2(FANM_DT, p32(pipe.anim_addr() as usize), 0);
        }
        platform::call2(MDL_DT, p32(pipe.model_addr() as usize), 0xFFFF_FFFF);
        platform::call2(D_HEAP_ALLOCATOR_DT, p32(pipe.heap_addr() as usize), 0xFFFF_FFFF);
        platform::call2(D_EN_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(F_BASE_DL, p32(this));
        }
    }
    this
}

/// Destroys the state record and frees it when the flag is positive. Returns the record.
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
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks the parent chain of the node, probing each link with a virtual call, and returns the first
/// node whose next link answers non-zero. After five links with no answer it continues the same
/// search from further along the chain.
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
        let child = ChainNode::at(current).child() as usize;
        let keep = platform::call1(vtable_method(child, 0, 0x0C), p32(child));
        if keep != 0 {
            return current;
        }
        // 0x8002C9A0: `+0x30` is loaded again after the probe.
        current = ChainNode::at(current).child() as usize;
    }

    // `lwz r3,0x30(r31)` at 0x8002CA24 with r31 = the fourth link: the fifth link.
    platform::in_frame(0x8002_C970u32, || s_f_state_virtual_id_da_en_dpakkun_super_id(current))
}

/// Compares the part of the given name after the first colon with the part of the object's own name
/// after its colon, returning whether they are equal.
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
    let hit = platform::call2(STRRCHR, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, current, 0x3A);
    platform::call2(STRCMP, tail.wrapping_add(1), key as u32) == 0
}

/// Dispatches the execute method of the interface stored in the object, passing the second argument
/// as the receiver.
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

/// Dispatches the finalize method of the interface stored in the object, passing the second
/// argument as the receiver.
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
