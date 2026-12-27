//! `daLiftRideMove_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DActorState, DaLiftRideMove, FBase};
use crate::game::layouts::{DaLiftRideMoveObject};
use crate::game::layouts::{DaLiftRideMoveNode};


/// Attaches every standing rider to the `0x590`-byte lift and flags the rest.
///
/// # Original
/// - Ghidra: `FUN_806d8860` at `0x806D8860` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8860_FUN_806d8860.c`
///
/// # Arguments
/// * `actor` - lift actor; rider chain `+0x518`, free flag `+0x58C`.
///
/// # Returns
/// `1` when at least one rider was attached, `0` otherwise (the C's
/// `(uint)-iVar2 >> 31`).
///
/// # Side effects
/// For every player-state `1`/`2` rider, calls `0x80056370(rider, actor, 1)`
/// when `+0x58C` is clear; every other rider gets bit `4` set in `+0x34A`.
///
/// # Safety
/// `actor` must be live and every chained rider valid.
///
/// # Confidence
/// high - the chain walk, the two states, the attach call and the flag bit are
/// literal; the attach callee's role is inferred from its three arguments.
pub unsafe fn flag_ride_move_riders_806d8860(actor: usize) -> u32 {
    let mut attached = 0u32;
    let mut node = crate::game::layouts::DaLiftRideMove::at(actor as usize).unk_518() as usize;

    while node != 0 {
        let rider = DaLiftRideMoveNode::at(node).unk_4() as usize;
        let state = DActor::at(rider).kind();
        if state == 1 || state == 2 {
            if crate::game::layouts::DaLiftRideMove::at(actor as usize).unk_58c() == 0 {
                abi_call3!(0x8005_6370, rider, actor, 1);
                attached = 1;
            }
        } else {
            let flags = DActor::at(rider).unk_34a();
            DActor::at(rider).set_unk_34a(flags | 4);
        }
        node = DaLiftRideMoveNode::at(node).unk_c() as usize;
    }

    // observed: `(uint)-iVar2 >> 0x1f` is the compiler's `attached != 0` test.
    attached
}

/// Resets the `0x590`-byte lift: holder, three data words and velocity triple.
///
/// # Original
/// - Ghidra: `FUN_806d89d0` at `0x806D89D0` (96 bytes)
/// - Symbol: `daLiftRideMove_c::initializeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d89d0_FUN_806d89d0.c`
///
/// # Arguments
/// * `actor` - lift actor of the `0x590`-byte copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80(actor + 0x508)`, copies `DAT_807FB530` to `+0x568`,
/// `DAT_807FB534` to `+0x56C` and `DAT_807FB538` to `+0x570`, then copies
/// `DAT_807CB768` into `+0xE8`, `+0xEC` and `+0xF0`. Read from the synthetic
/// image those words are `0`, `0xFFFFFFFF`, `0x806D8910` and `0` respectively.
///
/// # Safety
/// `actor` must be live and `+0x508` constructed.
///
/// # Confidence
/// high - the call, the six stores and the four source addresses are literal;
/// only the role of `+0x568..+0x570` stays `// unknown:`.
pub unsafe fn initialize_state_wait_806d89d0(actor: usize) {
    abi_call1!(0x800D_AE80, actor + 0x508);
    crate::game::layouts::DaLiftRideMove::at(actor as usize).set_unk_568(platform::read_u32(crate::platform::rel(0x807F_B530)));
    crate::game::layouts::DaLiftRideMove::at(actor as usize).set_unk_56c(platform::read_u32(crate::platform::rel(0x807F_B534)));
    crate::game::layouts::DaLiftRideMove::at(actor as usize).set_unk_570(platform::read_u32(crate::platform::rel(0x807F_B538)));
    let value = platform::read_u32(crate::platform::rel(0x807C_B768));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(value));
}

