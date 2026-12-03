//! `daEnChikuwa_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame handler of the door: ticks the machine, the `+0x6AC`
/// countdown and the `+0x6B2` phase selector.
///
/// # Original
/// - Ghidra: `FUN_80a327c0` at `0x80A327C0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a327c0_FUN_80a327c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; countdown `+0x6AC`, phase `+0x6B2`, speed `+0x114`.
///
/// # Side effects
/// Runs [`fn_80a324e0`], the two base updates, the countdown, the palette flip
/// and either the low-health speed or the `0x80B70150` dispatch.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - every branch, constant and call is literal; the two empty argument
/// lists of the export are the original `r3` receiver.
pub unsafe fn fn_80a327c0(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A3_24E0u32), || fn_80a324e0(this));
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    if platform::read_i32(this + 0x6AC) != 0 {
        platform::write_i32(this + 0x6AC, platform::read_i32(this + 0x6AC) - 1);
    }
    if platform::read_i32(this + 0x6AC) < 2 {
        if platform::read_i32(this + 0x6AC) == 1 {
            platform::write_u16(this + 0x6B0, 0);
            platform::write_u32(this + 0x6A4, 0);
        }
    } else {
        fn_80a32750(this);
    }

    if platform::read_u16(this + 0x6B2) < 0x50 {
        if platform::read_u16(this + 0x6B2) == 0x40 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN87_FLOAT_80B2BF3C))));
        }
        if crate::game::layouts::DBaseActor::at(this as usize).gravity() == read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)) {
            if platform::read_u32(DAT_8042A200) & 2 != 0 {
                platform::write_u32(this + 0x6A4, platform::read_u32(this + 0x6A4) ^ 1);
            }
        } else {
            platform::write_u32(this + 0x6A4, 0);
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let dispatch = platform::read_u32(vtable + 0xD4) as usize;
            call2(dispatch, this as u32, crate::platform::rel(EN87_WORD_80B70150) as u32);
        }
    }
}

/// Landing handler: runs the ground step and, on contact flag 2, resets the
/// height to `+0x69C` and dispatches `0x80B70190`.
///
/// # Original
/// - Ghidra: `FUN_80a328d0` at `0x80A328D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a328d0_FUN_80a328d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Two base updates, the `1.0` ground step `0x80097170`, and on contact the
/// `+0x5B4` record reset, a `0.0` blend, four `0.0` words, the `+0x69C` height
/// restore and the state dispatch.
///
/// # Safety
/// `this` and its collision record must be live.
///
/// # Confidence
/// high - the contact query, the five stores and the dispatch are literal; the
/// `0x80097170` call takes `1.0` as its double argument.
pub unsafe fn fn_80a328d0(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    if call2(FN_80064F50, this as u32, 2) != 0 {
        call1(FN_8007F950, (this + 0x5B4) as u32);
        call3_f64(
            FN_80166EF0,
            read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)) as f64,
            (this + 0x584) as u32,
            0,
        );
        let zero = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)).to_bits();
        platform::write_u32(this + 0x6B8, zero);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(platform::read_u32(this + 0x69C)));
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let dispatch = platform::read_u32(vtable + 0xD4) as usize;
        call2(dispatch, this as u32, crate::platform::rel(EN87_WORD_80B70190) as u32);
    }
}

/// Advances the `+0x6B8` timer; on reaching `1.0` it emits the landing effect,
/// re-arms the target and mirrors the timer into the three speed words.
///
/// # Original
/// - Ghidra: `FUN_80a329b0` at `0x80A329B0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a329b0_FUN_80a329b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; timer `+0x6B8`, spawn X/Y `+0x698`/`+0x69C`.
///
/// # Side effects
/// Adds `0.05` to the timer, clamps it at `1.0`, calls `0x80077860`,
/// `0x80A326F0` and `0x80162510`, then copies the timer into `+0xDC..+0xE4`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// high - the step, the comparison, the two fixed-point conversions and the
/// three mirrored stores are literal.
pub unsafe fn fn_80a329b0(this: usize) {
    let one = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20));
    let timer = read_f32(this + 0x6B8) + read_f32(crate::platform::rel(EN87_FLOAT_80B2BF40));
    write_f32(this + 0x6B8, timer);
    if one <= timer {
        let y = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF1C)) + read_f32(this + 0x69C);
        write_f32(this + 0x6B8, one);
        let stage = platform::read_u32(DAT_80429DD0);
        let x = read_f32(this + 0x698) - read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18));
        call5(
            FN_80077860,
            stage,
            (x as i32 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0,
            7,
        );
        platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || fn_80a326f0(this, 1));
        call1(FN_80162510, this as u32);
    }
    let value = platform::read_u32(this + 0x6B8);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(value));
}


