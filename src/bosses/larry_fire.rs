//! `daLarryFire_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806c2e10Node, RecResultOf8023b200LarryFire};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DaLarryFire};
use crate::game::bases::*;


/// Resets the Larry actor's collision block and queues sound `0x51D`.
///
/// # Original
/// `FUN_806C2530`, `0x806C2530`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c2530_FUN_806c2530.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; vtable `+0x60`, collision sphere `+0x148`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x148`, resets `+0x148` through `0x8008C330`, writes `0x10`
/// at `+0x480`, and queues sound `0x51D` at the actor position.
///
/// # Safety
/// `actor` must be live and the vtable valid.
///
/// # Confidence
/// high - every call and the two stores are explicit.
pub unsafe fn da_larry_fire_initialize_state_move(actor: usize) {
    actor_method0(actor, 0x148);
    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    DaLarryFire::at(actor).set_unk_480(0x10);

    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}


/// Walks up to five `+0x30` links and returns the first object that answers.
///
/// Each step probes `*(u32*)(node+0x30)` through virtual `+0xC`; a non-zero
/// answer returns the parent `node`. After five failures the last object is
/// passed to a tail recursion.
///
/// # Original
/// - Ghidra: `FUN_806c2e10` at `0x806C2E10` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2e10_FUN_806c2e10.c`
///
/// # Arguments
/// * `this` - first node of the `+0x30` chain.
///
/// # Returns
/// The node whose `+0x30` object answered non-zero, else the recursion result.
///
/// # Side effects
/// Up to five virtual `+0xC` calls per level.
///
/// # Safety
/// Every `+0x30` pointer must be null or a live object with a vtable.
///
/// # Confidence
/// high - the five unrolled probes and the tail recursion are literal; only
/// the slot's meaning is unknown.
pub unsafe fn find_chain_node_806c2e10(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0usize;
    while probe < 5 {
        let object = Rec806c2e10Node::at(node).unk_30() as usize;
        let method = object_method(object, 0xC);
        if abi_call1!(method, object) != 0 {
            return node;
        }
        node = Rec806c2e10Node::at(node).unk_30() as usize;
        probe += 1;
    }
    platform::in_frame(crate::platform::rel(0x806C_2E10u32), || find_chain_node_806c2e10(node))
}

/// Compares the actor's name with `name` after the last `:` in both.
///
/// Strips the prefix before the first `:` from `name` (when present), asks
/// virtual `+0x20` for the actor's own name, strips its prefix the same way
/// (without the null guard, exactly as shipped) and returns `1` when the two
/// tails compare equal.
///
/// # Original
/// - Ghidra: `FUN_806c2ef0` at `0x806C2EF0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2ef0_FUN_806c2ef0.c`
///
/// # Arguments
/// * `this` - object with a name getter at virtual `+0x20`.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when the tails match, else `0`.
///
/// # Side effects
/// One virtual call plus the string scans.
///
/// # Safety
/// `this` must hold a valid vtable and both strings must be NUL-terminated.
///
/// # Confidence
/// medium - every call target and offset is literal; the identities
/// `0x802E1C40`/`0x802E1AB4` (string scan / compare) are inferred from the
/// `0x3A` separator argument.
pub unsafe fn compare_object_name_806c2ef0(this: usize, name: usize) -> u32 {
    let mut wanted = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3Au32);
    if colon != 0 {
        wanted = colon as usize + 1;
    }

    let method = object_method(this, 0x20);
    let own = abi_call1!(method, this) as usize;
    // observed: the second scan has no null guard; a null result becomes `1`.
    let colon = abi_call2!(0x802E_1C40, own, 0x3Au32) as usize;
    let equal = abi_call2!(0x802E_1AB4, colon + 1, wanted);
    if equal == 0 {
        1
    } else {
        0
    }
}

