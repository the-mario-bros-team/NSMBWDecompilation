//! `daLineTrain_c`: 36 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806ebdc0Counter, ActUnk806ebdc0Cursor, ActUnk806ebdc0Found, ActUnk806ebdc0Holder, ActUnk806ebdc0HolderVtable, ActUnk806ebdc0Interface, ActUnk806ebdc0Next, ActUnk806ebdc0RiderSlot, ActUnk806ebdc0Slot, ActUnk806ebdc0Target, ActUnk806ebdc0TargetVtable, ActUnk806ed340Cursor, ActUnk806ed340From, ActUnk806ed340Slot, ActUnk806ed340To};
use crate::game::layouts::{ActUnk806ebf10};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaLineTrain, FBase};
use crate::game::layouts::{DaLineTrainActor, DaLineTrainCart, DaLineTrainCounter, DaLineTrainNextEntry, DaLineTrainObj, DaLineTrainOwner, DaLineTrainRecord};
use crate::game::layouts::{DaLineTrainFrom, DaLineTrainNode, DaLineTrainPosition, DaLineTrainTarget, DaLineTrainTo};


/// Counts the riders latched in the `+0x1393` mask.
///
/// # Original
/// - Ghidra: `FUN_806ed310` at `0x806ed310` (44 bytes)
/// - Symbol: `daLineTrain_c::numPlayersRide()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed310_FUN_806ed310.c`
///
/// # Arguments
/// * `manager` - object whose `+0x1393` byte holds up to four rider bits.
///
/// # Returns
/// The number of set bits among bits 0..3.
///
/// # Side effects
/// None.
///
/// # Safety
/// `manager` must be readable.
///
/// # Confidence
/// high - the four shifts, masks and sum are literal.
pub unsafe fn num_players_ride(manager: usize) -> u8 {
    let mask = crate::game::layouts::DaLineTrain::at(manager as usize).unk_1393();
    (mask & 1) + (mask >> 1 & 1) + (mask >> 2 & 1) + (mask >> 3 & 1)
}

/// Re-applies the `+0x80` animation target to every cart.
///
/// # Original
/// - Ghidra: `FUN_806ed460` at `0x806ed460` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed460_FUN_806ed460.c`
///
/// # Arguments
/// * `manager` - line-train manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`update_line_train_cart_position_806ec420`] for every pointer in `+0x1024..+0x1388`.
///
/// # Safety
/// The cart array must be fully populated.
///
/// # Confidence
/// high - the do/while loop bounds and the call are literal.
pub unsafe fn clamp_line_train_targets_806ed460(manager: usize) {
    let end = DaLineTrain::at(manager).unk_1388() as usize;
    let mut cursor = manager + DaLineTrain::OFFSET_UNK_1024;
    loop {
        crate::platform::in_frame(crate::platform::rel(0x806E_C420u32), || update_line_train_cart_position_806ec420(ActUnk806ed340Cursor::at(cursor as usize).unk_0() as usize));
        cursor += 4;
        if cursor >= end {
            break;
        }
    }
}

/// Marks every cart for the leave-state transition.
///
/// # Original
/// - Ghidra: `FUN_806ed4b0` at `0x806ed4b0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed4b0_FUN_806ed4b0.c`
///
/// # Arguments
/// * `manager` - line-train manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x17D` on every cart.
///
/// # Safety
/// The cart array must be fully populated.
///
/// # Confidence
/// high - the loop bound and the single store are literal.
pub unsafe fn mark_line_train_carts_806ed4b0(manager: usize) {
    let end = DaLineTrain::at(manager).unk_1388() as usize;
    let mut cursor = manager + DaLineTrain::OFFSET_UNK_1024;
    loop {
        let cart = ActUnk806ed340Cursor::at(cursor as usize).unk_0() as usize;
        cursor += 4;
        DaLineTrainCart::at(cart).set_unk_17d(1);
        if cursor >= end {
            break;
        }
    }
}

/// Sets the movement mode from the slope between two points.
///
/// # Original
/// - Ghidra: `FUN_806ed4e0` at `0x806ed4e0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed4e0_FUN_806ed4e0.c`
///
/// # Arguments
/// * `this` - live mover.
/// * `from` - two-float start point.
/// * `to` - two-float end point.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the mode word at `+0x3C`, copies both points through `0x800DB590` and
/// runs the virtual `+0xC`.
///
/// # Safety
/// Both points must be readable; `this` must be live.
///
/// # Confidence
/// medium - the comparison chain is literal; the two mode constants are
/// `// inferred:` movement flags.
pub unsafe fn set_line_train_segment_806ed4e0(this: usize, from: usize, to: usize) {
    let dx = ActUnk806ed340To::at(to).unk_0() - ActUnk806ed340From::at(from).unk_0();
    let mode = if platform::read_f32(crate::platform::rel(0x807C_BF84)) <= dx
        || dx <= platform::read_f32(crate::platform::rel(0x807C_BF88))
    {
        let slope = (DaLineTrainTo::at(to).unk_4() - DaLineTrainFrom::at(from).unk_4()) / dx;
        if platform::read_f32(crate::platform::rel(0x807C_BF7C)) < slope
            || slope < platform::read_f32(crate::platform::rel(0x807C_BF8C))
        {
            0x8_0008
        } else {
            0x8_0004
        }
    } else {
        0x8_0008
    };
    DaLineTrainCart::at(this).set_unk_3c(mode);

    let mut start = crate::platform::GuestLocal::new( [
        ActUnk806ed340From::at(from).unk_0().to_bits(),
        DaLineTrainFrom::at(from).unk_4().to_bits(),
    ]);
    let mut end = crate::platform::GuestLocal::new( [ActUnk806ed340To::at(to).unk_0().to_bits(), DaLineTrainTo::at(to).unk_4().to_bits()]);
    abi_call3!(
        0x800D_B590,
        this,
        start.as_mut_ptr() as u32,
        end.as_mut_ptr() as u32
    );
    let vtable = platform::read_u32(this) as usize;
    abi_call1!(platform::read_u32(vtable + 0xC) as usize, this);
}

/// Starts the Move state when the rider mask is non-empty.
///
/// # Original
/// - Ghidra: `FUN_806edcd0` at `0x806edcd0` (88 bytes)
/// - Symbol: `daLineTrain_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806edcd0_FUN_806edcd0.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`num_players_ride`] and, when the count reaches `0x80429CA0`, calls the
/// `+0x394` interface virtual `+0x18` with the Move tag `0x8082E7A8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the comparison and tag are literal; the export drops the `this`
/// argument of `0x806ED310`, which is restored here from the caller.
pub unsafe fn execute_state_wait_806edcd0(this: usize) {
    let riders = num_players_ride(this) as u32;
    if platform::read_u32(0x8042_9CA0) <= riders {
        let interface = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call2!(
            FBase::at(interface).manager().connect_node().prev() as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8082_E7A8u32)
        );
    }
}

