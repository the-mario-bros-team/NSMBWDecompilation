//! daKeronpaFire_c: the fire projectile actor of the keronpa enemy (unit keronpa_fire, file d_basesNP), a 0x510-byte object built on dActor_c.
//! It flies in a direction set from its phase, grows or shrinks its scale, bobs while it recovers, and on a hit plays its hit sound and retires.
//! States: move (da_keronpa_fire_initialize_state_move sets it up; da_keronpa_fire_execute_state_move is the step) and follow (da_keronpa_fire_execute_state_follow, the bobbing step).
//! The class execute entry is da_keronpa_fire_execute, which moves the actor, creates its model and checks the collision probes keronpa_fire_is_screen_culled_or_out_of_zone_806b2890 and keronpa_fire_play_sound_effect_and_request_delete_806b2930.
//! Start at da_keronpa_fire_c_class_init for the layout and at da_keronpa_fire_execute_state_move for the motion.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::layouts::{DBase};
use crate::game::layouts::{DActor, DBaseActor, DaKeronpaFire};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Move step: decays the forward speed, advances the position along the phase direction, grows the
/// scale by a fixed step while growing is set (clamping at one and clearing growing), and reports a
/// hit through the probe when the collision object fires.
///
/// # Original
/// `FUN_806b2df0`, `0x806b2df0`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2df0_FUN_806b2df0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x510`-byte fire actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decays the speed through [`keronpa_fire_decay_forward_speed_806b29c0`], advances `+0xAC`/`+0xB0` by the
/// speed times `+0x3D0`/`+0x3D4`, grows the three scale floats at
/// `+0xDC..+0xE4` while `+0x50C` is set, and reports a collision through
/// [`keronpa_fire_play_sound_effect_and_request_delete_806b2930`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - all arithmetic, both clamps and the collision call are explicit;
/// the lost `this` of `0x806B29C0` is reconstructed from `r3`.
pub unsafe fn da_keronpa_fire_execute_state_move(actor: usize) {
    let fire = DaKeronpaFire::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // observed: the C prints `FUN_806b29c0();`; `r3` still holds the actor.
    keronpa_fire_decay_forward_speed_806b29c0(actor);

    let speed = body.forward_speed();
    body.pos().set_x(body.pos().x() + speed * fire.unk_3d0());
    body.pos().set_y(body.pos().y() + speed * fire.unk_3d4());

    let zero = platform::read_f32(rel(0x807C_A9F8));
    if fire.unk_50c() != 0 {
        let growth = fire.unk_3d8() + platform::read_f32(rel(0x807C_AA10));
        fire.set_unk_3d8(growth);
        let limit = platform::read_f32(rel(0x807C_A9F4));
        let mut scale = body.scale().x() + growth;
        if growth <= zero && scale <= limit {
            fire.set_unk_50c(0);
            scale = limit;
        }
        body.scale().set_x(scale);
        body.scale().set_y(scale);
        body.scale().set_z(scale);
    }

    let position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    if abi_call1!(0x8006_DB30, act.bc().addr as usize) != 0 {
        platform::in_frame(rel(0x806B_2930u32), || keronpa_fire_play_sound_effect_and_request_delete_806b2930(actor, position.as_ptr() as usize));
    }
}

