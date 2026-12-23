//! `NonUniqueFumiCheck_c`: 1 function.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// `operator delete`-shaped release: frees `ptr` when it is non-null and
/// `size > 0`, then returns `ptr`.
///
/// # Original
/// - Ghidra: `FUN_8003c010` at `0x8003C010` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c010_FUN_8003c010.c`
/// - observed: the `blr` is at `0x8003C04C`, so the real extent is `0x3C`
///   (60 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: byte-identical to `FUN_8015F800` at `0x8015F800` (already
///   translated in this module as [`s_f_state_virtual_id_da_en_jimen_pakkun_base_destruct`]'s callee), which the
///   neighbouring release wrappers use; only the address differs.
///
/// # Arguments
/// - `ptr`: the block to release; returned unchanged.
/// - `size`: only a positive size triggers the free.
///
/// # Returns
/// `ptr`, always.
///
/// # Safety
/// `ptr` must be a block obtained from the matching allocator, or null.
///
/// # Confidence
/// high - both guards, the free call and the returned `r3` are literal.
pub unsafe fn non_unique_fumi_check_destruct(ptr: usize, size: i32) -> usize {
    if ptr != 0 && size > 0 {
        platform::call1(FN_802B9280, p32(ptr));
    }
    ptr
}
