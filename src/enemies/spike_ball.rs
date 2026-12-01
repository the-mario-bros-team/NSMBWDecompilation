//! `daGabonRock_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Rebinds the `throw_rock` clip and resets the three speeds.
///
/// # Original
/// - Ghidra: `FUN_8068C820` at `0x8068c820` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c820_FUN_8068c820.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; resource `+0x3EC`, model `+0x3F0`,
///   clip `+0x430`, variant `(flags +0x04) & 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the clip from the `PTR_s_throw_rock` table at `0x807EF008`, binds it
/// at `+0x430`, applies frame `0.0` through `0x80169F80`, and clears
/// `+0xE8..+0xF0`.
///
/// # Safety
/// `actor + 0x3EC` must be a live resource container and `+0x3F0` a live model.
///
/// # Confidence
/// high - the table index, the clip creation, the frame call and the three
/// cleared floats are explicit.
pub unsafe fn fn_8068c820(actor: usize) {
    let variant = (platform::read_u32(actor + 4) & 1) as usize;
    let clip = abi_call2!(
        0x8023_A0B0,
        actor + 0x3EC,
        platform::read_u32(crate::platform::rel(0x807E_F008) + variant * 4)
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9A70)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807C_9A70));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
}

/// Restores the spawn transform and re-enables the actor.
///
/// # Original
/// - Ghidra: `FUN_8068C8B0` at `0x8068c8b0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c8b0_FUN_8068c8b0.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; spawn position `+0x478..+0x480`, model
///   `+0x3F0`, matrix `+0x7C`, angles `+0x100`, flags `+0x120`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the model, copies the spawn position into `+0xAC..+0xB4`, rebuilds the
/// matrix, runs `0x8008C3E0(actor + 0x148, actor, 0x807C9AB0)`, sets the
/// `+0x1E6` byte and refreshes, then sets bit `2` of `+0x120`.
///
/// # Safety
/// `actor + 0x3F0` must be a live model and `0x8008C330` must accept the
/// `+0x148` block.
///
/// # Confidence
/// high - every store and call is explicit; only the callee roles are unknown.
pub unsafe fn fn_8068c8b0(actor: usize) {
    abi_call2!(0x8016_8520, actor + 0x3F0, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x478)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x47C)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x480)));
    abi_call2!(0x8016_F050, actor + 0x7C, actor + 0x100);
    abi_call3!(0x8008_C3E0, actor + 0x148, actor, crate::platform::rel(0x807C_9AB0u32));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_9e(1);
    abi_call1!(0x8008_C330, actor + 0x148);
    crate::game::layouts::DBaseActor::at(actor as usize).set_flags_120(crate::game::layouts::DBaseActor::at(actor as usize).flags_120() | 2);
}

/// Sets up the thrown-rock attack: copies the player slot and arms the motion.
///
/// # Original
/// - Ghidra: `FUN_8068CA80` at `0x8068ca80` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ca80_FUN_8068ca80.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; owner handle `+0x468`, speeds
///   `+0xE8..+0xF4`, height `+0x4A8`, animation byte `+0x175`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the owner's `+0x348` byte, resets the four speed words, starts the
/// motion block at `+0x1EC`, rewrites the height with the floor probe
/// `0x8068C5A0`, sets animation `9`, and for flagged actors raises `+0xB4`.
///
/// # Safety
/// The owner handle at `+0x468` must resolve and `0x8068C5A0` must be reachable.
///
/// # Confidence
/// medium - all stores are literal; the return register of the paired-single
/// helper `0x8068C5A0` is recovered with `f32::from_bits`, and `+0x175` is
/// `// inferred:` as an animation id.
pub unsafe fn fn_8068ca80(actor: usize) {
    let owner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x468)) as usize;
    platform::write_u8(actor + 0x348, platform::read_u8(owner + 0x348));
    platform::write_f32(actor + 0xE8, platform::read_f32(crate::platform::rel(0x807C_9A70)));
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_9AFC)));
    platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(0x807C_9AFC)));
    platform::write_f32(actor + 0xF4, platform::read_f32(crate::platform::rel(0x807C_9A70)));
    abi_call5!(
        0x8006_D090,
        actor + 0x1EC,
        actor,
        crate::platform::rel(0x807C_9A74u32),
        0,
        crate::platform::rel(0x807C_9A80u32)
    );

    // observed: the C prints `(double)FUN_8068c5a0(...)`; the helper returns a
    // single-precision height in f1 despite its paired-single save bracket.
    let height = call_f32_u32(
        crate::platform::rel(0x8068_C5A0),
        platform::read_f32(actor + 0x4A8),
        actor as u32,
    );
    platform::write_f32(actor + 0x4A8, f32::from_bits(height));

    platform::write_u8(actor + 0x175, 9);
    if (platform::read_u32(actor + 4) >> 0x1C) & 1 != 0 {
        platform::write_f32(actor + 0xB4, platform::read_f32(crate::platform::rel(0x807C_9B88)));
    }
}

