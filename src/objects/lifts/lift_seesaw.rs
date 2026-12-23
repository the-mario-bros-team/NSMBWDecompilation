//! `daLiftSeesaw_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


/// Restores the lift's steering constants and clears its steering state.
///
/// # Original
/// - Ghidra: `FUN_806dc7e0` at `0x806DC7E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc7e0_FUN_806dc7e0.c`
///
/// # Arguments
/// * `this` - lift actor; constants `+0x490`/`+0x494`/`+0x498`, motion block
///   `+0x430`, steering pair `+0x4A4`/`+0x4A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three words at `0x807FBDF0..0x807FBDF8` into `+0x490..+0x498`,
/// restarts the `+0x430` motion block and clears the two steering bytes.
///
/// # Safety
/// `this` must be live and the motion block initialised.
///
/// # Confidence
/// medium - the three copies and the two clears are literal; the roles of the
/// three globals are `// unknown:`.
pub unsafe fn fn_806dc7e0(this: usize) {
    platform::write_u32(this + 0x494, platform::read_u32(crate::platform::rel(0x807F_BDF4)));
    platform::write_u32(this + 0x490, platform::read_u32(crate::platform::rel(0x807F_BDF0)));
    platform::write_u32(this + 0x498, platform::read_u32(crate::platform::rel(0x807F_BDF8)));
    abi_call1!(0x800D_AE80, this + 0x430);
    platform::write_u8(this + 0x4A5, 0);
    platform::write_u8(this + 0x4A4, 0);
}

/// Clamps and applies the lift's lateral steering step.
///
/// # Original
/// - Ghidra: `FUN_806dc850` at `0x806DC850` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc850_FUN_806dc850.c`
///
/// # Arguments
/// * `this` - lift actor; steering pair `+0x4A4`/`+0x4A5`, limit `+0x4A0`,
///   heading `+0x104`, exit flag `+0x49C`, state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sums the two steering bytes into a step, clamps it to `-0x7F..0x7F`, adds it
/// to the heading, arrests and halves the step at the `+0x4A0` limit, and - when
/// [`fn_806dc660`] reports no contact - raises the step to at least `0x10` inside
/// the `-0x3FF..0x3FF` heading window or latches a `-1`/`-2`/`1`/`2` direction
/// byte into `+0x4A4`. Stores the step in `+0x4A5` and the heading in `+0x104`;
/// when `+0x49C` is set and no pad input is active it switches to `0x8082DC68`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - every branch and constant is literal; the direction latch is
/// Ghidra's byte trick `(byte)(-step >> 24) & ~(byte)(step >> 24)`, which reduces
/// to `-2` for a positive step and `-1` otherwise.
pub unsafe fn fn_806dc850(this: usize) {
    let mut step = platform::read_u8(this + 0x4A5) as i8 as i32
        + platform::read_u8(this + 0x4A4) as i8 as i32;
    if step < -0x7F {
        step = -0x7F;
    } else if step > 0x7F {
        step = 0x7F;
    }

    let limit = platform::read_i32(this + 0x4A0);
    let mut heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32 + step;
    if limit < heading {
        step = -(step >> 1);
        heading = limit;
    } else if heading < -limit {
        step = -(step >> 1);
        heading = -limit;
    }

    if fn_806dc660(this) == 0 {
        let mut direction = 0i8;
        if (heading as u32).wrapping_add(0x3FF) < 0x7FF {
            if (step as u32).wrapping_add(0xF) < 0xF {
                step = -0x10;
            // observed 0x806DC90C: `cmpli r30,0xF` + `bc 12,1` skips the clamp for
            // unsigned steps above 0xF, so a large negative step is kept.
            } else if (step as u32) < 0x10 {
                step = 0x10;
            }
        } else if heading < 0 {
            direction = if step < 0 { 2 } else { 1 };
        } else {
            direction = if step > 0 { -2 } else { -1 };
        }
        platform::write_u8(this + 0x4A4, direction as u8);
    }

    platform::write_u8(this + 0x4A5, step as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((heading as u16) as i16);

    if platform::read_u32(this + 0x49C) != 0 {
        let quiet = (platform::read_u32(platform::read_u32(0x8042_A078) as usize + 4) & platform::read_u32(this + 0x35C)) == 0
            && (platform::read_u32(platform::read_u32(0x8042_A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358)) == 0;
        if quiet {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DC68));
        }
    }
}


