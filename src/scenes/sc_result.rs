//! `dScResult_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DScResult, DScene};
use crate::game::layouts::{GXRenderModeObj};
use crate::game::layouts::{UirScResultWorld};


/// Constructs a `dScResult_c` screen in place.
///
/// Runs base constructor `0x800E19B0`, installs class vtable `0x8081E430` at
/// `+0x60`, builds the NW4R interface group, creates the seven-entry callback
/// table at `+0xB0`, and copies the configuration vectors into `+0x11C` and
/// `+0x198..+0x1B8`.
///
/// # Original
/// `FUN_807ae720`, `0x807AE720`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ae720_FUN_807ae720.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015FC90`, `0x8015F600` (callback table) and `0x802BF3D0` /
/// `0x802BFF30` (two sub-object constructors); writes `+0x70`, `+0x74`,
/// `+0x78..+0x88`, `+0x11C..+0x120`, `+0x134`, `+0x198..+0x1B8`, `+0xC0`,
/// `+0xC4`, and the global `0x80833990`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dScResult_c` table and vtable family.
pub unsafe fn sc_result_construct(actor: usize) -> usize {
    let result = DScResult::at(actor);
    let scene_base = DScene::at(actor);
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here, as with 0x8006C420 above.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_E430));
    result.set_unk_74(crate::platform::rel(0x8081_E4B0));
    result.set_unk_78(crate::platform::rel(0x807D_1018));
    result.set_unk_7c(crate::platform::rel(0x8081_E4E0));
    result.set_unk_80(crate::platform::rel(0x8081_E4F8));
    result.set_unk_84(actor as u32);
    result.set_unk_88(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_39A0u32)
    );
    result.set_unk_74(crate::platform::rel(0x8081_E480));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_E3A0u32), 7);
    // unknown: 0x802BF3D0 constructs the sub-object at +0xD4.
    abi_call1!(0x802B_F3D0, actor + 0xD4);
    let v0 = platform::read_u32(crate::platform::rel(0x807D_0794));
    let v1 = platform::read_u32(crate::platform::rel(0x807D_0798));
    let v2 = platform::read_u32(crate::platform::rel(0x807D_079C));
    result.set_unk_134(0x8035_0078);
    result.set_unk_198(f32::from_bits(v0));
    result.set_unk_19c(f32::from_bits(v1));
    result.set_unk_1a0(f32::from_bits(v0));
    result.set_unk_1a4(f32::from_bits(v0));
    result.set_unk_1a8(f32::from_bits(v0));
    result.set_unk_1ac(f32::from_bits(v0));
    result.set_unk_1b0(f32::from_bits(v0));
    result.set_unk_1b4(f32::from_bits(v2));
    result.set_unk_1b8(f32::from_bits(v0));
    // unknown: 0x802BFF30 constructs the sub-object at +0x1BC.
    abi_call1!(0x802B_FF30, actor + 0x1BC);
    let v3 = platform::read_u32(crate::platform::rel(0x807D_07A4));
    result.set_unk_11c(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_07A0))));
    result.set_unk_120(f32::from_bits(v3));
    scene_base.set_unk_70((actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_3990), actor as u32);
    result.set_unk_c0(0);
    result.set_unk_c4(0);
    actor
}


/// Registers the two `dScResult_c` state descriptors.
///
/// The states are `ResultStartWait` and `ResultEndWait`. Both use state vtable
/// `0x8081E624` and destructor [`destroy_sc_result_state_807af400`].
///
/// # Original
/// `FUN_807af240`, `0x807AF240`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/807af240_FUN_807af240.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two descriptors at `0x808339A0` and `0x808339E0` and pushes two
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - both state strings, parameter blocks and the shared vtable are
/// explicit.
pub unsafe fn register_sc_result_states_807af240() {
    register_state_desc(
        crate::platform::rel(0x8083_39A0),
        crate::platform::rel(0x8081_E5D8), // dScResult_c::StateID_ResultStartWait
        crate::platform::rel(0x8081_E624),
        crate::platform::rel(0x8081_E590),
        crate::platform::rel(0x807A_F400),
        crate::platform::rel(0x8083_3994),
    );
    register_state_desc(
        crate::platform::rel(0x8083_39E0),
        crate::platform::rel(0x8081_E600), // dScResult_c::StateID_ResultEndWait
        crate::platform::rel(0x8081_E624),
        crate::platform::rel(0x8081_E5B4),
        crate::platform::rel(0x807A_F400),
        crate::platform::rel(0x8083_39D0),
    );
}

