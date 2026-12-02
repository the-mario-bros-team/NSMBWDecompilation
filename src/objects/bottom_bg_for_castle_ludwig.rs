//! `daBottomBGForCastleLudwig_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates the `0x768`-byte screen, constructs it and installs the derived
/// vtable.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f5250` at `0x806F5250` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5250_FUN_806f5250.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x768` bytes, runs [`fn_806f52b0`] and overwrites `+0x60` with
/// the derived vtable `0x80801598`.
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// medium - the allocation, the extra vtable store and the return are literal;
/// Ghidra drops the constructor argument, which is the freshly allocated object.
pub unsafe fn fn_806f5250() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x768) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_52B0u32), || fn_806f52b0(object));
        platform::write_u32(object + 0x60, crate::platform::rel(0x8080_1598));
    }
    object
}

/// Returns the static class record `0x80377A04`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f52a0` at `0x806F52A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f52a0_FUN_806f52a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The main.dol address `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// medium - the returned constant is literal, but the record's role (class
/// name/type info) is `// unknown:`.
pub unsafe fn fn_806f52a0() -> u32 {
    0x8037_7A04
}

/// Constructs the `0x768`-byte screen in place.
///
/// Installs the base vtable `0x8080183C` at `+0x60`, starts the embedded
/// controller/owner objects at `+0x524` and `+0x544`, and arms the 16-record
/// state machine at `+0x584` with the pair `0x8007F7A0`/`0x8007F810`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f52b0` at `0x806F52B0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f52b0_FUN_806f52b0.c`
///
/// # Arguments
/// - `this`: zeroed `0x768`-byte object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the base constructor `0x80094E80`, `0x80069020`, `0x80169CD0` and
/// `0x802DC9A0`; the latter gets `0xE4`-byte records in two slots.
///
/// # Safety
/// `this` must be a zeroed object of at least `0x768` bytes.
///
/// # Confidence
/// high - the vtable, the sub-object offsets and the state-machine parameters
/// are literal.
pub unsafe fn fn_806f52b0(this: usize) -> usize {
    platform::call1(0x8009_4E80, this as u32);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8080_183C));
    abi_call1!(0x8006_9020, this + 0x524);
    platform::write_u32(this + 0x540, 0);
    abi_call1!(0x8016_9CD0, this + 0x544);
    abi_call5!(0x802D_C9A0, this + 0x584, 0x8007_F7A0, 0x8007_F810, 0xE4, 2);
    this
}

/// Destroys the `0x768`-byte screen and optionally frees it.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f5330` at `0x806F5330` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5330_FUN_806f5330.c`
///
/// # Arguments
/// - `this`: object built by [`fn_806f52b0`], or `0`.
/// - `free`: when greater than zero, the storage is released too.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Tears down the state machine at `+0x584` (`0x802DCA98`), then the objects at
/// `+0x544` and `+0x524`, calls `0x80095130(this, 0)` and optionally
/// `0x80162920` (operator delete).
///
/// # Safety
/// `this` must be a live object or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - every teardown call and the conditional delete are literal.
pub unsafe fn fn_806f5330(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x584, 0x8007_F810, 0xE4, 2);
        abi_call2!(0x8016_9D20, this + 0x544, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Releases a registered state object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806f5f00` at `0x806F5F00` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5f00_FUN_806f5f00.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `free` - when positive, also frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live registered state object.
///
/// # Confidence
/// high - the null guard, both calls and the return are explicit.
pub unsafe fn fn_806f5f00(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_806f5a30` at `0x806F5A30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5a30_FUN_806f5a30.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_806f5a30(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Compares the object's own name against `name` after the first `':'`.
///
/// Both strings are scanned for `':'` through `0x802E1C40`; the incoming
/// `name` is advanced past its separator when found, the object's own name is
/// obtained from virtual slot `+0x20` and also advanced by one word past its
/// separator, and the two remaining tails are compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_806f6120` at `0x806F6120` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806f6120_FUN_806f6120.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - NUL-terminated reference name.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` and `name` must be live and the slot `+0x20` result must be a
/// NUL-terminated string.
///
/// # Confidence
/// high - the `0x3A` separator, the `+0x20` slot and the `+1` advance match the
/// identical body of [`fn_80700ed0`] in this file.
pub unsafe fn fn_806f6120(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Returns the first `+0x30` chain node whose successor passes the virtual
/// `+0x0C` probe.
///
/// # Original
/// - Ghidra: `FUN_806f6040` at `0x806F6040` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6040_FUN_806f6040.c`
///
/// # Arguments
/// * `this` - chain node; successor pointer `+0x30`.
///
/// # Returns
/// The node whose successor reports a non-zero `virtual +0x0C`, otherwise the
/// result of recursing on the fifth successor.
///
/// # Side effects
/// Calls `virtual +0x0C` on each successor and recurses once per five links.
///
/// # Safety
/// Every `+0x30` in the walked chain must be a live object.
///
/// # Confidence
/// high - the raw body is instruction-for-instruction identical to
/// `fn_806e9c10` apart from the recursive target (`0x806F6040`), so the same
/// five-unrolled-probe reading applies.
pub unsafe fn fn_806f6040(this: usize) -> usize {
    let mut current = this;
    let mut step = 0;
    while step < 5 {
        let next = platform::read_u32(current + 0x30) as usize;
        if vmethod0(next, 0x0C) != 0 {
            return current;
        }
        current = next;
        step += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x806F_6040u32), || fn_806f6040(current))
}