/// Switches this manager to Move when the actor it follows is already moving.
///
/// # Original
/// - Ghidra: `FUN_806edd80` at `0x806edd80` (144 bytes)
/// - Symbol: `daLineTrain_c::executeState_WaitParent()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806edd80_FUN_806edd80.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the actor at `+0x1380`, queries its `+0x394` interface for the Move
/// tag and calls this manager's `+0x394` virtual `+0x18` when that state is
/// positive.
///
/// # Safety
/// `this` and the looked-up actor must be live.
///
/// # Confidence
/// medium - the virtual chain is literal; the two dropped `this` arguments are
/// restored from the containing objects.
pub unsafe fn execute_state_wait_parent(this: usize) {
    let owner = abi_call1!(0x8016_2D00, crate::game::layouts::DaLineTrain::at(this as usize).unk_1380()) as usize;
    if owner != 0 {
        let interface = DaLineTrainOwner::at(owner).unk_394() as usize;
        let target =
            abi_call1!(FBase::at(interface).manager().execute_node().next() as usize, owner + DaLineTrainOwner::OFFSET_UNK_394) as usize;
        let vtable = platform::read_u32(target) as usize;
        let state =
            abi_call2!(platform::read_u32(vtable + 0x14) as usize, target, crate::platform::rel(0x8082_E7A8u32));
        if state != 0 {
            let own_interface = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
            abi_call2!(
                FBase::at(own_interface).manager().connect_node().prev() as usize,
                this + DActorState::OFFSET_STATE_MGR,
                crate::platform::rel(0x8082_E7A8u32)
            );
        }
    }
}

/// Converts the packed `+0x4` lane field into the `+0x1384` float and latches
/// `+0x138D`.
///
/// The `CONCAT44(0x43300000, ...)` sequence is the standard unsigned-int to
/// double conversion; the `0x807CBFA0` constant is the `2^52` bias.
///
/// # Original
/// - Ghidra: `FUN_806ede10` at `0x806ede10` (72 bytes)
/// - Symbol: `daLineTrain_c::initializeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ede10_FUN_806ede10.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1384` and sets `+0x138D`.
///
/// # Safety
/// `this` must be readable and writable.
///
/// # Confidence
/// high - the bit splice, the scale and both stores are literal.
pub unsafe fn initialize_state_move_806ede10(this: usize) {
    let raw = (FBase::at(this).params() >> 8) & 0xF;
    let converted = f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_BFA0));
    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_138d(1);
    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1384(platform::read_f32(crate::platform::rel(0x807C_BF7C)) * converted as f32);
}

/// Nudges the `+0x1384` scalar toward the `+0x1024` sub-object's curve sample,
/// clamps it to `[0.5, 8.0]`, and emits sound event `0x232`.
///
/// # Original
/// - Ghidra: `FUN_806ede70` at `0x806EDE70` (308 bytes)
/// - Symbol: `daLineTrain_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ede70_FUN_806ede70.c`
///
/// # Arguments
/// * `this` - live actor; sub-object pointer `+0x1024`, tracked scalar `+0x1384`
///   (stored as one `f32`), owner word `+0x0` and position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the `+0x1024` sub-object's `+0xEC` vtable (`+0x28`) and queries the
/// resulting object for tag `0x80358E50` on slot `+0x10`. If that binding is
/// absent it samples `0x800C1530(obj+0x80)` as an unsigned halfword, feeds
/// `sample * 0.00390625` through `0x80237BD0`, adds `curve * -0.03125` to the
/// scalar, and clamps it to `[0.5, 8.0]`. It then stores the scalar back and
/// emits event `0x232` with `(i16)(256.0 * scalar)`.
///
/// # Safety
/// `this` and its `+0x1024` sub-object must be live; the sound manager at
/// `0x8042_9D5C` must be initialised.
///
/// # Confidence
/// high - the `+0x28`/`+0x10` vtable slots, the `0x80358E50` tag and event
/// `0x232` are literal; the pool values `0x807CBF44 = 0.00390625`,
/// `0x807CBF74 = 0.03125` (negated), `0x807CBF7C = 0.5`, `0x807CBF70 = 8.0`
/// (the `bge`/`ble` clamp window) and `0x807CBFA8 = 256.0` all decode from the
/// raw words. The `psq_l f1,...,1,3` sample is GQR3 unsigned 16-bit. The
/// numeric role of `0x80237BD0` is `// unknown:`; it is modelled as a literal
/// `f32 -> f32` call, matching the `fmuls` on its `f1` result.
pub unsafe fn execute_state_move_806ede70(this: usize) {
    let mut scalar = crate::game::layouts::DaLineTrain::at(this as usize).unk_1384();
    let obj = crate::game::layouts::DaLineTrain::at(this as usize).unk_1024() as usize;
    let vtable = DaLineTrainObj::at(obj).unk_ec() as usize;
    let target = platform::call1(
        platform::read_u32(vtable + 0x28) as usize,
        (obj + DaLineTrainObj::OFFSET_UNK_EC) as u32,
    ) as usize;
    let target_vtable = FBase::at(target).id() as usize;
    let binding = platform::call2(
        FBase::at(target_vtable).manager().connect_node().parent() as usize,
        target as u32,
        0x8035_8E50,
    );

    if binding == 0 {
        // observed: 0x800C1530 returns a short; the low halfword is the sample.
        let sample = platform::call1(0x800C_1530, (obj + 0x80) as u32) as u16;
        let curve = call_f32_f32(
            0x8023_7BD0,
            (sample as f32) * platform::read_f32(crate::platform::rel(0x807C_BF44)),
        );
        scalar += curve * -platform::read_f32(crate::platform::rel(0x807C_BF74));

        let lower = platform::read_f32(crate::platform::rel(0x807C_BF7C));
        let upper = platform::read_f32(crate::platform::rel(0x807C_BF70));
        if scalar < lower {
            scalar = lower;
        } else if scalar > upper {
            scalar = upper;
        }
    }

    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1384(scalar);

    let value = (platform::read_f32(crate::platform::rel(0x807C_BFA8)) * scalar) as i32;
    let manager = platform::read_u32(0x8042_9D5C);
    let owner = FBase::at(this).id();
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call6!(
        0x8019_8870,
        manager,
        0x232,
        owner,
        position.as_mut_ptr() as u32,
        (value as i16) as i32 as u32,
        0
    );
}

/// Nudges a ring of actors apart until the two nearest motion samples are within 32 units
/// of each other.
///
/// # Original
/// - Ghidra: `FUN_806ed340` at `0x806E_D340` (288 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806ed340_FUN_806ed340.c`
///
/// # Arguments
/// * `this` - holder of the actor-pointer ring `+0x1024..+0x1388`, the
///   per-step speed `+0x1384` and the exclusive end pointer `+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Snap-steps the first actor once, then for every pointer in
/// `(this+0x1028)..end` copies the actor's two-float sample at `+0x80` through
/// `0x800C_12B0` and calls [`apply_line_train_speed_806ec380`] up to 16 times until the squared
/// distance from the previous actor's sample is at most `0x807C_BF80` (1024.0).
/// The previous sample is then replaced by the current one.
///
/// # Safety
/// Every pointer in the ring must address a live actor with a readable
/// two-float block at `+0x80`; `+0x1388` must be the one-past-end pointer of the
/// ring.
///
/// # Confidence
/// high - the pre-increment ring walk, the sixteen-iteration inner counter
/// (`cmpli 0x10`), the `fcmpo`+`cror` pair against `0x807C_BF80 = 1024.0` and
/// the `x`/`y`-only copy-back are literal; the `GQR0` guards Ghidra prints are
/// compiler noise. The `z` component is never loaded or compared.
pub unsafe fn space_line_train_carts_806ed340(this: usize) {
    let rate = crate::game::layouts::DaLineTrain::at(this as usize).unk_1384();
    let first = crate::game::layouts::DaLineTrain::at(this as usize).unk_1024() as usize;
    crate::platform::in_frame(crate::platform::rel(0x806E_C380u32), || apply_line_train_speed_806ec380(first, rate));

    let mut previous = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x800C_12B0,
        previous.as_mut_ptr() as u32,
        (first + 0x80) as u32
    );

    let end = crate::game::layouts::DaLineTrain::at(this as usize).unk_1388() as usize;
    let mut slot = this + 0x1028;
    while slot < end {
        let actor = ActUnk806ed340Slot::at(slot).unk_0() as usize;
        let mut current = crate::platform::GuestLocal::new( [0u32; 2]);
        let mut attempt = 0u32;
        loop {
            abi_call2!(
                0x800C_12B0,
                current.as_mut_ptr() as u32,
                (actor + 0x80) as u32
            );
            let dx = f32::from_bits(previous[0]) - f32::from_bits(current[0]);
            let dy = f32::from_bits(previous[1]) - f32::from_bits(current[1]);
            if dx * dx + dy * dy <= 1024.0 {
                break;
            }
            crate::platform::in_frame(crate::platform::rel(0x806E_C380u32), || apply_line_train_speed_806ec380(actor, rate));
            attempt += 1;
            if attempt >= 0x10 {
                break;
            }
        }
        previous = current;
        slot += 4;
    }
}


