//! `dScGameSetup_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the object whose class vtable is `0x8081DB40`.
///
/// # Original
/// `FUN_807AA9A0`, `0x807AA9A0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/807aa9a0_FUN_807aa9a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x800E19B0`, `0x8015FC90`, `0x8015F600`, `0x802BF3D0` and
/// `0x802BFF30`; writes `+0x60`, `+0x70..+0x88`, `+0x16C..+0x1F0`,
/// `+0x154..+0x158`, and the global `0x808335D0`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807aa9a0(actor: usize) -> usize {
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_DB40));
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_DBC0));
    platform::write_u32(actor + 0x78, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x7C, crate::platform::rel(0x8081_DBF0));
    platform::write_u32(actor + 0x80, crate::platform::rel(0x8081_DC08));
    platform::write_u32(actor + 0x84, actor as u32);
    platform::write_u32(actor + 0x88, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_35E0u32)
    );
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_DB90));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_DAA0u32), 0xB);
    // unknown: 0x802BF3D0 constructs the sub-object at +0x10C.
    abi_call1!(0x802B_F3D0, actor + 0x10C);

    let third = platform::read_u32(crate::platform::rel(0x807D_0740));
    let second = platform::read_u32(crate::platform::rel(0x807D_073C));
    let first = platform::read_u32(crate::platform::rel(0x807D_0738));
    platform::write_u32(actor + 0x16C, 0x8035_0078);
    platform::write_u32(actor + 0x1D0, first);
    platform::write_u32(actor + 0x1D4, second);
    platform::write_u32(actor + 0x1D8, first);
    platform::write_u32(actor + 0x1DC, first);
    platform::write_u32(actor + 0x1E0, first);
    platform::write_u32(actor + 0x1E4, first);
    platform::write_u32(actor + 0x1E8, first);
    platform::write_u32(actor + 0x1EC, third);
    platform::write_u32(actor + 0x1F0, first);
    // unknown: 0x802BFF30 constructs the sub-object at +0x1F4.
    abi_call1!(0x802B_FF30, actor + 0x1F4);
    let fourth = platform::read_u32(crate::platform::rel(0x807D_0748));
    platform::write_u32(actor + 0x154, platform::read_u32(crate::platform::rel(0x807D_0744)));
    platform::write_u32(actor + 0x158, fourth);
    platform::write_u32(actor + 0x70, (actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_35D0), actor as u32);
    actor
}

