//! `daLemmyFootholdMain_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and constructs the Lemmy axle actor (`0x6A8` bytes).
///
/// # Original
/// `FUN_806C5DB0`, `0x806C5DB0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c5db0_FUN_806c5db0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints a `void` prototype and returns the new object.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0(0x6A8)` fails.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs vtable `0x807F8CC0`, its
/// accessor `+0x524`, animation `+0x544`, `+0x588` transform pair and the
/// `+0x594`/`+0x5B4` helpers.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - the size, vtable and every sub-object constructor are explicit; the
/// class is `// inferred:` from the `boss_lemmy_ashiba` loaders below.
pub unsafe fn fn_806c5db0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x6A8) as usize;
    if object != 0 {
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807F_8CC0));
        abi_call1!(0x8006_9020, object + 0x524);
        platform::write_u32(object + 0x540, 0);
        abi_call1!(0x8016_9CD0, object + 0x544);
        platform::write_u32(object + 0x584, 0);
        platform::write_u32(object + 0x588, 0x8032_95D8);
        platform::write_u32(object + 0x58C, 0);
        platform::write_u32(object + 0x590, 0);
        abi_call1!(0x8016_A5E0, object + 0x594);
        platform::write_u32(object + 0x588, 0x8032_9578);
        platform::write_u32(object + 0x5B0, 0);
        abi_call1!(0x8007_F7A0, object + 0x5B4);
    }
    object
}

/// Loads the `boss_lemmy_ashiba` BRRES and binds its `main` pane.
///
/// # Original
/// `FUN_806C5EE0`, `0x806C5EE0`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c5ee0_FUN_806c5ee0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live Lemmy axle actor; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, clip `+0x584`, animation `+0x588`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/boss_lemmy_ashiba.brres`, resolves the `main` pane, builds the
/// model and clip, copies the model node with `0x80167420`, binds it with
/// `0x80167800`, runs the model virtual `+0x18`, sets the rate `0x807CB080`
/// through `0x80167B40`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - all four strings and every constructor call are explicit.
pub unsafe fn fn_806c5ee0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_89E4u32),
        crate::platform::rel(0x807F_89C8u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x807F_89F8u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        actor + 0x524,
        0x24,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, actor + 0x540, crate::platform::rel(0x807F_89F8u32)));
    platform::write_u32(actor + 0x584, *clip);
    let mut model_copy = crate::platform::GuestLocal::new( model);
    abi_call6!(
        0x8016_7420,
        actor + 0x588,
        (model_copy.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + 0x524,
        0,
        1
    );
    let mut clip_copy = crate::platform::GuestLocal::new( platform::read_u32(actor + 0x584));
    abi_call5!(
        0x8016_7800,
        actor + 0x588,
        actor + 0x544,
        (clip_copy.as_mut_ptr() as *mut u32) as u32,
        0,
        0
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x588) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_B080)),
        (actor + 0x588) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x524);
}

/// Constructs the Lemmy axle actor in place.
///
/// # Original
/// `FUN_806C62D0`, `0x806C62D0`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c62d0_FUN_806c62d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object storage whose address arrives in `r3`; the export prints
///   a `void` prototype because `0x802DCD64` is a register-save thunk.
///
/// # Returns
/// The same pointer.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs vtable `0x807F8A10`, its
/// accessor `+0x524`, animation `+0x544`, `+0x588` transform pair and the
/// `+0x594`/`+0x5C0` helpers.
///
/// # Safety
/// `actor` must point to at least `0x6A8` writable bytes.
///
/// # Confidence
/// high - every field and constructor is explicit. Note the `+0x5B0` store
/// comes before the `+0x588` rewrite, unlike [`fn_806c5db0`].
pub unsafe fn fn_806c62d0(actor: usize) -> u32 {
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_8A10));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    platform::write_u32(actor + 0x584, 0);
    platform::write_u32(actor + 0x588, 0x8032_95D8);
    platform::write_u32(actor + 0x58C, 0);
    platform::write_u32(actor + 0x590, 0);
    abi_call1!(0x8016_A5E0, actor + 0x594);
    platform::write_u32(actor + 0x5B0, 0);
    platform::write_u32(actor + 0x588, 0x8032_9578);
    abi_call1!(0x8007_F7A0, actor + 0x5C0);
    actor as u32
}