/// Plays the death effect and clears the horizontal speed pair.
///
/// # Original
/// - Ghidra: `FUN_8068CC90` at `0x8068cc90` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068cc90_FUN_8068cc90.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; position `+0xAC..+0xB4`, surface byte
///   `+0x38F`, speeds `+0xF8`/`+0x114`, animation byte `+0x175`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800929F0(effect manager, position, slot << 16, -1, scale)`, spawns
/// sound `0x282` at the same point, and writes `+0x114`, `+0xF8`, `+0x175`.
///
/// # Safety
/// The effect manager at `0x80429EE8` and the sound manager at `0x80429D60`
/// must be live.
///
/// # Confidence
/// medium - the vectors, the shift and every store are literal; the third
/// position component is the constant `6016.0` at `0x807C9B90`.
pub unsafe fn fn_8068cc90(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9B90)),
    ]);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
    ]);

    abi_call5!(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        (crate::game::layouts::DActor::at(actor as usize).layer() as u32) << 0x10,
        0xFFFF_FFFF,
        scale.as_mut_ptr() as u32
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, position.as_ptr() as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x282,
        sample.as_ptr() as u32,
        0
    );

    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_9AEC)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(platform::read_f32(crate::platform::rel(0x807C_9AE8)));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(0);
}

/// Applies gravity and the vertical clamp, then reports the landing.
///
/// # Original
/// - Ghidra: `FUN_8068CD70` at `0x8068cd70` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068cd70_FUN_8068cd70.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; gravity `+0xF8`, rate `+0x114`, height
///   `+0x4A8`, position `+0xB0`, speeds `+0xEC`/`+0x114`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the two angle halfwords, and when the actor reaches the floor rewrites
/// `+0xB0`, `+0xEC`, `+0x114`, `+0x4A8` and spawns sound `0x2C8`.
///
/// # Safety
/// The actor and the sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// medium - the constants and stores are literal; the two angle increments
/// (`0x100`, `0x40`) are `// inferred:` as spin speeds, and the floor probe
/// `0x8068C5A0` is called by address.
pub unsafe fn fn_8068cd70(actor: usize) {
    call_f32x2_u32(
        0x8015_F470,
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).gravity().abs(),
        (actor + 0xEC) as u32,
    );
    abi_call1!(0x8006_CD40, actor);

    let top = platform::read_f32(crate::platform::rel(0x807C_9B40)) + platform::read_f32(actor + 0x4A8);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x100)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x40)) as i16);

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= top {
        let drop = platform::read_f32(actor + 0x4A8) - platform::read_f32(crate::platform::rel(0x807C_9B80));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(top);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_9AF4)));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_9AF8)));

        let height = call_f32_u32(crate::platform::rel(0x8068_C5A0), drop, actor as u32);
        platform::write_f32(actor + 0x4A8, f32::from_bits(height));

        let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x2C8,
            sample.as_ptr() as u32,
            0
        );
    }
}

