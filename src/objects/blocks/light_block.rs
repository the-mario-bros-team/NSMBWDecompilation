//! `daLightBlock_c`: 27 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806e7ef0Character};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaLightBlock};
use crate::game::layouts::{DaLightBlockCurrent, DaLightBlockOther};


/// Per-frame update of the carrier while the fall animation plays.
///
/// # Original
/// - Ghidra: `FUN_806e8c40` at `0x806E8C40` (416 bytes)
/// - Symbol: `daLightBlock_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8c40_FUN_806e8c40.c`
///
/// # Arguments
/// * `this` - carrier; `+0x6A8` gate, `+0x1EC` range, `+0xE8..+0xF0` velocity,
///   `+0x694` bounce counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the range on first use, runs the two shared scene updates
/// (`0x8006CDE0`, `0x800955F0`), damps and reverses the vertical velocity, and
/// fires the landing record `0x800651C0(this, 4, vector)` when the bounce
/// counter ran out.
///
/// # Safety
/// `this` must be live and the collision block at `+0x1EC` initialised.
///
/// # Confidence
/// medium - all constants, branches and calls are literal; `0x800651C0`'s
/// two-word vector is `// inferred:` from the consecutive `0x80429D08` words,
/// and `0x806E8990` is a body Ghidra could not decode.
pub unsafe fn execute_state_wait_806e8c40(this: usize) {
    if DaLightBlock::at(this).unk_6a8() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || create_contact_range_806e89a0(this, 0));
    }
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    if DaLightBlock::at(this).range_created() != 0 {
        abi_call1!(0x8007_FDA0, this + 0x5AC);
    }

    let mut landed = false;
    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        let zero = platform::read_u32(crate::platform::rel(0x807C_BDBC));
        // `stfs f0,0xEC(r29)` before the counter test: y speed is cleared on
        // both paths.
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
        if DaLightBlock::at(this).bounce_count() < 1 {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_BDF4));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_BDF8)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(damped);
            if DaLightBlock::at(this).half_speed() != 0 {
                // observed: the C multiplies the two constants in double
                // precision before the store.
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((platform::read_f32(crate::platform::rel(0x807C_BDF8)) * platform::read_f32(crate::platform::rel(0x807C_BDF4))) as f32);
            }
            DaLightBlock::at(this).set_bounce_count(DaLightBlock::at(this).bounce_count() + 1);
        } else {
            landed = true;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        }
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE0C))));
    }

    let mut probe = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_BDFC))]);
    let near = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, probe.as_mut_ptr());
    probe[0] = platform::read_f32(crate::platform::rel(0x807C_BE00));
    let far = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, probe.as_mut_ptr());
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(crate::game::layouts::DActor::at(this as usize).bc().unk_88() | near | far);
    if near != 0 || far != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if landed {
        let mut vector = crate::platform::GuestLocal::new( [
            platform::read_u32(0x8042_9D08),
            platform::read_u32(0x8042_9D0C),
        ]);
        abi_call3!(0x8006_51C0, this, 4, vector.as_mut_ptr());
    }
    crate::platform::in_frame(crate::platform::rel(0x806E_8840u32), || step_light_block_yaw_806e8840(this));
    // unknown: 0x806E8990 is a body Ghidra could not decode (bad instruction
    // data); the call is kept by address.
    abi_call1!(crate::platform::rel(0x806E_8990), this);
}

/// Leaves the carrier's ride state.
///
/// # Original
/// - Ghidra: `FUN_806e8de0` at `0x806E8DE0` (72 bytes)
/// - Symbol: `daLightBlock_c::initializeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8de0_FUN_806e8de0.c`
///
/// # Arguments
/// * `this` - carrier.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes animation id `9` to `+0x175`, calls `0x80065480(this, 4, character)`
/// with the character id at `+0x38D`, and clears the range flag `+0x6AC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the animation id, the call and the clear are literal.
pub unsafe fn initialize_state_carry_806e8de0(this: usize) {
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    abi_call3!(
        0x8006_5480,
        this,
        4,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    );
    DaLightBlock::at(this).set_range_created(0);
}

/// Detaches the rider and clears the carrier's ride flags.
///
/// # Original
/// - Ghidra: `FUN_806e8e30` at `0x806E8E30` (72 bytes)
/// - Symbol: `daLightBlock_c::finalizeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8e30_FUN_806e8e30.c`
///
/// # Arguments
/// * `this` - carrier; character id at `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the player detach `0x8012E510(player, this)` and clears bits `0..1` of
/// the state word at `+0x12C`.
///
/// # Safety
/// The player lookup must return a live actor.
///
/// # Confidence
/// high - the lookup, the detach call and the mask are literal.
pub unsafe fn finalize_state_carry_806e8e30(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;
    abi_call2!(0x8012_E510, player, this);
    crate::game::layouts::DActor::at(this as usize).set_unk_12c(crate::game::layouts::DActor::at(this as usize).unk_12c() & 0xFFFF_FFFC);
}

