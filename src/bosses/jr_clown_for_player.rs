//! `daJrClownForPlayer_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises a `0xFD0`-byte object in place and installs `0x807F2868`.
///
/// # Original
/// `FUN_806A2E00`, `0x806a2e00`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a2e00_FUN_806a2e00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`fn_806a2290`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the actor base constructor `0x800A2D20`; writes the vtable
/// `0x807F2868` at `+0x60`; initialises `0x8007F7A0` at `+0xD78` and
/// `0x802D7AA0` at `+0xEAC`; then writes the interface vtable `0x807F2C20`
/// at `+0xFC0` and the self-pointer at `+0xFC4`.
///
/// # Safety
/// `actor` must point to a whole writable object and the helper
/// constructors must be initialised.
///
/// # Confidence
/// high - every store and both helper calls are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806a2e00(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800A2D20.
    abi_call1!(0x800A_2D20, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_2868));
    abi_call1!(0x8007_F7A0, actor + 0xD78);
    abi_call1!(0x802D_7AA0, actor + 0xEAC);
    platform::write_u32(actor + 0xEAC, crate::platform::rel(0x807E_2740));
    platform::write_u32(actor + 0xFC0, crate::platform::rel(0x807F_2C20));
    platform::write_u32(actor + 0xFC4, actor as u32);
    actor
}

