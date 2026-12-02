//! `daBlockCoin_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads the `light_block` model, its loop animation and one more clip.
///
/// # Original
/// `FUN_80652C70`, `0x80652C70`, 424 bytes,
/// `work/ghidra/rel-d_basesNP/export/80652c70_FUN_80652c70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_light_block_807e5894` from `s_g3d_light_block_brres_807e587c`,
/// starts animation `0x128`, binds a second clip, and writes `+0x43C..+0x484`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings, the two bindings and every call are explicit.
pub unsafe fn fn_80652c70(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x420,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_5894u32),
        crate::platform::rel(0x807E_587Cu32)
    );
    platform::write_u32(actor + 0x43C, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_A3A0,
        actor + 0x440,
        binding.as_mut_ptr() as u32,
        actor + 0x420,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x440);

    let clip = abi_call2!(0x8023_A0B0, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut first = crate::platform::GuestLocal::new( [model; 1]);
    let mut second = crate::platform::GuestLocal::new( [clip; 1]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x44C,
        first.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
        actor + 0x420,
        0
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [0u32; 4]);
    clip_slot[0] = clip;
    abi_call4!(
        0x8016_51F0,
        actor + 0x44C,
        actor + 0x440,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    vmethod1(actor + 0x440, 0x18, (actor + 0x44C) as u32);
    // unknown: 0x80168FE0 applies the speed at 0x807C87A8.
    call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_87A8)), (actor + 0x44C) as u32);

    let other = abi_call2!(0x8023_A190, actor + 0x43C, crate::platform::rel(0x807E_5894u32));
    let mut third = crate::platform::GuestLocal::new( [other; 1]);
    let mut fourth = crate::platform::GuestLocal::new( [model; 1]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x484,
        fourth.as_mut_ptr() as u32,
        third.as_mut_ptr() as u32,
        actor + 0x420,
        0,
        1
    );
    let mut other_slot = crate::platform::GuestLocal::new( [other; 1]);
    abi_call5!(
        0x8016_5FD0,
        actor + 0x484,
        actor + 0x440,
        other_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x440, 0x18, (actor + 0x484) as u32);
    // unknown: 0x801662F0 applies the speed at 0x807C87A8.
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_87A8)),
        (actor + 0x484) as u32,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x420);
}

/// Allocates and constructs the plain `0x398`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80652760` at `0x80652760` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652760_FUN_80652760.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x801628C0`, runs the base constructor
/// `0x80064110`, and installs the vtable `0x807E56BC` at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - allocation size, base call and vtable store are literal; Ghidra drops
/// the base constructor's `this`, restored as `object`.
pub unsafe fn fn_80652760() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8006_4110, object);
    platform::write_u32(object + 0x60, crate::platform::rel(0x807E_56BC));

    object
}

/// Destroys one `0x398`-byte actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806529C0` at `0x806529C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806529c0_FUN_806529c0.c`
///
/// # Arguments
/// * `object` - actor pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Runs the base destructor `0x800642B0` and, when `free > 0`, frees through
/// `0x80162920`.
///
/// # Safety
/// `object` must be a live actor or null.
///
/// # Confidence
/// high - the guard, the base destructor call and the signed test are literal.
pub unsafe fn fn_806529c0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_42B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Destroys one registered object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80653490` at `0x80653490` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653490_FUN_80653490.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the signed test are literal.
pub unsafe fn fn_80653490(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns a fixed `main.dol` pointer.
///
/// # Original
/// - Ghidra: `FUN_806534F0` at `0x806534F0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806534f0_FUN_806534f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The literal `0x80355D0C` (a `main.dol` data address, not a REL address).
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned pointer must be dereferenced as the caller's type; the body
/// itself touches no memory.
///
/// # Confidence
/// medium - the constant is literal, but what it points at is `// unknown:`.
pub unsafe fn fn_806534f0() -> u32 {
    0x8035_5D0C
}

/// Walks the `+0x30` child chain until a child's virtual `+0x0C` reports a hit.
///
/// # Original
/// - Ghidra: `FUN_806535E0` at `0x806535E0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806535e0_FUN_806535e0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` child chain.
///
/// # Returns
/// The node whose child answered non-zero, or the tail reached by the recursive
/// step when five levels all answer zero.
///
/// # Side effects
/// Calls the child's virtual `+0x0C` up to five times, then recurses once.
///
/// # Safety
/// Every node on the chain must be live and expose a vtable at its first word.
///
/// # Confidence
/// medium - the unrolled depth and the recursion are literal; the virtual call's
/// implicit `this` is dropped by Ghidra and restored as the child pointer.
pub unsafe fn fn_806535e0(object: usize) -> usize {
    let mut current = object;
    for _ in 0..5 {
        let child = ptr_at(current + 0x30);
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = child;
    }
    crate::platform::in_frame(crate::platform::rel(0x8065_35E0u32), || fn_806535e0(ptr_at(current + 0x30)))
}

/// Compares the `:`-suffixed tails of two object names.
///
/// # Original
/// - Ghidra: `FUN_806536C0` at `0x806536C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806536c0_FUN_806536c0.c`
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns its name string.
/// * `name` - name to compare against.
///
/// # Returns
/// `true` when both tails compare equal.
///
/// # Side effects
/// Calls `0x802E1C40` (find `':'`) on both strings, the virtual name getter, and
/// `0x802E1AB4` (string compare).
///
/// # Safety
/// Both pointers must address NUL-terminated strings.
///
/// # Confidence
/// medium - the sequence is literal, but the export adds 1 to a possibly null
/// result, so the callee's exact contract (`0x802E1AB4`) stays `// unknown:`.
pub unsafe fn fn_806536c0(object: usize, name: usize) -> bool {
    let mut given = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    if colon != 0 {
        given = colon + 1;
    }

    let own = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A) as usize;

    // observed: the C adds 1 unconditionally; a name without ':' therefore
    // compares from offset 1.
    abi_call2!(0x802E_1AB4, own_colon + 1, given) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80653780` at `0x80653780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653780_FUN_80653780.c`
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
/// - Ghidra: `FUN_80653780` at `0x80653780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653780_FUN_80653780.c`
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
pub unsafe fn fn_80653780(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806537b0` at `0x806537B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806537b0_FUN_806537b0.c`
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
/// - Ghidra: `FUN_806537b0` at `0x806537B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806537b0_FUN_806537b0.c`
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
pub unsafe fn fn_806537b0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