/// Plain release template for the shared screen object.
///
/// # Original
/// - Ghidra: `FUN_807AAB10` at `0x807AAB10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aab10_FUN_807aab10.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls the allocator release `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - the two guards and the release are literal.
pub unsafe fn fn_807aab10(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Release template that also tears down the `+0x18` link object.
///
/// # Original
/// - Ghidra: `FUN_807AAB50` at `0x807AAB50` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aab50_FUN_807aab50.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the embedded link at `+0x18` through `0x8015F9F0` and optionally
/// frees the block through `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn fn_807aab50(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Second copy of the `+0x18` release template.
///
/// # Original
/// - Ghidra: `FUN_807AABB0` at `0x807AABB0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aabb0_FUN_807aabb0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the embedded link at `+0x18` and optionally frees the block.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - this is the byte-identical twin of [`fn_807aab50`].
pub unsafe fn fn_807aabb0(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Copies the four player screens' transform blocks into the active view.
///
/// # Original
/// - Ghidra: `FUN_807AADD0` at `0x807AADD0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aadd0_FUN_807aadd0.c`
///
/// # Arguments
/// * `actor` - screen owner; `+0xDC` holds four player blocks, `+0xE8` the
///   four row pointers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four players whose block byte `+0xE49` is set, copies five
/// words from the row at `+0xE8 + i*4 + 0x26C` into the destination at
/// `block + 0xDDC`; the plane word comes from `0x807D0738`.
///
/// # Safety
/// All four player blocks and rows must be live.
///
/// # Confidence
/// medium - every offset and store is literal; the field roles are inferred
/// from the copy pattern.
pub unsafe fn fn_807aadd0(actor: usize) {
    let plane = platform::read_u32(crate::platform::rel(0x807D_0738));
    for i in 0..4usize {
        let block = platform::read_u32(actor + 0xDC + i * 4) as usize;
        if platform::read_u8(block + 0xE49) != 0 {
            let dest = platform::read_u32(block + 0xDDC) as usize;
            let src = platform::read_u32(
                platform::read_u32(actor + 0xE8) as usize + i * 4 + 0x26C,
            ) as usize;
            platform::write_u32(dest + 0x2C, platform::read_u32(src + 0x90));
            platform::write_u32(dest + 0x30, platform::read_u32(src + 0xA0));
            platform::write_u32(dest + 0x34, plane);
            platform::write_u32(dest + 0x44, platform::read_u32(src + 0x84));
            platform::write_u32(dest + 0x48, platform::read_u32(src + 0x98));
        }
    }
}

/// Rebuilds the nine-slot player mask used by the hint screen.
///
/// # Original
/// - Ghidra: `FUN_807AAE80` at `0x807AAE80` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aae80_FUN_807aae80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the eleven bytes at `screen + 0xAE0`, sets slot `i` of `+0xAE1` for
/// every player accepted by `0x800CE6A0(0x8042A040 + 0x20, i)`, then arms
/// `+0xAE0` and `+0xAEA`.
///
/// # Safety
/// The global screen object must be live and the player manager ready.
///
/// # Confidence
/// high - the clear range, the nine-iteration loop and both final stores are
/// literal.
pub unsafe fn fn_807aae80() {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    for offset in 0..0xBu32 {
        platform::write_u8(screen + 0xAE0 + offset as usize, 0);
    }

    let manager = platform::read_u32(0x8042_A040) + 0x20;
    for i in 0..9u32 {
        if abi_call2!(0x800C_E6A0, manager, i) != 0 {
            platform::write_u8(screen + 0xAE1 + i as usize, 1);
        }
    }

    platform::write_u8(screen + 0xAE0, 1);
    platform::write_u8(screen + 0xAEA, 1);
}

/// Fills the four per-player scene words from the player factories.
///
/// # Original
/// - Ghidra: `FUN_807AAF40` at `0x807AAF40` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aaf40_FUN_807aaf40.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). Neither takes nor returns an
///   argument: the image never reads `r3` (the first use is `lis r4,0x8043`),
///   so this routine keeps its argument-free signature.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loops over players `1..3`; for each inactive slot `0x800B4710(i) == 0` the
/// actor returned by the manager factory is asked whether it is the object at
/// `0x80371870`, and `screen + 0x388 + (i-1)*4` is set to `0` or `1`.
///
/// # Safety
/// The player manager table and the factory chain must be initialised.
///
/// # Confidence
/// medium - the table stride, factory chain and comparison constant are
/// literal; the factory/vtable roles are inferred.
pub unsafe fn fn_807aaf40() {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    let managers = platform::read_u32(0x8042_A028) as usize;

    for i in 1..4usize {
        if abi_call1!(0x800B_4710, i as u32) == 0 {
            let manager = platform::read_u32(managers + (i - 1) * 4) as usize;
            let factory = ptr_at(ptr_at(manager + 8) + 0x5C);
            // observed: the factory is called with no arguments and returns an
            // actor view.
            let object = call0_ret(factory) as usize;
            let matches = vmethod1(object, 0x10, 0x8037_1870);
            platform::write_u32(
                screen + 0x388 + (i - 1) * 4,
                if matches == 0 { 0 } else { 1 },
            );
        }
    }
}

/// Queues the hint screen's exit when the confirm button is pressed.
///
/// # Original
/// - Ghidra: `FUN_807AB010` at `0x807AB010` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab010_FUN_807ab010.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// (the `countLeadingZeros(result - 1) >> 5` test) it pushes descriptor
/// `0x80833620` through the `+0x74` vtable.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the virtual slots and descriptor are literal; their roles are
/// inferred from the surrounding screen.
pub unsafe fn fn_807ab010(screen: usize) {
    let result = call0_ret(ptr_at(ptr_at(platform::read_u32(0x8042_A440) as usize) + 0x10));
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3620));
    }
}

/// Starts the hint screen's exit animation.
///
/// # Original
/// - Ghidra: `FUN_807AB0A0` at `0x807AB0A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab0a0_FUN_807ab0a0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xE8` is the message object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016F640(10)`, sets message bytes `+0x2D9`/`+0x2DB` and releases
/// `0x8042A4A8` through `0x8019BA20`.
///
/// # Safety
/// `screen` and its message object must be live.
///
/// # Confidence
/// high - the three calls and three stores are literal.
pub unsafe fn fn_807ab0a0(screen: usize) {
    abi_call1!(0x8016_F640, 10);
    let message = platform::read_u32(screen + 0xE8) as usize;
    platform::write_u8(message + 0x2D9, 1);
    platform::write_u8(message + 0x2DB, 0);
    abi_call2!(0x8019_BA20, platform::read_u32(0x8042_A4A8), 0);
}

