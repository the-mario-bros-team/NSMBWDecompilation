//! `daKeronpaFire_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Integrates the fire actor's velocity and grows or clamps its scale.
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
/// Decays the speed through [`fn_806b29c0`], advances `+0xAC`/`+0xB0` by the
/// speed times `+0x3D0`/`+0x3D4`, grows the three scale floats at
/// `+0xDC..+0xE4` while `+0x50C` is set, and reports a collision through
/// [`fn_806b2930`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - all arithmetic, both clamps and the collision call are explicit;
/// the lost `this` of `0x806B29C0` is reconstructed from `r3`.
pub unsafe fn da_keronpa_fire_execute_state_move(actor: usize) {
    // observed: the C prints `FUN_806b29c0();`; `r3` still holds the actor.
    fn_806b29c0(actor);

    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed();
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + speed * crate::game::layouts::DaKeronpaFire::at(actor as usize).unk_3d0());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + speed * crate::game::layouts::DaKeronpaFire::at(actor as usize).unk_3d4());

    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    if crate::game::layouts::DaKeronpaFire::at(actor as usize).unk_50c() != 0 {
        let growth = crate::game::layouts::DaKeronpaFire::at(actor as usize).unk_3d8() + platform::read_f32(crate::platform::rel(0x807C_AA10));
        crate::game::layouts::DaKeronpaFire::at(actor as usize).set_unk_3d8(growth);
        let limit = platform::read_f32(crate::platform::rel(0x807C_A9F4));
        let mut scale = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + growth;
        if growth <= zero && scale <= limit {
            crate::game::layouts::DaKeronpaFire::at(actor as usize).set_unk_50c(0);
            scale = limit;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(scale);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(scale);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(scale);
    }

    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    if abi_call1!(0x8006_DB30, actor + 0x1EC) != 0 {
        platform::in_frame(crate::platform::rel(0x806B_2930u32), || fn_806b2930(actor, position.as_ptr() as usize));
    }
}

/// Advances the limp/recover timer and the bob derived from `+0x506`.
///
/// Clears the limp flag and starts the recovery countdown when `+0x508` is set,
/// drains `+0xDC` by `0.125` while `+0x50A` is set, steps the `+0x506` angle by
/// `0x800` (clamping a negative result to `1.0`), and finally writes
/// `1.0 + 0.5 * sin(angle)` into the three bob floats.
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
    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    let step = platform::read_f32(crate::platform::rel(0x807C_A9FC));
    let one = platform::read_f32(crate::platform::rel(0x807C_A9F4));

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_508() != 0 {
        // observed: the virtual takes no explicit argument besides `this`.
        actor_method0(this, 0x98);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_508(0);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50a(1);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_50a() != 0 {
        let mut value = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + step;
        if value <= zero {
            crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50a(0);
            value = zero;
        }
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(value);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(value);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(value);
    }

    // observed: `lha 0x506`; a negative post-increment is clamped to 0 and 1.0.
    let mut angle = crate::game::layouts::DaKeronpaFire::at(this as usize).unk_506() as i16 as i32;
    if angle != 0 {
        angle += 0x800;
        // `extsh.`: the sign of the low halfword.
        if (angle as i16) < 0 {
            angle = 0;
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
        }
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_506(angle as u16);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_509() != 0 {
        // observed: reload the flag, store 0x800 into the angle, then reuse it.
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_509(0);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_506(0x800);
        angle = 0x800;
    }

    if angle as i16 != 0 {
        let sine = f32_of_f32(
            0x8023_7BD0,
            (angle as u16) as f32 * platform::read_f32(crate::platform::rel(0x807C_AA00)),
        );
        let bob = sine * platform::read_f32(crate::platform::rel(0x807C_AA04)) + one;
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(bob);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(bob);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(bob);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_50b() != 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_C1D8));
    }
}

/// Initialises the swinging base: clears the tri-float, seeds the sway factors
/// and dispatches the class vfunc.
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
    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(zero);
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d8(platform::read_f32(crate::platform::rel(0x807C_AA08)));

    // observed: plain class-vtable dispatch, no extra arguments.
    actor_method0(this, 0x9C);

    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() | 0x80);

    let phase = crate::game::layouts::DaKeronpaFire::at(this as usize).unk_504();
    let radians = phase as f32 * platform::read_f32(crate::platform::rel(0x807C_AA00));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d4(f32_of_f32(0x8023_7BD0, radians));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d0(f32_of_f32(0x8023_7C40, radians));

    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_AA0C)));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50c(1);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(4);
}


