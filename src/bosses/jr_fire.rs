//! `daJrFire_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806a6450Event, Rec806a6450Interface, Rec806a6450Record, Rec806a6b10Interface, Rec806a6b10This, Rec806a7cc0This, Rec806a8360Current};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DBaseActor, DaJrFire};
use crate::game::bases::*;


/// Starts the actor: resets the model holder, snapshots its position and
/// selects the initial state.
///
/// # Original
/// `FUN_806A74A0`, `0x806a74a0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a74a0_FUN_806a74a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor whose layout matches [`da_jr_fire_c_class_init`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the class virtual at `+0x164`, the transform virtual at `+0x5B0`,
/// `0x8016A0F0` on the model holder `+0x3F0`, and `0x8008C380` on the
/// interface block `+0x148`; copies the position `+0xAC..+0xB4` into the
/// previous-position words `+0x6E0..+0x6F4`; then calls `0x806A6A70`,
/// `0x806A6AA0` and sets the start flag at `+0x360`.
///
/// # Safety
/// `actor` must be a fully constructed instance with valid vtables at `+0x60`
/// and `+0x5B0`.
///
/// # Confidence
/// high - every virtual call, copy and store is explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_jr_fire_initialize_state_burn_floor(actor: usize) {
    actor_method0(actor, 0x164);
    vmethod0(actor + DaJrFire::OFFSET_EFFECT_5B0, 0x10);
    abi_call3!(0x8016_A0F0, actor + DaJrFire::OFFSET_MODEL, 1, 1);
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    DaJrFire::at(actor).set_lane1_x(DBaseActor::at(actor).pos().x().to_bits());
    DaJrFire::at(actor).set_lane1_y(DBaseActor::at(actor).pos().y().to_bits());
    DaJrFire::at(actor).set_lane1_z(DBaseActor::at(actor).pos().z().to_bits());
    DaJrFire::at(actor).set_lane0_x(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
    DaJrFire::at(actor).set_lane0_y(DBaseActor::at(actor).pos().y().to_bits());
    DaJrFire::at(actor).set_lane0_z(DBaseActor::at(actor).pos().z().to_bits());
    abi_call1!(crate::platform::rel(0x806A_6A70), actor);
    abi_call2!(crate::platform::rel(0x806A_6AA0), actor, actor + DBaseActor::OFFSET_POS);
    DActor::at(actor).set_action_state(1);
}

/// Two-state lift / oscillation driver for the `+0x360` state word.
///
/// State 1 raises the two twelve-byte `+0x6E0` lanes by the signed sampler at
/// `0x8042C1A0` scaled by `2.0`, runs `0x806A6A70`/`0x806A6AA0` per lane, and
/// then advances the state once `+0xAC + 12.5 < +0x6E0`. State 2 runs
/// `0x806A6C50` and either finishes through `0x80162510` or falls into the shared
/// message tail with the position at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_806a75b0` at `0x806A75B0` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a75b0_FUN_806a75b0.c`
///
/// # Arguments
/// * `this` - actor: state `+0x360`, lanes `+0x6E0`, latch `+0x6D8`,
///   countdown halfword `+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two lanes, may bump `+0x360` and copy `+0x714` to `+0x6D8`, and
/// posts message `0x5B2` unless the state-2 arm finished early.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x6E0` block and line-id
/// singleton `[0x80429D60]`.
///
/// # Confidence
/// high - both arms, the loop bound `< 2`, the state writes and all nine callees
/// are explicit; note the sampler byte is zero-extended (`lbz` + `extsh`), so it
/// is `0..255`, not a signed byte as the wave-131 prose states.
pub unsafe fn da_jr_fire_execute_state_burn_floor(this: usize) {
    let mut finished_early = false;
    match DActor::at(this as usize).action_state() {
        1 => {
            let two = platform::read_f32(crate::platform::rel(0x807C_A44C)); // 2.0
            let mut lane = 0usize;
            while lane < 2 {
                // observed: `lbz` + `extsb r0,r0` (0x806A7628), a signed byte.
                let sample = platform::read_u8(0x8042_C1A0 + lane) as i8 as i32;
                let lift = sample as f32 * two;
                let address = this + DaJrFire::OFFSET_LANE0_X + lane * 12;
                platform::write_f32(address, platform::read_f32(address) + lift);
                abi_call1!(crate::platform::rel(0x806A_6A70), this);
                abi_call2!(crate::platform::rel(0x806A_6AA0), this, address);
                lane += 1;
            }
            // observed: `fadds f1 = +0xAC + 25.0 * 0.5` against `+0x6E0`.
            let threshold = DBaseActor::at(this as usize).pos().x()
                + platform::read_f32(crate::platform::rel(0x807C_A448)) * platform::read_f32(crate::platform::rel(0x807C_A460));
            if threshold < DaJrFire::at(this).lane0_x() {
                DActor::at(this as usize).set_action_state(DActor::at(this as usize).action_state() + 1);
                DaJrFire::at(this).set_unk_6d8(DaJrFire::at(this).unk_714() as u32);
            }
        }
        2 => {
            abi_call1!(crate::platform::rel(0x806A_6C50), this);
            if DaJrFire::at(this).unk_6d8() & 0xFFFF == 0
                || abi_call1!(crate::platform::rel(0x806A_70C0), this) != 0
            {
                abi_call1!(0x8016_2510, this);
                finished_early = true;
            }
        }
        _ => {}
    }

    if !finished_early {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x5B2,
            platform::read_u32(this),
            position.as_ptr() as usize,
            0
        );
    }
}