/// Commits the selected player or course choice and leaves the screen.
///
/// # Original
/// - Ghidra: `FUN_807AB100` at `0x807AB100` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab100_FUN_807ab100.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xE8` message object, `+0xD0` row view,
///   `+0x108` commit byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the player copy through [`fn_807aadd0`]; when message byte
/// `+0x2DB` is set, either applies the selected player (`< 3`, through
/// `0x800E1940`/`0x800E1840`) or installs the four `0x80354E90` view words and
/// the `0x80060EF0` mode; the `+0x2DC` alternate path calls `0x801017D0`.
/// Both paths push a descriptor through the `+0x74` vtable.
///
/// # Safety
/// The screen, its message object and the player globals must be live.
///
/// # Confidence
/// medium - every branch, mask and descriptor is literal; the message and
/// row roles are inferred.
pub unsafe fn fn_807ab100(screen: usize) {
    fn_807aadd0(screen);

    let message = platform::read_u32(screen + 0xE8) as usize;
    if platform::read_u8(message + 0x2DB) == 0 {
        return;
    }

    if platform::read_u8(message + 0x2DC) == 0 {
        let choice = platform::read_u32(message + 0x2A4);
        // observed: the C sign-extends the low byte before the `< 3` test.
        let selected = choice as u8 as i8 as i32;
        platform::write_u32(platform::read_u32(screen + 0xD0) as usize + 0x26C, 0);
        platform::write_u8(screen + 0x108, 1);

        if selected < 3 {
            platform::write_u32(
                0x8042_9F80,
                platform::read_u32(0x8042_9F80) & 0xFFFF_FF8F,
            );
            if platform::read_u8(platform::read_u32(screen + 0xE8) as usize + 0x2DD) != 0 {
                abi_call2!(
                    0x800E_1940,
                    platform::read_u32(0x8042_A040),
                    choice & 0xFF
                );
            }
            abi_call2!(0x800E_1840, platform::read_u32(0x8042_A040), selected);
        } else {
            platform::write_u32(0x8035_4E90, 5);
            platform::write_u32(0x8035_4E94, 5);
            platform::write_u32(0x8035_4E9C, 5);
            platform::write_u32(0x8035_4E98, 5);
            platform::call0(0x8006_0EF0);
            if platform::read_u32(platform::read_u32(screen + 0xE8) as usize + 0x2A4) == 3 {
                platform::write_u32(
                    0x8042_9F80,
                    (platform::read_u32(0x8042_9F80) & 0xFFFF_FFBF) | 0x30,
                );
            } else {
                platform::write_u32(
                    0x8042_9F80,
                    (platform::read_u32(0x8042_9F80) & 0xFFFF_FFDF) | 0x50,
                );
            }
        }
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3660));
    } else {
        abi_call2!(0x8010_17D0, 0, 0);
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3860));
    }
}

/// Clears the pause flag and restores the scene tempo.
///
/// # Original
/// - Ghidra: `FUN_807AB290` at `0x807AB290` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab290_FUN_807ab290.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `0x8042873C`, releases the scene through `0x800B0DB0(0)` and sets the
/// tempo `0x1E` through `0x800B0A90`.
///
/// # Safety
/// The scene manager must be initialised.
///
/// # Confidence
/// high - the global store and both calls are literal.
pub unsafe fn fn_807ab290() {
    platform::write_u32(0x8042_873C, 0);
    abi_call1!(0x800B_0DB0, 0);
    abi_call1!(0x800B_0A90, 0x1E);
}

/// Queues the hint screen's next page when the advance button is idle.
///
/// # Original
/// - Ghidra: `FUN_807AB2D0` at `0x807AB2D0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab2d0_FUN_807ab2d0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is `0` (the
/// `countLeadingZeros(result) >> 5` test) it pushes descriptor `0x808336A0`.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the slot and descriptor are literal; their roles are inferred.
pub unsafe fn fn_807ab2d0(screen: usize) {
    let result = call0_ret(ptr_at(ptr_at(platform::read_u32(0x8042_A440) as usize) + 0x10));
    // observed: clz(x) >> 5 is the compiler's test for x == 0.
    if (result.leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_36A0));
    }
}