// ---------------------------------------------------------------------------
// Wave 22: the `Wm_en_keronpafire` actor (0x806B2730..0x806B3240)
// ---------------------------------------------------------------------------
//
// [`da_keronpa_fire_c_class_init`] allocates the `0x510`-byte object and installs vtable
// `0x807F52B8`; [`fn_806b2ab0`] spawns the model named
// `Wm_en_keronpafire` (`0x807F52A0`) and [`fn_806b2930`] plays the matching
// `Wm_mr_fireball_hit` sound. The class name is not in the module, so the
// attribution is `// inferred:` from the resource strings.

/// Builds the `0x510`-byte fire actor.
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
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_52B8));
        abi_call1!(0x802D_7AA0, actor + 0x3DC);
        platform::write_u32(actor + 0x3DC, 0x8032_9958);
        platform::write_u32(actor + 0x4F0, 0);
        platform::write_u32(actor + 0x4F4, 0);
        platform::write_u8(actor + 0x4F8, 0);
        platform::write_u8(actor + 0x4F9, 0);
        platform::write_u32(actor + 0x4FC, 0);
        platform::write_u32(actor + 0x500, 0);
        platform::write_u8(actor + 0x50B, 0);
    }
    actor
}

/// Probes both collision helpers with the actor position.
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
pub unsafe fn fn_806b2890(actor: usize) -> u32 {
    let mut filter = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x807C_A9E8)),
        platform::read_u32(crate::platform::rel(0x807C_A9E8)),
        platform::read_u32(crate::platform::rel(0x807C_A9EC)),
        platform::read_u32(crate::platform::rel(0x807C_A9EC)),
    ]);
    let mask = platform::read_u8(actor + 0x349) as u32;

    let mut hit = abi_call4!(
        0x800B_56E0,
        actor + 0xAC,
        crate::platform::rel(0x807C_A9D8u32),
        filter.as_mut_ptr() as u32,
        mask
    );
    if hit == 0 {
        hit = abi_call4!(
            0x8006_4DA0,
            actor,
            actor + 0xAC,
            crate::platform::rel(0x807C_A9D8u32),
            mask
        );
    }
    (hit != 0) as u32
}

/// Reports a fireball hit: plays sound `0x268`, spawns `Wm_mr_fireball_hit`
/// and retires the actor.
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
pub unsafe fn fn_806b2930(actor: usize, position: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, position);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x268,
        sample.as_ptr() as u32,
        0
    );
    abi_call5!(0x8008_F9F0, crate::platform::rel(0x807F_528Cu32), 0, position, 0, 0);
    abi_call1!(0x8016_2510, actor);
}

/// Decays the movement speed at `+0x10C` by `0x807CA9F0`, clamped at
/// `0x807CA9F4`.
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
pub unsafe fn fn_806b29c0(actor: usize) {
    let floor = platform::read_f32(crate::platform::rel(0x807C_A9F4));
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed() - platform::read_f32(crate::platform::rel(0x807C_A9F0));
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(speed);
    if speed < floor {
        crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(floor);
    }
}

/// Moves the fire actor, spawns its model while the spawn byte `+0xB` is
/// clear, and reports a hit when the collision object fires.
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
/// [`fn_806b2890`] confirms, retires the actor. While `+0xB` is clear, calls
/// the `+0x3DC` interface virtual `+0xA0` to create `Wm_en_keronpafire`.
///
/// # Safety
/// `actor`, its interfaces and the returned view must be live.
///
/// # Confidence
/// high - the virtual slots, the sign test and the six-argument spawn call are
/// explicit; the class name stays `// unknown:`.
pub unsafe fn fn_806b2ab0(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    let view = vmethod0(actor + 0x394, 0x28) as usize;
    let result = vmethod1(view, 0x14, crate::platform::rel(0x8082_C1D8));

    // observed: `(int)(-u | u) < 0` is the sign bit of the result.
    if (result as i32) < 0 && platform::in_frame(crate::platform::rel(0x806B_2890u32), || fn_806b2890(actor)) != 0 {
        abi_call1!(0x8016_2510, actor);
    }

    if platform::read_u8(actor + 0xB) == 0 {
        let vtable = crate::game::layouts::DaKeronpaFire::at(actor as usize).unk_3dc() as usize;
        let function = platform::read_u32(vtable + 0xA0) as usize;
        abi_call6!(
            function,
            actor + 0x3DC,
            crate::platform::rel(0x807F_52A0u32),
            0,
            actor + 0xAC,
            0,
            actor + 0xDC
        );
    }
    1
}

/// Destroys a state object of the fire-actor family and optionally frees it.
///
/// Same shape as [`s_f_state_virtual_id_da_kazan_rock_destruct`]; the state table that registers it is outside
/// this address window.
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
pub unsafe fn s_f_state_id_da_keronpa_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
