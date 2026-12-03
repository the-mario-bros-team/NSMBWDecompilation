//! `daEnKingKiller_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the `+0xD4` state switch and the `+0x58C` holder tick.
///
/// When the `+0x500` timer is zero and [`fn_80aaf470`] reports the actor inside
/// the band, sound `0x1C2` plays at the actor position and the class `+0xD4`
/// slot switches to the `0x80B74F90` record. The holder's `+0x14` slot always
/// runs afterwards.
///
/// # Original
/// - Ghidra: `FUN_80aaf500` at `0x80AAF500` (160 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf500_FUN_80aaf500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May switch state and request a sound; ticks the holder.
///
/// # Safety
/// The class vtable and the holder vtable must be live.
///
/// # Confidence
/// high - the gate, the sound id and both virtual calls are literal.
pub unsafe fn fn_80aaf500(actor: usize) {
    if platform::read_u16(actor + 0x500) == 0 && fn_80aaf470(actor) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            W125_FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            W125_FN_80198C30,
            platform::read_u32(W125_SOUND_80429D60),
            0x1C2,
            position.as_mut_ptr() as u32,
            0,
        );
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W125_RECORD_80B74F90),
        );
    }
    let holder = platform::read_u32(actor + 0x58C) as usize;
    call1(
        platform::read_u32(holder + 0x14) as usize,
        (actor + 0x58C) as u32,
    );
}

/// Places the actor at one of the four spawn planes and seeds its speeds.
///
/// The side byte `+0x348` indexes three halfword attitude rows at
/// `0x80B2F9D8`/`0x80B2F9E0`/`0x80B2F9E8` (x, y and z Euler words) and two
/// speed rows: `0x80B2F9F0` supplies the x factor and `0x80B2FA00` the y
/// factor, both scaled by `+0x1808`. `+0x1815` clears, z speed becomes `0.0`,
/// and the x or y coordinate is snapped to the scene edge plus `128.0` or
/// `112.0`.
///
/// # Original
/// - Ghidra: `FUN_80aaf5a0` at `0x80AAF5A0` (320 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf5a0_FUN_80aaf5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1815`, `+0x100`, `+0x102`, `+0x1804`, `+0xE8`, `+0xEC`, `+0xF0`
/// and one of `+0xAC`/`+0xB0`; resets two body objects.
///
/// # Safety
/// The actor and the scene manager must be readable/writable.
///
/// # Confidence
/// high - all three attitude rows and both speed rows were read from the ELF;
/// every store is literal.
pub unsafe fn fn_80aaf5a0(actor: usize) {
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let x_factor = read_f32(crate::platform::rel(W125_F32_80B2F9F0) + side * 4);
    let y_factor = read_f32(crate::platform::rel(W125_F32_80B2FA00) + side * 4);
    let euler_x = platform::read_u16(crate::platform::rel(W125_U16_80B2F9D8) + side * 2);
    let euler_y = platform::read_u16(crate::platform::rel(W125_U16_80B2F9E0) + side * 2);
    let euler_z = platform::read_u16(crate::platform::rel(W125_U16_80B2F9E8) + side * 2);

    platform::write_u8(actor + 0x1815, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((euler_x) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((euler_y) as i16);
    platform::write_u16(actor + 0x1804, euler_z);
    let speed = read_f32(actor + 0x1808);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed * x_factor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed * y_factor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W125_F32_80B2F994))));

    match side {
        0 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(platform::read_u32(W125_SCENE) as usize + 0x38) - read_f32(crate::platform::rel(W125_F32_80B2FA10))),
        1 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(crate::platform::rel(W125_F32_80B2FA10))
                + read_f32(platform::read_u32(W125_SCENE) as usize + 0x38)
                + read_f32(platform::read_u32(W125_SCENE) as usize + 0x40)),
        2 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(crate::platform::rel(W125_F32_80B2F998)) + read_f32(platform::read_u32(W125_SCENE) as usize + 0x3C)),
        3 => crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y((read_f32(platform::read_u32(W125_SCENE) as usize + 0x3C) - read_f32(platform::read_u32(W125_SCENE) as usize + 0x44))
                - read_f32(crate::platform::rel(W125_F32_80B2F998))),
        _ => {}
    }

    call1(W125_FN_8008C330, (actor + 0x148) as u32);
    call1(W125_FN_8008C330, (actor + 0x6E0) as u32);
}

