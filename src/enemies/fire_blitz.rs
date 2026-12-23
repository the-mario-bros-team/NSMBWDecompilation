//! `daFireBlitz_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaFireBlitz, FBase, FireBlitzWorldRecord};

/// Float stamped into the +0xD0..+0xD8 vector (fire_blitz_init_actor_8067af10); also copied into +0x3FC by the constructor.
const SCALE: usize = 0x807C_9478;
/// Float written to +0x318 and +0x31C (fire_blitz_init_actor_8067af10).
const LIMIT: usize = 0x807C_94C4;
/// Float 120.0 stored at +0x3FC (fire_blitz_snapshot_pos_and_forward_8067b160).
const CONST_120: usize = 0x807C_94C8;
/// Effect name 'Wm_mr_fireball_hit' passed to 0x8008F9F0 (fire_blitz_spawn_hit_effect_and_arm_8067b380).
const FIREBALL_HIT_EFFECT: usize = 0x807E_C140;

/// Dispatches vtable slot `+0x98` and latches `+0x408 = 10`.
///
/// # Original
/// - Ghidra: `FUN_8067b420` at `0x8067B420` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b420_FUN_8067b420.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `*(*(this + 0x60) + 0x98)(this)` and writes `10` at `+0x408`.
///
/// # Safety
/// The `+0x60` vtable must be live.
///
/// # Confidence
/// high - the two-level slot load, the `bctrl`, the `li r0,10` and the store
/// are literal.
pub unsafe fn da_fire_blitz_initialize_state_vanish(this: usize) {
    let blitz = DaFireBlitz::at(this);
    actor_method0(this, 0x98);
    blitz.set_unk_408(10);
}


/// Registers the four `daFireBlitz_c` states.
///
/// The states are `StateID_Move`, `StateID_Vanish`, `StateID_EatIn` and
/// `StateID_EatNow`. All four share vtable `0x807EC358`, the destructor
/// `0x8067B8F0`, and consecutive nine-word parameter blocks starting at
/// `0x807EC24C` (stride `0x24`). Link nodes sit at `descriptor - 0x10`.
///
/// # Original
/// `FUN_8067B5B0`, `0x8067B5B0`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/8067b5b0_FUN_8067b5b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four 0x30-byte state descriptors and pushes their nodes onto the
/// global registry.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state name, parameter address and the vtable are explicit.
pub unsafe fn fire_blitz_register_states_8067b5b0() {
    register_state_desc(
        crate::platform::rel(0x8082_A358),
        crate::platform::rel(0x807E_C2DC),
        crate::platform::rel(0x807E_C358),
        crate::platform::rel(0x807E_C24C),
        crate::platform::rel(0x8067_B8F0),
        crate::platform::rel(0x8082_A348),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A398),
        crate::platform::rel(0x807E_C2F8),
        crate::platform::rel(0x807E_C358),
        crate::platform::rel(0x807E_C270),
        crate::platform::rel(0x8067_B8F0),
        crate::platform::rel(0x8082_A388),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A3D8),
        crate::platform::rel(0x807E_C318),
        crate::platform::rel(0x807E_C358),
        crate::platform::rel(0x807E_C294),
        crate::platform::rel(0x8067_B8F0),
        crate::platform::rel(0x8082_A3C8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_A418),
        crate::platform::rel(0x807E_C338),
        crate::platform::rel(0x807E_C358),
        crate::platform::rel(0x807E_C2B8),
        crate::platform::rel(0x8067_B8F0),
        crate::platform::rel(0x8082_A408),
    );
}

/// Destroys one registered `daFireBlitz_c` state object.
///
/// # Original
/// `FUN_8067B8F0`, `0x8067B8F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8067b8f0_FUN_8067b8f0.c`.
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
pub unsafe fn fire_blitz_state_dtor_8067b8f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Wave 20: actor constructors (0x8067AE50..0x80694640)
//
// Eleven heap-allocating constructors from the same stage-actor range. They
// allocate with `0x801628C0`, run the in-place base constructor `0x80066FC0`
// (Ghidra drops its `this` argument), install the class vtable at `+0x60` and
// initialise the class-specific sub-objects. The class identity of the unnamed
// bodies is `// unknown:`; only the adjacent loader strings suggest a family.
// ---------------------------------------------------------------------------

