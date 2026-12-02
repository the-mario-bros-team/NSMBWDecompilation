//! `daWmKuribo_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the Goomba actor's animation rig in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises `+0x184`,
/// replaces the vtable with `0x8081B170`, initialises the `+0x6E8` holder and
/// the `+0x704` motion holder, sets the interface vtable pair `0x803295D8` /
/// `0x80329548` around `+0x744`, and builds one 0x38-byte element at `+0x770`.
///
/// # Original
/// - Ghidra: `FUN_80791e60` at `0x80791E60` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791e60_FUN_80791e60.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the vtable/field layout and runs five embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store and call is literal; `0x800F5FD0` and `0x800F6F40`
/// are printed without their `this` argument, which is re-supplied.
pub unsafe fn fn_80791e60(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x60, 0x8031_BF68);
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_B170));
    // unknown: 0x80069020 initialises the +0x6E8 animation holder.
    abi_call1!(0x8006_9020, object + 0x6E8);
    // unknown: 0x80169CD0 initialises the +0x704 motion holder.
    abi_call1!(0x8016_9CD0, object + 0x704);
    platform::write_u32(object + 0x744, 0x8032_95D8);
    platform::write_u32(object + 0x748, 0);
    platform::write_u32(object + 0x74C, 0);
    // unknown: 0x8016A5E0 initialises the +0x750 interface object.
    abi_call1!(0x8016_A5E0, object + 0x750);
    platform::write_u32(object + 0x744, 0x8032_9548);
    platform::write_u32(object + 0x76C, 0);
    abi_call5!(0x802D_C9A0, object + 0x770, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    object
}


/// Loads `g3d/kuribo.brres` and its Goomba animation set.
///
/// Opens the `+0x6E8` render block, loads the archive, binds the `kuribo`
/// model into the `+0x704` animation (0x224-byte pane), builds the walk
/// animation at `+0x770`, builds the second animation at `+0x744`, points both
/// animation objects at their panes and finishes with the `character_SV` model.
///
/// # Original
/// - Ghidra: `FUN_80792110` at `0x80792110` (432 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792110_FUN_80792110.c`
///
/// # Arguments
/// * `this` - live actor; Ghidra prints no parameters and recovers the object
///   through the `0x802DCD70` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the archive and its sub-objects and writes `+0x6E8`, `+0x704`,
/// `+0x744`, `+0x770`, `+0x7A4` and the model at `+0x00`.
///
/// # Safety
/// `this` must be a constructed actor and the resource manager at `0x8042A038`
/// must be initialised.
///
/// # Confidence
/// medium - the strides, counts and names are literal; the two single-name
/// pointers at `0x8081B0C0`/`0x8081B0C4` cannot be resolved from the export and
/// the callees are unnamed NW4R helpers.
pub unsafe fn fn_80792110(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x6E8,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_B0DCu32), // observed: "kuribo"
        crate::platform::rel(0x8081_B0C8u32)  // observed: "g3d/kuribo.brres"
    )]);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, archive.as_mut_ptr() as u32, crate::platform::rel(0x8081_B0DCu32)));
    abi_call6!(
        0x8016_9D90,
        this + 0x704,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0x224,
        1,
        0
    );
    let mut clip = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_A0B0,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_B0C0)) // unknown: pane name pointer
    ));
    let mut walk = crate::platform::GuestLocal::new( [*model, *clip]);
    abi_call5!(
        0x8016_50D0,
        this + 0x770,
        (walk.as_mut_ptr().add(0) as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0
    );
    platform::write_u8(this + 0x7A4, 0);
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_FF58)),
        (this + 0x770) as u32,
    );
    let mut second = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_A200,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_B0C4)) // unknown: clip name pointer
    ));
    let mut pair = crate::platform::GuestLocal::new( [*model, *second]);
    abi_call6!(
        0x8016_6830,
        this + 0x744,
        (pair.as_mut_ptr().add(0) as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32,
        this + 0x6E8,
        0,
        1
    );
    abi_call3!(0x8016_6F40, this + 0x744, 0, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_FF58)),
        (this + 0x744) as u32,
        0,
    );
    vmethod1(this + 0x704, 0x18, (this + 0x770) as u32);
    vmethod1(this + 0x704, 0x18, (this + 0x744) as u32);
    if abi_call1!(0x800F_87E0, this) != 0 {
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_FF5C)),
            (this + 0x770) as u32,
        );
    }
    abi_call1!(0x800F_2A30, this + 0x704);
    abi_call1!(0x8006_90E0, this + 0x6E8);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(0x8081_B0E4u32), // observed: "character_SV"
        crate::platform::rel(0x8081_B0F8u32), // observed: "g3d/model.brres"
        crate::platform::rel(0x8081_B0E4u32),
        1
    );
}