/// Switches between the load and empty states of the `0x590`-byte lift.
///
/// # Original
/// - Ghidra: `FUN_806d8a40` at `0x806D8A40` (196 bytes)
/// - Symbol: `daLiftRideMove_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8a40_FUN_806d8a40.c`
///
/// # Arguments
/// * `actor` - lift actor; gate `+0x588`, input masks `+0x358`/`+0x35C`,
///   interface `+0x394`, sub-object `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x588` is set and neither player input mask overlaps the actor masks,
/// resets `0x800DAED0(actor + 0x508)` and switches to `0x8082D928`; otherwise
/// calls `0x806D86E0` and switches to `0x8082D9A8` when it reports a full
/// platform. Both paths finish with the `+0x508` virtual `+0x0C`.
///
/// # Safety
/// `actor` must be live; the interface and sub-object must be valid.
///
/// # Confidence
/// medium - the gates, the state objects and the final virtual call are
/// literal; the return value of `0x806D86E0` is inferred to be a platform-load
/// flag from the call site only.
pub unsafe fn execute_state_wait_806d8a40(actor: usize) {
    let lift = DaLiftRideMove::at(actor);
    let released = lift.unk_588() != 0 && {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let first = platform::read_u32(masks) & platform::read_u32(actor + DActor::OFFSET_UNK_358);
        let second = platform::read_u32(masks + 4) & lift.unk_35c();
        first | second == 0
    };
    if released {
        abi_call1!(0x800D_AED0, actor + 0x508);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D928));
    } else if abi_call1!(crate::platform::rel(0x806D_86E0), actor) != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D9A8));
    }
    vmethod0(actor + 0x508, 0x0C);
}

/// Clamps the rider-carrying course actor to its box, reports the riders and
/// releases the `+0x508` interface when it is empty.
///
/// # Original
/// - Ghidra: `FUN_806d8b90` at `0x806D8B90` (544 bytes)
/// - Symbol: `daLiftRideMove_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8b90_FUN_806d8b90.c`
///
/// # Arguments
/// * `this` - live actor; flag word `+0x04` (mode `>>16 & 7`, gate `>>20 & 0xF`),
///   position `+0xAC`/`+0xB0`, centre `+0x574`/`+0x578`, half-width `+0x584`,
///   radius `+0x580`, occupancy `+0x588`, clamp latch `+0x58C`, masks
///   `+0x358`/`+0x35C`, rider list `+0x518`, animator `+0x394`, interface
///   `+0x508` and class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves the position, sets the latch, attaches marked riders through
/// [`flag_ride_move_riders_806d8860`], sets bit `4` of a rider's `+0x34A`, may unlink and dispatch
/// `+0x508`, and calls vtable slot `+0xE0` when `(flags >> 12) & 0xF` is `2`.
///
/// # Safety
/// `this` must be live with both interfaces initialised; `0x8042A078` must hold
/// the two mask words.
///
/// # Confidence
/// high - every branch, bound, mask, latch and call is literal, including the
/// full rider pass in [`flag_ride_move_riders_806d8860`].
pub unsafe fn execute_state_move_806d8b90(this: usize) {
    // unknown: 0x8006CD40 adds the velocity triple at `+0xE8` to the position.
    abi_call1!(0x8006_CD40, this);

    let flags = FBase::at(this).params();
    if (flags >> 20) & 0xF != 0 {
        let mut mode = (flags >> 16) & 7;
        if mode > 4 {
            mode = 4;
        }
        match mode {
            0 => {
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_578()
                    + crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    >= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_y(limit);
                    crate::game::layouts::DaLiftRideMove::at(this as usize).set_unk_58c(1);
                }
            }
            1 => {
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_578()
                    - crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    <= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_y(limit);
                    crate::game::layouts::DaLiftRideMove::at(this as usize).set_unk_58c(1);
                }
            }
            2 => {
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_574()
                    + crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x()
                    >= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_x(limit);
                    crate::game::layouts::DaLiftRideMove::at(this as usize).set_unk_58c(1);
                }
            }
            3 => {
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_574()
                    - crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x()
                    <= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_x(limit);
                    crate::game::layouts::DaLiftRideMove::at(this as usize).set_unk_58c(1);
                }
            }
            _ => {
                // mode 4 clamps both edges and latches only when both hit.
                let mut hits = 0u8;
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_574()
                    + crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x()
                    >= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_x(limit);
                    hits = 1;
                }
                let limit = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_578()
                    - crate::game::layouts::DaLiftRideMove::at(this as usize).unk_584();
                if crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    <= limit
                {
                    crate::game::layouts::DBaseActor::at(this as usize)
                        .pos()
                        .set_y(limit);
                    hits += 1;
                }
                if hits == 2 {
                    crate::game::layouts::DaLiftRideMove::at(this as usize).set_unk_58c(1);
                }
            }
        }
    }

    crate::platform::call1(crate::platform::rel(0x806D_8860usize), this as u32);

    if crate::game::layouts::DaLiftRideMove::at(this as usize).unk_588() != 0 {
        // observed: 0x8042A078 holds two mask words tested against
        // `+0x358`/`+0x35C`.
        let masks = platform::read_u32(0x8042_A078) as usize;
        if (platform::read_u32(masks) & platform::read_u32(this + DActor::OFFSET_UNK_358)) == 0
            && (platform::read_u32(masks + 4) & DaLiftRideMove::at(this).unk_35c()) == 0
        {
            // unknown: 0x800DAED0 unlinks the intrusive-list node at `+0x508`.
            abi_call1!(0x800D_AED0, this + 0x508);
            vmethod1(
                this + DActorState::OFFSET_STATE_MGR,
                0x18,
                crate::platform::rel(0x8082_D928),
            );
        }
    }

    vmethod0(this + 0x508, 0x0C);

    if (FBase::at(this).params() >> 12) & 0xF == 2 {
        // observed: slot `+0xE0` takes (f1 = x, f2 = radius, r3 = this).
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let function = platform::read_u32(
            vtable + crate::game::vslot::DA_LIFT_RIDE_MOVE_UPDATE_WATER_SPLASH_LATCH,
        ) as usize;
        call_f32x2_u32(
            function,
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x(),
            crate::game::layouts::DaLiftRideMove::at(this as usize).unk_580(),
            this as u32,
        );
    }
}