/// Drives the fifteen cable segments according to `+0x348`.
///
/// Sides 0 and 1 set the single scale word `0x80B2F990` (or `0x80B2FA14` for
/// side 1) on all fifteen `+0x90C + n*0xF0` segments; side 2 resets them and
/// the `+0x1EC` node to identity; every other side hides them. The `+0x58C`
/// holder ticks and the `+0x5B8` effect holder raises `Wm_en_kingkiller` at
/// `+0x17F4`/`+0x1800` together with sound `0x1C3`.
///
/// # Original
/// - Ghidra: `FUN_80aaf6f0` at `0x80AAF6F0` (364 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aaf6f0_FUN_80aaf6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the fifteen segment transforms, ticks two holders and raises one
/// effect and one sound.
///
/// # Safety
/// Every segment node, both holders and the effect name must be valid.
///
/// # Confidence
/// high - the three per-side loops, the effect name and the sound are literal.
pub unsafe fn fn_80aaf6f0(actor: usize) {
    call1(W125_FN_8006CD40, actor as u32);
    platform::in_frame(crate::platform::rel(0x80AA_F3F0u32), || fn_80aaf3f0(actor));

    let variant = crate::game::layouts::DActor::at(actor as usize).facing();
    if variant < 2 {
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(W125_F32_80B2F990))]);
        if variant == 1 {
            scale[0] = platform::read_u32(crate::platform::rel(W125_F32_80B2FA14));
        }
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call2(W125_FN_80072CB0, segment as u32, scale.as_ptr() as u32);
            segment += 0xF0;
        }
    } else if variant == 2 {
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call1(W125_FN_8006DB30, segment as u32);
            segment += 0xF0;
        }
        call1(W125_FN_8006DB30, (actor + 0x1EC) as u32);
    } else {
        let mut segment = actor + 0x90C;
        for _ in 0..15 {
            call2(W125_FN_8006EF40, segment as u32, 0);
            segment += 0xF0;
        }
        call2(W125_FN_8006EF40, (actor + 0x1EC) as u32, 0);
    }

    let holder = platform::read_u32(actor + 0x58C) as usize;
    call1(
        platform::read_u32(holder + 0x14) as usize,
        (actor + 0x58C) as u32,
    );

    let effect = platform::read_u32(actor + 0x5B8) as usize;
    call6(
        platform::read_u32(effect + 0xA0) as usize,
        (actor + 0x5B8) as u32,
        crate::platform::rel(W125_NAME_80B54504) as u32,
        0,
        (actor + 0x17F4) as u32,
        (actor + 0x1800) as u32,
        0,
    );

    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        W125_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0x17F4) as u32,
    );
    call5(
        W125_FN_80198660,
        platform::read_u32(W125_SOUND_80429D5C),
        0x1C3,
        platform::read_u32(actor),
        position.as_mut_ptr() as u32,
        0,
    );
}


/// Allocates and constructs the `0x1818`-byte `daEnKild_c` actor.
///
/// The class vtable `0x80B54518` and the `+0x524` owner interface
/// (`0x80B54798`, self at `+0x528`) are installed around the `+0x52C`
/// transform, the `+0x54C` model record, the `+0x58C`/`+0x5B8` holders, the
/// three `8008C200` body objects at `+0x6E0/+0x784/+0x828` and the
/// `0xF0`-stride, `0xF`-slot container at `+0x90C`.
///
/// # Original
/// - Ghidra: `FUN_80aae3c0` at `0x80AAE3C0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae3c0_FUN_80aae3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x1818` bytes and initialises every sub-object listed above.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - the allocation size, both vtables and every sub-object offset are
/// literal.
pub unsafe fn fn_80aae3c0() -> usize {
    let actor = call1(W125_FN_801628C0, 0x1818) as usize;
    if actor != 0 {
        call1(W125_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W125_VT_80B54518));
        platform::write_u32(actor + 0x524, crate::platform::rel(W125_VT_80B54798));
        platform::write_u32(actor + 0x528, actor as u32);
        call1(W125_FN_80069020, (actor + 0x52C) as u32);
        platform::write_u32(actor + 0x548, 0);
        call1(W125_FN_80169CD0, (actor + 0x54C) as u32);
        platform::write_u32(actor + 0x58C, W125_WORD_803295D8);
        platform::write_u32(actor + 0x590, 0);
        platform::write_u32(actor + 0x594, 0);
        call1(W125_FN_8016A5E0, (actor + 0x598) as u32);
        platform::write_u32(actor + 0x58C, W125_WORD_80329518);
        platform::write_u32(actor + 0x5B4, 0);
        call1(W125_FN_802D7AA0, (actor + 0x5B8) as u32);
        platform::write_u32(actor + 0x5B8, W125_WORD_80329958);
        platform::write_u32(actor + 0x6CC, 0);
        platform::write_u32(actor + 0x6D0, 0);
        platform::write_u8(actor + 0x6D4, 0);
        platform::write_u8(actor + 0x6D5, 0);
        platform::write_u32(actor + 0x6D8, 0);
        platform::write_u32(actor + 0x6DC, 0);
        call1(W125_FN_8008C200, (actor + 0x6E0) as u32);
        call1(W125_FN_8008C200, (actor + 0x784) as u32);
        call1(W125_FN_8008C200, (actor + 0x828) as u32);
        call5(
            W125_FN_802DC9A0,
            (actor + 0x90C) as u32,
            W125_SUB_8006CF40,
            W125_SUB_8006CFA0,
            0xF0,
            0xF,
        );
    }
    actor
}