/// Second copy of [`fn_8068cc90`] (the export is byte-identical).
///
/// # Original
/// - Ghidra: `FUN_8068CE50` at `0x8068ce50` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ce50_FUN_8068ce50.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; same fields as [`fn_8068cc90`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`fn_8068cc90`]: the death effect, sound `0x282`, and the three
/// field writes.
///
/// # Safety
/// Same as [`fn_8068cc90`].
///
/// # Confidence
/// medium - the two exports differ only in their address; the same inferred
/// field roles apply.
pub unsafe fn fn_8068ce50(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9B90)),
    ]);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
        platform::read_f32(crate::platform::rel(0x807C_9AFC)),
    ]);

    abi_call5!(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        (crate::game::layouts::DActor::at(actor as usize).layer() as u32) << 0x10,
        0xFFFF_FFFF,
        scale.as_mut_ptr() as u32
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, position.as_ptr() as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x282,
        sample.as_ptr() as u32,
        0
    );

    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_9AEC)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(platform::read_f32(crate::platform::rel(0x807C_9AE8)));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(0);
}

/// Steps the two spin angles without the floor test.
///
/// # Original
/// - Ghidra: `FUN_8068CF30` at `0x8068cf30` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068cf30_FUN_8068cf30.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; gravity `+0xF8`, rate `+0x114`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xEC` through `0x8015F470`, then adds `0x100`/`0x40` to the two
/// angle halfwords.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the call, the two increments and the base update are literal.
pub unsafe fn fn_8068cf30(actor: usize) {
    call_f32x2_u32(
        0x8015_F470,
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).gravity().abs(),
        (actor + 0xEC) as u32,
    );
    abi_call1!(0x8006_CD40, actor);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x100)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x40)) as i16);
}

/// Snapshots the owner's player slot and rebuilds the aim constants.
///
/// # Original
/// - Ghidra: `FUN_8068CF90` at `0x8068cf90` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068cf90_FUN_8068cf90.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; owner handle `+0x468`, spawn height
///   `+0x488`, animation byte `+0x175`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the owner's `+0x348` slot byte into `+0x348`/`+0x484`, selects the two
/// per-slot tables at `0x807C9B98`/`0x807C9AE0`, writes the four speed words,
/// the rate `+0x11C`, the height `+0x488`, the three `+0xDC..+0xE4` values, sets
/// animation `9` and restarts the motion block.
///
/// # Safety
/// The owner handle at `+0x468` must resolve.
///
/// # Confidence
/// medium - the indexing and every store are literal; the two tables are
/// `// inferred:` as per-player spin speeds from their `2.0`/`-2.0` entries.
pub unsafe fn fn_8068cf90(actor: usize) {
    let owner = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x468)) as usize;
    let slot = platform::read_u8(owner + 0x348);
    let index = slot as usize * 4;

    platform::write_u8(actor + 0x348, slot);
    platform::write_u32(actor + 0x484, slot as u32);
    platform::write_f32(actor + 0xE8, platform::read_f32(crate::platform::rel(0x807C_9B98) + index));
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_9B34)));
    platform::write_f32(actor + 0xF0, platform::read_f32(crate::platform::rel(0x807C_9A70)));
    platform::write_f32(actor + 0xF4, platform::read_f32(crate::platform::rel(0x807C_9AE0) + index));
    platform::write_f32(actor + 0x11C, platform::read_f32(crate::platform::rel(0x807C_9B58)));
    platform::write_u32(actor + 0x488, platform::read_u32(actor + 0xB0));
    platform::write_f32(actor + 0xDC, platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    platform::write_f32(actor + 0xE0, platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    platform::write_f32(actor + 0xE4, platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    platform::write_u8(actor + 0x175, 9);

    abi_call5!(
        0x8006_D090,
        actor + 0x1EC,
        actor,
        crate::platform::rel(0x807C_9A74u32),
        0,
        crate::platform::rel(0x807C_9A80u32)
    );
}

/// Selects the wall-bounce state when the contact probe reports a hit.
///
/// # Original
/// - Ghidra: `FUN_8068D330` at `0x8068d330` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068d330_FUN_8068d330.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; variants `+0xDC..+0xE4`, surface byte
///   `+0x38F`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the variant speed triple from `0x807C9AF8`-family constants, probes
/// `0x80075270(x, y, surface, 0)`, and on result `1` dispatches descriptor
/// `0x8082AD30`.
///
/// # Safety
/// The actor and the contact probe must be live.
///
/// # Confidence
/// high - the flag test, both constant triples, the four-argument probe and the
/// guarded dispatch are literal.
pub unsafe fn fn_8068d330(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    if (platform::read_u32(actor + 4) & 1) == 1 {
        let value = platform::read_f32(crate::platform::rel(0x807C_9BB8));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(value);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(value);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(value);
    } else {
        let value = platform::read_f32(crate::platform::rel(0x807C_9AFC));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(value);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(value);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(value);
    }

    let contact = call_f32x2_u32x2(
        0x8007_5270,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        0,
    );
    if contact == 1 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AD30));
    }
}

