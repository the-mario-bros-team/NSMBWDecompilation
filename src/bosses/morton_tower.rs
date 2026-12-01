//! `daEnBossMorton_c`: 5 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Bounce/phase runner, Morton-range variant with a different facing flip.
///
/// The body matches [`fn_80c198b0`] state for state, with three differences:
/// the bounce constant is `0x80C58B00`, the played id is `0x512`, the child
/// helper is `0x80C43D10`, and the final action string is `0x80C70604`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c44770`, address `0x80C44770`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44770_FUN_80c44770.c`.
///
/// # Arguments
/// * `actor` - actor with the shared action layout.
///
/// # Side effects
/// Field/physics updates, a facing flip, two speed negations, a heading
/// increment and an action dispatch.
///
/// # Safety
/// `actor` must be a live actor with its vtable and animation controller.
///
/// # Confidence
/// medium - the stores and branches are exact; the Morton-range attribution
/// comes from the neighbouring registrar, and the remaining callee roles are
/// inferred from the sibling above.
pub unsafe fn fn_80c44770(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_8B00)));
    }

    let contact = platform::call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
    if contact != 0 {
        platform::call1(0x800A_AF80, actor as u32);
        vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x512, 0);
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
        platform::write_f32(actor + 0xE8, -platform::read_f32(actor + 0xE8));
        platform::write_f32(actor + 0xF4, -platform::read_f32(actor + 0xF4));
    }

    vcall1(actor + 0x60, 0x544, actor as u32);
    platform::call2(crate::platform::rel(0x80C4_3D10), actor as u32, u32::from(contact != 0));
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
            vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C7_0604));
        }
        _ => {}
    }
}

/// State entry that binds `jump_quake_ed`, rings the quake and starts the
/// `0x4B5` controller clip.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44570`, address `0x80C44570`, size 212 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44570_FUN_80c44570.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, controller
///   `+0x544` and timer `+0x500`.
///
/// # Side effects
/// Binds `jump_quake_ed` (`0x80C68944`) with blend `0x80C58B00` and rate
/// `0x80C58AFC`, zeroes the three speeds from `0x80C58B00`, sends sound event
/// `0x800D8C60(..., 0, 1, 0, 0)`, runs [`fn_80c43860`] to relay the quake,
/// plays controller clip `0x4B5` and writes timer `0x3C`.
///
/// # Safety
/// The model, animation, controller and audio object must be valid.
///
/// # Confidence
/// high - the clip, effect call, relay call and timer are literal.
pub unsafe fn fn_80c44570(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_8944), // observed: "jump_quake_ed"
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
        platform::read_f32(crate::platform::rel(0x80C5_8B00)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + 0x644) as u32,
    );

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8B00));
    platform::write_u32(actor + 0xE8, speed);
    platform::write_u32(actor + 0xEC, speed);
    platform::write_u32(actor + 0xF0, speed);

    platform::call5(
        0x800D_8C60,
        platform::read_u32(0x8042_A008),
        0,
        1,
        0,
        0,
    );
    fn_80c43860(actor);
    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x4B5, 0);
    platform::write_u16(actor + 0x500, 0x3C);
}

/// Binds `demo_escapeA1` to both animation objects with a 4-frame blend.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44c30`, address `0x80C44C30`, size 260 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44c30_FUN_80c44c30.c`.
///
/// # Arguments
/// * `actor` - actor with name source `+0x600`, model `+0x604`, primary
///   animation `+0x644`, secondary handle `+0x6A8` and animation `+0x6AC`.
///
/// # Side effects
/// The blend is `int_to_double(4)` against the bias at `0x80C58B20`; the clip
/// is `demo_escapeA1` (`0x80C6895C`). The second lookup stores its handle at
/// `+0x6A8`, binds `+0x6AC` with blend `0x80C58B00` and applies rate
/// `0x80C58AFC`.
///
/// # Safety
/// Both animation objects and the name source must be valid.
///
/// # Confidence
/// high - the constant 4, the two bind chains and both rates are literal.
pub unsafe fn fn_80c44c30(actor: usize) {
    let blend = int_to_double(4, read_f64(crate::platform::rel(0x80C5_8B20))) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_895C), // observed: "demo_escapeA1"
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
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_895C),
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
        platform::read_f32(crate::platform::rel(0x80C5_8B00)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );
}

/// Normalizes the actor to the side of its ground contact and starts a short
/// recovery.
///
/// The side comes from `0x80096240(actor, actor + 0xAC)`; the `+0xF4` value is
/// the `f32` at `0x80C58A38 + side * 4` (`4.0` or `-4.0`), and the `+0x11C`
/// rate is `0.3` (`0x80C58B50`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c446f0`, address `0x80C446F0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c446f0_FUN_80c446f0.c`.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC`, side byte `+0x348`, flags `+0x120`
///   and the timer `+0x360`.
///
/// # Side effects
/// Writes `+0x348`, clears bit `0x200` of `+0x120`, sets the `+0x500` timer to
/// `200`, and stores `+0x11C`, `+0xF4` and `+0x360 = 1`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the side call, the two-entry table, the mask and all stores are
/// literal.
pub unsafe fn fn_80c446f0(actor: usize) {
    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    let rate = platform::read_u32(crate::platform::rel(0x80C5_8B50)); // 0.3
    let entry = platform::read_u32(crate::platform::rel(0x80C5_8A38) + side as usize * 4); // +4.0 / -4.0

    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(actor as usize).set_flags_120(crate::game::layouts::DBaseActor::at(actor as usize).flags_120() & 0xFFFF_FDFF);
    platform::write_u16(actor + 0x500, 200);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(rate));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(entry));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Chooses one of two aim heights and forwards it to the clamp.
///
/// `0x800AB9F0` runs first. The elevation starts at `30.0` (0x80C58B38); when
/// the object stored at `+0x5F8` reports nonzero through vtable slot `+0x14`,
/// the elevation becomes `45.0` (0x80C58B3C). The chosen value is handed to
/// [`fn_80c43b20`] with `this`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44110`, address `0x80C44110`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44110_FUN_80c44110.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x5F8` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One vtable predicate call, `0x800AB9F0` and one [`fn_80c43b20`] call.
///
/// # Safety
/// The object at `+0x5F8` must be live and expose vtable slot `+0x14`.
///
/// # Confidence
/// medium - both constants and the predicate are literal; the export's GQR
/// preamble is noise and the predicate's role is unknown.
pub unsafe fn fn_80c44110(this: usize) {
    platform::call1(0x800A_B9F0, this as u32);

    let mut elevation = platform::read_f32(crate::platform::rel(0x80C5_8B38)); // observed: 30.0
    let probe = vcall0(platform::read_u32(this + 0x5F8) as usize, 0x14);
    if probe != 0 {
        elevation = platform::read_f32(crate::platform::rel(0x80C5_8B3C)); // observed: 45.0
    }
    fn_80c43b20(elevation, this);
}
