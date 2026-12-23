//! `daGabonRock_c`: 35 functions.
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
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DaGabonRock::at(actor as usize).unk_478()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaGabonRock::at(actor as usize).unk_47c()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaGabonRock::at(actor as usize).unk_480()));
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
    let owner = abi_call1!(0x8016_2D00, crate::game::layouts::DaGabonRock::at(actor as usize).unk_468()) as usize;
    crate::game::layouts::DActor::at(actor as usize).set_facing(platform::read_u8(owner + 0x348));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_9A70)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9AFC))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9AFC))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(platform::read_f32(crate::platform::rel(0x807C_9A70)));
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
    // (`stfs f1,0x4A8` after the call: the result is read from f1, not r3.)
    let height = call_f32_ret_u32(
        crate::platform::rel(0x8068_C5A0),
        crate::game::layouts::DaGabonRock::at(actor as usize).unk_4a8(),
        actor as u32,
    );
    crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_4a8(height);

    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);
    if (platform::read_u32(actor + 4) >> 0x1C) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9B88)));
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

    let top = platform::read_f32(crate::platform::rel(0x807C_9B40)) + crate::game::layouts::DaGabonRock::at(actor as usize).unk_4a8();
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x100)) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x40)) as i16);

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= top {
        let drop = crate::game::layouts::DaGabonRock::at(actor as usize).unk_4a8() - platform::read_f32(crate::platform::rel(0x807C_9B80));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(top);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_9AF4)));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_9AF8)));

        // observed: the result is in f1 (`stfs f1,0x4A8`), not r3.
        let height = call_f32_ret_u32(crate::platform::rel(0x8068_C5A0), drop, actor as u32);
        crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_4a8(height);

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
    let owner = abi_call1!(0x8016_2D00, crate::game::layouts::DaGabonRock::at(actor as usize).unk_468()) as usize;
    let slot = platform::read_u8(owner + 0x348);
    let index = slot as usize * 4;

    crate::game::layouts::DActor::at(actor as usize).set_facing(slot);
    crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_484(slot as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_9B98) + index));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9B34))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_9A70)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(platform::read_f32(crate::platform::rel(0x807C_9AE0) + index));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(platform::read_f32(crate::platform::rel(0x807C_9B58)));
    crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_488(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(platform::read_f32(crate::platform::rel(0x807C_9BA0)));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(9);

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

    let step = (platform::read_f32(crate::platform::rel(0x807C_9BA8)) * crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs())
        as i32 as i16;
    if crate::game::layouts::DActor::at(actor as usize).facing() as u32 == crate::game::layouts::DaGabonRock::at(actor as usize).unk_484() {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(step as u16)) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_sub(step as u16)) as i16);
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
    platform::in_frame(crate::platform::rel(0x8068_C450u32), || fn_8068c450(actor));
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);

    // observed: 0x807C9A70 is 0.0f; a zero speed leaves the direction alone.
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x();
    if speed > 0.0 {
        crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_484(0);
    } else if speed < 0.0 {
        crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_484(1);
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
    if side as u32 == crate::game::layouts::DaGabonRock::at(actor as usize).unk_484() {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle.wrapping_add(step as u16)) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle.wrapping_sub(step as u16)) as i16);
    }

    let contact = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    let status = abi_call1!(0x8007_2BC0, actor + 0x1EC);
    if status == 0 {
        if contact != 0 {
            // A plain copy of the ground height, not a delta.
            crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_488(crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
        }
    } else {
        if contact == 0 {
            platform::in_frame(crate::platform::rel(0x8068_C720u32), || fn_8068c720(actor));
            let volume = fn_8068c400(actor);
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call5!(
                0x8019_8FC0,
                platform::read_u32(0x8042_9D60),
                0x2D8,
                sample.as_ptr() as u32,
                volume as i16,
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
                volume as i16,
                0
            );
        }

        let band = abi_call1!(0x8007_0760, actor + 0x1EC);
        crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_490(band);
        if band == 0 {
            crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_494(2);
        } else {
            // observed: `lwz r0,0x484` masked to its low byte, not the facing byte.
            let mode = abi_call2!(0x8007_0820, actor + 0x1EC, crate::game::layouts::DaGabonRock::at(actor as usize).unk_484() & 0xFF);
            crate::game::layouts::DaGabonRock::at(actor as usize).set_unk_494(mode);
        }

        if platform::in_frame(crate::platform::rel(0x8068_BB70u32), || fn_8068bb70(actor)) != 0 {
            platform::in_frame(crate::platform::rel(0x8068_BBF0u32), || fn_8068bbf0(actor));
        } else if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() != 0.0 {
            platform::in_frame(crate::platform::rel(0x8068_C6B0u32), || fn_8068c6b0(actor));
        }
    }

    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
        platform::in_frame(crate::platform::rel(0x8068_C140u32), || fn_8068c140(actor, crate::game::layouts::DaGabonRock::at(actor as usize).unk_484() ^ 1));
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

    if !(crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= raised) {
        // observed: f2 still holds `+0xB0` (y) from the compare, and 0x80075270
        // reads it.
        let hit = crate::platform::guest_fn!(0x8007_5270usize, fn(f32, f32, u32, u32) -> u32)(
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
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
    // observed: the result is in f1 (`stfs f1,0x4A8`), not r3.
    let next = call_f32_ret_u32(
        crate::platform::rel(0x8068_C5A0),
        height - platform::read_f32(crate::platform::rel(0x807C_9B80)),
        this as u32,
    );
    crate::game::layouts::DaGabonRock::at(this as usize).set_unk_4a8(next);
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
        // observed: the sign bit of `(-status | status)` is clear for `0`.
        if (status.wrapping_neg() | status) >> 0x1F == 0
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
    if !(elapsed <= platform::read_f32(crate::platform::rel(0x807C_9B20))) {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_AD70));
    } else {
        abi_call1!(0x8016_2510, this);
    }
}