/// Transfers the rider's yaw and velocity to the carrier, or drops the ride.
///
/// # Original
/// - Ghidra: `FUN_806e8e80` at `0x806E8E80` (324 bytes)
/// - Symbol: `daLightBlock_c::executeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8e80_FUN_806e8e80.c`
///
/// # Arguments
/// * `this` - carrier; ride bits `+0x12C`, yaw `+0x102`, character id `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Arms or drops the range at `+0x5AC`, copies the rider's yaw plus the
/// `0x80129910` offset, sets the carrier's x speed from `0x807CBDBC` when not squeezed,
/// and switches to
/// state `0x8082E488` when the ride ends.
///
/// # Safety
/// `this` must be live; this function dispatches the state descriptor
/// `0x8082E488` itself.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the ride-bit meanings
/// are `// inferred:` from the surrounding handlers.
pub unsafe fn execute_state_carry_806e8e80(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;

    let mut riding = abi_call2!(0x8005_6CF0, player, 0x46);
    if riding == 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || create_contact_range_806e89a0(this, player as u32));
    }

    riding = abi_call2!(0x8005_6CF0, player, 4);
    let state = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if (state & 2) == 0 && (state & 1) == 0 && riding == 0 {
        let offset = abi_call1!(0x8012_9910, player);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((DBaseActor::at(player).angle().y() as u16 as i32 + offset as i32) as u16) as i16);
    } else {
        let squeezed = (state & 2) != 0;
        if squeezed {
            DaLightBlock::at(this).set_unk_590(DaLightBlock::at(this).unk_590() | 0x0090_0000);
            DaLightBlock::at(this).set_unk_59c(DaLightBlock::at(this).unk_59c() | 0x0090_0000);
            DaLightBlock::at(this).set_unk_284(crate::game::layouts::DActor::at(this as usize).owner_player() as u8);
        }
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE04))));
        // observed: the class vtable lives at +0x60.
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_E488));
        if !squeezed {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BDBC))));
        }
    }
    abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0);
    // observed: 0x806E7F50 rebuilds the rider-follow position; it is a separate
    // body that this pass did not take.
    abi_call1!(crate::platform::rel(0x806E_7F50), this);
    abi_call1!(0x8007_FDA0, this + 0x5AC);
}

/// Prepares the carrier for a landing.
///
/// # Original
/// - Ghidra: `FUN_806e8fd0` at `0x806E8FD0` (196 bytes)
/// - Symbol: `daLightBlock_c::initializeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8fd0_FUN_806e8fd0.c`
///
/// # Arguments
/// * `this` - carrier; character id `+0x38D`, lane byte `+0x348`, launch word
///   `+0x6B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the x velocity from the `0x807CBE10` lane table plus `0x807CBE18` times the
/// player's x speed (or `0x807CBDBC` when no
/// player exists), writes the four words `+0x690`/`+0x694`/`+0x698`/`+0x6A0`,
/// refreshes the range at `+0x5AC`, clears `+0x6AC`, sets animation id `9` and
/// copies `+0x6B0` to `+0xB4`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table indexing, the seven stores and the range call are literal.
pub unsafe fn initialize_state_throw_806e8fd0(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;

    let mut speed_x = platform::read_f32(crate::platform::rel(0x807C_BDBC));
    if player != 0 {
        let lane = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        speed_x = crate::game::layouts::Rel807CBE10Record::at(crate::platform::rel(0x807C_BE10)).entry(lane)
            + platform::read_f32(crate::platform::rel(0x807C_BE18)) * DBaseActor::at(player).speed().x();
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE1C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_BDBC)));
    crate::platform::in_frame(crate::platform::rel(0x806E_8A30u32), || snap_light_block_to_player_806e8a30(this));
    DaLightBlock::at(this).set_hold_timer(0x12);
    DaLightBlock::at(this).set_bounce_count(0);
    DaLightBlock::at(this).set_yaw_latch(1);
    DaLightBlock::at(this).set_unk_6a0(1);
    abi_call1!(0x8007_F950, this + 0x5AC);
    DaLightBlock::at(this).set_range_created(0);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(DaLightBlock::at(this).home_z().to_bits()));
}