/// Loads the `boss_lemmy_ashiba` BRRES and binds its root pane.
///
/// # Original
/// `FUN_806C6480`, `0x806C6480`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c6480_FUN_806c6480.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live Lemmy axle actor; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, clip `+0x584`, animation `+0x588`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same sequence as [`fn_806c5ee0`] but every lookup uses the root name
/// `boss_lemmy_ashiba` instead of the `main` pane.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - the differing pane string and the unchanged call sequence are
/// explicit.
pub unsafe fn fn_806c6480(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_89E4u32),
        crate::platform::rel(0x807F_89C8u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x807F_89E4u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        actor + 0x524,
        0x24,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, actor + 0x540, crate::platform::rel(0x807F_89E4u32)));
    platform::write_u32(actor + 0x584, *clip);
    let mut model_copy = crate::platform::GuestLocal::new( model);
    abi_call6!(
        0x8016_7420,
        actor + 0x588,
        (model_copy.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + 0x524,
        0,
        1
    );
    let mut clip_copy = crate::platform::GuestLocal::new( platform::read_u32(actor + 0x584));
    abi_call5!(
        0x8016_7800,
        actor + 0x588,
        actor + 0x544,
        (clip_copy.as_mut_ptr() as *mut u32) as u32,
        0,
        0
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x588) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_B080)),
        (actor + 0x588) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x524);
}

/// Runs the Lemmy axle frame update.
///
/// # Original
/// `FUN_806C6680`, `0x806C6680`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c6680_FUN_806c6680.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live Lemmy axle actor; interface `+0x394`, animation `+0x5C0`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Runs the interface virtual `+0x10`, the actor virtual `+0x2AC`, and advances
/// the animation at `+0x5C0`.
///
/// # Safety
/// `actor` must be live and both vtables valid.
///
/// # Confidence
/// high - all three calls are explicit.
pub unsafe fn fn_806c6680(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    actor_method0(actor, 0x2AC);
    abi_call1!(0x8007_FDA0, actor + 0x5C0);
    1
}

/// Runs the axle's model-attachment virtual.
///
/// # Original
/// - Ghidra: `FUN_806c61e0` at `0x806c61e0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c61e0_FUN_806c61e0.c`
///
/// # Arguments
/// * `actor` - live axle; model handle at `+0x544`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls virtual slot `+0x14` on the model object.
///
/// # Safety
/// `+0x544` must point to a live model object.
///
/// # Confidence
/// high - the field, the slot and the constant result are literal.
pub unsafe fn fn_806c61e0(actor: usize) -> u32 {
    vmethod0(actor + 0x544, 0x14);
    1
}

/// Releases the axle's first animation handle.
///
/// # Original
/// - Ghidra: `FUN_806c6210` at `0x806c6210` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c6210_FUN_806c6210.c`
///
/// # Arguments
/// * `actor` - live axle; animation handle at `+0x5B4`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x8007F950(+0x5B4)`.
///
/// # Safety
/// `+0x5B4` must hold a live animation record.
///
/// # Confidence
/// high - the field and the call are literal.
pub unsafe fn fn_806c6210(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + 0x5B4);
    1
}