/// Loads the `gabon_rock` model variant selected by the actor's low flag bit.
///
/// # Original
/// `FUN_8068B5F0`, `0x8068b5f0`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068b5f0_FUN_8068b5f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0` and the
///   variant index is `(*(actor + 4) & 1)`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects the strings from the tables at `0x807EF028`, `0x807EF058` and
/// `0x807EF070`, stores the container at `+0x3EC`, binds the model at
/// `+0x3F0`, and creates the `throw_rock` clip (table `0x807EF008`) at
/// `+0x430`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - the flag mask, all four tables and the clip call are explicit.
pub unsafe fn fn_8068b5f0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let variant = (platform::read_u32(actor + 4) & 1) as usize;
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(0x807E_F028) + variant * 4),
        platform::read_u32(crate::platform::rel(0x807E_F058) + variant * 4)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let pane = platform::read_u32(crate::platform::rel(0x807E_F070) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + 0x3F0);

    let clip_name = platform::read_u32(crate::platform::rel(0x807E_F008) + variant * 4);
    let clip = abi_call2!(0x8023_A0B0, actor + 0x3EC, clip_name);
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x430,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Allocates `0x720` bytes and constructs an unnamed actor with two
/// `0x114`-byte transform helpers.
///
/// # Original
/// `FUN_8068B3E0`, `0x8068b3e0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068b3e0_FUN_8068b3e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807EF0B8` at `+0x60`, initialises the accessor at
/// `+0x3D0`, the model holder at `+0x3F0` and the helper at `+0x430`, then
/// builds two transform blocks at `+0x4AC` and `+0x5E4` with the shared
/// vtable `0x8032989C` and calls vtable slot `+0x98` on each.
///
/// # Safety
/// The allocator, base constructor and the two helper constructors must be
/// ready. Each helper vtable must provide slot `+0x98`.
///
/// # Confidence
/// high - both helper blocks and the shared vtable are explicit; the class
/// name is `// unknown:`.
pub unsafe fn fn_8068b3e0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x720) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_F0B8));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, object + 0x3F0);
        abi_call1!(0x8016_8D10, object + 0x430);
        platform::write_u32(object + 0x430, crate::platform::rel(0x807E_3E98));
        platform::write_u32(object + 0x468, 0);
        platform::write_u32(object + 0x498, 0);
        platform::write_u32(object + 0x4A0, 0);
        platform::write_u32(object + 0x4A8, platform::read_u32(crate::platform::rel(0x807C_9A70)));
        abi_call1!(0x802D_7AA0, object + 0x4AC);
        platform::write_u32(object + 0x5C0, 0);
        platform::write_u32(object + 0x5C4, 0);
        platform::write_u8(object + 0x5C8, 0);
        platform::write_u8(object + 0x5C9, 0);
        platform::write_u32(object + 0x5CC, 0);
        platform::write_u32(object + 0x5D0, 0);
        platform::write_u32(object + 0x4AC, 0x8032_989C);
        // observed: the C calls vtable slot +0x98 on the just-built block.
        vmethod0(object + 0x4AC, 0x98);

        abi_call1!(0x802D_7AA0, object + 0x5E4);
        platform::write_u32(object + 0x6F8, 0);
        platform::write_u32(object + 0x6FC, 0);
        platform::write_u8(object + 0x700, 0);
        platform::write_u8(object + 0x701, 0);
        platform::write_u32(object + 0x704, 0);
        platform::write_u32(object + 0x708, 0);
        platform::write_u32(object + 0x5E4, 0x8032_989C);
        vmethod0(object + 0x5E4, 0x98);
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 97, cluster 3: `gabon_rock` state bodies (0x8068C030..0x8068D510)
//
// The `0x720`-byte actor built by [`fn_8068b3e0`] (vtable `0x807EF0B8`) and
// modelled by [`fn_8068b5f0`] from the `PTR_s_throw_rock` table at
// `0x807EF008`; the class string `gabon_rock` sits at `0x807EF010`. The bodies
// below are its `+0x394` interface transitions, landing/fall updates and the
// `Wm_en_iron` / landing-smoke effects.
// ---------------------------------------------------------------------------