/// Frame hook: ticks the `+0x54C` holder unless the `+0x1815` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80aaea50` at `0x80AAEA50` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaea50_FUN_80aaea50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Invokes the `+0x14` slot of the `+0x54C` holder when `+0x1815` is clear.
///
/// # Safety
/// The holder and its vtable must be live.
///
/// # Confidence
/// high - the guard, the virtual slot and the constant return are literal.
pub unsafe fn fn_80aaea50(actor: usize) -> u32 {
    if platform::read_u8(actor + 0x1815) == 0 {
        let vtable = platform::read_u32(actor + 0x54C) as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + 0x54C) as u32,
        );
    }
    1
}

/// Rebuilds the main model matrix and derives four attachment offsets.
///
/// The position/Euler triple starts a matrix at `+0x7C`, which is then yawed,
/// pitched and rolled with `40.0`/`-40.0` scale helpers. The result is copied
/// into the `+0x54C` holder, node 0 is sampled, scaled by `18.0` and its
/// translation difference from `+0xAC` stored at `+0x8CC`/`+0x8D0`; the
/// unscaled node 0 scaled by `-50.0` gives `+0x8DC`/`+0x8E0`. Node 1's
/// translation goes to `+0x17DC..+0x17E4`, node 2's to `+0x17E8..+0x17F0`,
/// and node 0 scaled by `-118.0` gives `+0x17F4..+0x17FC`.
///
/// # Original
/// - Ghidra: `FUN_80aaeb30` at `0x80AAEB30` (936 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaeb30_FUN_80aaeb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor with a live `+0x54C` holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven float/word triples and updates the `+0x54C` holder matrix.
///
/// # Safety
/// The holder and its node matrices must be valid.
///
/// # Confidence
/// high - every field, scale and matrix call is literal; the copy pattern of
/// the saved node-0 matrix is reproduced exactly.
pub unsafe fn fn_80aaeb30(actor: usize) {
    // The original is `stwu r1,-0x1A0(r1)` and every temporary it builds is one
    // of its own frame slots, handed to `0x80064AF0`, `0x801C0BD0`,
    // `0x801C0540`, `0x8016EDD0/ECB0/EEF0` and `0x80168180` as a pointer, so
    // each one is pinned with `at_frame`.
    //
    // `stfs 0x28/0x2C/0x30(r1)`: the `+0xAC..+0xB4` triple, rewritten in place
    // by `0x80064AF0` and read back afterwards.
    let mut position = crate::platform::GuestLocal::at_frame(0x28, [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    // `sth 0x14/0x16/0x18(r1)`: the raw `+0x100..+0x104` Euler halfwords, read
    // back one at a time after `0x80064AF0` has run.
    let mut rotation = crate::platform::GuestLocal::at_frame(0x14, [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        W125_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        W125_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    // `sth r0,0x10(r1)`: the yaw halfword. `0x8016EDD0` reads only the signed
    // halfword at that address, so the slot stays halfword-sized (an 8-byte
    // pair here would overwrite `rotation` at `0x14..0x19`).
    let yaw = crate::platform::GuestLocal::at_frame(0x10, rotation[1]);
    call2(W125_FN_8016EDD0, (actor + 0x7C) as u32, yaw.as_ptr() as u32);
    // `addi r3,r1,0xF8`: the yaw step's `0,0,40.0` translation matrix.
    let mut yaw_matrix = crate::platform::GuestLocal::at_frame(0xF8, [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::platform::rel(W125_F32_80B2F9B8)) as f64,
        yaw_matrix.as_mut_ptr() as u32,
    );
    call3(
        W125_FN_801C0540,
        (actor + 0x7C) as u32,
        yaw_matrix.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    // `sth r0,0x0C(r1)`: the pitch halfword.
    let pitch = crate::platform::GuestLocal::at_frame(0x0C, rotation[0]);
    call2(W125_FN_8016ECB0, (actor + 0x7C) as u32, pitch.as_ptr() as u32);
    // `addi r3,r1,0xC8`: the pitch step's `0,0,-40.0` translation matrix.
    let mut pitch_matrix = crate::platform::GuestLocal::at_frame(0xC8, [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::platform::rel(W125_F32_80B2F9BC)) as f64,
        pitch_matrix.as_mut_ptr() as u32,
    );
    call3(
        W125_FN_801C0540,
        (actor + 0x7C) as u32,
        pitch_matrix.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    // `sth r0,0x08(r1)`: the roll halfword, which the holder applies.
    let roll = crate::platform::GuestLocal::at_frame(0x08, rotation[2]);
    call2(W125_FN_8016EEF0, (actor + 0x7C) as u32, roll.as_ptr() as u32);

    call2(W125_FN_8016A170, (actor + 0x54C) as u32, (actor + 0x7C) as u32);
    call2(W125_FN_8016A150, (actor + 0x54C) as u32, (actor + 0xDC) as u32);
    call2(W125_FN_8016A1A0, (actor + 0x54C) as u32, 0);

    // observed: the three `0x80168180` calls write the node matrix to the
    // original's own frame slot `r1+0x158`, and when the query misses the
    // callee leaves those bytes untouched, so the body must read back the
    // leftovers that are already there (`at_frame_unwritten`), not zeros.
    // The same slot is the in-place accumulator of the three `PSMTXConcat`
    // steps below, restored from `r1+0x128` before the last two.
    let mut node = crate::platform::GuestLocal::at_frame_unwritten(0x158, [0u32; 12]);
    call3(
        W125_FN_80168180,
        (actor + 0x54C) as u32,
        0,
        node.as_mut_ptr() as u32,
    );
    // `0x80AAECA0..0x80AAECD0`: node 0's matrix copied to `r1+0x128`.
    let saved = crate::platform::GuestLocal::at_frame(0x128, *node);
    let _ = saved.as_ptr();
    let x = read_f32(actor + 0xAC);
    let y = read_f32(actor + 0xB0);

    // `stfs 0x1C/0x20/0x24(r1)`: each step's node translation also lands in
    // this triple, which nothing in the body reads back (dead in the original).
    let mut translation = crate::platform::GuestLocal::at_frame(0x1C, [0f32; 3]);

    // `addi r3,r1,0x98`: `0,0,18.0` under node 0, concatenated in place.
    let mut depth_matrix = crate::platform::GuestLocal::at_frame(0x98, [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::platform::rel(W125_F32_80B2F9C0)) as f64,
        depth_matrix.as_mut_ptr() as u32,
    );
    call3(
        W125_FN_801C0540,
        node.as_mut_ptr() as u32,
        depth_matrix.as_ptr() as u32,
        node.as_mut_ptr() as u32,
    );
    write_f32(actor + 0x8CC, f32::from_bits(node[3]) - x);
    write_f32(actor + 0x8D0, f32::from_bits(node[7]) - y);
    *translation = [
        f32::from_bits(node[3]),
        f32::from_bits(node[7]),
        f32::from_bits(node[11]),
    ];
    let _ = translation.as_ptr();

    // `0x80AAED1C`: `r1+0x158` restored from `r1+0x128` before the next step.
    *node = *saved;
    // `addi r3,r1,0x68`: `0,0,-50.0` under the same node 0.
    let mut lift_matrix = crate::platform::GuestLocal::at_frame(0x68, [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::platform::rel(W125_F32_80B2F9C4)) as f64,
        lift_matrix.as_mut_ptr() as u32,
    );
    call3(
        W125_FN_801C0540,
        node.as_mut_ptr() as u32,
        lift_matrix.as_ptr() as u32,
        node.as_mut_ptr() as u32,
    );
    write_f32(actor + 0x8DC, f32::from_bits(node[3]) - x);
    write_f32(actor + 0x8E0, f32::from_bits(node[7]) - y);
    *translation = [
        f32::from_bits(node[3]),
        f32::from_bits(node[7]),
        f32::from_bits(node[11]),
    ];
    let _ = translation.as_ptr();

    call3(
        W125_FN_80168180,
        (actor + 0x54C) as u32,
        1,
        node.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x17DC, node[3]);
    platform::write_u32(actor + 0x17E0, node[7]);
    platform::write_u32(actor + 0x17E4, node[11]);

    call3(
        W125_FN_80168180,
        (actor + 0x54C) as u32,
        2,
        node.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x17E8, node[3]);
    platform::write_u32(actor + 0x17EC, node[7]);
    platform::write_u32(actor + 0x17F0, node[11]);

    // `0x80AAEE2C`: restored once more, then `0,0,-118.0` under node 0.
    *node = *saved;
    // `addi r3,r1,0x38`.
    let mut tail_matrix = crate::platform::GuestLocal::at_frame(0x38, [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        0.0,
        0.0,
        read_f32(crate::platform::rel(W125_F32_80B2F9C8)) as f64,
        tail_matrix.as_mut_ptr() as u32,
    );
    call3(
        W125_FN_801C0540,
        node.as_mut_ptr() as u32,
        tail_matrix.as_ptr() as u32,
        node.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x17F4, node[3]);
    platform::write_u32(actor + 0x17F8, node[7]);
    platform::write_u32(actor + 0x17FC, node[11]);
}

/// Binds `g3d/killer_king.brres` and its `killer_king` node and clip.
///
/// The `+0x52C` model context is reset with a `0x20` length, the archive handle
/// is loaded into `+0x548`, the `killer_king` node is bound into the `+0x54C`
/// record with animation id `0x128`, and the `+0x58C` holder receives the
/// `killer_king` animation. The record's `+0x18` slot is invoked and the
/// animation is restarted at time zero.
///
/// # Original
/// - Ghidra: `FUN_80aaf050` at `0x80AAF050` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf050_FUN_80aaf050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads a BRRES archive and writes `+0x548`, `+0x54C`, `+0x58C` and the
/// `+0x52C` model context.
///
/// # Safety
/// The resource manager, the model context and the holder must be valid.
///
/// # Confidence
/// high - the model path, node name, animation id and all six calls are
/// literal.
pub unsafe fn fn_80aaf050(actor: usize) {
    call5(
        W125_FN_800690C0,
        (actor + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W125_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W125_FN_800DF180,
        platform::read_u32(W125_DAT_8042A038) + 4,
        crate::platform::rel(W125_NAME_80B544E4) as u32,
        crate::platform::rel(W125_PATH_80B544CC) as u32,
    );
    platform::write_u32(actor + 0x548, model);
    let node = call2(W125_FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W125_NAME_80B544E4) as u32);
    let mut record = crate::platform::GuestLocal::new( [node]);
    call6(
        W125_FN_80169D90,
        (actor + 0x54C) as u32,
        record.as_mut_ptr() as u32,
        (actor + 0x52C) as u32,
        0x128,
        1,
        0,
    );
    call1(W125_FN_80064BD0, (actor + 0x54C) as u32);
    call2(W125_FN_8016A000, (actor + 0x54C) as u32, (actor + 0x524) as u32);

    let anim = call2(W125_FN_8023A190, (actor + 0x548) as u32, crate::platform::rel(W125_NAME_80B544E4) as u32);
    // observed: the callee receives the node and the animation as one
    // contiguous pair, node first.
    let mut pair = crate::platform::GuestLocal::new( [node, anim]);
    call6(
        W125_FN_80165C30,
        (actor + 0x58C) as u32,
        pair.as_mut_ptr() as u32,
        pair.as_mut_ptr() as u32 + 4,
        (actor + 0x52C) as u32,
        0,
        1,
    );
    let vtable = platform::read_u32(actor + 0x54C) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x54C) as u32,
        (actor + 0x58C) as u32,
    );
    call3(W125_FN_80166340, (actor + 0x58C) as u32, 0, 0);
    call1(W125_FN_800690E0, (actor + 0x52C) as u32);
}

/// Aim solver for the two `+0x180C`/`+0x180E` cable angles.
///
/// `0x80064740` returns the nearest player and its x/z deltas. For sides 2 and
/// 3 the arguments are swapped, and `0x801611C0` yields the raw angle. The
/// result is biased by `-0x4000` and clamped to `+-0xE39`; the two cable angles
/// are then blended toward `s + 0x6AAA` and `0x1555 - s` with step `0x200`.
///
/// # Original
/// - Ghidra: `FUN_80aaf1c0` at `0x80AAF1C0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf1c0_FUN_80aaf1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x180E` and `+0x180C` through `0x8015F4F0`.
///
/// # Safety
/// The player query and the two angle accumulators must be valid.
///
/// # Confidence
/// medium - the arithmetic and clamps are literal; the roles of the two cable
/// angles are inferred from the `0x6AAA`/`0x1555` complements.
pub unsafe fn fn_80aaf1c0(actor: usize) {
    let mut delta = crate::platform::GuestLocal::new( [0f32; 2]);
    let target = call2(W125_FN_80064740, actor as u32, delta.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }
    let x = delta[0];
    let z = delta[1];
    let side = platform::read_u8(actor + 0x348).wrapping_sub(2);
    let raw = if side < 2 {
        call2_f64_f64(W125_FN_801611C0, z as f64, -(x as f64)) as i16
    } else {
        call2_f64_f64(W125_FN_801611C0, -(x as f64), z as f64) as i16
    };
    let mut angle = (raw as i32 - 0x4000) as i16;
    if angle < -0xE38 {
        angle = -0xE39;
    }
    if angle > 0xE38 {
        angle = 0xE39;
    }

    let mut upper = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x180E)]);
    call3(
        W125_FN_8015F4F0,
        upper.as_mut_ptr() as u32,
        (((angle as i32 + 0x6AAA) as i16) as i32) as u32,
        0x200,
    );
    platform::write_u16(actor + 0x180E, upper[0]);

    let mut lower = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x180C)]);
    call3(
        W125_FN_8015F4F0,
        lower.as_mut_ptr() as u32,
        (((0x1555 - angle as i32) as i16) as i32) as u32,
        0x200,
    );
    platform::write_u16(actor + 0x180C, lower[0]);
}