/// Registers the four `daLineTrain_c` states.
///
/// The states are `StateID_Wait...`, `StateID_Search...`,
/// `StateID_WaitParen...` and `StateID_Move...`. All four use the state vtable
/// `0x807FE794`, the destructor `0x806EE4B0`, and parameter blocks from
/// `0x807FE688` to `0x807FE6F4` (stride `0x24`).
///
/// # Original
/// `FUN_806EE170`, `0x806EE170`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ee170_FUN_806ee170.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four state descriptors at `0x8082E6E8..0x8082E7A8` and pushes their
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all four names, parameter blocks and the vtable are explicit.
pub unsafe fn register_line_train_states_806ee170() {
    register_state_desc(
        crate::platform::rel(0x8082_E6E8),
        crate::platform::rel(0x807F_E718),
        crate::platform::rel(0x807F_E794),
        crate::platform::rel(0x807F_E688),
        crate::platform::rel(0x806E_E4B0),
        crate::platform::rel(0x8082_E6D8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E728),
        crate::platform::rel(0x807F_E734),
        crate::platform::rel(0x807F_E794),
        crate::platform::rel(0x807F_E6AC),
        crate::platform::rel(0x806E_E4B0),
        crate::platform::rel(0x8082_E718),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E768),
        crate::platform::rel(0x807F_E754),
        crate::platform::rel(0x807F_E794),
        crate::platform::rel(0x807F_E6D0),
        crate::platform::rel(0x806E_E4B0),
        crate::platform::rel(0x8082_E758),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E7A8),
        crate::platform::rel(0x807F_E778),
        crate::platform::rel(0x807F_E794),
        crate::platform::rel(0x807F_E6F4),
        crate::platform::rel(0x806E_E4B0),
        crate::platform::rel(0x8082_E798),
    );
}

/// Destroys one registered `daLineTrain_c` state object.
///
/// # Original
/// `FUN_806EE4B0`, `0x806EE4B0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ee4b0_FUN_806ee4b0.c`.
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
pub unsafe fn destroy_line_train_state_806ee4b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the `0x1398`-byte `lift_torokko` actor.
///
/// # Original
/// - Ghidra: `FUN_806ebdc0` at `0x806EBDC0` (328 bytes)
/// - Symbol: `daLineTrain_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebdc0_FUN_806ebdc0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x1398` bytes, runs the shared base constructor, and builds two
/// mirrored halves: vtable `0x807FE540`, accessor `+0x3D4`, model
/// `+0x3F0`/`+0x3F4`/`+0x3F8`, animation `+0x438`/`+0x470`, then the same
/// set again at `+0xEA4..+0xF24`, plus the `0x180`-byte array `+0x5A4`
/// (6 elements, [`construct_line_train_cart_806ebf10`]/[`destroy_line_train_element_806ebf90`]) and the `0x5C`-byte array
/// `+0x1044` (9 elements).
///
/// # Safety
/// The heap and `0x80066FC0` must be ready.
///
/// # Confidence
/// high - the size, both vtable writes and every sub-constructor are explicit;
/// `observed:` `0x802DCD74`/`0x802DCDC0` are the compiler save/restore
/// fragments around the body.
pub unsafe fn class_init_806ebdc0() -> usize {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    let actor = abi_call1!(0x8016_28C0, 0x1398) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_E540));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        DaLineTrain::at(actor).set_model_object(crate::platform::rel(0x807F_E65C));
        DaLineTrain::at(actor).set_unk_3f4(0);
        abi_call1!(0x8016_9CD0, actor + 0x3F8);
        abi_call1!(0x8016_8D10, actor + DaLineTrain::OFFSET_ANIM_OBJECT);
        DaLineTrain::at(actor).set_anim_object(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x800C_0D70, actor + 0x470);
        DaLineTrain::at(actor).set_model_object(crate::platform::rel(0x807F_E648));
        DaLineTrain::at(actor).set_unk_570(0x8032_95D8);
        DaLineTrain::at(actor).set_unk_574(0);
        DaLineTrain::at(actor).set_unk_578(0);
        abi_call1!(0x8016_A5E0, actor + 0x57C);
        DaLineTrain::at(actor).set_unk_570(0x8032_9518);
        DaLineTrain::at(actor).set_unk_598(0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x5A4,
            crate::platform::rel(0x806E_BF10u32),
            crate::platform::rel(0x806E_BF90u32),
            0x180,
            6
        );
        DaLineTrain::at(actor).set_unk_ea4(crate::platform::rel(0x807F_E65C));
        DaLineTrain::at(actor).set_unk_ea8(0);
        abi_call1!(0x8016_9CD0, actor + 0xEAC);
        abi_call1!(0x8016_8D10, actor + DaLineTrain::OFFSET_UNK_EEC);
        DaLineTrain::at(actor).set_unk_eec(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x800C_0D70, actor + 0xF24);
        DaLineTrain::at(actor).set_unk_ea4(crate::platform::rel(0x807F_E620));
        abi_call5!(
            0x802D_C9A0,
            actor + 0x1044,
            0x800D_B450,
            crate::platform::rel(0x8069_48F0u32),
            0x5C,
            9
        );
    }
    actor
}

/// Builds one `0x180`-byte `lift_torokko` state element in place.
///
/// # Original
/// - Ghidra: `FUN_806ebf10` at `0x806EBF10` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebf10_FUN_806ebf10.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - uninitialised `0x180`-byte element.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes vtable `0x807FE65C` and clears `+0x04`, builds the `0x80169CD0`
/// block `+0x08` and the `0x80168D10` block `+0x48` with vtable `0x807E3E98`,
/// builds `+0x80`, and finally replaces the first word with vtable
/// `0x807FE634`.
///
/// # Safety
/// `this` must point to at least `0x180` writable bytes.
///
/// # Confidence
/// high - every offset and both vtable words are explicit.
pub unsafe fn construct_line_train_cart_806ebf10(this: usize) -> usize {
    ActUnk806ebf10::at(this).set_unk_0(crate::platform::rel(0x807F_E65C));
    DaLineTrainCart::at(this).set_unk_4(0);
    abi_call1!(0x8016_9CD0, this + 8);
    abi_call1!(0x8016_8D10, this + DaLineTrainCart::OFFSET_UNK_48);
    DaLineTrainCart::at(this).set_unk_48(crate::platform::rel(0x807E_3E98));
    abi_call1!(0x800C_0D70, this + 0x80);
    ActUnk806ebf10::at(this).set_unk_0(crate::platform::rel(0x807F_E634));
    this
}