/// Destroys one registered `dScResult_c` state object.
///
/// # Original
/// `FUN_807af400`, `0x807AF400`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807af400_FUN_807af400.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_sc_result_state_807af400(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807aee90` at `0x807AEE90` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aee90_FUN_807aee90.c`
///
/// # Arguments
/// * `_this` - ignored first argument.
/// * `value` - copied into `r3` by `mr r3,r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `value` must be valid for `0x801648B0`.
///
/// # Confidence
/// high - `mr r3,r4` and the tail `b` are literal; this is one of seven
/// identical forwarders.
pub unsafe fn forward_to_release_table_entry_807aee90(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Releases a non-null `this` through `0x802B9280` for a positive signed count.
///
/// # Original
/// - Ghidra: `FUN_807ae8a0` at `0x807AE8A0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ae8a0_FUN_807ae8a0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count passed in `r4`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_807ae8a0(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Initialises one pane's two rectangles and the `+0x198` scale block.
///
/// The `Wm_mr_`-family twin of [`init_multi_screen_view_807adc00`]: reads the screen width/height
/// from `[0x8042A480]` (`+4`/`+6`), scales only the first rectangle's width
/// in widescreen mode and reloads the raw dimensions for the second
/// rect at `+0x1BC` through `0x802BF420` / `0x802BFFF0`, publishes the
/// `10000.0`/`1.0` block at `+0x198..+0x1B8` and binds the record returned by
/// `0x80164B20(1)`.
///
/// # Original
/// - Ghidra: `FUN_807aeea0` at `0x807AEEA0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aeea0_FUN_807aeea0.c`
///
/// # Arguments
/// * `this` - pane object; rect A `+0xD4`, record block `+0x134`, scale block
///   `+0x198`, rect B `+0x1BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rectangles and the nine-word block, and calls the two virtual
/// slots `+0xD4[0x28]` and `+0x134[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; `0x802DCC4C` is the compiler's
/// float-to-int helper used by the widescreen branch.
///
/// # Confidence
/// high - same word stream as [`init_world9_screen_view_807b08b0`] (identical offsets, both rect
/// calls and all nine stores) with `+0x1A0` loaded from `0x807D07A8` (`10000.0`)
/// instead of `6000.0`; the `0.0` and `1.0` words are `0x807D0794` and
/// `0x807D079C`.
pub unsafe fn init_result_screen_view_807aeea0(this: usize) {
    let result = DScResult::at(this);
    let record = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let ptr = record.as_mut_ptr() as usize;
    platform::write_u32(ptr, abi_call1!(0x8016_4B20, 1));

    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let efb_height = GXRenderModeObj::at(screen).efb_height() as f32;
    let wide = call0_ret(0x800B_54B0) as u8 != 0;
    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let mut view_width = GXRenderModeObj::at(screen).fb_width() as f32;
    if wide {
        view_width =
            call_f32_i32(0x802D_CC4C, view_width * platform::read_f32(0x8042_8750)) as u32 as f32;
    }

    call_f32x4_u32(
        0x802B_F420,
        efb_height,
        0.0,
        0.0,
        view_width,
        (this + 0xD4) as u32,
    );
    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    call_f32x4_u32(
        0x802B_FFF0,
        0.0,
        0.0,
        GXRenderModeObj::at(screen).fb_width() as f32,
        GXRenderModeObj::at(screen).efb_height() as f32,
        (this + 0x1BC) as u32,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807D_0794));
    result.set_unk_198(zero);
    result.set_unk_19c(zero);
    result.set_unk_1a0(platform::read_f32(crate::platform::rel(0x807D_07A8)));
    result.set_unk_1a4(zero);
    result.set_unk_1a8(zero);
    result.set_unk_1ac(zero);
    result.set_unk_1b0(zero);
    result.set_unk_1b4(platform::read_f32(crate::platform::rel(0x807D_079C)));
    result.set_unk_1b8(zero);

    abi_call2!(0x802C_0150, this + 0x1BC, ptr);
    let vtable = result.unk_d4() as usize;
    abi_call2!(ptr_at(vtable + 0x28), this + 0xD4, ptr);
    let vtable = result.unk_134() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x134);
    abi_call2!(0x802B_E880, this + 0x134, ptr);
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_807ae8e0` at `0x807AE8E0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ae8e0_FUN_807ae8e0.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015_F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B_9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - same body as [`destroy_member_then_free_when_flagged_806357e0`] (the 96-byte variant, i.e. without the
/// redundant second `cmpi`).
pub unsafe fn destroy_member_then_free_when_flagged_807ae8e0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_807ae940` at `0x807AE940` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ae940_FUN_807ae940.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015_F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B_9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - the 100-byte variant is byte-identical to [`destroy_member_then_free_when_flagged_807ad210`]; the
/// duplicated `beq` after the null test is compiler output, not a second
/// condition.
pub unsafe fn destroy_member_then_free_when_flagged_807ae940(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Submits the first `Env/world` material record and opens its scene.
///
/// # Original
/// - Ghidra: `FUN_807aee30` at `0x807A_EE30` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aee30_FUN_807aee30.c`
///
/// # Arguments
/// * `this` - forwarded unchanged to the scene loader `0x807AED70`; this body
///   reads nothing from it.
///
/// # Returns
/// Nothing (`r3` is dead at the epilogue).
///
/// # Side effects
/// Registers the six-word material key `(0x24, 8, 2, 1, 1)` through
/// `0x80007610` on the shared resource pointer `0x8042AE10`, then tail-runs
/// `0x807AED70(this, 1)`.
///
/// # Safety
/// `[0x8042AE10]` must be a live render resource and `this` must be accepted by
/// `0x807AED70`.
///
/// # Confidence
/// high - the `lis/lwz` of the resource singleton, all five immediates
/// (`li r4,0x24`, `li r5,8`, `li r6,2`, `li r7,1`, `li r8,1`), the
/// `mr r3,r31; li r4,1` argument pair and both branch targets are literal.
pub unsafe fn open_result_env_scene_807aee30(this: usize) {
    // inferred: (resource, 0x24, 8, 2, 1, 1) is the same named-material key
    // family as `sc_world9_de_mo_init_light` / `call_80007610_then_807b5c60_807b5bf0`.
    abi_call6!(
        0x8000_7610,
        platform::read_u32(0x8042_AE10),
        0x24,
        8,
        2,
        1,
        1
    );
    abi_call2!(crate::platform::rel(0x807A_ED70), this, 1);
}

/// Binds the `Env_world` scene resources of the third layout block.
///
/// # Original
/// - Ghidra: `FUN_807aecb0` at `0x807AECB0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aecb0_FUN_807aecb0.c`
/// - Raw words: the string block is `lis r31,0x8082` + `addi r31,r31,-7272`
///   = `0x8081E398`; `+0x68` = `Env_world`, `+0x24` =
///   `light/Layout3D.blight`, `+0x3C` = `light/Layout3D.blmap`,
///   `+0x54` = `fog/Layout3D.bfog`.
///   `mr r25,r4`; `bl 0x80164B70(course)`; three
///   `bl 0x800DF180(archive+4,"Env_world",<part>)` each followed by
///   `mr r3,<owner>` + `bl 0x807AC270`/`0x807AC260`/`0x807AC280`;
///   the lightmap owner is `lwz r29,0x14(r26)`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, never read (no `mr` from `r3` anywhere).
/// * `course` - handed to `0x80164B70` and `0x80164B80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads three BRRES sub-resources and passes each to slot `+0x08` of the
/// world, its `+0x14` lightmap child and the fog manager.
///
/// # Safety
/// The archive group and the three virtual objects must be live.
///
/// # Confidence
/// high - the three `0x807AC26x` calls are the translated `vmethod0(this, 8)`
/// tail-call stubs, so they become `vmethod1(obj, 0x08, resource)` exactly as in
/// [`bind_multi_env_world_resources_807ada10`]; every name and offset is literal in the REL.
pub unsafe fn bind_result_env_world_resources_807aecb0(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let world_fields = UirScResultWorld::at(world);
    let light = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E400u32), crate::platform::rel(0x8081_E3BCu32));
    vmethod1(world, 0x08, light);
    let map = world_fields.unk_14() as usize;
    let lightmap = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E400u32), crate::platform::rel(0x8081_E3D4u32));
    vmethod1(map, 0x08, lightmap);
    let fog = abi_call1!(0x8016_4B80, course) as usize;
    let fog_res = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E400u32), crate::platform::rel(0x8081_E3ECu32));
    vmethod1(fog, 0x08, fog_res);
}

