//! `daLiftZenShiro_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806e5ac0KindOut, ActUnk806e5ac0Source, DaLiftZenShiroUnk580, FBase};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaLiftZenShiro};
use crate::game::layouts::{DaLiftZenShiroCaptured, DaLiftZenShiroFound, DaLiftZenShiroPoint, DaLiftZenShiroSource};


/// Follows the captured actor and switches to the `Vanish` descriptor when it
/// enters `0x80B76B68`.
///
/// # Original
/// - Ghidra: `FUN_806e6530` at `0x806E6530` (268 bytes)
/// - Symbol: `daLiftZenShiro_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6530_FUN_806e6530.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`]; the capture handle is `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `+0x468` through `0x80162D00`; when it is gone, retires the actor via
/// `0x80064D10(this, 1)`. Otherwise it may advance the model slot `+0x1C`,
/// sets `+0xAC` to `+0x560` plus the capture's `+0x524` height, or `+0xB0` to
/// `+0x564` plus it (side `+0x593`),
/// copies `+0x528` into `+0x57C`, dispatches `0x8082E2D0` when the capture is in
/// `0x80B76B68`, and refreshes the range at `+0x46C`.
///
/// # Safety
/// `this` must be live; `0x8082E2D0` is `daLiftZenShiro_c`'s third state
/// descriptor, registered by [`register_lift_zen_shiro_states_806e6810`].
///
/// # Confidence
/// medium - every branch, offset and call is literal; the state id is named from
/// the registration table rather than from the local class, which is
/// `// unknown:`.
pub unsafe fn execute_state_move_806e6530(this: usize) {
    let captured = abi_call1!(0x8016_2D00, crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_468()) as usize;
    if captured == 0 {
        abi_call2!(0x8006_4D10, this, 1);
        return;
    }

    if DaLiftZenShiroUnk580::at(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_580() as usize).unk_c() != 0 {
        vmethod0(this + 0x3F0, 0x1C);
    }
    let lift = DaLiftZenShiroCaptured::at(captured).unk_524();
    if crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_593() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_560() + lift);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_564() + lift);
    }
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_57c(DaLiftZenShiroCaptured::at(captured).unk_528());

    if actor_state_is(captured, crate::platform::rel(0x80B7_6B68)) {
        set_actor_state(this, crate::platform::rel(0x8082_E2D0));
    }
    abi_call1!(0x8007_FDA0, this + 0x46C);
}

/// Installs the second `0x598`-byte lift state callback triple.
///
/// # Original
/// - Ghidra: `FUN_806e6640` at `0x806E6640` (76 bytes)
/// - Symbol: `daLiftZenShiro_c::initializeState_Vanish()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6640_FUN_806e6640.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Recomputes the range at `+0x46C` and writes `+0x584`/`+0x588`/`+0x58C` from
/// `0x807FD570`/`0x807FD574`/`0x807FD578`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the activation call and the three data words are literal.
pub unsafe fn initialize_state_vanish(this: usize) {
    abi_call1!(0x8007_F950, this + 0x46C);
    let first = platform::read_u32(crate::platform::rel(0x807F_D570));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_588(platform::read_u32(crate::platform::rel(0x807F_D574)));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_584(first);
    // observed: Ghidra names the third word `PTR_LAB_807fd578`, i.e. the
    // relocated pointer *stored at* that address, not the address itself.
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_58c(platform::read_u32(crate::platform::rel(0x807F_D578)));
}