/// Maps the current mode word to one of two state descriptors.
///
/// # Original
/// - Ghidra: `FUN_8068C030` at `0x8068c030` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c030_FUN_8068c030.c`
///
/// # Arguments
/// * `actor` - the `0x720`-byte `gabon_rock` actor; mode at `+0x48C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the interface virtual `+0x18` with `0x8082ADB0` when the mode is
/// `2` and `0x8082ADF0` when it is `3`.
///
/// # Safety
/// `actor + 0x394` must hold a valid vtable.
///
/// # Confidence
/// medium - both comparisons and both descriptors are literal; the export
/// warns that the switch jump table could not be recovered, so the remaining
/// cases are a plain return.
pub unsafe fn fn_8068c030(actor: usize) {
    match platform::read_u32(actor + 0x48C) {
        2 => {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_ADB0));
        }
        3 => {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_ADF0));
        }
        _ => {}
    }
}

/// Tests the actor against the scene's horizontal bounds.
///
/// # Original
/// - Ghidra: `FUN_8068C080` at `0x8068c080` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c080_FUN_8068c080.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; position `+0xAC..+0xB4`, flags `+0x04`.
///
/// # Returns
/// `true` when the actor is inside the scene span (or, for the non-flagged
/// variant, below the far edge).
///
/// # Side effects
/// None; only the scene object at `0x80429E00` and the actor are read.
///
/// # Safety
/// The scene object at `0x80429E00` must be live.
///
/// # Confidence
/// medium - the four scene offsets, the flag bit and all comparisons are
/// literal; the meaning of the scene fields is `// inferred:` as a rectangle
/// (`+0x38`/`+0x40` x span, `+0x3C`/`+0x44` z span) from [`fn_806513f0`].
pub unsafe fn fn_8068c080(actor: usize) -> bool {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let min_x = platform::read_f32(scene + 0x38);
    let max_x = min_x + platform::read_f32(scene + 0x40);
    let near_z = platform::read_f32(scene + 0x3C) - platform::read_f32(scene + 0x44);

    if (platform::read_u32(actor + 4) & 1) == 1 {
        let y = platform::read_f32(actor + 0xB0);
        let x = platform::read_f32(actor + 0xAC);
        return y <= platform::read_f32(scene + 0x3C)
            && near_z <= y
            && min_x <= x
            && x <= max_x;
    }

    if platform::read_f32(crate::platform::rel(0x807C_9B20)) + platform::read_f32(actor + 0xB0) < near_z {
        return true;
    }
    let x = platform::read_f32(actor + 0xAC);
    min_x <= x && x <= max_x
}

/// Enters the landing state and plays its landing sound.
///
/// # Original
/// - Ghidra: `FUN_8068C140` at `0x8068c140` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c140_FUN_8068c140.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; the landing owner is stored at `+0x484`
///   and the mode at `+0x48C`.
/// * `arg` - value stored at `+0x484` (the landing owner handle).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the interface object's virtual `+0x28` (animation view) and then its
/// virtual `+0x14` for state `0x8082ADB0`; when that state is not bound it
/// spawns sound `0x2D8` at the actor position and stores the owner/mode pair.
///
/// # Safety
/// `actor + 0x394` must be a live interface and the returned view must expose a
/// valid vtable.
///
/// # Confidence
/// medium - every call and store is literal; the C's
/// `-1 < (int)(-uVar3 | uVar3)` is written as `state == 0`, and the role of the
/// virtual `+0x14` (bound-state query) is `// inferred:` from the same pattern
/// in the `0x806F` rider bodies.
pub unsafe fn fn_8068c140(actor: usize, arg: u32) {
    let view = vmethod0(actor + 0x394, 0x28) as usize;
    // observed: `-1 < (int)(-uVar3 | uVar3)` is the compiler's zero test.
    let state = vmethod1(view, 0x14, crate::platform::rel(0x8082_ADB0));
    if state == 0 {
        let volume = fn_8068c400(actor);
        let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(
            0x8019_8FC0,
            platform::read_u32(0x8042_9D60),
            0x2D8,
            sample.as_ptr() as u32,
            volume as i16,
            0
        );
        platform::write_u32(actor + 0x484, arg);
        platform::write_u32(actor + 0x48C, 2);
    }
}

/// Converts the larger horizontal speed component into a sound volume.
///
/// # Original
/// - Ghidra: `FUN_8068C400` at `0x8068c400` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c400_FUN_8068c400.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; speeds at `+0xE8` and `+0xEC`.
///
/// # Returns
/// `(int)(10.0 * max(|+0xEC|, |+0xE8|))`, truncated toward zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the absolute values, the maximum and the truncating cast are literal.
pub unsafe fn fn_8068c400(actor: usize) -> i32 {
    let mut scale = platform::read_f32(actor + 0xEC).abs();
    let other = platform::read_f32(actor + 0xE8).abs();
    if scale <= other {
        scale = other;
    }
    (platform::read_f32(crate::platform::rel(0x807C_9B40)) * scale) as i32
}