/// Destroys the rider actor and optionally releases its storage.
///
/// # Original
/// - Ghidra: `FUN_806a2ec0` at `0x806A2EC0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2ec0_FUN_806a2ec0.c`
///
/// # Arguments
/// * `this` - object to tear down, or zero.
/// * `free` - positive when the caller owns the storage and expects
///   `0x80162920` to release it.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Releases the `0x802D7AA0` block at `+0xEAC`, the `0x8007F7A0` timer at
/// `+0xD78`, and the actor base through `0x800A2F40`.
///
/// # Safety
/// `this` must be zero or a live object of the class built by
/// [`fn_806a2e00`].
///
/// # Confidence
/// high - the three releases, the free guard and the return are explicit.
pub unsafe fn fn_806a2ec0(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0xEAC != 0 {
            abi_call2!(0x802D_7B20, this + 0xEAC, 0);
        }
        abi_call2!(0x8007_F810, this + 0xD78, 0xFFFF_FFFF);
        abi_call2!(0x800A_2F40, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Starts the rider actor: seeds the saved position, motion record, timer
/// callback and mode flags.
///
/// # Original
/// - Ghidra: `FUN_806a3100` at `0x806A3100` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3100_FUN_806a3100.c`
///
/// # Arguments
/// * `this` - live `0xFD0`-byte rider actor.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Copies the position to `+0x750`, sets the three facing words to `1.0`,
/// publishes the radius through the `+0x314` virtual into `0x807F2764` and
/// `0x807F2768`, rebuilds the animation state at `+0x148`, registers
/// [`fn_806a2ca0`] as the `0x8007FB80` frame callback over `+0xD78`, fills the
/// fixed-point motion record `+0xD54..+0xD74` (with `0x8006D090`), clears the
/// `+0xE8C..+0xEA8` flags, dispatches the `+0x330` virtual and points `+0x200`
/// at the actor's own position.
///
/// # Safety
/// `this` must be live and its `+0x60` vtable must provide `+0x314` and
/// `+0x330`; the sound/animation and collision helpers must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; `0x800A3430` is printed with no
/// arguments, so whether it receives `this` is `// unknown:`.
pub unsafe fn fn_806a3100(this: usize) -> u32 {
    // unknown: 0x800A3430 takes no visible arguments in the export; it is a
    // base-class start-up hook and may read `this` from r3.
    platform::call1(0x800A_3430, this as u32);

    platform::write_u32(this + 0x750, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    platform::write_u32(this + 0x754, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    platform::write_u32(this + 0x758, crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());

    let unit = platform::read_u32(crate::platform::rel(0x807C_A2E4)); // 1.0f
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(unit));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(unit));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(unit));

    let radius = actor_method0_f32(this, 0x314);
    platform::write_u32(crate::platform::rel(0x807F_2764), radius.to_bits());
    let radius_again = actor_method0_f32(this, 0x314);
    platform::write_u32(crate::platform::rel(0x807F_2768), radius_again.to_bits());

    abi_call3!(0x8008_C3E0, this + 0x148, this, crate::platform::rel(0x807F_275Cu32));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9e(1);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_a0(crate::game::layouts::DActor::at(this as usize).layer());
    abi_call1!(0x8008_C330, this + 0x148);

    let rate = actor_method0_f32(this, 0x314);
    call_f32x3_u32x7(
        0x8007_FB80,
        0.0,
        0.0,
        rate * platform::read_f32(crate::platform::rel(0x807C_A370)),
        (this + 0xD78) as u32,
        this as u32,
        crate::platform::rel(0x806A_2CA0),
        0,
        0,
        1,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
    abi_call1!(0x8007_F900, this + 0xD78);

    platform::write_u32(this + 0xD54, 0);
    platform::write_u32(this + 0xD58, 0xFFFF_FFF0);

    let first = actor_method0_f32(this, 0x314);
    platform::write_u32(this + 0xD60, 0);
    platform::write_u32(this + 0xD64, 0);
    platform::write_u32(this + 0xD5C, (first as i32).wrapping_shl(12) as u32);

    let third = actor_method0_f32(this, 0x314);
    platform::write_u32(this + 0xD6C, 0);
    let offset = platform::read_f32(crate::platform::rel(0x807C_A37C)) + third; // 2.0f + radius
    platform::write_u32(
        this + 0xD68,
        (offset as i32)
            .wrapping_mul(-0x1000)
            .wrapping_add(0x1000) as u32,
    );

    let last = actor_method0_f32(this, 0x314);
    platform::write_u32(this + 0xD74, 0);
    platform::write_u32(this + 0xD70, (last as i32).wrapping_shl(12) as u32);

    abi_call5!(
        0x8006_D090,
        this + 0x1EC,
        this,
        this + 0xD60,
        this + 0xD54,
        this + 0xD6C
    );

    platform::write_u8(this + 0xD49, 1);
    platform::write_u16(this + 0xD4A, 0);
    platform::write_u16(this + 0xD4C, 0);
    platform::write_u8(this + 0xE94, 1);
    platform::write_u8(this + 0xE8C, 0);
    platform::write_u8(this + 0xE95, 0);
    platform::write_u32(this + 0xE98, 0);
    platform::write_u8(this + 0xE9C, 0);
    platform::write_u32(this + 0xEA0, 0);
    platform::write_u32(this + 0xEA4, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    platform::write_u8(this + 0xEA8, 1);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    actor_method0(this, 0x330);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_14((this + 0xAC) as u32);
    1
}

/// Plays the rider's hit reaction when an attacking player touches it.
///
/// # Original
/// - Ghidra: `FUN_806a33e0` at `0x806A33E0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a33e0_FUN_806a33e0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted actor `+0x738`.
/// * `mode` - event kind; only `2` is handled specially.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For mode `2`: when the interface tag `0x8082BA88` matches and the mounted
/// actor does not already contain `this`, plays sound `0x2A7` with the mounted
/// actor's character byte and switches `this` to state `0x8082BA08`.
/// Always forwards the event to `0x80095480`.
///
/// # Safety
/// `this` must be live, `+0x394` a valid interface object and `+0x738` zero or
/// a live mounted actor.
///
/// # Confidence
/// medium - the guards, calls and string constants are literal; the roles of
/// `0x80056CF0`-family queries and `0x8082BA88`/`0x8082BA08` are `// inferred:`
/// state descriptors.
pub unsafe fn fn_806a33e0(this: usize, mode: u32) {
    if mode == 2 {
        let interface = vmethod0(this + 0x394, 0x28) as usize;
        if vmethod1(interface, 0x18, crate::platform::rel(0x8082_BA88)) != 0 {
            let rider = platform::read_u32(this + 0x738) as usize;
            if rider != 0 {
                let contains = ptr_at(ptr_at(rider + 0x60) + 0x3B4);
                if abi_call2!(contains, rider, this) == 0 {
                    // observed: the character byte is read from the mounted
                    // actor's own name/type virtual.
                    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
                    let voice = abi_call1!(0x8006_9530, code as u32);
                    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
                    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
                    abi_call4!(
                        0x8019_8C30,
                        platform::read_u32(0x8042_9D60),
                        0x2A7,
                        sample.as_mut_ptr() as u32,
                        voice
                    );
                    let switch = ptr_at(ptr_at(this + 0x60) + 0xD4);
                    abi_call2!(switch, this, crate::platform::rel(0x8082_BA08u32));
                }
            }
        }
    }
    abi_call2!(0x8009_5480, this, mode);
}

/// Copies the per-character radius and heading of a rider slot.
///
/// # Original
/// - Ghidra: `FUN_806a3570` at `0x806A3570` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3570_FUN_806a3570.c`
///
/// # Arguments
/// * `this` - live rider actor.
/// * `slot` - character index into the main.dol table at `0x8042C1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Switches to state `0x80357E9C`, writes `character * 0x2000` to `+0xD4C` and
/// `character * 2.0` to `+0xE8`.
///
/// # Safety
/// `slot` must index the character table; `this` must be live.
///
/// # Confidence
/// high - the table read, both stores and the state descriptor are literal.
pub unsafe fn fn_806a3570(this: usize, slot: u32) {
    let switch = ptr_at(ptr_at(this + 0x60) + 0xD4);
    abi_call2!(switch, this, 0x8035_7E9C);

    // observed: the table entry is a signed byte, scaled through the 2^52
    // conversion constant before the float store.
    let character = platform::read_u8(0x8042_C1A0 + slot as usize) as i8;
    platform::write_u16(
        this + 0xD4C,
        (character as i32).wrapping_shl(13) as u16,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(character as f32 * platform::read_f32(crate::platform::rel(0x807C_A2FC))); // 2.0f
}

/// Mounts an actor on the rider's back and plays the `getin` sequence.
///
/// # Original
/// - Ghidra: `FUN_806a3700` at `0x806A3700` (608 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3700_FUN_806a3700.c`
///
/// # Arguments
/// * `this` - live rider actor; the mount flag is `+0xE94` and the mounted
///   pointer is `+0x738`.
/// * `other` - the actor to mount; its variant word `+0x14D4` selects one of
///   four `Wm_jr_*stepon` effects.
///
/// # Returns
/// `1` when the mount ran, `0` when `this` was already mounted (`+0xE94`
/// clear).
///
/// # Side effects
/// Binds the `getin` animation at `+0x584` to the model `+0x544`, plays effect
/// `0x8016C890` with position `(+0xAC, +0xB0, 5500.0)`, queues sounds `0x59F`,
/// `0x2A6` and `0x5B4` (the first two with the mounted actor's character
/// byte), starts animation `2` on the mounted actor, clears the
/// `+0xE95..+0xEA0` counters and calls `0x800D8BB0`.
///
/// # Safety
/// Both actors must be live; `+0x14D4` must index the four-entry name table.
///
/// # Confidence
/// medium - the export begins with the `0x802DCD74` save thunk, which hides
/// both arguments; `this`/`other` are restored from the field roles
/// (`+0x738` receives the second pointer), and every remaining call and store
/// is literal.
pub unsafe fn fn_806a3700(this: usize, other: usize) -> u32 {
    // observed: 0x802DCD74 is the register-save thunk; it returns the two
    // caller-saved pointers in r3 (this) and r4 (other).
    if platform::read_u8(this + 0xE94) == 0 {
        return 0;
    }

    platform::write_u32(this + 0x738, other as u32);
    let attach = ptr_at(ptr_at(other + 0x60) + 0x3B0);
    abi_call2!(attach, other, this);
    let rider = platform::read_u32(this + 0x738) as usize;
    platform::write_u16(this + 0xD4A, platform::read_u16(rider + 0x102));

    let switch = ptr_at(ptr_at(this + 0x60) + 0xD4);
    abi_call2!(switch, this, 0x8035_7E5C);

    let variant = ptr_at(ptr_at(this + 0x60) + 0x3B4);
    abi_call2!(
        variant,
        this,
        platform::read_u32(other + 0x14D4)
    );
    platform::write_u8(this + 0xE94, 0);

    let mut animation = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + 0x540, crate::platform::rel(0x807F_27E8u32))]);
    abi_call4!(
        0x8016_51F0,
        this + 0x584,
        this + 0x544,
        animation.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + 0x584) as u32);
    call_f32_u32(0x8016_80E0, 1.0, (this + 0x584) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_A3D8)), // 5500.0f
    ]);
    // observed: four string pointers at 0x807CA3C8..0x807CA3D4, selected by
    // the mounted actor's variant word.
    let effect = platform::read_u32(crate::platform::rel(0x807C_A3C8) + platform::read_u32(other + 0x14D4) as usize * 4);
    abi_call5!(
        0x8016_C890,
        effect,
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x59F,
        sample.as_mut_ptr() as u32,
        0
    );

    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    let voice = abi_call1!(0x8006_9530, code as u32);
    let mut sample2 = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample2.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A6,
        sample2.as_mut_ptr() as u32,
        voice
    );

    let mut sample3 = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample3.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x5B4,
        sample3.as_mut_ptr() as u32,
        0
    );

    platform::write_u8(this + 0xE95, 0);
    platform::write_u32(this + 0xE98, 0);
    platform::write_u8(this + 0xE9C, 0);
    platform::write_u32(this + 0xEA0, 0);

    let start = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call2!(0x800B_3600, start as u32, 2);
    let effect_code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call5!(
        0x800D_8BB0,
        platform::read_u32(0x8042_A008),
        effect_code as u32,
        7,
        0,
        0
    );
    1
}