/// Releases the object itself through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806c2cd0` at `0x806C2CD0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2cd0_FUN_806c2cd0.c`
///
/// # Arguments
/// * `state` - object to release, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, the heap free
/// `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - both guarded calls are literal; `0x8015F800` is named by address.
pub unsafe fn destroy_state_object_806c2cd0(state: usize, free: i32) -> usize {
    if state != 0 {
        // observed: a second `beq` on the same `cr0` at `0x806C2CF4`.
        if state != 0 {
            abi_call2!(0x8015_F800, state, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c2fb0` at `0x806C2FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fb0_FUN_806c2fb0.c`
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
/// - Ghidra: `FUN_806c2fb0` at `0x806C2FB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fb0_FUN_806c2fb0.c`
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
pub unsafe fn call_interface_slot_18_806c2fb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c2fe0` at `0x806C2FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fe0_FUN_806c2fe0.c`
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
/// - Ghidra: `FUN_806c2fe0` at `0x806C2FE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c2fe0_FUN_806c2fe0.c`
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
pub unsafe fn call_interface_slot_24_806c2fe0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Starts the Larry boss actor and binds its collision and interface blocks.
///
/// # Original
/// `FUN_806C1820`, `0x806C1820`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c1820_FUN_806c1820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; vtable `+0x60`, interface `+0x394`, animation
///   holder `+0x3F0`, attack-variant index at `+0x484`.
///
/// # Returns
/// `1` (the state-handler convention).
///
/// # Side effects
/// Caches virtual `+0x118` at `+0x484`, runs virtuals `+0x130`/`+0x110`,
/// writes the three-word constant at `0x807CAFE4` to `+0xDC`, builds the
/// collision triangle `+0x1EC` and the collision sphere `+0x148`, seeds the
/// seven words at `+0x318..+0x32C`, copies the current player position into
/// `+0x468`, sets bit `0x80` at `+0x120`, and switches the interface to
/// `DAT_8082CB04`.
///
/// # Safety
/// `actor` must be live, both vtables valid, and the main.dol collision
/// constructors available.
///
/// # Confidence
/// high - every virtual slot, constant and store is explicit. The class name is
/// `// inferred:` from the adjacent Larry effect strings.
pub unsafe fn init_larry_fire_806c1820(actor: usize) -> u32 {
    let index = actor_method0(actor, 0x118);
    DaLarryFire::at(actor).set_unk_484(index);
    actor_method0(actor, 0x130);

    let zero = platform::read_u32(crate::platform::rel(0x807C_AFE4));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(zero));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(zero));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(zero));

    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        crate::platform::rel(0x807C_AFC8u32),
        crate::platform::rel(0x807C_AFBCu32),
        crate::platform::rel(0x807C_AFD4u32)
    );
    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor, crate::platform::rel(0x807C_AF98u32));

    let c_e8 = platform::read_u32(crate::platform::rel(0x807C_AFE8));
    let c_ec = platform::read_u32(crate::platform::rel(0x807C_AFEC));
    let c_f0 = platform::read_u32(crate::platform::rel(0x807C_AFF0));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(c_e8));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(c_e8));
    DActor::at(actor).visible_size().set_x(f32::from_bits(c_ec));
    DActor::at(actor).visible_size().set_y(f32::from_bits(c_ec));
    DActor::at(actor).unk_328().set_x(f32::from_bits(c_f0));
    DActor::at(actor).unk_328().set_y(f32::from_bits(c_f0));

    // The virtual call's result is r3 for 0x8005F900 (0x806C18D8).
    let player_index = actor_method0(actor, 0x110);

    let player = platform::call1(0x8005_F900, player_index);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, player);
    DaLarryFire::at(actor).set_unk_468(position[0]);
    DaLarryFire::at(actor).set_unk_46c(position[1]);
    DaLarryFire::at(actor).set_unk_470(position[2]);

    DBaseActor::at(actor).set_flags_120(DBaseActor::at(actor).flags_120() | 0x80);
    vmethod1(actor + DaLarryFire::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_CB04));
    1
}

/// Looks the Larry attack bone up by variant and copies its transform.
///
/// # Original
/// `FUN_806C1CC0`, `0x806C1CC0`, 124 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c1cc0_FUN_806c1cc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; model at `+0x3F0`, variant index at `+0x484`,
///   destination matrix at `+0x474`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves one of the `s_larry_attack_807F7B38` name pointers, looks the bone
/// up in the actor's model, then copies the bone transform into `+0x474`.
///
/// # Safety
/// `actor` must be live and the model at `+0x3F0` constructed.
///
/// # Confidence
/// high - the table, the variant index and the copy are explicit; the table
/// entry strings are `// inferred:` from the symbol name.
pub unsafe fn copy_attack_bone_transform_806c1cc0(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 2]);
    handle[0] = abi_call1!(0x8016_8400, actor + DaLarryFire::OFFSET_MODEL);

    let index = DaLarryFire::at(actor).unk_484() as usize;
    let name = platform::read_u32(crate::platform::rel(0x807F_7B38) + index * 4);
    let bone = abi_call2!(0x8023_B200, handle.as_mut_ptr() as u32, name);
    let value = if bone == 0 {
        0
    } else {
        RecResultOf8023b200LarryFire::at(bone as usize).unk_c()
    };

    let mut transform = crate::platform::GuestLocal::new( [0u8; 60]);
    abi_call3!(
        0x8016_8180,
        actor + DaLarryFire::OFFSET_MODEL,
        value,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        transform.as_mut_ptr() as u32,
        actor + DaLarryFire::OFFSET_UNK_474
    );
}

