//! `dScRestartCrsin_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the minimal screen object with vtable `0x8081FD78`.
///
/// # Original
/// - Ghidra: `FUN_807b6320` at `0x807b6320` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6320_FUN_807b6320.c`
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800E19B0` and stores `0x8081FD78` at `+0x60`.
///
/// # Safety
/// `actor` must point to at least `0x64` writable bytes.
///
/// # Confidence
/// high - one call and one literal store; the class identity is `// unknown:`.
pub unsafe fn fn_807b6320(actor: usize) -> usize {
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_FD78));
    actor
}


/// Enables the two objects that belong to the active screen mode.
///
/// # Original
/// - Ghidra: `FUN_807b65c0` at `0x807b65c0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b65c0_FUN_807b65c0.c`
///
/// # Arguments
/// * `actor` - the screen object; its vtable is at `+0`.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// When the byte at `+0xD0` is `0x13` or `0x15`, or the byte at `+0xD1` is
/// `0`, `1`, `3` or `4`, calls vtable slot `+0x20` twice with `(actor, 6, 1)`
/// and `(actor, 7, 1)`.
///
/// # Safety
/// `actor` must be a live object with a valid vtable and at least `0xD2` bytes.
///
/// # Confidence
/// medium - the two byte tests, the mask and both virtual calls are literal; the
/// parameter roles (`6`/`7` = object ids, `1` = visible) are `// inferred:`.
pub unsafe fn fn_807b65c0(actor: usize) -> u32 {
    let mode = platform::read_u8(actor + 0xD1);
    let state = platform::read_u8(actor + 0xD0);
    if state == 0x13 || state == 0x15 || mode == 0 || mode == 1 || mode == 3 || mode == 4 {
        let vtable = ptr_at(actor);
        abi_call3!(ptr_at(vtable + 0x20), actor, 6, 1);
        abi_call3!(ptr_at(vtable + 0x20), actor, 7, 1);
    }
    0
}

/// Disables the two objects that belong to the active screen mode.
///
/// # Original
/// - Ghidra: `FUN_807b6660` at `0x807b6660` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6660_FUN_807b6660.c`
///
/// # Arguments
/// * `actor` - the screen object; its vtable is at `+0`.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// With the same guards as [`fn_807b65c0`], calls vtable slot `+0x20` twice
/// with `(actor, 6, 0)` and `(actor, 7, 0)`.
///
/// # Safety
/// `actor` must be a live object with a valid vtable and at least `0xD2` bytes.
///
/// # Confidence
/// medium - identical guards to [`fn_807b65c0`]; only the second virtual
/// argument differs, and the `0`/`1` role is `// inferred:`.
pub unsafe fn fn_807b6660(actor: usize) -> u32 {
    let mode = platform::read_u8(actor + 0xD1);
    let state = platform::read_u8(actor + 0xD0);
    if state == 0x13 || state == 0x15 || mode == 0 || mode == 1 || mode == 3 || mode == 4 {
        let vtable = ptr_at(actor);
        abi_call3!(ptr_at(vtable + 0x20), actor, 6, 0);
        abi_call3!(ptr_at(vtable + 0x20), actor, 7, 0);
    }
    0
}

/// Opens a named object archive when it exists.
///
/// # Original
/// - Ghidra: `FUN_807b6d60` at `0x807b6d60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6d60_FUN_807b6d60.c`
///
/// # Arguments
/// * `name` - object name, formatted into the archive path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats a 0x24-byte path with `0x802E17DC(buffer, 0x8081FE60, name)`; when
/// `0x8016B410(path)` reports the archive exists, calls `0x80101E20(name)`.
///
/// # Safety
/// `name` must be a NUL-terminated string valid for the formatter.
///
/// # Confidence
/// medium - the format pointer is literal but offset by one from the export's
/// symbol `s_hObject__s_arc_8081fe5f`, so the text is read at `0x8081FE60`
/// (`// observed:` the export's `+ 1`); the archive-exists role of `0x8016B410`
/// is `// inferred:` from [`fn_807b29a0`], which uses it the same way.
pub unsafe fn fn_807b6d60(name: usize) {
    let mut path = crate::platform::GuestLocal::new( [0u32; 9]); // observed: the export reserves 0x24 bytes.
    abi_call3!(0x802E_17DC, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_FE60u32), name);
    if abi_call1!(0x8016_B410, path.as_ptr() as u32) != 0 {
        abi_call1!(0x8010_1E20, name);
    }
}