/// Dismounts the mounted actor after switching `this` to state `0x80357E9C`.
///
/// # Original
/// - Ghidra: `FUN_806a3960` at `0x806A3960` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3960_FUN_806a3960.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
/// * `other` - forwarded to [`fn_806a3700`] after the detach.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the two speed words `+0x114`/`+0x11C`, stops animation `2` on the
/// mounted actor (`0x800B3750`, `0x3C` ticks), queues sound `0x2A7`, clears
/// `+0x738`, sets the mount flag `+0xE94`, and re-runs [`fn_806a3700`].
///
/// # Safety
/// `this` must be live and `+0x738` must hold a live mounted actor.
///
/// # Confidence
/// high - every store, sound id and call is literal; only the animation role
/// of `0x800B3750` is `// inferred:`.
pub unsafe fn fn_806a3960(this: usize, other: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));

    let rider = platform::read_u32(this + 0x738) as usize;
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);

    let voice = abi_call1!(0x8006_9530, code as u32);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A7,
        sample.as_mut_ptr() as u32,
        voice
    );

    platform::write_u32(this + 0x738, 0);
    platform::write_u8(this + 0xE94, 1);
    fn_806a3700(this, other);
}

/// Rebuilds the mounted actor's orientation matrix from the rider's facing.
///
/// # Original
/// - Ghidra: `FUN_806a3a50` at `0x806A3A50` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3a50_FUN_806a3a50.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, matrix `+0xE5C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the runtime basis block `0x80424594..0x804245B4`, asks `0x800A42B0`
/// for a 4x4 matrix, normalises the fourth column with `0x80170980`, offsets it
/// by half of the `0x80424594` vector, normalises again, writes nine words at
/// `+0xE5C..+0xE84` and hands the block to the mounted actor's `+0x3B8`
/// virtual.
///
/// # Safety
/// `this` must be live with a mounted actor; `0x800A42B0` must fill the whole
/// 16-word buffer.
///
/// # Confidence
/// medium - every load, product and store is literal; the `0x80424594` block
/// is main.dol BSS, so its values are runtime-set and only the offset/basis
/// split is `// inferred:`.
pub unsafe fn fn_806a3a50(this: usize) {
    let basis = [
        platform::read_f32(0x8042_45AC),
        platform::read_f32(0x8042_45B0),
        platform::read_f32(0x8042_45B4),
    ];

    // 64-byte matrix (`auStack_40`); the three used lanes sit at word 7, 11
    // and 15 of the buffer.
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 16]);
    abi_call2!(0x800A_42B0, matrix.as_mut_ptr() as u32, this);
    let mut axis = crate::platform::GuestLocal::new( [
        f32::from_bits(matrix[7]),
        f32::from_bits(matrix[11]),
        f32::from_bits(matrix[15]),
    ]);

    // unknown: 0x80170980 normalises a three-float vector in place.
    abi_call1!(0x8017_0980, axis.as_mut_ptr() as u32);
    let half = platform::read_f32(crate::platform::rel(0x807C_A3DC)); // 0.5f
    axis[0] += platform::read_f32(0x8042_4594) * half;
    axis[1] += platform::read_f32(0x8042_4598) * half;
    axis[2] += platform::read_f32(0x8042_459C) * half;
    abi_call1!(0x8017_0980, axis.as_mut_ptr() as u32);

    platform::write_f32(this + 0xE7C, axis[0] * basis[1] - axis[1] * basis[0]);
    platform::write_f32(this + 0xE5C, axis[1] * basis[2] - axis[2] * basis[1]);
    platform::write_f32(this + 0xE6C, axis[2] * basis[0] - axis[0] * basis[2]);
    platform::write_f32(this + 0xE60, axis[0]);
    platform::write_f32(this + 0xE70, axis[1]);
    platform::write_f32(this + 0xE80, axis[2]);
    platform::write_f32(this + 0xE64, basis[0]);
    platform::write_f32(this + 0xE74, basis[1]);
    platform::write_f32(this + 0xE84, basis[2]);

    let rider = platform::read_u32(this + 0x738) as usize;
    let accept = ptr_at(ptr_at(rider + 0x60) + 0x3B8);
    abi_call2!(accept, rider, this + 0xE5C);
}