/// Destroys one `0x180`-byte `lift_torokko` state element.
///
/// # Original
/// - Ghidra: `FUN_806ebf90` at `0x806EBF90` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ebf90_FUN_806ebf90.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live state element.
/// * `free_flag` - when positive, the element is also released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the two `0x8015F9F0` blocks `+0x144`/`+0x108`, the 7×8 array
/// `+0x80`, the `0x80168D80` block `+0x48` and the `0x80169D20` block `+0x08`,
/// then frees with `0x802B9280` when the flag is positive.
///
/// # Safety
/// `this` must be a live element and not freed twice.
///
/// # Confidence
/// high - every release call and the array descriptor are explicit;
/// `observed:` the `!= -0xNNN` forms are the `+0xNNN != 0` guards.
pub unsafe fn destroy_line_train_element_806ebf90(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x80) != 0 {
            if (this as u32).wrapping_add(0xEC) != 0 {
                if (this as u32).wrapping_add(0x12C) != 0 && (this as u32).wrapping_add(0x144) != 0
                {
                    abi_call2!(0x8015_F9F0, this + DActor::OFFSET_UNK_144, 0);
                }
                if (this as u32).wrapping_add(0xF0) != 0 && (this as u32).wrapping_add(0x108) != 0 {
                    abi_call2!(0x8015_F9F0, this + DBaseActor::OFFSET_MOVE_ANGLE + 2, 0);
                }
            }
            abi_call4!(
                0x802D_CA98,
                this + 0x80,
                crate::platform::rel(0x8060_1D10u32),
                8,
                7
            );
        }
        if (this as u32).wrapping_add(0x48) != 0 {
            abi_call2!(0x8016_8D80, this + 0x48, 0);
        }
        abi_call2!(0x8016_9D20, this + 8, 0xFFFF_FFFF);
        if free_flag > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Loads `g3d/lift_torokko.brres` into one `lift_torokko` half.
///
/// # Original
/// - Ghidra: `FUN_806ec080` at `0x806EC080` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec080_FUN_806ec080.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - one `lift_torokko` sub-object; resource word at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `g3d/lift_torokko.brres` through `0x800DF180` and stores the resource
/// at `+0x04`.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES string and the single store are explicit.
pub unsafe fn load_line_train_model_806ec080(this: usize) {
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_E52Cu32),
        crate::platform::rel(0x807F_E514u32)
    );
    DaLineTrainCart::at(this).set_unk_4(resource);
}

/// Binds one animation entry into the actor's two sub-objects.
///
/// Loads the `normal` name from the two-entry table at `0x807CBEF0` selected by
/// `mode`, stores it at `this + 0x48`, runs `0x801651F0` to attach it to the
/// model at `+0x8`, then forwards the two float-pair arguments to `0x80169F80`
/// and `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_806ec0d0` at `0x806ec0d0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec0d0_FUN_806ec0d0.c`
///
/// # Arguments
/// * `a` - first animation float (f1); callers pass `0x807CBF2C`.
/// * `b` - second animation float (f2); callers pass `0x807CBF28`.
/// * `this` - live actor with the `+0x8` model and `+0x48` animation slot.
/// * `mode` - index into the two-entry name table at `0x807CBEF0`.
/// * `flag` - fourth argument of `0x801651F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x48`, registers a resource through `0x8023A0B0` and calls the
/// animation helpers.
///
/// # Safety
/// `this` must be live; the name table and all callees must be valid.
///
/// # Confidence
/// high - the table lookup, the four calls and their arguments are literal; the
/// single-precision width follows the established `0x80169F80` wrapper.
pub unsafe fn bind_line_train_animation_806ec0d0(a: f32, b: f32, this: usize, mode: u32, flag: u32) {
    let mut resource = crate::platform::GuestLocal::new( [0u32; 1]);
    resource[0] = abi_call2!(
        0x8023_A0B0,
        this + 4,
        crate::game::layouts::Rel807CBEF0Record::at(crate::platform::rel(0x807C_BEF0)).entry(mode as usize)
    );
    abi_call4!(
        0x8016_51F0,
        this + 0x48,
        this + 8,
        resource.as_ptr() as u32,
        flag
    );
    call_f32_u32x2(0x8016_9F80, a, (this + 8) as u32, (this + 0x48) as u32);
    call_f32_u32(0x8016_80E0, b, (this + 0x48) as u32);
}

/// Drives one actor's WaitParent/Move state transition.
///
/// When `+0x17E` is set it enters the orbit state (`mode 1`), latches `+0x17A`
/// and `+0x17B`, and plays sound `0x235` at `+0x16C`. When `+0x17B` is clear it
/// optionally leaves the orbit state (`mode 0`); otherwise it waits for
/// `0x80169020` on `+0x48` to finish, leaves the state when `+0x17C` is set and
/// clears `+0x17B`.
///
/// # Original
/// - Ghidra: `FUN_806ec190` at `0x806ec190` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec190_FUN_806ec190.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the flag bytes `+0x17A` and `+0x17B` and plays sound `0x235` through
/// `0x80197F00`.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` initialised.
///
/// # Confidence
/// high - both state branches, the two float arguments and the sound id are
/// literal.
pub unsafe fn update_line_train_cart_animation_806ec190(this: usize) {
    if DaLineTrainCart::at(this).unk_17e() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806E_C0D0u32), || bind_line_train_animation_806ec0d0(
            platform::read_f32(crate::platform::rel(0x807C_BF2C)),
            platform::read_f32(crate::platform::rel(0x807C_BF28)),
            this,
            1,
            1,
        ));
        DaLineTrainCart::at(this).set_unk_17a(1);
        DaLineTrainCart::at(this).set_unk_17b(1);
        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        let sound = platform::read_u32(0x8042_9D5C); // 806EC1E8, before the conversion
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0x16C);
        abi_call4!(
            0x8019_7F00,
            sound,
            0x235,
            sample.as_ptr() as u32,
            0
        );
    }
    if DaLineTrainCart::at(this).unk_17b() == 0 {
        if DaLineTrainCart::at(this).unk_17d() != 0 {
            crate::platform::in_frame(crate::platform::rel(0x806E_C0D0u32), || bind_line_train_animation_806ec0d0(
                platform::read_f32(crate::platform::rel(0x807C_BF2C)),
                platform::read_f32(crate::platform::rel(0x807C_BF28)),
                this,
                0,
                0,
            ));
            DaLineTrainCart::at(this).set_unk_17a(1);
        }
    } else {
        let finished = abi_call1!(0x8016_9020, this + DaLineTrainCart::OFFSET_UNK_48);
        if finished != 0 {
            if DaLineTrainCart::at(this).unk_17c() != 0 {
                crate::platform::in_frame(crate::platform::rel(0x806E_C0D0u32), || bind_line_train_animation_806ec0d0(
                    platform::read_f32(crate::platform::rel(0x807C_BF2C)),
                    platform::read_f32(crate::platform::rel(0x807C_BF28)),
                    this,
                    0,
                    0,
                ));
            }
            DaLineTrainCart::at(this).set_unk_17b(0);
        }
    }
}

/// Copies the local `+0x80` vector into the two `+0x16C`/`+0x170` animation
/// targets with a fixed clamp.
///
/// # Original
/// - Ghidra: `FUN_806ec420` at `0x806ec420` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec420_FUN_806ec420.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x16C` and `+0x170` through `0x8015F140`.
///
/// # Safety
/// `this` must be live; `0x800C12B0` must be able to read `+0x80`.
///
/// # Confidence
/// high - the two reads and the four float arguments are literal.
pub unsafe fn update_line_train_cart_position_806ec420(this: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, sample.as_mut_ptr() as u32, this + 0x80);
    call_f32x4_u32(
        0x8015_F140,
        f32::from_bits(sample[0]),
        platform::read_f32(crate::platform::rel(0x807C_BF38)),
        platform::read_f32(crate::platform::rel(0x807C_BF3C)),
        platform::read_f32(crate::platform::rel(0x807C_BF38)),
        (this + 0x16C) as u32,
    );
    call_f32x4_u32(
        0x8015_F140,
        f32::from_bits(sample[1]),
        platform::read_f32(crate::platform::rel(0x807C_BF38)),
        platform::read_f32(crate::platform::rel(0x807C_BF3C)),
        platform::read_f32(crate::platform::rel(0x807C_BF38)),
        (this + 0x170) as u32,
    );
}