/// Allocates `0x540` bytes and constructs an unnamed actor with a resource
/// accessor and a helper object.
///
/// # Original
/// `FUN_8067AE50`, `0x8067AE50`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/8067ae50_FUN_8067ae50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807EC158` at `+0x60`, initialises the accessor at
/// `+0x3D0`, stores the function pointer `0x80317860` at `+0x3EC`, copies
/// `DAT_807c9478` to `+0x3FC`, zeroes `+0x400..+0x410`, then builds the helper
/// at `+0x414` and zeroes `+0x528..+0x538`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - allocation, vtable and every store are explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_fire_blitz_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x540) as usize;
    let object_blitz = DaFireBlitz::at(object as usize);
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + VPTR, crate::platform::rel(0x807E_C158));
        abi_call1!(0x8006_9020, object_blitz.mover_allocator_addr() as usize);
        platform::write_u32(object_blitz.mover_addr() as usize, 0x8031_7860);
        object_blitz.set_unk_3fc(f32::from_bits(platform::read_u32(crate::platform::rel(SCALE))));
        object_blitz.set_unk_400(0);
        object_blitz.set_unk_404(0);
        object_blitz.set_hit_armed(0);
        object_blitz.set_unk_410(0);
        // unknown: 0x802D7AA0 initialises the helper object at +0x414.
        abi_call1!(0x802D_7AA0, object_blitz.helper_addr() as usize);
        platform::write_u32(object_blitz.helper_addr() as usize, 0x8032_9958);
        object_blitz.set_unk_528(0);
        object_blitz.set_unk_52c(0);
        object_blitz.set_unk_530(0);
        object_blitz.set_unk_531(0);
        object_blitz.set_unk_534(0);
        object_blitz.set_unk_538(0);
    }
    object
}

/// Initialises a world-map actor: flag byte, three sub-object bindings, scales.
///
/// Runs `0x8067B140(this)`, writes `(*(u32*)(this+4) & 1) ^ 1` into `+0x348`,
/// binds the `+0x1EC`/`+0x148` sub-objects through `0x8006D090`/`0x8008C3E0`,
/// stores `this+0x2DC` at `+0x23C`, then stamps three `0xD0..0xD8` floats with
/// the `0x807C9478` constant, two `0x318..0x31C` floats with `0x807C94C4` and
/// the byte `4` at `+0x36D`.
///
/// # Original
/// - Ghidra: `FUN_8067af10` at `0x8067AF10` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067af10_FUN_8067af10.c`
///
/// # Arguments
/// * `this` - actor: object base for every field and both sub-objects.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Four calls, seven stores and one virtual call on the `+0x394` sub-object.
///
/// # Safety
/// `this` must be a live actor and both sub-object vtables must be valid.
///
/// # Confidence
/// medium - every offset, constant and call argument is literal; the meanings of
/// the two binding calls and of the `0x8082A358` argument are inferred.
pub unsafe fn fire_blitz_init_actor_8067af10(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    // unknown: 0x8067B140(this) sets up the actor's shared state.
    abi_call1!(crate::platform::rel(0x8067_B140), this);

    // observed: `lwz` / `rlwinm 0,31,31` / `xori 1` / `stb`.
    act.set_facing((fbase.params() as u8 & 1) ^ 1);

    // unknown: 0x8006D090(this+0x1EC, this, 0x807C947C, 0x807C9488,
    // 0x807C9494) binds the collision/animation sub-object.
    abi_call5!(
        0x8006_D090,
        act.bc().addr as usize,
        this,
        crate::platform::rel(0x807C_947Cu32),
        crate::platform::rel(0x807C_9488u32),
        crate::platform::rel(0x807C_9494u32)
    );
    act.bc().set_unk_50(act.rc().addr);

    // unknown: 0x8008C3E0(this+0x148, this, 0x807C94A0) binds the model
    // sub-object; 0x8008C330(this+0x148) finalises it.
    abi_call3!(0x8008_C3E0, act.cc().addr as usize, this, crate::platform::rel(0x807C_94A0u32));
    abi_call1!(0x8008_C330, act.cc().addr as usize);

    let scale = platform::read_f32(crate::platform::rel(SCALE));
    let limit = platform::read_f32(crate::platform::rel(LIMIT));
    body.center_offset().set_x(scale);
    body.center_offset().set_y(scale);
    body.center_offset().set_z(scale);
    act.set_unk_36d(4);
    act.visible_size().set_x(limit);
    act.visible_size().set_y(limit);

    // observed: slot 0x18 of the sub-object's vtable at `this+0x394`.
    let vtable = platform::read_u32(this + STATE_MGR) as usize;
    abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        this + STATE_MGR,
        crate::platform::rel(0x8082_A358u32)
    );
    1
}