/// Keeps the rider within 224 units of its saved start position.
///
/// # Original
/// - Ghidra: `FUN_806a3be0` at `0x806A3BE0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3be0_FUN_806a3be0.c`
///
/// # Arguments
/// * `this` - live rider actor; saved start `+0x750`, current x `+0xAC`, speed
///   `+0xE8`, radius from the `+0x314` virtual.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the position leaves the `+/-224` band, clamps `+0xAC` back to the near
/// edge and sets the speed `+0xE8` to `-0.5`.
///
/// # Safety
/// `this` must be live and its vtable must provide `+0x314`.
///
/// # Confidence
/// high - the two-sided test, the `224.0` band, the `-0.5` speed and all three
/// virtual calls are literal.
pub unsafe fn fn_806a3be0(this: usize) {
    let radius = platform::read_f32(crate::platform::rel(0x807C_A3E0)); // 224.0f
    let high = platform::read_f32(this + 0x750) + radius;
    let low = platform::read_f32(this + 0x750) - radius;
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();

    let first = actor_method0_f32(this, 0x314);
    if low + first <= x {
        let second = actor_method0_f32(this, 0x314);
        if high - second < x {
            let third = actor_method0_f32(this, 0x314);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A3E4)))); // -0.5f
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(high - third);
        }
    } else {
        let fourth = actor_method0_f32(this, 0x314);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A3E4))));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(low + fourth);
    }
}

/// Stops the mounted actor's animation and pushes it downwards.
///
/// # Original
/// - Ghidra: `FUN_806a3cd0` at `0x806A3CD0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3cd0_FUN_806a3cd0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When mounted: calls the mounted actor's `+0x3FC` virtual with
/// `(6.0, 0.0, actor, 0, 2, 0)` and stops its animation `2` for `0x3C` ticks.
///
/// # Safety
/// `this` must be live and `+0x738` zero or a live mounted actor.
///
/// # Confidence
/// high - the null guard, the mixed float/int argument list and the animation
/// call are literal.
pub unsafe fn fn_806a3cd0(this: usize) {
    let rider = platform::read_u32(this + 0x738) as usize;
    if rider == 0 {
        return;
    }
    let push = ptr_at(ptr_at(rider + 0x60) + 0x3FC);
    call_f32x2_u32x4(push, 6.0, 0.0, rider as u32, 0, 2, 0);
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);
}

/// Reports whether the rider may be knocked off: it is mounted, not already
/// jumping, has been ridden and has waited at least `0x5B` ticks.
///
/// # Original
/// - Ghidra: `FUN_806a3d60` at `0x806A3D60` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3d60_FUN_806a3d60.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, flags
///   `+0xE95`/`+0xE98`.
///
/// # Returns
/// `1` when all four conditions hold, else `0`.
///
/// # Safety
/// `this` must be live and its vtable must provide `+0x2D4`.
///
/// # Confidence
/// high - the four guard terms and the `0x5B` threshold are literal.
pub unsafe fn fn_806a3d60(this: usize) -> u32 {
    if platform::read_u32(this + 0x738) == 0
        || actor_method0(this, 0x2D4) != 0
        || platform::read_u8(this + 0xE95) == 0
        || (platform::read_u32(this + 0xE98) as i32) < 0x5B
    {
        0
    } else {
        1
    }
}