/// Finishes one actor update: runs the two base virtuals, refreshes the
/// animation frame and clears the transition flags.
///
/// # Original
/// - Ghidra: `FUN_806ec4a0` at `0x806ec4a0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec4a0_FUN_806ec4a0.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0xC`/`+0x10` virtuals, queries the `+0xEC` sub-object for tag
/// `0x80358E50`, writes the resulting short into `+0x178`, and clears `+0x17D`
/// and `+0x17E`.
///
/// # Safety
/// `this` and its `+0x60`/`+0xEC` sub-objects must be live.
///
/// # Confidence
/// medium - the virtual indices and the tag are literal; the tag meaning is
/// `// inferred:` from the neighbouring animation code.
pub unsafe fn update_line_train_cart_806ec4a0(this: usize) {
    let vtable = platform::read_u32(this) as usize;
    abi_call1!(platform::read_u32(vtable + 0xC) as usize, this);
    if DaLineTrainCart::at(this).unk_17d() != 0 {
        DaLineTrainCart::at(this).set_unk_17c(1);
    }
    let vtable = platform::read_u32(this) as usize;
    abi_call1!(platform::read_u32(vtable + 0x10) as usize, this);

    // `lwz r12,0xEC(r31)`: the holder is embedded; its first word is the vtable.
    let holder = this + DBaseActor::OFFSET_SPEED + 4;
    let holder_vtable = ActUnk806ebdc0Holder::at(holder).unk_0() as usize;
    let target =
        abi_call1!(ActUnk806ebdc0HolderVtable::at(holder_vtable).unk_28() as usize, holder) as usize;
    let target_vtable = (ActUnk806ebdc0Target::at(target as usize).unk_0()).to_bits() as usize;
    let found =
        abi_call2!(ActUnk806ebdc0TargetVtable::at(target_vtable).unk_10() as usize, target, 0x8035_8E50);
    // A match sets the angle to 0 (`li r4,0`); otherwise it comes from
    // 0x800C1530, a short widened to int (`extsh`).
    let frame = if found != 0 {
        0
    } else {
        abi_call1!(0x800C_1530, this + 0x80) as i16 as i32 as u32
    };
    abi_call3!(0x8015_F4F0, this + DaLineTrainCart::OFFSET_UNK_178, frame, 0x200);
    DaLineTrainCart::at(this).set_unk_17d(0);
    DaLineTrainCart::at(this).set_unk_17e(0);
}

/// Builds the model matrix from `+0x16C..+0x174`, applies the `+0x178` angle
/// and publishes the transform.
///
/// # Original
/// - Ghidra: `FUN_806ec560` at `0x806ec560` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec560_FUN_806ec560.c`
///
/// # Arguments
/// * `this` - live actor with the `+0x8` model.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the stack matrix, applies the rotation, sets the model scale and runs
/// the model virtual `+0x14`.
///
/// # Safety
/// `this` must be live; the stack matrix is a host-side 64-byte stand-in for the
/// 60-byte export buffer.
///
/// # Confidence
/// medium - every call is literal; the exact stack-matrix size is inferred from
/// the `0x801C0BD0`/`0x8016EEF0` prototypes.
pub unsafe fn build_line_train_matrix_806ec560(this: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 16]);
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DActor::at(this as usize).cc().unk_24(),
        crate::game::layouts::DActor::at(this as usize).cc().unk_28(),
        DaLineTrainCart::at(this).unk_174(),
        matrix.as_mut_ptr() as u32,
    );
    let angle = crate::platform::GuestLocal::new( [DaLineTrainCart::at(this).unk_178()]);
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        angle.as_ptr() as u32
    );
    abi_call2!(0x8016_A170, this + 8, matrix.as_ptr() as u32);
    let scale = platform::read_f32(crate::platform::rel(0x807C_BF40));
    call_f32x3_u32(0x8016_A130, scale, scale, scale, (this + 8) as u32);
    let vtable = DaLineTrainCart::at(this).unk_8() as usize;
    abi_call1!(platform::read_u32(vtable + 0x14) as usize, this + 8);
}

/// Loads the `lift_torokkoA` model and binds it to the actor's `+0x180` slot.
///
/// # Original
/// - Ghidra: `FUN_806ec830` at `0x806ec830` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec830_FUN_806ec830.c`
///
/// # Arguments
/// * `this` - live actor.
/// * `kind` - animation/attachment selector forwarded to `0x80165FD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `lift_torokkoA` through `0x8023A190`, attaches it to the `+0x8` model
/// and runs the model virtual `+0x18`.
///
/// # Safety
/// `this` must be live and the resource manager initialised.
///
/// # Confidence
/// high - the string pointer and both call argument lists are literal.
pub unsafe fn bind_line_train_cart_animation_806ec830(this: usize, kind: u32) {
    let mut names = crate::platform::GuestLocal::new( [0u32; 1]);
    names[0] = abi_call2!(0x8023_A190, this + 4, platform::read_u32(crate::platform::rel(0x807C_BEE0)));
    abi_call5!(
        0x8016_5FD0,
        this + 0x180,
        this + 8,
        names.as_ptr() as u32,
        0,
        kind
    );
    let vtable = DaLineTrainCart::at(this).unk_8() as usize;
    abi_call2!(platform::read_u32(vtable + 0x18) as usize, this + 8, this + 0x180);
}

/// Enters the third orbit state from the current position.
///
/// # Original
/// - Ghidra: `FUN_806ec8b0` at `0x806ec8b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec8b0_FUN_806ec8b0.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`bind_line_train_animation_806ec0d0`] with mode 3, writes `+0x1B1 = 3` and plays sound
/// `0x233`.
///
/// # Safety
/// `this` must be live and the sound manager initialised.
///
/// # Confidence
/// high - the constants, the write and the sound id are literal.
pub unsafe fn start_line_train_animation_806ec8b0(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806E_C0D0u32), || bind_line_train_animation_806ec0d0(
        platform::read_f32(crate::platform::rel(0x807C_BF2C)),
        platform::read_f32(crate::platform::rel(0x807C_BF28)),
        this,
        3,
        1,
    ));
    ActUnk806ebf10::at(this).set_unk_1b1(3);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
    let sound = platform::read_u32(0x8042_9D5C); // 806EC8F4, before the conversion
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DActor::OFFSET_CC + 36);
    abi_call4!(
        0x8019_7F00,
        sound,
        0x233,
        sample.as_ptr() as u32,
        0
    );
}