/// Per-frame update of the carrier while it waits on the ground.
///
/// # Original
/// - Ghidra: `FUN_806e90e0` at `0x806E90E0` (360 bytes)
/// - Symbol: `daLightBlock_c::executeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e90e0_FUN_806e90e0.c`
///
/// # Arguments
/// * `this` - carrier; hold timer `+0x690`, `+0x6A8` gate, `+0x1EC` range,
///   velocity `+0xE8..+0xF0`, `+0x694` bounce counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts down the hold timer, creates the range when it expires, runs
/// `0x8006CDE0`/`0x800955F0`, damps or reverses the vertical velocity, and
/// switches to `0x8082E408` once a contact is held.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the state id is named
/// from the dispatch in [`is_in_checked_actor_state_806e8780`] and the class itself stays
/// `// unknown:`.
pub unsafe fn execute_state_throw_806e90e0(this: usize) {
    if DaLightBlock::at(this).hold_timer() != 0 {
        DaLightBlock::at(this).set_hold_timer(DaLightBlock::at(this).hold_timer() - 1);
    }
    if DaLightBlock::at(this).hold_timer() == 0 && DaLightBlock::at(this).unk_6a8() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || create_contact_range_806e89a0(this, 0));
        DaLightBlock::at(this).set_unk_67c(0x1000);
    }
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    crate::platform::in_frame(crate::platform::rel(0x806E_8840u32), || step_light_block_yaw_806e8840(this));

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        if DaLightBlock::at(this).bounce_count() == 0 {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_BDF4));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_BDF8)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(damped);
            if DaLightBlock::at(this).half_speed() != 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((platform::read_f32(crate::platform::rel(0x807C_BDF8)) * platform::read_f32(crate::platform::rel(0x807C_BDF4))) as f32);
            }
            DaLightBlock::at(this).set_bounce_count(DaLightBlock::at(this).bounce_count() + 1);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BDBC))));
            DaLightBlock::at(this).set_unk_6a0(0);
            // observed: the class vtable lives at +0x60.
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_E408));
        }
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE0C))));
    }
    if abi_call1!(0x8009_7050, this) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if DaLightBlock::at(this).range_created() != 0 {
        abi_call1!(0x8007_FDA0, this + 0x5AC);
    }
    // unknown: 0x806E8990 is a body Ghidra could not decode; kept by address.
    abi_call1!(crate::platform::rel(0x806E_8990), this);
}

/// Resets the actor to its spawn state.
///
/// # Original
/// - Ghidra: `FUN_806e9250` at `0x806E9250` (120 bytes)
/// - Symbol: `daLightBlock_c::initializeState_Down()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9250_FUN_806e9250.c`
///
/// # Arguments
/// * `this` - actor: velocity `+0xE8..+0xF0`, state words
///   `+0x690..+0x6A0`, sub-objects `+0x5AC` and `+0x6B0`, copy target `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three floats and five words, and makes two calls.
///
/// # Safety
/// `this` must be a live actor with a constructed `+0x5AC` sub-object.
///
/// # Confidence
/// medium - every offset, constant and call is literal; `0x806E8A30` and
/// `0x8007F950` have no documented contract in this REL, so their exact effect
/// is inferred from the fields they are handed.
pub unsafe fn initialize_state_down_806e9250(this: usize) {
    // observed: `lfs f0,-16964(0x807D)` = 0x807CBDBC, stored three times.
    let zero = platform::read_f32(crate::platform::rel(0x807C_BDBC));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    // unknown: 0x806E8A30 resets the sub-object state; r3 still holds `this`.
    abi_call1!(crate::platform::rel(0x806E_8A30), this);

    DaLightBlock::at(this).set_hold_timer(0x12);
    DaLightBlock::at(this).set_bounce_count(0);
    DaLightBlock::at(this).set_yaw_latch(1);
    DaLightBlock::at(this).set_unk_6a0(1);

    // unknown: 0x8007F950 resets the sub-object at this+0x5AC.
    abi_call1!(0x8007_F950, this + 0x5AC);

    DaLightBlock::at(this).set_range_created(0);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(DaLightBlock::at(this).home_z());
}