/// Turns the spin angle toward or away from the owner's slot.
///
/// # Original
/// - Ghidra: `FUN_8068D450` at `0x8068d450` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068d450_FUN_8068d450.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; slot byte `+0x348`, owner slot word
///   `+0x484`, speed `+0xE8`, angle `+0x100`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds or subtracts `(short)(896.0 * |+0xE8|)` from the `+0x100` angle.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the comparison, the constant and both angle updates are literal.
pub unsafe fn fn_8068d450(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    let step = (platform::read_f32(crate::platform::rel(0x807C_9BA8)) * platform::read_f32(actor + 0xE8).abs())
        as i32 as i16;
    if platform::read_u8(actor + 0x348) as u32 == platform::read_u32(actor + 0x484) {
        platform::write_u16(
            actor + 0x100,
            platform::read_u16(actor + 0x100).wrapping_add(step as u16),
        );
    } else {
        platform::write_u16(
            actor + 0x100,
            platform::read_u16(actor + 0x100).wrapping_sub(step as u16),
        );
    }
}

/// Steps both spin angles without the gravity term.
///
/// # Original
/// - Ghidra: `FUN_8068D510` at `0x8068d510` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068d510_FUN_8068d510.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the three base updates `0x8006CD90`/`0x8006CDE0`/`0x8006CD40`, then
/// adds `0x338`/`0x80` to the two angle halfwords.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the three calls and the two increments are literal; the export prints
/// the first call without an argument, so `actor` is passed explicitly as in
/// [`fn_806513f0`].
pub unsafe fn fn_8068d510(actor: usize) {
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x338)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x80)) as i16);
}

