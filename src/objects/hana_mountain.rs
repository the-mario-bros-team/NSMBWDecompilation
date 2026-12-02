//! `daHanaMountain_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Class-state registrations: second family sample
// (0x80690F70, 0x806B23F0, 0x806E6810, 0x8074EAF0)
// ---------------------------------------------------------------------------

/// Registers the single `daHandLight_c::StateID_Move` state.
///
/// The state descriptor at `0x8082AF3C` receives nine parameters from
/// `0x807EFC48..0x807EFC68`, the name string at `0x807EFC6C` (the C's
/// `s__daHandLight... + 1` skips a leading underscore), the shared vtable
/// `0x807EFC88`, and a tenth word at `+0x30` from the constant getter
/// `0x80691160` (`0x80355D0C`). It is linked with callback `0x80691100` and
/// node `0x8082AF30`.
///
/// # Original
/// `FUN_80690F70`, `0x80690F70`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/80690f70_FUN_80690f70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F7C0` and [`fn_80600160`]; writes the BSS descriptor and the
/// state-list head.
///
/// # Safety
/// The REL data and BSS descriptor must be readable/writable; run once.
///
/// # Confidence
/// high - the state name, data block, vtable, callback, and extra word are all
/// explicit.
pub unsafe fn fn_80690f70() {
    let w9 = platform::read_u32(crate::platform::rel(0x807E_FC68));
    let w8 = platform::read_u32(crate::platform::rel(0x807E_FC64));
    let w7 = platform::read_u32(crate::platform::rel(0x807E_FC60));
    let w6 = platform::read_u32(crate::platform::rel(0x807E_FC5C));
    let w5 = platform::read_u32(crate::platform::rel(0x807E_FC58));
    let w4 = platform::read_u32(crate::platform::rel(0x807E_FC54));
    let w3 = platform::read_u32(crate::platform::rel(0x807E_FC50));
    let w2 = platform::read_u32(crate::platform::rel(0x807E_FC4C));
    let w1 = platform::read_u32(crate::platform::rel(0x807E_FC48));

    // observed: 0x80691160 is a constant getter returning 0x80355D0C; it is
    // called rather than inlined to preserve the original call.
    let extra = call0_ret(crate::platform::rel(0x8069_1160));

    // unknown: 0x8015F7C0 is the shared state-name constructor.
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_AF3Cu32), crate::platform::rel(0x807E_FC6Cu32));

    platform::write_u32(crate::platform::rel(0x8082_AF48), w7);
    platform::write_u32(crate::platform::rel(0x8082_AF4C), w8);
    platform::write_u32(crate::platform::rel(0x8082_AF50), w9);
    platform::write_u32(crate::platform::rel(0x8082_AF54), w4);
    platform::write_u32(crate::platform::rel(0x8082_AF58), w5);
    platform::write_u32(crate::platform::rel(0x8082_AF5C), w6);
    platform::write_u32(crate::platform::rel(0x8082_AF60), w1);
    platform::write_u32(crate::platform::rel(0x8082_AF64), w2);
    platform::write_u32(crate::platform::rel(0x8082_AF68), w3);

    // observed: the C writes the vtable after the nine fields and then the
    // tenth word; the ranges do not overlap.
    platform::write_u32(crate::platform::rel(0x8082_AF3C), crate::platform::rel(0x807E_FC88));
    platform::write_u32(crate::platform::rel(0x8082_AF6C), extra);

    fn_80600160(crate::platform::rel(0x8082_AF3C), crate::platform::rel(0x8069_1100), crate::platform::rel(0x8082_AF30));
}

/// Allocates `0x398` bytes and constructs the `Mask_flashlight_obake` actor
/// whose vtable is `0x807EF9A4`.
///
/// # Original
/// `FUN_806901B0`, `0x806901B0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806901b0_FUN_806901b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0` and `0x80064110`; writes `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - allocation and both stores are explicit; the class name is
/// `// inferred:` from the adjacent `Mask_flashlight_obake` loader.
pub unsafe fn fn_806901b0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_F9A4));
    }
    object
}