/// Fifth `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806e9a60` at `0x806E9A60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9a60_FUN_806e9a60.c`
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
/// (`0x4BA75D79`, `0x4BBCF7E9`).
pub unsafe fn delete_light_state_806e9a60(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the text after the first `:` of two names.
///
/// # Original
/// - Ghidra: `FUN_806e9cf0` at `0x806E9CF0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9cf0_FUN_806e9cf0.c`
///
/// # Arguments
/// * `this` - object whose virtual slot `0x20` supplies the second name.
/// * `name` - first name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None beyond the virtual call and the two string helpers.
///
/// # Safety
/// `name` must be a NUL-terminated string and `*(this)` a vtable with a `0x20`
/// slot returning a NUL-terminated string.
///
/// # Confidence
/// medium - the two calls, the `:` separator and the comparison are literal;
/// the helper identities (`strchr`-style scan and string compare) are inferred
/// from their arguments, and the virtual slot's text source is unnamed.
pub unsafe fn compare_name_suffix_806e9cf0(this: usize, name: usize) -> bool {
    // observed: `li r4,58` is the ':' separator.
    let mut first = name;
    let hit = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    if hit != 0 {
        first = hit + 1;
    }

    let other = vmethod0(this, 0x20) as usize;
    // observed: the second scan has no null test, so a miss compares address 1.
    let second = abi_call2!(0x802E_1C40, other, 0x3A) as usize + 1;

    abi_call2!(0x802E_1AB4, second, first) == 0
}

/// Returns the shared object at `0x8035_8104`.
///
/// # Original
/// - Ghidra: `FUN_806e9b20` at `0x806E9B20` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9b20_FUN_806e9b20.c`
///
/// # Returns
/// `0x8035_8104`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80358104_806e9b20() -> u32 {
    0x8035_8104
}

/// Destroys one block-actor state object.
///
/// Same deleting-destructor wrapper as [`destruct_and_free_when_flagged_806511d0`]: the generic
/// state/name destructor `0x8015F800(object, 0)` runs when the pointer is
/// non-null, and the storage is released through `0x802B9280` when the caller's
/// free flag is positive.
///
/// # Original
/// - Ghidra: `FUN_806e9ac0` at `0x806E9AC0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9ac0_FUN_806e9ac0.c`
///
/// # Arguments
/// * `object` - state object pointer (the C's `param_1`).
/// * `free` - positive when the object storage must be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and optionally `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live state object; `free` must describe the
/// owning allocator.
///
/// # Confidence
/// high - the raw words contain the same guard pair as [`destruct_and_free_when_flagged_806511d0`]; this
/// copy keeps one extra, redundant `beq` at `0x806E9AE4` that the C folds
/// away, and it does not change the branch targets.
pub unsafe fn delete_block_state_806e9ac0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Walks up to five `+0x30` chain links and returns the first node whose child
/// passes the virtual `+0x0C` probe.
///
/// # Original
/// - Ghidra: `FUN_806e9c10` at `0x806E9C10` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9c10_FUN_806e9c10.c`
///
/// # Arguments
/// * `this` - chain node; successor pointer `+0x30`.
///
/// # Returns
/// The node whose successor reports a non-zero `virtual +0x0C`, otherwise the
/// result of recursing on the fifth successor.
///
/// # Side effects
/// Calls `virtual +0x0C` on each successor and recurses once per five links.
///
/// # Safety
/// Every `+0x30` in the walked chain must be a live object.
///
/// # Confidence
/// high - the body is a literal five-times-unrolled probe (`lwz r3,0x30(r31)`
/// then vtable slot `0xC`) followed by `bl 0x806e9c10` on the fifth successor;
/// `0x802DCDxx` register helpers are not involved and no branch was guessed.
pub unsafe fn find_chain_node_806e9c10(this: usize) -> usize {
    let mut current = this;
    let mut step = 0;
    while step < 5 {
        let next = DaLightBlockCurrent::at(current as usize).unk_30() as usize;
        if vmethod0(next, 0x0C) != 0 {
            return current;
        }
        current = DaLightBlockCurrent::at(current as usize).unk_30() as usize;
        step += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x806E_9C10u32), || find_chain_node_806e9c10(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e9db0` at `0x806E9DB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9db0_FUN_806e9db0.c`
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
pub unsafe fn call_interface_slot_18_806e9db0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e9de0` at `0x806E9DE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9de0_FUN_806e9de0.c`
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
pub unsafe fn call_interface_slot_24_806e9de0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/block_light.brres` and its light pane.
///
/// # Original
/// `FUN_806E8140`, `0x806E8140`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e8140_FUN_806e8140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live block actor; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_block_light_807fdc18` from `s_g3d_block_light_brres_807fdc00` and
/// binds the model with priority `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn load_light_block_model_806e8140(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_DC18u32),
        crate::platform::rel(0x807F_DC00u32)
    );
    DaLightBlock::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLightBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_DC18u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        model_slot.as_mut_ptr() as u32,
        actor + 0x524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);
    abi_call1!(0x8006_90E0, actor + 0x524);
}

