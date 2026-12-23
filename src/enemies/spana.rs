//! daSpana_c: the Spana board actor in src/enemies/spana.rs, a 0x468-byte dActor_c-based platform that carries a rider and follows the camera height.
//! It has two variants (flags bit 0): the variant word sets the travel direction (angle step of plus or minus 0x800) and the starting speed.
//! The spawned flag (flags bit 4) decides whether the board releases itself when its rider is gone or has landed (da_spana_execute_state_wait).
//! Its states are switched through the state holder at +0x394 with descriptors 0x80831228 and 0x808311E8.
//! Start at da_spana_execute_state_move (the per-frame camera-following update) and da_spana_set_death_info_ice_break (the start-of-life reset).

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBase, DBaseActor, DaSpana, SpanaScene};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{PSMTX_TRANS, D_ACTOR_CREATE_MNG_ADD_ZPOS_COUNT};
use crate::game::bases::*;
use crate::platform::rel;


/// Releases the board when its rider is gone or has landed; otherwise, if the board was spawned
/// with a rider and its spawned flag is set, or if it was not spawned, it switches to the
/// 0x80831228 state descriptor.
///
/// # Original
/// - Ghidra: `FUN_8073BB50` at `0x8073BB50` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073bb50_FUN_8073bb50.c`
///
/// # Arguments
/// * `actor` - the board actor; flags `+0x04` bit 4, rider `+0x444`,
///   spawned latch `+0x434`, animator `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For the spawned variant: resolves `+0x444` through `0x80162D00`, releases
/// the actor through `0x80162510` when the rider is missing or has cleared
/// `+0x390`, else switches to descriptor `0x80831228` when `+0x434` is set.
/// The non-spawned variant always switches to `0x80831228`.
///
/// # Safety
/// `actor` must be live; `+0x444` must be a resolvable actor id.
///
/// # Confidence
/// medium - every branch and call is literal; the `0x80162D00` lookup returns
/// the rider object (inferred from the `+0x390` "gone" byte).
pub unsafe fn da_spana_execute_state_wait(actor: usize) {
    let sp = DaSpana::at(actor);
    if (platform::read_u32(actor + crate::game::layouts::FBase::OFFSET_PARAMS) >> 4) & 1 == 1 {
        let rider = abi_call1!(0x8016_2D00, sp.unk_444()) as usize;
        let rider_act = DActor::at(rider as usize);
        if rider == 0 || rider_act.unk_390() {
            abi_call1!(0x8016_2510, actor);
        } else if sp.unk_434() != 0 {
            vmethod1(sp.unk_394_addr() as usize, 0x18, rel(0x8083_1228));
        }
    } else {
        vmethod1(sp.unk_394_addr() as usize, 0x18, rel(0x8083_1228));
    }
}

/// Resets the board's spawn point: records the current x and y and the camera height as the spawn
/// values, sets its speed vector (horizontal 1.2 or -1.2 by variant, vertical 0.5, depth 2.0),
/// clears the travel latch and reads the camera height from the scene.
///
/// # Original
/// - Ghidra: `FUN_8073BC00` at `0x8073BC00` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8073bc00_FUN_8073bc00.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, spawn `+0x448..+0x450`,
///   variant `+0x454`, offsets `+0xE8`/`+0xEC`/`+0xF0`, camera track `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Takes the height from `0x80068BC0`, stores it into `+0xB4` and `+0x450`,
/// copies the live x/y into the spawn slots `+0x448`/`+0x44C`, writes `1.2`
/// (variant 0) or `-1.2` into `+0xE8`, `0.5` into `+0xEC`, `2.0` into `+0xF0`,
/// clears `+0x458` and seeds `+0x45C` from the camera's `+0x3C`.
///
/// # Safety
/// `actor` must be live; the camera pointer at `0x80429D48` and the scene
/// pointer at `0x80429E00` must be loaded.
///
/// # Confidence
/// medium - the stores and constants are literal; `0x80068BC0` is inferred to
/// return the camera-derived height from its single `0x80429D48` argument.
pub unsafe fn da_spana_initialize_state_move(actor: usize) {
    let sp = DaSpana::at(actor);
    let body = DBaseActor::at(actor);
    let height = call_f32_1(D_ACTOR_CREATE_MNG_ADD_ZPOS_COUNT, platform::read_u32(0x8042_9D48));
    body.pos().set_z(height);
    sp.set_unk_448(body.pos().x());
    sp.set_unk_44c(body.pos().y());
    sp.set_unk_450(height);

    let step = if sp.unk_454() == 0 {
        platform::read_u32(rel(0x807C_DD1C)) // observed: 1.2f
    } else {
        platform::read_u32(rel(0x807C_DD20)) // observed: -1.2f
    };
    body.speed().set_x(f32::from_bits(step));
    body.speed().set_y(f32::from_bits(platform::read_u32(rel(0x807C_DD08)))); // 0.5f
    body.speed().set_z(f32::from_bits(platform::read_u32(rel(0x807C_DD24)))); // 2.0f
    sp.set_unk_458(0);

    let scene = platform::read_u32(0x8042_9E00) as usize;
    let scene_obj = SpanaScene::at(scene as usize);
    sp.set_unk_45c(scene_obj.unk_3c());
}