/// Allocates `0x738` bytes and constructs an unnamed actor with two
/// transform blocks, a model pair and a two-entry callback table.
///
/// # Original
/// `FUN_806A60E0`, `0x806a60e0`, 336 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a60e0_FUN_806a60e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned for the factory chain.
///
/// # Side effects
/// Writes the intermediate vtable `0x807F7D88` and then the final vtable
/// `0x807F2F58` at `+0x60`; initialises the accessor `+0x3D0` and the model
/// holder `+0x3F0`; builds the helper pair `+0x434`/`+0x460`; creates the
/// transform blocks `+0x488` and `+0x5B0`; builds the `0xC`-stride callback
/// table at `+0x6E0` (2 entries, `0x80601E60`/`0x80601CD0`); and writes the
/// interface vtables `0x807F30C8`/`0x807EE144` at `+0x718`/`+0x724`.
///
/// # Safety
/// The allocator, base constructor, table builder and helpers must be ready.
///
/// # Confidence
/// high - every allocation, vtable, table geometry and field offset is
/// explicit; the class name is `// unknown:`.
pub unsafe fn da_jr_fire_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x738) as usize;
    if actor != 0 {
        // observed: 0x802DCD74 is a compiler save/restore thunk; omitted.
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaJrFire::OFFSET_VPTR, crate::platform::rel(0x807F_7D88));
        abi_call1!(0x8006_9020, actor + DaJrFire::OFFSET_ALLOCATOR_3D0);
        DaJrFire::at(actor).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaJrFire::OFFSET_MODEL);
        DaJrFire::at(actor).set_unk_430(0);
        platform::write_u32(actor + DaJrFire::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaJrFire::at(actor).set_unk_438(0);
        DaJrFire::at(actor).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + DaJrFire::OFFSET_ALLOCATOR_440);
        platform::write_u32(actor + DaJrFire::OFFSET_TEX_SRT_ANIM, 0x8032_9578);
        DaJrFire::at(actor).set_unk_45c(0);
        DaJrFire::at(actor).set_unk_460(0);
        abi_call1!(0x802D_7AA0, actor + DaJrFire::OFFSET_EFFECT_488);
        DaJrFire::at(actor).set_effect_488(0x8032_9958);
        DaJrFire::at(actor).set_unk_59c(0);
        DaJrFire::at(actor).set_unk_5a0(0);
        DaJrFire::at(actor).set_unk_5a4(0);
        DaJrFire::at(actor).set_unk_5a5(0);
        DaJrFire::at(actor).set_unk_5a8(0);
        DaJrFire::at(actor).set_unk_5ac(0);
        abi_call1!(0x802D_7AA0, actor + DaJrFire::OFFSET_EFFECT_5B0);
        DaJrFire::at(actor).set_effect_5b0(0x8032_9958);
        DaJrFire::at(actor).set_unk_6c4(0);
        DaJrFire::at(actor).set_unk_6c8(0);
        DaJrFire::at(actor).set_unk_6cc(0);
        DaJrFire::at(actor).set_unk_6cd(0);
        DaJrFire::at(actor).set_unk_6d0(0);
        DaJrFire::at(actor).set_unk_6d4(0);
        platform::write_u32(actor + DaJrFire::OFFSET_VPTR, crate::platform::rel(0x807F_2F58));
        abi_call5!(
            0x802D_C9A0,
            actor + DaJrFire::OFFSET_LANE0_X,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            2
        );
        DaJrFire::at(actor).set_element_count(0);
        DaJrFire::at(actor).set_elements(0);
        platform::write_u32(actor + DaJrFire::OFFSET_UNK_718, crate::platform::rel(0x807F_30C8));
        platform::write_u32(actor + DaJrFire::OFFSET_UNK_724, crate::platform::rel(0x807E_E144));
        DaJrFire::at(actor).set_flag_count(0);
        DaJrFire::at(actor).set_flags(0);
        DaJrFire::at(actor).set_unk_730(0);
    }
    // observed: 0x802DCDC0 is the matching save/restore epilogue; omitted.
    actor
}