/// Clears the sixteen segment counters at `+0x994 + n*0xF0`.
///
/// # Original
/// - Ghidra: `FUN_80aaf320` at `0x80AAF320` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf320_FUN_80aaf320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes fifteen words, from `+0x994` to `+0x16B4`.
///
/// # Safety
/// `actor` must be live through `+0x16B8`.
///
/// # Confidence
/// high - the fifteen stores and the `0xF0` stride are literal.
pub unsafe fn fn_80aaf320(actor: usize) {
    for segment in 0..15 {
        platform::write_u32(actor + 0x994 + segment * 0xF0, 0);
    }
}

/// Steps one segment's roll ramp at `+0x1812` toward zero or `0x80`.
///
/// The roll word `+0x104` is tested against `+-0xFFF`; when the sign matches
/// the requested side the ramp falls by 8, otherwise it rises by 8. The ramp
/// saturates at 0 and at 0x80.
///
/// # Original
/// - Ghidra: `FUN_80aaf370` at `0x80AAF370` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf370_FUN_80aaf370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
/// - `side` - `0` selects the positive roll, anything else the negative one.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1812`.
///
/// # Safety
/// `actor` must be live through `+0x1814`.
///
/// # Confidence
/// high - both branches, the step of 8 and both clamps are literal.
pub unsafe fn fn_80aaf370(actor: usize, side: u32) {
    let roll = platform::read_u16(actor + 0x104) as i16;
    let active = if side == 0 {
        roll > 0xFFF
    } else {
        roll < -0xFFF
    };
    let current = platform::read_u16(actor + 0x1812) as i16;
    if active {
        let next = current - 8;
        platform::write_u16(actor + 0x1812, next as u16);
        if next > 0 {
            return;
        }
        platform::write_u16(actor + 0x1812, 0);
        return;
    }
    let next = current + 8;
    platform::write_u16(actor + 0x1812, next as u16);
    if next < 0x80 {
        return;
    }
    platform::write_u16(actor + 0x1812, 0x80);
}

