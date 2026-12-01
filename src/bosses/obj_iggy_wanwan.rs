//! `daObjIggyWanwan_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Binds the `magic_body` clip into the sled's second holder and resets motion.
///
/// # Original
/// - Ghidra: `FUN_8070cda0` at `0x8070CDA0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cda0_FUN_8070cda0.c`
///
/// # Arguments
/// * `owner` - live sled actor; archive `+0x540`, holder `+0x544`, clip
///   `+0x584`, cached model `+0x5EC`, second holder `+0x5F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `magic_body`, ticks both holders, then clears the velocity pair and
/// the `+0x628` counter.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// high - every offset, the `magic_body` name and the constants are literal.
pub unsafe fn fn_8070cda0(owner: usize) {
    let mut name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, owner + 0x540, crate::platform::rel(0x8080_56B0u32))]);
    abi_call4!(
        0x8016_51F0,
        owner + 0x584,
        owner + 0x544,
        name.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C900)),
        (owner + 0x544) as u32,
        (owner + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + 0x584) as u32,
    );

    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A270, owner + 0x540, crate::platform::rel(0x8080_56B8u32))]); // "magic_body"
    platform::write_u32(owner + 0x5EC, model[0]);
    abi_call5!(
        0x8016_7800,
        owner + 0x5F0,
        owner + 0x544,
        model.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(owner + 0x544, 0x18, (owner + 0x5F0) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_C9A8)),
        (owner + 0x5F0) as u32,
        0,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    platform::write_u32(owner + 0x628, 0);
}

/// Steps the sled's two holders and toggles the `+0x628` flip under the ground
/// timer.
///
/// # Original
/// - Ghidra: `FUN_8070ceb0` at `0x8070CEB0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070ceb0_FUN_8070ceb0.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`/`+0x5F0`, heading
///   `+0x104`, timer `+0xEC`, animation index `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks each holder's `+0x14`/`+0x1C` slot, advances the heading through
/// `0x8015F4F0`, and flips the animation index on ground contact.
///
/// # Safety
/// `owner` must be live with all three holders initialised.
///
/// # Confidence
/// high - the virtual slots, the table read and the flip are literal.
pub unsafe fn fn_8070ceb0(owner: usize) {
    vmethod0(owner + 0x544, 0x1C);
    vmethod0(owner + 0x5C0, 0x14);
    vmethod0(owner + 0x5F0, 0x14);
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    abi_call3!(
        0x8015_F4F0,
        owner + 0x104,
        platform::read_u16(crate::platform::rel(0x807C_C910) + platform::read_u32(owner + 0x628) as usize * 2)
            as i16 as i32 as u32,
        0x200
    );
    if crate::game::layouts::DBaseActor::at(owner as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && fn_8070c340(owner)
    {
        platform::write_u32(owner + 0x628, platform::read_u32(owner + 0x628) ^ 1);
        crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }
}

/// Re-binds the primary clip and clears the sled's motion pair.
///
/// # Original
/// - Ghidra: `FUN_8070cf90` at `0x8070CF90` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070cf90_FUN_8070cf90.c`
///
/// # Arguments
/// * `owner` - live sled actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8070c7a0`], zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets
/// `+0x114 = -0x807CC968` and clears `+0x628`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070c7a0()` prints no argument; the sibling binds all read the
/// actor's own archive, so the actor is forwarded here.
pub unsafe fn fn_8070cf90(owner: usize) {
    fn_8070c7a0(owner);
    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    platform::write_u32(owner + 0x628, 0);
}

/// Runs the sled's ground/effect helpers and toggles the animation index.
///
/// # Original
/// - Ghidra: `FUN_8070d000` at `0x8070D000` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d000_FUN_8070d000.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`, heading `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks both holders, runs [`fn_8070c410`] and [`fn_8070c4f0`], then the same
/// heading update and flip as [`fn_8070ceb0`].
///
/// # Safety
/// `owner` must be live and both holders initialised.
///
/// # Confidence
/// high - the call order, table read and flip are literal.
pub unsafe fn fn_8070d000(owner: usize) {
    vmethod0(owner + 0x544, 0x1C);
    vmethod0(owner + 0x5C0, 0x14);
    fn_8070c410(owner);
    fn_8070c4f0(owner);
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    abi_call3!(
        0x8015_F4F0,
        owner + 0x104,
        platform::read_u16(crate::platform::rel(0x807C_C910) + platform::read_u32(owner + 0x628) as usize * 2)
            as i16 as i32 as u32,
        0x200
    );
    if crate::game::layouts::DBaseActor::at(owner as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && fn_8070c340(owner)
    {
        platform::write_u32(owner + 0x628, platform::read_u32(owner + 0x628) ^ 1);
        crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }
}

/// Re-binds the first animation set and applies the two scaled countdowns.
///
/// # Original
/// - Ghidra: `FUN_8070d0d0` at `0x8070D0D0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d0d0_FUN_8070d0d0.c`
///
/// # Arguments
/// * `owner` - live sled actor; speed flags `+0x6ED`/`+0x791`, countdown
///   `+0x794`, tilt `+0x114`, timer pair `+0x12C`/`+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8070c880`] and [`fn_8070cd30`], writes the countdown and tilt,
/// clears the velocity pair, and decrements `+0x791` once.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070c880()` prints no argument and is forwarded the actor; all
/// offsets and constants are literal.
pub unsafe fn fn_8070d0d0(owner: usize) {
    fn_8070c880(owner);
    if platform::read_u8(owner + 0x6ED) == 0 {
        platform::write_u16(
            owner + 0x794,
            platform::read_f32(crate::platform::rel(0x807C_C938)) as i32 as u16,
        );
        crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    } else {
        platform::write_u16(
            owner + 0x794,
            (platform::read_f32(crate::platform::rel(0x807C_C938)) / platform::read_f32(crate::platform::rel(0x807C_C924))) as i32 as u16,
        );
        crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C924)));
    }

    fn_8070cd30(owner);
    let zero = platform::read_f32(crate::platform::rel(0x807C_C900));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(zero);
    platform::write_u32(owner + 0x628, 0);

    if platform::read_u8(owner + 0x791) != 0 {
        platform::write_u8(owner + 0x791, platform::read_u8(owner + 0x791) - 1);
        platform::write_u16(
            owner + 0x794,
            (platform::read_f32(crate::platform::rel(0x807C_C938)) / platform::read_f32(crate::platform::rel(0x807C_C97C))) as i32 as u16,
        );
        crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C97C)));
    }
}

