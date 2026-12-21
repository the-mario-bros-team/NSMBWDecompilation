//! `daWmSinkShip_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `+0x184`-family class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807794a0` at `0x807794A0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807794a0_FUN_807794a0.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the actor base constructor `0x800F5FD0`, writes `-1` at `+0x184`,
/// installs vtable `0x8081_7DE0` at `+0x60`, initialises the model interface at
/// `+0x188` and the animation object at `+0x1A4`.
///
/// # Safety
/// `actor` must be aligned and at least `0x1A8` bytes large.
///
/// # Confidence
/// high - base constructor, both stores, the vtable literal and the two member
/// constructors are all explicit.
pub unsafe fn fn_807794a0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; Ghidra drops
    // its `this`, which is still `r3` at the call site.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_7DE0));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    actor
}


/// Loads the `cobSunkenShip` model for a world-map sand pillar.
///
/// Creates the resource accessor at `+0x188`, loads
/// `g3d/model.brres` and binds the `cobSunkenShip` resource into the model
/// adapter at `+0x1A4`, then releases the temporary accessor.
///
/// # Original
/// `FUN_807796C0`, `0x807796C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/807796c0_FUN_807796c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daWmSandPillar_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the accessor/model binding, writes `+0x1A4`, and calls
/// `0x800F2A20`/`0x800690E0`.
///
/// # Safety
/// `actor` must be live and the archive/resource system initialised.
///
/// # Confidence
/// medium - the calls and strings are explicit; the class name is
/// `// inferred:` from the adjacent `daWmSandPillar_c` state table.
pub unsafe fn fn_807796c0(actor: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is a
    // main.dol allocator/arena handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads the BRRES whose archive path is 0x80817DC0.
    let mut binding = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_7DD0u32),
        crate::platform::rel(0x8081_7DC0u32),
    )]);
    let mut model_name = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_9E30,
        (binding.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(0x8081_7DD0u32),
    ));
    // unknown: 0x8016A3A0 constructs one model-part adapter (0x20 = animation).
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1A4,
        (model_name.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, actor + 0x1A4);
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Registers an unnamed class object.
///
/// # Original
/// `FUN_80779820`, `0x80779820`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80779820_FUN_80779820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80817D9C..0x80817DB0` and `0x80832B9C`; calls [`fn_80600160`]
/// with node `0x80832B90`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn fn_80779820() {
    platform::write_u32(crate::platform::rel(0x8081_7D9C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_7DA8), platform::read_u32(crate::platform::rel(0x807C_F59C)));
    platform::write_u32(crate::platform::rel(0x8081_7DAC), platform::read_u32(crate::platform::rel(0x807C_F5A0)));
    platform::write_u32(crate::platform::rel(0x8081_7DB0), platform::read_u32(crate::platform::rel(0x807C_F5A4)));
    fn_80600160(0, crate::platform::rel(0x8077_98B0), crate::platform::rel(0x8083_2B90));
    platform::write_u32(crate::platform::rel(0x8083_2B9C), platform::read_u32(0x8042_CF84));
}

/// Rebuilds the actor matrix and binds it to the `+0x1A4` holder.
///
/// # Original
/// - Ghidra: `FUN_80779770` at `0x80779770` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779770_FUN_80779770.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, holder `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform, applies the three rotations, copies the transform and
/// `+0xDC` node into the `+0x1A4` holder and enables its draw adapter.
///
/// # Safety
/// `this` must be live and the holder at `+0x1A4` initialised.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`fn_80777d20`] with the holder base
/// changed to `+0x1A4`.
pub unsafe fn fn_80779770(this: usize) {
    let x = platform::read_f32(this + 0xAC);
    let y = platform::read_f32(this + 0xB0);
    let z = platform::read_f32(this + 0xB4);
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(this + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(this + 0x104));

    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + 0x7C) as u32);

    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + 0x1A4, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A4, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A4, 0);
}