/// Binds the `W7_shiroboss_bg_M` background pane and pushes the burst flag.
///
/// # Original
/// - Ghidra: `FUN_806f5640` at `0x806F_5640` (292 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5640_FUN_806f5640.c`
///
/// # Arguments
/// * `this` - live actor; pane factory `+0x524`, resource `+0x540`, binding
///   `+0x544`, interface `+0x548`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the `+0x524` pane block (`0x20` bytes, priority `-1`,
/// `[0x8037_7C48]`), loads `g3d/W7_shiroboss_bg_M.brres` into `+0x540` and
/// binds it through `0x8023_9E30`/`0x8016_9D90`, verifies the `+0x548`
/// interface against the `0x802F_8FF0` token, calls interface slot `0x20` with
/// `0x30001`, then releases `+0x544` and `+0x524`.
///
/// # Safety
/// `this` must be live, `0x8042_A038` and `0x8037_7C48` initialised, and the
/// `+0x548` object valid; the last virtual call uses the verified pointer and
/// reproduces the original's null dereference when verification fails.
///
/// # Confidence
/// high - both strings, the `-1`/`0x20` arguments, the `0x802F_8FF0` token,
/// the `0x30001` command and the `+8`/`+0x20` slots are literal. The Ghidra
/// `func_0x801c0500`-style `addic.` idiom does not occur here; every call
/// argument is explicit in the raw words, including the `bclr`-paired
/// `chosen == 0` path.
pub unsafe fn fn_806f5640(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_1554u32),
        crate::platform::rel(0x8080_1538u32)
    );
    platform::write_u32(this + 0x540, resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, this + 0x540, crate::platform::rel(0x8080_1554u32))]);
    abi_call6!(
        0x8016_9D90,
        this + 0x544,
        binding.as_mut_ptr() as u32,
        this + 0x524,
        0x60,
        1,
        0
    );

    let object = platform::read_u32(this + 0x548) as usize;
    let mut verified = false;
    if object != 0 {
        let mut token = crate::platform::GuestLocal::new( [0x802F_8FF0u32]);
        let function = platform::read_u32(platform::read_u32(object) as usize + 8) as usize;
        if abi_call2!(function, object, token.as_mut_ptr() as u32) != 0 {
            verified = true;
        }
    }
    let chosen = if verified { object } else { 0 };
    let function = platform::read_u32(platform::read_u32(chosen) as usize + 0x20) as usize;
    abi_call3!(function, chosen, 0x30_0001, 0);

    abi_call1!(0x8006_4BE0, this + 0x544);
    abi_call1!(0x8006_90E0, this + 0x524);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f61e0` at `0x806F61E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f61e0_FUN_806f61e0.c`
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
/// - Ghidra: `FUN_806f61e0` at `0x806F61E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f61e0_FUN_806f61e0.c`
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
pub unsafe fn fn_806f61e0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f6210` at `0x806F6210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6210_FUN_806f6210.c`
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
/// - Ghidra: `FUN_806f6210` at `0x806F6210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6210_FUN_806f6210.c`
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
pub unsafe fn fn_806f6210(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