/// Advances the Goomba's walk animation and applies the three pose floats.
///
/// # Original
/// - Ghidra: `FUN_807922c0` at `0x807922C0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807922c0_FUN_807922c0.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x14` slot of the `+0x744` animation and `0x800F8820` with the
/// three floats `0x807CFF60`, `0x807CFEB4` and `0x807CFEB0`.
///
/// # Safety
/// `this` must be live with both animation objects constructed.
///
/// # Confidence
/// medium - the receiver, slot and three float constants are literal; the
/// callee's role (animation blend) is inferred.
pub unsafe fn fn_807922c0(this: usize) {
    vmethod0(this + 0x744, 0x14);
    call_f32x3_u32x2(
        0x800F_8820,
        platform::read_f32(crate::platform::rel(0x807C_FF60)),
        platform::read_f32(crate::platform::rel(0x807C_FEB4)),
        platform::read_f32(crate::platform::rel(0x807C_FEB0)),
        this as u32,
        (this + 0x704) as u32,
    );
}

/// Binds the Goomba's model by variant and sets its enemy name.
///
/// When the variant byte `(+0x04 >> 16) & 0xFF` is 1, the enemy is registered
/// with the name `Enemy` at `+0xAC`, `+0x6D8` is cleared, `+0x6DC`/`+0x6E0` are
/// set to `-1` and the colour block `+0xDC..+0xE4` gets `0x807CFF64`. Otherwise
/// the low nibble selects the model table `0x8031BEFC` (0) or `0x8031BF20` (1).
///
/// # Original
/// - Ghidra: `FUN_80792320` at `0x80792320` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792320_FUN_80792320.c`
///
/// # Arguments
/// * `this` - live actor whose `+0x04` word carries the variant and class.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the colour words and state fields, may bind a model table.
///
/// # Safety
/// `this` must be a live actor and `0x801006E0` must accept the name pointer.
///
/// # Confidence
/// high - every mask, constant, store and table address is literal.
pub unsafe fn fn_80792320(this: usize) {
    let type_word = platform::read_u32(this + 4);
    if (type_word >> 16) & 0xFF == 1 {
        abi_call3!(
            0x8010_06E0,
            platform::read_u32(0x8042_A18C),
            crate::platform::rel(0x8081_B108u32), // observed: "Enemy"
            this + 0xAC
        );
        let colour = platform::read_u32(crate::platform::rel(0x807C_FF64));
        platform::write_u8(this + 0x6D8, 0);
        platform::write_u32(this + 0x6DC, 0xFFFF_FFFF);
        platform::write_u32(this + 0x6E0, 0xFFFF_FFFF);
        platform::write_u32(this + 0xDC, colour);
        platform::write_u32(this + 0xE0, colour);
        platform::write_u32(this + 0xE4, colour);
    } else {
        match type_word & 0xF {
            0 => {
                abi_call4!(0x800F_7560, this, 0x8031_BEFC, 0xFFFF_FFFF, 0);
            }
            1 => {
                abi_call4!(0x800F_7560, this, 0x8031_BF20, 0xFFFF_FFFF, 1);
            }
            _ => {}
        }
    }
    abi_call1!(0x800F_78E0, this);
}