/// Follows the captured actor and returns to the `Move` descriptor while it is
/// *not* in `0x80B76B68`.
///
/// # Original
/// - Ghidra: `FUN_806e66a0` at `0x806E66A0` (216 bytes)
/// - Symbol: `daLiftZenShiro_c::executeState_Vanish()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e66a0_FUN_806e66a0.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`]; the capture handle is `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors [`execute_state_move_806e6530`] but writes `0x8082E290` when the capture's state query
/// returns zero, and retires the actor when the capture is gone.
///
/// # Safety
/// `this` must be live; `0x8082E290` is `daLiftZenShiro_c`'s second state
/// descriptor, registered by [`register_lift_zen_shiro_states_806e6810`].
///
/// # Confidence
/// medium - every branch and offset is literal; the state id is named from the
/// registration table rather than from the local class, which is `// unknown:`.
pub unsafe fn execute_state_vanish_806e66a0(this: usize) {
    let captured = abi_call1!(0x8016_2D00, crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_468()) as usize;
    if captured == 0 {
        abi_call2!(0x8006_4D10, this, 1);
        return;
    }

    let lift = DaLiftZenShiroCaptured::at(captured).unk_524();
    if crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_593() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_560() + lift);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_564() + lift);
    }
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_57c(DaLiftZenShiroCaptured::at(captured).unk_528());

    if !actor_state_is(captured, crate::platform::rel(0x80B7_6B68)) {
        set_actor_state(this, crate::platform::rel(0x8082_E290));
    }
    abi_call1!(0x8007_FDA0, this + 0x46C);
}

/// Landing-smoke update: copies the peer state, seeds the effect and resets it.
///
/// # Original
/// - Ghidra: `FUN_806e6450` at `0x806E6450` (128 bytes)
/// - Symbol: `daLiftZenShiro_c::executeState_Searchparent()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6450_FUN_806e6450.c`
///
/// # Arguments
/// * `this` - actor: source record `+0x580`, interface `+0x394`, effect
///   `+0x46C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x806E5D60` answers non-zero it copies the record through
/// `0x806E5DC0`, calls `0x806E5FE0` with two floats and two words, dispatches
/// virtual slot `0x18` of the `+0x394` interface and resets `+0x46C`.
///
/// # Safety
/// `this` must be a live actor; `*(this+0x580)` must point at two readable
/// floats and `*(this+0x394)` at a vtable with a `0x18` slot.
///
/// # Confidence
/// medium - all three call sites, the stack out-parameter and both virtual
/// words are literal; `0x806E5D60` reads the `+0x592` kind from its argument `r3`
/// (see [`find_lift_zen_shiro_partner_806e5d60`]), and `0x8082E290` is a zero-fill cell.
pub unsafe fn execute_state_searchparent(this: usize) {
    // unknown: 0x806E5D60 returns the peer/sub-object pointer or 0. The callee
    // never reads r3, so the register still holds `this` here.
    let peer = abi_call1!(crate::platform::rel(0x806E_5D60), this) as usize;
    if peer != 0 {
        // observed: 0x806E5DC0 writes its third argument's target, so the
        // word is passed as a stack out-parameter.
        let mut state = crate::platform::GuestLocal::<u32>::new( 0u32);
        abi_call3!(crate::platform::rel(0x806E_5DC0), this, peer, (state.as_mut_ptr() as *mut u32));

        // observed: `lwz r5,1408(r31)` then `lfs f1,0(r5)` / `lfs f2,4(r5)`.
        let source = crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_580() as usize;
        call_f32x2_u32x2(
            crate::platform::rel(0x806E_5FE0),
            f32::from_bits(FBase::at(source).id()),
            DaLiftZenShiroPoint::at(source).y(),
            this as u32,
            *state,
        );

        // unknown: 0x8082E290 is a zero-fill cell passed to the interface.
        let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call2!(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8082_E290u32)
        );

        // unknown: 0x8007FDA0 resets the effect block at this+0x46C.
        abi_call1!(0x8007_FDA0, this + 0x46C);
    }
}

