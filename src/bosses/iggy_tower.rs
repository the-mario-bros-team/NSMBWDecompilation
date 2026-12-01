//! `daEnBossIggy_c`: 6 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Shared-shape phase runners (0x80C198B0, 0x80C44770)
// ---------------------------------------------------------------------------

/// Bounce/phase runner with a facing flip at `+0x348`.
///
/// Runs the field and physics helpers, applies the bounce constant
/// `0x80C57A1C` when the actor is airborne and the `+0x1EC` probe is clear,
/// and calls class slots `+0x564` and `+0x570`. When `0x8006FA40` reports a
/// contact, it plays id `0x561`, calls `0x800AAF80`, flips the facing byte,
/// negates the horizontal speeds at `+0xE8`/`+0xF4`, and forwards the contact
/// result to `0x80C18E40`. After another `+0x570` call the heading at `+0x102`
/// advances by `+0xAC0`. State 1 waits for `+0x500` to expire, state 2 sends
/// the action string at `0x80C6E17C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c198b0`, address `0x80C198B0`, size 408 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c198b0_FUN_80c198b0.c`.
///
/// # Arguments
/// * `actor` - boss actor with the shared action layout.
///
/// # Side effects
/// Field/physics updates, a facing flip, two speed negations, a heading
/// increment and an action dispatch.
///
/// # Safety
/// `actor` must be a live actor; the `+0x1EC` field and `+0x60` vtable are
/// dereferenced by the callees.
///
/// # Confidence
/// medium - the stores and branches are exact; the callee roles and the
/// `0x80C18E40` argument are inferred.
pub unsafe fn fn_80c198b0(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let probe_a = platform::call1(0x8007_0CB0, (actor + 0x1EC) as u32);
    let probe_b = platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    if probe_b != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_7A1C)));
        if probe_a == 0 {
            vcall1(actor + 0x60, 0x564, actor as u32);
        }
    }

    vcall1(actor + 0x60, 0x570, actor as u32);

    let contact = platform::call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
    if contact != 0 {
        vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x561, 0);
        platform::call1(0x800A_AF80, actor as u32);
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
        platform::write_f32(actor + 0xE8, -platform::read_f32(actor + 0xE8));
        platform::write_f32(actor + 0xF4, -platform::read_f32(actor + 0xF4));
    }

    vcall1(actor + 0x60, 0x544, actor as u32);
    platform::call2(crate::platform::rel(0x80C1_8E40), actor as u32, u32::from(contact != 0));
    vcall1(actor + 0x60, 0x570, actor as u32);

    platform::write_u16(
        actor + 0x102,
        platform::read_u16(actor + 0x102).wrapping_add(platform::read_u16(actor + 0xAC0)),
    );

    match platform::read_i32(actor + 0x360) {
        1 => {
            if platform::read_u16(actor + 0x500) == 0 {
                platform::write_u32(actor + 0x360, 2);
            }
        }
        2 => {
            vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_E17C));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Damage and damage_s entries (0x80C19F50..0x80C47E20)
// ---------------------------------------------------------------------------
//
// These functions react to a hit: they look up either the `damage` or the
// `damage_s` clip on the model at `+0x604`, bind it to the animation at
// `+0x644` (and sometimes to the secondary animation at `+0x6AC`/`+0x67C`),
// reset the hit flag at `+0x432`, re-derive the facing byte and re-write the
// facing-dependent heading. The clip names are the evidence; the animation
// object roles are inferred from the shared call sequence.

/// Binds the `damage` clip to the primary animation of an Iggy-family actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c19f50`, address `0x80C19F50`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c19f50_FUN_80c19f50.c`.
///
/// # Arguments
/// * `actor` - boss actor with the model at `+0x604` and animation at `+0x644`.
///
/// # Side effects
/// Binds `damage` (`0x80C5F1D0`) through `0x8023A0B0`/`0x801651F0`, sets the
/// blend values at `0x80169F80`/`0x801680E0`, clears `+0x432`, calls class
/// slots `+0x98`/`+0x598`, writes the motion triple `+0xE8..+0xF0`, the
/// facing byte `+0x348`, the heading `+0x102` and the `+0x794` flag.
///
/// # Safety
/// `actor` and its model/animation objects must be valid.
///
/// # Confidence
/// high - clip name, call sequence and every store are literal.
pub unsafe fn fn_80c19f50(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_F1D0))]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + 0x644) as u32,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);
    vcall1(actor + 0x60, 0x598, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A1C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A6C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A1C))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + facing as usize * 2)) as i16);
    platform::write_u32(actor + 0x794, 1);
}