/// Deleting destructor of the `ankou` actor.
///
/// # Original
/// - Ghidra: `FUN_80a32d90` at `0x80A32D90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32d90_FUN_80a32d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed `0x6E0`-byte actor.
///
/// # Confidence
/// high - the null test, the two calls and the constant return are literal;
/// only the class name is inferred from the adjacent constructor.
pub unsafe fn fn_80a32d90(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder of the `ankou` destructor.
///
/// # Original
/// - Ghidra: `FUN_80a32eb0` at `0x80A32EB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32eb0_FUN_80a32eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn fn_80a32eb0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80a32ee0` at `0x80A32EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32ee0_FUN_80a32ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80a32eb0`].
pub unsafe fn fn_80a32ee0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Spawn initialiser: centres the actor, installs the `0x8007FB10` probe record
/// and dispatches the first state.
///
/// # Original
/// - Ghidra: `FUN_80a31f80` at `0x80A31F80` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31f80_FUN_80a31f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs the `obj_chikuwa_block` builder, offsets and mirrors the position into
/// `+0xAC`/`+0xB8`/`+0x698`, clears the four `+0x6BC` colour bytes to `0xFF`,
/// installs the three-argument collision record at `+0x5B4`, seeds the
/// `+0x318`/`+0x320` geometry and the `+0xE8` speed words, searches a
/// class-`0x18E` actor at the spawn point and dispatches `0x80B70110`.
///
/// # Safety
/// `this` and the stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - every store and call is literal; the seven-word collision record
/// is reconstructed field by field from the stack slots, and the first word of
/// the `0x80B2BF2C` block (`-2.0`) is reused as a float.
pub unsafe fn fn_80a31f80(this: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A3_2320u32), || fn_80a32320(this));

    let one = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20));
    let half_extent = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF1C));
    let small = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18));
    let x = read_f32(this + 0xAC) + small;
    let y = read_f32(this + 0xB0) - half_extent;
    platform::write_u32(this + 0x5B0, 0);
    write_f32(this + 0xAC, x);
    write_f32(this + 0xB0, y);
    write_f32(this + 0xB8, x);
    write_f32(this + 0xBC, y);
    platform::write_u32(this + 0xC0, platform::read_u32(this + 0xB4));
    write_f32(this + 0x698, x);
    write_f32(this + 0x69C, y);
    platform::write_u32(this + 0x6A0, platform::read_u32(this + 0xB4));

    platform::write_u32(this + 0xDC, one.to_bits());
    platform::write_u32(this + 0xE0, one.to_bits());
    platform::write_u32(this + 0xE4, one.to_bits());

    // observed: the export keeps `local_20` (16.0) but never reads it again.
    let mut record = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF24)).to_bits(),
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF1C)).to_bits(),
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18)).to_bits(),
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18)).to_bits(),
        crate::platform::rel(0x80A3_2470usize) as u32,
        0,
        0,
    ]);
    let mut favour = crate::platform::GuestLocal::new( [one.to_bits(); 3]);
    call6(
        FN_8007FB10,
        (this + 0x5B4) as u32,
        this as u32,
        record.as_mut_ptr() as u32,
        3,
        platform::read_u8(this + 0x38F) as u32,
        favour.as_mut_ptr() as u32,
    );
    platform::write_u32(this + 0x684, 0xC000_0000);
    call1(FN_8007F900, (this + 0x5B4) as u32);

    let zero = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28));
    let eight = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF0C));
    let sixteen = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF10));
    let sixteen_b = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF14));
    let minus_two = read_f32(crate::platform::rel(EN87_FLOAT_80B2BF2C));

    platform::write_u8(this + 0x6BC, 0xFF);
    platform::write_u8(this + 0x6BD, 0xFF);
    platform::write_u8(this + 0x6BE, 0xFF);
    platform::write_u8(this + 0x6BF, 0xFF);

    platform::write_u32(this + 0xE8, zero.to_bits());
    platform::write_u32(this + 0xEC, zero.to_bits());
    platform::write_u32(this + 0xF0, zero.to_bits());
    platform::write_u32(this + 0xF4, zero.to_bits());
    platform::write_u32(this + 0xF8, minus_two.to_bits());
    platform::write_u32(this + 0xFC, zero.to_bits());
    platform::write_u32(this + 0x114, zero.to_bits());
    platform::write_u16(this + 0x6B4, 4);

    platform::write_u32(this + 0x320, read_f32(crate::platform::rel(EN87_FLOAT_80B2BF08)).to_bits());
    platform::write_u32(this + 0x324, eight.to_bits());
    platform::write_u32(this + 0x318, sixteen.to_bits());
    platform::write_u32(this + 0x31C, sixteen_b.to_bits());

    let mut point = crate::platform::GuestLocal::new( [
        read_f32(this + 0x698) - eight,
        half_extent + read_f32(this + 0x69C),
    ]);
    if platform::in_frame(crate::platform::rel(0x80A3_2660u32), || fn_80a32660(this, point.as_mut_ptr() as usize)) != 0 {
        platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || fn_80a326f0(this, 0));
    }

    let vtable = platform::read_u32(this + 0x60) as usize;
    let dispatch = platform::read_u32(vtable + 0xD4) as usize;
    call2(dispatch, this as u32, crate::platform::rel(EN87_WORD_80B70110) as u32);
    1
}