/// Starts the Goomba's two-stage walk animation.
///
/// # Original
/// - Ghidra: `FUN_80792520` at `0x80792520` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792520_FUN_80792520.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `+0x6C8`, `2` to `+0x6CC`, calls `0x800F8AD0` and sets the
/// flag byte `+0x7A8`.
///
/// # Safety
/// `this` must be live with the animation objects constructed.
///
/// # Confidence
/// medium - both stores, the flag and the explicit call are literal;
/// `0x800F84C0` is printed with no arguments, so its role is inferred.
pub unsafe fn fn_80792520(this: usize) {
    platform::call1(0x800F_84C0, this as u32);
    platform::write_u32(this + 0x6C8, 1);
    platform::write_u32(this + 0x6CC, 2);
    abi_call1!(0x800F_8AD0, this);
    platform::write_u8(this + 0x7A8, 1);
}

/// Seeds the animation rate and starts the `skl_root` effect when idle.
///
/// # Original
/// - Ghidra: `FUN_807923f0` at `0x807923F0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807923f0_FUN_807923f0.c`
///
/// # Arguments
/// * `this` - live actor with the `+0x704` model pane.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F7CA0` with the constant at `0x807CFEA8` and, when `+0x6E0` is
/// negative, creates effect `2` on `skl_root` and stores the handle at `+0x6E0`.
///
/// # Safety
/// `this` and the effect manager must be live.
///
/// # Confidence
/// medium - the guard, id, string and store are literal; the role of
/// `0x800F7CA0` (animation rate) is inferred from its single float argument.
pub unsafe fn fn_807923f0(this: usize) {
    // observed 0x80792408..0x8079240C: r3 is still `this`.
    crate::platform::guest_fn!(0x800F_7CA0usize, fn(u32, f32))(
        this as u32,
        platform::read_f32(crate::platform::rel(0x807C_FEA8)),
    );
    if platform::read_i32(this + 0x6E0) < 0 {
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            2,
            this + 0x704,
            crate::platform::rel(0x8081_B110u32), // observed: "skl_root"
            0,
            0
        );
        platform::write_u32(this + 0x6E0, handle);
    }
}