/// Advances the rolling `gabon_rock` actor and reports the ground transition.
///
/// Re-aims the actor (`0x8068C450`), integrates the two speeds, derives the spin
/// direction from the horizontal-speed sign, steps the side angle toward the
/// quarter-turn target for the `+0x348` side and steps the primary angle by
/// `896 * |speed|` (floor 192). While the contact record is live it plays the
/// first-contact smoke/landing pair, damps the vertical speed by `-0.5` (clapped
/// to zero below `0.75` with the roll-stop sound), copies the ground band and
/// aim mode out of the probe, and either fires the impact effect or the iron
/// spark. It finally enters the landing state when the contact query reports a
/// hit.
///
/// # Original
/// - Ghidra: `FUN_8068d060` at `0x8068D060` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068d060_FUN_8068d060.c`
///
/// # Arguments
/// * `actor` - the `0x720`-byte actor; speeds `+0xE8`/`+0xEC`, angles
///   `+0x100`/`+0x102`, ground probe `+0x1EC`, side byte `+0x348`,
///   direction `+0x484`, ground height `+0x488`, ground band `+0x490`,
///   aim mode `+0x494`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both angles, the direction word, the damped vertical speed, the
/// remembered ground height and the band/mode pair; plays sound ids `0x2D8`
/// and `0x2D7` through the manager at `0x80429D60`.
///
/// # Safety
/// The ground probe at `actor + 0x1EC` must be live and the sound manager cell
/// at `0x80429D60` must hold a live manager.
///
/// # Confidence
/// high - every guard, store and call argument is literal; the 16-bit step
/// floor (`extsh` before `cmpi 192`) and the single-precision damping test are
/// both preserved.
pub unsafe fn fn_8068d060(actor: usize) {
    fn_8068c450(actor);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    // observed: 0x807C9A70 is 0.0f; a zero speed leaves the direction alone.
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x();
    if speed > 0.0 {
        platform::write_u32(actor + 0x484, 0);
    } else if speed < 0.0 {
        platform::write_u32(actor + 0x484, 1);
    }

    // observed: 0x807C9BA4 is `s16[2] = {0x4000, 0xC000}`.
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let target = platform::read_u16(crate::platform::rel(0x807C_9BA4) + side * 2) as i16;
    abi_call3!(0x8015_F4F0, actor + 0x102, target, 0x1C0);

    // observed: 0x807C9BA8 is 896.0f; the floor test is on the sign-extended
    // low half of the truncated step, not on the full i32.
    let mut step = (platform::read_f32(crate::platform::rel(0x807C_9BA8)) * speed.abs()) as i32;
    if (step as i16) < 192 {
        step = 192;
    }

    let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16;
    if side as u32 == platform::read_u32(actor + 0x484) {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle.wrapping_add(step as u16)) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle.wrapping_sub(step as u16)) as i16);
    }

    let contact = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    let status = abi_call1!(0x8007_2BC0, actor + 0x1EC);
    if status == 0 {
        if contact != 0 {
            // A plain copy of the ground height, not a delta.
            platform::write_f32(actor + 0x488, crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
        }
    } else {
        if contact == 0 {
            fn_8068c720(actor);
            let volume = fn_8068c400(actor);
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call5!(
                0x8019_8FC0,
                platform::read_u32(0x8042_9D60),
                0x2D8,
                sample.as_ptr() as u32,
                volume,
                0
            );
        }

        // observed: 0x807C9BAC is -0.5f, 0x807C9BB0 is 0.75f.
        let vertical = platform::read_f32(crate::platform::rel(0x807C_9BAC)) * crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(vertical);
        if vertical.abs() < platform::read_f32(crate::platform::rel(0x807C_9BB0)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(0.0);
            let volume = fn_8068c400(actor);
            let handle = platform::read_u32(actor);
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call6!(
                0x8019_95A0,
                platform::read_u32(0x8042_9D60),
                0x2D7,
                handle,
                sample.as_ptr() as u32,
                volume,
                0
            );
        }

        let band = abi_call1!(0x8007_0760, actor + 0x1EC);
        platform::write_u32(actor + 0x490, band);
        if band == 0 {
            platform::write_u32(actor + 0x494, 2);
        } else {
            let mode = abi_call2!(0x8007_0820, actor + 0x1EC, side as u32);
            platform::write_u32(actor + 0x494, mode);
        }

        if fn_8068bb70(actor) != 0 {
            fn_8068bbf0(actor);
        } else if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() != 0.0 {
            fn_8068c6b0(actor);
        }
    }

    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
        fn_8068c140(actor, platform::read_u32(actor + 0x484) ^ 1);
    }
}