/// Rebuilds the model matrix of the `test_lift` part from the actor position.
///
/// # Original
/// - Ghidra: `FUN_806dc9e0` at `0x806DC9E0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc9e0_FUN_806dc9e0.c`
///
/// # Arguments
/// * `this` - lift actor; position `+0xAC`/`+0xB0`/`+0xB4`, heading `+0x104`,
///   matrix `+0x7C`, model `+0x3F0`, matrix source `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the actor position into `+0x7C`, installs the heading as the yaw lane,
/// binds the matrix to the model with `0x8016A170`/`0x8016A150`/`0x8016A1A0`
/// and advances it with virtual `+0x14`.
///
/// # Safety
/// `this` must be live and the model initialised.
///
/// # Confidence
/// high - the position, the heading, both matrix helpers and the virtual slot are
/// literal.
pub unsafe fn fn_806dc9e0(this: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [DBaseActor::at(this).angle().z() as u16]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, yaw.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, this + 0x3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x3F0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x3F0, 0);
    vmethod0(this + 0x3F0, 0x14);
}

/// Releases one actor of the third copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806dccc0` at `0x806DCCC0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dccc0_FUN_806dccc0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `this` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` when non-null and `0x802B9280(this)` when
/// `free > 0`; byte-identical to [`fn_806d90e0`].
///
/// # Safety
/// `this` must be a live object of this family.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_806dccc0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806dcde0` at `0x806DCDE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dcde0_FUN_806dcde0.c`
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
/// - Ghidra: `FUN_806dcde0` at `0x806DCDE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dcde0_FUN_806dcde0.c`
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
pub unsafe fn fn_806dcde0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806dce10` at `0x806DCE10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dce10_FUN_806dce10.c`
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
/// - Ghidra: `FUN_806dce10` at `0x806DCE10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dce10_FUN_806dce10.c`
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
pub unsafe fn fn_806dce10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/test_lift.brres` and binds its single pane.
///
/// # Original
/// - Ghidra: `FUN_806dc5b0` at `0x806DC5B0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc5b0_FUN_806dc5b0.c`
///
/// # Arguments
/// * `this` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_test_lift_807fbdd8` from `s_g3d_test_lift_brres_807fbdc4`, resolves
/// the `test_lift` pane with `0x80239E30`, binds it with `0x80169D90` (node count
/// `0x20`) and releases the accessor.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the pane name and the whole call sequence are literal.
pub unsafe fn fn_806dc5b0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_BDD8u32),
        crate::platform::rel(0x807F_BDC4u32)
    );
    platform::write_u32(this + 0x3EC, resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, this + 0x3EC, crate::platform::rel(0x807F_BDD8u32))]);
    abi_call6!(
        0x8016_9D90,
        this + 0x3F0,
        binding.as_mut_ptr() as u32,
        this + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_90E0, this + 0x3D0);
}

/// Picks a lateral steering direction from the players next to the lift.
///
/// # Original
/// - Ghidra: `FUN_806dc660` at `0x806DC660` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dc660_FUN_806dc660.c`
///
/// # Arguments
/// * `this` - lift actor; child list `+0x440`, position x `+0xAC`, steering byte
///   `+0x4A4`.
///
/// # Returns
/// `1` when at least one player kind was seen, `0` otherwise.
///
/// # Side effects
/// For every player child, compares the horizontal distance against the two
/// thresholds `0x807CB950` and `0x807CB980` (`1` = far, `2` = very far, sign
/// from the x order), sums the votes, clamps the sum to `-2..2` and stores
/// `-2 * sum` into `+0x4A4` when the sum is non-zero.
///
/// # Safety
/// `this` must be live and the child list consistent.
///
/// # Confidence
/// medium - every branch, threshold and store is literal; the two thresholds are
/// `// inferred:` as near/far distances and the vote meaning is `// inferred:`.
pub unsafe fn fn_806dc660(this: usize) -> i32 {
    let mut seen = 0i32;
    let mut vote = 0i32;

    let mut node = platform::read_u32(this + 0x440) as usize;
    while node != 0 {
        let other = platform::read_u32(node + 4) as usize;
        let kind = DActor::at(other).kind();
        if kind == 1 || kind == 2 {
            seen = 0;
            let distance =
                (DBaseActor::at(this).pos().x() - DBaseActor::at(other).pos().x()).abs();
            let near = platform::read_f32(crate::platform::rel(0x807C_B950));
            let far = platform::read_f32(crate::platform::rel(0x807C_B980));
            if distance <= near || far < distance {
                if far < distance {
                    seen = 2;
                }
            } else {
                seen = 1;
            }
            if DBaseActor::at(other).pos().x() < DBaseActor::at(this).pos().x() {
                seen = -seen;
            }
            vote += seen;
            seen = 1;
        }
        node = platform::read_u32(node + 0xC) as usize;
    }

    if seen != 0 {
        if vote < -2 {
            vote = -2;
        }
        if vote > 2 {
            vote = 2;
        }
        if vote == 0 {
            seen = 0;
        }
        platform::write_u8(this + 0x4A4, (-(vote << 1)) as u8);
    }
    seen
}
