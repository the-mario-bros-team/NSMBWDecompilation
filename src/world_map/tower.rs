//! `daWmTower_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobTower` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785830` at `0x80785830` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785830_FUN_80785830.c`
///
/// # Arguments
/// * `actor` - writable `cobTower` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, stores `-1` at `+0x184`, installs vtable
/// `0x80818CE0`, initialises the model setup at `+0x188` and the model
/// interface at `+0x1A4`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn fn_80785830(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8CE0));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}


/// Registers an unnamed class object.
///
/// # Original
/// `FUN_80785BB0`, `0x80785BB0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80785bb0_FUN_80785bb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80818C9C..0x80818CB0` and `0x80832C5C`; calls [`fn_80600160`]
/// with node `0x80832C50`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn fn_80785bb0() {
    platform::write_u32(crate::platform::rel(0x8081_8C9C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_8CA8), platform::read_u32(crate::platform::rel(0x807C_F924)));
    platform::write_u32(crate::platform::rel(0x8081_8CAC), platform::read_u32(crate::platform::rel(0x807C_F928)));
    platform::write_u32(crate::platform::rel(0x8081_8CB0), platform::read_u32(crate::platform::rel(0x807C_F92C)));
    fn_80600160(0, crate::platform::rel(0x8078_5C40), crate::platform::rel(0x8083_2C50));
    platform::write_u32(crate::platform::rel(0x8083_2C5C), platform::read_u32(0x8042_CF84));
}

/// Loads `g3d/model.brres` and binds the `cobTower` pane.
///
/// # Original
/// - Ghidra: `FUN_80785a50` at `0x80785A50` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785a50_FUN_80785a50.c`
///
/// # Arguments
/// * `actor` - object built by [`fn_80785830`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens/closes the archive, stores the resource at `+0x1A4`, binds the pane
/// and starts the model animation.
///
/// # Safety
/// `actor` must be live with `+0x188`/`+0x1A4` initialised.
///
/// # Confidence
/// high - both resource strings and every offset are literal.
pub unsafe fn fn_80785a50(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8CC0u32), // observed: "g3d/model.brres"
        crate::platform::rel(0x8081_8CD0u32)  // observed: "cobTower"
    ));
    let pane = abi_call2!(
        0x8023_9E30,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(0x8081_8CD0u32)
    );
    let mut root = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1A4,
        (root.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, actor + 0x1A4);
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Copies the `cobTower` transform into its model object.
///
/// # Original
/// - Ghidra: `FUN_80785b00` at `0x80785B00` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785b00_FUN_80785b00.c`
///
/// # Arguments
/// * `actor` - object whose `+0x100..+0x104` rotation is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `actor + 0x1A4`.
///
/// # Safety
/// `actor` must be live and its `+0x1A4` model interface must be initialised.
///
/// # Confidence
/// medium - the rotation copies are literal; the `0x8016xxxx` callees are
/// identified by argument shape only.
pub unsafe fn fn_80785b00(actor: usize) {
    let mut rot_x = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    let mut rot_y = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    let mut rot_z = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        (rot_x.as_mut_ptr() as *mut u16) as u32,
        (rot_y.as_mut_ptr() as *mut u16) as u32,
        (rot_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, actor + 0x1A4, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A4, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A4, 0);
}