/// Falls through the land-smoke burst, or runs the floor probe that fires the
/// `0x8082ACF0` event.
///
/// # Original
/// - Ghidra: `FUN_8068cb40` at `0x8068CB40` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068cb40_FUN_8068cb40.c`
///
/// # Arguments
/// * `this` - live actor; height `+0x4A8`, floor `+0xB0`, position `+0xAC`,
///   angles `+0x100`/`+0x102` and the `+0x394` listener.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps both angle halfwords; when the raised height is below `+0xB0` it
/// queries `0x80075270` and may dispatch the `+0x394` slot `+0x18`; otherwise
/// it emits `Wm_en_landsmoke_s`, queues sound `0x2C8`, latches `+0xEC`/`+0xB0`
/// and rewrites `+0x4A8` through `0x8068C5A0`.
///
/// # Safety
/// `this` must be live; the `0x80429D60` sound manager and the `+0x394`
/// listener must be initialised.
///
/// # Confidence
/// high - the branch polarity was re-read from the raw words
/// (`fcmpo cr0,f2(b0),f0(10.0+h)` + `cror cr0.EQ,LT,EQ` + `bne`), the
/// `10.0`/`1.5`/`5500.0`/`1.75`/`8.0` pool values and the `0x338`/`0x80`
/// halfword steps are literal.
pub unsafe fn fn_8068cb40(this: usize) {
    platform::call1(0x8006_CDE0, this as u32);
    abi_call1!(0x8006_CD40, this);

    let height = crate::game::layouts::DaGabonRock::at(this as usize).unk_4a8();
    let raised = platform::read_f32(crate::platform::rel(0x807C_9B40)) + height;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16).wrapping_add(0x338)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(0x80)) as i16);

    if raised < crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        let hit = call_f32_u32x2(
            0x8007_5270,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            0,
        );
        if hit == 1 {
            let listener = platform::read_u32(this + 0x394) as usize;
            let slot = platform::read_u32(listener + 0x18) as usize;
            abi_call2!(slot, this + 0x394, crate::platform::rel(0x8082_ACF0u32));
        }
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        height,
        platform::read_f32(crate::platform::rel(0x807C_9B14)),
    ]);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_F0A4u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2C8,
        sample.as_ptr() as u32,
        0
    );

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_9B8C)));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(raised);
    let next = call_f32_u32(
        crate::platform::rel(0x8068_C5A0),
        height - platform::read_f32(crate::platform::rel(0x807C_9B80)),
        this as u32,
    );
    crate::game::layouts::DaGabonRock::at(this as usize).set_unk_4a8(f32::from_bits(next));
}

/// Clears the actor's three speed words, runs the `+0x98` class slot and sets
/// the vertical limit.
///
/// Writes `0.0` (from `0x807C_9A70`) to `+0xE8`, `+0xEC` and `+0xF0`,
/// dispatches vtable slot `+0x98` of the class vtable at `+0x60`, then stores
/// the `1900.0` constant from `0x807C_9BB4` at `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_8068d2c0` at `0x8068_D2C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068d2c0_FUN_8068d2c0.c`
///
/// # Arguments
/// * `this` - live actor; class vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three float stores, one virtual call and the `+0xB4` float store.
///
/// # Safety
/// `this` must be live and `+0x60` must hold a vtable with a valid `+0x98`
/// slot.
///
/// # Confidence
/// high - the `lfs`/`stfs` offsets, the zero constant and the `1900.0`
/// (`0x44ED8000`) constant are literal; Ghidra's `DAT_807c9a70` is the `0.0`
/// word.
pub unsafe fn fn_8068d2c0(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_9A70));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    actor_method0(this, 0x98);

    // observed: `lis r3,0x807d` + `lfs f0,-0x644c(r3)` -> 0x807C9BB4 = 1900.0.
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9BB4)));
}