/// Rebuilds the horizontal aim and the animation-rate field from the player.
///
/// # Original
/// - Ghidra: `FUN_8068C450` at `0x8068c450` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c450_FUN_8068c450.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; `+0x484` slot byte, `+0x490`/`+0x494`
///   aim mode, `+0xE8` speed, `+0x11C` rate, `+0xF4` horizontal speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`, `+0xF4`; may overwrite `+0x11C` again when the ground probe
/// reports type `3`, and ends with the base update `0x8006CD90`.
///
/// # Safety
/// The actor, the ground probe `0x8007_0720` and the base update must be live.
///
/// # Confidence
/// medium - the two modes, the per-player table at `0x807C9B48` and every store
/// are literal; the character table at `0x8042C1A0` and the `0x80070720`
/// ground-type code `3` are `// inferred:`.
pub unsafe fn fn_8068c450(actor: usize) {
    platform::write_f32(actor + 0x11C, platform::read_f32(crate::platform::rel(0x807C_9B58)));

    // observed: the aim table is indexed by the word at +0x490.
    let roll = platform::read_f32(
        crate::platform::rel(0x807C_9B48) + platform::read_u32(actor + 0x490) as usize * 4,
    );

    // observed: `lwz r0,0x484` then `extsb`: the word's low byte.
    let mut slot = platform::read_u32(actor + 0x484) as u8 as i8 as i32;
    let mode = platform::read_u32(actor + 0x494);
    if mode == 1 {
        slot = (platform::read_u32(actor + 0x484) ^ 1) as u8 as i8 as i32;
    } else if mode != 0
        && platform::read_f32(crate::platform::rel(0x807C_9B5C)) <= platform::read_f32(actor + 0xE8).abs()
    {
        platform::write_f32(actor + 0x11C, platform::read_f32(crate::platform::rel(0x807C_9A70)));
    }

    // observed: `(&DAT_8042c1a0)[slot]` is the per-player character byte, and
    // the C converts it with the `CONCAT44(0x43300000, x ^ 0x80000000)` idiom.
    let character =
        platform::read_u8((0x8042_C1A0u32).wrapping_add(slot as u32) as usize) as i8;
    let raw = (character as i32 as u32) ^ 0x8000_0000;
    let converted =
        f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_9B38));
    platform::write_f32(
        actor + 0xF4,
        // `fmuls f1,f1,f3` then `fmuls f0,f0,f1`: `c * (converted * roll)`.
        platform::read_f32(crate::platform::rel(0x807C_9B08)) * (converted as f32 * roll),
    );

    let ground = abi_call1!(0x8007_0720, actor + 0x1EC) as i16;
    if ground == 3 {
        let value = abi_call1!(0x800B_2EE0, 5);
        platform::write_f32(actor + 0xF4, platform::read_f32(crate::platform::rel(0x807C_9A70)));
        let converted =
            f64::from_bits(0x4330_0000_0000_0000 | value as u64) - read_f64(crate::platform::rel(0x807C_9B68));
        platform::write_f32(
            actor + 0x11C,
            platform::read_f32(crate::platform::rel(0x807C_9B60))
                + converted as f32 / platform::read_f32(crate::platform::rel(0x807C_9B64)),
        );
    }

    abi_call1!(0x8006_CD90, actor);
}