/// World-map node start-up / finish sequence.
///
/// State 0 places the node from the `W103` map object and starts the effect;
/// states 2-5 spin it through two staged ramps of `16383` halfword units;
/// state 6 spawns the two handles and the `W101` arrival gate; state 14 plays
/// the second `0x800F69F0` flourish; state 15 retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80792a20` at `0x80792A20` (1,212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792a20_FUN_80792a20.c`
///
/// # Arguments
/// * `this` - map node actor; state `+0x7AC`, timer `+0x7B0`, angle step
///   `+0x7B4`, angle `+0x102`, handles `+0x6DC`/`+0x6E0`, animation `+0x770`.
///
/// # Returns
/// `1` once state 15 has retired the actor, else `0`.
///
/// # Side effects
/// Writes the state/timer/angle fields, the two spawned handles, `+0x124`,
/// `+0x10C`, `+0x114`/`+0x118`, and plays sounds `101`, `102`, `104` plus the
/// `W103`/`W101` effects. The `0x80377DD4` vector is `main.dol` BSS.
///
/// # Safety
/// `this` must be a live map actor and the world-map globals `0x8042A18C`,
/// `0x8042A26C`, `0x8042A27C` must be initialised. The `0x80377DD4` vector must
/// hold the three runtime floats that the C negates.
///
/// # Confidence
/// medium - all states, ids and floats are literal. The C's `0x80162590` guard is
/// called twice on purpose and the state-6 sub-object argument is `+0x704`, not
/// `+0x770`; both are reproduced as written.
pub unsafe fn fn_80792a20(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C);
    let sound = platform::read_u32(0x8042_A27C);
    let effect = platform::read_u32(0x8042_A26C);
    let mut result = 0u32;

    let state = platform::read_u32(this + 0x7AC);
    match state {
        0 => {
            let mut position = crate::platform::GuestLocal::new( [
                platform::read_u32(this + 0xAC),
                platform::read_u32(this + 0xB0),
                platform::read_u32(this + 0xB4),
            ]);
            let mut anchor = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call3!(0x8010_0270, anchor.as_mut_ptr(), scene, crate::platform::rel(0x8081_B11Cu32));
            position[2] = anchor[2];
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(crate::platform::rel(0x807C_FF10)),
                platform::read_f32(crate::platform::rel(0x807C_FF18)) * platform::read_f32(crate::platform::rel(0x807C_FEAC)),
                platform::read_f32(crate::platform::rel(0x807C_FF1C)) * platform::read_f32(crate::platform::rel(0x807C_FEAC)),
                this as u32,
                position.as_mut_ptr() as u32,
                0,
                0x14,
                0x8037_7DE0,
            );
            abi_call4!(0x8010_5240, sound, 0x65, this + 0xAC, 1);
            platform::write_u32(this + 0x7AC, 1);
        }
        1 => {
            if platform::call1(0x800F_6AB0, this as u32) != 0 {
                platform::write_u32(this + 0x7B0, 0x5A);
                abi_call5!(0x8010_3390, effect, 0x0C, this + 0xAC, 0, 0);
                platform::write_u32(this + 0x7AC, 2);
            }
        }
        2 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                abi_call4!(0x8010_5240, sound, 0x66, this + 0xAC, 1);
                platform::write_u32(this + 0x7B0, 5);
                platform::write_u32(this + 0x7AC, 3);
                let angle = platform::read_u16(this + 0x102) as i16 as i32;
                platform::write_i32(this + 0x7B4, (0x3FFF - angle) / 5);
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
            }
        }
        3 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                platform::write_u32(this + 0x7B0, 0x2D);
                platform::write_u32(this + 0x7AC, 4);
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
                let step = platform::read_u32(this + 0x7B4) as u16 as i16;
                let angle = platform::read_u16(this + 0x102) as i16;
                platform::write_u16(this + 0x102, angle.wrapping_add(step) as u16);
            }
        }
        4 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                abi_call4!(0x8010_5240, sound, 0x66, this + 0xAC, 1);
                platform::write_u32(this + 0x7B0, 8);
                platform::write_u32(this + 0x7AC, 5);
                let angle = platform::read_u16(this + 0x102) as i16 as i32;
                platform::write_i32(this + 0x7B4, (-0x3FFF - angle) / 8);
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
            }
        }
        5 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                platform::write_u32(this + 0x7B0, 0x3C);
                platform::write_u32(this + 0x7AC, 6);
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
                let step = platform::read_u32(this + 0x7B4) as u16 as i16;
                let angle = platform::read_u16(this + 0x102) as i16;
                platform::write_u16(this + 0x102, angle.wrapping_add(step) as u16);
            }
        }
        6 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                if platform::read_i32(this + 0x6DC) < 0 {
                    let vtable = platform::read_u32(this + 0x60) as usize;
                    let spawner = abi_call1!(ptr_at(vtable + 0xD0), this);
                    let handle = abi_call6!(
                        0x8010_5440,
                        sound,
                        spawner,
                        0,
                        this + 0xAC,
                        1,
                        1
                    );
                    platform::write_u32(this + 0x6DC, handle);
                }
                if platform::read_i32(this + 0x6E0) < 0 {
                    // observed: the sub-object argument is `this + 0x704`.
                    let handle = abi_call6!(
                        0x8010_3410,
                        effect,
                        2,
                        this + 0x704,
                        crate::platform::rel(0x8081_B110u32),
                        0,
                        0
                    );
                    platform::write_u32(this + 0x6E0, handle);
                }
                {
                    let vtable = platform::read_u32(this + 0x60) as usize;
                    abi_call1!(ptr_at(vtable + 0xB4), this);
                }
                abi_call1!(0x8016_80E0, this + 0x770);
                platform::write_f32(this + 0x10C, platform::read_f32(crate::platform::rel(0x807C_FEA8)));
                platform::write_f32(this + 0x114, platform::read_f32(crate::platform::rel(0x807C_FF5C)));
                platform::write_f32(this + 0x118, platform::read_f32(crate::platform::rel(0x807C_FF5C)));
                abi_call1!(0x8006_CC00, this);
                abi_call1!(0x8006_CD40, this);

                let mut offset = crate::platform::GuestLocal::new( [
                    -platform::read_f32(0x8037_7DD4),
                    -platform::read_f32(0x8037_7DD8),
                    -platform::read_f32(0x8037_7DDC),
                ]);
                abi_call2!(0x800F_6410, this, offset.as_mut_ptr());

                let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
                abi_call3!(0x8010_06E0, scene, crate::platform::rel(0x8081_B124u32), target.as_mut_ptr());
                if platform::read_f32(this + 0xAC)
                    < platform::read_f32(crate::platform::rel(0x807C_FF6C)) + f32::from_bits(target[0])
                {
                    abi_call1!(0x800F_8A80, this);
                    abi_call1!(0x800F_8AD0, this);
                    abi_call1!(0x800F_6CB0, this);
                    call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_FF58)), (this + 0x770) as u32);
                    platform::write_u32(this + 0x7B0, 10);
                    platform::write_u32(this + 0x7AC, 0x0E);
                }
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
            }
        }
        14 => {
            if platform::read_i32(this + 0x7B0) < 1 {
                let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
                abi_call3!(0x8010_06E0, scene, crate::platform::rel(0x8081_B124u32), target.as_mut_ptr());
                let mut offset = crate::platform::GuestLocal::new( [
                    -platform::read_f32(0x8037_7DD4),
                    -platform::read_f32(0x8037_7DD8),
                    -platform::read_f32(0x8037_7DDC),
                ]);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(crate::platform::rel(0x807C_FF24)),
                    platform::read_f32(crate::platform::rel(0x807C_FF2C)) * platform::read_f32(crate::platform::rel(0x807C_FEAC)),
                    platform::read_f32(crate::platform::rel(0x807C_FF30)) * platform::read_f32(crate::platform::rel(0x807C_FEAC)),
                    this as u32,
                    target.as_mut_ptr() as u32,
                    0,
                    0x14,
                    offset.as_mut_ptr() as u32,
                );
                abi_call4!(0x8010_5240, sound, 0x68, this + 0xAC, 1);
                if abi_call1!(0x8016_2590, this) != 0 {
                    let handle = abi_call1!(0x8016_2590, this);
                    abi_call3!(crate::platform::rel(0x8076_D1F0), handle, crate::platform::rel(0x8081_B124u32), crate::platform::rel(0x807C_FF20u32));
                }
                platform::write_u32(this + 0x7AC, 15);
            } else {
                let next = platform::read_i32(this + 0x7B0) - 1;
                platform::write_i32(this + 0x7B0, next);
            }
        }
        15 => {
            if platform::call1(0x800F_6AB0, this as u32) != 0 {
                platform::write_u8(this + 0x124, 0);
                abi_call1!(0x8016_2510, this);
                result = 1;
            }
        }
        _ => {}
    }
    result
}