/// Loads the `Mask_flashlight_obake` BRRES and binds its flashlight pane.
///
/// # Original
/// `FUN_80690430`, `0x80690430`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/80690430_FUN_80690430.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x54`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_Mask_flashlight_obake_807efaa8` from
/// `s_g3d_Mask_flashlight_obake_brres_807efa88`, binds
/// `s_flashlight_obake_807efac0` at `+0x74`, builds the clip at `+0xB4`,
/// calls the model vtable slot `+0x18`, and releases `+0x54`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all strings and both builder chains are explicit.
pub unsafe fn fn_80690430(actor: usize) {
    abi_call6!(
        0x8016_A7F0,
        actor + 0x54,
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
        crate::platform::rel(0x807E_FAA8u32),
        crate::platform::rel(0x807E_FA88u32)
    );
    platform::write_u32(actor + 0x70, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x70, crate::platform::rel(0x807E_FAC0u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x74,
        binding.as_mut_ptr() as u32,
        actor + 0x54,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x74);
    abi_call3!(0x8016_A2A0, actor + 0x74, 0x7F, 0x86);

    let pane = abi_call2!(0x8023_A270, actor + 0x70, crate::platform::rel(0x807E_FAC0u32));
    let mut pane_model = crate::platform::GuestLocal::new( model);
    let mut pane_value = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        0x8016_7420,
        actor + 0xB4,
        (pane_model.as_mut_ptr() as *mut u32) as u32,
        (pane_value.as_mut_ptr() as *mut u32) as u32,
        actor + 0x54,
        0,
        1
    );
    let mut pane_clip = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_7800,
        actor + 0xB4,
        actor + 0x74,
        pane_clip.as_mut_ptr() as u32,
        0,
        0
    );
    // observed: the C calls the vtable slot at +0x18 with (model, clip).
    vmethod1(actor + 0x74, 0x18, (actor + 0xB4) as u32);
    abi_call1!(0x8016_A8E0, actor + 0x54);
}