/// Applies the roll ramp to `+0x104` and flips the direction byte.
///
/// The ramp is first stepped by [`fn_80aaf370`] with the direction byte
/// `+0x1814`; direction 0 adds the ramp to the roll, direction 1 subtracts it.
/// When the ramp has reached zero the direction byte flips.
///
/// # Original
/// - Ghidra: `FUN_80aaf3f0` at `0x80AAF3F0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf3f0_FUN_80aaf3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104` and `+0x1814`.
///
/// # Safety
/// `actor` must be live through `+0x1815`.
///
/// # Confidence
/// high - both directions and the flip condition are literal.
pub unsafe fn fn_80aaf3f0(actor: usize) {
    let direction = platform::read_u8(actor + 0x1814);
    fn_80aaf370(actor, direction as u32);
    let roll = platform::read_u16(actor + 0x104);
    let ramp = platform::read_u16(actor + 0x1812);
    if direction == 0 {
        platform::write_u16(actor + 0x104, roll.wrapping_add(ramp));
        if ramp == 0 {
            platform::write_u8(actor + 0x1814, 1);
        }
    } else {
        platform::write_u16(actor + 0x104, roll.wrapping_sub(ramp));
        if ramp == 0 {
            platform::write_u8(actor + 0x1814, 0);
        }
    }
}