/// Spawns the child records of a player/course row and fills the handle block.
///
/// Calls `0x807B87F0`, plays cue `699` for modes 2/3, stores the `0x2CD` handle
/// in `0x8042A1F0`, and then assigns the `+0x11E8..+0x1204` handles from the
/// `0x80162B00` records `0x2C0`, `0x2D7`, `0x2D8`, `0x2D9`, `0x2DA`, ten
/// `0x2DB`, `0x2DC`, `0x2DD`, `0x2DE`, `0x2E7` and `0x2E8`.
///
/// # Original
/// - Ghidra: `FUN_807b7080` at `0x807B7080` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7080_FUN_807b7080.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`), which the translate had already
///   dropped. The prologue `bl` returns no value; `mr r31,r3` is the incoming
///   owner.
/// - Corrected: the epilogue is `li r3,1` before the restore, so the routine
///   returns `1`.
///
/// # Arguments
/// * `this` - the board owner, incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the global handle `0x8042A1F0`, the `+0x11E8..+0x1204` handle block
/// and the ten `+0xB4..+0xD8` slots of the `0x2D9` record; plays cue `699`.
///
/// # Safety
/// `this` must be live and the `0x80162B00` record
/// ids must exist. The `0x80315B9D`/`0x8042A21F` mode bytes decide which optional
/// records are spawned.
///
/// # Confidence
/// medium - every record id, store offset and global is literal; `0x807B87F0`
/// is unclaimed and is called by address.
pub unsafe fn fn_807b7080(this: usize) -> u32 {
    platform::call1(crate::platform::rel(0x807B_87F0), this as u32);

    let mode = platform::read_u32(0x8042_A204);
    if mode.wrapping_sub(2) < 2 {
        abi_call4!(0x8006_C6B0, 699, this, 0, 0);
    }

    let primary = abi_call4!(0x8016_2B00, 0x2CD, this, 0, 0);
    platform::write_u32(0x8042_A1F0, primary);
    let handle = abi_call4!(0x8016_2B00, 0x2C0, this, 0, 0);
    platform::write_u32(this + 0x1204, handle);
    platform::write_u32(primary as usize + 0xAC, handle);
    platform::write_u32(this + 0x11F4, 0);

    if platform::read_u32(0x8042_A220) == 0 {
        platform::write_u32(this + 0x11E8, 0);
        platform::write_u32(this + 0x11EC, 0);
    } else {
        let value = abi_call4!(0x8016_2B00, 0x2D7, this, 0, 0);
        platform::write_u32(this + 0x11E8, value);
        let value = abi_call4!(0x8016_2B00, 0x2D8, this, 0, 0);
        platform::write_u32(this + 0x11EC, value);
        let value = abi_call4!(0x8016_2B00, 0x2DE, this, 0, 0);
        platform::write_u32(this + 0x11F4, value);
    }

    if platform::read_u8(0x8031_5B9D) == 0x28 {
        let record = abi_call4!(0x8016_2B00, 0x2D9, this, 0, 0) as usize;
        platform::write_u32(this + 0x11F0, record as u32);
        let value = abi_call4!(0x8016_2B00, 0x2DA, this, 0, 0);
        platform::write_u32(record + 0xB0, value);
        for index in 0..10usize {
            let value = abi_call4!(0x8016_2B00, 0x2DB, this, 0, 0);
            platform::write_u32(record + 0xB4 + index * 4, value);
        }
        let value = abi_call4!(0x8016_2B00, 0x2DC, this, 0, 0);
        platform::write_u32(record + 0xDC, value);
        platform::write_u32(record + 0xE0, handle);
        let value = abi_call4!(0x8016_2B00, 0x2DE, this, 0, 0);
        platform::write_u32(this + 0x11F4, value);
    } else {
        platform::write_u32(this + 0x11F0, 0);
    }

    if mode == 4 {
        let value = abi_call4!(0x8016_2B00, 0x2DD, this, 0, 0);
        platform::write_u32(this + 0x11F8, value);
    } else {
        platform::write_u32(this + 0x11F8, 0);
    }

    if platform::read_u8(0x8042_A21F) == 0 {
        platform::write_u32(this + 0x11FC, 0);
        platform::write_u32(this + 0x1200, 0);
    } else {
        let value = abi_call4!(0x8016_2B00, 0x2E7, this, 0, 0);
        platform::write_u32(this + 0x11FC, value);
        let value = abi_call4!(0x8016_2B00, 0x2E8, this, 0, 0);
        platform::write_u32(this + 0x1200, value);
    }
    1
}