/// Counts the distinct player slots riding a lift and reports the limit state.
///
/// Walks the `+0x518` rider list. Kind `1` actors contribute the `0x807CB7D0`
/// table bit of their own `+0x6C` slot name and, when `0x8012DBE0` returns a
/// mount, of the mounted actor's slot name. Kind `2` actors contribute their
/// slot bit only when `+0x1524` is non-zero and the slot byte is not `-1`.
/// The four low bits are counted and compared with the `0x80429CA0` player
/// count.
///
/// # Original
/// - Ghidra: `FUN_806D86E0` at `0x806D86E0` (384 bytes)
/// - Symbol: `daLiftRideMove_c::isAllPlayerOnLift()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/806d86e0_FUN_806d86e0.c`
///
/// # Arguments
/// * `this` - lift actor; rider list head `+0x518`, flags word `+4`.
///
/// # Returns
/// `1` when the count is `>=` the limit and the limit is non-zero; otherwise
/// `0` when the count is `0`, else the `(this[+4] >> 28) & 1` bit.
///
/// # Side effects
/// Calls the `+0x6C` virtual of every rider (`vtable` at `+0x60`) and
/// `0x8012DBE0`; no memory is written.
///
/// # Safety
/// Every list node and actor reachable from `+0x518` must be live.
///
/// # Confidence
/// high - the twin [`compute_lift_huriko_rider_mask_806cb2f0`]/[`count_lift_line_riders_806cc480`] fix the walk shape, and the
/// table at `0x807CB7D0` reads `[1, 2, 4, 8, 0, ...]`, so the `lbzx` is
/// `1 << slot` for slots `0..3` and `0` otherwise. `0x806D8818`'s
/// `neg`/`or`/`rlwinm ... 1,31,31` is the sign bit of `-limit | limit`, i.e.
/// `(limit != 0)`; `0x806D8834`'s `rlwinm ...,4,31,31` is bit 28.
pub unsafe fn is_all_player_on_lift(this: usize) -> u32 {
    let mut mask = 0u32;
    let mut node = crate::game::layouts::DaLiftRideMove::at(this as usize).unk_518() as usize;
    while node != 0 {
        let object = DaLiftRideMoveNode::at(node).unk_4() as usize;
        if object != 0 {
            let kind = DaLiftRideMoveObject::at(object).unk_38c();
            if kind == 1 {
                let name = actor_method0(object, 0x6C) as usize;
                let slot = platform::read_u8(name) as i8 as i32;
                // observed: lbzx through the 0x807CB7D0 table, no bound check.
                mask |= platform::read_u8(crate::platform::rel(0x807C_B7D0u32).wrapping_add(slot as u32) as usize) as u32;
                let rider = abi_call1!(0x8012_DBE0, object) as usize;
                if rider != 0 {
                    let name = actor_method0(rider, 0x6C) as usize;
                    let slot = platform::read_u8(name) as i8 as i32;
                    mask |=
                        platform::read_u8(crate::platform::rel(0x807C_B7D0u32).wrapping_add(slot as u32) as usize) as u32;
                }
            } else if kind == 2 && DaLiftRideMoveObject::at(object).unk_1524() != 0 {
                let name = actor_method0(object, 0x6C) as usize;
                let slot = platform::read_u8(name) as i8 as i32;
                if slot != -1 {
                    mask |=
                        platform::read_u8(crate::platform::rel(0x807C_B7D0u32).wrapping_add(slot as u32) as usize) as u32;
                }
            }
        }
        node = DaLiftRideMoveNode::at(node).unk_c() as usize;
    }
    mask &= 0xFF;

    let mut count = 0u32;
    if mask & 1 != 0 {
        count += 1;
    }
    if mask & 2 != 0 {
        count += 1;
    }
    if mask & 4 != 0 {
        count += 1;
    }
    if mask & 8 != 0 {
        count += 1;
    }

    let limit = platform::read_i32(0x8042_9CA0);
    if count as i32 >= limit {
        // observed: neg/or/rlwinm 1,31,31 -> sign bit, i.e. `limit != 0`.
        ((limit.wrapping_neg() | limit) as u32) >> 31
    } else if count == 0 {
        0
    } else {
        (FBase::at(this).params() >> 28) & 1
    }
}