/// Reports whether the rider has been mounted for more than one counter tick.
///
/// # Original
/// - Ghidra: `FUN_806a3dd0` at `0x806A3DD0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3dd0_FUN_806a3dd0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, counter `+0xEA0`.
///
/// # Returns
/// `1` when mounted and the counter is greater than one, else `0`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both loads and the comparison are literal.
pub unsafe fn fn_806a3dd0(this: usize) -> u32 {
    if platform::read_u32(this + 0x738) != 0 && (platform::read_u32(this + 0xEA0) as i32) > 1 {
        1
    } else {
        0
    }
}

/// Rebuilds the `ply_change` animation with a caller-chosen playback rate.
///
/// # Original
/// - Ghidra: `FUN_806a4030` at `0x806A4030` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4030_FUN_806a4030.c`
///
/// # Arguments
/// * `this` - live rider actor; model `+0x540`, transform `+0x544`.
/// * `mode` - rate selector: `0` -> `1.0`, `1` -> `2.0`, `2` -> `4.0`,
///   `3` -> `3.0`, anything else -> `0.0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the `ply_change` pane, binds it at `+0x5E8`/`+0x5EC`, sets the
/// playback rate and clears the start frame.
///
/// # Safety
/// `this` must be live and the layout at `+0x540` must be loaded.
///
/// # Confidence
/// high - the four rate constants and both animation writes are literal.
pub unsafe fn fn_806a4030(this: usize, mode: i32) {
    let mut animation = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, this + 0x540, crate::platform::rel(0x807F_27F0u32))]);
    platform::write_u32(this + 0x5E8, animation[0]);
    abi_call5!(
        0x8016_6BD0,
        this + 0x5EC,
        this + 0x544,
        animation.as_mut_ptr() as u32,
        0,
        1
    );

    let rate = match mode {
        0 => 1.0,
        1 => 2.0,
        2 => 4.0,
        3 => 3.0,
        _ => 0.0,
    };
    call_f32_u32x2(0x8016_6EF0, rate, (this + 0x5EC) as u32, 0);
    call_f32_u32x2(0x8016_6F10, 0.0, (this + 0x5EC) as u32, 0);
}

/// Scans the profile-`299`, `0x129` and `0xD` actor lists for anything the
/// rider overlaps.
///
/// # Original
/// - Ghidra: `FUN_806a4110` at `0x806A4110` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4110_FUN_806a4110.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, facing `+0xE8`.
///
/// # Returns
/// `1` as soon as any candidate overlaps the rider box, else `0`.
///
/// # Side effects
/// Walks three `0x80162D50` actor chains. The first two compare each actor's
/// position raised by its own `+0x314` radius; the third (`0xD`) compares raw
/// positions and skips the mounted actor.
///
/// # Safety
/// The actor lists must be initialised; each candidate must be live.
///
/// # Confidence
/// medium - the three list ids, the radius adjustment and the box call are
/// literal; the profile ids are `// inferred:` to be the player/actor classes.
pub unsafe fn fn_806a4110(this: usize) -> u32 {
    let mut actor = abi_call2!(0x8016_2D50, 299, 0) as usize;
    while actor != 0 {
        if actor != this {
            let radius = actor_method0_f32(actor, 0x314);
            let point = crate::platform::GuestLocal::new( [
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - radius,
                platform::read_f32(actor + 0xB4),
            ]);
            if fn_806a42c0(this, point.as_ptr() as usize, actor + 0xE8) != 0 {
                return 1;
            }
        }
        actor = abi_call2!(0x8016_2D50, 299, actor) as usize;
    }

    let special = abi_call2!(0x8016_2D50, 0x129, 0) as usize;
    if special != 0 {
        let radius = actor_method0_f32(special, 0x314);
        let point = crate::platform::GuestLocal::new( [
            platform::read_f32(special + 0xAC),
            platform::read_f32(special + 0xB0) - radius,
            platform::read_f32(special + 0xB4),
        ]);
        if fn_806a42c0(this, point.as_ptr() as usize, special + 0xE8) != 0 {
            return 1;
        }
    }

    let mut other = abi_call2!(0x8016_2D50, 0xD, 0) as usize;
    loop {
        if other == 0 {
            return 0;
        }
        if other != platform::read_u32(this + 0x738) as usize {
            let point = crate::platform::GuestLocal::new( [
                platform::read_f32(other + 0xAC),
                platform::read_f32(other + 0xB0),
                platform::read_f32(other + 0xB4),
            ]);
            if fn_806a42c0(this, point.as_ptr() as usize, other + 0xE8) != 0 {
                return 1;
            }
        }
        other = abi_call2!(0x8016_2D50, 0xD, other) as usize;
    }
}