/// Runs two global resets: `0x800B0DB0(0)` then `0x800B0A20(0x1E)`.
///
/// # Original
/// - Ghidra: `FUN_807ab370` at `0x807AB370` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab370_FUN_807ab370.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The two global calls, in order.
///
/// # Safety
/// Both callees must be initialised.
///
/// # Confidence
/// high - the two `li` arguments and the two branch targets are literal.
pub unsafe fn fn_807ab370() {
    platform::call1(0x800B_0DB0, 0);
    platform::call1(0x800B_0A20, 0x1E);
}

/// Clears bit `0x20` on the `0x80109340` frame and reselects `0x80107F10` with
/// argument `0`.
///
/// # Original
/// - Ghidra: `FUN_807aba60` at `0x807ABA60` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aba60_FUN_807aba60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `obj = 0x80109340(); obj->0x1D8 &= ~0x20;
/// 0x80108160(0x80107F10(), 0)`.
///
/// # Safety
/// Both frame getters must return live pointers.
///
/// # Confidence
/// high - the `rlwinm` mask clears exactly bit `0x20`; the two calls and the
/// zero argument are literal.
pub unsafe fn fn_807aba60() {
    let object = call0_ret(0x8010_9340) as usize;
    let flags = platform::read_u32(object + 0x1D8) & !0x20;
    platform::write_u32(object + 0x1D8, flags);
    let handle = call0_ret(0x8010_7F10);
    abi_call2!(0x8010_8160, handle, 0);
}

/// Turns the hint screen off and resets its player-select bookkeeping.
///
/// The byte at `screen + 0xAFD` is always cleared. When bit `0x10` of the
/// global flag word `0x8042_9F80` is set, the two slots `+0x3E4`/`+0x3E8` are
/// zeroed, the scene is released through `0x800B_0DB0(0)`, the nine-slot
/// player mask is rebuilt by [`fn_807aae80`] and sound `(0xB, 0, 0)` is
/// requested.
///
/// # Original
/// - Ghidra: `FUN_807ab900` at `0x807AB900` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab900_FUN_807ab900.c`
///
/// # Arguments
/// * `_this` - the incoming `r3` is only forwarded to `FUN_807AAE80`, whose
///   body never reads it (`void FUN_807aae80(void)`); it is therefore dropped.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `screen + 0xAFD`, and conditionally `screen + 0x3E4`,
/// `screen + 0x3E8`; calls `0x800B_0DB0(0)`, [`fn_807aae80`] and
/// `0x800E_1E60(0xB, 0, 0)`.
///
/// # Safety
/// The global screen pointer at `0x8042_9F7C` and the scene manager must be
/// live when the flag bit is set.
///
/// # Confidence
/// high - the masked test is `rlwinm ... 0,27,27` (bit `0x10`), and the stores,
/// the three calls and their arguments are literal.
pub unsafe fn fn_807ab900(_this: usize) {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    platform::write_u8(screen + 0xAFD, 0);
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        platform::write_u32(screen + 0x3E4, 0);
        platform::write_u32(screen + 0x3E8, 0);
        abi_call1!(0x800B_0DB0, 0);
        fn_807aae80();
        abi_call3!(0x800E_1E60, 0xB, 0, 0);
    }
}

/// Submits the screen's current save-slot index and restarts the manager.
///
/// The word at `this + 0xE8` is the sub-object holding the save-slot index at
/// `+0x2A4`; its low byte is sign-extended (`extsb`) and passed to
/// `0x800E_03B0(manager, index)`. The manager then runs its restart sequence
/// `0x800C_DED0()`, `0x800E_04B0(manager)` and `0x800E_11D0(manager)`.
///
/// # Original
/// - Ghidra: `FUN_807ab970` at `0x807AB970` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab970_FUN_807ab970.c`
///
/// # Arguments
/// * `this` - screen object whose `+0xE8` word points at the record with the
///   signed slot index at `+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E_03B0`, `0x800C_DED0`, `0x800E_04B0` and `0x800E_11D0`; no
/// memory is written by this body.
///
/// # Safety
/// `this` and its `+0xE8` sub-object must be live, and the manager at
/// `0x8042_A040` must be initialised.
///
/// # Confidence
/// high - `0x7C040774` decodes to `extsb r4,r0` (XO 954), which is exactly
/// Ghidra's `(int)(char)` narrowing; the remaining three calls and their
/// manager argument are literal.
pub unsafe fn fn_807ab970(this: usize) {
    let record = platform::read_u32(this + 0xE8) as usize;
    let manager = platform::read_u32(0x8042_A040);
    let index = platform::read_u32(record + 0x2A4) as u8 as i8 as i32 as u32;
    abi_call2!(0x800E_03B0, manager, index);
    platform::call0(0x800C_DED0);
    abi_call1!(0x800E_04B0, manager);
    abi_call1!(0x800E_11D0, manager);
}