/// Per-frame update: plays the board's position sound, latches the travel flag once the board has
/// moved 21.0 from its spawn x, tracks the camera height as the board's y moves, stops its vertical
/// speed once it is 12.0 above its spawn y, caps its z at 3000.0, and steps its angle by 0x800 in
/// the direction set by the variant.
///
/// # Original
/// - Ghidra: `FUN_8073BCC0` at `0x8073BCC0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073bcc0_FUN_8073bcc0.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, motion `+0xEC`,
///   angle `+0x104`, animation `+0x148`, spawn `+0x448`/`+0x44C`, travel flags
///   `+0x454`/`+0x458`, camera track `+0x45C`/`+0x460`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits sound `0x222` through `0x80198660` at the `+0xAC` position, latches
/// `+0x458` once the actor has moved `21.0` from its spawn x, integrates the
/// camera's vertical delta into `+0xB0`, clears `+0xEC` once the actor is `12.0`
/// above the spawn y, clamps `+0xB4` at `3000.0`, and adds or subtracts `0x800`
/// from the `+0x104` angle according to `+0x454`.
///
/// # Safety
/// `actor` must be live and the scene pointer at `0x80429E00` loaded.
///
/// # Confidence
/// medium - every constant, offset and branch is literal; the sound context
/// `0x80429D5C` and the `+0x458` latch role are inferred.
pub unsafe fn da_spana_execute_state_move(actor: usize) {
    let sp = DaSpana::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // observed: the export drops the receiver of 0x8006CD40; the object is r3.
    abi_call1!(0x8006_CD40, actor);

    let mut position = GuestLocal::new([0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x222,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0
    );

    let threshold = platform::read_f32(rel(0x807C_DD28)); // observed: 21.0f
    if sp.unk_458() == 0 {
        if (sp.unk_454() as u32) == 0 {
            if threshold
                <= body.pos().x() - sp.unk_448()
            {
                sp.set_unk_458(1);
                abi_call1!(0x8008_C330, act.cc().addr as usize);
            }
        } else if threshold
            <= sp.unk_448() - body.pos().x()
        {
            sp.set_unk_458(1);
            abi_call1!(0x8008_C330, act.cc().addr as usize);
        }
    }

    let previous_camera_y = sp.unk_45c();
    sp.set_unk_460(previous_camera_y);
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let scene_obj = SpanaScene::at(scene as usize);
    let camera_y = scene_obj.unk_3c();
    sp.set_unk_45c(camera_y);

    let y = body.pos().y() + (camera_y - previous_camera_y);
    body.pos().set_y(y);
    if platform::read_f32(rel(0x807C_DD2C)) + sp.unk_44c() <= y {
        body.speed().set_y(f32::from_bits(platform::read_u32(rel(0x807C_DCE8)))); // 0.0f
    }
    let ceiling = platform::read_f32(rel(0x807C_DD30)); // observed: 3000.0f
    if ceiling <= body.pos().z() {
        body.pos().set_z(ceiling);
    }

    let angle = (body.angle().z() as u16) as i16;
    let step = if (sp.unk_454() as u32) == 0 {
        -0x800i16
    } else {
        0x800i16
    };
    body.angle().set_z((angle.wrapping_add(step) as u16) as i16);
}


/// Allocates and constructs the board actor, with its heap, its model and its state holder, and
/// returns it or 0 when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_8073B5C0` at `0x8073B5C0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b5c0_FUN_8073b5c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x468` bytes, runs the base constructor, installs the main.dol
/// vtable `0x803017D0` and then the REL class vtable `0x8080E900`, builds the
/// sub-objects `+0x3D0` and `+0x404`, and clears `+0x3EC`, `+0x3F4`, `+0x400`,
/// `+0x434` and `+0x444`.
///
/// # Safety
/// The allocator, base constructor and NW4R sub-object constructors must be
/// initialised.
///
/// # Confidence
/// medium - every call and store is literal; the class identity is not visible
/// in the REL, so it is described by the two vtables only.
pub unsafe fn da_spana_c_class_init_8073b5c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x468) as usize;
    let spana = DaSpana::at(actor as usize);
    let fbase = DBase::at(actor as usize);
    if actor != 0 {
        // observed: the export drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        fbase.set_unk_60(0x8030_17D0);
        abi_call1!(0x8006_9020, spana.unk_3d0_addr() as usize);
        spana.set_unk_3ec(0);
        spana.set_unk_3f4(0);
        fbase.set_unk_60(rel(0x8080_E900));
        spana.set_unk_400(0);
        abi_call1!(0x8016_A2F0, spana.unk_404_addr() as usize);
        spana.set_unk_434(0);
        spana.set_unk_444(0);
    }
    actor
}