/// Starts the effect slot's clip when the first effect name is present.
///
/// The name word is `*(int *)(+0x760) + 4`. `0x8023A0B0` is called with the
/// model context at `+0x600` only (the export prints one argument); the
/// result is bound to the animation at `+0x644`, and the two ground/speed
/// helpers receive the constants `0x80C57A1C`/`0x80C57A18`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c1a0d0`, address `0x80C1A0D0`, size 124 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a0d0_FUN_80c1a0d0.c`.
///
/// # Arguments
/// * `actor` - actor with the effect slot `+0x760`.
///
/// # Side effects
/// Binds one clip and calls `0x80169F80`, `0x801680E0`.
///
/// # Safety
/// The model and animation objects must be initialized.
///
/// # Confidence
/// medium - the branch and offsets are exact; the export prints a one-argument
/// `0x8023A0B0`, so the clip-name argument is missing from the evidence.
pub unsafe fn fn_80c1a0d0(actor: usize) {
    if platform::read_u32(platform::read_u32(actor + 0x760) as usize + 4) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + 0x644) as u32,
        );
    }
}

/// Plays the demo-escape transition and clears the velocity.
///
/// When the table word at `+0x754` is non-null the clip at its first word is
/// bound exactly as in [`fn_80c1a0d0`], using `0x80C57A24`/`0x80C57A18`.
/// Afterwards `+0xE8/+0xEC/+0xF0` are all set to `0x80C57A1C` and the facing
/// byte `+0x348` is cleared.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c1ad50`, address `0x80C1AD50`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1ad50_FUN_80c1ad50.c`.
///
/// # Arguments
/// * `actor` - actor with the animation table `+0x754`.
///
/// # Side effects
/// One clip bind, three velocity writes and the facing-byte clear.
///
/// # Safety
/// The model and animation objects must be initialized.
///
/// # Confidence
/// medium - the final stores are literal; the first `0x8023A0B0` call is
/// printed with one argument, like [`fn_80c1a0d0`].
pub unsafe fn fn_80c1ad50(actor: usize) {
    let table = platform::read_u32(actor + 0x754) as usize;
    if platform::read_u32(table) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A24)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + 0x644) as u32,
        );
    }

    let zero_velocity = platform::read_u32(crate::platform::rel(0x80C5_7A1C));
    platform::write_u32(actor + 0xE8, zero_velocity);
    platform::write_u32(actor + 0xEC, zero_velocity);
    platform::write_u32(actor + 0xF0, zero_velocity);
    platform::write_u8(actor + 0x348, 0);
}

/// Binds the demo clip and starts effect-controller clip `0x567`.
///
/// When the effect table's third word is non-null, `0x8023A0B0` fetches a clip
/// word from the model context, `0x801651F0` binds it to the animation, and the
/// two blend helpers receive the constants at `0x80C57A1C` (0.0) and
/// `0x80C57A18` (1.0). The controller call is unconditional.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1a330`, address `0x80C1A330`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a330_FUN_80c1a330.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760` and controller `+0x544`.
///
/// # Side effects
/// One clip bind, two blend calls and one controller call (clip `0x567`).
///
/// # Safety
/// The model and animation objects must be initialized; the effect table must
/// be non-null when its gate word is read.
///
/// # Confidence
/// high - the gate, the clip word and `0x567` are literal; `0x8023A0B0` is
/// printed with one argument in this export, like [`fn_80c1a0d0`].
pub unsafe fn fn_80c1a330(actor: usize) {
    let table = platform::read_u32(actor + 0x760) as usize;
    if platform::read_u32(table + 0x0C) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + 0x644) as u32,
        );
    }

    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x567, 0);
}

/// Binds `demo_escapeA1` to both animation objects of the `0x1238` actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1a650`, address `0x80C1A650`, size 264 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a650_FUN_80c1a650.c`.
///
/// # Arguments
/// * `actor` - the `0x1238`-byte actor: name source `+0x600`, model `+0x604`,
///   primary animation `+0x644`, secondary name handle `+0x6A8`, secondary
///   animation `+0x6AC` and vertical speed `+0xB4`.
///
/// # Side effects
/// Binds `demo_escapeA1` (`0x80C5F190`) to `+0x644` with a 30-frame blend
/// (`int_to_double(0x1E)` against the bias at `0x80C57A40`), then looks the
/// same name up again, stores the handle at `+0x6A8`, binds it to `+0x6AC`,
/// sets speed `0x80C57A80` (128.0) at `+0xB4`.
///
/// # Safety
/// Both animation objects and the name source must be valid.
///
/// # Confidence
/// high - the two bind chains, the integer-to-double blend and every store
/// are literal; the GQR/`ldexpf` preamble is decompiler bookkeeping and is not
/// translated.
pub unsafe fn fn_80c1a650(actor: usize) {
    let blend = int_to_double(0x1E, read_f64(crate::platform::rel(0x80C5_7A40))) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C5_F190), // observed: "demo_escapeA1"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        blend,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C5_F190),
    )]);
    platform::write_u32(actor + 0x6A8, secondary[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A80))));
}