/// Builds the `obj_chikuwa_block` child prop and binds it to the actor.
///
/// # Original
/// - Ghidra: `FUN_80a32320` at `0x80A32320` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32320_FUN_80a32320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model holder `+0x524`, resource `+0x540`, animation
///   holder `+0x544`, prop holder `+0x584`.
///
/// # Side effects
/// Loads `g3d/obj_chikuwa_block.brres` under the name `obj_chikuwa_block`,
/// installs the `0x23`-byte record, creates the second record from the same
/// model, runs the holder's `+0x18` slot and applies the `1.0`/`0.0` blends.
///
/// # Safety
/// `this`, the resource manager `0x8042A038` and the holder at `+0x544` must
/// be valid.
///
/// # Confidence
/// high - both strings, the record sizes and every call argument are literal.
pub unsafe fn fn_80a32320(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(EN87_STR_80B3D168) as u32,
        crate::platform::rel(EN87_STR_80B3D14C) as u32,
    );
    platform::write_u32(this + 0x540, resource);

    let model = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN87_STR_80B3D168) as u32);
    let mut model_record = crate::platform::GuestLocal::new( [model]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        model_record.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x544) as u32);

    let clip = call2(FN_8023A200, (this + 0x540) as u32, crate::platform::rel(EN87_STR_80B3D168) as u32);
    let mut pair = crate::platform::GuestLocal::new( [model, clip]);
    let mut clip_record = crate::platform::GuestLocal::new( [clip]);
    call6(
        FN_80166830,
        (this + 0x584) as u32,
        pair.as_mut_ptr() as u32,
        clip_record.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_record.as_mut_ptr() as u32,
        0,
        1,
    );
    let vtable = platform::read_u32(this + 0x544) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF20)) as f64,
        (this + 0x584) as u32,
        0,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28)) as f64,
        (this + 0x584) as u32,
        0,
    );
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Per-slot colour callback: copies the animation slot byte into the
/// `+0x6BC + slot` colour and re-arms the `+0x6B4` guard.
///
/// # Original
/// - Ghidra: `FUN_80a32470` at `0x80A32470` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32470_FUN_80a32470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; colour array `+0x6BC..+0x6BF`, guard `+0x6B4`.
/// - `actor`: callback source; class byte `+0x38C`, vtable slot `+0x6C`.
///
/// # Side effects
/// One byte in the colour array and the `+0x6B4` halfword.
///
/// # Safety
/// `actor` must expose a callable `+0x6C` slot returning a byte pointer.
///
/// # Confidence
/// medium - the branch, the slot, the indexed store and the constant are
/// literal; the returned byte is both index and value, which is why the slot is
/// read once.
pub unsafe fn fn_80a32470(this: usize, actor: usize) {
    let slot = platform::read_u8(actor + 0x38C);
    if slot == 1 || slot == 2 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let get_slot = platform::read_u32(vtable + 0x6C) as usize;
        let index_ptr = call1(get_slot, actor as u32) as usize;
        let index = platform::read_u8(index_ptr);
        // observed 0x80A324B4: `extsb r3,r4` before `add r3,r31,r3` — the
        // index is sign-extended.
        platform::write_u8(this + (index as i8 as isize) as usize + 0x6BC, index);
        platform::write_u16(this + 0x6B4, 4);
    }
}