/// Tests whether the actor is inside the scene manager's left or right band.
///
/// With `+0x348 == 0` only the left edge `+0x38` is used; every other side also
/// requires `x <= left + width (+0x40)`.
///
/// # Original
/// - Ghidra: `FUN_80aaf470` at `0x80AAF470` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf470_FUN_80aaf470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// `1` when inside the band, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The scene manager must be readable.
///
/// # Confidence
/// high - both comparisons are literal.
pub unsafe fn fn_80aaf470(actor: usize) -> u32 {
    let left = read_f32(platform::read_u32(W125_SCENE) as usize + 0x38);
    let x = read_f32(actor + 0xAC);
    if platform::read_u8(actor + 0x348) == 0 {
        return (x < left) as u32;
    }
    (left <= x && x <= left + read_f32(platform::read_u32(W125_SCENE) as usize + 0x40)) as u32
}

/// Frees one `0x638`-byte descriptor record and returns it.
///
/// # Original
/// - Ghidra: `FUN_80aafb90` at `0x80AAFB90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aafb90_FUN_80aafb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record` - the record to release; may be null.
/// - `count` - only positive values request the heap release.
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the record.
///
/// # Safety
/// `record` must be a live object or null.
///
/// # Confidence
/// high - identical to [`fn_80aae240`].
pub unsafe fn fn_80aafb90(record: usize, count: i32) -> usize {
    if record != 0 {
        call2(W125_FN_8015F800, record as u32, 0);
        if count > 0 {
            call1(W125_FN_802B9280, record as u32);
        }
    }
    record
}

// --- 127b.6 `0x80AAE520` 4-variant segmented constructor --------------------