/// Starts the attached mover through the `+0x3EC` member's `+0x08` slot.
///
/// Seven words: load the vtable at `this + 0x3EC`, set `r4 = this + 0x3D0` and
/// `r5 = 2`, load slot `+0x08`, then `bctr` with `r3 = this + 0x3EC`. The
/// member is the same sub-object family that
/// `docs/COVERAGE_WAVE22_BASES.md` records around `0x8067B160`, whose body
/// copies the position `+0xAC..+0xB8` into `+0x3F0..+0x3FC` and then dispatches
/// through the same table.
///
/// # Original
/// - Ghidra: `FUN_8067b140` at `0x8067B140` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b140_FUN_8067b140.c`
///
/// # Arguments
/// * `this` - owner object; member vtable at `+0x3EC`, argument block
///   `+0x3D0`.
///
/// # Returns
/// Nothing (the binary tail-calls, so the callee's return is discarded here).
///
/// # Side effects
/// Whatever the `+0x08` slot does; this thunk itself writes nothing.
///
/// # Safety
/// `this + 0x3EC` must hold a vtable whose `+0x08` entry accepts
/// `(member, this + 0x3D0, 2)`.
///
/// # Confidence
/// medium - the vtable load, the slot, both arguments and the `bctr` are
/// literal; the callee is only reachable through the table, so its behaviour is
/// unknown. Ghidra could not recover the indirect branch
/// (`WARNING: Could not recover jumptable at 0x8067B158`).
pub unsafe fn call_slot_8_8067b140(this: usize) {
    let blitz = DaFireBlitz::at(this);
    vmethod2(blitz.mover_addr() as usize, 8, blitz.mover_allocator_addr(), 2);
}

/// Runs the actor's `+0x98` class message and rebinds its `+0x394` member.
///
/// Two virtual calls: `(*(this + 0x60) + 0x98)(this)` and
/// `(*(this + 0x394) + 0x18)(this + 0x394, 0x8082A3D8)`. `0x8082A3D8` is inside
/// this REL's BSS (`0x80822900..0x80834D84`), i.e. a runtime-built label, not a
/// ROM string.
///
/// # Original
/// - Ghidra: `FUN_8067b200` at `0x8067B200` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b200_FUN_8067b200.c`
///
/// # Arguments
/// * `this` - owner object; class vtable `+0x60`, member vtable `+0x394`.
///
/// # Returns
/// Nothing; the `+0x98` result is discarded.
///
/// # Side effects
/// Whatever the two slots do; this body itself writes nothing.
///
/// # Safety
/// `this` must be live and both vtables must hold the cited entries.
///
/// # Confidence
/// high - the two vtable loads, both slots (`0x98`, `0x18`), the
/// `this + 0x394` receiver and the BSS pointer are literal. `observed:` Ghidra
/// prints the first call with no arguments, but `r3` is never reloaded after the
/// prologue, so the receiver is `this`.
pub unsafe fn call_actor_vslot98_then_state_mgr_slot18_8067b200(this: usize) {
    actor_method0(this, 0x98);
    vmethod1(this + STATE_MGR, 0x18, crate::platform::rel(0x8082_A3D8));
}

/// Tests whether the `+0xAC` float lies in the world `+0x38` window.
///
/// # Original
/// - Ghidra: `FUN_8067b1c0` at `0x8067B1C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b1c0_FUN_8067b1c0.c`
///
/// # Arguments
/// * `this` - object with the tested float at `+0xAC`.
///
/// # Returns
/// `1` when `low <= value <= low + span`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80429E00` world record must be live.
///
/// # Confidence
/// high - the two `fcmpo`/`cror` pairs implement the inclusive window, and the
/// `+0x38`/`+0x40` fields and `1`/`0` results are literal.
pub unsafe fn fire_blitz_is_x_in_window_8067b1c0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let world = platform::read_u32(0x8042_9E00) as usize;
    let world_rec = FireBlitzWorldRecord::at(world as usize);
    let low = world_rec.window_low();
    let high = low + world_rec.window_span();
    let value = body.pos().x();
    if low <= value && value <= high {
        1
    } else {
        0
    }
}