/// Start-of-life reset: sets the three scale words to 1.0, sets the variant and direction, the
/// angle, the collision area and the spawned flag, then switches the state holder to the 0x808311E8
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_8073B6A0` at `0x8073B6A0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b6a0_FUN_8073b6a0.c`
///
/// # Arguments
/// * `actor` - the board actor; flags `+0x04`, position `+0xAC..+0xB4`,
///   angles `+0x100..+0x104`, variant `+0x454`, area block `+0x410..+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the three `1.0f` words at `+0xDC`, the direction byte `+0x348`, the
/// angle `+0x104` (`0xE000` for variant 0, `0x2000` otherwise), the four-word
/// area block (0, 0, 4.0, 4.0), `+0x420 = 3`, `+0x421 = 0`, `+0x424 = 0x4F`,
/// `+0x428 = 0x88200`, `+0x42C = 0`, then calls `0x8008C3E0(+0x148, actor,
/// +0x410)` and switches to descriptor `0x808311E8`.
///
/// # Safety
/// `actor` must be live and the animation setup `0x8008C3E0` must accept the
/// three-argument shape.
///
/// # Confidence
/// medium - all constants and offsets are literal; the `0x8008C3E0` prototype
/// and the `+0x434`/`+0x454` role are inferred from the surrounding bodies.
pub unsafe fn da_spana_set_death_info_ice_break(actor: usize) {
    let sp = DaSpana::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let unit = platform::read_u32(rel(0x807C_DCE4)); // observed: 1.0f
    let flags = sp.unk_4();
    let variant = flags & 1;
    body.scale().set_x(f32::from_bits(unit));
    body.scale().set_y(f32::from_bits(unit));
    body.scale().set_z(f32::from_bits(unit));
    act.set_facing(variant as u8);
    sp.set_unk_454(variant as i32);
    body.angle().set_z((if variant == 0 { 0xE000 } else { 0x2000 }) as i16);

    // observed: 0x807CDCB8..0x807CDCC4 hold 0.0f, 0.0f, 4.0f, 4.0f.
    sp.set_unk_410(f32::from_bits(platform::read_u32(rel(0x807C_DCB8))));
    sp.set_unk_414(f32::from_bits(platform::read_u32(rel(0x807C_DCBC))));
    sp.set_unk_418(f32::from_bits(platform::read_u32(rel(0x807C_DCC0))));
    sp.set_unk_41c(f32::from_bits(platform::read_u32(rel(0x807C_DCC4))));
    sp.set_unk_420(3);
    sp.set_unk_421(0);
    sp.set_unk_424(0x4F);
    sp.set_unk_428(0x88200);
    sp.set_unk_42c(0);
    sp.set_unk_430(platform::read_u32(rel(0x807C_DCD8)));
    abi_call3!(0x8008_C3E0, act.cc().addr as usize, actor, actor + DaSpana::OFFSET_UNK_410);

    let zero = platform::read_u32(rel(0x807C_DCE8)); // observed: 0.0f
    act.set_unk_36d(1);
    act.visible_offset().set_x(f32::from_bits(zero));
    act.visible_offset().set_y(f32::from_bits(zero));
    if (sp.unk_4() >> 4) & 1 == 0 {
        sp.set_unk_434(1 as i32);
        // observed: `-(uint)byte >> 31` is 1 for any non-zero direction byte.
        let direction = (act.facing() != 0) as u32;
        sp.set_unk_454(direction as i32);
    }
    vmethod1(sp.unk_394_addr() as usize, 0x18, rel(0x8083_11E8));
}