/// Destroys an object built by [`da_jr_fire_c_class_init`].
///
/// # Original
/// `FUN_806A6230`, `0x806a6230`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a6230_FUN_806a6230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object.
/// * `free` - when greater than zero, release `actor` through `0x80162920`.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Tears down the transform blocks at `+0x5B0` and `+0x488` (vtable
/// `0x80329958`, `0x8016D4B0`, `0x802D7B20`), destroys the clip holder at
/// `+0x434`, the model holder at `+0x3F0` and the resource accessor at
/// `+0x3D0`, runs the base destructor `0x800671B0`, and optionally frees the
/// object.
///
/// # Safety
/// `actor` must be zero or a fully constructed instance of the matching
/// class, and the teardown helpers must be initialised.
///
/// # Confidence
/// high - every destructor call and field offset is explicit; the class name
/// is `// unknown:`.
pub unsafe fn destroy_fire_object_806a6230(actor: usize, free: i32) -> usize {
    if actor != 0 {
        if crate::platform::member_addr_nonzero(actor, DaJrFire::OFFSET_EFFECT_5B0) {
            DaJrFire::at(actor).set_effect_5b0(0x8032_9958);
            abi_call1!(0x8016_D4B0, actor + DaJrFire::OFFSET_EFFECT_5B0);
            abi_call2!(0x802D_7B20, actor + DaJrFire::OFFSET_EFFECT_5B0, 0);
        }

        if crate::platform::member_addr_nonzero(actor, DaJrFire::OFFSET_EFFECT_488) {
            DaJrFire::at(actor).set_effect_488(0x8032_9958);
            abi_call1!(0x8016_D4B0, actor + DaJrFire::OFFSET_EFFECT_488);
            abi_call2!(0x802D_7B20, actor + DaJrFire::OFFSET_EFFECT_488, 0);
        }

        abi_call2!(0x8016_76A0, actor + DaJrFire::OFFSET_TEX_SRT_ANIM, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, actor + DaJrFire::OFFSET_MODEL, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + DaJrFire::OFFSET_ALLOCATOR_3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Advances the model-frame state of an actor whose holder is at `+0x3F0`.
///
/// # Original
/// `FUN_806A6980`, `0x806a6980`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a6980_FUN_806a6980.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8016A110` fills a five-word frame record from the model holder
/// `+0x3F0`; when its first word is zero the actor is finalised through
/// `0x80065660`.
///
/// # Safety
/// `actor` must own a live model holder at `+0x3F0`.
///
/// # Confidence
/// medium - the body and the five-word stack record are explicit, but the
/// meaning of the frame record is `// unknown:`.
pub unsafe fn call_80065660_if_model_query_zero_806a6980(actor: usize) {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call3!(
        0x8016_A110,
        actor + DaJrFire::OFFSET_MODEL,
        1,
        frame.as_mut_ptr() as u32
    );
    if frame[0] == 0 {
        abi_call1!(0x8006_5660, actor);
    }
}

/// Handles one collision for the actor that owns `record`.
///
/// When the other actor's `+0x38C` byte is `1`, its vtable slot `+0x3F4`
/// receives `(other, owner, 0)` and the owner then runs its `+0x150` handler;
/// when the owner's state machine answers the name `0x8082BAC8`, its `+0x12C`
/// handler follows. Otherwise a `+0x2D` event byte of `2` sets bit `1` of the
/// owner's `+0xA1` flags and calls `0x806C2140`.
///
/// # Original
/// - Ghidra: `FUN_806a6450` at `0x806A6450` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6450_FUN_806a6450.c`
///
/// # Arguments
/// * `record` - the owner's collision record; `+0x04` holds the owner actor,
///   `+0xA1` the collision flag byte.
/// * `event` - the collision event; `+0x04` holds the other actor, `+0x2D` the
///   event kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four virtual calls, one interface query, one flag-byte update and the
/// `0x806C2140` call.
///
/// # Safety
/// Both records must be live and both actors must have a valid class vtable at
/// `+0x60`; the owner's `+0x394` interface must be initialised.
///
/// # Confidence
/// medium - every offset, branch and call slot is literal; that `+0x04` holds
/// the actor on both records is inferred from the two dereferences and from
/// [`react_floor_fire_collision_806a8b90`], which is the same body with a different state name.
pub unsafe fn handle_collision_owner_806a6450(record: usize, event: usize) {
    let other = Rec806a6450Event::at(event).unk_4() as usize;
    let owner = Rec806a6450Record::at(record).unk_4() as usize;

    if DActor::at(other).kind() == 1 {
        abi_call3!(
            actor_method(other, 0x3F4),
            other,
            owner,
            0
        );

        let interface = (DBaseActor::at(owner).unk_394() as u32) as usize;
        let machine =
            abi_call1!(Rec806a6450Interface::at(interface).unk_28() as usize, owner + DBaseActor::OFFSET_UNK_394) as usize;
        let matched = abi_call2!(
            object_method(machine, 0x18),
            machine,
            crate::platform::rel(0x8082_BAC8u32)
        );

        let owner_vtable = platform::read_u32(owner + DActor::OFFSET_VPTR) as usize;
        let hit = platform::read_u32(owner_vtable + 0x150) as usize;
        abi_call1!(hit, owner);
        if matched != 0 {
            abi_call1!(platform::read_u32(owner_vtable + 0x12C) as usize, owner);
        }
    } else if Rec806a6450Event::at(event).unk_2d() == 2 {
        Rec806a6450Record::at(record).set_unk_a1(Rec806a6450Record::at(record).unk_a1() | 2);
        abi_call1!(crate::platform::rel(0x806C_2140), owner);
    }
}

/// Takes the first free slot of the `+0x04`-count bit container.
///
/// The container keeps its count at `+0x04`, its element array at `+0x08`, its
/// virtual interface at `+0x0C` (the receiver is `this + 0x0C`), a capacity at
/// `+0x10`, the occupancy bitmap at `+0x14` and a live count at `+0x18`. The
/// loop skips every slot whose bit `0` is set, marking the first clear one and
/// returning `elements + index * 4`.
///
/// # Original
/// - Ghidra: `FUN_806a6b10` at `0x806A6B10` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6b10_FUN_806a6b10.c`
///
/// # Arguments
/// * `this` - the container; layout above.
///
/// # Returns
/// The address of the newly marked element, or `0` when every slot is taken.
///
/// # Side effects
/// Sets one bitmap bit, adds one to `+0x18`, and may call the `+0x18` slot of the
/// interface at `+0x0C` (twice: once for the scan, once after the mark) or the
/// `+0x18` slot of the container's own vtable.
///
/// # Safety
/// `this` must be a live container; the bitmap must cover `+0x04` bytes.
///
/// # Confidence
/// medium - the loop, the bit test, the three writes and the returned offset are
/// literal; the meaning of the `+0x18` virtual calls (a bounds/grow notification)
/// is inferred from the three identical guards.
pub unsafe fn take_first_free_slot_806a6b10(this: usize) -> usize {
    let slots = Rec806a6b10This::at(this);
    let slot_address = |index: i32| {
        if index >= slots.unk_10() {
            let interface = slots.unk_c() as usize;
            let grow = Rec806a6b10Interface::at(interface).unk_18() as usize;
            abi_call1!(grow, this + Rec806a6b10This::OFFSET_UNK_C);
        }
        slots.unk_14().wrapping_add(index as u32) as usize
    };

    let mut index = 0i32;
    while index < slots.unk_4() {
        if platform::read_u8(slot_address(index)) & 1 == 0 {
            let addr = slot_address(index);
            platform::write_u8(addr, platform::read_u8(addr) | 1);
            slots.set_unk_18(slots.unk_18().wrapping_add(1));
            if index >= slots.unk_4() {
                abi_call1!(object_method(this, 0x18), this);
            }
            return slots.unk_8().wrapping_add((index as u32) << 2) as usize;
        }
        index += 1;
    }
    0
}

/// Reports whether the `+0x730` word is zero.
///
/// `countLeadingZeros(x) >> 5` is `1` exactly when `x == 0` and `0` otherwise;
/// the container sweep of `0x806A6C50` uses it as the "no live elements" test.
///
/// # Original
/// - Ghidra: `FUN_806a70c0` at `0x806A70C0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a70c0_FUN_806a70c0.c`
///
/// # Arguments
/// * `this` - object whose `+0x730` word is tested.
///
/// # Returns
/// `1` when the word is zero, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable.
///
/// # Confidence
/// high - the single load and the `>> 5` of `countLeadingZeros` are literal.
pub unsafe fn is_field_730_zero_806a70c0(this: usize) -> u32 {
    DaJrFire::at(this).unk_730().leading_zeros() >> 5
}

/// Selects the landing animation and state from three status probes.
///
/// The `+0x1EC` status block is queried in order: `0x8006DB30` (no argument
/// value), then `0x8006EF40`, then `0x8006FA40`. A non-zero answer picks the
/// class slot `+0x158` with the tag `0`, `1` or `2` when the matching `+0x16C`
/// test returns zero; otherwise the actor leaves through the `0x8082BAC8`
/// interface transition. Only a clear `0x8006DB30` and a clear `0x8006EF40`
/// and a clear `0x8006FA40` return `0` without touching the state.
///
/// # Original
/// - Ghidra: `FUN_806a72e0` at `0x806A72E0` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a72e0_FUN_806a72e0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, status block `+0x1EC`,
///   state interface `+0x394`.
///
/// # Returns
/// `1` when a landing tag was applied, `0` otherwise.
///
/// # Side effects
/// Up to three status probes, one or two class virtual calls and the interface
/// transition `set(0x8082BAC8)` followed by `leave`.
///
/// # Safety
/// The class vtable, the status block and the interface must all be live.
///
/// # Confidence
/// medium - every branch and call slot is literal; the three `0x8006xxxx`
/// probes are unprototyped, so which landing stage each reports stays
/// `// unknown:` (the `+0x1EC` block is the same one [`da_jr_clown_for_player_execute_state_drone`] polls).
pub unsafe fn react_to_bg_collision_806a72e0(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + DaJrFire::OFFSET_VPTR) as usize;
    let test = platform::read_u32(vtable + 0x16C) as usize;
    let select = platform::read_u32(vtable + 0x158) as usize;

    if abi_call1!(0x8006_DB30, actor + DActor::OFFSET_BC) != 0 {
        if abi_call2!(test, actor, 0) == 0 {
            abi_call2!(select, actor, 0);
            return 1;
        }
        set_actor_state(actor, crate::platform::rel(0x8082_BAC8));
        actor_state_leave(actor);
        return 0;
    }

    if abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0) != 0 {
        abi_call2!(select, actor, 1);
        return 1;
    }

    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) == 0 {
        return 0;
    }
    if abi_call2!(test, actor, 2) == 0 {
        abi_call2!(select, actor, 2);
        return 1;
    }
    set_actor_state(actor, crate::platform::rel(0x8082_BAC8));
    actor_state_leave(actor);
    0
}

