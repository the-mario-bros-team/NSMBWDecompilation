//! `daLiftDownOn_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor, DaLiftDownOn, FBase};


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
/// are explicit. The class name is `// inferred:` from [`load_lift_down_on_model_806c9100`].
pub unsafe fn class_init_806c9080() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4F0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        let lift = DaLiftDownOn::at(object);
        platform::write_u32(object + DaLiftDownOn::OFFSET_VPTR, 0x8030_7910);
        abi_call1!(0x8007_F7A0, lift.bg_ctr().addr);
        platform::write_u32(object + DaLiftDownOn::OFFSET_VPTR, crate::platform::rel(0x807F_9700));
        abi_call1!(0x8006_9020, lift.heap_allocator_addr());
        lift.set_res_file(0);
        abi_call1!(0x8016_A2F0, lift.model_addr());
    }
    object
}

/// Loads the `g3d/lift_zen_yogan_down` BRRES and creates the model from the
/// ResMdl the caller names.
///
/// # Original
/// `FUN_806C9100`, `0x806C9100`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9100_FUN_806c9100.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor (heap allocator, resource file and model).
/// * `name` - ResMdl name (`lift_zen_yogan_down_S`/`_M`/`_L`), passed by
///   [`init_lift_down_on_variant_806c91b0`] from the table at `0x807CB188`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Makes the heap (`dHeapAllocator_c::createFrmHeap`), opens the BRRES
/// (`dRes_c::getRes`), gets the ResMdl, creates the model
/// (`m3d::smdl_c::create`), sets its soft light and trims the heap
/// (`adjustFrmHeap`).
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - the three strings and every call are explicit.
pub unsafe fn load_lift_down_on_model_806c9100(actor: usize, name: u32) {
    let lift = DaLiftDownOn::at(actor);
    abi_call5!(
        0x8006_90C0,
        lift.heap_allocator_addr(),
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
    lift.set_res_file(resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaLiftDownOn::OFFSET_RES_FILE, name)]);
    abi_call6!(
        0x8016_A3A0,
        lift.model_addr(),
        binding.as_mut_ptr() as u32,
        lift.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, lift.model_addr());
    abi_call1!(0x8006_90E0, lift.heap_allocator_addr());
}

/// Initialises the `lift_zen_yogan_down` variant, bounds and first position.
///
/// # Original
/// `FUN_806C91B0`, `0x806C91B0`, 376 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c91b0_FUN_806c91b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; variant bits `params & 3`, and its layer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the scale to `1.0`, loads the variant model through
/// [`load_lift_down_on_model_806c9100`], writes the visible offset (96, -56) and size (192, 176),
/// sets the centre offset (8 * s, -72, 0), builds the seven-word probe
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
pub unsafe fn init_lift_down_on_variant_806c91b0(actor: usize) {
    // Single-precision constants at 0x807CB1A0..0x807CB1C8 in the data
    // section: 1.0, 16.0, 96.0, -96.0, 192.0, -192.0, 8.0, -8.0, 0.0, 0.0
    // and the 2^52 bias used by the integer-to-double conversion.
    let lift = DaLiftDownOn::at(actor);
    let scale_vec = DBaseActor::at(actor).scale();
    let mut variant = FBase::at(actor).params() & 3;
    scale_vec.set_x(1.0);
    scale_vec.set_y(1.0);
    scale_vec.set_z(1.0);
    if variant > 2 {
        variant = 0;
    }

    // 8-byte variant records: { ResMdl name pointer, size-class byte }.
    let name = crate::game::layouts::Rel807CB188Record::at(crate::platform::rel(0x807C_B188)).entry(variant as usize);
    crate::platform::in_frame(crate::platform::rel(0x806C_9100u32), || load_lift_down_on_model_806c9100(actor, name));
    let scale = crate::game::layouts::Rel807CB18CRecord::at(crate::platform::rel(0x807C_B18C)).entry(variant as usize) as f64;

    let visible_offset = DActor::at(actor).visible_offset();
    visible_offset.set_x(96.0);
    visible_offset.set_y(-56.0);
    let visible_size = DActor::at(actor).visible_size();
    visible_size.set_x(192.0);
    visible_size.set_y(176.0);
    let center_offset = DBaseActor::at(actor).center_offset();
    center_offset.set_x((8.0 * scale) as f32);
    center_offset.set_y(-72.0);
    center_offset.set_z(0.0);

    // Seven-word probe: four floats (0, 0, 16 * class, -144) followed by the
    // three handler pointers that 0x800454C0 stores at +0x10..+0x18.
    let mut probe = crate::platform::GuestLocal::new( [0u32; 7]);
    probe[2] = ((16.0 * scale) as f32).to_bits();
    probe[3] = (-144.0f32).to_bits();
    abi_call1!(0x8004_54C0, probe.as_mut_ptr() as u32);

    let mut target = crate::platform::GuestLocal::new( [
        scale_vec.x().to_bits(),
        scale_vec.y().to_bits(),
        scale_vec.z().to_bits(),
    ]);
    abi_call6!(
        0x8007_FB10,
        lift.bg_ctr().addr,
        actor,
        probe.as_mut_ptr() as u32,
        3,
        DActor::at(actor).layer() as u32,
        target.as_mut_ptr() as u32
    );
    abi_call1!(0x8004_54F0, actor);
    abi_call1!(0x8007_F900, lift.bg_ctr().addr);
    abi_call1!(0x8004_2B40, actor);
}