/// Runs the lift's collision-range registration and installs the motion record
/// at `+0x584`.
///
/// [`activate_lift_zen_shiro_range_806e60d0`] registers the three-phase range block and the three
/// callbacks; this body then copies the three-word constant record at
/// `0x807FD564` into `+0x584..+0x58C`. That record is `{ 0, -1, 0x806E5F30 }`,
/// the per-frame matrix writer of the same `0x598`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_806e64d0` at `0x806E64D0` (72 bytes)
/// - Symbol: `daLiftZenShiro_c::initializeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e64d0_FUN_806e64d0.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`activate_lift_zen_shiro_range_806e60d0`], then writes `0` to `+0x584`, `-1` to `+0x588` and
/// the matrix writer `0x806E5F30` to `+0x58C`.
///
/// # Safety
/// `this` must be live and the range callbacks of [`activate_lift_zen_shiro_range_806e60d0`] must be
/// valid entry points.
///
/// # Confidence
/// high - the three loaded words were re-read from the REL
/// (`0x807FD564 = 0`, `0x807FD568 = -1`, `0x807FD56C = 0x806E5F30`) and the
/// stores are unswapped (`+0x584` gets the first word, `+0x588` the second).
pub unsafe fn initialize_state_move_806e64d0(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806E_60D0u32), || activate_lift_zen_shiro_range_806e60d0(this));

    // observed: `lwzu r3,-0xd564(r4)` / `lwz r0,4(r4)` / `lwz r0,8(r4)`.
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_584(0);
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_588(0xFFFF_FFFF);
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_58c(crate::platform::rel(0x806E_5F30));
}


/// Registers the three `daLiftZenShiro_c` states: `Search`, `Move`, `Vanish`.
///
/// # Original
/// `FUN_806E6810`, `0x806E6810`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e6810_FUN_806e6810.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds three 0x30-byte descriptors sharing vtable `0x807FD750` and callback
/// `0x806E6A90`, then pushes them through [`push_registry_node_80600160`]. The
/// `0x802DCD74`/`0x802DCDC0` prologue/epilogue pseudo-calls are omitted.
///
/// # Safety
/// The REL data/string blocks and the BSS descriptors must be readable and
/// writable; run once.
///
/// # Confidence
/// high - all three state strings and every data address are explicit.
pub unsafe fn register_lift_zen_shiro_states_806e6810() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    register_state_desc(
        crate::platform::rel(0x8082_E250),
        crate::platform::rel(0x807F_D6E4),
        crate::platform::rel(0x807F_D750),
        crate::platform::rel(0x807F_D678),
        crate::platform::rel(0x806E_6A90),
        crate::platform::rel(0x8082_E240),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E290),
        crate::platform::rel(0x807F_D70C),
        crate::platform::rel(0x807F_D750),
        crate::platform::rel(0x807F_D69C),
        crate::platform::rel(0x806E_6A90),
        crate::platform::rel(0x8082_E280),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E2D0),
        crate::platform::rel(0x807F_D72C),
        crate::platform::rel(0x807F_D750),
        crate::platform::rel(0x807F_D6C0),
        crate::platform::rel(0x806E_6A90),
        crate::platform::rel(0x8082_E2C0),
    );
}