/// Spawns the Larry burst and fire-snake effects and queues sound `0x51F`.
///
/// # Original
/// `FUN_806C2140`, `0x806C2140`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c2140_FUN_806c2140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live boss actor; position `+0xAC`, rotation `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits `Wm_en_burst_m` and `Wm_en_firesnk_icehitsmk_h` at the actor
/// position, queues sound `0x51F` through `0x80198C30`, and releases the actor
/// through `0x80162510`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - both effect names, the sound id and the release call are explicit.
pub unsafe fn spawn_burst_effects_806c2140(actor: usize) {
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_7B60u32),
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        actor + DBaseActor::OFFSET_SCALE
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_7B70u32),
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        actor + DBaseActor::OFFSET_SCALE
    );

    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51F,
        position.as_mut_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, actor);
}

/// Runs the interface finaliser at `+0x3F0`.
///
/// # Original
/// - Ghidra: `FUN_806c1b80` at `0x806c1b80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c1b80_FUN_806c1b80.c`
///
/// # Arguments
/// * `actor` - owner object; the interface pointer sits at `+0x3F0`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls virtual slot `+0x14` of the interface object.
///
/// # Safety
/// `+0x3F0` must point to a live interface object.
///
/// # Confidence
/// high - the field, the slot and the constant result are literal.
pub unsafe fn call_member_model_slot_14_806c1b80(actor: usize) -> u32 {
    vmethod0(actor + DaLarryFire::OFFSET_MODEL, 0x14);
    1
}

/// Returns the shared state descriptor at `0x80377A04`.
///
/// The three words are `lis r3,0x8037`, `addi r3,r3,0x7A04`, `blr`; there is no
/// load and no call.
///
/// # Original
/// - Ghidra: `FUN_806c17e0` at `0x806C17E0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c17e0_FUN_806c17e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04` (a `main.dol` descriptor).
///
/// # Safety
/// No memory is touched; the address must be read by the caller as a
/// descriptor, not dereferenced as a function.
///
/// # Confidence
/// high - all three words are literal.
pub unsafe fn return_data_80377a04_806c17e0() -> usize {
    0x8037_7A04
}

/// Returns the constant address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806c17f0` at `0x806C17F0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c17f0_FUN_806c17f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` address `0x80377A04` (`lis`/`addi` pair, no dereference).
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body touches no memory.
///
/// # Confidence
/// high - `addis r3,r0,0x8037` / `addi r3,r3,0x7A04` / `blr`.
pub unsafe fn return_data_80377a04_806c17f0() -> u32 {
    0x8037_7A04
}

/// Returns the constant address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806c1800` at `0x806C1800` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c1800_FUN_806c1800.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_806c17f0`]; the REL keeps both entries.
pub unsafe fn return_data_80377a04_806c1800() -> u32 {
    0x8037_7A04
}

/// Returns the constant address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806c1810` at `0x806C1810` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c1810_FUN_806c1810.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_806c17f0`]; the REL keeps a third copy.
pub unsafe fn return_data_80377a04_806c1810() -> u32 {
    0x8037_7A04
}

/// Reports whether the actor is *not* in the `0x8082CB04` event state.
///
/// The gate `0x80064540` runs first; when it refuses, the result is `0`.
/// Otherwise the `+0x394` interface virtual `+0x28` yields a view whose
/// virtual `+0x14` is asked for the descriptor `0x8082CB04`, and the answer is
/// folded to a boolean through the file-wide `countLeadingZeros >> 5` idiom
/// (see [`da_wm_sub_player_is_player_type`]).
///
/// # Original
/// - Ghidra: `FUN_806C1B00` at `0x806C1B00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c1b00_FUN_806c1b00.c`
///
/// # Arguments
/// * `this` - live actor; interface pointer at `+0x394`.
///
/// # Returns
/// `0` when `0x80064540(this)` returns `0`, else `1` exactly when the
/// `0x8082CB04` query returns `0`.
///
/// # Side effects
/// Two virtual dispatches (`+0x28` on `+0x394`, then `+0x14` on the returned
/// view).
///
/// # Safety
/// `this` and its `+0x394` interface must be live.
///
/// # Confidence
/// high - the guard, both virtual slots and the `0x8082CB04` descriptor are
/// literal; `0x806C1B54`/`0x806C1B58`/`0x806C1B5C`/`0x806C1B60`/`0x806C1B64`
/// are `neg`/`or`/`srwi 31`/`cntlzw`/`srwi 5`, i.e. `(value == 0) as u32`.
pub unsafe fn check_not_in_state_806c1b00(this: usize) -> u32 {
    // observed: the export prints `func_0x80064540()` with no argument, but r3
    // still holds `this` at the call (`mr r31,r3` precedes it at 0x806C1B10),
    // and the main.dol body reads the actor fields `+0x38C`/`+0x36C`/`+0x120`.
    if abi_call1!(0x8006_4540, this) == 0 {
        return 0;
    }

    let interface = vmethod0(this + DaLarryFire::OFFSET_UNK_394, 0x28) as usize;
    vmethod1(interface, 0x14, crate::platform::rel(0x8082_CB04)).leading_zeros() >> 5
}
