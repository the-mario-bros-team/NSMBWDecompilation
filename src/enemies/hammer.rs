//! daHammer_c: the hammer enemy actor, unit src/enemies/hammer.rs (segment d_basesNP).
//! Its base is dActor_c: the constructor calls the dActor_c base routine, not dEn_c.
//! States: a wait state that shrinks the scale on a countdown and probes a target handle, and a move state that spins the yaw and pitch and spawns a slide effect.
//! The move state is entered through da_hammer_initialize_state_move, which sets the speed, speed target and gravity.
//! hammer_update_model_matrix_about_y6_pivot_8068f810 builds the model transform each frame; hammer_is_y_below_global_3c_minus_44_minus_32_8068f960 is the ground ceiling test used by hammer_call_80162510_if_y_below_global_bound_8068fda0.
//! Start with the three state functions; da_hammer_create, da_hammer_draw and da_hammer_pre_draw belong to other classes.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl807C9CE0};
use crate::game::layouts::{DActor, DBaseActor, DaHammer};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{PSMTX_TRANS};
use crate::game::bases::*;
use crate::platform::rel;


/// Counts the scale timer down while the scale steps by its per-axis deltas, and zeroes the scale
/// once the timer runs out. When the target handle resolves to a live actor without its flag set,
/// it asks the interface whether the target probe succeeds. On success with unk_420 clear it
/// returns; with unk_420 set it sends the interface its two follow-up messages and returns. Every
/// other path runs the shared teardown routine.
///
/// # Original
/// - Ghidra: `FUN_8068fa60` at `0x8068FA60` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fa60_FUN_8068fa60.c`
///
/// # Arguments
/// * `actor` - live actor; timer `+0x41C`, offsets `+0xDC..+0xE4`, per-frame
///   deltas `+0x410..+0x418`, handle `+0x450`, flag `+0x420`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With a non-positive timer the three offsets receive `0x807C9CDC` (`0.0`);
/// otherwise the timer decrements and each offset advances by its delta. It
/// then resolves `+0x450`, and when the target is live with a clear `+0x390`
/// byte, probes virtual `+0x28`/`+0x14` against `0x80358004`. A zero probe with
/// `+0x420` also clear returns early; a zero probe with `+0x420` set dispatches
/// interface `+0x18` with `0x8082AEF0` and `+0x1C`, then returns. Every other
/// path runs the generic teardown `0x80162510`.
///
/// # Safety
/// `actor` must be live; the interface and class vtables must be valid.
///
/// # Confidence
/// medium - the arithmetic and both branches are literal; the export prints the
/// `+0x28` dispatch without its receiver, inferred to be the interface block.
pub unsafe fn da_hammer_execute_state_wait(actor: usize) {
    let hammer = DaHammer::at(actor);
    let body = DBaseActor::at(actor);
    if hammer.unk_41c() < 1 {
        let zero = platform::read_u32(rel(0x807C_9CDC));
        body.scale().set_x(f32::from_bits(zero));
        body.scale().set_y(f32::from_bits(zero));
        body.scale().set_z(f32::from_bits(zero));
    } else {
        hammer.set_unk_41c(hammer.unk_41c() - 1);
        body.scale().set_x(body.scale().x() + hammer.unk_410());
        body.scale().set_y(body.scale().y() + hammer.unk_414());
        body.scale().set_z(body.scale().z() + hammer.unk_418());
    }

    let target = abi_call1!(0x8016_2D00, hammer.unk_450()) as usize;
    if target != 0 && !DActor::at(target).unk_390() {
        let probe_object = vmethod0(target + 0x394, 0x28) as usize;
        let probe = vmethod1(probe_object, 0x14, 0x8035_8004);
        if probe == 0 {
            if hammer.unk_420() == 0 {
                return;
            }
            vmethod1(hammer.unk_394_addr() as usize, 0x18, rel(0x8082_AEF0));
            vmethod0(hammer.unk_394_addr() as usize, 0x1C);
            return;
        }
    }

    abi_call1!(0x8016_2510, actor);
}