/// Follow step: when a recover request is set it posts the class event and starts draining; while
/// draining it lowers the scale, steps the bob angle, sets the scale from the sine of the angle,
/// and posts the event when its flag is set.
///
/// # Original
/// - Ghidra: `FUN_806b2bb0` at `0x806B2BB0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2bb0_FUN_806b2bb0.c`
///
/// # Arguments
/// * `this` - object with `+0x506` angle, `+0x508..+0x50B` flags, the
///   `+0xDC..+0xE4` bob floats, vtable `+0x60` and sub-object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the flag bytes, the angle halfword and the three bob floats; calls the
/// `+0x98` virtual of `this+0x60`, the sine helper `0x80237BD0`, and the `+0x18`
/// virtual of `this+0x394` with descriptor `0x8082C1D8`.
///
/// # Safety
/// `this` must be a live actor with both vtables present.
///
/// # Confidence
/// high - the `qr3` load is u16 (GQR3 = 0x00050005) and every branch, store and
/// call target is literal.
pub unsafe fn da_keronpa_fire_execute_state_follow(this: usize) {
    let fire = DaKeronpaFire::at(this);
    let body = DBaseActor::at(this);
    let zero = platform::read_f32(rel(0x807C_A9F8));
    let step = platform::read_f32(rel(0x807C_A9FC));
    let one = platform::read_f32(rel(0x807C_A9F4));

    if fire.unk_508() != 0 {
        // observed: the virtual takes no explicit argument besides `this`.
        actor_method0(this, 0x98);
        fire.set_unk_508(0);
        fire.set_unk_50a(1);
    }

    if fire.unk_50a() != 0 {
        let mut value = body.scale().x() + step;
        if value <= zero {
            fire.set_unk_50a(0);
            value = zero;
        }
        body.scale().set_x(value);
        body.scale().set_y(value);
        body.scale().set_z(value);
    }

    // observed: `lha 0x506`; a negative post-increment is clamped to 0 and 1.0.
    let mut angle = fire.unk_506() as i16 as i32;
    if angle != 0 {
        angle += 0x800;
        // `extsh.`: the sign of the low halfword.
        if (angle as i16) < 0 {
            angle = 0;
            body.scale().set_x(one);
            body.scale().set_y(one);
            body.scale().set_z(one);
        }
        fire.set_unk_506(angle as u16);
    }

    if fire.unk_509() != 0 {
        // observed: reload the flag, store 0x800 into the angle, then reuse it.
        fire.set_unk_509(0);
        fire.set_unk_506(0x800);
        angle = 0x800;
    }

    if angle as i16 != 0 {
        let sine = f32_of_f32(
            0x8023_7BD0,
            (angle as u16) as f32 * platform::read_f32(rel(0x807C_AA00)),
        );
        let bob = sine * platform::read_f32(rel(0x807C_AA04)) + one;
        body.scale().set_x(bob);
        body.scale().set_y(bob);
        body.scale().set_z(bob);
    }

    if fire.unk_50b() != 0 {
        vmethod1(fire.unk_394_addr() as usize, 0x18, rel(0x8082_C1D8));
    }
}

/// Move entry: zeroes the scale, seeds the grow rate, runs the class virtual, sets bit 0x80 of the
/// flags, computes the sine and cosine of the phase into the direction fields, sets the forward
/// speed to three, and enables growing.
///
/// # Original
/// - Ghidra: `FUN_806b2d10` at `0x806B2D10` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2d10_FUN_806b2d10.c`
///
/// # Arguments
/// * `this` - object with a class vtable at `+0x60`; `+0x504` phase,
///   `+0x3D0`/`+0x3D4` sin/cos outputs, `+0x120` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `0x9C` of `this+0x60`, then writes the three tri-floats,
/// `+0x3D8`, the `0x80` flag bit, both sway outputs, `+0x10C`, `+0x50C` and
/// `+0x36D`.
///
/// # Safety
/// `this` must be a live object with a valid class vtable.
///
/// # Confidence
/// medium - every constant, offset and the vfunc slot are literal; the vfunc
/// itself is a runtime dispatch.
pub unsafe fn da_keronpa_fire_initialize_state_move(this: usize) {
    let fire = DaKeronpaFire::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let zero = platform::read_f32(rel(0x807C_A9F8));
    body.scale().set_x(zero);
    body.scale().set_y(zero);
    body.scale().set_z(zero);
    fire.set_unk_3d8(platform::read_f32(rel(0x807C_AA08)));

    // observed: plain class-vtable dispatch, no extra arguments.
    actor_method0(this, 0x9C);

    body.set_flags_120(body.flags_120() | 0x80);

    let phase = fire.unk_504();
    let radians = phase as f32 * platform::read_f32(rel(0x807C_AA00));
    fire.set_unk_3d4(f32_of_f32(0x8023_7BD0, radians));
    fire.set_unk_3d0(f32_of_f32(0x8023_7C40, radians));

    body.set_forward_speed(platform::read_f32(rel(0x807C_AA0C)));
    fire.set_unk_50c(1);
    act.set_unk_36d(4);
}