/// Drives the "held item" hand-over sequence on the actor that owns `+0x468`.
///
/// Resolves `+0x468` with `0x80162D00`; when the owner exists, its `+0x390`
/// byte is clear and the virtual `+0x394 -> +0x28` view reports status `0` (bit
/// 30 of `-status | status` clear), the body runs the long arm: `+0x4A8` is
/// dropped to `owner[+0xB0] - 8.0` once it reaches `0.0`, the owner's `+0x584`
/// frame is copied onto `this[+0x430]`, frame `38.0` is requested and the
/// `+0x148` sub-object is reset. Otherwise the elapsed `+0x430` value is
/// compared against `40.0`: above it the `+0x394` virtual `+0x18` slot is called
/// with `0x8082AD70`, at or below it `0x80162510` runs on the actor.
///
/// # Original
/// - Ghidra: `FUN_8068c940` at `0x8068_C940` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068c940_FUN_8068c940.c`
/// - Raw words: `85830394` is `lwzu r12,0x394(r3)` (pointer load *and* base
///   update), so the virtual `+0x28` call receives `owner+0x394`; `7c0300d0`
///   (`neg`), `7c001b78` (`or`) and `54000fff` (`rlwinm. r0,r0,1,31,31`) test
///   bit 30 of `-status | status`; `8068c9c4` branches on `owner[+0x36C] == 1`;
///   `xl449` folds each `fcmpo` pair against `0x807C9A70` (`0.0`) and
///   `0x807C9B20` (`40.0`); `0x80162510` is the only non-virtual callee that is
///   not a float getter/setter.
///
/// # Arguments
/// * `this` - actor state; owner handle `+0x468`, timer `+0x4A8`, animation
///   `+0x430`, sub-object `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4A8` and calls up to five targets, including two virtual slots.
///
/// # Safety
/// `this` must be live and the object behind `+0x468` must hold a vtable at
/// `+0x394` whose slots `+0x28`/`+0x18` are valid.
///
/// # Confidence
/// medium-high - every offset, constant and branch is literal; the
/// `-status | status` bit-30 test is emitted as such because it is not exactly
/// `status == 0` (they only differ at `0x80000000`), and the roles of
/// `0x80162510`/`0x8008C330` are `// unknown:`.
pub unsafe fn fn_8068c940(this: usize) {
    let owner = abi_call1!(0x8016_2D00, crate::game::layouts::DaGabonRock::at(this as usize).unk_468()) as usize;
    if owner != 0 && platform::read_u8(owner + 0x390) == 0 {
        let view = vmethod0(owner + 0x394, 0x28) as usize;
        let status = vmethod1(view, 0x14, 0x8035_8004);
        // observed: bit 30 of `(-status | status)` is clear for `0`.
        if (status.wrapping_neg() | status) & 0x4000_0000 == 0
            && platform::read_u8(owner + 0x36C) != 1
        {
            if platform::read_f32(crate::platform::rel(0x807C_9A70)) <= crate::game::layouts::DaGabonRock::at(this as usize).unk_4a8() {
                // observed: 0x807CB9C8-era `8.0` is loaded from 0x807C9B80.
                crate::game::layouts::DaGabonRock::at(this as usize).set_unk_4a8(platform::read_f32(owner + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_9B80)));
            }
            let frame = call_f32_1(0x8016_8080, (owner + 0x584) as u32);
            call_f32_u32(0x8016_8FE0, frame, (this + 0x430) as u32);
            if call_f32_u32(0x8016_90E0, platform::read_f32(crate::platform::rel(0x807C_9B84)), (this + 0x430) as u32)
                == 0
            {
                return;
            }
            abi_call1!(0x8008_C330, this + 0x148);
            return;
        }
    }

    let elapsed = call_f32_1(0x8016_8080, (this + 0x430) as u32);
    if platform::read_f32(crate::platform::rel(0x807C_9B20)) < elapsed {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_AD70));
    } else {
        abi_call1!(0x8016_2510, this);
    }
}