/// Sets the speed from the table entry for the actor's facing side, sets the speed target and
/// gravity, and initialises the embedded sub-object. When the target handle resolves, it adds a
/// scaled value from the target to the speed x, then clears the pitch.
///
/// # Original
/// - Ghidra: `FUN_8068fb80` at `0x8068FB80` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fb80_FUN_8068fb80.c`
///
/// # Arguments
/// * `actor` - live actor; player byte `+0x348`, motion `+0xE8`, fields
///   `+0xEC..+0x114`, sub-object `+0x148`, handle `+0x450`, pitch `+0x428`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `+0xE8` from the four-entry float table at `0x807C9CE0` indexed by the
/// player byte, writes `3.0` to `+0xEC`, `0.0` to `+0xF0`, `+0xF4`, `+0xFC`,
/// `-6.0` to `+0xF8` and `-0.125` to `+0x114`, starts `0x80162D00`'s object at
/// `+0x148` through `0x8008C330`, adds `1.1 * target[0xC4]` to `+0xE8` when the
/// handle resolves, and clears `+0x428`.
///
/// # Safety
/// `actor` must be live and the handle may be stale, which the resolver allows.
///
/// # Confidence
/// high - every store and the indexed table read are literal; the constants
/// were read from the image.
pub unsafe fn da_hammer_initialize_state_move(actor: usize) {
    let hammer = DaHammer::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let player = act.facing() as usize;
    body.speed().set_x(Tbl807C9CE0::at(rel(0x807C_9CE0)).arr_0(player));
    body.speed().set_y(f32::from_bits(platform::read_u32(rel(0x807C_9CE8))));
    body.speed().set_z(f32::from_bits(platform::read_u32(rel(0x807C_9C8C))));
    body.speed_target().set_x(f32::from_bits(platform::read_u32(rel(0x807C_9C8C))));
    body.speed_target().set_y(f32::from_bits(platform::read_u32(rel(0x807C_9CB4))));
    body.speed_target().set_z(f32::from_bits(platform::read_u32(rel(0x807C_9C8C))));
    body.set_gravity(f32::from_bits(platform::read_u32(rel(0x807C_9CEC))));

    abi_call1!(0x8008_C330, act.cc().addr as usize);

    let target = abi_call1!(0x8016_2D00, hammer.unk_450()) as usize;
    if target != 0 {
        body.speed().set_x(body.speed().x()
                + platform::read_f32(rel(0x807C_9CF0)) * DBaseActor::at(target).pos_change().x());
    }

    hammer.set_unk_428(0);
}

/// Adds a fixed step to the yaw and advances the pitch each frame, runs two per-frame updates on
/// the actor, then spawns a slide effect at the actor's position through the effect system.
///
/// # Original
/// - Ghidra: `FUN_8068fc40` at `0x8068FC40` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fc40_FUN_8068fc40.c`
///
/// # Arguments
/// * `actor` - live actor; yaw `+0x100`, pitch `+0x428`, word `+0x0`, position
///   `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0xA00` to the yaw and `0x800` to the pitch, runs `0x8006CDE0` and
/// `0x8006CD40`, builds a 12-byte point from `actor[0]` and `+0xAC` through
/// `0x8006A4B0`, then calls `0x80198660` with the `0x80429D5C` system, effect
/// id `0x1E9`, the actor word, the point and a trailing zero.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// medium - the angles, the effect id and the point builder are literal; the
/// export prints `0x8006CDE0` without arguments, inferred to receive the actor.
pub unsafe fn da_hammer_execute_state_move(actor: usize) {
    let hammer = DaHammer::at(actor);
    let body = DBaseActor::at(actor);
    body.angle().set_x(((body.angle().x() as u16).wrapping_add(0xA00)) as i16);
    hammer.set_unk_428(((hammer.unk_428() as u16).wrapping_add(0x800)) as i16);

    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let mut point = GuestLocal::new([0u8; 12]);
    abi_call2!(0x8006_A4B0, point.as_mut_ptr() as u32, body.pos().addr as usize);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1E9,
        platform::read_u32(actor),
        point.as_mut_ptr() as u32,
        0
    );
}


// ---------------------------------------------------------------------------
// `Mask_flashlight_obake` spawn tail (0x80690030..0x806909E0)
// ---------------------------------------------------------------------------