/// Loads the `light_search` model, fog clip and fog animation.
///
/// # Original
/// `FUN_80690850`, `0x80690850`, 400 bytes,
/// `work/ghidra/rel-d_basesNP/export/80690850_FUN_80690850.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_light_search_807efaec` from
/// `s_g3d_light_search_brres_807efad4`, stores the container at `+0x408`,
/// binds the model at `+0x40C` with priority `0x32C`, then creates the
/// `s_light_search_fog_807efafc` clip at `+0x44C`, applies it through vtable
/// slot `+0x18`, and repeats the binding for the animation at `+0x478`.
///
/// # Safety
/// `actor` must be a live actor and both sub-objects must have valid vtables.
///
/// # Confidence
/// high - all strings, offsets and both vtable calls are explicit.
pub unsafe fn fn_80690850(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3EC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_FAECu32),
        crate::platform::rel(0x807E_FAD4u32)
    );
    platform::write_u32(actor + 0x408, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x408, crate::platform::rel(0x807E_FAECu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x40C,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3EC,
        0x32C,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x40C);

    let fog_clip = abi_call2!(0x8023_A270, actor + 0x408, crate::platform::rel(0x807E_FAFCu32));
    let mut fog_clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut fog_clip_source = crate::platform::GuestLocal::new( [fog_clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x44C,
        fog_clip_binding.as_mut_ptr() as u32,
        fog_clip_source.as_mut_ptr() as u32,
        actor + 0x3EC,
        0,
        1
    );
    let mut fog_clip_slot = crate::platform::GuestLocal::new( [fog_clip]);
    abi_call5!(
        0x8016_7800,
        actor + 0x44C,
        actor + 0x40C,
        fog_clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x40C, 0x18, (actor + 0x44C) as u32);

    let fog_anim = abi_call2!(0x8023_A190, actor + 0x408, crate::platform::rel(0x807E_FAFCu32));
    let mut fog_anim_binding = crate::platform::GuestLocal::new( [model]);
    let mut fog_anim_source = crate::platform::GuestLocal::new( [fog_anim]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x478,
        fog_anim_binding.as_mut_ptr() as u32,
        fog_anim_source.as_mut_ptr() as u32,
        actor + 0x3EC,
        0,
        1
    );
    let mut fog_anim_slot = crate::platform::GuestLocal::new( [fog_anim]);
    abi_call5!(
        0x8016_5FD0,
        actor + 0x478,
        actor + 0x40C,
        fog_anim_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x40C, 0x18, (actor + 0x478) as u32);
    abi_call1!(0x8006_90E0, actor + 0x3EC);
}

/// Resets the actor's model state and reloads its flashlight model.
///
/// # Original
/// - Ghidra: `FUN_80690570` at `0x80690570` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690570_FUN_80690570.c`
///
/// # Arguments
/// - `actor`: `Mask_flashlight_obake` actor built by [`fn_806901b0`]; model
///   interface `+0x1C`, model block `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the interface slot `+0x8` with `(this, actor, 7)`, then re-runs the
/// loader [`fn_80690430`].
///
/// # Safety
/// `actor` must be live and its model interface constructed.
///
/// # Confidence
/// high - the vtable offset, both extra arguments and the tail call are
/// literal.
pub unsafe fn fn_80690570(actor: usize) {
    let vtable = ptr_at(actor + 0x1C);
    let reset = platform::read_u32(vtable + 8) as usize;
    abi_call3!(reset, actor + 0x1C, actor, 7);
    crate::platform::in_frame(crate::platform::rel(0x8069_0430u32), || fn_80690430(actor));
}

/// Stores a spawn record and rebuilds the effect transform from it.
///
/// # Original
/// - Ghidra: `FUN_806905C0` at `0x806905C0` (444 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806905c0_FUN_806905c0.c`
///
/// # Arguments
/// - `actor`: effect actor; record `+0x20..+0x40`, scale source `+0xE0`,
///   model block `+0x74`.
/// - `position`: three `f32` world coordinates.
/// - `angle`: Z angle in the game's 16-bit angle unit.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the whole record, resets the interface at `+0x1C` and the model at
/// `+0x74`, lazily initialises the shared scale block `0x8082AF20`, composes
/// two matrices, applies the shared scale and publishes two node values
/// through `0x801685E0`.
///
/// # Safety
/// `actor` and `position` must be valid; `position` must hold three floats.
///
/// # Confidence
/// medium - the record stores and both matrix calls are literal, but the
/// purpose of the second matrix (an X offset of `+0xE0 + +0xE4`) and of the
/// shared three-float block are inferred.
pub unsafe fn fn_806905c0(actor: usize, position: usize, angle: i16) {
    let scale = platform::read_f32(actor + 0xE0);
    platform::write_f32(actor + 0x20, platform::read_f32(position));
    platform::write_f32(actor + 0x24, platform::read_f32(position + 4));
    platform::write_f32(actor + 0x28, platform::read_f32(position + 8));
    platform::write_f32(actor + 0x2C, scale);
    platform::write_f32(actor + 0x30, 0.0);
    platform::write_f32(actor + 0x34, 0.0);
    platform::write_u16(actor + 0x38, 0);
    platform::write_u16(actor + 0x3A, angle as u16);
    platform::write_f32(actor + 0x3C, 1.0);
    platform::write_f32(actor + 0x40, 1.0);

    // observed: Ghidra prints the interface call without an argument list;
    // `+0x1C` is the same object the vtable is read from, so `this` is enough.
    let update = platform::read_u32(ptr_at(actor + 0x1C) + 0xC) as usize;
    abi_call1!(update, actor + 0x1C);
    vmethod0(actor + 0xB4, 0x14);

    // Lazily initialised scale triple shared by every effect of this class.
    if platform::read_u8(crate::platform::rel(0x8082_AF20)) == 0 {
        platform::write_f32(crate::platform::rel(0x8082_AF24), 1.5);
        platform::write_f32(crate::platform::rel(0x8082_AF28), 1.5);
        platform::write_f32(crate::platform::rel(0x8082_AF2C), 1.0);
        platform::write_u8(crate::platform::rel(0x8082_AF20), 1);
    }

    // First matrix: unit angles with Z set to the negative spawn angle.
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(position),
        platform::read_f32(position + 4),
        7750.0, // observed: `0x807C9D20` in the REL float pool.
        matrix.as_mut_ptr() as u32,
    );
    let mut turn = crate::platform::GuestLocal::new( [angle.wrapping_neg() as u16]);
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        turn.as_mut_ptr() as u32
    );

    // Second matrix: pure translation along local X.
    call_f32x3_u32(
        0x801C_0BD0,
        scale + platform::read_f32(actor + 0xE4),
        0.0,
        0.0,
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x74, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + 0x74, crate::platform::rel(0x8082_AF24u32));

    // observed: `0x8000D500` fills two node words; only the low byte of the
    // first word is replaced before it is published.
    let mut node = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call4!(
        0x8000_D500,
        node.as_mut_ptr() as u32,
        actor + 0x74,
        0,
        2
    );
    let mut payload = crate::platform::GuestLocal::new( [(node[0] & 0xFFFF_FF00) | platform::read_u8(actor + 0xE8) as u32]);
    abi_call5!(
        0x8016_85E0,
        actor + 0x74,
        0,
        2,
        payload.as_mut_ptr() as u32,
        0
    );
}