/// Builds a four-variant actor made of fifteen collision segments.
///
/// `variant = u32[this+4] & 3` selects the side byte from the `{1,0,2,3}`
/// table at `0x80B2F988` and `(u32[this+4] >> 8) & 0xF` sets the half-length
/// `+0x1808 = 0.5 * (count + 1)`. After the two collision slots at `+0x148`
/// and `+0x6E0` are bound to the `0x80B2F964` template, the side selects one of
/// three 15-iteration ring builders: sides below 2 descend from `112.0` by
/// `16.0` with the plain radius, side 2 offsets x by `-48.0` and adds the
/// `+0x17D0` tail record, side 3 offsets by `+32.0` and mirrors the record
/// order. Every record is a `0x91804100` tag plus two Q12 coordinates, and each
/// slot is bound with `0x8006D090`. The tail writes `512.0` to `+0x318`/
/// `+0x31C` and plays the constructor clip.
///
/// # Original
/// - Ghidra: `FUN_80aae520` at `0x80AAE520` (1156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae520_FUN_80aae520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x04` the variant/count word, `+0x60` the vtable,
///   `+0x8CC`/`+0x8D0` the ring origin x/y.
///
/// # Side effects
/// Writes `+0x348`, `+0x1808`, the colour triple, both collision descriptors,
/// the `+0x8CC..+0x8E8` ring block, `+0x6FC..+0x708`, fifteen `+0x171C` records,
/// the `+0x90C` slots, the optional `+0x17D0` tail and `+0x318`/`+0x31C`;
/// plays the `0x80B74F50` clip.
///
/// # Safety
/// `this` must be a valid actor with the ring and collision blocks mapped.
///
/// # Confidence
/// high - the variant table, both collision templates, the three ring arms and
/// the Q12 truncation are literal in the raw stream.
pub unsafe fn fn_80aae520(this: usize) -> u32 {
    let param = platform::read_u32(this + 4);
    let variant = (param & 3) as usize;
    let side = platform::read_u8(crate::platform::rel(W145_TABLE_80B2F988) + variant);
    platform::write_u8(this + 0x348, side);

    let bias = f64::from_bits(
        (0x4330_0000u64 << 32) | (((param >> 8) & 0xF) as u32 + 1) as u64,
    );
    let half_length = (bias - read_f64(crate::platform::rel(W145_F64_80B2F9B0))) as f32;
    write_f32(this + 0x1808, read_f32(crate::platform::rel(W145_F32_80B2F98C)) * half_length);

    platform::in_frame(crate::platform::rel(0x80AA_F050u32), || fn_80aaf050(this));

    let one = read_f32(crate::platform::rel(W145_F32_80B2F990));
    write_f32(this + 0xDC, one);
    write_f32(this + 0xE0, one);
    write_f32(this + 0xE4, one);
    platform::write_u8(this + 0x36D, 0);
    call3(
        W145_FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W145_DAT_80B2F964) as u32,
    );

    let zero = read_f32(crate::platform::rel(W145_F32_80B2F994));
    let radius = read_f32(crate::platform::rel(W145_F32_80B2F998));
    platform::write_u8(this + 0x1E6, 1);
    write_f32(this + 0x8CC, zero);
    write_f32(this + 0x8D0, zero);
    write_f32(this + 0x8D4, radius);
    write_f32(this + 0x8D8, radius);
    write_f32(this + 0x164, zero);
    write_f32(this + 0x168, zero);
    write_f32(this + 0x16C, radius);
    write_f32(this + 0x170, radius);

    call3(
        W145_FN_8008C3E0,
        (this + 0x6E0) as u32,
        this as u32,
        crate::platform::rel(W145_DAT_80B2F964) as u32,
    );

    write_f32(this + 0x8DC, read_f32(crate::platform::rel(W145_F32_80B2F994)));
    write_f32(this + 0x8E0, read_f32(crate::platform::rel(W145_F32_80B2F994)));
    if side < 2 {
        write_f32(this + 0x8E4, read_f32(crate::platform::rel(W145_F32_80B2F99C)));
        write_f32(this + 0x8E8, read_f32(crate::platform::rel(W145_F32_80B2F998)));
    } else {
        write_f32(this + 0x8E4, read_f32(crate::platform::rel(W145_F32_80B2F998)));
        write_f32(this + 0x8E8, read_f32(crate::platform::rel(W145_F32_80B2F99C)));
    }

    write_f32(this + 0x6FC, read_f32(this + 0x8DC));
    write_f32(this + 0x700, read_f32(this + 0x8E0));
    write_f32(this + 0x704, read_f32(this + 0x8E4));
    write_f32(this + 0x708, read_f32(this + 0x8E8));

    platform::in_frame(crate::platform::rel(0x80AA_EB30u32), || fn_80aaeb30(this));

    let radius = read_f32(crate::platform::rel(W145_F32_80B2F998));
    let step = read_f32(crate::platform::rel(W145_F32_80B2F9A0));
    let side = platform::read_u8(this + 0x348);

    if side < 2 {
        let mut y = radius;
        let mut index = 0usize;
        while index < 15 {
            let x = w145_call_ffu_f32(
                crate::platform::rel(W145_FN_80AAF2B0),
                read_f32(crate::platform::rel(W145_F32_80B2F998)),
                y,
                this as u32,
            );
            let record = this + 0x171C + index * 0xC;
            platform::write_u32(record + 4, w145_q12(read_f32(this + 0x8CC) + x));
            platform::write_u32(record + 8, w145_q12(read_f32(this + 0x8D0) + y));
            platform::write_u32(record, 0x9180_4100);
            call5(
                W145_FN_8006D090,
                (this + 0x90C + index * 0xF0) as u32,
                this as u32,
                0,
                0,
                record as u32,
            );
            index += 1;
            y -= step;
        }
    } else if side == 2 {
        let mut y = radius;
        let mut index = 0usize;
        while index < 15 {
            let x = w145_call_ffu_f32(
                crate::platform::rel(W145_FN_80AAF2B0),
                read_f32(crate::platform::rel(W145_F32_80B2F998)),
                y,
                this as u32,
            );
            let record = this + 0x171C + index * 0xC;
            platform::write_u32(
                record + 4,
                w145_q12((read_f32(this + 0x8CC) + y) - read_f32(crate::platform::rel(W145_F32_80B2F9A4))),
            );
            platform::write_u32(record + 8, w145_q12(read_f32(this + 0x8D0) - x));
            platform::write_u32(record, 0x9180_4100);
            call5(
                W145_FN_8006D090,
                (this + 0x90C + index * 0xF0) as u32,
                this as u32,
                record as u32,
                0,
                0,
            );
            index += 1;
            y -= step;
        }

        let tail = read_f32(crate::platform::rel(W145_F32_80B2F998)) + read_f32(this + 0x8CC);
        platform::write_u32(this + 0x17D0, 0x9180_4100);
        platform::write_u32(this + 0x17D8, w145_q12(read_f32(this + 0x8D0)));
        platform::write_u32(
            this + 0x17D4,
            w145_q12(tail - read_f32(crate::platform::rel(W145_F32_80B2F9A8))),
        );
        call5(
            W145_FN_8006D090,
            (this + 0x1EC) as u32,
            this as u32,
            (this + 0x17D0) as u32,
            0,
            0,
        );
    } else {
        let mut y = radius;
        let mut index = 0usize;
        while index < 15 {
            let x = w145_call_ffu_f32(
                crate::platform::rel(W145_FN_80AAF2B0),
                read_f32(crate::platform::rel(W145_F32_80B2F998)),
                y,
                this as u32,
            );
            let record = this + 0x171C + index * 0xC;
            platform::write_u32(
                record + 4,
                w145_q12(read_f32(crate::platform::rel(W145_F32_80B2F9A8)) + (read_f32(this + 0x8CC) + y)),
            );
            platform::write_u32(record + 8, w145_q12(read_f32(this + 0x8D0) + x));
            platform::write_u32(record, 0x9180_4100);
            call5(
                W145_FN_8006D090,
                (this + 0x90C + index * 0xF0) as u32,
                this as u32,
                0,
                record as u32,
                0,
            );
            index += 1;
            y -= step;
        }

        platform::write_u32(this + 0x17D0, 0x9180_4100);
        platform::write_u32(this + 0x17D8, w145_q12(read_f32(this + 0x8D0)));
        platform::write_u32(
            this + 0x17D4,
            w145_q12(
                read_f32(crate::platform::rel(W145_F32_80B2F9A8))
                    + read_f32(crate::platform::rel(W145_F32_80B2F9A0))
                    + read_f32(crate::platform::rel(W145_F32_80B2F998))
                    + read_f32(this + 0x8CC),
            ),
        );
        call5(
            W145_FN_8006D090,
            (this + 0x1EC) as u32,
            this as u32,
            0,
            (this + 0x17D0) as u32,
            0,
        );
    }

    write_f32(this + 0x318, read_f32(crate::platform::rel(W145_F32_80B2F9AC)));
    write_f32(this + 0x31C, read_f32(crate::platform::rel(W145_F32_80B2F9AC)));
    let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_CLIP_80B74F50));
    1
}