/// Pushes the "no remaining entries" descriptor when the sound query is empty.
///
/// `0x8019_6600([0x8042_A488], 0x323)` counts the remaining entries of the
/// sound object; only a zero result forwards descriptor `0x8083_3860` to the
/// interface view at `+0x74`.
///
/// # Original
/// - Ghidra: `FUN_807abab0` at `0x807ABAB0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807abab0_FUN_807abab0.c`
///
/// # Arguments
/// * `this` - screen object; `+0x74` is its NW4R interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8019_6600` and, on a zero result, virtual slot `+0x18` of
/// `+0x74`.
///
/// # Safety
/// The sound global `0x8042_A488` and the screen's view must be live.
///
/// # Confidence
/// high - the single branch and the descriptor pointer are literal; the slot
/// form matches the already-translated [`fn_807ab2d0`] tail.
pub unsafe fn fn_807abab0(this: usize) {
    if abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x323) == 0 {
        vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3860));
    }
}

/// Picks the exit sound from the save-file result record.
///
/// `0x800E_0380(manager, -1)` returns the result record; bit 0 of its `+2`
/// byte (read with `lbz` then `rlwinm 0,31,31`) decides the branch. A clear
/// bit requests sound `3` with the current sound handle from `0x8010_2A40`,
/// otherwise sound `8` with no extra arguments. The scene is released first
/// via `0x800B_0DB0(0)`.
///
/// # Original
/// - Ghidra: `FUN_807abb10` at `0x807ABB10` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807abb10_FUN_807abb10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E_0380`, `0x800B_0DB0(0)`, `0x8010_2A40` and
/// `0x800E_1E60(3, handle, 0)` or `0x800E_1E60(8, 0, 0)`.
///
/// # Safety
/// The save-file manager at `0x8042_A040` must return a readable record.
///
/// # Confidence
/// high - the byte load, the bit-0 extraction and both sound argument triples
/// are literal; the record's meaning is `// inferred:` from the save-file
/// callers of `0x800E_0380`.
pub unsafe fn fn_807abb10() {
    let record = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF) as usize;
    abi_call1!(0x800B_0DB0, 0);
    if platform::read_u8(record + 2) & 1 == 0 {
        // inferred: 0x80102A40 returns the current sound handle, as used by
        // fn_807b4230.
        let handle = call0_ret(0x8010_2A40);
        abi_call3!(0x800E_1E60, 3, handle, 0);
    } else {
        abi_call3!(0x800E_1E60, 8, 0, 0);
    }
}

/// Pushes the hint-screen descriptor for the current mode when the mode is `1`.
///
/// # Original
/// - Ghidra: `FUN_807ab3a0` at `0x807AB3A0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab3a0_FUN_807ab3a0.c`
/// - Raw words: `lwz r3,-0x5BC0(0x8043)` + vtable `+0x10` indirect call;
///   `addi r0,r3,-1` + `cntlzw` + `rlwinm ...,27,5,31`; `lbz r0,0x108(r31)`;
///   `lwz r12,0x74(r31)` + `lwz r12,0x18(r12)` + `addi r3,r31,0x74` +
///   `lis/addi 0x80833620` / `0x808336e0` + `bctrl`.
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view, `+0x108` the mode.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// (`clz(result - 1) >> 5`) it pushes `0x80833620` (`+0x108 == 0`) or
/// `0x808336E0` through slot `+0x18` of the `+0x74` view.
///
/// # Safety
/// Both vtables must be valid and `screen` live.
///
/// # Confidence
/// high - byte-for-byte the [`fn_807ab010`] shape with an extra `+0x108` mode
/// test selecting the second descriptor.
pub unsafe fn fn_807ab3a0(screen: usize) {
    let result = call0_ret(ptr_at(ptr_at(platform::read_u32(0x8042_A440) as usize) + 0x10));
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        if platform::read_u8(screen + 0x108) == 0 {
            vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3620));
        } else {
            vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_36E0));
        }
    }
}