/// Tests a world point against the rider's overlap box.
///
/// # Original
/// - Ghidra: `FUN_806a42c0` at `0x806A42C0` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a42c0_FUN_806a42c0.c`
///
/// # Arguments
/// * `this` - live rider actor; centre `+0xAC`/`+0xB0`, facing `+0xE8`/`+0xEC`.
/// * `point` - three `f32` at `x`, `y`, `z`; only `x`/`y` are tested.
/// * `angles` - two `f32` at `x`, `y`; the facing vector of the candidate.
///
/// # Returns
/// `1` when the point falls inside the box, else `0`.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// `point` and `angles` must be readable for 12 and 8 bytes.
///
/// # Confidence
/// high - the four half-extent tests, the `20.0` slope scale, the `36.0`
/// height and the `24.0` width are literal.
pub unsafe fn fn_806a42c0(this: usize, point: usize, angles: usize) -> u32 {
    let scale = platform::read_f32(crate::platform::rel(0x807C_A348)); // 20.0f
    let dy = crate::game::layouts::DBaseActor::at(this as usize).speed().y() - platform::read_f32(angles + 4);
    let dx = crate::game::layouts::DBaseActor::at(this as usize).speed().x() - platform::read_f32(angles);

    // observed: each term is the signed part of the slope offset, clamped to
    // zero on the other side so it only grows the box.
    let low_y = (dy * scale).min(0.0);
    let high_y = (dy * scale).max(0.0);
    let low_x = (dx * scale).min(0.0);
    let high_x = (dx * scale).max(0.0);

    let y = platform::read_f32(point + 4);
    let x = platform::read_f32(point);
    let base_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let base_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let edge = platform::read_f32(crate::platform::rel(0x807C_A344)) * platform::read_f32(crate::platform::rel(0x807C_A3DC)); // 24.0 * 0.5

    if y <= base_y + platform::read_f32(crate::platform::rel(0x807C_A340)) + low_y
        || base_y + platform::read_f32(crate::platform::rel(0x807C_A33C)) + high_y <= y
        || x <= (base_x - edge) + low_x
        || base_x + edge + high_x <= x
    {
        0
    } else {
        1
    }
}

/// Advances the mounted actor's state when the rider is standing on it.
///
/// # Original
/// - Ghidra: `FUN_806a4410` at `0x806A4410` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4410_FUN_806a4410.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`; the mounted object
///   holds its state holder at `+0xDE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the holder `+0xDE8`, selects the sub-object at `+4`, and maps its
/// state word `+0x154` from `0x9F` to `0x15`, or from `0x15` to `0x14` when
/// `0x80169020(holder + 0x28)` reports completion.
///
/// # Safety
/// The mounted actor and its holder chain must be live.
///
/// # Confidence
/// medium - the chain, the three state ids and both virtual calls are literal;
/// the meaning of state `0x15`/`0x14`/`0x9F` is `// inferred:`.
pub unsafe fn fn_806a4410(this: usize) {
    let rider = platform::read_u32(this + 0x738) as usize;
    let holder = platform::read_u32(rider + 0xDE8) as usize;
    let target = platform::read_u32(holder + 4) as usize;
    let state = platform::read_u32(target + 0x154) as i32;

    if state == 0x9F {
        let set_state = ptr_at(ptr_at(rider + 0x60) + 0x3BC);
        abi_call2!(set_state, rider, 0x15);
    } else if state == 0x15 && abi_call1!(0x8016_9020, target + 0x28) != 0 {
        let set_state = ptr_at(ptr_at(rider + 0x60) + 0x3BC);
        abi_call2!(set_state, rider, 0x14);
    }
}

/// Releases the mounted actor's grip after the stand state completes.
///
/// # Original
/// - Ghidra: `FUN_806a44a0` at `0x806A44A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a44a0_FUN_806a44a0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`; the mounted object
///   holds its state holder at `+0xDE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// From state `0x14` it moves the mounted actor to `0x15`, subtracts `1.0`
/// from the sub-object's `+0x50` through virtual `+0x84`, and sets virtual
/// `+0x8C` to `-1.0`; from completed state `0x15` it moves back to `0x9F`.
///
/// # Safety
/// The mounted actor and its holder chain must be live and the sub-object must
/// expose the `+0x84`/`+0x8C` methods.
///
/// # Confidence
/// medium - both state transitions and the two float writes are literal; the
/// dropped `this` register of the two virtuals is restored from the call site.
pub unsafe fn fn_806a44a0(this: usize) {
    let rider = platform::read_u32(this + 0x738) as usize;
    let holder = platform::read_u32(rider + 0xDE8) as usize;
    let target = platform::read_u32(holder + 4) as usize;
    let state = platform::read_u32(target + 0x154) as i32;

    if state == 0x14 {
        let set_state = ptr_at(ptr_at(rider + 0x60) + 0x3BC);
        abi_call2!(set_state, rider, 0x15);

        let sub = platform::read_u32(holder + 4) as usize;
        // observed: Ghidra prints these two calls without `this`; the
        // instruction stream passes the sub-object in r3.
        let raise = ptr_at(ptr_at(sub) + 0x84);
        call_f32_u32(raise, platform::read_f32(sub + 0x50) - 1.0, sub as u32);
        let sway = ptr_at(ptr_at(sub) + 0x8C);
        call_f32_u32(sway, -1.0, sub as u32);
    } else if state == 0x15
        && abi_call1!(0x8016_9020, platform::read_u32(holder + 4) as usize + 0x28) != 0
    {
        let set_state = ptr_at(ptr_at(rider + 0x60) + 0x3BC);
        abi_call2!(set_state, rider, 0x9F);
    }
}

