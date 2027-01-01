//! `daKameckMagic_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806aefb0Object};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DaKameckMagic};
use crate::game::bases::*;


/// Per-frame step of the `0x6E0` effect actor.
///
/// `0x8006CD40` advances the actor. When the `+0x480` counter is positive it is
/// decremented and class slot `+0x140` runs; slot `+0x13C` always runs. The
/// 20-byte state block filled by `0x8006CED0` is then packed into the 8-byte
/// sound record and sound `0x58D` plays with the `+0x00` id. Finally class slot
/// `+0x154` is queried and, when non-zero, slot `+0x164` runs and `0x80162510`
/// kills the actor.
///
/// # Original
/// - Ghidra: `FUN_806ae9d0` at `0x806AE9D0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae9d0_FUN_806ae9d0.c`
///
/// # Arguments
/// * `actor` - live effect actor; class vtable `+0x60`, counter `+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four class virtual calls, one sound and possibly the actor's removal.
///
/// # Safety
/// The class vtable and the `0x8006CED0` state block source must be live.
///
/// # Confidence
/// medium - every offset, slot and constant is literal; the two bracketed
/// universe calls are unprototyped, so the meaning of the 20-byte block stays
/// `// unknown:`.
pub unsafe fn da_kameck_magic_execute_state_move(actor: usize) {
    abi_call1!(0x8006_CD40, actor);

    let vtable = platform::read_u32(actor + DaKameckMagic::OFFSET_VPTR) as usize;
    if DaKameckMagic::at(actor).unk_480() > 0 {
        DaKameckMagic::at(actor).set_unk_480(DaKameckMagic::at(actor).unk_480() - 1);
        abi_call1!(platform::read_u32(vtable + 0x140) as usize, actor);
    }
    abi_call1!(platform::read_u32(vtable + 0x13C) as usize, actor);

    let mut state = crate::platform::GuestLocal::new( [0u8; 20]);
    abi_call2!(0x8006_CED0, state.as_mut_ptr() as u32, actor);
    let mut record = crate::platform::GuestLocal::new( [0u8; 8]);
    abi_call2!(
        0x8006_A4B0,
        record.as_mut_ptr() as u32,
        state.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x58D,
        platform::read_u32(actor),
        record.as_mut_ptr() as u32,
        0
    );

    if abi_call1!(platform::read_u32(vtable + 0x154) as usize, actor) != 0 {
        abi_call1!(platform::read_u32(vtable + 0x164) as usize, actor);
        abi_call1!(0x8016_2510, actor);
    }
}


/// Allocates `0x6E0` bytes and constructs an unnamed actor with two
/// transform blocks and a model pair.
///
/// # Original
/// `FUN_806AE130`, `0x806ae130`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ae130_FUN_806ae130.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned for the factory chain.
///
/// # Side effects
/// Writes the intermediate vtable `0x807F7D88` and the final vtable
/// `0x807F4668` at `+0x60`; initialises the accessor `+0x3D0` and model
/// holder `+0x3F0`; builds the helper pair `+0x434`/`+0x440`; and creates the
/// transform blocks `+0x488` and `+0x5B0` (vtable `0x80329958`).
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - every field offset and vtable is explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_kameck_magic_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x6E0) as usize;
    if actor != 0 {
        // observed: 0x802DCD74 is a compiler save/restore thunk; omitted.
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaKameckMagic::OFFSET_VPTR, crate::platform::rel(0x807F_7D88));
        abi_call1!(0x8006_9020, actor + DaKameckMagic::OFFSET_ALLOCATOR_3D0);
        DaKameckMagic::at(actor).set_res_file(0);
        abi_call1!(0x8016_9CD0, actor + DaKameckMagic::OFFSET_MODEL);
        DaKameckMagic::at(actor).set_unk_430(0);
        DaKameckMagic::at(actor).set_unk_434(0x8032_95D8);
        DaKameckMagic::at(actor).set_unk_438(0);
        DaKameckMagic::at(actor).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + DaKameckMagic::OFFSET_ALLOCATOR_440);
        DaKameckMagic::at(actor).set_unk_434(0x8032_9578);
        DaKameckMagic::at(actor).set_unk_45c(0);
        DaKameckMagic::at(actor).set_unk_460(0);
        abi_call1!(0x802D_7AA0, actor + DaKameckMagic::OFFSET_EFFECT_488);
        DaKameckMagic::at(actor).set_effect_488(0x8032_9958);
        DaKameckMagic::at(actor).set_unk_59c(0);
        DaKameckMagic::at(actor).set_unk_5a0(0);
        DaKameckMagic::at(actor).set_unk_5a4(0);
        DaKameckMagic::at(actor).set_unk_5a5(0);
        DaKameckMagic::at(actor).set_unk_5a8(0);
        DaKameckMagic::at(actor).set_unk_5ac(0);
        abi_call1!(0x802D_7AA0, actor + DaKameckMagic::OFFSET_EFFECT_5B0);
        DaKameckMagic::at(actor).set_effect_5b0(0x8032_9958);
        DaKameckMagic::at(actor).set_unk_6c4(0);
        DaKameckMagic::at(actor).set_unk_6c8(0);
        DaKameckMagic::at(actor).set_unk_6cc(0);
        DaKameckMagic::at(actor).set_unk_6cd(0);
        DaKameckMagic::at(actor).set_unk_6d0(0);
        DaKameckMagic::at(actor).set_unk_6d4(0);
        platform::write_u32(actor + DaKameckMagic::OFFSET_VPTR, crate::platform::rel(0x807F_4668));
    }
    // observed: 0x802DCDC0 is the matching save/restore epilogue; omitted.
    actor
}

