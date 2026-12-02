//! `daLightBlock_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Per-frame update of the carrier while the fall animation plays.
///
/// # Original
/// - Ghidra: `FUN_806e8c40` at `0x806E8C40` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e8c40_FUN_806e8c40.c`
///
/// # Arguments
/// * `this` - carrier; `+0x6A8` gate, `+0x1EC` range, `+0xE8..+0xF0` velocity,
///   `+0x694` bounce counter, `+0x274` collision mask.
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
pub unsafe fn fn_806e8c40(this: usize) {
    if platform::read_u32(this + 0x6A8) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || fn_806e89a0(this, 0));
    }
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    if platform::read_u32(this + 0x6AC) != 0 {
        abi_call1!(0x8007_FDA0, this + 0x5AC);
    }

    let mut landed = false;
    if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
        let zero = platform::read_u32(crate::platform::rel(0x807C_BDBC));
        // `stfs f0,0xEC(r29)` before the counter test: y speed is cleared on
        // both paths.
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
        if platform::read_i32(this + 0x694) < 1 {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_BDF4));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_BDF8)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(damped);
            if platform::read_u8(this + 0x45D) != 0 {
                // observed: the C multiplies the two constants in double
                // precision before the store.
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((platform::read_f32(crate::platform::rel(0x807C_BDF8)) * platform::read_f32(crate::platform::rel(0x807C_BDF4))) as f32);
            }
            platform::write_i32(this + 0x694, platform::read_i32(this + 0x694) + 1);
        } else {
            landed = true;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        }
    }
    if abi_call2!(0x8006_EF40, this + 0x1EC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE0C))));
    }

    let mut probe = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_BDFC))]);
    let near = abi_call2!(0x8007_2CB0, this + 0x1EC, probe.as_mut_ptr());
    probe[0] = platform::read_f32(crate::platform::rel(0x807C_BE00));
    let far = abi_call2!(0x8007_2CB0, this + 0x1EC, probe.as_mut_ptr());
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
    crate::platform::in_frame(crate::platform::rel(0x806E_8840u32), || fn_806e8840(this));
    // unknown: 0x806E8990 is a body Ghidra could not decode (bad instruction
    // data); the call is kept by address.
    abi_call1!(crate::platform::rel(0x806E_8990), this);
}

/// Leaves the carrier's ride state.
///
/// # Original
/// - Ghidra: `FUN_806e8de0` at `0x806E8DE0` (72 bytes)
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
pub unsafe fn fn_806e8de0(this: usize) {
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    abi_call3!(
        0x8006_5480,
        this,
        4,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    );
    platform::write_u32(this + 0x6AC, 0);
}

/// Detaches the rider and clears the carrier's ride flags.
///
/// # Original
/// - Ghidra: `FUN_806e8e30` at `0x806E8E30` (72 bytes)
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
pub unsafe fn fn_806e8e30(this: usize) {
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
/// `0x80129910` offset, mirrors the rider's velocity at `+0x114`, and switches to
/// state `0x8082E488` when the ride ends.
///
/// # Safety
/// `this` must be live; the state id is the descriptor compared by
/// [`fn_806e87d0`]'s dispatch.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the ride-bit meanings
/// are `// inferred:` from the surrounding handlers.
pub unsafe fn fn_806e8e80(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;

    let mut riding = abi_call2!(0x8005_6CF0, player, 0x46);
    if riding == 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || fn_806e89a0(this, player as u32));
    }

    riding = abi_call2!(0x8005_6CF0, player, 4);
    let state = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if (state & 2) == 0 && (state & 1) == 0 && riding == 0 {
        let offset = abi_call1!(0x8012_9910, player);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((platform::read_u16(player + 0x102) as i32 + offset as i32) as u16) as i16);
    } else {
        let squeezed = (state & 2) != 0;
        if squeezed {
            platform::write_u32(this + 0x590, platform::read_u32(this + 0x590) | 0x0090_0000);
            platform::write_u32(this + 0x59C, platform::read_u32(this + 0x59C) | 0x0090_0000);
            platform::write_u8(this + 0x284, crate::game::layouts::DActor::at(this as usize).owner_player() as u8);
        }
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE04))));
        // observed: the class vtable lives at +0x60.
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_E488));
        if !squeezed {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BDBC))));
        }
    }
    abi_call2!(0x8006_EF40, this + 0x1EC, 0);
    // observed: 0x806E7F50 rebuilds the rider-follow position; it is a separate
    // body that this pass did not take.
    abi_call1!(crate::platform::rel(0x806E_7F50), this);
    abi_call1!(0x8007_FDA0, this + 0x5AC);
}

