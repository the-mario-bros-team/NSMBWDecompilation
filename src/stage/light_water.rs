//! `daLightWater_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DaLightWater};
use crate::game::bases::*;


/// Dispatches virtual slot `+0x14` on the two embedded objects `+0x430` and
/// `+0x45C`.
///
/// # Original
/// - Ghidra: `FUN_8073b240` at `0x8073_B240` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b240_FUN_8073b240.c`
///
/// # Arguments
/// * `this` - object with interface sub-objects at `+0x430` and `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `*(*(this+0x430) + 0x14)(this+0x430)` and the same for `+0x45C`.
///
/// # Safety
/// Both embedded vtables must contain a valid `+0x14` slot.
///
/// # Confidence
/// high - the two `lwz r12,0x430/0x45C` + `lwz r12,0x14` dispatches and their
/// receiver-adjusted `addi` arguments are literal.
pub unsafe fn da_light_water_execute_state_wait(this: usize) {
    vmethod0(this + DaLightWater::OFFSET_UNK_430, 0x14);
    vmethod0(this + DaLightWater::OFFSET_UNK_45C, 0x14);
}


/// Runs the generic name/state destructor and optionally releases the object.
///
/// # Original
/// - Ghidra: `FUN_8073b440` at `0x8073_B440` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b440_FUN_8073b440.c`
///
/// # Arguments
/// * `this` - object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` for any non-null object and `0x802B9280(this)`
/// when `free > 0`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the null test, the `free > 0` guard (`cmpi cr0,r31,0` + `bge` over the
/// release call) and both calls are explicit.
pub unsafe fn light_water_destroy_name_state(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys an object with five inline sub-objects and optionally frees it.
///
/// Tears down the two `0x8016A780` blocks at `+0x488` and `+0x3D0`, the
/// `0x80165E70` block at `+0x45C`, the `0x801676A0` block at `+0x430`, and the
/// `0x80169D20` block at `+0x3F0`, all with `-1`; then runs the base destructor
/// `0x800671B0(object, 0)` and, for `free > 0`, `0x80162920(object)`.
///
/// # Original
/// - Ghidra: `FUN_8073b290` at `0x8073B290` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8073b290_FUN_8073b290.c`
///
/// # Arguments
/// * `object` - zero or a live instance of this class.
/// * `free` - deleting-destructor flag; only a positive value frees.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Runs five sub-object destructors, the base destructor, and possibly the
/// allocator release.
///
/// # Safety
/// `object` must be zero or fully constructed, and every teardown helper must
/// be initialised.
///
/// # Confidence
/// high - the null guard, all five sub-object offsets, the base destructor and
/// the `free > 0` test are explicit; the class name is `// unknown:`.
pub unsafe fn light_water_destroy_inline_subobjects(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_A780, object + DaLightWater::OFFSET_UNK_488, 0xFFFF_FFFF);
        abi_call2!(0x8016_5E70, object + DaLightWater::OFFSET_UNK_45C, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, object + DaLightWater::OFFSET_UNK_430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + DaLightWater::OFFSET_UNK_3F0, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, object + DaLightWater::OFFSET_UNK_3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073b560` at `0x8073B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b560_FUN_8073b560.c`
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
/// - Ghidra: `FUN_8073b560` at `0x8073B560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b560_FUN_8073b560.c`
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
pub unsafe fn call_interface_slot_18_8073b560(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073b590` at `0x8073B590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b590_FUN_8073b590.c`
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
/// - Ghidra: `FUN_8073b590` at `0x8073B590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b590_FUN_8073b590.c`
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
pub unsafe fn call_interface_slot_24_8073b590(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/shinkai_light.brres` with model, torch clip and effect pane.
///
/// # Original
/// `FUN_8073B020`, `0x8073B020`, 400 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073b020_FUN_8073b020.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - deep-sea light object; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`, effect pane `+0x430`, torch clip `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the six-argument accessor `0x8016A7F0`, binds `shinkai_light` at
/// priority `0x32C`, looks up a `shinkai_light` clip with `0x8023A190` and
/// attaches it to the model, starts it, creates the `shinkai_light` effect
/// pane with `0x8023A270`, applies the time at `0x807CDCB0`, and closes the
/// accessor with `0x8016A8E0`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both pane names, the virtual slot and all three animation calls are
/// explicit.
pub unsafe fn light_water_load_torch_model(actor: usize) {
    abi_call6!(
        0x8016_A7F0,
        actor + DaLightWater::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_E748u32),
        crate::platform::rel(0x8080_E730u32)
    );
    DaLightWater::at(actor).set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLightWater::OFFSET_UNK_3EC, crate::platform::rel(0x8080_E748u32));
    let mut model_binding = crate::platform::GuestLocal::at_frame(0x18, [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaLightWater::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaLightWater::OFFSET_UNK_3D0,
        0x32C,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaLightWater::OFFSET_UNK_3F0);

    // unknown: 0x8023A190 looks up a clip for the named pane.
    let torch = abi_call2!(0x8023_A190, actor + DaLightWater::OFFSET_UNK_3EC, crate::platform::rel(0x8080_E748u32));
    let mut torch_model = crate::platform::GuestLocal::at_frame(0x14, [model]);
    let mut torch_value = crate::platform::GuestLocal::at_frame(0x10, [torch]);
    abi_call6!(
        0x8016_5C30,
        actor + DaLightWater::OFFSET_UNK_45C,
        torch_model.as_mut_ptr() as u32,
        torch_value.as_mut_ptr() as u32,
        actor + DaLightWater::OFFSET_UNK_3D0,
        0,
        1
    );
    vmethod1(actor + DaLightWater::OFFSET_UNK_3F0, 0x18, (actor + DaLightWater::OFFSET_UNK_45C) as u32);
    abi_call3!(0x8016_6340, actor + DaLightWater::OFFSET_UNK_45C, 0, 0);
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_DCB0)),
        (actor + DaLightWater::OFFSET_UNK_45C) as u32,
        0,
    );

    let clip = abi_call2!(0x8023_A270, actor + DaLightWater::OFFSET_UNK_3EC, crate::platform::rel(0x8080_E748u32));
    // The clip goes to the frame slot `r1+8` only (`stw r3,0x8(r1)`); `+0x430`
    // is the object 0x80167420 builds.
    let mut clip_model = crate::platform::GuestLocal::at_frame(0xC, [model]);
    let mut clip_value = crate::platform::GuestLocal::at_frame(8, [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaLightWater::OFFSET_UNK_430,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + DaLightWater::OFFSET_UNK_3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::at_frame(0x1C, [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DaLightWater::OFFSET_UNK_430,
        actor + DaLightWater::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_DCB0)),
        (actor + DaLightWater::OFFSET_UNK_3F0) as u32,
        (actor + DaLightWater::OFFSET_UNK_430) as u32,
    );
    abi_call1!(0x8016_A8E0, actor + DaLightWater::OFFSET_UNK_3D0);
}

/// Copies the actor position into a `+0x4A8` vector and notifies the `+0x4A4`
/// sub-object.
///
/// Stores `(x, y + 8.0, z, 266.0)` from `+0xAC..+0xB4` into `+0x4A8..+0x4B4`,
/// then dispatches virtual slot `+0xC` of the embedded object at `+0x4A4`
/// (`lwzu r12,0x4A4(r3)` makes the receiver `this+0x4A4`).
///
/// # Original
/// - Ghidra: `FUN_8073b1b0` at `0x8073_B1B0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b1b0_FUN_8073b1b0.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC..+0xB4` and sub-object `+0x4A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4A8..+0x4B4` and calls `*(*(this+0x4A4) + 0xC)(this+0x4A4)`.
///
/// # Safety
/// `this` must be live and `this+0x4A4` must hold a valid vtable with a `+0xC`
/// slot.
///
/// # Confidence
/// medium - the four stores and the `lwzu` receiver are literal (`8.0` at
/// `0x807C_DCAC`, `266.0` at `0x807C_DCB4`). The three additional stack stores
/// at `r1+8..r1+0x10` are the EABI 12-byte by-value position copy that the
/// callee reads from the outgoing parameter area; Ghidra renders the dispatch
/// without arguments and no existing helper passes an aggregate by value, so the
/// call is modelled receiver-only, like the other `lwzu` wrappers.
pub unsafe fn light_water_copy_position_notify(this: usize) {
    let base_actor = DBaseActor::at(this);
    let light_water = DaLightWater::at(this);
    let x = base_actor.pos().x();
    let y = base_actor.pos().y() + platform::read_f32(crate::platform::rel(0x807C_DCAC));
    let z = base_actor.pos().z();

    light_water.set_unk_4a8(x);
    light_water.set_unk_4ac(y);
    light_water.set_unk_4b0(z);
    light_water.set_unk_4b4(platform::read_f32(crate::platform::rel(0x807C_DCB4)));

    vmethod0(this + DaLightWater::OFFSET_UNK_4A4, 0x0C);
}

/// Rebuilds the actor transform raised by `8.0` and refreshes the `+0x4A4`
/// interface.
///
/// Copies the position `+0xAC..+0xB4` (with `y += 8.0`, constant `0x807CDCAC`)
/// and the three signed rotation halfwords `+0x100`, `+0x102`, `+0x104`, lets
/// `0x80064AF0` adjust the pair, builds the `+0x7C` matrix with `0x801C0BD0`,
/// installs yaw `+0x102`, then pitch `+0x100` and roll `+0x104`, binds the
/// matrix and the `+0xDC` transform to the model `+0x3F0`, and finally calls
/// virtual slot `+0x10` on the `+0x4A4` interface.
///
/// # Original
/// - Ghidra: `FUN_8073af20` at `0x8073AF20` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073af20_FUN_8073af20.c`
///
/// # Arguments
/// * `this` - live actor with an initialised `+0x3F0` model.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix from the stack copies, applies the parent
/// transform and draw flag, and runs the `+0x4A4` virtual.
///
/// # Safety
/// `this`, its `+0x3F0` model and its `+0x4A4` vtable must be live.
///
/// # Confidence
/// high - the stack slots are the lost by-pointer position/angle pair of
/// `0x80064AF0`; the three angle setters and the `+0x10` virtual are literal,
/// and `0x807CDCAC` is `8.0`.
pub unsafe fn light_water_rebuild_raised_transform(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y() + 8.0, // 0x807CDCAC
        base_actor.pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, (this + DBaseActor::OFFSET_MATRIX) as u32, rotation.as_ptr().add(1) as u32);
    abi_call2!(0x8016_ECB0, (this + DBaseActor::OFFSET_MATRIX) as u32, rotation.as_ptr() as u32);
    abi_call2!(0x8016_EEF0, (this + DBaseActor::OFFSET_MATRIX) as u32, rotation.as_ptr().add(2) as u32);
    abi_call2!(0x8016_A170, (this + DaLightWater::OFFSET_UNK_3F0) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_A150, (this + DaLightWater::OFFSET_UNK_3F0) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    abi_call2!(0x8016_A1A0, (this + DaLightWater::OFFSET_UNK_3F0) as u32, 0);
    vmethod0(this + DaLightWater::OFFSET_UNK_4A4, 0x10);
}