/// Reports whether the carrier is in the `0x8082E408` state.
///
/// The C computes `(-r | r) >> 31`, which is `1` exactly when the state query
/// returns non-zero.
///
/// # Original
/// - Ghidra: `FUN_806e8780` at `0x806E8780` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8780_FUN_806e8780.c`
///
/// # Arguments
/// * `this` - carrier; its interface pointer lives at `+0x394`.
///
/// # Returns
/// `1` when the query is non-zero, `0` otherwise.
///
/// # Side effects
/// Two virtual calls through `+0x394` and the state machine's `+0x14` slot.
///
/// # Safety
/// `this + 0x394` must hold a live interface object.
///
/// # Confidence
/// high - the receiver chain and the sign test are literal.
pub unsafe fn is_in_checked_actor_state_806e8780(this: usize) -> u32 {
    if actor_state_is(this, crate::platform::rel(0x8082_E408)) {
        1
    } else {
        0
    }
}

/// Adopts a player actor as the carrier's rider.
///
/// The rider's character id comes from its vtable slot `+0x6C` (a byte pointer);
/// the id is copied to `+0x38D`, the actor to `+0x5E4`, and the carrier switches
/// to state `0x8082E448` through vtable `+0x60` slot `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_806e87d0` at `0x806E87D0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e87d0_FUN_806e87d0.c`
///
/// # Arguments
/// * `this` - carrier.
/// * `player` - actor being attached.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38D`, `+0x5E4` and dispatches `0x8082E448`.
///
/// # Safety
/// `player` must be live with vtable at `+0x60` and a character-id virtual.
///
/// # Confidence
/// high - the vtable offset, both stores and the dispatch are literal.
pub unsafe fn adopt_rider_806e87d0(this: usize, player: usize) {
    let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
    let character = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    DActor::at(this).set_owner_player((ActUnk806e7ef0Character::at(character).unk_0()) as i8);
    DaLightBlock::at(this).set_rider_actor(player as u32);
    // observed: this family keeps its vtable at +0x60, not at +0x00.
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_E448));
}

/// Advances the carrier's yaw by the `0x800` unit step once the latch is armed.
///
/// # Original
/// - Ghidra: `FUN_806e8840` at `0x806E8840` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8840_FUN_806e8840.c`
///
/// # Arguments
/// * `this` - carrier; the latch is `+0x698`, the yaw `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F4F0` on the yaw and clears `+0x698` when the call reports a
/// complete wrap.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the latch test, the wrapped call and the clear are literal.
pub unsafe fn step_light_block_yaw_806e8840(this: usize) {
    if DaLightBlock::at(this).yaw_latch() != 0 {
        let mut yaw = crate::platform::GuestLocal::new( [DBaseActor::at(this).angle().y() as u16]);
        let wrapped = abi_call3!(0x8015_F4F0, yaw.as_mut_ptr(), 0, 0x800);
        DBaseActor::at(this).angle().set_y((yaw[0]) as i16);
        if wrapped != 0 {
            DaLightBlock::at(this).set_yaw_latch(0);
        }
    }
}

/// Creates the carrier's contact range once, guarded by `+0x6AC`.
///
/// # Original
/// - Ghidra: `FUN_806e89a0` at `0x806E89A0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e89a0_FUN_806e89a0.c`
///
/// # Arguments
/// * `this` - carrier.
/// * `owner` - actor stored at `+0x5E4` (the rider handle, or zero).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the range at `+0x5AC` with `0x8007FB10` (radius table `0x807FDBE4`,
/// count `3`, the byte at `+0x38F`, three `0x807CBDFC` offsets), writes
/// `+0x67C = 0x800`, activates the range, stores `owner` at `+0x5E4` and sets
/// `+0x6AC = 1`.
///
/// # Safety
/// `this` must be live and `+0x5AC` writable.
///
/// # Confidence
/// high - the guard, the six arguments and the three stores are literal.
pub unsafe fn create_contact_range_806e89a0(this: usize, owner: u32) {
    if DaLightBlock::at(this).range_created() != 0 {
        return;
    }
    let zero = platform::read_u32(crate::platform::rel(0x807C_BDFC));
    let mut offset = crate::platform::GuestLocal::new( [zero, zero, zero]);
    abi_call6!(
        0x8007_FB10,
        this + 0x5AC,
        this,
        crate::platform::rel(0x807F_DBE4u32),
        3,
        DActor::at(this).layer(),
        offset.as_mut_ptr()
    );
    DaLightBlock::at(this).set_unk_67c(0x800);
    abi_call1!(0x8007_F900, this + 0x5AC);
    DaLightBlock::at(this).set_rider_actor(owner);
    DaLightBlock::at(this).set_range_created(1);
}