/// Re-binds the first animation set and enters the landing state.
///
/// # Original
/// - Ghidra: `FUN_8070d6a0` at `0x8070D6A0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d6a0_FUN_8070d6a0.c`
///
/// # Arguments
/// * `owner` - live sled actor; flags `+0x791`/`+0x6ED`, timers
///   `+0xE8..+0xF4`, countdown `+0x794`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8070c970`], clears the timers and `+0x790`, sets `+0x794 = 8`, and
/// reports sound `0x562` or `0x563` from the position.
///
/// # Safety
/// `owner` must be live and the sound manager initialised.
///
/// # Confidence
/// medium - `FUN_8070c970()` prints no argument and is forwarded the actor.
pub unsafe fn fn_8070d6a0(owner: usize) {
    fn_8070c970(owner);
    let zero = platform::read_u32(crate::platform::rel(0x807C_C900));
    platform::write_u32(owner + 0x628, 0);
    crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(f32::from_bits(zero));
    platform::write_u32(owner + 0x6E4, zero);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).speed_target().set_x(f32::from_bits(zero));
    platform::write_u8(owner + 0x790, 0);
    platform::write_u16(owner + 0x794, 8);

    let manager = platform::read_u32(0x8042_9D5C);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    if platform::read_u8(owner + 0x791) == 0 && platform::read_u8(owner + 0x6ED) == 0 {
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + 0xAC);
        abi_call4!(0x8019_7F00, manager, 0x562, position.as_mut_ptr() as u32, 0);
    } else {
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + 0xAC);
        abi_call4!(0x8019_7F00, manager, 0x563, position.as_mut_ptr() as u32, 0);
    }
}

/// Binds the second animation set and switches the actor into state `1`.
///
/// # Original
/// - Ghidra: `FUN_8070d9e0` at `0x8070D9E0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d9e0_FUN_8070d9e0.c`
///
/// # Arguments
/// * `owner` - live sled actor; timer `+0x6E4`, countdown `+0x794`, state
///   `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8070cb50`] and [`fn_8070cd30`], clears the countdown and sets the
/// state word to `1`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070cb50()` prints no argument and is forwarded the actor.
pub unsafe fn fn_8070d9e0(owner: usize) {
    fn_8070cb50(owner);
    platform::write_u32(owner + 0x6E4, platform::read_u32(crate::platform::rel(0x807C_C900)));
    fn_8070cd30(owner);
    platform::write_u16(owner + 0x794, 0);
    crate::game::layouts::DActor::at(owner as usize).set_action_state(1);
}