/// Applies the pending voice/pointer choice or rejects the screen.
///
/// # Original
/// - Ghidra: `FUN_807ab9d0` at `0x807AB9D0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab9d0_FUN_807ab9d0.c`
/// - Raw words: `lwz r3,-0x5FC0(0x8043)` + `bl 0x800E0450`; when zero,
///   `lwz r3,-0x6048(0x8043)` + `lwz r4,0x78(r3)`; if `r4==0` the `+0x74`
///   vtable slot `+0x18` with `0x80833820`; else `lwz r3,-0x5D28(0x8043)`,
///   `li r0,1`, `stb r0,0xB8F(r3)`, `stw r4,0xB50(r3)`.
///
/// # Arguments
/// * `screen` - live screen whose `+0x74` view receives the reject descriptor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either stores the pending `+0x78` choice into the voice-state object at
/// `0x8042A2D8` (`+0xB8F = 1`, `+0xB50 = choice`) or pushes descriptor
/// `0x80833820`.
///
/// # Safety
/// The globals `0x8042A040`, `0x80429FB8`, `0x8042A2D8` and the screen must be
/// live.
///
/// # Confidence
/// high - the two globals, the `+0x78` load and both branches are literal.
pub unsafe fn fn_807ab9d0(screen: usize) {
    if abi_call1!(0x800E_0450, platform::read_u32(0x8042_A040)) != 0 {
        return;
    }
    let choice = platform::read_u32(platform::read_u32(0x8042_9FB8) as usize + 0x78);
    if choice == 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3820));
    } else {
        let state = platform::read_u32(0x8042_A2D8) as usize;
        platform::write_u8(state + 0xB8F, 1);
        platform::write_u32(state + 0xB50, choice);
    }
}

/// Runs the per-player ghost release pass.
///
/// # Original
/// - Ghidra: `FUN_807ab590` at `0x807AB590` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab590_FUN_807ab590.c`
/// - Raw words: `lwz r0,-0x6080(0x8043)` (`0x80429F80`) + `rlwinm rc r0,r0,0,27,27`
///   (`& 0x10`); the four-trip loop with `lwz r0,0(r29)` / `stwx r30,r31,r0`
///   and `rlwinm r0,r0,2,0,29`; `lwz 0xC0(r28)` + `lwz 0x128` + `lwz 4`;
///   `lwz 0x17C(r3)` with the `0x100`/`0x200` `rlwinm rc` guards and the
///   `lwz 0x44(vtbl)` / `lwz 0x4C(vtbl)` + `bcctr`; the `0x80354E80` bit-0
///   clear; `bl 0x8019BA20(*(0x8042A4A8), 2)`.
///
/// # Arguments
/// * `this` - owner whose four `+0xC0` entries hold the per-player link objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears four `0x80354E70` slots, dispatches vtable slots `+0x44`/`+0x4C` on
/// the flagged objects, clears bit 0 of the four `0x80354E80` words, and posts
/// event `2` to `0x8042A4A8`.
///
/// # Safety
/// `this`, its four `+0xC0` links and the three `0x80354E60` tables must be
/// readable/writable; every dispatched slot must be valid.
///
/// # Confidence
/// high - both flag masks, the four-trip loop, the two vtable slots and the
/// bit-0 clear were checked against the raw words; the `+0x128`/`+4` hop is
/// literal.
pub unsafe fn fn_807ab590(this: usize) {
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        for i in 0..4usize {
            let slot = platform::read_u32(0x8035_4E60 + i * 4) as usize;
            platform::write_u32(0x8035_4E70 + slot * 4, 0);

            let link = platform::read_u32(this + 0xC0 + i * 4) as usize;
            let holder = platform::read_u32(link + 0x128) as usize;
            let node = platform::read_u32(holder + 4) as usize;
            if platform::read_u32(node + 0x17C) & 0x100 != 0 {
                vmethod0(node, 0x44);
            }
            let link = platform::read_u32(this + 0xC0 + i * 4) as usize;
            let holder = platform::read_u32(link + 0x128) as usize;
            let node = platform::read_u32(holder + 4) as usize;
            if platform::read_u32(node + 0x17C) & 0x200 != 0 {
                vmethod0(node, 0x4C);
            }

            let flags = platform::read_u32(0x8035_4E80 + slot * 4);
            if flags & 1 != 0 {
                platform::write_u32(0x8035_4E80 + slot * 4, flags & 0xFFFF_FFFE);
            }
        }
    }
    abi_call2!(0x8019_BA20, platform::read_u32(0x8042_A4A8), 2);
}