/// Builds the board's transform from its position and its three angles, and applies the transform
/// to its model.
///
/// # Original
/// - Ghidra: `FUN_8073B8B0` at `0x8073B8B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073b8b0_FUN_8073b8b0.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC..+0xB4`, angles `+0x100`,
///   `+0x102`, `+0x104`, matrix `+0x7C`, model `+0x404`, offset `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0` on the position/angle pair, `0x801C0BD0` to build the
/// `+0x7C` matrix, applies the three rotations, then copies the matrix into the
/// model holder `+0x404` and completes it.
///
/// # Safety
/// `actor` must be live; the matrix at `+0x7C` must be writable.
///
/// # Confidence
/// high - the six loads, the three rotation calls and the three model calls are
/// literal; the `0x801C0BD0` prototype matches the module's
/// [`call_f32x3_u32`] wrapper.
pub unsafe fn spana_board_rebuild_model_transform_8073b8b0(actor: usize) {
    let sp = DaSpana::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 adjusts the position/angle pair in place; the `1`
    // flag is carried through as printed.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, (angles.as_mut_ptr().add(1) as *mut u16) as u32);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, (angles.as_mut_ptr().add(0) as *mut u16) as u32);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, (angles.as_mut_ptr().add(2) as *mut u16) as u32);
    abi_call2!(0x8016_A170, sp.unk_404_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, sp.unk_404_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, sp.unk_404_addr() as usize, 0);
}

/// Plays the board's position sound (0x222) at its position.
///
/// # Original
/// - Ghidra: `FUN_8073BE40` at `0x8073BE40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073be40_FUN_8073be40.c`
///
/// # Arguments
/// * `actor` - the board actor; position `+0xAC`, sound owner word `+0x00`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `0x10` bytes from `+0xAC` into a four-word stack buffer and calls
/// `0x80198660(context, 0x222, owner, &buffer, 0)`.
///
/// # Safety
/// `actor` must be live and the sound system at `0x80429D5C` initialised.
///
/// # Confidence
/// medium - the copy, the call shape and the constant are literal; the roles of
/// the context word and the `+0x00` owner word are inferred from the call.
pub unsafe fn spana_board_play_sound_222_at_pos_8073be40(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x222,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0
    );
}

/// Releases a state object: runs its destructor and deletes it when the free flag is positive;
/// returns the object.
///
/// # Original
/// - Ghidra: `FUN_8073c120` at `0x8073_C120` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c120_FUN_8073c120.c`
///
/// # Arguments
/// * `this` - object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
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
/// high - same instruction sequence as [`light_water_destroy_name_state`], verified against the raw
/// words.
pub unsafe fn s_f_state_virtual_id_da_spana_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073c240` at `0x8073C240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c240_FUN_8073c240.c`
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

/// Forwards a call to the interface object at offset 0x18 of the given object.
///
/// # Original
/// - Ghidra: `FUN_8073c240` at `0x8073C240` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c240_FUN_8073c240.c`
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
pub unsafe fn s_f_state_id_da_spana_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073c270` at `0x8073C270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c270_FUN_8073c270.c`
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

/// Forwards a call to the interface object at offset 0x24 of the given object.
///
/// # Original
/// - Ghidra: `FUN_8073c270` at `0x8073C270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c270_FUN_8073c270.c`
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
pub unsafe fn s_f_state_id_da_spana_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