/// Releases both model interfaces of the effect actor.
///
/// # Original
/// - Ghidra: `FUN_80690780` at `0x80690780` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690780_FUN_80690780.c`
///
/// # Arguments
/// - `actor`: effect actor; interface `+0x1C`, model block `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x10` of `+0x1C` and slot `+0x14` of `+0x74`.
///
/// # Safety
/// Both sub-objects must be constructed.
///
/// # Confidence
/// high - the two vtable offsets are literal.
pub unsafe fn fn_80690780(actor: usize) {
    vmethod0(actor + 0x1C, 0x10);
    vmethod0(actor + 0x74, 0x14);
}

/// Builds the effect transform from the actor's current pose.
///
/// # Original
/// - Ghidra: `FUN_806909E0` at `0x806909E0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806909e0_FUN_806909e0.c`
///
/// # Arguments
/// - `actor`: effect actor; position `+0xAC`, Z angle `+0x104`, matrix owner
///   `+0x4C0`, spawned effect record `+0x4DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into `+0x4C4..+0x4D0`, refreshes the matrix owner
/// `+0x4C0`, writes the `+0x5BC` record (`0.0`, `163.0`, byte `0x28`) and
/// spawns a child effect through [`fn_806905c0`].
///
/// # Safety
/// `actor` must be live and `+0x4C0` constructed.
///
/// # Confidence
/// high - every store and the tail call are literal; the three constants were
/// re-read from the pool (`0x807C9D28`, `0x807C9D2C`, `0x807C9D30`).
pub unsafe fn fn_806909e0(actor: usize) {
    platform::write_f32(actor + 0x4C4, platform::read_f32(actor + 0xAC));
    platform::write_f32(actor + 0x4C8, platform::read_f32(actor + 0xB0));
    platform::write_f32(actor + 0x4CC, platform::read_f32(actor + 0xB4));
    platform::write_f32(actor + 0x4D0, 80.0);
    vmethod0(actor + 0x4C0, 0xC);

    platform::write_f32(actor + 0x5BC, 0.0);
    platform::write_f32(actor + 0x5C0, 163.0);
    platform::write_u8(actor + 0x5C4, 0x28);
    crate::platform::in_frame(crate::platform::rel(0x8069_05C0u32), || fn_806905c0(
        actor + 0x4DC,
        actor + 0xAC,
        platform::read_u16(actor + 0x104) as i16,
    ));
}

// ---------------------------------------------------------------------------
// `daHandLight_c` (0x80690C50..0x80692230)
// ---------------------------------------------------------------------------