/// Drops the mounted actor without the sound/effect sequence.
///
/// # Original
/// - Ghidra: `FUN_806a4c20` at `0x806A4C20` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4c20_FUN_806a4c20.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the two speed words `+0x114`/`+0x11C`, stops the mounted actor's
/// animation `2` for `0x3C` ticks, clears `+0x738` and sets the mount flag
/// `+0xE94`.
///
/// # Safety
/// `this` must be live and `+0x738` a live mounted actor.
///
/// # Confidence
/// high - the two clears, the animation stop and both flag writes are literal.
pub unsafe fn fn_806a4c20(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));

    let rider = platform::read_u32(this + 0x738) as usize;
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);

    platform::write_u32(this + 0x738, 0);
    platform::write_u8(this + 0xE94, 1);
}

/// Resets the rider into its starting "off" state.
///
/// # Original
/// - Ghidra: `FUN_806a5340` at `0x806A5340` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5340_FUN_806a5340.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, timer `+0xD78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x11C` to `0.0` and `+0x114` to `-0.4`, raises the `+0xE8C` flag,
/// stops the `+0xD78` timer, clears `+0xE94`/`+0xEA8`, sets the state word
/// `+0x360` to `1`, sends tag `0x94` to the mounted actor through
/// `0x80056CB0` and writes `0x78` to `+0x500`.
///
/// # Safety
/// `this` must be live; a mounted actor is optional.
///
/// # Confidence
/// medium - every store is literal; the roles of the `0x94` message and the
/// `+0x500` counter are `// inferred:`.
pub unsafe fn fn_806a5340(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A3F8)))); // -0.4f
    platform::write_u8(this + 0xE8C, 1);
    abi_call1!(0x8007_F950, this + 0xD78);
    platform::write_u8(this + 0xE94, 0);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    let rider = platform::read_u32(this + 0x738) as usize;
    if rider != 0 {
        abi_call2!(0x8005_6CB0, rider, 0x94);
    }
    platform::write_u8(this + 0xEA8, 0);
    crate::game::layouts::DEn::at(this as usize).set_timer_0(0x78);
}

/// Advances the two-state carried-object update.
///
/// # Original
/// - Ghidra: `FUN_806a53e0` at `0x806A53E0` (964 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a53e0_FUN_806a53e0.c`
///
/// # Arguments
/// * `this` - carried actor: carried body `+0x738`, state word `+0x360`,
///   vertical speed `+0xEC`, scale trio `+0xE8..+0xF0`, pose inputs
///   `+0xD4A`/`+0x500`, twelve-float copy `+0xE5C..+0xE88`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the matrix, clamps `+0xEC` to `[0, 3]`, copies two per-view angle
/// pairs through `0x8015F470`, and runs the `state == 1` / `state == 2` arms,
/// which post `0x8082B984` through virtual `+0xD4` and step `+0x360`.
///
/// # Safety
/// `this` must be a live carried actor; `+0x544`, `+0x60` and the optional
/// carried body at `+0x738` must hold valid vtables.
///
/// # Confidence
/// high - every store and callee argument is literal. The export's
/// `unaff_GQR0` head/tail blocks are the documented `f31` spill noise
/// (`docs/REL_ELF_MAPPING.md`); the only `psq` pair is that save/restore.
pub unsafe fn fn_806a53e0(this: usize) {
    vmethod0(this + 0x544, 0x1C);

    if abi_call2!(0x8006_EF40, this + 0x1EC, 0) != 0
        && platform::read_f32(crate::platform::rel(0x807C_A390)) < crate::game::layouts::DBaseActor::at(this as usize).speed().y()
    {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
    }

    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);

    let limit = platform::read_f32(crate::platform::rel(0x807C_A2F8));
    if limit < crate::game::layouts::DBaseActor::at(this as usize).speed().y() {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(limit);
    }
    abi_call1!(0x8009_55F0, this);

    // observed: the two view slots return their angle in `f1`; `+0x350` is
    // evaluated first and kept in `f31`, then `+0x34C` becomes `f1`.
    let first_extra = actor_method0_f32(this, 0x350);
    let first = actor_method0_f32(this, 0x34C);
    call_f32x2_u32(0x8015_F470, first, first_extra, (this + 0x114) as u32);

    let second_extra = actor_method0_f32(this, 0x358);
    let second = actor_method0_f32(this, 0x354);
    call_f32x2_u32(0x8015_F470, second, second_extra, (this + 0x11C) as u32);

    actor_method0(this, 0x344);

    if platform::read_u32(this + 0x738) != 0 {
        abi_call3!(0x8015_F4F0, this + 0x102, 0, 0x600);
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() as i32 {
        1 => {
            if platform::read_u32(this + 0x738) != 0 {
                let mut values = crate::platform::GuestLocal::new( [0u32; 12]);
                abi_call2!(0x800A_42B0, values.as_mut_ptr() as u32, this);
                let mut index = 0;
                while index < 12 {
                    platform::write_u32(this + 0xE5C + index * 4, values[index]);
                    index += 1;
                }
                let mut tag = crate::platform::GuestLocal::new( platform::read_u16(this + 0xD4A));
                abi_call2!(
                    0x8016_EDD0,
                    this + 0xE5C,
                    ((tag.as_mut_ptr() as *mut u16)) as u32
                );
                let body = ptr_at(this + 0x738);
                let method = ptr_at(ptr_at(body + 0x60) + 0x3B8);
                abi_call2!(method, body, (this + 0xE5C) as u32);
            }

            if abi_call1!(0x8007_2BC0, this + 0x1EC) == 0 {
                if platform::read_u32(this + 0x738) != 0 {
                    abi_call3!(0x8015_F4F0, this + 0x102, 0, 0x100);
                }
            } else if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A390)) {
                let scaled = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_A3FC));
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(scaled);
                platform::write_u16(this + 0x744, 0);
                platform::write_f32(
                    this + 0x740,
                    platform::read_f32(this + 0x740) * platform::read_f32(crate::platform::rel(0x807C_A3E8)),
                );
                abi_call1!(crate::platform::rel(0x806A_3CD0), this);
                crate::game::layouts::DActor::at(this as usize).set_action_state(((crate::game::layouts::DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }

            if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
                abi_call1!(crate::platform::rel(0x806A_3CD0), this);
                crate::game::layouts::DActor::at(this as usize).set_action_state(((crate::game::layouts::DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }
            abi_call1!(crate::platform::rel(0x806A_3BE0), this);
        }
        2 => {
            let body = platform::read_u32(this + 0x738);
            if body == 0 {
                let method = ptr_at(ptr_at(this + 0x60) + 0xD4);
                abi_call2!(method, this, crate::platform::rel(0x8082_B984u32));
            } else {
                let reach = actor_method0_f32(this, 0x314);
                let delta =
                    platform::read_f32(body as usize + 0xB0) - crate::game::layouts::DBaseActor::at(this as usize).pos().y();
                if reach < delta {
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_A400)));
                    platform::write_u32(this + 0x738, 0);
                    let method = ptr_at(ptr_at(this + 0x60) + 0xD4);
                    abi_call2!(method, this, crate::platform::rel(0x8082_B984u32));
                }
            }

            if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
                if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A390)) {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_A3FC)));
                }
                platform::write_u16(this + 0x744, 0);
                platform::write_f32(
                    this + 0x740,
                    platform::read_f32(this + 0x740) * platform::read_f32(crate::platform::rel(0x807C_A3E8)),
                );
            }
            abi_call1!(crate::platform::rel(0x806A_3BE0), this);
        }
        _ => {}
    }
}