/// Loads the `lift_zen_shiro` model with a caller-selected pane and optional
/// animation.
///
/// # Original
/// `FUN_806E5DF0`, `0x806E5DF0`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e5df0_FUN_806e5df0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, animation `+0x430`.
/// * `pane` - pane/name pointer from the caller.
/// * `animation_name` - optional animation pointer; `0` skips the animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_zen_shiro_807fd548` from
/// `s_g3d_lift_zen_shiro_brres_807fd52c`, binds the model with priority
/// `0x20`, and when `animation_name != 0` binds that animation with
/// `0x801650D0`/`0x801651F0`, applies the `0x807CBD20` speed and the
/// `0x807CBD24` parameter.
///
/// # Safety
/// Both name pointers must be valid strings; `actor` must be live.
///
/// # Confidence
/// medium - the optional branch and all constants are explicit; the caller's
/// pane and animation roles are `// inferred:` from the two name arguments.
pub unsafe fn load_lift_zen_shiro_model_806e5df0(actor: usize, pane: u32, animation_name: u32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_D548u32),
        crate::platform::rel(0x807F_D52Cu32)
    );
    DaLiftZenShiro::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftZenShiro::OFFSET_BRRES_RESOURCE, pane);
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    if animation_name != 0 {
        let animation = abi_call2!(0x8023_A0B0, actor + DaLiftZenShiro::OFFSET_BRRES_RESOURCE, animation_name);
        // observed: `&local_24` and `&local_28` expose [model, model] and
        // [animation, model].
        let mut model_source = crate::platform::GuestLocal::new( [model, model]);
        let mut animation_source = crate::platform::GuestLocal::new( [animation, model]);
        abi_call5!(
            0x8016_50D0,
            actor + DaLiftZenShiro::OFFSET_ANIM_MOVER,
            model_source.as_mut_ptr() as u32,
            animation_source.as_mut_ptr() as u32,
            actor + 0x3D0,
            0
        );
        let mut animation_slot = crate::platform::GuestLocal::new( [animation]);
        abi_call4!(
            0x8016_51F0,
            actor + DaLiftZenShiro::OFFSET_ANIM_MOVER,
            actor + 0x3F0,
            animation_slot.as_mut_ptr() as u32,
            0
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_BD20)),
            (actor + 0x3F0) as u32,
            (actor + DaLiftZenShiro::OFFSET_ANIM_MOVER) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_BD24)),
            (actor + DaLiftZenShiro::OFFSET_ANIM_MOVER) as u32,
        );
    }
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Searches the actor list for the object whose kind byte matches `+0x592`.
///
/// # Original
/// - Ghidra: `FUN_806E5D60` at `0x806E5D60` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5d60_FUN_806e5d60.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_shiro` actor whose `+0x592` byte is the wanted
///   kind (the same class as the loader [`load_lift_zen_shiro_model_806e5df0`]).
///
/// # Returns
/// The matching actor, or `0` when the walk ends.
///
/// # Side effects
/// Only the walk through `0x80162D50(0x1C0, previous)`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// medium - the `0x1C0` size filter, the `+0x04` high-byte compare and the
/// `+0x592` source are literal; the `0x80162D50` role is `// inferred:` from
/// the previous-result chaining.
pub unsafe fn find_lift_zen_shiro_partner_806e5d60(actor: usize) -> usize {
    let mut found = 0usize;
    loop {
        found = abi_call2!(0x8016_2D50, 0x1C0, found) as usize;
        if found == 0 {
            return 0;
        }
        if DaLiftZenShiro::at(actor).wanted_kind() == (DaLiftZenShiroFound::at(found as usize).unk_4() >> 24) as u8 {
            return found;
        }
    }
}

/// Copies a spawn descriptor into the `lift_zen_shiro` actor and writes its
/// four-bit kind to `kind_out`.
///
/// # Original
/// - Ghidra: `FUN_806E5DC0` at `0x806E5DC0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5dc0_FUN_806e5dc0.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_shiro` actor; fields `+0x468`, `+0x57C`,
///   `+0x593`.
/// * `source` - descriptor record; word `+0x00`, word `+0x528`, byte `+0x5A1`,
///   flags `+0x04`.
/// * `kind_out` - receives `(flags >> 4) & 0xF`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three actor fields and the extracted kind word.
///
/// # Safety
/// `source` must be a readable descriptor and `kind_out` a writable word.
///
/// # Confidence
/// high - every load, store and the mask are literal.
pub unsafe fn copy_lift_zen_shiro_spawn_806e5dc0(actor: usize, source: usize, kind_out: usize) {
    let record = DaLiftZenShiroSource::at(source).unk_528();
    let flag = DaLiftZenShiroSource::at(source).unk_5a1();
    let flags = DaLiftZenShiroSource::at(source).unk_4();
    DaLiftZenShiro::at(actor).set_unk_468(ActUnk806e5ac0Source::at(source).unk_0());
    DaLiftZenShiro::at(actor).set_unk_57c(record);
    DaLiftZenShiro::at(actor).set_unk_593(flag);
    ActUnk806e5ac0KindOut::at(kind_out).set_unk_0((flags >> 4) & 0xF);
}