/// Snapshots the position into `+0x3F0..+0x3FC` and forwards it to the
/// `+0x3EC` object's virtual `+0xC`.
///
/// # Original
/// - Ghidra: `FUN_8067b160` at `0x8067B160` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b160_FUN_8067b160.c`
///
/// # Arguments
/// * `this` - owner of the position `+0xAC..+0xB4` and the embedded object at
///   `+0x3EC` whose vtable pointer sits at that same address.
///
/// # Returns
/// Nothing; the virtual call is a tail branch (`bcctr`).
///
/// # Side effects
/// Copies `+0xAC`/`+0xB0`/`+0xB4` into `+0x3F0`/`+0x3F4`/`+0x3F8`, stores the
/// `120.0` constant at `+0x3FC`, then calls
/// `*(*(this + 0x3EC) + 0xC)(this + 0x3EC, x, y, z)`.
///
/// # Safety
/// `this` must be live and `this + 0x3EC` must hold a vtable with a valid
/// slot `+0xC`.
///
/// # Confidence
/// high - the three `lfs`/`stfs` pairs, the `0x807C_94C8` word (`120.0`,
/// `0x42F00000`), the `lwzu r12,0x3ec(r3)` (which also makes `r3 = this+0x3EC`
/// the callee's `this`) and `lwz r12,0xc(r12)` are literal. The three
/// `stfs f1..f3,8(r1)` stores are dead spills: the same values already sit in
/// `f1..f3` at the `bcctr`. Slot is a byte offset, as for [`vmethod0`].
pub unsafe fn fire_blitz_snapshot_pos_and_forward_8067b160(this: usize) {
    let blitz = DaFireBlitz::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    blitz.position_snapshot().set_x(x);
    blitz.position_snapshot().set_y(y);
    blitz.position_snapshot().set_z(z);
    blitz.set_unk_3fc(platform::read_f32(crate::platform::rel(CONST_120))); // 120.0

    let object = blitz.mover_addr() as usize;
    let vtable = ptr_at(object);
    let function = ptr_at(vtable + 0xC);
    call_f32x3_u32(function, x, y, z, object as u32);
}

/// Reports a fireball hit: spawns `Wm_mr_fireball_hit` and arms `+0x40C`.
///
/// # Original
/// - Ghidra: `FUN_8067b380` at `0x8067B380` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067b380_FUN_8067b380.c`
///
/// # Arguments
/// * `this` - the fireball actor; the `+0xAC` position is handed to the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008_F9F0(0x807E_C140, 0, this + 0xAC, 0, 0)` and sets
/// `*(u32*)(this + 0x40C) = 1`.
///
/// # Safety
/// `this` must be live and the effect system must accept the five arguments.
///
/// # Confidence
/// high - the string at `0x807E_C140` was read from the ELF
/// (`"Wm_mr_fireball_hit"`), the five `r3..r7` arguments, the `addi r5,r31,172`
/// and the `li r0,1` store are literal.
pub unsafe fn fire_blitz_spawn_hit_effect_and_arm_8067b380(this: usize) {
    let blitz = DaFireBlitz::at(this);
    let body = DBaseActor::at(this);
    // observed: the C's `s_Wm_mr_fireball_hit_807ec140` is the REL string at
    // 0x807E_C140.
    abi_call5!(0x8008_F9F0, crate::platform::rel(FIREBALL_HIT_EFFECT as u32), 0, body.pos().addr as usize, 0, 0);
    blitz.set_hit_armed(1);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8067ba10` at `0x8067BA10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ba10_FUN_8067ba10.c`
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
/// - Ghidra: `FUN_8067ba10` at `0x8067BA10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ba10_FUN_8067ba10.c`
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
pub unsafe fn s_f_state_id_da_fire_blitz_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067ba40` at `0x8067BA40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ba40_FUN_8067ba40.c`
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
/// - Ghidra: `FUN_8067ba40` at `0x8067BA40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ba40_FUN_8067ba40.c`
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
pub unsafe fn s_f_state_id_da_fire_blitz_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