/// Releases the axle's second animation handle.
///
/// # Original
/// - Ghidra: `FUN_806c6770` at `0x806c6770` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c6770_FUN_806c6770.c`
///
/// # Arguments
/// * `actor` - live axle; animation handle at `+0x5C0`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x8007F950(+0x5C0)`.
///
/// # Safety
/// `+0x5C0` must hold a live animation record.
///
/// # Confidence
/// high - the field and the call are literal.
pub unsafe fn fn_806c6770(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + 0x5C0);
    1
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c62a0` at `0x806C62A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c62a0_FUN_806c62a0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_806c62a0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c62b0` at `0x806C62B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c62b0_FUN_806c62b0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_806c62b0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806c62c0` at `0x806C62C0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c62c0_FUN_806c62c0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_806c62c0() -> u32 {
    0x8037_7A04
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Byte-identical sibling of [`fn_806bf4b0`] and [`fn_806c6f00`].
///
/// # Original
/// - Ghidra: `FUN_806C6E40` at `0x806C6E40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c6e40_FUN_806c6e40.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - byte-for-byte the same instruction sequence as [`fn_806bf4b0`].
pub unsafe fn fn_806c6e40(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Same body as [`fn_806c6e40`] but four bytes longer because the compiler
/// emitted a second, redundant `this != 0` test before the teardown call
/// (`0x806C6F20` and `0x806C6F24` both branch on the same `cr0` result).
///
/// # Original
/// - Ghidra: `FUN_806C6F00` at `0x806C6F00` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c6f00_FUN_806c6f00.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - the duplicated null guard is a compiler artifact and both call
/// targets are literal.
pub unsafe fn fn_806c6f00(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: 0x806C6F24 repeats the same null test; collapsed here.
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Compares the actor's trimmed name with a `"Class:Name"` argument.
///
/// Byte-for-byte clone of [`fn_806ae010`] with the same two-`strchr`/`strcmp`
/// shape.
///
/// # Original
/// - Ghidra: `FUN_806c7120` at 0x806C7120 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7120_FUN_806c7120.c`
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
/// medium - the raw words match `fn_806ae010` apart from the call
/// displacements; the helper identities are inferred from argument shape.
pub unsafe fn fn_806c7120(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let own = abi_call1!(platform::read_u32(vtable + 0x20) as usize, this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Compares the actor's trimmed name with a `"Class:Name"` argument.
///
/// Byte-for-byte clone of [`fn_806ae010`] with the same two-`strchr`/`strcmp`
/// shape.
///
/// # Original
/// - Ghidra: `FUN_806c7240` at 0x806C7240 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7240_FUN_806c7240.c`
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
/// medium - the raw words match `fn_806ae010` apart from the call
/// displacements; the helper identities are inferred from argument shape.
pub unsafe fn fn_806c7240(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let own = abi_call1!(platform::read_u32(vtable + 0x20) as usize, this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Walks the `+0x30` handle chain until one of the first five owners reports
/// "busy" through virtual slot `0xC`.
///
/// # Original
/// - Ghidra: `FUN_806c7040` at `0x806C7040` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7040_FUN_806c7040.c`
///
/// # Arguments
/// * `this` - current chain owner; its successor handle word sits at `+0x30`.
///
/// # Returns
/// The owner whose successor reported non-zero, the fifth owner when all five
/// checks returned zero, or the result of the recursive tail on the sixth
/// successor.
///
/// # Safety
/// Every `+0x30` word on the chain must be a readable object whose vtable holds
/// a callable slot `0xC`.
///
/// # Confidence
/// high - the five `lwz r3,0x30(r31)` / `bcctr` pairs, the `beq` fall-through
/// at `0x806C70EC` and the recursive tail call at `0x806C70F8` are literal.
pub unsafe fn fn_806c7040(this: usize) -> usize {
    let mut owner = this;
    for _ in 0..5 {
        let next = platform::read_u32(owner + 0x30) as usize;
        if vmethod0(next, 0xC) != 0 {
            return owner;
        }
        owner = next;
    }
    platform::in_frame(crate::platform::rel(0x806C_7040u32), || fn_806c7040(platform::read_u32(owner + 0x30) as usize))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c71e0` at `0x806C71E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c71e0_FUN_806c71e0.c`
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
/// - Ghidra: `FUN_806c71e0` at `0x806C71E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c71e0_FUN_806c71e0.c`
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
pub unsafe fn fn_806c71e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c7210` at `0x806C7210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7210_FUN_806c7210.c`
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
/// - Ghidra: `FUN_806c7210` at `0x806C7210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7210_FUN_806c7210.c`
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
pub unsafe fn fn_806c7210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c7300` at `0x806C7300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7300_FUN_806c7300.c`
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
/// - Ghidra: `FUN_806c7300` at `0x806C7300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7300_FUN_806c7300.c`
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
pub unsafe fn fn_806c7300(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c7330` at `0x806C7330` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7330_FUN_806c7330.c`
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
/// - Ghidra: `FUN_806c7330` at `0x806C7330` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7330_FUN_806c7330.c`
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
pub unsafe fn fn_806c7330(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