/// Allocates and constructs the `0x598`-byte lift whose state ids are
/// `0x8082E290`/`0x8082E2D0`.
///
/// # Original
/// - Ghidra: `FUN_806e5ac0` at `0x806E5AC0` (140 bytes)
/// - Symbol: `daLiftZenShiro_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5ac0_FUN_806e5ac0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x598` bytes; installs vtable `0x807FD580`, initialises the model
/// instance at `+0x3D0`, clears `+0x3EC`, builds the animation object at
/// `+0x3F0`, constructs the mover block at `+0x430` and gives it the vtable
/// `0x807E3E98`, then builds the collision block at `+0x46C`.
///
/// # Safety
/// The allocator and the three constructors must be initialised.
///
/// # Confidence
/// high - the size, vtable, offsets and all five constructor calls are literal;
/// only the `this` of the argument-less `0x80066FC0` is inferred.
pub unsafe fn class_init_806e5ac0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x598) as usize;
    if actor != 0 {
        // observed: the C prints `func_0x80066fc0()`; the base constructor takes
        // the new object in r3.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_D580));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        DaLiftZenShiro::at(actor).set_brres_resource(0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        abi_call1!(0x8016_8D10, actor + DaLiftZenShiro::OFFSET_ANIM_MOVER);
        DaLiftZenShiro::at(actor).set_anim_mover(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x8007_F7A0, actor + 0x46C);
    }
    actor
}

/// Rebuilds the model matrix and animation angles of the `0x598`-byte lift.
///
/// The world position is read through `0x8006CED0`, the transform is built at
/// `+0x7C`, the animation angle comes from the actor's own `+0x590` word, and the
/// model object at `+0x3F0` receives the matrix and the `+0xDC` scale before its
/// update slot `+0x14` runs. The angle goes to the matrix first, through `0x8016EEF0`.
///
/// # Original
/// - Ghidra: `FUN_806e5f30` at `0x806E5F30` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5f30_FUN_806e5f30.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform at `+0x7C` and drives the model object at `+0x3F0`
/// (`0x8016A170`, `0x8016A150`, vtable `+0x14`).
///
/// # Safety
/// `this` must be live and `+0x3F0` must hold an initialised model object.
///
/// # Confidence
/// high - the call order, the angle word and the slot are literal.
pub unsafe fn rebuild_lift_zen_shiro_matrix_806e5f30(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr(), this);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_590()]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, this + 0x3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x3F0, this + DBaseActor::OFFSET_SCALE);
    vmethod0(this + 0x3F0, 0x14);
}

/// Stores one travel pair and clears the two motion accumulators.
///
/// # Original
/// - Ghidra: `FUN_806e5fc0` at `0x806E5FC0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5fc0_FUN_806e5fc0.c`
///
/// # Arguments
/// * `forward` - first travel component.
/// * `lateral` - second travel component, stored negated.
/// * `this` - live actor from [`class_init_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x56C`/`+0x570` (both `0x807CBD20`) and `+0x574`/`+0x578`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - four stores and one shared constant are literal. Both scalar
/// arguments are loaded with `lfs` at the call sites, so they are single
/// precision even though the unprototyped callee prints `double`.
pub unsafe fn set_travel_pair_and_clear_fields_806e5fc0(forward: f32, lateral: f32, this: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_BD20));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_56c(f32::from_bits(zero));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_570(f32::from_bits(zero));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_574(forward);
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_578(-lateral);
}