/// Rebuilds the hand-light transform once its resource handle exists.
///
/// # Original
/// - Ghidra: `FUN_80690C50` at `0x80690C50` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690c50_FUN_80690c50.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; resource word `+0x3D0`, position `+0xAC`,
///   matrix `+0x7C`, model `+0x40C`, scale `+0xDC`.
///
/// # Returns
/// `1` while the resource is missing, otherwise the result of the actor base
/// update `0x800618B0`.
///
/// # Side effects
/// Builds and pushes the matrix and then runs the actor update.
///
/// # Safety
/// `actor` must be live; `+0x40C` must be constructed when `+0x3D0` is set.
///
/// # Confidence
/// high - the guard, the four calls and the final base update are literal.
pub unsafe fn fn_80690c50(actor: usize) -> u32 {
    if platform::read_u32(actor + 0x3D0) == 0 {
        return 1;
    }
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x40C, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x40C, actor + 0xDC);
    vmethod0(actor + 0x40C, 0x14);
    abi_call1!(0x8006_18B0, actor)
}

/// Releases every model block of `daHandLight_c` and frees the actor.
///
/// # Original
/// - Ghidra: `FUN_80690E90` at `0x80690E90` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690e90_FUN_80690e90.c`
///
/// # Arguments
/// - `owner`: `daHandLight_c`, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// Releases `+0x590`, `+0x550`, `+0x530`, `+0x4DC`, `+0x4A4`, `+0x478`,
/// `+0x44C`, `+0x40C` and `+0x3EC`, runs the base destructor `0x800671B0` and
/// finally `0x80162920(owner)` for `free > 0`.
///
/// # Safety
/// `owner` must be live or `0`; every listed block must have been constructed.
///
/// # Confidence
/// high - the release order, all nine offsets and the final free are literal.
pub unsafe fn fn_80690e90(owner: usize, free: i32) -> usize {
    if owner != 0 {
        // observed: the C guards on `owner + 0x4DC != 0`, which is always true.
        abi_call2!(0x8016_76A0, owner + 0x590, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, owner + 0x550, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, owner + 0x530, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, owner + 0x4DC, 0xFFFF_FFFF);
        abi_call2!(0x8016_A780, owner + 0x4A4, 0xFFFF_FFFF);
        abi_call2!(0x8016_5E70, owner + 0x478, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, owner + 0x44C, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, owner + 0x40C, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, owner + 0x3EC, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, owner, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, owner);
        }
    }
    owner
}

/// Releases an object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80691100` at `0x80691100` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691100_FUN_80691100.c`
///
/// # Arguments
/// - `owner`: object to tear down, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// `0x8015F800(owner, 0)` and, for `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be live or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - same three-instruction shape as [`fn_80690030`]; this is the
/// destructor registered by the `daHandLight_c` state table [`fn_80690f70`].
pub unsafe fn fn_80691100(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Returns the class-name string used by the `daHandLight_c` registry.
///
/// # Original
/// - Ghidra: `FUN_80691160` at `0x80691160` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691160_FUN_80691160.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80355D0C`, a `main.dol` string pointer.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned pointer is only readable once `main.dol` is mapped; the
/// string content is outside this REL and is not quoted here.
///
/// # Confidence
/// high - the body is one constant load, used by [`fn_80690f70`] when it
/// names the state table.
pub unsafe fn fn_80691160() -> usize {
    0x8035_5D0C
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_80691250` at `0x80691250` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691250_FUN_80691250.c`
///
/// # Arguments
/// - `actor`: head of a chain linked through `+0x30`.
///
/// # Returns
/// The object whose child answers the virtual query `+0xC` with a non-zero
/// value, or the last object of the chain when it is exhausted.
///
/// # Side effects
/// Only virtual query calls; nothing is written.
///
/// # Safety
/// Every object on the chain must be live and expose the query slot.
///
/// # Confidence
/// medium - the five unrolled steps plus the recursive tail are literal, but
/// the query's `this` argument is dropped by Ghidra and is inferred to be the
/// child object.
pub unsafe fn fn_80691250(actor: usize) -> usize {
    let mut current = actor;
    // observed: the C unrolls five steps before recursing on the same chain.
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = child;
    }
    crate::platform::in_frame(crate::platform::rel(0x8069_1250u32), || fn_80691250(platform::read_u32(current + 0x30) as usize))
}

/// Compares the type suffix of the actor's name with a query string.
///
/// # Original
/// - Ghidra: `FUN_80691330` at `0x80691330` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691330_FUN_80691330.c`
///
/// # Arguments
/// - `actor`: object whose virtual `+0x20` returns a class/name string.
/// - `name`: query string, with or without a `:` prefix.
///
/// # Returns
/// `true` when both suffixes after `:` are equal.
///
/// # Side effects
/// Two virtual/`strchr`/`strcmp` calls; nothing is written.
///
/// # Safety
/// Both strings must be NUL-terminated and readable.
///
/// # Confidence
/// medium - the layout is literal, but `0x802E1C40` (character search) and
/// `0x802E1AB4` (string compare) are identified from their argument shapes
/// and the `':'` constant rather than from a symbol.
pub unsafe fn fn_80691330(actor: usize, name: usize) -> bool {
    let mut wanted = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        wanted = colon as usize + 1;
    }
    let own = vmethod0(actor, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_colon + 1, wanted) == 0
}