/// Clears every occupancy bit of the slot container and resets its live count.
///
/// The interface at `+0x0C` receives `(count, value, 0)` through slot `+0x10`;
/// `+0x18` is zeroed; then each of the `+0x04` slots has bit `0` of its bitmap
/// byte cleared, with the `+0x18` interface slot called whenever the index leaves
/// the `+0x10` capacity.
///
/// # Original
/// - Ghidra: `FUN_806a7cc0` at `0x806A7CC0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a7cc0_FUN_806a7cc0.c`
///
/// # Arguments
/// * `this` - the container; layout described in [`take_first_free_slot_806a6b10`].
/// * `value` - third argument of the `+0x10` interface call, forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One interface call, one word store and one bitmap byte store per slot.
///
/// # Safety
/// `this` must be a live container and `0x14` a bitmap covering `+0x04` bytes.
///
/// # Confidence
/// medium - every offset, guard and store is literal; the role of `value` and of
/// the `+0x18` notification stays `// unknown:`.
pub unsafe fn clear_slot_occupancy_806a7cc0(this: usize, value: u32) {
    let vtable = Rec806a7cc0This::at(this).unk_c() as usize;
    abi_call4!(
        platform::read_u32(vtable + 0x10) as usize,
        this + Rec806a7cc0This::OFFSET_UNK_C,
        (Rec806a7cc0This::at(this).unk_4() as u32),
        value,
        0
    );
    Rec806a7cc0This::at(this).set_unk_18(0);

    let count = Rec806a7cc0This::at(this).unk_4();
    let capacity = Rec806a7cc0This::at(this).unk_10();
    let bits = Rec806a7cc0This::at(this).unk_14() as usize;
    let mut index: i32 = 0;
    while index < count {
        if !(index >= 0 && index < capacity) {
            abi_call1!(platform::read_u32(vtable + 0x18) as usize, this + Rec806a7cc0This::OFFSET_UNK_C);
        }
        platform::write_u8(
            bits + index as usize,
            platform::read_u8(bits + index as usize) & 0xFE,
        );
        index += 1;
    }
}