/// Places the four corner positions of the `0x598`-byte lift for one index.
///
/// The `0x807CBD28` scale multiplies both arguments into the `+0x550..+0x55C`
/// quad, then the `0x807CBD38` step times the index extends one edge either
/// along x or along z depending on the side flag at `+0x593`.
///
/// # Original
/// - Ghidra: `FUN_806e5fe0` at `0x806E5FE0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5fe0_FUN_806e5fe0.c`
///
/// # Arguments
/// * `forward` - first size component.
/// * `lateral` - second size component; stored negated in the corner quad.
/// * `this` - live actor from [`class_init_806e5ac0`].
/// * `index` - unsigned slot index scaled by `0x807CBD38`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x550..+0x55C`, `+0x318..+0x324` and `+0xD0`/`+0xD4`/`+0xD8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - all six constants, the side test and both store blocks are literal.
pub unsafe fn set_lift_zen_shiro_extents_806e5fe0(forward: f32, lateral: f32, this: usize, index: u32) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_BD28));
    DaLiftZenShiro::at(this).set_corner_0(scale * forward);
    DaLiftZenShiro::at(this).set_corner_1(scale * -lateral);
    DaLiftZenShiro::at(this).set_corner_2(scale * forward);
    DaLiftZenShiro::at(this).set_corner_3(scale * lateral);

    // observed: the C's `(double)CONCAT44(0x43300000, index) - 0x807CBD40` is
    // the unsigned-int-to-double trick, i.e. the index itself.
    let step = (f64::from_bits(0x4330_0000_0000_0000 | index as u64) - read_f64(crate::platform::rel(0x807C_BD40)))
        as f32
        * platform::read_f32(crate::platform::rel(0x807C_BD38));

    let edge_z = platform::read_f32(crate::platform::rel(0x807C_BD34));
    let edge_x = platform::read_f32(crate::platform::rel(0x807C_BD3C));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BD2C))));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BD30))));
    if crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_593() == 0 {
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(edge_x);
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(edge_z + step);
    } else {
        crate::game::layouts::DActor::at(this as usize).visible_size().set_x(edge_z);
        crate::game::layouts::DActor::at(this as usize).visible_size().set_y(edge_x + step);
    }

    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BD20))));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(scale * forward);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(scale * -lateral);
}

/// Registers the three-phase collision range of the `0x598`-byte lift.
///
/// The four range limits are the travel pair stored at `+0x56C..+0x578`, the
/// range block lives at `+0x46C`, and three callbacks are installed at
/// `+0x4B8`/`+0x4BC`/`+0x4C0` before the block is activated.
///
/// # Original
/// - Ghidra: `FUN_806e60d0` at `0x806E60D0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e60d0_FUN_806e60d0.c`
///
/// # Arguments
/// * `this` - live actor from [`class_init_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8007FA40` with `0x806E5B50`/`0x806E5BB0`/`0x806E5C10`, writes the
/// three callback words, sets `+0x53C` and activates `+0x46C`.
///
/// # Safety
/// `this` must be live and the three callbacks must be valid entry points.
///
/// # Confidence
/// high - the twelve arguments, the three callback addresses and the activation
/// call are literal.
pub unsafe fn activate_lift_zen_shiro_range_806e60d0(this: usize) {
    call_f64x4_u32x8(
        0x8007_FA40,
        crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_56c() as f64,
        crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_570() as f64,
        crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_574() as f64,
        crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_578() as f64,
        (this + 0x46C) as u32,
        this as u32,
        crate::platform::rel(0x806E_5B50),
        crate::platform::rel(0x806E_5BB0),
        crate::platform::rel(0x806E_5C10),
        3,
        0,
        0,
    );
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_4b8(crate::platform::rel(0x806E_5CA0));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_4bc(crate::platform::rel(0x806E_5CD0));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_4c0(crate::platform::rel(0x806E_5D00));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_53c(1);
    abi_call1!(0x8007_F900, this + 0x46C);
}

/// Fourth `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806e6a90` at `0x806E6A90` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6a90_FUN_806e6a90.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - identical to [`destroy_state_object_806e0720`] except the branch words
/// (`0x4BA78D49`, `0x4BBD27B9`).
pub unsafe fn destroy_lift_zen_shiro_state_806e6a90(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806e6bb0` at `0x806E6BB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6bb0_FUN_806e6bb0.c`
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
pub unsafe fn call_interface_slot_18_806e6bb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e6be0` at `0x806E6BE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6be0_FUN_806e6be0.c`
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
pub unsafe fn call_interface_slot_24_806e6be0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