/// Emits the `Wm_en_iron` effect just below the actor.
///
/// # Original
/// - Ghidra: `FUN_8068C6B0` at `0x8068c6b0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c6b0_FUN_8068c6b0.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; the effect manager is at `+0x5E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the manager's virtual `+0xA0` with the name `Wm_en_iron` at
/// `0x807EF084` and the position `(x, y - 14.0, 5500.0)`.
///
/// # Safety
/// `actor + 0x5E4` must be a live effect manager with a valid vtable.
///
/// # Confidence
/// medium - the offset `14.0`, the name and the six-argument call shape are
/// literal; the third position component is the constant at `0x807C9B14` and
/// the six-argument prototype is `// inferred:` from
/// [`fn_80702a30`].
pub unsafe fn fn_8068c6b0(actor: usize) {
    // observed: the z component is the float constant 5500.0 at 0x807C9B14.
    let position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_9B7C)),
        platform::read_f32(crate::platform::rel(0x807C_9B14)),
    ]);
    let function = ptr_at(ptr_at(actor + 0x5E4) + 0xA0);
    abi_call6!(
        function,
        actor + 0x5E4,
        crate::platform::rel(0x807E_F084u32), // observed: the "Wm_en_iron" name string
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Chooses and spawns the landing smoke or the ground-impact smoke.
///
/// # Original
/// - Ghidra: `FUN_8068C720` at `0x8068c720` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c720_FUN_8068c720.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; position `+0xAC..+0xB4`, surface byte
///   `+0x38F`, ground probe `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BA0` and `0x80070BF0` (two ground queries), then spawns
/// `Wm_en_sndlandsmk_s` (`0x807EF090`) or `Wm_en_landsmoke_s` (`0x807EF0A4`)
/// through `0x8016C890` with a `1.5` scale vector.
///
/// # Safety
/// The actor and the ground query must be live.
///
/// # Confidence
/// medium - both queries, both name tables and the scale triple are literal;
/// the meaning of the `0x8000` / `0x10..0x18` bits is `// unknown:`.
pub unsafe fn fn_8068c720(actor: usize) {
    let x = platform::read_f32(actor + 0xAC);
    let y = platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_9B7C));
    let mut position = crate::platform::GuestLocal::new( [x, y, platform::read_f32(crate::platform::rel(0x807C_9B14))]);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
        platform::read_f32(crate::platform::rel(0x807C_9B34)),
    ]);

    let mask = platform::read_u8(actor + 0x38F) as u32;
    let probe_y = y - platform::read_f32(crate::platform::rel(0x807C_9B80));
    let under = call_f32x2_u32(0x8007_0BA0, x, probe_y, mask);
    let surface = call_f32x2_u32(0x8007_0BF0, x, probe_y, mask);

    let ground = abi_call1!(0x8007_0720, actor + 0x1EC) as i16;
    let name: u32 = if ground == 0xC
        || (under & 0x8000) != 0 && ((surface >> 0x10) & 0xFF) == 3
    {
        crate::platform::rel(0x807E_F090) // observed: "Wm_en_sndlandsmk_s"
    } else {
        crate::platform::rel(0x807E_F0A4) // observed: "Wm_en_landsmoke_s"
    };

    abi_call5!(
        0x8016_C890,
        name,
        0,
        position.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32
    );
}

/// Writes the class matrix from the target when one is attached, else from the
/// actor's own position and angles.
///
/// # Original
/// - Ghidra: `FUN_8068b860` at `0x8068B860` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b860_FUN_8068b860.c`
///
/// # Arguments
/// * `actor` - live actor; interface `+0x394`, matrix `+0x7C`, transform `+0xDC`,
///   model context `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Asks the interface's virtual `+0x28` for an object, probes its virtual
/// `+0x14` with `0x8082AC30`, and when that answers non-zero copies the twelve
/// words [`fn_8068b9f0`] produced into `+0x7C`. Otherwise it rebuilds `+0x7C`
/// from `+0xAC..+0xB4` and `+0x100..+0x104` exactly as [`fn_80688610`] does.
/// Either way the `+0x3F0` context is then bound to the matrix, `+0xDC` and a
/// zero argument, and [`fn_8068bb00`] is called last.
///
/// # Safety
/// `actor` must be live, `+0x394` and `+0x3F0` constructed.
///
/// # Confidence
/// medium - the probe, the twelve-word copy and both matrix paths are literal;
/// the identity of the object behind `+0x28` is unknown.
pub unsafe fn fn_8068b860(actor: usize) {
    let source = vmethod0(actor + 0x394, 0x28) as usize;
    let attached = vmethod1(source, 0x14, crate::platform::rel(0x8082_AC30));

    if attached != 0 {
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
        platform::in_frame(crate::platform::rel(0x8068_B9F0u32), || fn_8068b9f0(matrix.as_mut_ptr() as usize, actor));
        for (index, word) in matrix.iter().enumerate() {
            platform::write_u32(actor + 0x7C + index * 4, *word);
        }
    } else {
        let mut position = crate::platform::GuestLocal::new( [
            platform::read_f32(actor + 0xAC),
            platform::read_f32(actor + 0xB0),
            platform::read_f32(actor + 0xB4),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [
            platform::read_u16(actor + 0x100),
            platform::read_u16(actor + 0x102),
            platform::read_u16(actor + 0x104),
        ]);

        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1
        );
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            (actor + 0x7C) as u32,
        );

        let mut angle_b = crate::platform::GuestLocal::new( [angles[1]]);
        abi_call2!(0x8016_EDD0, actor + 0x7C, angle_b.as_mut_ptr() as u32);
        let mut angle_a = crate::platform::GuestLocal::new( [angles[0]]);
        abi_call2!(0x8016_ECB0, actor + 0x7C, angle_a.as_mut_ptr() as u32);
        let mut angle_c = crate::platform::GuestLocal::new( [angles[2]]);
        abi_call2!(0x8016_EEF0, actor + 0x7C, angle_c.as_mut_ptr() as u32);
    }

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
    platform::in_frame(crate::platform::rel(0x8068_BB00u32), || fn_8068bb00(actor));
}