/// Advances the sled's three-state landing sequence.
///
/// # Original
/// - Ghidra: `FUN_8070da40` at `0x8070DA40` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070da40_FUN_8070da40.c`
///
/// # Arguments
/// * `owner` - live sled actor; state `+0x360`, countdown `+0x794`, position
///   `+0xAC`, target height `+0x638`, flags `+0x6EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In state `1` binds the fourth animation set and moves to state `2`; in state
/// `2` picks the forward speed and enters state `3`; in state `3` steps the
/// shared helpers and reports one of two interface events.
///
/// # Safety
/// `owner` must be live and the interface at `+0x60` initialised.
///
/// # Confidence
/// high - the three states, every constant and both event pointers are literal.
pub unsafe fn fn_8070da40(owner: usize) {
    vmethod0(owner + 0x544, 0x1C);
    vmethod0(owner + 0x5C0, 0x14);
    fn_8070c410(owner);
    fn_8070c4f0(owner);
    fn_8070c6d0(owner);

    let state = crate::game::layouts::DActor::at(owner as usize).action_state() as i32;
    if state == 1 {
        if platform::read_u16(owner + 0x794) == 0 {
            fn_8070cc40(owner);
            platform::write_u16(owner + 0x794, 0);
            crate::game::layouts::DActor::at(owner as usize).set_action_state(2);
        }
    } else if state == 2 {
        if platform::read_u16(owner + 0x794) == 0 {
            let mut speed = platform::read_f32(crate::platform::rel(0x807C_CA38));
            if platform::read_f32(crate::platform::rel(0x807C_C900))
                < platform::read_f32(owner + 0x638) - crate::game::layouts::DBaseActor::at(owner as usize).pos().x()
            {
                speed = platform::read_f32(crate::platform::rel(0x807C_C9A8));
            }
            let speed = platform::read_f32(crate::platform::rel(0x807C_C970)) * speed;
            crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C974))));
            crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(speed);
            crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C978)));
            crate::game::layouts::DActor::at(owner as usize).set_action_state(3);
        }
    } else if state == 3 {
        abi_call1!(0x8006_CDE0, owner);
        abi_call1!(0x8009_55F0, owner);
        if fn_8070c340(owner) {
            if platform::read_u8(owner + 0x6EC) == 0 {
                vmethod1(owner + 0x60, 0xD4, crate::platform::rel(0x8082_F5F0));
            } else {
                vmethod1(owner + 0x60, 0xD4, crate::platform::rel(0x8082_F6B0));
            }
        }
    }
}

/// Binds the fourth animation set with the doubled tilt and countdown `/3`.
///
/// # Original
/// - Ghidra: `FUN_8070dbd0` at `0x8070DBD0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070dbd0_FUN_8070dbd0.c`
///
/// # Arguments
/// * `owner` - live sled actor; countdown `+0x794`, tilt `+0x114`, flag
///   `+0x791`, timer `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8070ca60`], clears the velocity pair and `+0x628`, scales the tilt
/// by `0x807CC97C` and sets `+0x791 = 3`.
///
/// # Safety
/// `owner` must be live and the model archive open.
///
/// # Confidence
/// medium - `FUN_8070ca60()` prints no argument and is forwarded the actor.
pub unsafe fn fn_8070dbd0(owner: usize) {
    fn_8070ca60(owner);
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    platform::write_u16(
        owner + 0x794,
        platform::read_f32(crate::platform::rel(0x807C_C944)) as i32 as u16,
    );
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C900))));
    crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)) * platform::read_f32(crate::platform::rel(0x807C_C97C)));
    platform::write_u32(owner + 0x628, 0);
    platform::write_u8(owner + 0x791, 3);
}