/// Loads `MainSelect` from the third `scene/scene.brres` block and starts the
/// world.
///
/// # Original
/// - Ghidra: `FUN_807aed70` at `0x807AED70` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aed70_FUN_807aed70.c`
/// - Raw words: `bl 0x802DCD74`/`bl 0x802DCDC0` (dropped); `mr r27,r3` (dead),
///   `mr r28,r4`; string block `0x8081E398` with `+0x68` = `Env_world`,
///   `+0x74` = `scene/scene.brres`, `+0x88` = `MainSelect`.
///   `bl 0x800DF180`; `bl 0x8023A2E0(&file,"MainSelect")`;
///   `bl 0x802426D0(&a,&b)`; `lfs f1,0x794(0x807D)` + `addi r4,r1,8` +
///   `li r5,-1` + `li r6,3` + `bl 0x802C8840`; `cmpi r28,1` +
///   `bl 0x807AECB0`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, dead in this body.
/// * `course` - handed to `0x80164B70` and tested against `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `MainSelect` resource into a local pair, starts the world
/// animation through `0x802C8840(0.0, world, &entry, -1, 3)`, and when
/// `course == 1` also runs [`bind_result_env_world_resources_807aecb0`].
///
/// # Safety
/// The `Env_world` archive group must be present and the world live.
///
/// # Confidence
/// high - the [`start_multi_main_select_world_807adad0`] body with the `0x8081E398` string block;
/// `0x807D0794` reads as `0.0f32` in the shipped REL.
pub unsafe fn start_result_main_select_world_807aed70(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_E400u32),
        crate::platform::rel(0x8081_E40Cu32)
    )]);
    let handle = abi_call2!(0x8023_A2E0, file.as_mut_ptr() as u32, crate::platform::rel(0x8081_E420u32));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    call_f32_u32x4(
        0x802C_8840,
        platform::read_f32(crate::platform::rel(0x807D_0794)),
        world as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );
    if course == 1 {
        crate::platform::in_frame(crate::platform::rel(0x807A_ECB0u32), || bind_result_env_world_resources_807aecb0(_unused, course));
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807af1e0` at `0x807AF1E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af1e0_FUN_807af1e0.c`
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
/// - Ghidra: `FUN_807af1e0` at `0x807AF1E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af1e0_FUN_807af1e0.c`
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
pub unsafe fn call_interface_slot_18_807af1e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807af210` at `0x807AF210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af210_FUN_807af210.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807af210` at `0x807AF210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af210_FUN_807af210.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_807af210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}


/// Runs the fixed display-list reset sequence used when the world scene starts.
///
/// # Original
/// - Ghidra: `FUN_807ae400` at `0x807AE400` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ae400_FUN_807ae400.c`
/// - Raw words, in order: `bl 0x80163220`; `bl 0x800067B0`; `bl 0x801C4EA0`;
///   `bl 0x80164E70`; `bl 0x80164EC0`; `li r3,1` + `bl 0x80164B50`;
///   `bl 0x8006CAE0`; `li r3,1` + `bl 0x80164C10`; `li r3,1` +
///   `bl 0x80164CD0`; `li r3,1` + `bl 0x80164D60`; `bl 0x80164D50`;
///   `bl 0x80164E30`; `bl 0x80164E40`; `li r3,128` + `li r4,146` +
///   `bl 0x800067D0`; `li r3,0` + `li r4,3` + `bl 0x80093F10`; `li r3,0` +
///   `li r4,2` + `bl 0x80093F10`; `li r3,146` + `li r4,255` +
///   `bl 0x800067D0`; `bl 0x80163170`; `li r3,1` + `bl 0x80164B90`;
///   `li r3,0` + `bl 0x80164B50`. No other words exist in the 41-instruction
///   span.
///
/// # Arguments
/// None. `r3` is live-in and forwarded untouched to the leading
/// `0x80163220`, exactly like the already-translated twin [`game_setup_draw_func`]; the
/// REL never calls this body with a meaningful argument (it is reached from the
/// scene table), so it keeps the zero-argument Ghidra signature.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the NW4R display-list/font state: five `0x8016xxxx` prologue calls,
/// font slot clears through `0x80164B50`/`0x80164C10`/`0x80164CD0`/
/// `0x80164D60`/`0x80164D50`, the `0x80164E30`/`0x80164E40`/`0x80163170`
/// passes, two `0x800067D0` window/colour writes (`0x80`/`0x92` and
/// `0x92`/`0xFF`), two `0x80093F10(0, slot)` clears for slots `3` and `2`,
/// then the `0x80164B90(1)` / `0x80164B50(0)` epilogue.
///
/// # Safety
/// The NW4R and font singletons must be initialised; run once per scene start.
///
/// # Confidence
/// high - a straight-line list of 20 calls and 11 immediates, all read from the
/// raw words; `0x802DCD74`/`0x802DCDC0`-style helpers are absent from this body.
pub unsafe fn draw_result_scene_807ae400() {
    // observed: `r3` arrives live and is forwarded to 0x80163220 unchanged,
    // matching game_setup_draw_func; the exporter declares this body `void(void)`.
    platform::call0(0x8016_3220);
    platform::call0(0x8000_67B0);
    platform::call0(0x801C_4EA0);
    platform::call0(0x8016_4E70);
    platform::call0(0x8016_4EC0);
    abi_call1!(0x8016_4B50, 1);
    platform::call0(0x8006_CAE0);
    abi_call1!(0x8016_4C10, 1);
    abi_call1!(0x8016_4CD0, 1);
    abi_call1!(0x8016_4D60, 1);
    platform::call0(0x8016_4D50);
    platform::call0(0x8016_4E30);
    platform::call0(0x8016_4E40);
    abi_call2!(0x8000_67D0, 0x80, 0x92);
    abi_call2!(0x8009_3F10, 0, 3);
    abi_call2!(0x8009_3F10, 0, 2);
    abi_call2!(0x8000_67D0, 0x92, 0xFF);
    platform::call0(0x8016_3170);
    abi_call1!(0x8016_4B90, 1);
    abi_call1!(0x8016_4B50, 0);
}

/// Returns `1` when `0x80162A20` reports zero.
///
/// # Original
/// - Ghidra: `FUN_807ae6a0` at `0x807AE6A0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ae6a0_FUN_807ae6a0.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// `1` when the callee returns `0`, otherwise `0`.
///
/// # Side effects
/// Only the callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80162A20`.
///
/// # Confidence
/// high - the call, `cntlzw` and `rlwinm 27,5,31` implement `value == 0`;
/// the export's `countLeadingZeros >> 5` agrees.
pub unsafe fn check_result_query_zero_807ae6a0(this: usize) -> u32 {
    if abi_call1!(0x8016_2A20, this) == 0 {
        1
    } else {
        0
    }
}