/// Allocates the element array of the `+0x04`-count manager.
///
/// `count` goes to `+0x04`, `0x802B9270(count * 4, heap, 4)` to `+0x08`, and the
/// manager's own vtable slot `+0x14` receives the heap handle.
///
/// # Original
/// - Ghidra: `FUN_806a7f30` at `0x806A7F30` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a7f30_FUN_806a7f30.c`
///
/// # Arguments
/// * `this` - the manager; `+0x04` count, `+0x08` array, vtable at `+0x00`.
/// * `count` - element count; the array is `count * 4` bytes.
/// * `heap` - heap handle, or `0` to use the default `0x8042AE10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One heap allocation and one virtual call.
///
/// # Safety
/// `count` must be positive and `this` must own a valid vtable.
///
/// # Confidence
/// medium - the allocation size, the `4`-byte alignment and the forwarded heap
/// are literal; that `0x8042AE10` is the default game heap is inferred from the
/// neighbouring allocators in this module.
pub unsafe fn allocate_element_array_806a7f30(this: usize, count: i32, heap: usize) {
    platform::write_i32(this + 4, count);
    let heap = if heap == 0 {
        platform::read_u32(0x8042_AE10) as usize
    } else {
        heap
    };
    let array = abi_call3!(0x802B_9270, (count as u32) << 2, heap, 4) as usize;
    platform::write_u32(this + 8, array as u32);

    abi_call2!(object_method(this, 0x14), this, heap);
}