/// Lifts the carrier when two or more contacts overlap its range.
///
/// The four probes are literal: `0x80072BC0` (any contact), `0x8006EF40` with
/// the actor mask at `+0x274` (rider contact), and two `0x80072CB0` sphere tests
/// with the constants `0x807CBE00` and `0x807CBDFC`. The contact count is summed
/// and, when above one, the carrier's y position is raised by `0x807CBDFC` and
/// the live rider handle is refreshed.
///
/// # Original
/// - Ghidra: `FUN_806e8a30` at `0x806E8A30` (436 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8a30_FUN_806e8a30.c`
///
/// # Arguments
/// * `this` - carrier; position `+0xAC..+0xB4`, character id `+0x38D`, range
///   `+0x1EC`, collision mask `+0x274`, rider handle `+0x5E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Temporarily sets the high bits of `+0x584`/`+0x590`/`+0x59C`, runs the four
/// probes, and may write `+0xAC`, `+0xB0` and `+0x5E4`.
///
/// # Safety
/// `this` must be live and the collision block at `+0x1EC` initialised.
///
/// # Confidence
/// medium - every probe, constant and store is literal; the meaning of the
/// `0x80000000` flag toggles and of `0x80072CB0`'s sphere argument is
/// `// inferred:` from the sibling bodies.
pub unsafe fn snap_light_block_to_player_806e8a30(this: usize) {
    let saved_x = DBaseActor::at(this).pos().x().to_bits();
    let mut saved_y = DBaseActor::at(this).pos().y();
    // observed: the C snapshots +0xB4 into a local it never reads again.
    let character = abi_call1!(
        0x8005_F900,
        (DActor::at(this).owner_player() as i32) as u32
    ) as usize;

    if character != 0 {
        saved_y = DBaseActor::at(character).pos().y();
    }
    let saved_x = if character != 0 {
        DBaseActor::at(character).pos().x().to_bits()
    } else {
        saved_x
    };

    DaLightBlock::at(this).set_unk_584(DaLightBlock::at(this).unk_584() | 0x8000_0000);
    DaLightBlock::at(this).set_unk_590(DaLightBlock::at(this).unk_590() | 0x8000_0000);
    DaLightBlock::at(this).set_unk_59c(DaLightBlock::at(this).unk_59c() | 0x8000_0000);

    let mut count = 0u8;
    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        count = 1;
    }
    let mut flags = count;
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, DaLightBlock::at(this).unk_274()) != 0 {
        flags = 2;
    }
    let mut probe = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_BE00))]);
    if abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, probe.as_mut_ptr()) != 0 {
        flags |= 4;
    }
    probe[0] = platform::read_f32(crate::platform::rel(0x807C_BDFC));
    let last = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, probe.as_mut_ptr());

    let raise = platform::read_f32(crate::platform::rel(0x807C_BDFC));
    if (flags & 2) != 0 {
        count += 1;
    }
    if (flags & 4) != 0 {
        count += 1;
    }
    if last != 0 {
        count += 1;
    }
    if count > 1 {
        DBaseActor::at(this).pos().set_x(f32::from_bits(saved_x));
        DBaseActor::at(this).pos().set_y(raise + saved_y);
        if character != 0 {
            DaLightBlock::at(this).set_rider_actor(character as u32);
        }
    }

    DaLightBlock::at(this).set_unk_584(DaLightBlock::at(this).unk_584() & 0x7FFF_FFFF);
    DaLightBlock::at(this).set_unk_590(DaLightBlock::at(this).unk_590() & 0x7FFF_FFFF);
    DaLightBlock::at(this).set_unk_59c(DaLightBlock::at(this).unk_59c() & 0x7FFF_FFFF);
}

/// Resets the `+0x5AC` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_806e7f20` at `0x806E7F20` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7f20_FUN_806e7f20.c`
///
/// # Arguments
/// * `this` - object owning the `+0x5AC` sub-object.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950(this+0x5AC)`.
///
/// # Safety
/// `this` must be a live object with a constructed `+0x5AC` sub-object.
///
/// # Confidence
/// high - the body is one receiver-adjusted call and `li r3,1`.
pub unsafe fn forward_to_d_bg_ctr_release_806e7f20(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + 0x5AC);
    1
}

