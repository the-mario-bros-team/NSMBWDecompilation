//! `daLiftDownOn_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates and constructs the `lift_zen_yogan_down` actor (`0x4F0` bytes).
///
/// # Original
/// `FUN_806C9080`, `0x806C9080`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9080_FUN_806c9080.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806C9080(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x4F0`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, stores the temporary vtable
/// `0x80307910` and then `0x807F9700`, constructs the `+0x3DC` callback block
/// and the `+0x4C0` model accessor, clears the resource word `+0x4DC` and
/// constructs the `+0x4E0` part object.
///
/// # Safety
/// The heap allocator at `0x801628C0` and the main.dol constructors must be
/// available.
///
/// # Confidence
/// high - the allocation size, both vtable stores and every constructor call
/// are explicit. The class name is `// inferred:` from [`fn_806c9100`].
pub unsafe fn fn_806c9080() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4F0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, 0x8030_7910);
        abi_call1!(0x8007_F7A0, object + 0x3DC);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807F_9700));
        abi_call1!(0x8006_9020, object + 0x4C0);
        platform::write_u32(object + 0x4DC, 0);
        abi_call1!(0x8016_A2F0, object + 0x4E0);
    }
    object
}

/// Loads the `g3d/lift_zen_yogan_down` BRRES and binds the pane named by the
/// caller.
///
/// # Original
/// `FUN_806C9100`, `0x806C9100`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9100_FUN_806c9100.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x4C0`, resource `+0x4DC`, part
///   `+0x4E0`.
/// * `name` - pane name (`lift_zen_yogan_down_S`/`_M`/`_L`), passed by
///   [`fn_806c91b0`] from the table at `0x807CB188`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES through `0x800DF180`, resolves the pane with `0x80239E30`,
/// binds it with `0x8016A3A0`, runs `0x80064BF0` on the part and releases the
/// accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - the three strings and every call are explicit.
pub unsafe fn fn_806c9100(actor: usize, name: u32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x4C0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_96ECu32),
        crate::platform::rel(0x807F_96CCu32)
    );
    platform::write_u32(actor + 0x4DC, resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + 0x4DC, name)]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x4E0,
        binding.as_mut_ptr() as u32,
        actor + 0x4C0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x4E0);
    abi_call1!(0x8006_90E0, actor + 0x4C0);
}

/// Initialises the `lift_zen_yogan_down` variant, bounds and first position.
///
/// # Original
/// `FUN_806C91B0`, `0x806C91B0`, 376 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c91b0_FUN_806c91b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; variant bits `+0x04 & 3`, mode byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `+0xDC..+0xE4` with `1.0`, loads the variant pane through
/// [`fn_806c9100`], writes the four bound constants at `+0x318..+0x324`, the
/// scaled extents at `+0xD0`/`+0xD4`/`+0xD8`, builds the seven-word probe
/// (`0, 0, 16 * class, -144`, then three handler pointers installed by
/// `0x800454C0` at `+0x10..+0x18`) and registers it with `0x8007FB10`, then
/// runs `0x800454F0`, `0x8007F900` and `0x80042B40`.
///
/// # Safety
/// `actor` must be live and its vtable valid.
///
/// # Confidence
/// medium - all stores and calls are explicit, but `0x800454C0` and
/// `0x8007FB10` have no recovered prototype and the C renders the two
/// integer-to-double conversions through `CONCAT44`.
pub unsafe fn fn_806c91b0(actor: usize) {
    // Single-precision constants at 0x807CB1A0..0x807CB1C8 in the data
    // section: 1.0, 16.0, 96.0, -96.0, 192.0, -192.0, 8.0, -8.0, 0.0, 0.0
    // and the 2^52 bias used by the integer-to-double conversion.
    let mut variant = platform::read_u32(actor + 4) & 3;
    platform::write_f32(actor + 0xDC, 1.0);
    platform::write_f32(actor + 0xE0, 1.0);
    platform::write_f32(actor + 0xE4, 1.0);
    if variant > 2 {
        variant = 0;
    }

    // 8-byte variant records: { pane name pointer, size-class byte }.
    let name = platform::read_u32(crate::platform::rel(0x807C_B188) + variant as usize * 8);
    crate::platform::in_frame(crate::platform::rel(0x806C_9100u32), || fn_806c9100(actor, name));
    let scale = platform::read_u8(crate::platform::rel(0x807C_B18C) + variant as usize * 8) as f64;

    platform::write_f32(actor + 0x320, 96.0);
    platform::write_f32(actor + 0x324, -96.0);
    platform::write_f32(actor + 0x318, 192.0);
    platform::write_f32(actor + 0x31C, -192.0);
    platform::write_f32(actor + 0xD0, (8.0 * scale) as f32);
    platform::write_f32(actor + 0xD4, -72.0);
    platform::write_f32(actor + 0xD8, 0.0);

    // Seven-word probe: four floats (0, 0, 16 * class, -144) followed by the
    // three handler pointers that 0x800454C0 stores at +0x10..+0x18.
    let mut probe = crate::platform::GuestLocal::new( [0u32; 7]);
    probe[2] = ((16.0 * scale) as f32).to_bits();
    probe[3] = (-144.0f32).to_bits();
    abi_call1!(0x8004_54C0, probe.as_mut_ptr() as u32);

    let mut target = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xDC),
        platform::read_u32(actor + 0xE0),
        platform::read_u32(actor + 0xE4),
    ]);
    abi_call6!(
        0x8007_FB10,
        actor + 0x3DC,
        actor,
        probe.as_mut_ptr() as u32,
        3,
        platform::read_u8(actor + 0x38F) as u32,
        target.as_mut_ptr() as u32
    );
    abi_call1!(0x8004_54F0, actor);
    abi_call1!(0x8007_F900, actor + 0x3DC);
    abi_call1!(0x8004_2B40, actor);
}