/// Walks at most five `+0x30` child links and returns the last node that failed
/// the child probe.
///
/// Third instantiation of the walk written as [`find_ancestor_with_child_806a13c0`]; this copy belongs
/// to the class whose registered destructor is `0x806A93D0` and whose
/// `0x5F0`-byte constructor is [`class_init_806a8560`].
///
/// # Original
/// - Ghidra: `FUN_806a8360` at `0x806A8360` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8360_FUN_806a8360.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The parent of the child whose `+0xC` probe answered non-zero.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be a live object whose first word is a valid vtable.
///
/// # Confidence
/// medium - same reason as [`find_ancestor_with_child_806a13c0`].
pub unsafe fn find_ancestor_with_child_806a8360(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec806a8360Current::at(current).unk_30() as usize;
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec806a8360Current::at(current).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_8360u32), || find_ancestor_with_child_806a8360(current))
}

/// Compares the object's name with `name` after trimming both at the first `:`.
///
/// Third instantiation of the compare written as [`compare_name_suffix_806a14a0`].
///
/// # Original
/// - Ghidra: `FUN_806a8440` at `0x806A8440` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8440_FUN_806a8440.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - both library helpers are identified only by argument shape.
pub unsafe fn compare_name_suffix_806a8440(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Erases and filters the intrusive list embedded at `+0x718`.
///
/// # Original
/// - Ghidra: `FUN_806a6c50` at `0x806A6C50` (780 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6c50_FUN_806a6c50.c`
///
/// # Arguments
/// * `this` - owner: list `+0x718`, count `+0x71C`, element array `+0x720`,
///   iterator owner `+0x724`, bound `+0x728`, flag bytes `+0x72C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the list twice, removes the first live element through virtual `+0x24`
/// and repeats until the scan index reaches the count; refreshes run through
/// virtual `+0x18` on `+0x718`/`+0x724`.
///
/// # Safety
/// `this` must be a live owner with a valid `+0x718` list and a `+0x72C` byte
/// array at least as long as `+0x71C`.
///
/// # Confidence
/// medium - the emitted `for (j = count; j < count; j++)` at `0x806A6E98` is
/// provably dead (start and bound read the same field) and is reproduced as a
/// single comparison, and the first scan increments before the back-edge test.
pub unsafe fn prune_dead_actor_ids_806a6c50(this: usize) {
    // observed: `test -> (refresh if out of range) -> flag test -> increment`.
    let mut index: i32 = 0;
    while index < DaJrFire::at(this).element_count() {
        if !(index >= 0 && index < DaJrFire::at(this).flag_count()) {
            vmethod0(this + DaJrFire::OFFSET_UNK_724, 0x18);
        }
        if (platform::read_u8((DaJrFire::at(this).flags() as usize) + index as usize) & 1) != 0 {
            break;
        }
        index += 1;
    }

    loop {
        // observed: the emitted inner loop `for (j = count; j < count; j++)` can
        // never execute, so the reconvergence test is the plain comparison.
        let bound = DaJrFire::at(this).element_count();
        if index == bound {
            return;
        }

        if !(index >= 0 && index < DaJrFire::at(this).element_count()) {
            vmethod0(this + DaJrFire::OFFSET_UNK_718, 0x18);
        }
        let element = ptr_at((DaJrFire::at(this).elements() as usize) + index as usize * 4);
        if abi_call1!(0x8016_2D00, element) != 0 {
            loop {
                index += 1;
                if DaJrFire::at(this).element_count() <= index {
                    break;
                }
                if !(index >= 0 && index < DaJrFire::at(this).flag_count()) {
                    vmethod0(this + DaJrFire::OFFSET_UNK_724, 0x18);
                }
                if (platform::read_u8((DaJrFire::at(this).flags() as usize) + index as usize) & 1) != 0 {
                    break;
                }
            }
        } else {
            if !(index >= 0 && index < DaJrFire::at(this).element_count()) {
                vmethod0(this + DaJrFire::OFFSET_UNK_718, 0x18);
            }
            let array = DaJrFire::at(this).elements() as usize;
            vmethod1(this + DaJrFire::OFFSET_UNK_718, 0x24, (array + index as usize * 4) as u32);

            let mut rescan: i32 = 0;
            while rescan < DaJrFire::at(this).element_count() {
                if !(rescan >= 0 && rescan < DaJrFire::at(this).flag_count()) {
                    vmethod0(this + DaJrFire::OFFSET_UNK_724, 0x18);
                }
                if (platform::read_u8((DaJrFire::at(this).flags() as usize) + rescan as usize) & 1) != 0 {
                    break;
                }
                rescan += 1;
            }
            index = rescan;
        }
    }
}

/// Requests effect/actor id `0x136` and returns its result.
///
/// # Original
/// - Ghidra: `FUN_806a6a70` at `0x806A6A70` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6a70_FUN_806a6a70.c`
///
/// # Arguments
/// None; the body overwrites `r3`/`r4` itself.
///
/// # Returns
/// The word returned by `0x80162D50(0x136, 0)`.
///
/// # Side effects
/// Calls the `main.dol` factory at `0x80162D50`.
///
/// # Safety
/// The factory's global state must be initialised.
///
/// # Confidence
/// high - `li r3,0x136; li r4,0; b 0x80162D50`; the export's
/// `halt_baddata` is the tail branch, not a truncation.
pub unsafe fn forward_to_f_manager_search_base_by_prof_name_806a6a70() -> u32 {
    abi_call2!(0x8016_2D50, 0x136, 0)
}

/// Forwards the displacement from the actor to the target record.
///
/// # Original
/// - Ghidra: `FUN_806a6a80` at `0x806A6A80` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6a80_FUN_806a6a80.c`
///
/// # Arguments
/// * `this` - object with vectors at `+0xAC` and `+0xB0`, record pointer at
///   `+0x6FC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x801611C0` with dy in f1 and dx in f2.
///
/// # Safety
/// `+0x6FC` must hold a live two-float record.
///
/// # Confidence
/// high - the two `fsubs` operands and the tail branch are literal. The export
/// truncates at `halt_baddata`.
pub unsafe fn forward_position_scaled_by_record_806a6a80(this: usize) -> u32 {
    let record = DaJrFire::at(this).unk_6fc() as usize;
    let dx = platform::read_f32(record) - DBaseActor::at(this).pos().x();
    let dy = platform::read_f32(record + 4) - DBaseActor::at(this).pos().y();
    call_u32x2_f32x2(0x8016_11C0, this as u32, record as u32, dy, dx)
}

/// Requests id `0x136`, asks the `+0x718` interface for a slot, and stores the
/// combination result through it.
///
/// # Original
/// - Ghidra: `FUN_806a6aa0` at `0x806A6AA0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6aa0_FUN_806a6aa0.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x718` and a `i16` at `+0x714`.
/// * `arg` - forwarded as the second argument of `0x806A8980`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806A6A70`, invokes vtable slot `+0x1C` on `+0x718`, then calls
/// `0x806A8980` and writes its result through the returned pointer.
///
/// # Safety
/// The `+0x718` interface and its `+0x1C` slot must be live, and the slot must
/// return a writable word pointer.
///
/// # Confidence
/// medium - every word decodes; the interface type is address-only.
pub unsafe fn store_combined_value_in_slot_806a6aa0(this: usize, arg: u32) {
    let requested = forward_to_f_manager_search_base_by_prof_name_806a6a70();
    let slot = vmethod0(this + DaJrFire::OFFSET_UNK_718, 0x1C) as usize;
    let value = abi_call3!(
        crate::platform::rel(0x806A_8980),
        requested,
        arg,
        (DaJrFire::at(this).unk_714() as i16) as i32 as u32
    );
    platform::write_u32(slot, value);
}

/// Returns the shared object at `0x8082_CB44`.
///
/// # Original
/// - Ghidra: `FUN_806a8270` at `0x806A8270` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8270_FUN_806a8270.c`
///
/// # Returns
/// `0x8082_CB44`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn get_static_8082cb44_806a8270() -> u32 {
    crate::platform::rel(0x8082_CB44)
}