/// Emits the `Wm_ob_firespillar`-style burst when the player is inside the
/// probe radius.
///
/// Queries `0x80075270` at the `+0x16C` position with the `+0x1B3` slot byte;
/// on result 3 and when `+0x1B0` is clear it spawns effect `0x800929F0`, plays
/// sound `0x284`, calls `0x80078410` and latches `+0x1B0`.
///
/// # Original
/// - Ghidra: `FUN_806ec930` at `0x806ec930` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec930_FUN_806ec930.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns an effect record, plays a sound and writes `+0x1B0`.
///
/// # Safety
/// `this` must be live; the effect and sound managers must be initialised.
///
/// # Confidence
/// medium - all calls and constants are literal; the effect id mask is
/// `// inferred:` from the single call site.
pub unsafe fn emit_line_train_burst_806ec930(this: usize) {
    let mut config = crate::platform::GuestLocal::new( [0u32; 2]);
    config[0] = platform::read_u32(crate::platform::rel(0x807C_BF50));
    let hit = call_f32x2_u32x2(
        0x8007_5270,
        crate::game::layouts::DActor::at(this as usize).cc().unk_24(),
        crate::game::layouts::DActor::at(this as usize).cc().unk_28(),
        ActUnk806ebf10::at(this).unk_1b3() as u32,
        config.as_mut_ptr() as u32,
    );
    // observed 0x806EC978/0x806EC980: `li r30,1` runs whenever `hit == 3`; the
    // `+0x1B0` byte only gates the body below.
    let active = (hit == 3) as u32;
    if active != 0 && ActUnk806ebf10::at(this).unk_1b0() == 0 {
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DActor::at(this as usize).cc().unk_24().to_bits(),
            crate::game::layouts::DActor::at(this as usize).cc().unk_28().to_bits(),
            platform::read_u32(crate::platform::rel(0x807C_BF54)),
        ]);
        let mut scale = crate::platform::GuestLocal::new( [
            platform::read_u32(crate::platform::rel(0x807C_BF40)),
            platform::read_u32(crate::platform::rel(0x807C_BF40)),
            platform::read_u32(crate::platform::rel(0x807C_BF40)),
        ]);
        abi_call5!(
            0x8009_29F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            (ActUnk806ebf10::at(this).unk_1b3() as u32) << 0x10 | 4,
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32
        );
        let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
        // 0x806EC9E0: the sound object is loaded before the conversion.
        let sound_object = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            sample.as_mut_ptr() as u32,
            position.as_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            sound_object,
            0x284,
            sample.as_ptr() as u32,
            0
        );
        call_f32x2_u32x2(
            0x8007_8410,
            f32::from_bits(position[0]),
            f32::from_bits(position[1]),
            platform::read_u32(0x8042_9DD0),
            0xE,
        );
    }
    // observed: `(uint)-active >> 31`, i.e. 1 when the burst fired this frame.
    ActUnk806ebf10::at(this).set_unk_1b0((0u32.wrapping_sub(active) >> 31) as u8);
}

/// Loads the `lift_torokkoB` model and builds the paired `normal` material.
///
/// # Original
/// - Ghidra: `FUN_806eceb0` at `0x806eceb0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eceb0_FUN_806eceb0.c`
///
/// # Arguments
/// * `this` - live actor.
/// * `kind` - model/attachment selector forwarded to `0x80169D90` and
///   `0x801650D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads two resources, attaches the model at `+0x8` and fills `+0x48`.
///
/// # Safety
/// `this` must be live and the resource manager initialised.
///
/// # Confidence
/// high - both string pointers and the two five-argument call lists are literal.
pub unsafe fn load_line_train_torokko_b_806eceb0(this: usize, kind: u32) {
    let model = abi_call2!(0x8023_9E30, this + 4, platform::read_u32(crate::platform::rel(0x807C_BEE4)));
    let holder = crate::platform::GuestLocal::at_frame(0x10, [model]);
    abi_call6!(
        0x8016_9D90,
        this + 8,
        holder.as_ptr() as u32,
        kind,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, this + 8);
    let base = abi_call2!(0x8023_A0B0, this + 4, platform::read_u32(crate::platform::rel(0x807C_BEF0)));
    let names = crate::platform::GuestLocal::at_frame(8, [base, model]);
    abi_call5!(
        0x8016_50D0,
        this + 0x48,
        names.as_mut_ptr().add(1) as u32,
        names.as_ptr() as u32,
        kind,
        0
    );
}

/// Finds the live actor whose `+0x1392` byte equals `kind` and whose `+0x138C`
/// flag is set.
///
/// # Original
/// - Ghidra: `FUN_806ed010` at `0x806ed010` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed010_FUN_806ed010.c`
///
/// # Arguments
/// * `kind` - value matched against the actor's `+0x1392` byte.
///
/// # Returns
/// The matching actor pointer, or 0.
///
/// # Side effects
/// Iterates the actor list with `0x80162D50(0x24D, previous)`.
///
/// # Safety
/// The actor list must be stable for the duration of the walk.
///
/// # Confidence
/// high - the loop, the id `0x24D` and both byte tests are literal.
pub unsafe fn find_line_train_actor_806ed010(kind: u32) -> usize {
    let mut current = 0u32;
    loop {
        current = abi_call2!(0x8016_2D50, 0x24D, current);
        if current == 0 {
            return 0;
        }
        let actor = current as usize;
        if DaLineTrainActor::at(actor).unk_138c() != 0
            && kind == DaLineTrainActor::at(actor).unk_1392() as u32
        {
            return actor;
        }
    }
}

/// Stores the handle (first word) of the actor found by [`find_line_train_actor_806ed010`] in
/// `+0x1380` and starts its
/// WaitParent state.
///
/// # Original
/// - Ghidra: `FUN_806ed080` at `0x806ed080` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed080_FUN_806ed080.c`
///
/// # Arguments
/// * `this` - live manager.
/// * `kind` - passed to [`find_line_train_actor_806ed010`].
///
/// # Returns
/// The found actor pointer, or 0.
///
/// # Side effects
/// Writes `+0x1380` and calls the `+0x394` interface virtual `+0x18` with the
/// WaitParent tag `0x8082E768`.
///
/// # Safety
/// `this` must be live and the found actor valid.
///
/// # Confidence
/// high - the returned word, the store and the tag are literal.
pub unsafe fn attach_line_train_actor_806ed080(this: usize, kind: u32) -> usize {
    let found = crate::platform::in_frame(crate::platform::rel(0x806E_D010u32), || find_line_train_actor_806ed010(kind));
    if found != 0 {
        crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1380(ActUnk806ebdc0Found::at(found as usize).unk_0());
        let interface = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call2!(
            ActUnk806ebdc0Interface::at(interface).unk_18() as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8082_E768u32)
        );
    }
    found
}

/// Flags a cart by comparing the requested distance with adjacent spans.
///
/// Walks the `+0x1024` pointer array, adding each cart's `+0x16C` value to its
/// predecessor and scaling the sum by `0x807CBF7C`; the first cart whose scaled
/// span is at most `distance` is flagged at `+0x17E`, or the last cart if none match.
///
/// # Original
/// - Ghidra: `FUN_806ed0f0` at `0x806ed0f0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed0f0_FUN_806ed0f0.c`
///
/// # Arguments
/// * `distance` - target span.
/// * `manager` - line-train manager with the cart array at `+0x1024` and the end
///   pointer at `+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x17E` byte of one cart.
///
/// # Safety
/// Every pointer in `+0x1024..+0x1388` must reference a live cart.
///
/// # Confidence
/// medium - the loop and stores are literal; the span interpretation is
/// `// inferred:` from the `+0x16C` field shared with the state handlers.
pub unsafe fn flag_line_train_cart_806ed0f0(distance: f64, manager: usize) {
    let mut cursor = manager + DaLineTrain::OFFSET_UNK_1024;
    let end = DaLineTrain::at(manager).unk_1388().wrapping_sub(4) as usize;
    let factor = platform::read_f32(crate::platform::rel(0x807C_BF7C));
    let mut previous = platform::read_f32(platform::read_u32(cursor) as usize + 0x16C);
    loop {
        let next = cursor + 4;
        let next_entry = ActUnk806ebdc0Next::at(next as usize).unk_0() as usize;
        let current = DaLineTrainNextEntry::at(next_entry).unk_16c();
        let span = factor * (current + previous);
        // cror combines GT and EQ. A clear bit advances the cursor.
        if distance >= span as f64 {
            break;
        }
        cursor = next;
        previous = current;
        if cursor >= end {
            break;
        }
    }
    platform::write_u8(ActUnk806ebdc0Cursor::at(cursor as usize).unk_0() as usize + 0x17E, 1);
}