/// Loads the `boss_ef_attack` BRRES and binds the `kameck_attack` model.
///
/// # Original
/// `FUN_806AE2F0`, `0x806ae2f0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ae2f0_FUN_806ae2f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0` and the
///   model holder at `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_ef_attack_807f45f0` from
/// `s_g3d_boss_ef_attack_brres_807f45d4`, stores the container at `+0x3EC`,
/// binds the `kameck_attack` model with priority `0x20`, finalises it through
/// `0x80064BE0`, and releases the accessor.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager must be
/// initialised.
///
/// # Confidence
/// high - both resource strings, the pane and the priority are explicit.
pub unsafe fn load_ef_attack_model_806ae2f0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaKameckMagic::OFFSET_ALLOCATOR_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_45F0u32),
        crate::platform::rel(0x807F_45D4u32)
    );
    DaKameckMagic::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaKameckMagic::OFFSET_RES_FILE, crate::platform::rel(0x807F_4600u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaKameckMagic::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaKameckMagic::OFFSET_ALLOCATOR_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, actor + DaKameckMagic::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaKameckMagic::OFFSET_ALLOCATOR_3D0);
}

/// Returns the shared object at `0x8082_CB44`.
///
/// # Original
/// - Ghidra: `FUN_806aeeb0` at `0x806AEEB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aeeb0_FUN_806aeeb0.c`
///
/// # Returns
/// `0x8082_CB44`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn get_static_8082cb44_806aeeb0() -> u32 {
    crate::platform::rel(0x8082_CB44)
}

/// Returns the shared object at `0x8082_CB04`.
///
/// # Original
/// - Ghidra: `FUN_806aeec0` at `0x806AEEC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aeec0_FUN_806aeec0.c`
///
/// # Returns
/// `0x8082_CB04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn get_static_8082cb04_806aeec0() -> u32 {
    crate::platform::rel(0x8082_CB04)
}

/// Destroys one registered `daKameckMagic_c` state object of vtable `0x807F4894`.
///
/// # Original
/// - Ghidra: `FUN_806aedf0` at `0x806AEDF0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806aedf0_FUN_806aedf0.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the guard, teardown and free test are literal. Class attribution is
/// inferred from the `daKameckMagic_c::StateID_Wait`/`StateID_Move` names at
/// `0x807F4818`/`0x807F4838` preceding this vtable.
pub unsafe fn destroy_state_object_806aedf0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered `daKameckMagic_c` state object of vtable `0x807F4860`.
///
/// # Original
/// - Ghidra: `FUN_806aee50` at `0x806AEE50` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806aee50_FUN_806aee50.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the 92-byte variant with the dead inner null re-test at
/// `0x806AEE74`; the teardown and free test are literal. State name pairing
/// within `daKameckMagic_c` is not claimed.
pub unsafe fn destroy_state_object_806aee50(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the actor's trimmed name with a `"Class:Name"` argument.
///
/// Byte-for-byte clone of [`compare_name_suffix_806ae010`]: advance the argument past its first
/// `:`, fetch the actor name through virtual slot `+0x20`, trim that too, then
/// compare the two strings.
///
/// # Original
/// - Ghidra: `FUN_806af090` at 0x806AF090 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af090_FUN_806af090.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - the raw words match `compare_name_suffix_806ae010` instruction for instruction apart
/// from the three call displacements; the helper identities remain inferred
/// from argument shape.
pub unsafe fn compare_name_suffix_806af090(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Sibling of [`find_ancestor_with_child_806990b0`]; identical raw words with this address as the
/// recursive tail.
///
/// # Original
/// - Ghidra: `FUN_806aefb0` at `0x806A_EFB0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aefb0_FUN_806aefb0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, otherwise the recursive result for
/// the remainder of the chain.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`.
///
/// # Confidence
/// high - same five unrolled levels, slot `+0xC` and child receiver as
/// [`find_ancestor_with_child_806990b0`]; only the `bl` target differs.
pub unsafe fn find_ancestor_with_child_806aefb0(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec806aefb0Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec806aefb0Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_EFB0u32), || find_ancestor_with_child_806aefb0(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806af150` at `0x806AF150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af150_FUN_806af150.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806af150` at `0x806AF150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af150_FUN_806af150.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806af150(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806af180` at `0x806AF180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af180_FUN_806af180.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806af180` at `0x806AF180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806af180_FUN_806af180.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806af180(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