/// Per-frame tick for the ground-pound / stomp actor.
///
/// One clamp of `+0xEC` to `0.0`, a conditional reset arm driven by the
/// `+0x1EC` probes, one `0x806A3BE0` update, two `0x8006CD90`/`0x8006CDE0`
/// helpers, a second clamp to `3.0`, and two `0x8015F470` envelope pairs wired to
/// `+0x114` and `+0x11C`.
///
/// # Original
/// - Ghidra: `FUN_806a4ca0` at `0x806A4CA0` (504 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4ca0_FUN_806a4ca0.c`
///
/// # Arguments
/// * `this` - actor: animation interface `+0x544`, probes `+0x1EC`, timer
///   `+0xEC`, sound word `+0x740`, halfword `+0x744`, envelopes `+0x114`/
///   `+0x11C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs twelve virtual slots, three REL updates and two envelope writes.
///
/// # Safety
/// `this` must be a live actor; `this+0x544`, the `+0x60` class vtable and both
/// envelope blocks must be valid.
///
/// # Confidence
/// high - all eleven virtual slots, both clamps, the message cell `0x8082B984`
/// and every store offset are literal.
pub unsafe fn fn_806a4ca0(this: usize) {
    vmethod0(this + 0x544, 0x1C);

    let zero = platform::read_f32(crate::platform::rel(0x807C_A390)); // 0.0
    if abi_call2!(0x8006_EF40, this + 0x1EC, 0) != 0
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() > zero
    {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    }

    if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < zero {
        abi_call1!(ptr_at(ptr_at(this + 0x60) + 0x348), this);
        platform::write_u16(this + 0x744, 0);
        platform::write_f32(
            this + 0x740,
            platform::read_f32(this + 0x740) * platform::read_f32(crate::platform::rel(0x807C_A3E8)), // 0.8
        );
        abi_call2!(ptr_at(ptr_at(this + 0x60) + 0xD4), this, crate::platform::rel(0x8082_B984u32));
    }

    abi_call1!(crate::platform::rel(0x806A_3BE0), this);
    abi_call1!(ptr_at(ptr_at(this + 0x60) + 0x33C), this);
    abi_call1!(ptr_at(ptr_at(this + 0x60) + 0x340), this);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);

    let mut timer = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
    let limit = platform::read_f32(crate::platform::rel(0x807C_A2F8)); // 3.0
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() > limit {
        timer = limit;
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(timer);

    abi_call1!(0x8009_55F0, this);

    let high_a = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x350), this as u32);
    let low_a = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x34C), this as u32);
    call_f32x2_u32(0x8015_F470, low_a, high_a, (this + 0x114) as u32);
    let high_b = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x358), this as u32);
    let low_b = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x354), this as u32);
    call_f32x2_u32(0x8015_F470, low_b, high_b, (this + 0x11C) as u32);

    abi_call1!(ptr_at(ptr_at(this + 0x60) + 0x344), this);

    // observed: the angle is truncated with `extsb`, not the `extsh` the sibling
    // stomp actor uses on the same slot.
    let angle = abi_call1!(ptr_at(ptr_at(this + 0x60) + 0x374), this) as u8 as i8;
    abi_call2!(0x800A_4480, this, angle as i32 as u32);
}