/// Allocates and constructs the unnamed `0x590`-byte lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d82c0` at `0x806D82C0` (156 bytes)
/// - Symbol: `daLiftRideMove_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d82c0_FUN_806d82c0.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806d82c0(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x590`-byte allocation fails.
///
/// # Side effects
/// Same skeleton as [`class_init_806d44b0`] with a `0x590` object and the vtable
/// `0x807FB53C`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store and call argument is explicit; the class
/// identity is `// unknown:`.
pub unsafe fn class_init_806d82c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x590) as usize;
    if actor != 0 {
        abi_call1!(0x8006_6FC0, actor);
        DaLiftRideMove::at(actor).set_unk_3d0(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_B53C));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        DaLiftRideMove::at(actor).set_unk_3f0(0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3F4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3,
        );
        abi_call1!(0x800D_B130, actor + 0x508);
    }
    actor
}

/// Full destructor of the `0x590`-byte lift.
///
/// # Original
/// - Ghidra: `FUN_806d8db0` at `0x806D8DB0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8db0_FUN_806d8db0.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Releases `+0x508` with `0x800DAE00`, destroys the three `0x40`-stride
/// elements at `+0x3F4` through `0x802DCA98`, releases `+0x3D4`, runs the base
/// destructor `0x800671B0` and frees through `0x80162920`.
///
/// # Safety
/// `actor` must be a live object of the `0x590` family.
///
/// # Confidence
/// high - every release call, offset and element count is literal. The C's
/// `param_1 + offset != 0` tests are redundant with the outer null guard.
pub unsafe fn destroy_ride_move_806d8db0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        if (actor as u32).wrapping_add(0x508) != 0 {
            abi_call2!(0x800D_AE00, actor + 0x508, 0);
        }
        if (actor as u32).wrapping_add(0x3D4) != 0 {
            abi_call4!(0x802D_CA98, actor + 0x3F4, 0x8016_9D20, 0x40, 3);
            abi_call2!(0x8006_9060, actor + 0x3D4, 0xFFFF_FFFF);
        }
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Releases one lift actor of the `0x5C0`-byte copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806d90e0` at `0x806D90E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d90e0_FUN_806d90e0.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of this family.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_state_object_806d90e0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d9200` at `0x806D9200` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9200_FUN_806d9200.c`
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
pub unsafe fn call_interface_slot_18_806d9200(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d9230` at `0x806D9230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9230_FUN_806d9230.c`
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
pub unsafe fn call_interface_slot_24_806d9230(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