/// Four-slot colour/timer machine: arms the `+0x6B4` guard while any colour is
/// still `-1`, then counts it down and spawns the landing effect.
///
/// # Original
/// - Ghidra: `FUN_80a324e0` at `0x80A324E0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a324e0_FUN_80a324e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; colour bytes `+0x6BC..+0x6BF`, guard `+0x6B4`,
///   speed `+0x114`.
///
/// # Side effects
/// Writes the guard, decrements it, and on expiry calls `0x80A326F0`, the
/// stage helper `0x80077860` at the `-8.0`/`+16.0` offset and `0x80162510`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - the nested guards, the stores and the three calls are literal; the
/// effect helper `0x80077860` is only known by its argument shape.
pub unsafe fn fn_80a324e0(this: usize) {
    let c0 = platform::read_u8(this + 0x6BC) as i8;
    let c1 = platform::read_u8(this + 0x6BD) as i8;
    let c2 = platform::read_u8(this + 0x6BE) as i8;
    let c3 = platform::read_u8(this + 0x6BF) as i8;
    if c0 >= 0 || c1 >= 0 || c2 >= 0 || c3 >= 0 {
        platform::write_u16(this + 0x6B4, 4);
    }

    if c0 == -1
        && c1 == -1
        && c2 == -1
        && c3 == -1
        && read_f32(this + 0x114) == read_f32(crate::platform::rel(EN87_FLOAT_80B2BF28))
    {
        if platform::read_u16(this + 0x6B4) == 0 {
            platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || fn_80a326f0(this, 1));
            let stage = platform::read_u32(DAT_80429DD0);
            let x = read_f32(this + 0xAC) - read_f32(crate::platform::rel(EN87_FLOAT_80B2BF18));
            let y = -(read_f32(crate::platform::rel(EN87_FLOAT_80B2BF1C)) + read_f32(this + 0xB0));
            call5(
                FN_80077860,
                stage,
                (x as i32 as u32) & 0xFFFF,
                (y as i32 as u32) & 0xFFFF,
                0,
                7,
            );
            call1(FN_80162510, this as u32);
        } else {
            platform::write_u16(this + 0x6B4, platform::read_u16(this + 0x6B4) - 1);
        }
    }
}

/// Searches the running actor list for a class-`0x18E` object at a position and
/// caches its first word.
///
/// # Original
/// - Ghidra: `FUN_80a32660` at `0x80A32660` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32660_FUN_80a32660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the found handle is cached at `+0x5B0`.
/// - `target`: two `f32` words, the X/Y position to match.
///
/// # Returns
/// The matching object, or `0` when the list is exhausted.
///
/// # Side effects
/// Writes `+0x5B0` on a match.
///
/// # Safety
/// `target` must point at 8 readable bytes and the actor list must be running.
///
/// # Confidence
/// medium - the iterator `0x80162D50`, the class id `0x18E` and the two
/// comparisons are literal. The export renders the two loads as
/// `(float)puVar1[0x2B]`/`[0x2C]`, i.e. the f32 words at `+0xAC`/`+0xB0`.
pub unsafe fn fn_80a32660(this: usize, target: usize) -> u32 {
    let mut node: usize = 0;
    loop {
        node = call2(FN_80162D50, 0x18E, node as u32) as usize;
        if node == 0 {
            return 0;
        }
        if read_f32(node + 0xAC) == read_f32(target)
            && read_f32(node + 0xB0) == read_f32(target + 4)
        {
            break;
        }
    }
    platform::write_u32(this + 0x5B0, platform::read_u32(node));
    node as u32
}

/// Sets or clears the `+0x124` byte on the object cached at `+0x5B0`.
///
/// # Original
/// - Ghidra: `FUN_80a326f0` at `0x80A326F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a326f0_FUN_80a326f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the handle is read from `+0x5B0`.
/// - `enable`: `0` clears the byte, any other value sets it to `1`.
///
/// # Side effects
/// One byte store on the resolved object.
///
/// # Safety
/// `+0x5B0` must be a handle accepted by `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the null guard and the two stored values are
/// literal.
pub unsafe fn fn_80a326f0(this: usize, enable: i32) {
    let object = call1(FN_80162D00, platform::read_u32(this + 0x5B0)) as usize;
    if object != 0 {
        platform::write_u8(object + 0x124, if enable == 0 { 0 } else { 1 });
    }
}

/// Flips the `+0x6A4` palette index and its `+0x6B0` halfword when controller
/// bit 1 is held.
///
/// # Original
/// - Ghidra: `FUN_80a32750` at `0x80A32750` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32750_FUN_80a32750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; index `+0x6A4`, value `+0x6B0`.
///
/// # Side effects
/// Two stores when the global input word at `0x8042A200` has bit 1 set.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the bit test, the XOR and the table read are literal; the global
/// `0x8042A200` is treated as a controller word, as in [`fn_80ab1b10`]'s
/// siblings, but its exact owner is not printed.
pub unsafe fn fn_80a32750(this: usize) {
    if platform::read_u32(DAT_8042A200) & 2 == 0 {
        return;
    }
    let index = platform::read_u32(this + 0x6A4) ^ 1;
    platform::write_u32(this + 0x6A4, index);
    platform::write_u16(
        this + 0x6B0,
        platform::read_u16(crate::platform::rel(EN87_HALF_80B2BF38) + index as usize * 2),
    );
}