/// Applies a speed to the `+0x80` motion sample when it stays inside the
/// `+/-16384` window.
///
/// # Original
/// - Ghidra: `FUN_806ec380` at `0x806EC380` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec380_FUN_806ec380.c`
///
/// # Arguments
/// * `this` - live actor; two-float sample at `+0x80`.
/// * `value` - speed forwarded to `0x800C1510`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x800C1510(+0x80, value)` and `0x800C1230(+0x80)` when the sample is
/// in range.
///
/// # Safety
/// `+0x80` must be a live two-float sample; `0x800C1510` must take
/// `(f32, +0x80)`.
///
/// # Confidence
/// high - the `fcmpo` branches reject ordered values outside the window on
/// either axis (`0x807CBF30 = -16384.0`, `0x807CBF34 = 16384.0`). The
/// two calls and the `f1`/`r3` registers are literal. NaN inputs take the
/// unordered path in the original and are treated as out of range here.
pub unsafe fn apply_line_train_speed_806ec380(this: usize, value: f32) {
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    abi_call2!(0x800C_12B0, sample.as_mut_ptr() as u32, this + 0x80);
    let x = f32::from_bits(sample[0]);
    let y = f32::from_bits(sample[1]);
    // The blt/bgt exits allow unordered coordinates through.
    if !(x < -16384.0 || x > 16384.0 || y < -16384.0 || y > 16384.0) {
        call_f32_u32(0x800C_1510, value, (this + 0x80) as u32);
        abi_call1!(0x800C_1230, this + 0x80);
    }
}

/// Adds the `+0x178` angle offset scaled by `+20.0` to a two-float target.
///
/// # Original
/// - Ghidra: `FUN_806ec6d0` at `0x806EC6D0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec6d0_FUN_806ec6d0.c`
///
/// # Arguments
/// * `this` - live actor; heading halfword `+0x178`.
/// * `target` - two-float destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `target` through `0x806EC5F0(this, target)` and then adds
/// `+20.0 * trig(angle)` to both components.
///
/// # Safety
/// `target` must point to two writable floats.
///
/// # Confidence
/// high - `0x807CBF44 = 0.00390625` and `0x807CBF48 = 20.0` are literal, the
/// `lha`/`sth`/`psq_l ...,1,3` round trip makes the angle an unsigned 16-bit
/// sample, and the two `fadds`/`stfs` pairs are explicit. The sigil order
/// (`0x80237C40` feeds `target[0]`, `0x80237BD0` feeds `target[1]`) follows the
/// raw call order.
pub unsafe fn offset_line_train_target_806ec6d0(this: usize, target: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806E_C5F0u32), || compute_line_train_offset_point_806ec5f0(this, target));
    let radians = ActUnk806ebf10::at(this).unk_178() as f32 * 0.00390625;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    ActUnk806ebdc0Target::at(target).set_unk_0(ActUnk806ebdc0Target::at(target).unk_0() + 20.0 * cosine);
    let sine = f32_of_f32(0x8023_7BD0, radians);
    DaLineTrainTarget::at(target).set_unk_4(DaLineTrainTarget::at(target).unk_4() + 20.0 * sine);
}

/// Adds the `+0x178` angle offset scaled by `-20.0` to a two-float target.
///
/// # Original
/// - Ghidra: `FUN_806ec780` at `0x806EC780` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec780_FUN_806ec780.c`
///
/// # Arguments
/// * `this` - live actor; heading halfword `+0x178`.
/// * `target` - two-float destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `target` through `0x806EC5F0(this, target)` and then adds
/// `-20.0 * trig(angle)` to both components.
///
/// # Safety
/// `target` must point to two writable floats.
///
/// # Confidence
/// high - identical to `offset_line_train_target_806ec6d0` except for `0x807CBF4C = -20.0`, which is
/// the only differing constant between the two raw bodies.
pub unsafe fn offset_line_train_target_806ec780(this: usize, target: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806E_C5F0u32), || compute_line_train_offset_point_806ec5f0(this, target));
    let radians = ActUnk806ebf10::at(this).unk_178() as f32 * 0.00390625;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    ActUnk806ebdc0Target::at(target).set_unk_0(ActUnk806ebdc0Target::at(target).unk_0() + -20.0 * cosine);
    let sine = f32_of_f32(0x8023_7BD0, radians);
    DaLineTrainTarget::at(target).set_unk_4(DaLineTrainTarget::at(target).unk_4() + -20.0 * sine);
}

/// Ticks the four `+0x138E` hold counters and rebuilds the `+0x1393` rider mask.
///
/// # Original
/// - Ghidra: `FUN_806ed260` at `0x806ED260` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed260_FUN_806ed260.c`
///
/// # Arguments
/// * `this` - line-train manager; cart array `+0x1024`, array end `+0x1388`,
///   per-cart records from `+0x1044` (stride `0x5C`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements every non-zero byte at `+0x138E..+0x1392`, ORs the `0x806ED160`
/// results of the first record, every record while the cursor is below
/// `+0x1388`, and one final record, then stores the mask at `+0x1393`.
///
/// # Safety
/// The cart array and every `0x5C` record must be live.
///
/// # Confidence
/// high - the do/while counter span, the pre-loop call on `+0x1044`, the
/// `+= 4`/`< +0x1388` cursor test, the `+= 0x5C` record stride and the
/// single-byte store are literal; `0x802DCD74` is a `_savegpr` helper, so the
/// `int` base Ghidra recovered from it is the incoming argument, matching
/// `clamp_line_train_targets_806ed460`/`mark_line_train_carts_806ed4b0`. `0x806ED160` has no Rust body yet, so it is
/// reached through `abi_call2!`; it returns the per-cart rider byte.
pub unsafe fn tick_line_train_holds_806ed260(this: usize) {
    let mut counter = this + 0x138E;
    let counters_end = this + 0x1392;
    loop {
        let value = ActUnk806ebdc0Counter::at(counter).unk_0();
        if value != 0 {
            ActUnk806ebdc0Counter::at(counter).set_unk_0(value - 1);
        }
        counter += 1;
        if counter >= counters_end {
            break;
        }
    }

    let end = crate::game::layouts::DaLineTrain::at(this as usize).unk_1388();
    let mut cursor = this + DaLineTrain::OFFSET_UNK_1024;
    let mut record = this + 0x1044;
    let mut mask = crate::platform::in_frame(crate::platform::rel(0x806E_D160u32), || collect_line_train_mask_806ed160(this, record));
    record += 0x5C;
    loop {
        cursor += 4;
        if cursor >= end as usize {
            break;
        }
        mask |= crate::platform::in_frame(crate::platform::rel(0x806E_D160u32), || collect_line_train_mask_806ed160(this, record));
        record += 0x5C;
    }
    mask |= crate::platform::in_frame(crate::platform::rel(0x806E_D160u32), || collect_line_train_mask_806ed160(this, record));
    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1393(mask as u8);
}