/// Destroys one registered `daJrFire_c` state object of vtable `0x807F31E8`.
///
/// # Original
/// - Ghidra: `FUN_806a81b0` at `0x806A81B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a81b0_FUN_806a81b0.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the null guard, the `(state, 0)` teardown and the positive-free test
/// are literal in the raw words. The class attribution is inferred: the word
/// at `0x807F31E8` holds this destructor as vtable slot 0, and the
/// `daJrFire_c::StateID_*` names at `0x807F3170`/`0x807F3190` are the strings
/// emitted for that vtable cluster.
pub unsafe fn destroy_state_object_806a81b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered `daJrFire_c` state object of vtable `0x807F31B4`.
///
/// # Original
/// - Ghidra: `FUN_806a8210` at `0x806A8210` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806a8210_FUN_806a8210.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - identical shape to [`destroy_state_object_806a81b0`]. The 92-byte body carries the
/// compiler's duplicated `cmpi cr0,3,r3,0` / `bc 12,2` null re-test at
/// `0x806A8234`, which is always false on the taken path, so the teardown is
/// unconditional inside the outer guard. Class attribution inferred from the
/// same `daJrFire_c` name cluster.
pub unsafe fn destroy_state_object_806a8210(state: usize, free: i32) -> usize {
    if state != 0 {
        // observed: redundant inner null re-test at `0x806A8234`; both
        // branches test cr0.eq, so control always reaches the call.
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
/// - Ghidra: `FUN_806a8500` at `0x806A8500` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8500_FUN_806a8500.c`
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
/// - Ghidra: `FUN_806a8500` at `0x806A8500` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8500_FUN_806a8500.c`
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
pub unsafe fn call_interface_slot_18_806a8500(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a8530` at `0x806A8530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8530_FUN_806a8530.c`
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
/// - Ghidra: `FUN_806a8530` at `0x806A8530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8530_FUN_806a8530.c`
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
pub unsafe fn call_interface_slot_24_806a8530(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