/// Five-state appear/fly machine of a world-map enemy.
///
/// Plays a `0 -> 1.0` appear animation (state 1), emits the `100` world-map
/// effect plus a particle flourish and aims the velocity at the player (state 2),
/// runs the scale/appear ramp and either repeats the flight or retires (state 3),
/// flies at speed `9.0` and retires within `150.0` of the player (state 4), and
/// re-arms through `0x800F7AB0` (state 5).
///
/// # Original
/// - Ghidra: `FUN_80792570` at `0x80792570` (628 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792570_FUN_80792570.c`
///
/// # Arguments
/// * `this` - the spawned map enemy; state at `+0x6CC`, flight countdown
///   `+0x6C8`, appear object at `+0x770`.
///
/// # Returns
/// `1` when state 5 ran this frame (the caller's "handled" signal), else `0`.
///
/// # Side effects
/// Writes the state word, the appear frame through `0x801680E0`, the velocity
/// through `0x800F6410`, and the world-map effect records.
///
/// # Safety
/// `this` must be live and `[0x8042A1A0]` (the player) readable.
///
/// # Confidence
/// medium - all five states and every call are literal, but the contracts of
/// `0x800F8540` (appear gate), `0x800F6AB0` (appear ramp) and `0x800F7AB0`
/// (re-arm) are named by address only.
pub unsafe fn fn_80792570(this: usize) -> u32 {
    let mut result = 0u32;

    // 1. Appear gate; a zero result means "not ready this frame".
    if abi_call1!(0x800F_8540, this) == 0 {
        return result;
    }

    // 2. Dispatch on +0x6CC; any value outside 1..=5 returns 0.
    let state = platform::read_u32(this + 0x6CC);
    if state == 1 {
        let frame = call_f32_1(0x8016_80C0, (this + 0x770) as u32) + 0.1;
        call_f32_u32(0x8016_80E0, frame, (this + 0x770) as u32);
        if frame > 1.0 {
            platform::write_u32(this + 0x6CC, 2);
        }
    } else if state == 2 {
        if platform::read_i32(this + 0x6DC) < 0 {
            // unknown: 0x80105240 is the world-map effect record submitter.
            abi_call4!(
                0x8010_5240,
                platform::read_u32(0x8042_A27C),
                100,
                this + 0xAC,
                1,
            );
            platform::write_i32(this + 0x6DC, platform::read_i32(this + 0x6DC) + 1);
        }
        // observed: the second float argument is `fmuls f2,f1,f3` at
        // 0x80792668 = 10.0 * 3.5 = 35.0; 3.5 is only the shared factor.
        call_f32x3_u32x5(
            0x800F_69F0,
            10.0,
            35.0,
            3.5,
            this as u32,
            (this + 0xAC) as u32,
            0,
            20,
            0x8037_7DE0,
        );
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let velocity = crate::platform::GuestLocal::new( [
            platform::read_f32(player + 0xAC) - platform::read_f32(this + 0xAC),
            platform::read_f32(player + 0xB0) - platform::read_f32(this + 0xB0),
            platform::read_f32(player + 0xB4) - platform::read_f32(this + 0xB4),
        ]);
        abi_call2!(0x800F_6410, this, velocity.as_ptr() as u32);
        platform::write_u32(this + 0x6CC, 3);
    } else if state == 3 {
        if abi_call1!(0x800F_6AB0, this) != 0 {
            // unknown: 0x80103390 is the named world-map effect spawner.
            abi_call5!(
                0x8010_3390,
                platform::read_u32(0x8042_A26C),
                12,
                this + 0xAC,
                0,
                0,
            );
            if platform::read_i32(this + 0x6C8) <= 0 {
                abi_call1!(0x800F_6CB0, this);
                platform::write_u32(this + 0x6CC, 5);
            } else {
                platform::write_u32(this + 0x6CC, 2);
                platform::write_i32(this + 0x6C8, platform::read_i32(this + 0x6C8) - 1);
            }
        }
    } else if state == 4 {
        platform::write_f32(this + 0x10C, 9.0);
        abi_call1!(0x8006_CC00, this);
        abi_call1!(0x8006_CD40, this);
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let target = crate::platform::GuestLocal::new( [
            platform::read_f32(player + 0xAC),
            platform::read_f32(player + 0xB0),
            platform::read_f32(player + 0xB4),
        ]);
        abi_call4!(
            0x800F_6CD0,
            this,
            this + 0xAC,
            target.as_ptr() as u32,
            0xFFFF_FFFF,
        );
        // 0x801C1650 leaves the squared distance in f1, and 0x802BE470 (a
        // square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, target.as_ptr() as u32, (this + 0xAC) as u32);
        if f32_of_f32(0x802B_E470, squared) < 150.0 {
            abi_call1!(0x800F_6CB0, this);
            platform::write_u32(this + 0x6CC, 5);
        }
    } else if state == 5 {
        // observed: 0x800F7AB0 writes +0x6C4 = 1, +0x6CC = 2, +0x6C8 = 10.
        abi_call1!(0x800F_7AB0, this);
        result = 1;
    }

    result
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_80792a10` at `0x80792A10` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792a10_FUN_80792a10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn fn_80792a10() {}

/// Tail-branches to `0x80162590` and forwards all arguments.
///
/// # Original
/// - Ghidra: `FUN_80792ee0` at `0x80792EE0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80792ee0_thunk_EXT_FUN_80162590.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80162590`.
///
/// # Confidence
/// medium - the only raw word is the tail branch; `0x80162590` is outside this
/// REL, so the one-argument shape is inferred from the surrounding family.
pub unsafe fn fn_80792ee0(this: usize) -> u32 {
    abi_call1!(0x8016_2590, this)
}