/// Seeds an attach node from a position, an angle and a scale, then copies the
/// node pair into the actor's animation object.
///
/// # Original
/// - Ghidra: `FUN_806ec2b0` at `0x806EC2B0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec2b0_FUN_806ec2b0.c`
///
/// # Arguments
/// * `this` - bolt actor; target position `+0x16C..+0x174`, angle `+0x178`,
///   animation object `+0x80`.
/// * `position` - pointer to the three source floats (`r4`).
/// * `_manager` - the manager word the caller passes in `r5`; the body never
///   reads it.
/// * `attach` - object forwarded to `virtual +0x08` (`r6`).
/// * `angle` - heading sample stored at `+0x178` (`r7`).
/// * `scale` - single-precision value forwarded to `0x800C10F0` (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `g3d/lift_torokko.brres` through [`load_line_train_model_806ec080`], calls the actor's `virtual
/// +0x08`, sets the animation pair with `0x800C10F0(this+0x80, pair, 1, 0)`,
/// commits it with `0x800C1580`, and clears `+0x17A..+0x17E`.
///
/// # Safety
/// `position` must point to three readable floats and `this` must be live.
///
/// # Confidence
/// high - the argument registers come from the call site at `0x806ED6D4`
/// (`r3` cart, `r4` `r1+0x48` position, `r5` manager, `r6` `+0x3D4` object,
/// `r7` zero, `f1` a float), and every store and callee is literal; the export
/// mistook `r4`/`r6` for `param_2`/`param_3`.
pub unsafe fn init_line_train_cart_806ec2b0(
    this: usize,
    position: usize,
    _manager: usize,
    attach: u32,
    angle: u16,
    scale: f32,
) {
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(platform::read_f32(position));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(DaLineTrainPosition::at(position).unk_4());
    ActUnk806ebf10::at(this).set_unk_174(DaLineTrainPosition::at(position).unk_8());
    ActUnk806ebf10::at(this).set_unk_178(angle);

    crate::platform::in_frame(crate::platform::rel(0x806E_C080u32), || load_line_train_model_806ec080(this));
    vmethod1(this, 0x08, attach);

    let mut pair = crate::platform::GuestLocal::new( [
        crate::game::layouts::DActor::at(this as usize).cc().unk_24(),
        crate::game::layouts::DActor::at(this as usize).cc().unk_28(),
    ]);
    call_f32_u32x4(
        0x800C_10F0,
        scale,
        (this + DBaseActor::OFFSET_MATRIX + 4) as u32,
        pair.as_ptr() as u32,
        1,
        0,
    );
    abi_call1!(0x800C_1580, this + DBaseActor::OFFSET_MATRIX + 4);

    ActUnk806ebf10::at(this).set_unk_17a(0);
    ActUnk806ebf10::at(this).set_unk_17b(0);
    ActUnk806ebf10::at(this).set_unk_17c(0);
    ActUnk806ebf10::at(this).set_unk_17d(0);
    ActUnk806ebf10::at(this).set_unk_17e(0);
}

/// Computes the `+0x16C`/`+0x170` attach point of the `+0x178` heading scaled by
/// the global `0x8042B7A8`.
///
/// # Original
/// - Ghidra: `FUN_806ec5f0` at `0x806EC5F0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ec5f0_FUN_806ec5f0.c`
///
/// # Arguments
/// * `this` - live actor; heading `+0x178`, attach origin `+0x16C`/`+0x170`.
/// * `target` - two-float destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `target[0] = +0x16C - sin*scale` and
/// `target[1] = +0x170 + cos*scale`.
///
/// # Safety
/// `target` must point to two writable floats.
///
/// # Confidence
/// high - `0x807CBF44 = 0.00390625` and the `fneg` on the `0x80237BD0` result
/// are literal; the magnitude is the runtime global `0x8042B7A8` (the export's
/// `_DAT_8042b7a8`), which is read rather than guessed. The `lha` plus
/// `psq_l ...,1,3` pair is the unsigned-16-bit angle sample.
pub unsafe fn compute_line_train_offset_point_806ec5f0(this: usize, target: usize) {
    let scale = platform::read_f32(0x8042_B7A8);
    let radians = ActUnk806ebf10::at(this).unk_178() as f32 * 0.00390625;
    let sine = f32_of_f32(0x8023_7BD0, radians);
    let cosine = f32_of_f32(0x8023_7C40, radians);
    DaLineTrainTarget::at(target).set_unk_4(cosine * scale);
    ActUnk806ebdc0Target::at(target).set_unk_0(-sine * scale);
    ActUnk806ebdc0Target::at(target).set_unk_0(ActUnk806ebdc0Target::at(target).unk_0() + crate::game::layouts::DActor::at(this as usize).cc().unk_24());
    DaLineTrainTarget::at(target).set_unk_4(DaLineTrainTarget::at(target).unk_4() + crate::game::layouts::DActor::at(this as usize).cc().unk_28());
}

/// Collects the rider mask of one `0x5C`-stride cart record.
///
/// # Original
/// - Ghidra: `FUN_806ed160` at `0x806ED160` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed160_FUN_806ed160.c`
///
/// # Arguments
/// * `this` - line-train manager; per-cart hold bytes `+0x138E..+0x1392`.
/// * `record` - cart record; rider list head at `+0x10`, nodes with payload
///   `+0x04` and successor `+0x0C`.
///
/// # Returns
/// The OR of `1 << slot` for every rider slot seen, clamped to slots `0..3`.
///
/// # Side effects
/// For each node carrying a rider with `+0x38C == 1` it ORs the slot bit,
/// starts the `+0x138E` hold counter through `flag_line_train_cart_806ed0f0` when the cart passes
/// `0x80056CF0(cart, 0x1C)`, and ORs the attached rider's slot.
///
/// # Safety
/// The list nodes, the cart payloads and the `+0x138E` array must be live.
///
/// # Confidence
/// high - the `+0x10` head, the `+0x04`/`+0x0C` node fields, the `+0x38C` gate,
/// the `virtual +0x6C` slot on the `+0x60` vtable, the `extsb`/`< 4` clamp and
/// the `0x5C` caller stride are literal; the export lost both arguments in the
/// `0x802DCD6C` save block, and the call sites at `0x806ED2B4..0x806ED2EC`
/// pass `r3 = manager`, `r4 = record`.
pub unsafe fn collect_line_train_mask_806ed160(this: usize, record: usize) -> u32 {
    let mut mask = 0u32;
    let mut node = DaLineTrainRecord::at(record).unk_10() as usize;
    while node != 0 {
        let cart = DaLineTrainNode::at(node).unk_4() as usize;
        if DActor::at(cart).kind() == 1 {
            let slot = actor_method0(cart, 0x6C) as usize;
            let index = ActUnk806ebdc0Slot::at(slot).unk_0() as u32;
            if index < 4 {
                let counter = this + index as usize;
                mask |= 1u32 << index;
                if DaLineTrainCounter::at(counter).unk_138e() == 0
                    && abi_call2!(0x8005_6CF0, cart, 0x1C) != 0
                {
                    // observed: the raw call is `lfs f1,0xAC(r28)` with the
                    // manager in `r3`; the translated twin declares `f64`.
                    flag_line_train_cart_806ed0f0(DBaseActor::at(cart).pos().x() as f64, this);
                    DaLineTrainCounter::at(counter).set_unk_138e(4);
                }
                let rider = abi_call1!(0x8012_DBE0, cart) as usize;
                if rider != 0 {
                    let rider_slot = actor_method0(rider, 0x6C) as usize;
                    let rider_index = ActUnk806ebdc0RiderSlot::at(rider_slot).unk_0() as u32;
                    if rider_index < 4 {
                        mask |= 1u32 << rider_index;
                    }
                }
            }
        }
        node = DaLineTrainNode::at(node).unk_c() as usize;
    }
    mask
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ee5d0` at `0x806EE5D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ee5d0_FUN_806ee5d0.c`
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
pub unsafe fn call_interface_slot_18_806ee5d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ee600` at `0x806EE600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ee600_FUN_806ee600.c`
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
pub unsafe fn call_interface_slot_24_806ee600(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