/// Copies the attached target's twelve-word transform into an output block.
///
/// # Original
/// - Ghidra: `FUN_8068b9f0` at `0x8068B9F0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b9f0_FUN_8068b9f0.c`
///
/// # Arguments
/// * `out` - 0x30-byte matrix destination.
/// * `actor` - live actor; handle `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016F150` first (default matrix), resolves `+0x468` through
/// `0x80162D00`, and when the target is live overwrites all twelve words from
/// the target's `+0x7C..+0xA8`.
///
/// # Safety
/// `out` must be a writable 0x30-byte block, `actor` live.
///
/// # Confidence
/// medium - the twelve copied words and the resolver are literal; the export
/// prints `0x8016F150` without arguments, so `out` is the inferred `r3`.
pub unsafe fn fn_8068b9f0(out: usize, actor: usize) {
    // inferred: the default-matrix fill receives the output block in `r3`.
    abi_call1!(0x8016_F150, out);

    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x468)) as usize;
    if target != 0 {
        for index in 0..12 {
            platform::write_u32(out + index * 4, platform::read_u32(target + 0x7C + index * 4));
        }
    }
}

/// Publishes the `+0x3F0` model context into the `+0x478` attachment block.
///
/// # Original
/// - Ghidra: `FUN_8068bb00` at `0x8068BB00` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068bb00_FUN_8068bb00.c`
///
/// # Arguments
/// * `actor` - live actor; model context `+0x3F0`, attachment `+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80168400` seeds the context, `0x80168180` fills a 60-byte stack block
/// with index `0`, and `0x8016F130` copies that block into `+0x478`.
///
/// # Safety
/// `actor` must be live and `+0x3F0` initialised.
///
/// # Confidence
/// medium - the call order, the index `0` and the 60-byte block are literal; the
/// block layout itself is unknown.
pub unsafe fn fn_8068bb00(actor: usize) {
    abi_call1!(0x8016_8400, actor + 0x3F0);

    let mut block = crate::platform::GuestLocal::new( [0u8; 0x3C]);
    abi_call3!(0x8016_8180, actor + 0x3F0, 0, block.as_mut_ptr() as u32);
    abi_call2!(0x8016_F130, block.as_mut_ptr() as u32, actor + 0x478);
}

/// Tests whether the actor stands on a lift that is currently hit.
///
/// # Original
/// - Ghidra: `FUN_8068bb70` at `0x8068BB70` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068bb70_FUN_8068bb70.c`
///
/// # Arguments
/// * `actor` - live actor; surface byte `+0x38F`.
///
/// # Returns
/// `1` when the first probe has bit `0x8000` set and the second probe reports
/// kind `3` in bits `16..23`; `0` otherwise.
///
/// # Side effects
/// `0x8006CED0` writes the actor's two position components to the stack, then
/// `0x80070BA0` and `0x80070BF0` are called with those components and the
/// `+0x38F` byte.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the two probes and the bit tests are literal, but the callees are
/// unprototyped, so the bit meanings stay `// unknown:`.
pub unsafe fn fn_8068bb70(actor: usize) -> u32 {
    let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(0x8006_CED0, point.as_mut_ptr() as u32, actor);

    let surface = platform::read_u8(actor + 0x38F) as u32;
    let first = call_f32x2_u32(0x8007_0BA0, point[0], point[1], surface);
    let second = call_f32x2_u32(0x8007_0BF0, point[0], point[1], surface);

    if first & 0x8000 == 0 || (second >> 16) & 0xFF != 3 {
        0
    } else {
        1
    }
}

/// Reports the actor position to `0x800943F0` at a fixed height.
///
/// # Original
/// - Ghidra: `FUN_8068bbf0` at `0x8068BBF0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068bbf0_FUN_8068bbf0.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8006CED0` fills a two-float stack pair, which becomes the first two words
/// of a three-float point whose third word is the constant `0x807C9B10`
/// (`5628.0`); `0x800943F0` then receives the point.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the stack copy, the constant and the call are literal; the meaning
/// of the fixed height stays `// unknown:`.
pub unsafe fn fn_8068bbf0(actor: usize) {
    let mut pair = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(0x8006_CED0, pair.as_mut_ptr() as u32, actor);

    let mut point = crate::platform::GuestLocal::new( [pair[0], pair[1], platform::read_f32(crate::platform::rel(0x807C_9B10))]);
    abi_call1!(0x8009_43F0, point.as_mut_ptr() as u32);
}