/// Promotes the `+0xAC..+0xB4` position into the `+0x6D4` transform and updates
/// its object.
///
/// # Original
/// - Ghidra: `FUN_806e81f0` at `0x806E81F0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e81f0_FUN_806e81f0.c`
///
/// # Arguments
/// * `this` - object: position floats `+0xAC`, `+0xB0`, `+0xB4`; transform
///   record `+0x6D4..+0x6E0`; sub-object `+0x6D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four floats at `+0x6D4` and dispatches virtual slot `0x0C` of the
/// `+0x6D0` sub-object.
///
/// # Safety
/// `this` must be live and `*(this+0x6D0)` must be a vtable with a `0x0C` slot.
///
/// # Confidence
/// medium - every load, bias and store is literal; the two `0x807FDBDC` /
/// `0x807FDBE0` cells are shipped constants of unknown meaning, and the slot
/// is dispatched without an argument.
pub unsafe fn sync_light_transform_806e81f0(this: usize) {
    // observed: `lfs f3,-9252(0x8080)` = 0x807FDBDC and
    // `lfs f0,-9248(0x8080)` = 0x807FDBE0; only the y coordinate is biased.
    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y() + platform::read_f32(crate::platform::rel(0x807F_DBE0));
    let z = DBaseActor::at(this).pos().z();
    let w = platform::read_f32(crate::platform::rel(0x807F_DBDC));

    DaLightBlock::at(this).transform_pos().set_x(x);
    DaLightBlock::at(this).transform_pos().set_y(y);
    DaLightBlock::at(this).transform_pos().set_z(z);
    DaLightBlock::at(this).set_unk_6e0(w);

    // observed: `lwzu r12,0x6D0(r3)` updates r3 to this+0x6D0 before loading
    // the vtable, so the receiver is the sub-object, not `this`.
    vmethod0(this + 0x6D0, 0x0C);
}

/// Aims the actor at the player with speed `1.0` from `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_806e8990` at `0x806E8990` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8990_FUN_806e8990.c`
///
/// # Arguments
/// * `actor` - live actor whose position starts at `+0xAC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x80097170(actor, actor + 0xAC, 1.0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - `lfs` of `0x807CBDFC` (exactly `1.0f32`), the `+0xAC` add and the
/// tail `b` are literal.
pub unsafe fn call_trigger_with_pos_and_constant_806e8990(actor: usize) -> u32 {
    call_f32_u32x2(
        0x8009_7170,
        platform::read_f32(crate::platform::rel(0x807C_BDFC)),
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    )
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_806e7ef0` at `0x806E7EF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7ef0_FUN_806e7ef0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn call_member_544_slot_14_806e7ef0(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Rebuilds the `+0x7C` transform with the `+8` height offset and runs the
/// `+0x6D0` finish method.
///
/// # Original
/// - Ghidra: `FUN_806e7ff0` at `0x806E7FF0` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7ff0_FUN_806e7ff0.c`
///
/// # Arguments
/// * `this` - actor with position `+0xAC..+0xB4` and the `+0x6D0` callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x806E7F50`, rebuilds the `+0x7C` transform and calls the
/// `+0x6D0 + 0x10` slot.
///
/// # Safety
/// The `+0x394` and `+0x6D0` objects must be live.
///
/// # Confidence
/// high - the `0x8082E448` descriptor test, the `8.0` height offset and the
/// `0x8016E*` angle writes are literal.
pub unsafe fn rebuild_light_matrix_806e7ff0(this: usize) {
    let state = vmethod0(this + 0x394, 0x28) as usize;
    if vmethod1(state, 0x14, crate::platform::rel(0x8082_E448)) != 0 {
        abi_call1!(crate::platform::rel(0x806E_7F50), this);
    }
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y() + 8.0,
        DBaseActor::at(this).pos().z(),
    ]);
    let angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(1) as *const u16) as u32);
    abi_call2!(0x8016_ECB0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(0) as *const u16) as u32);
    abi_call2!(0x8016_EEF0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(2) as *const u16) as u32);
    abi_call2!(0x8016_A170, (this + 0x544) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_A150, (this + 0x544) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    abi_call2!(0x8016_A1A0, (this + 0x544) as u32, 0);
    vmethod0(this + 0x6D0, 0x10);
}