// ---------------------------------------------------------------------------
// Wave 22: the `Wm_en_keronpafire` actor (0x806B2730..0x806B3240)
// ---------------------------------------------------------------------------
//
// [`da_keronpa_fire_c_class_init`] allocates the `0x510`-byte object and installs vtable
// `0x807F52B8`; [`da_keronpa_fire_execute`] spawns the model named
// `Wm_en_keronpafire` (`0x807F52A0`) and [`keronpa_fire_play_sound_effect_and_request_delete_806b2930`] plays the matching
// `Wm_mr_fireball_hit` sound. The class name is not in the module, so the
// attribution is `// inferred:` from the resource strings.

/// Builds the 0x510-byte fire actor: runs the base constructor, installs the class vtable,
/// constructs the effect at +0x3DC and clears the fields after it; returns the actor, or zero if
/// the allocation fails.
///
/// # Original
/// `FUN_806b2730`, `0x806b2730`, 140 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2730_FUN_806b2730.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes vtable `0x807F52B8` at
/// `+0x60`, initialises the interface at `+0x3DC` with `0x802D7AA0` and
/// descriptor `0x80329958`, and clears `+0x4F0..+0x50B`.
///
/// # Safety
/// The allocator and base constructor must be ready.
///
/// # Confidence
/// high - every allocation, call, vtable and cleared field is explicit.
pub unsafe fn da_keronpa_fire_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x510) as usize;
    let fire = DaKeronpaFire::at(actor);
    let fbase = DBase::at(actor);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        fbase.set_unk_60(rel(0x807F_52B8));
        abi_call1!(0x802D_7AA0, actor + 0x3DC);
        fire.set_unk_3dc(0x8032_9958);
        fire.set_unk_4f0(0);
        fire.set_unk_4f4(0);
        fire.set_unk_4f8(0);
        fire.set_unk_4f9(0);
        fire.set_unk_4fc(0);
        fire.set_unk_500(0);
        fire.set_unk_50b(0);
    }
    actor
}

/// Probes the collision with the actor's position and mask: the first probe, and when it misses the
/// second; returns one on a hit and zero otherwise.
///
/// # Original
/// `FUN_806b2890`, `0x806b2890`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2890_FUN_806b2890.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live fire actor; `+0xAC` is the position and `+0x349` the mask.
///
/// # Returns
/// `1` when either probe reports a hit, `0` otherwise.
///
/// # Side effects
/// Calls `0x800B56E0` with the four-word filter built from
/// `0x807CA9E8`/`0x807CA9EC`; when that misses, calls `0x80064DA0` with the
/// same filter.
///
/// # Safety
/// `actor` must be live and both callees must accept the position pointer.
///
/// # Confidence
/// high - the filter words, both calls and the return mapping are explicit.
pub unsafe fn keronpa_fire_is_screen_culled_or_out_of_zone_806b2890(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut filter = GuestLocal::new([
        platform::read_u32(rel(0x807C_A9E8)),
        platform::read_u32(rel(0x807C_A9E8)),
        platform::read_u32(rel(0x807C_A9EC)),
        platform::read_u32(rel(0x807C_A9EC)),
    ]);
    let mask = act.unk_349() as u32;

    let mut hit = abi_call4!(
        0x800B_56E0,
        body.pos().addr as usize,
        rel(0x807C_A9D8u32),
        filter.as_mut_ptr() as u32,
        mask
    );
    if hit == 0 {
        hit = abi_call4!(
            0x8006_4DA0,
            actor,
            body.pos().addr as usize,
            rel(0x807C_A9D8u32),
            mask
        );
    }
    (hit != 0) as u32
}

/// Hit reaction: copies the hit position, plays sound 0x268 at the stage's sound source, spawns the
/// fireball-hit effect at the position and retires the actor.
///
/// # Original
/// `FUN_806b2930`, `0x806b2930`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2930_FUN_806b2930.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live fire actor.
/// * `position` - pointer to the three-float hit position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into an 8-byte sound sample, queues sound `0x268` via
/// `0x80198C30`, spawns `0x807F528C` through `0x8008F9F0`, and calls
/// `0x80162510`.
///
/// # Safety
/// `actor` and `position` must be valid.
///
/// # Confidence
/// high - the sound id, string and call order are explicit; the second
/// argument of `0x8006A4B0` is omitted by the decompiler but is still in `r4`
/// at the call site, so the caller's position is passed.
pub unsafe fn keronpa_fire_play_sound_effect_and_request_delete_806b2930(actor: usize, position: usize) {
    let mut sample = GuestLocal::new([0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, position);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x268,
        sample.as_ptr() as u32,
        0
    );
    abi_call5!(0x8008_F9F0, rel(0x807F_528Cu32), 0, position, 0, 0);
    abi_call1!(0x8016_2510, actor);
}