/// Emits the `Wm_en_hit` effect for a contact and ends the hit state.
///
/// # Original
/// - Ghidra: `FUN_8068bc40` at `0x8068BC40` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068bc40_FUN_8068bc40.c`
///
/// # Arguments
/// * `actor` - the actor that was hit; position `+0xAC`, offset `+0xD0`, points
///   `+0x1D8`/`+0x1DC`, class vtable `+0x60`.
/// * `other` - the contacting actor; position `+0xAC`, offset `+0xD0`, class
///   vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds both `+0xD0` offsets to the two `+0xAC` components (`0x80064A30`), reads
/// the contact's `+0x6C` descriptor byte, spawns `Wm_en_hit` through
/// `0x8016C890` (string at `0x807EF078`, verified in the image), forwards the
/// `+0x3E8` virtual result to `0x80065B80`, and when the contact's slot index is
/// non-negative and the descriptor byte is below `4`, calls `0x800E20A0` with
/// the scene constants `0x8042CC88`/`0x8042CC8C`, `0x8042A050`, the actor, the
/// index and the descriptor byte. Finally virtual `+0x98` of the class vtable
/// runs.
///
/// # Safety
/// Both objects must be live; the descriptor pointer must be readable.
///
/// # Confidence
/// medium - every call, offset and argument is literal; the meaning of the
/// descriptor byte and the two scene constants is unresolved.
pub unsafe fn fn_8068bc40(actor: usize, other: usize) {
    call_f32x2(
        0x8006_4A30,
        platform::read_f32(actor + 0xAC) + platform::read_f32(actor + 0xD0),
        platform::read_f32(other + 0xAC) + platform::read_f32(other + 0xD0),
    );

    let descriptor_ptr = actor_method0(other, 0x6C) as usize;
    let descriptor = platform::read_u8(descriptor_ptr);

    let mut point = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x1D8),
        platform::read_u32(actor + 0x1DC),
        platform::read_u32(crate::platform::rel(0x807C_9B14)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_F078u32), // observed: "Wm_en_hit"
        0,
        point.as_mut_ptr() as u32,
        0,
        0
    );

    // observed: `extsb` truncates the virtual result to its low byte.
    let slot = (actor_method0(other, 0x3E8) as u8 as i8) as u32;
    abi_call3!(0x8006_5B80, other, slot, 0);

    let index = abi_call1!(0x8009_F630, other) as i32;
    if index >= 0 && descriptor < 4 {
        call_f64x2_u32x4(
            0x800E_20A0,
            // observed: `lfs f1` / `lfs f2` (two f32s 4 bytes apart).
            platform::read_f32(0x8042_CC88) as f64,
            platform::read_f32(0x8042_CC8C) as f64,
            platform::read_u32(0x8042_A050),
            actor as u32,
            index as u32,
            descriptor as u32,
        );
    }

    actor_method0(actor, 0x98);
}

/// Re-arms the `gabon_rock` throw state and picks the launch velocity.
///
/// # Original
/// - Ghidra: `FUN_8068c210` at `0x8068_C210` (492 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c210_FUN_8068c210.c`
///
/// # Arguments
/// * `actor` - the `gabon_rock` actor; interface block `+0x394`, position
///   `+0xAC`, velocities `+0xE8`/`+0xEC`/`+0xF4`, rate `+0x114`, mode `+0x48C`.
/// * `slot` - `0` or `1`, the comparison flag the caller derives from the two
///   objects' `+0xAC` (see `0x8068BD70`) and forwards to [`fn_8068c140`]; it
///   indexes the per-player character table at `0x8042C1A0`. Ghidra drops the
///   `r4` parameter even though `lbzx r0,r3,r30` at `0x8068C340`/`0x8068C39C`
///   reads through it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `0x8082ADF0` state descriptor is unbound it plays sound `0x2C8` at
/// the actor position, then writes the velocity triple from whichever of the
/// `0x8082AD70` / `0x8082ACF0` states is bound (and `+0x114` in the
/// `0x8082ACF0` case), and finally stores mode `3` at `+0x48C`.
///
/// # Safety
/// `actor + 0x394` must hold a live interface whose virtual `+0x28` returns a
/// live animation view exposing virtual `+0x14`; the sound manager at
/// `0x80429D60` must be initialised.
///
/// # Confidence
/// high - every branch, store and constant is taken from the raw words
/// `0x8068C210..0x8068C3F8`; the three state queries are the same
/// `vmethod0(+0x394, 0x28)` / `vmethod1(view, 0x14, descriptor)` pair already
/// used by [`fn_8068c140`], and the character byte is converted with the same
/// `0x4330000080000000` magic at `0x807C9B38` as [`fn_8068c450`]. The role of
/// `+0x48C` (mode word) is `// inferred:` from [`fn_8068c030`], which maps value
/// `3` to the `0x8082ADF0` descriptor tested here.
pub unsafe fn fn_8068c210(actor: usize, slot: u32) {
    // observed: `-1 < (int)(-state | state)` is the compiler's zero test.
    let view = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(view, 0x14, crate::platform::rel(0x8082_ADF0)) != 0 {
        return;
    }

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr(), actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2C8,
        sample.as_ptr(),
        0
    );

    let view = vmethod0(actor + 0x394, 0x28) as usize;
    if vmethod1(view, 0x14, crate::platform::rel(0x8082_AD70)) != 0 {
        // observed: `lfs 0x0(r31)` = 0.0 and `lfs 0xb4(r31)` = 1.8.
        platform::write_f32(actor + 0xE8, platform::read_f32(crate::platform::rel(0x807C_9A70)));
        platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_9B24)));
        platform::write_f32(actor + 0xF4, platform::read_f32(crate::platform::rel(0x807C_9A70)));
    } else {
        let view = vmethod0(actor + 0x394, 0x28) as usize;

        // observed: `lbzx` into the `0x8042C1A0` table followed by `extsb`, then
        // the signed `0x4330000080000000` (2^52 + 2^31) conversion magic.
        let character =
            platform::read_u8((0x8042_C1A0u32).wrapping_add(slot) as usize) as i8;
        let raw = (character as i32 as u32) ^ 0x8000_0000;
        let converted =
            f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_9B38));

        if vmethod1(view, 0x14, crate::platform::rel(0x8082_ACF0)) != 0 {
            // observed: 1.0 (0x807C9AFC), -0.1 (0x807C9B30), 0.85 and 0.35.
            platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_9AFC)));
            platform::write_f32(actor + 0x114, platform::read_f32(crate::platform::rel(0x807C_9B30)));
            platform::write_f32(
                actor + 0xE8,
                platform::read_f32(crate::platform::rel(0x807C_9B28)) * converted as f32,
            );
            platform::write_f32(
                actor + 0xF4,
                platform::read_f32(crate::platform::rel(0x807C_9B2C)) * converted as f32,
            );
        } else {
            // observed: 1.8 (0x807C9B24), 1.5 (0x807C9B34) and 0.35.
            platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_9B24)));
            platform::write_f32(
                actor + 0xE8,
                platform::read_f32(crate::platform::rel(0x807C_9B34)) * converted as f32,
            );
            platform::write_f32(
                actor + 0xF4,
                platform::read_f32(crate::platform::rel(0x807C_9B2C)) * converted as f32,
            );
        }
    }

    platform::write_u32(actor + 0x48C, 3);
}