/// Clears the sled's motion pair and reports sound `0x56E`.
///
/// # Original
/// - Ghidra: `FUN_8070e120` at `0x8070E120` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070e120_FUN_8070e120.c`
///
/// # Arguments
/// * `owner` - live sled actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets `+0x114 = -0x807CC968`,
/// clears `+0x628` and reports sound `0x56E`.
///
/// # Safety
/// `owner` must be live and the sound manager initialised.
///
/// # Confidence
/// high - every store, the conversion and the four sound arguments are literal.
pub unsafe fn fn_8070e120(owner: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_C900));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).set_accel(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(owner as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_C968)));
    platform::write_u32(owner + 0x628, 0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, owner + 0xAC);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x56E,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Runs the sled's three holders and emits the `Wm_ig_wanwanbig` bite idle.
///
/// # Original
/// - Ghidra: `FUN_8070e1b0` at `0x8070E1B0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070e1b0_FUN_8070e1b0.c`
///
/// # Arguments
/// * `owner` - live sled actor; holders `+0x544`/`+0x5C0`/`+0x5F0`, radius
///   `+0xDC`, heading `+0x104`, hit flag `+0xEC`, effect object `+0x798`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the holders, runs [`fn_8070c600`], rescales `+0xDC..+0xE4` through
/// `0x8015F470`, writes the two globals at `0x80805664`/`0x80805668`, and
/// either reports the bite event or plays `Wm_ig_wanwanbig`.
///
/// # Safety
/// `owner` must be live, all three holders and the effect object initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the shared scale pair
/// `0x807CCA10`/`0x807CCA3C` and the two globals keep `// unknown:` roles.
pub unsafe fn fn_8070e1b0(owner: usize) {
    vmethod0(owner + 0x544, 0x1C);
    vmethod0(owner + 0x5C0, 0x14);
    vmethod0(owner + 0x5F0, 0x14);
    abi_call1!(0x8006_CDE0, owner);
    abi_call1!(0x8009_55F0, owner);
    fn_8070c600(owner);

    let mut radius = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(owner as usize).scale().x()]);
    let scaled = call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_CA18)),
        platform::read_f32(crate::platform::rel(0x807C_C988)),
        radius.as_mut_ptr() as u32,
    );
    crate::game::layouts::DBaseActor::at(owner as usize).scale().set_x(radius[0]);
    crate::game::layouts::DBaseActor::at(owner as usize).scale().set_y(radius[0]);
    crate::game::layouts::DBaseActor::at(owner as usize).scale().set_z(radius[0]);

    // observed: the two globals receive the same product of three floats.
    let spread = platform::read_f32(crate::platform::rel(0x807C_CA3C))
        * platform::read_f32(crate::platform::rel(0x807C_CA10))
        * radius[0];
    platform::write_f32(crate::platform::rel(0x8080_5664), spread);
    platform::write_f32(crate::platform::rel(0x8080_5668), spread);

    abi_call2!(0x8008_C3E0, owner + 0x148, owner);
    abi_call3!(
        0x8015_F4F0,
        owner + 0x104,
        platform::read_u16(crate::platform::rel(0x807C_C910) + platform::read_u32(owner + 0x628) as usize * 2)
            as i16 as i32 as u32,
        0x200
    );
    if crate::game::layouts::DBaseActor::at(owner as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && fn_8070c340(owner)
    {
        platform::write_u32(owner + 0x628, platform::read_u32(owner + 0x628) ^ 1);
        crate::game::layouts::DBaseActor::at(owner as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }

    // observed: the C's `(-value | value) < 0` test is the sign bit of the
    // helper's result.
    if (scaled as i32) < 0 {
        vmethod1(owner + 0x60, 0xD4, crate::platform::rel(0x8082_F5B0));
    } else {
        abi_call2!(0x8016_A1A0, owner + 0x544, 0);
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
        abi_call3!(
            0x8016_8180,
            owner + 0x544,
            0,
            matrix.as_mut_ptr() as u32
        );
        let method = ptr_at(ptr_at(owner + 0x798) + 0xA4);
        abi_call4!(
            method,
            owner + 0x798,
            crate::platform::rel(0x8080_56F8u32), // observed: "Wm_ig_wanwanbig"
            0,
            matrix.as_mut_ptr() as u32
        );
    }
}

/// Six-entry animation/digit selector for the cursor-position screen.
///
/// # Original
/// - Ghidra: `FUN_8070D1F0` at `0x8070D1F0` (1200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d1f0_FUN_8070d1f0.c`
///
/// # Arguments
/// * `this` - selector screen: selection index at `+0x628`, mode at `+0x6E0`,
///   direction at `+0x6DC`, locks at `+0x6EC`/`+0x6ED`/`+0x791`, angle at
///   `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs five helper bodies, the `+0x104` animation start, the two index-driven
/// `0x8015F4F0`/`0x8015F560` key tests of the six arms, the `%6` mode advance
/// and one of the `0x8082F630`/`0x8082F6B0` cells.
///
/// # Safety
/// `this` must be a live screen object with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the `0x4330` ladder converts the constant 1024 through the scaled
/// table, all six arms land on the same tail, and the `%6` uses the
/// `0x2AAAAAAB` magic the export shows.
pub unsafe fn fn_8070d1f0(this: usize) {
    vmethod0(this + 0x544, 0x1C);
    vmethod0(this + 0x5C0, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C410), this);
    abi_call1!(crate::platform::rel(0x8070_C4F0), this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    abi_call1!(crate::platform::rel(0x8070_C6D0), this);

    let index = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_628() as usize;
    abi_call3!(
        0x8015_F4F0,
        this + 0x104,
        platform::read_u16(crate::platform::rel(0x807C_C910) + index * 2) as i16 as i32,
        0x200
    );

    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && abi_call1!(crate::platform::rel(0x8070_C340), this) != 0
    {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_628(crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_628() ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_C9E4)));
    }

    // observed: 1024.0 through the `0x4330` ladder, scaled by 1.5 or 2.0.
    let mut duration: i32 = 0x400;
    if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6ed() != 0 {
        duration = (1024.0f32 * platform::read_f32(crate::platform::rel(0x807C_C924))) as i32 as i16 as i32;
    }
    if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_791() != 0 {
        duration = (1024.0f32 * platform::read_f32(crate::platform::rel(0x807C_C97C))) as i32 as i16 as i32;
    }

    let direction = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6dc() as usize;
    let mode = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e0();
    let mut pressed = 0u32;
    if mode == 0 {
        if direction == 0 {
            let a = abi_call3!(0x8015_F4F0, this + 0x100, 0, duration);
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(
                0x8015_F4F0,
                this + 0x100,
                platform::read_u16(crate::platform::rel(0x807C_C90C) + direction * 2) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    } else if mode == 1 {
        pressed = 1;
    } else if mode == 2 {
        if direction == 0 {
            let a = abi_call3!(
                0x8015_F4F0,
                this + 0x100,
                platform::read_u16(crate::platform::rel(0x807C_C90E)) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(0x8015_F4F0, this + 0x100, 0, duration);
            let b = abi_call3!(
                0x8015_F560,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                -duration
            );
            pressed = a & b;
        }
    } else if mode == 3 {
        if direction == 0 {
            let a = abi_call3!(0x8015_F4F0, this + 0x100, 0, duration);
            let b = abi_call3!(
                0x8015_F560,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908) + (1 - direction) * 2) as i16 as i32,
                -duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(
                0x8015_F560,
                this + 0x100,
                platform::read_u16(crate::platform::rel(0x807C_C90C) + (1 - direction) * 2) as i16 as i32,
                -duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908) + direction * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    } else if mode == 4 {
        pressed = 1;
    } else if mode == 5 {
        if direction == 0 {
            let a = abi_call3!(
                0x8015_F4F0,
                this + 0x100,
                platform::read_u16(crate::platform::rel(0x807C_C90C)) as i16 as i32,
                duration
            );
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908)) as i16 as i32,
                duration
            );
            pressed = a & b;
        } else {
            let a = abi_call3!(0x8015_F4F0, this + 0x100, 0, duration);
            let b = abi_call3!(
                0x8015_F4F0,
                this + 0x102,
                platform::read_u16(crate::platform::rel(0x807C_C908) + (1 - direction) * 2) as i16 as i32,
                duration
            );
            pressed = a & b;
        }
    }

    if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6ec() == 0 {
        if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_794() == 0 && pressed != 0 {
            let current = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e0() as i32;
            let next = if direction == 0 {
                (current + 1) % 6
            } else {
                (current + 5) % 6
            };
            crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6e0(next as u32);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0x200) as i16);
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_F630));
        }
    } else {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_F6B0));
    }
}