/// Decays the forward speed by 0.125 per frame, never below one.
///
/// # Original
/// `FUN_806b29c0`, `0x806b29c0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b29c0_FUN_806b29c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live fire actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the single update and the clamp are explicit.
pub unsafe fn keronpa_fire_decay_forward_speed_806b29c0(actor: usize) {
    let body = DBaseActor::at(actor);
    let floor = platform::read_f32(rel(0x807C_A9F4));
    let speed = body.forward_speed() - platform::read_f32(rel(0x807C_A9F0));
    body.set_forward_speed(speed);
    if speed < floor {
        body.set_forward_speed(floor);
    }
}

/// Class execute step: moves the actor through its interface, retires it when the collision probes
/// report a hit, and while its spawn byte is clear creates the model through the effect's create
/// slot.
///
/// # Original
/// `FUN_806b2ab0`, `0x806b2ab0`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2ab0_FUN_806b2ab0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x510`-byte fire actor from [`da_keronpa_fire_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Pokes the `+0x394` interface (virtual `+0x10`), queries it (virtual `+0x28`)
/// and the returned view (virtual `+0x14`); on a negative answer that
/// [`keronpa_fire_is_screen_culled_or_out_of_zone_806b2890`] confirms, retires the actor. While `+0xB` is clear, calls
/// the `+0x3DC` interface virtual `+0xA0` to create `Wm_en_keronpafire`.
///
/// # Safety
/// `actor`, its interfaces and the returned view must be live.
///
/// # Confidence
/// high - the virtual slots, the sign test and the six-argument spawn call are
/// explicit; the class name stays `// unknown:`.
pub unsafe fn da_keronpa_fire_execute(actor: usize) -> u32 {
    let fire = DaKeronpaFire::at(actor);
    let body = DBaseActor::at(actor);
    vmethod0(fire.unk_394_addr() as usize, 0x10);
    let view = vmethod0(fire.unk_394_addr() as usize, 0x28) as usize;
    let result = vmethod1(view, 0x14, rel(0x8082_C1D8));

    // observed: `(int)(-u | u) < 0` is the sign bit of the result.
    if (result as i32) < 0 && platform::in_frame(rel(0x806B_2890u32), || keronpa_fire_is_screen_culled_or_out_of_zone_806b2890(actor)) != 0 {
        abi_call1!(0x8016_2510, actor);
    }

    if !FBase::at(actor).delete_request() {
        let vtable = fire.unk_3dc() as usize;
        let function = platform::read_u32(vtable + 0xA0) as usize;
        abi_call6!(
            function,
            actor + 0x3DC,
            rel(0x807F_52A0u32),
            0,
            body.pos().addr as usize,
            0,
            body.scale().addr as usize
        );
    }
    1
}

/// State destructor: releases the registered state, and frees its storage when the flag is
/// positive.
///
/// # Original
/// `FUN_806b3240`, `0x806b3240`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3240_FUN_806b3240.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `state` - registered state object, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live.
///
/// # Confidence
/// high - the body is explicit; the owning registration is `// unknown:`.
pub unsafe fn s_f_state_virtual_id_da_keronpa_fire_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b3360` at `0x806B3360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3360_FUN_806b3360.c`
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

/// Forwards the state's execute call through its dispatch slot at +0x18.
///
/// # Original
/// - Ghidra: `FUN_806b3360` at `0x806B3360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3360_FUN_806b3360.c`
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
pub unsafe fn s_f_state_id_da_keronpa_fire_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b3390` at `0x806B3390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3390_FUN_806b3390.c`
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

/// Forwards the state's finalize call through its dispatch slot at +0x24.
///
/// # Original
/// - Ghidra: `FUN_806b3390` at `0x806B3390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3390_FUN_806b3390.c`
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
pub unsafe fn s_f_state_id_da_keronpa_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