/// Positions `+0xAC..+0xB4` from the model of the actor selected by the `+0x38D`
/// byte.
///
/// # Original
/// - Ghidra: `FUN_806e7f50` at `0x806E7F50` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7f50_FUN_806e7f50.c`
///
/// Signature: `pub unsafe fn position_from_rider_806e7f50(this: usize)` - `void (r3 = this)`.
///
/// # Arguments
/// * `this` - carrier actor; player slot byte at `+0x38D`, position record at
///   `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the slot resolves to a live player whose query `4` answers `0`, calls
/// `0x8012DE80` (three-float read), `0x801C0BD0` (matrix build), `0x80056E30`
/// (model owner), `0x801C0540` (concatenate) and `0x8016F130` (decompose into
/// `this + 0xAC`). When the guard fails nothing is written.
///
/// # Safety
/// `this + 0xAC` must be writable and the rider model must be live.
///
/// # Confidence
/// high - the guard, the calls and their order are literal; the role of query
/// id `4` and of the `+0x108` transform owner are `// inferred:` from
/// [`write_rider_anchor`], whose body is the same call chain.
pub unsafe fn position_from_rider_806e7f50(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        DActor::at(this).owner_player() as i32 as u32
    ) as usize;

    if player != 0 && abi_call2!(0x8005_6CF0, player as u32, 4) == 0 {
        // observed: 0x8012DE80 fills a three-float record from the rider.
        let mut source = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8012_DE80, source.as_mut_ptr() as u32, player as u32);

        // unknown: 0x801C0BD0 builds a 12-word transform from three floats.
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        call_f32x3_u32(
            0x801C_0BD0,
            source[0],
            source[1],
            source[2],
            matrix.as_mut_ptr() as u32,
        );

        // unknown: 0x80056E30 returns the object whose local transform sits at
        // `+0x108`.
        let model = abi_call1!(0x8005_6E30, player as u32) as usize;
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            (model + 0x108) as u32,
            matrix.as_mut_ptr() as u32
        );

        // observed: 0x8016F130 decomposes the transform into the `+0xAC` record.
        abi_call2!(
            0x8016_F130,
            matrix.as_mut_ptr() as u32,
            (this + DBaseActor::OFFSET_POS) as u32
        );
    }
}

/// Re-selects the `lift_suisha` rider's launch speed from its pane state.
///
/// # Original
/// - Ghidra: `FUN_806e8340` at `0x806E_8340` (288 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8340_FUN_806e8340.c`
///
/// # Arguments
/// * `this` - live `lift_suisha` rider; speed pair `+0xE8`/`+0xEC`, timer
///   `+0x694`, mirrored flag `+0x45D`.
/// * `other` - the plank/owner actor; state byte `+0x38C`, pane word `+8`,
///   vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For state `1`/`2` (and only when `this` is null or
/// `0x8007_0CB0(this + 0x1EC)` returns `0`) it picks the `0x807C_BDE8` table
/// entry `0x800B_2EE0(2)` and sets y to `0x807C_BDF0`, halving both components when
/// `+0x45D` is set, clears `+0x694` and posts pane event `0x11` through virtual
/// `+0x3F4` of `other`. For state `3` with pane word `0x19C`/`0x19D` it stores a
/// fresh table entry with the `0x807C_BDF0` height and clears `+0x694`.
///
/// # Safety
/// `this` and `other` must be live; `other` is dereferenced at `+0x38C`
/// unconditionally, so a null `other` faults exactly as the original does.
///
/// # Confidence
/// high - the state tests, the `(u16)(pane - 0x19C) < 2` window, the two table
/// reads, the `0x45D` half-scale and the `0x3F4` vtable slot are literal. The
/// `< 0x7BFF`-style windows of the sibling function do not occur here; the raw
/// `cmpli` bounds are `0x19C` and `0x90`-free.
pub unsafe fn set_light_block_contact_speed_806e8340(this: usize, other: usize) {
    let state = DActor::at(other).kind();
    if state == 1 || state == 2 {
        let blocked = if this == 0 {
            false
        } else {
            abi_call1!(0x8007_0CB0, this + DActor::OFFSET_BC) != 0
        };
        if !blocked {
            let pick = abi_call1!(0x800B_2EE0, 2) as usize;
            DaLightBlock::at(this).set_bounce_count(0);
            let mut x = crate::game::layouts::Rel807CBDE8Record::at(crate::platform::rel(0x807C_BDE8)).entry(pick);
            let mut y = platform::read_f32(crate::platform::rel(0x807C_BDF0));
            if DaLightBlock::at(this).half_speed() != 0 {
                let half = platform::read_f32(crate::platform::rel(0x807C_BDF4));
                x *= half;
                y *= half;
            }
            DBaseActor::at(this).speed().set_x(x);
            DBaseActor::at(this).speed().set_y(y);
            if other != 0 {
                let function = platform::read_u32(platform::read_u32(other + DBase::OFFSET_VPTR) as usize + 0x3F4) as usize;
                abi_call3!(function, other, this, 0x11);
            }
        }
    } else if state == 3 && DaLightBlockOther::at(other).unk_8().wrapping_sub(0x19C) < 2 {
        let pick = abi_call1!(0x800B_2EE0, 2) as usize;
        let y = platform::read_f32(crate::platform::rel(0x807C_BDF0));
        let x = crate::game::layouts::Rel807CBDE8Record::at(crate::platform::rel(0x807C_BDE8)).entry_u32(pick);
        DaLightBlock::at(this).set_bounce_count(0);
        DBaseActor::at(this).speed().set_x(f32::from_bits(x));
        DBaseActor::at(this).speed().set_y(y);
    }
}