/// Updates the fade byte, the direction flip and the six-way arm pose table.
///
/// # Original
/// - Ghidra: `FUN_8070dc70` at `0x8070DC70` (1196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070dc70_FUN_8070dc70.c`
///
/// # Arguments
/// * `this` - actor: matrix `+0x544`, view `+0x5C0`, fade byte `+0x792`,
///   direction `+0x6DC`, arm index `+0x6E0`, gate halfword `+0x794`, side word
///   `+0x628`, vertical speed `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes virtual `+0x1C` on `+0x544` and `+0x14` on `+0x5C0`, runs four
/// REL-local updates, advances or saturates the fade byte `+0x792`, writes the
/// two angle words at `+0x100`/`+0x102` from the `s16` tables at `0x807CC908` /
/// `0x807CC90C`, and when `+0x794` is exactly zero flips `+0x6DC`, steps
/// `+0x6E0` by `+1` or `+5` modulo six and posts `0x8082F630` through virtual
/// `+0xD4`.
///
/// # Safety
/// `this` must be a live actor whose `+0x544`/`+0x5C0` blocks and `+0x60` owner
/// hold valid vtables.
///
/// # Confidence
/// high - every arm of the export's six-way switch is reproduced literally,
/// including the arms that call `0x8015F560` (`F560`, mirroring) for the
/// *positive* direction; `T90C`/`T908` are the tables at `0x807CC90C` /
/// `0x807CC908`.
pub unsafe fn fn_8070dc70(this: usize) {
    vmethod0(this + 0x544, 0x1C);
    vmethod0(this + 0x5C0, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C410), this);
    abi_call1!(crate::platform::rel(0x8070_C4F0), this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    // observed: `lbz`/`cmpwi 253`/`bge` - the byte is zero-extended, so the test
    // is an unsigned `< 0xFD`.
    let fade = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_792();
    if fade < 0xFD {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_792(fade.wrapping_add(2));
        abi_call2!(crate::platform::rel(0x8070_C590), this, 0);
    } else {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_792(0xFF);
        abi_call2!(crate::platform::rel(0x8070_C590), this, 1);
    }

    // observed: `lhax` from 0x807CC910 with index `side * 2`; the table holds
    // {0x1800, -0x1800}.
    let side = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_628() as i32;
    abi_call3!(
        0x8015_F4F0,
        this + 0x104,
        s16_table(crate::platform::rel(0x807C_C910), side) as u32,
        0x200
    );

    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_C900))
        && abi_call1!(crate::platform::rel(0x8070_C340), this) != 0
    {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_628(crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_628() ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C9E4))));
    }

    let state = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e0() as i32;
    let dir = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6dc() as i32;
    // observed: `subfic r0,r0,1` for the mirrored table index.
    let other = 1 - dir;
    match state {
        0 => {
            if dir == 0 {
                // observed: the element at 0x807CC90E is T90C[1].
                abi_call3!(
                    0x8015_F560,
                    this + 0x100,
                    s16_table(crate::platform::rel(0x807C_C90E), 0) as u32,
                    200
                );
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    200
                );
            }
        }
        1 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    200
                );
            }
        }
        2 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(
                    0x8015_F560,
                    this + 0x100,
                    s16_table(crate::platform::rel(0x807C_C90C), dir) as u32,
                    200
                );
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            }
        }
        3 => {
            if dir == 0 {
                abi_call3!(
                    0x8015_F560,
                    this + 0x100,
                    s16_table(crate::platform::rel(0x807C_C90C), dir) as u32,
                    0xFFFF_FF38
                );
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            } else {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            }
        }
        4 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            } else {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    0xFFFF_FF38
                );
            }
        }
        5 => {
            if dir == 0 {
                abi_call3!(0x8015_F4F0, this + 0x100, 0, 200);
                abi_call3!(
                    0x8015_F4F0,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), dir) as u32,
                    200
                );
            } else {
                abi_call3!(
                    0x8015_F560,
                    this + 0x100,
                    s16_table(crate::platform::rel(0x807C_C90C), other) as u32,
                    0xFFFF_FF38
                );
                abi_call3!(
                    0x8015_F560,
                    this + 0x102,
                    s16_table(crate::platform::rel(0x807C_C908), other) as u32,
                    0xFFFF_FF38
                );
            }
        }
        _ => {}
    }

    // observed: `lhz r0,1940(r30)` / `cmpwi cr0,r0,0` / `bne` - a plain
    // equality test on the halfword, not a sign test.
    if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_794() == 0 {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6ec(0);
        let next_dir = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6dc() ^ 1;
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6dc(next_dir);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0x200) as i16);
        // observed: 0x8070E094..0x8070E0E4 is the signed `% 6` magic
        // (`0x2AAAAAAB` + `mulhw`), which is Rust's `%` on `i32`.
        let step = if next_dir == 0 { 1 } else { 5 };
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6e0((((crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e0() as i32) + step) % 6) as u32);
        let method = ptr_at(ptr_at(this + 0x60) + 0xD4);
        abi_call2!(method, this, crate::platform::rel(0x8082_F630u32));
    }
}