/// Destroys the given object when it is non-null, and also releases its storage when the free
/// argument is positive. Returns the object.
///
/// # Original
/// - Ghidra: `FUN_80690030` at `0x80690030` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690030_FUN_80690030.c`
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
/// high - byte-for-byte the same shape as [`destroy_owner_80743260`].
pub unsafe fn da_hammer_create(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Runs the shared teardown routine on the actor only when the ground ceiling test holds.
///
/// # Original
/// - Ghidra: `FUN_8068fda0` at `0x8068FDA0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068fda0_FUN_8068fda0.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162510` only when [`hammer_is_y_below_global_3c_minus_44_minus_32_8068f960`] answers true.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn hammer_call_80162510_if_y_below_global_bound_8068fda0(actor: usize) {
    if hammer_is_y_below_global_3c_minus_44_minus_32_8068f960(actor) {
        abi_call1!(0x8016_2510, actor);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80690150` at `0x80690150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690150_FUN_80690150.c`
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

/// Calls the interface's first method with the object as receiver and returns its result.
///
/// # Original
/// - Ghidra: `FUN_80690150` at `0x80690150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690150_FUN_80690150.c`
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
pub unsafe fn da_hammer_draw(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80690180` at `0x80690180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690180_FUN_80690180.c`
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

/// Calls the interface's second method with the object as receiver and returns its result.
///
/// # Original
/// - Ghidra: `FUN_80690180` at `0x80690180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80690180_FUN_80690180.c`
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
pub unsafe fn da_hammer_pre_draw(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Builds the actor's model transform from its position and its three angles, adds two extra
/// rotations of plus and minus six about the second axis, applies the pitch, and binds the model
/// context to the result and to the scale.
///
/// # Original
/// - Ghidra: `FUN_8068f810` at `0x8068F810` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f810_FUN_8068f810.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   extra pitch `+0x428`, matrix `+0x7C`, transform `+0xDC`, model context
///   `+0x404`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the translation and the second angle (`+0x102`), concatenates a
/// rotation of `+6` about the second axis, writes the first angle (`+0x100`),
/// writes the `+0x428` pitch, concatenates a rotation of `-6` about the same
/// axis, writes the third angle (`+0x104`), and binds the `+0x404` context.
///
/// # Safety
/// `actor` must be live and `+0x404` initialised.
///
/// # Confidence
/// high - both `0x801C0BD0`/`0x801C0540` pairs, the constants (`0x807C9C8C` =
/// `0.0`, `0x807C9CB0` = `6.0`, `0x807C9CB4` = `-6.0`) and the setter order are
/// literal.
pub unsafe fn hammer_update_model_matrix_about_y6_pivot_8068f810(actor: usize) {
    let hammer = DaHammer::at(actor);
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

    let mut angle_b = GuestLocal::new([angles[1]]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, angle_b.as_mut_ptr() as u32);

    let mut positive = GuestLocal::new([0u8; 0x38]);
    call_f32x3_u32(
        PSMTX_TRANS,
        platform::read_f32(rel(0x807C_9C8C)),
        platform::read_f32(rel(0x807C_9CB0)),
        platform::read_f32(rel(0x807C_9C8C)),
        positive.as_mut_ptr() as u32,
    );
    abi_call3!(0x801C_0540, body.matrix_addr() as usize, positive.as_mut_ptr() as u32, body.matrix_addr() as usize);

    let mut angle_a = GuestLocal::new([angles[0]]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, angle_a.as_mut_ptr() as u32);

    let mut pitch = GuestLocal::new([(hammer.unk_428() as u16)]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, pitch.as_mut_ptr() as u32);

    let mut negative = GuestLocal::new([0u8; 0x30]);
    call_f32x3_u32(
        PSMTX_TRANS,
        platform::read_f32(rel(0x807C_9C8C)),
        platform::read_f32(rel(0x807C_9CB4)),
        platform::read_f32(rel(0x807C_9C8C)),
        negative.as_mut_ptr() as u32,
    );
    abi_call3!(0x801C_0540, body.matrix_addr() as usize, negative.as_mut_ptr() as u32, body.matrix_addr() as usize);

    let mut angle_c = GuestLocal::new([angles[2]]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, angle_c.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, hammer.unk_404_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, hammer.unk_404_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, hammer.unk_404_addr() as usize, 0);
}

/// Returns whether the actor's vertical position is below the scene ground ceiling margin, computed
/// from the scene ground table.
///
/// # Original
/// - Ghidra: `FUN_8068f960` at `0x8068F960` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f960_FUN_8068f960.c`
///
/// # Arguments
/// * `actor` - live actor; the compared value is `+0xB0`.
///
/// # Returns
/// `true` when `+0xB0` is below `ground[0x3C] - ground[0x44] - 32`.
///
/// # Side effects
/// None; both globals are only read.
///
/// # Safety
/// `0x80429E00` must hold the scene ground table and `actor` must be live.
///
/// # Confidence
/// high - the single comparison and its three terms are literal
/// (`0x807C9CA0` = `32.0`).
pub unsafe fn hammer_is_y_below_global_3c_minus_44_minus_32_8068f960(actor: usize) -> bool {
    let body = DBaseActor::at(actor);
    let ground = platform::read_u32(0x8042_9E00) as usize;
    body.pos().y()
        < (platform::read_f32(ground + 0x3C) - platform::read_f32(ground + 0x44))
            - platform::read_f32(rel(0x807C_9CA0))
}