/// Event hook that rebuilds a caller-owned matrix for a quarter-turn pose.
///
/// Only `event == 1` does anything: the angle halfword at `this->[+0x4] +
/// 0x104` is folded into `0x4000 - angle`, a rotation matrix is built from it
/// with `0x8016EEF0`, and the result is copied over the matrix named by
/// `*out`.
///
/// # Original
/// - Ghidra: `FUN_806907d0` at `0x806907D0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806907d0_FUN_806907d0.c`
///
/// # Arguments
/// * `this` - callback owner; `+0x4` holds the object whose `+0x104` halfword
///   is the source angle.
/// * `event` - event id; anything but `1` returns immediately.
/// * `out` - pointer to the word holding the destination 4x3 matrix address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0x801C0500` matrix copies (caller matrix to scratch, scratch back to
/// the caller matrix), one `0x8016EEF0` rotation-matrix build, and no writes
/// through `this`.
///
/// # Safety
/// `this + 4` must be readable and its target must carry a readable `+0x104`
/// halfword; `out` must point at a readable/writable word that names a live
/// `0x30`-byte matrix destination.
///
/// # Confidence
/// medium - the `event == 1` guard, `+0x4`/`+0x104`, the `0x4000` (quarter
/// turn) constant and the three calls are read from the raw words. The
/// negate-plus-`extsh r31` sequence at `0x806907FC..0x80690800` is printed by
/// the local decoder as unclassified `X31_104`/`X31_922` and its operand field
/// decodes as `neg r0,r0`; the untouched `extsh r31,r0` and `addi r0,r31,0x4000`
/// show the loaded halfword is negated before the add, which is Ghidra's
/// `0x4000 - sVar1`. `0x801C0500` is unprototyped here, so both copies are
/// emitted in raw register order (`0x801C0500` is `mtxcopy(src, dst)` in the
/// sibling shape, which makes the pair readable as load-then-store).
pub unsafe fn fn_806907d0(this: usize, event: u32, out: usize) {
    if event != 1 {
        return;
    }

    let source = platform::read_u32(this + 4) as usize;
    let angle = crate::platform::GuestLocal::<u16>::new( 0x4000u16.wrapping_sub(platform::read_u16(source + 0x104)));
    let target = platform::read_u32(out) as usize;
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 14]);

    // observed: Ghidra prints only one argument; the raw words pass `*out`
    // then `r1 + 0x10`.
    abi_call2!(0x801C_0500, target, matrix.as_mut_ptr() as u32);
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        (angle.as_ptr() as *const u16) as u32
    );
    abi_call2!(0x801C_0500, matrix.as_mut_ptr() as u32, target);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806913f0` at `0x806913F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806913f0_FUN_806913f0.c`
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
/// - Ghidra: `FUN_806913f0` at `0x806913F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806913f0_FUN_806913f0.c`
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
pub unsafe fn fn_806913f0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80691420` at `0x80691420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691420_FUN_80691420.c`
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
/// - Ghidra: `FUN_80691420` at `0x80691420` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80691420_FUN_80691420.c`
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
pub unsafe fn fn_80691420(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
