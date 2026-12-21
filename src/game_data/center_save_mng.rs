//! `dCenterSaveMng_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8008DCF0 / 0x8008DDB0
// ---------------------------------------------------------------------------

/// Frees every entry of the position-keyed spatial list.
///
/// Walks the list at [`G_SPATIAL_LIST`] through the `+4` next links, unlinks
/// each node through [`LIST_REMOVE`], and frees the node's self-pointer at
/// `+8` with [`DELETE_ONE`]. The loop never writes the head slot directly;
/// [`LIST_REMOVE`] does that.
///
/// # Original
/// - Ghidra: `FUN_8008dcf0` at `0x8008DCF0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008dcf0_FUN_8008dcf0.c`
/// - observed: `iVar1 = *(r13-0x5808); while (iVar1 != 0) { iVar2 = [iVar1+8];
///   iVar1 = [iVar1+4]; if (iVar2 != 0) { FUN_80160f60(r13-0x5808,iVar2);
///   FUN_802b9280(iVar2); } }`.
///
/// # Side effects
/// Unlinks and frees every 0x1C-byte node.
///
/// # Safety
/// The list must be well formed and every node's `+8` must be its own
/// allocation (the writer stores the node pointer there).
///
/// # Confidence
/// high - the traversal and both calls are observed; the node layout is
/// confirmed by the writer in [`spatial_entry_store`].
pub unsafe fn spatial_list_release() {
    let mut node = read_u32(G_SPATIAL_LIST) as usize;
    while node != 0 {
        let payload = read_u32(node + 8) as usize;
        node = read_u32(node + 4) as usize;
        if payload != 0 {
            platform::call2(LIST_REMOVE, G_SPATIAL_LIST as u32, payload as u32);
            platform::call1(DELETE_ONE, payload as u32);
        }
    }
}

/// Inserts or updates one position-keyed list entry.
///
/// The list is searched for an entry whose `x` (`+0xC`), `y` (`+0x10`) and key
/// byte (`+0x1A`) all match. A match updates the `u16` value at `+0x18`.
/// Otherwise a 0x1C-byte node is allocated, initialised with null previous/next
/// links and a self-pointer at `+8`, appended through [`LIST_APPEND`], and
/// filled with `x`, `y`, `z`, the key byte and the value.
///
/// # Original
/// - Ghidra: `FUN_8008ddb0` at `0x8008DDB0` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008ddb0_FUN_8008ddb0.c`
/// - observed: the comparison is exact float equality on `param_2[0]`/`[1]`
///   against `+0xC`/`+0x10` plus the byte at `+0x1A`; the insert path calls
///   `FUN_802b9210(0x1c)`, `FUN_80160fe0(r13-0x5808,node)`, then stores
///   `param_2[0..2]` at `+0xC/+0x10/+0x14`, the key at `+0x1A`, and the value
///   at `+0x18`.
///
/// # Arguments
/// - `_unused`: the original's first argument is never read; kept so the call
///   shape matches.
/// - `position`: address of three `f32` values (`x`, `y`, `z`).
/// - `key`: key byte stored at `+0x1A` (only the low byte is used).
/// - `value`: `u16` stored at `+0x18`.
///
/// # Side effects
/// May allocate one 0x1C-byte node and link it into [`G_SPATIAL_LIST`]; always
/// writes the value on a match.
///
/// # Safety
/// `position` must be readable for 12 bytes; the list must be well formed.
///
/// # Confidence
/// high - all fields and the exact-equality comparisons are observed. What the
/// list is used for is unknown; the name describes its layout only.
pub unsafe fn spatial_entry_store(_unused: u32, position: usize, key: u32, value: u16) {
    let mut found = false;
    let mut node = read_u32(G_SPATIAL_LIST) as usize;
    loop {
        if node == 0 {
            break;
        }
        let entry = read_u32(node + 8) as usize;
        node = read_u32(node + 4) as usize;
        if read_f32(position) == read_f32(entry + 0xc)
            && read_f32(position + 4) == read_f32(entry + 0x10)
            && key == read_u8(entry + 0x1a) as u32
        {
            write_u16(entry + 0x18, value);
            found = true;
            break;
        }
    }
    if !found {
        let entry = platform::call1(NEW_DEFAULT, 0x1c) as usize;
        if entry != 0 {
            write_u32(entry, 0);
            write_u32(entry + 4, 0);
            write_u32(entry + 8, entry as u32);
            platform::call2(LIST_APPEND, G_SPATIAL_LIST as u32, entry as u32);
            write_u32(entry + 0xc, read_u32(position));
            write_u32(entry + 0x10, read_u32(position + 4));
            write_u32(entry + 0x14, read_u32(position + 8));
            write_u8(entry + 0x1a, key as u8);
            write_u16(entry + 0x18, value);
        }
    }
}