/// Advances the carried-object trail actor by one step along its cell path.
///
/// The body refreshes the `+0x544` matrix and the `+0x5C0` view, ramps the speed
/// at `+0x6E4` (1.0, or 1.0 * 1.5 with the `+0x6ED` flag) up to 10.0, builds the
/// contact vector at `+0xE8` from the current cell, normalises it, advances the
/// position and snaps back to the cell when the remaining distance is below 10.0.
///
/// # Original
/// - Ghidra: `FUN_8070d790` at `0x8070D790` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8070d790_FUN_8070d790.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC..+0xB4`, direction `+0xE8..+0xF0`, speed
///   `+0x6E4`, per-frame delta `+0x6E8`, lane `+0x6DC`, cell `+0x6E0`, cells at
///   `+0x6F8 + 0x48*lane + 0x0C*cell`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x1C` on `+0x544`, `+0x14` on `+0x5C0`, virtual `+0xD4` with
/// `0x8082F670` when it snaps back, and calls `0x8070C6D0`, `0x80170980` and
/// `0x801C14C0`.
///
/// # Safety
/// `this` must be a live actor with initialised `+0x544`/`+0x5C0` blocks.
///
/// # Confidence
/// high - every guard, store and constant is in the instruction stream.
pub unsafe fn fn_8070d790(this: usize) {
    vmethod0(this + 0x544, 0x1C);
    vmethod0(this + 0x5C0, 0x14);
    abi_call1!(crate::platform::rel(0x8070_C6D0), this);

    if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_794() == 0 {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_790(1);
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_C92C)); // 1.0
    let speed = if crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6ed() == 0 {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e4() + one
    } else {
        crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e4() + one * platform::read_f32(crate::platform::rel(0x807C_C924)) // 1.5
    };
    let limit = platform::read_f32(crate::platform::rel(0x807C_C928)); // 10.0
    crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6e4(if speed > limit { limit } else { speed });

    let lane = (crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6dc() as i32) as usize;
    let cell = (crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e0() as i32) as usize;
    let base = this + lane * 0x48 + cell * 0x0C;
    let dx = platform::read_f32(base + 0x6F8) - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let dy = platform::read_f32(base + 0x6FC) - crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let dz = platform::read_f32(base + 0x700) - crate::game::layouts::DBaseActor::at(this as usize).pos().z();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(dx);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(dy);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(dz);
    abi_call1!(0x8017_0980, this + 0xE8);

    let speed = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e4();
    let step_x = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * speed;
    let step_y = crate::game::layouts::DBaseActor::at(this as usize).speed().y() * speed;
    let step_z = crate::game::layouts::DBaseActor::at(this as usize).speed().z() * speed;
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + step_x;
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + step_y;
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z() + step_z;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(y);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(z);

    let base = this + lane * 0x48 + cell * 0x0C;
    let delta = crate::platform::GuestLocal::new( [
        platform::read_f32(base + 0x6F8) - x,
        platform::read_f32(base + 0x6FC) - y,
        platform::read_f32(base + 0x700) - z,
    ]);
    if call_f32_1(0x801C_14C0, ((delta.as_ptr() as *const [f32; 3])) as u32) < limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(platform::read_f32(base + 0x6F8));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(base + 0x6FC));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(base + 0x700));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        abi_call2!(
            platform::read_u32(vtable + 0xD4) as usize,
            this,
            crate::platform::rel(0x8082_F670u32)
        );
    }

    let grown = crate::game::layouts::DaObjIggyWanwan::at(this as usize).unk_6e8() + platform::read_f32(crate::platform::rel(0x807C_C950)); // 0.2
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_C94C)); // 0.5
    crate::game::layouts::DaObjIggyWanwan::at(this as usize).set_unk_6e8(if grown > ceiling { ceiling } else { grown });
}