/// Prepares the carrier for a landing.
///
/// # Original
/// - Ghidra: `FUN_806e8fd0` at `0x806E8FD0` (196 bytes)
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
/// Sets the velocity from the `0x807CBE10` lane table (or `0x807CBDBC` when no
/// player exists), arms the three timers `+0x690`/`+0x694`/`+0x698`/`+0x6A0`,
/// refreshes the range at `+0x5AC`, clears `+0x6AC`, sets animation id `9` and
/// copies `+0x6B0` to `+0xB4`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table indexing, the seven stores and the range call are literal.
pub unsafe fn fn_806e8fd0(this: usize) {
    let player = abi_call1!(
        0x8005_F900,
        ((crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32) as u32
    ) as usize;

    let mut speed_x = platform::read_f32(crate::platform::rel(0x807C_BDBC));
    if player != 0 {
        let lane = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        speed_x = platform::read_f32(crate::platform::rel(0x807C_BE10) + lane * 4)
            + platform::read_f32(crate::platform::rel(0x807C_BE18)) * platform::read_f32(player + 0xE8);
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed_x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE1C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_BDBC)));
    crate::platform::in_frame(crate::platform::rel(0x806E_8A30u32), || fn_806e8a30(this));
    platform::write_u32(this + 0x690, 0x12);
    platform::write_u32(this + 0x694, 0);
    platform::write_u32(this + 0x698, 1);
    platform::write_u32(this + 0x6A0, 1);
    abi_call1!(0x8007_F950, this + 0x5AC);
    platform::write_u32(this + 0x6AC, 0);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(platform::read_u32(this + 0x6B0)));
}

/// Per-frame update of the carrier while it waits on the ground.
///
/// # Original
/// - Ghidra: `FUN_806e90e0` at `0x806E90E0` (360 bytes)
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
/// from the dispatch in [`fn_806e8780`] and the class itself stays
/// `// unknown:`.
pub unsafe fn fn_806e90e0(this: usize) {
    if platform::read_u32(this + 0x690) != 0 {
        platform::write_u32(this + 0x690, platform::read_u32(this + 0x690) - 1);
    }
    if platform::read_u32(this + 0x690) == 0 && platform::read_u32(this + 0x6A8) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806E_89A0u32), || fn_806e89a0(this, 0));
        platform::write_u32(this + 0x67C, 0x1000);
    }
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    crate::platform::in_frame(crate::platform::rel(0x806E_8840u32), || fn_806e8840(this));

    if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
        if platform::read_i32(this + 0x694) == 0 {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_BDF4));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_BDF8)));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(damped);
            if platform::read_u8(this + 0x45D) != 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((platform::read_f32(crate::platform::rel(0x807C_BDF8)) * platform::read_f32(crate::platform::rel(0x807C_BDF4))) as f32);
            }
            platform::write_i32(this + 0x694, platform::read_i32(this + 0x694) + 1);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BDBC))));
            platform::write_u32(this + 0x6A0, 0);
            // observed: the class vtable lives at +0x60.
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_E408));
        }
    }
    if abi_call2!(0x8006_EF40, this + 0x1EC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE0C))));
    }
    if abi_call1!(0x8009_7050, this) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if platform::read_u32(this + 0x6AC) != 0 {
        abi_call1!(0x8007_FDA0, this + 0x5AC);
    }
    // unknown: 0x806E8990 is a body Ghidra could not decode; kept by address.
    abi_call1!(crate::platform::rel(0x806E_8990), this);
}

/// Resets the actor to its spawn state.
///
/// # Original
/// - Ghidra: `FUN_806e9250` at `0x806E9250` (120 bytes)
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
pub unsafe fn fn_806e9250(this: usize) {
    // observed: `lfs f0,-16964(0x807D)` = 0x807CBDBC, stored three times.
    let zero = platform::read_f32(crate::platform::rel(0x807C_BDBC));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    // unknown: 0x806E8A30 resets the sub-object state; r3 still holds `this`.
    abi_call1!(crate::platform::rel(0x806E_8A30), this);

    platform::write_u32(this + 0x690, 0x12);
    platform::write_u32(this + 0x694, 0);
    platform::write_u32(this + 0x698, 1);
    platform::write_u32(this + 0x6A0, 1);

    // unknown: 0x8007F950 resets the sub-object at this+0x5AC.
    abi_call1!(0x8007_F950, this + 0x5AC);

    platform::write_u32(this + 0x6AC, 0);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(this + 0x6B0));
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
/// high - identical to [`fn_806e0720`] except the branch words
/// (`0x4BA75D79`, `0x4BBCF7E9`).
pub unsafe fn fn_806e9a60(state: usize, free: i32) -> usize {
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
pub unsafe fn fn_806e9cf0(this: usize, name: usize) -> bool {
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
pub unsafe fn fn_806e9b20() -> u32 {
    0x8035_8104
}

/// Destroys one block-actor state object.
///
/// Same deleting-destructor wrapper as [`fn_806511d0`]: the generic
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
/// high - the raw words contain the same guard pair as [`fn_806511d0`]; this
/// copy keeps one extra, redundant `beq` at `0x806E9AE4` that the C folds
/// away, and it does not change the branch targets.
pub unsafe fn fn_806e9ac0(object: usize, free: i32) -> usize {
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
pub unsafe fn fn_806e9c10(this: usize) -> usize {
    let mut current = this;
    let mut step = 0;
    while step < 5 {
        let next = platform::read_u32(current + 0x30) as usize;
        if vmethod0(next, 0x0C) != 0 {
            return current;
        }
        current = next;
        step += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x806E_9C10u32), || fn_806e9c10(current))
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
pub unsafe fn fn_806e9db0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_806e9de0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