/// Deleting destructor for a `0x8015F800`-based state object.
///
/// # Original
/// - Ghidra: `FUN_8068dca0` at `0x8068_DCA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068dca0_FUN_8068dca0.c`
///
/// # Arguments
/// * `state` - state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - word-for-word identical to [`fn_806876d0`] except for the two `bl`
/// displacements.
pub unsafe fn fn_8068dca0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Scans downward for the floor under the actor and returns the snapped height.
///
/// Starts at `height` and probes `0x80070BA0` every `16.0` units for 33
/// samples. Once a probe reports a hit, the first later miss returns
/// `16.0 * trunc(y * 0.0625)`; if no transition is seen the helper returns
/// `-10000000.0`.
///
/// # Original
/// - Ghidra: `FUN_8068c5a0` at `0x8068c5a0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068c5a0_FUN_8068c5a0.c`
///
/// # Arguments
/// * `height` - first probe height (arrives in `f1`).
/// * `this` - actor; horizontal position `+0xAC`, probe mask byte `+0x38F`.
///
/// # Returns
/// The snapped floor height in `f1`, or `-10000000.0`.
///
/// # Side effects
/// Up to 33 `0x80070BA0` ground queries; no stores.
///
/// # Safety
/// `this` must be live through `+0x38F` and `0x80070BA0` callable.
///
/// # Confidence
/// high - the signature `(f32, u32)` is fixed by the call sites in
/// `fn_8068ca80`/`fn_8068cd70` (`f1` = height, `r3` = actor) and by the raw
/// `fmr f30,f1`/`mr r27,r3`. The loop counter starts at `32`, the `addic.`/
/// `bc 4,0` pair loops while the counter is `>= 0` (33 probes), the hit mask is
/// `0x88001`, `0x807C9B70` = 0.0625, `0x807C9B74` = 16.0 and `0x807C9B78` =
/// -10000000.0. The `fctiwz` truncation is reproduced with `as i32`.
pub unsafe fn fn_8068c5a0(height: f32, this: usize) -> f32 {
    let mut probe = height;
    let mut found = false;
    let mut remaining = 0x20i32;
    loop {
        let hit = (call_f32x2_u32(
            0x8007_0BA0,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            probe,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
        ) & 0x0008_8001)
            == 0;

        if found {
            if !hit {
                return platform::read_f32(crate::platform::rel(0x807C_9B74))
                    * ((probe * platform::read_f32(crate::platform::rel(0x807C_9B70))) as i32 as f32);
            }
        } else if hit {
            found = true;
        }

        probe -= platform::read_f32(crate::platform::rel(0x807C_9B74));
        remaining -= 1;
        if remaining < 0 {
            return platform::read_f32(crate::platform::rel(0x807C_9B78));
        }
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8068ddc0` at `0x8068DDC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ddc0_FUN_8068ddc0.c`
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
/// - Ghidra: `FUN_8068ddc0` at `0x8068DDC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ddc0_FUN_8068ddc0.c`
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
pub unsafe fn fn_8068ddc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8068ddf0` at `0x8068DDF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ddf0_FUN_8068ddf0.c`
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
/// - Ghidra: `FUN_8068ddf0` at `0x8068DDF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ddf0_FUN_8068ddf0.c`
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
pub unsafe fn fn_8068ddf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