// --- 134c.5 `0x80AAFCB0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80aafcb0` at `0x80AAFCB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aafcb0_FUN_80aafcb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80aafcb0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 134c.6 `0x80AAFCE0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80aafce0` at `0x80AAFCE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aafce0_FUN_80aafce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80aafce0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 134c.7 `0x80AAF2B0` squared-radius helper -------------------------------

/// Returns `(a^2 - b^2) * sqrt(a^2 - b^2)` when that difference is positive.
///
/// When `b` is zero the first argument is returned unchanged. Otherwise the
/// difference `a*a - b*b` is formed in single precision; a non-positive
/// difference yields `0.0` and a positive one is multiplied by its own square
/// root. The body is exported from this REL but is only reached from other
/// modules.
///
/// # Original
/// - Ghidra: `FUN_80aaf2b0` at `0x80AAF2B0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaf2b0_FUN_80aaf2b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: first squared radius.
/// - `b`: second squared radius.
///
/// # Returns
/// The scaled difference, `0.0`, or `a` when `b` is zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointers are touched.
///
/// # Confidence
/// medium - all loads, compares and the multiply are literal; the identity of
/// `0x80237BA0` as the square-root helper is inferred from this call site.
pub unsafe fn fn_80aaf2b0(a: f32, b: f32) -> f32 {
    let zero = read_f32(crate::platform::rel(W152_F32_80B2F994));
    if b == zero {
        return a;
    }
    let difference = (a * a) - (b * b);
    if difference > zero {
        let root = call1_f64_ret_f64(W152_FN_80237BA0, difference as f64);
        (difference as f64 * root) as f32
    } else {
        zero
    }
}
