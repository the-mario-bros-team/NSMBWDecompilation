//! `daEnBossCastleMorton_c`: 18 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Action handlers at 0x80C10610 and 0x80C14390
// ---------------------------------------------------------------------------
//
// `// inferred:` both addresses sit in the 0x80C10xxx range between the Castle
// Morton registrar `0x80C10BD0` and the Castle Roy registrar `0x80C146B0`.
// The export contains no boss-name string for either function, so the docs
// describe the mechanics and do not assign a boss.

/// Six-state action runner in the `0x80C10xxx` range.
///
/// The scales at `+0x664` of the six objects at `+0xEA0..+0xEB4` are shrunk
/// every frame by `0x807CCD2C` (unsigned-byte conversion through the
/// `0x43300000` idiom, bias `0x80C576E8`).
///
/// State 1 plays the entry helper `0x80C0EBF0`, polls class slot `+0x4C4` and
/// `0x800AA620`, and advances to state 2 when both the clip and the poll
/// succeed. State 2 runs model/physics updates, class slot `+0x52C` and
/// `0x800AA150`/`0x800AA620(0x400)`, then advances when `+0xEC` crosses
/// `0x80C57690` downward. State 3 spins the heading at `+0x100` by `0x1990`
/// per frame and waits on `+0x500`. State 4 waits again, then state 5 falls
/// until the floor test at `+0x1EC`, applies `0x80C57690`, calls the two
/// `0x80C43E90/0x80C43EF0` helpers, plays id `0x50A`, and enters state 6,
/// which loops the entry helper.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c10610`, address `0x80C10610`, size 872 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c10610_FUN_80c10610.c`.
///
/// # Arguments
/// * `actor` - actor with the six phase objects at `+0xEA0..+0xEB4`.
///
/// # Side effects
/// Six byte scales per frame plus state-dependent model, animation and
/// heading writes.
///
/// # Safety
/// The six phase pointers and the actor's model/animation objects must be
/// initialized.
///
/// # Confidence
/// medium - all states, stores and branch conditions are exact; the GQR
/// preamble is decompiler noise and `0x80C0EBF0` remains untranslated (the two
/// impact effects `0x80C43E90`/`0x80C43EF0` are translated in wave 5).
pub unsafe fn fn_80c10610(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_CD2C));
    for offset in [0xEA0usize, 0xEA4, 0xEA8, 0xEAC, 0xEB0, 0xEB4] {
        let object = platform::read_u32(actor + offset) as usize;
        let current = platform::read_u8(object + 0x664);
        let converted = u32_to_f64(current as u32, crate::platform::rel(0x80C5_76E8));
        platform::write_u8(object + 0x664, ((converted as f32) * scale) as i32 as u8);
    }

    match crate::game::layouts::DActor::at(actor as usize).action_state() as i32 {
        1 => {
            platform::call1(crate::platform::rel(0x80C0_EBF0), actor as u32);

            let selector = vcall1(actor + 0x60, 0x4C4, actor as u32) as u16 as i16;
            let contact = platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);
            let finished = platform::call1(0x8016_9020, (actor + 0x644) as u32);
            if finished != 0 && contact != 0 {
                vcall1(actor + 0x60, 0x3B4, actor as u32);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
            }
        }
        2 => {
            vcall0(actor + 0x604, 0x1C);
            let before = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();

            platform::call1(0x8006_CDE0, actor as u32);
            platform::call1(0x8009_55F0, actor as u32);
            vcall1(actor + 0x60, 0x52C, actor as u32);
            platform::call1(0x800A_A150, actor as u32);
            platform::call2(0x800A_A620, actor as u32, 0x400);

            let threshold = platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64;
            if threshold < before as f64
                && (crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64) <= threshold
            {
                vcall1(actor + 0x60, 0x5E4, actor as u32);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(3);
            }
        }
        3 => {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x1990)) as i16);
            if platform::read_u16(actor + 0x500) == 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
                vcall1(actor + 0x60, 0x5F0, actor as u32);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(4);
            }
        }
        4 => {
            if platform::read_u16(actor + 0x500) == 0 {
                vcall1(actor + 0x60, 0x5FC, actor as u32);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(5);
            }
        }
        5 => {
            vcall0(actor + 0x604, 0x1C);
            platform::call1(0x8006_CDE0, actor as u32);
            platform::call1(0x8009_55F0, actor as u32);
            platform::call1(crate::platform::rel(0x80C4_3E90), actor as u32);

            if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7690)));
                platform::call1(crate::platform::rel(0x80C4_3EF0), actor as u32);
                vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x50A, 0);
                vcall1(actor + 0x60, 0x608, actor as u32);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(6);
            }
        }
        6 => {
            platform::call1(crate::platform::rel(0x80C0_EBF0), actor as u32);
        }
        _ => {}
    }
}

/// Contact/bounce handler for the Morton-family action: ground reaction,
/// facing flip, per-frame heading advance and a boundary-triggered action
/// switch.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0f660`, address `0x80C0F660`, size 464 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f660_FUN_80c0f660.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the collision probe at
///   `+0x1EC`, the animation controller at `+0x544`, the facing byte at
///   `+0x348`, the heading at `+0x102` and the heading adder at `+0xAC0`.
///
/// # Side effects
/// Clears or arms `+0xED9` on ground contact; on a hit (`0x8006FA40`) it plays
/// clip `0x512`, flips `+0x348`, negates the horizontal speeds `+0xE8/+0xF4`,
/// then calls [`fn_80c43d10`] with `1`. It always advances `+0x102` and, when
/// the `+0x500` timer is zero and the actor's x lies between the two side
/// objects `+0xEA0`/`+0xEB4`, moves to state 2, which dispatches the action at
/// `0x80C70604`.
///
/// # Safety
/// The `+0x1EC` probe, class slots and the two side objects must be valid.
///
/// # Confidence
/// medium - control flow, offsets and constants are exact; several vtable
/// slots and the `0x80C70604` action are inferred from position.
pub unsafe fn fn_80c0f660(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) == 0 {
        platform::write_u8(actor + 0xED9, 0);
    } else {
        if platform::read_u8(actor + 0xED9) == 0 {
            vcall1(actor + 0x60, 0x564, actor as u32);
            vcall1(actor + 0x60, 0x534, actor as u32);
        }
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_7690)));
        platform::write_u8(actor + 0xED9, 1);
    }

    let hit = platform::call2(0x8006_FA40, (actor + 0x1EC) as u32, 0);
    if hit != 0 {
        platform::call1(0x800A_AF80, actor as u32);
        vcall2(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x512);
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
        platform::write_f32(actor + 0xE8, -platform::read_f32(actor + 0xE8));
        platform::write_f32(actor + 0xF4, -platform::read_f32(actor + 0xF4));
    }
    vcall1(actor + 0x60, 0x544, actor as u32);
    fn_80c43d10(actor, (hit != 0) as i32);
    vcall1(actor + 0x60, 0x570, actor as u32);
    platform::write_u16(
        actor + 0x102,
        platform::read_u16(actor + 0x102).wrapping_add(platform::read_u16(actor + 0xAC0)),
    );

    let state = platform::read_i32(actor + 0x360);
    if state == 1 {
        if read_i16(actor + 0x500) == 0
            && platform::read_f32(platform::read_u32(actor + 0xEA0) as usize + 0xAC)
                < platform::read_f32(actor + 0xAC)
            && platform::read_f32(actor + 0xAC)
                < platform::read_f32(platform::read_u32(actor + 0xEB4) as usize + 0xAC)
        {
            platform::write_u32(actor + 0x360, 2);
        }
    } else if state == 2 {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C7_0604));
    }
}

/// Binds the `damage` clip to both the main model and the damage animation
/// object, resets the speeds and heading, and enters state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0f830`, address `0x80C0F830`, size 276 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f830_FUN_80c0f830.c`.
///
/// # Arguments
/// * `actor` - actor with the animation name source at `+0x600`, the model at
///   `+0x604`, the animation at `+0x644` and the class vtable at `+0x60`.
///
/// # Side effects
/// Looks up and binds the clip named at `0x80C5C644` (`damage`), sets blend
/// and rate from `0x80C57690`/`0x80C5768C`, clears `+0x432`, zeros `+0xE8`,
/// `+0xF0` and `+0xB4` (from `0x80C57690`/`0x80C576DC`), stores the side from
/// `0x80096240` at `+0x348`, writes `+0x794 = 1`, and sets `+0x102` to the
/// product of `0x8042C1A0[side]` and the `+0x520` slot result. Ends in state 1.
///
/// # Safety
/// The model/animation objects and the class slots must be valid.
///
/// # Confidence
/// high - the clip name, call order and every store are literal; `0x8042C1A0`
/// is a signed-byte side table.
pub unsafe fn fn_80c0f830(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_C644));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_768C)) as f64,
        (actor + 0x644) as u32,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);

    let speed = platform::read_u32(crate::platform::rel(0x80C5_7690));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_76D8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));

    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_76DC))));

    let scale = vcall1(actor + 0x60, 0x520, actor as u32) as i16;
    let direction = platform::read_u8(0x8042_C1A0 + side as usize) as i8;
    platform::write_u32(actor + 0x794, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((direction as i32 * scale as i32) as i16 as u16) as i16);
    vcall1(actor + 0x60, 0x598, actor as u32);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// State entry that copies a `f64` virtual result into the vertical
/// acceleration field and switches to state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c10570`, address `0x80C10570`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c10570_FUN_80c10570.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60` and the acceleration
///   field at `+0x114`.
///
/// # Side effects
/// Calls slot `+0x4B4` (no arguments, `f64` result), truncates it to `f32` at
/// `+0x114`, calls slot `+0x3A8` with the actor, and writes state 1.
///
/// # Safety
/// Both vtable slots must be valid code.
///
/// # Confidence
/// high - the slot offsets and the conversion are literal.
pub unsafe fn fn_80c10570(actor: usize) {
    let gravity = vcall_f64_ret(actor + 0x60, 0x4B4);
    platform::write_f32(actor + 0x114, gravity as f32);
    vcall1(actor + 0x60, 0x3A8, actor as u32);
    platform::write_u32(actor + 0x360, 1);
}

/// Initializes the second boss object and its phase effect.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e380`, address `0x80C0E380`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e380_FUN_80c0e380.c`.
///
/// # Arguments
/// * `actor` - already-allocated object.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Writes vtables `0x80C68FE8` and `0x80C5C650`, the back-pointer `+0xE78`,
/// initializes the sub-object at `+0xEE0` with `0x802D7AA0`, and zeroes
/// `+0xEA0..+0xEB4` and `+0xFF4..+0x1004`.
///
/// # Safety
/// `actor` must point to writable storage of at least `0x1008` bytes.
///
/// # Confidence
/// high - every store is literal; the vtable roles are inferred.
pub unsafe fn fn_80c0e380(actor: usize) -> usize {
    platform::call1(0x800A_88A0, actor as u32);
    platform::write_u32(actor + 0xE74, crate::platform::rel(0x80C6_8FE8));
    platform::write_u32(actor + 0xE78, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x80C5_C650));
    platform::call1(0x802D_7AA0, (actor + 0xEE0) as u32);
    platform::write_u32(actor + 0xFF4, 0);
    platform::write_u32(actor + 0xFF8, 0);
    platform::write_u8(actor + 0xFFC, 0);
    platform::write_u8(actor + 0xFFD, 0);
    platform::write_u32(actor + 0x1000, 0);
    platform::write_u32(actor + 0x1004, 0);
    platform::write_u32(actor + 0xEE0, 0x8031_0ED8);
    platform::write_u32(actor + 0xEA0, 0);
    platform::write_u32(actor + 0xEA4, 0);
    platform::write_u32(actor + 0xEA8, 0);
    platform::write_u32(actor + 0xEAC, 0);
    platform::write_u32(actor + 0xEB0, 0);
    platform::write_u32(actor + 0xEB4, 0);
    actor
}

/// Builds the six phase objects and links them into a forward/backward chain.
///
/// Six effects of id `0x10E` are placed along x starting at
/// `0x80C57654 + (+0xEC4 - 0x80C57650)`, spaced by `0x80C57660`, at y
/// `0x80C57658 + +0xEC8` and z `0x80C5765C`. The same start offset is stored
/// at `+0xED0`, and the six handles are written to `+0xEA0..+0xEB4`. The link
/// pass writes the previous pointer at `+0x66C` and the next pointer at
/// `+0x668` of each object. The function returns 1 when all six spawns
/// succeeded.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e4c0`, address `0x80C0E4C0`, size 388 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e4c0_FUN_80c0e4c0.c`.
///
/// # Arguments
/// * `actor` - owner of the phase array `+0xEA0..+0xEB4`.
///
/// # Returns
/// `1` when every effect factory call returned a non-null handle, otherwise 0.
///
/// # Side effects
/// Writes six handles, the spacing field `+0xED0`, and the `+0x668/+0x66C`
/// links of each phase object.
///
/// # Safety
/// `actor+0xEC4` must be live; the effect factory must accept the five-argument
/// form.
///
/// # Confidence
/// high - the spawn loop and both link passes are copied literally; the GQR
/// scaling preamble is decompiler noise and is documented, not translated.
pub unsafe fn fn_80c0e4c0(actor: usize) -> u32 {
    let z = platform::read_f32(crate::platform::rel(0x80C5_765C));
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x80C5_7654))
            + (platform::read_f32(actor + 0xEC4) - platform::read_f32(crate::platform::rel(0x80C5_7650))),
        platform::read_f32(crate::platform::rel(0x80C5_7658)) + platform::read_f32(actor + 0xEC8),
        z,
    ]);
    platform::write_f32(
        actor + 0xED0,
        platform::read_f32(actor + 0xEC4) - platform::read_f32(crate::platform::rel(0x80C5_7650)),
    );

    let step = platform::read_f32(crate::platform::rel(0x80C5_7660)) as f64;
    let mut ok = 1u32;
    let mut index = 0usize;
    while index < 6 {
        let effect = platform::call5(0x8006_4610, 0x10E, 0, position.as_mut_ptr() as u32, 0, 0);
        platform::write_u32(actor + 0xEA0 + index * 4, effect);
        if effect == 0 {
            ok = 0;
        }
        position[0] = (position[0] as f64 + step) as f32;
        index += 1;
    }

    let mut cursor = actor;
    let mut group = 0i32;
    while group < 6 {
        let first = platform::read_u32(cursor + 0xEA0) as usize;
        let second = platform::read_u32(cursor + 0xEA4) as usize;
        let third = platform::read_u32(cursor + 0xEA8) as usize;
        if group > 0 {
            platform::write_u32(first + 0x66C, platform::read_u32(cursor + 0xE9C));
        }
        if group + 1 < 6 {
            platform::write_u32(first + 0x668, platform::read_u32(cursor + 0xEA4));
        }
        if group > -1 {
            platform::write_u32(second + 0x66C, platform::read_u32(cursor + 0xEA0));
        }
        if group + 2 < 6 {
            platform::write_u32(second + 0x668, platform::read_u32(cursor + 0xEA8));
        }
        if group + 1 > -1 {
            platform::write_u32(third + 0x66C, platform::read_u32(cursor + 0xEA4));
        }
        if group + 3 < 6 {
            platform::write_u32(third + 0x668, platform::read_u32(cursor + 0xEAC));
        }
        cursor += 0xC;
        group += 3;
    }
    ok
}

/// Releases an object when the caller asks for it.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e420`, address `0x80C0E420`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e420_FUN_80c0e420.c`.
///
/// # Arguments
/// * `this` - object to release, or null.
/// * `free_it` - positive means "release".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls the allocator release `0x802B9280` when both conditions hold.
///
/// # Safety
/// `this` must be null or an allocation from the matching allocator.
///
/// # Confidence
/// medium - the guard is literal; the export prints the release call without
/// its receiver, reconstructed as `this`.
pub unsafe fn fn_80c0e420(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destroys an object: base teardown and optional release.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e460`, address `0x80C0E460`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e460_FUN_80c0e460.c`.
///
/// # Arguments
/// * `this` - object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A8B10(this, 0)` and optionally `0x80162920(this)`.
///
/// # Safety
/// `this` must be null or a live object with a compatible destructor.
///
/// # Confidence
/// high - both calls and the comma-operator order are literal.
pub unsafe fn fn_80c0e460(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Spawns the `Wm_ob_witchcraft` effect through the `+0xEE0` controller.
///
/// The position is `(+0xEC4, +0xEC8 + 0x80C5762C, 0x80C57684)`. Controller
/// slot `+0xA0` receives the name, slot `+0x74` the three scale words
/// `0x80C57688/0x80C57680/0x80C5768C`, and slot `+0x2C` the blend value
/// `0x80C57630`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e7b0`, address `0x80C0E7B0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e7b0_FUN_80c0e7b0.c`.
///
/// # Arguments
/// * `actor` - owner of the effect controller at `+0xEE0`.
///
/// # Side effects
/// Spawns and configures the effect.
///
/// # Safety
/// `actor+0xEE0` must be a live effect controller.
///
/// # Confidence
/// high - mirrors [`fn_80c0b520`] with the position and scale table printed
/// by the export.
pub unsafe fn fn_80c0e7b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xEC4),
        (platform::read_f32(actor + 0xEC8) + platform::read_f32(crate::platform::rel(0x80C5_762C))).to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_7684)),
    ]);
    vcall6(
        actor + 0xEE0,
        0xA0,
        (actor + 0xEE0) as u32,
        crate::platform::rel(0x80C5_C614), // s_Wm_ob_witchcraft
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x80C5_7688)),
        platform::read_u32(crate::platform::rel(0x80C5_7680)),
        platform::read_u32(crate::platform::rel(0x80C5_768C)),
    ]);
    vcall4(
        actor + 0xEE0,
        0x74,
        (actor + 0xEE0) as u32,
        scale.as_mut_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + 0xEE0,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_7630)) as f64,
        (actor + 0xEE0) as u32,
        3,
    );
}

/// Per-frame controller step and countdown.
///
/// Slot `+0x10` of the sub-object at `+0x394` is called every frame. When the
/// signed counter at `+0xE7C` is positive it is decremented; reaching zero
/// calls `0x80C43900(actor)`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e890`, address `0x80C0E890`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e890_FUN_80c0e890.c`.
///
/// # Arguments
/// * `actor` - owner of the sub-object and counter.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One virtual call and the `+0xE7C` counter write.
///
/// # Safety
/// `actor+0x394` must hold a valid vtable.
///
/// # Confidence
/// high - the call, the signed guard and the store order are literal.
pub unsafe fn fn_80c0e890(actor: usize) -> u32 {
    vcall1(actor + 0x394, 0x10, (actor + 0x394) as u32);
    if platform::read_i32(actor + 0xE7C) > 0 {
        let left = platform::read_i32(actor + 0xE7C) - 1;
        platform::write_i32(actor + 0xE7C, left);
        if left == 0 {
            platform::call1(crate::platform::rel(0x80C4_3900), actor as u32);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// Wave 14 - clip-entry handlers, damage response and aim helpers
// ---------------------------------------------------------------------------
//
// This section continues the per-boss action library. Most entries are the
// "state entry" half of an actor state machine: they bind one named clip to
// the primary animation object (and sometimes a second clip to the secondary
// animation object), set the blend and rate, then write the speed, facing and
// state fields that the matching per-frame handler consumes. Two per-frame
// handlers, one collision/damage response, one four-slot aim/travel update and
// one four-slot damage relay are included.
//
// Every address is a synthetic analysis address under the canonical base
// `0x80C00000` (see the module header), not a runtime address. Data words in
// the `0x80C5xxxx`/`0x80C6xxxx` ranges are read at their original addresses;
// their numeric values are only quoted where the analysis image was inspected.

/// Per-frame handler that steps the model and lands the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0ebf0`, address `0x80C0EBF0`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ebf0_FUN_80c0ebf0.c`.
///
/// # Arguments
/// * `actor` - actor with the model object at `+0x604`, the ground-probe box
///   at `+0x1EC` and the vertical speed at `+0xEC`.
///
/// # Side effects
/// Steps the model through its own vtable slot `+0x1C`, runs `0x8006CDE0`
/// and `0x800955F0` on the actor, and, when `0x80072BC0(actor + 0x1EC)`
/// reports ground contact, copies the rest speed at `0x80C57690` (0.0 in this
/// image) into `+0xEC`.
///
/// # Safety
/// The model object must hold a valid vtable; the probe box must be readable.
///
/// # Confidence
/// high - the three calls, the probe guard and the single store are literal.
pub unsafe fn fn_80c0ebf0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7690))));
    }
}

/// State entry that binds the `jump_quake_ed` clip, wakes the neighbouring
/// slot actors and spawns the quake sound/effect.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0ee40`, address `0x80C0EE40`, size 372 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ee40_FUN_80c0ee40.c`.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x604`, the primary animation at
///   `+0x644`, the six-entry partner array at `+0xEA0`, the slot origin at
///   `+0xED0` and the timer at `+0x500`.
///
/// # Side effects
/// Binds `jump_quake_ed` (`0x80C5C634`), zeroes the three speed fields, sends
/// the sound event `0x574` through `0x80198C30`, writes timer `0xD2`, and uses
/// `0x80C0EB30` to pick a slot index from the x position. The selected slot
/// gets class notification `0x8082FCE0`; its immediate neighbours get
/// `0x8082FC20`.
///
/// # Safety
/// The model, animation, partner array and audio object must be valid.
///
/// # Confidence
/// high - every clip, constant, index calculation and notification is literal.
pub unsafe fn fn_80c0ee40(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C5_C634), // observed: "jump_quake_ed"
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
        platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_768C)) as f64,
        (actor + 0x644) as u32,
    );

    let rest = platform::read_u32(crate::platform::rel(0x80C5_7690));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));

    platform::call5(
        0x800D_8C60,
        platform::read_u32(0x8042_A008),
        0,
        1,
        0,
        0,
    );
    platform::write_u16(actor + 0x500, 0xD2);

    // `0x80C0EB30` returns the clamped slot index (an `int` in the export,
    // stored in a signed byte here by the original code).
    let slot = call_f64_1(
        crate::platform::rel(0x80C0_EB30),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64,
        actor as u32,
    ) as u8 as i8 as i32;

    let partner = platform::read_u32((actor as isize + slot as isize * 4 + 0xEA0) as usize) as usize;
    class_call2(partner, 0xD4, partner as u32, crate::platform::rel(0x8082_FCE0));
    if slot - 1 >= 0 {
        let previous = platform::read_u32(
            (actor as isize + (slot - 1) as isize * 4 + 0xEA0) as usize,
        ) as usize;
        class_call2(previous, 0xD4, previous as u32, crate::platform::rel(0x8082_FC20));
    }
    if slot + 1 < 6 {
        let next = platform::read_u32(
            (actor as isize + (slot + 1) as isize * 4 + 0xEA0) as usize,
        ) as usize;
        class_call2(next, 0xD4, next as u32, crate::platform::rel(0x8082_FC20));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    platform::call4(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x574,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Per-frame handler that advances the partner selector and bounces the actor
/// when it lands.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0f3d0`, address `0x80C0F3D0`, size 488 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f3d0_FUN_80c0f3d0.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the 16-bit selector at
///   `+0x102`, its per-frame delta at `+0xAC0`, the partner array at `+0xEA0`
///   and the ground-probe box at `+0x1EC`.
///
/// # Side effects
/// Clears `+0x104`, adds `+0xAC0` to `+0x102`, runs class slots `+0x570` and
/// `+0x544`, then `0x8006CDE0` and `0x800955F0`. It selects partner
/// `[slot + 1]` (wrapping 6 back to 4) and asks that partner's `+0x394`
/// controller object (slot `+0x28`) whether its animation name is one of
/// `0x8082FC20`, `0x8082FC60` or `0x8082FCA0`. On ground contact it runs
/// class slots `+0x564`/`+0x534`; if the vertical speed is below the rest
/// speed it rewrites `+0xEC` to `0x80C576D0` (1.5) or sends class
/// notification `0x80C6D7AC`.
///
/// # Safety
/// Every selected partner and controller object must be valid.
///
/// # Confidence
/// high - all three name tests, the wrap rule and the landing branch are
/// literal; the clip-name addresses are DOL data, not reconstructed names.
pub unsafe fn fn_80c0f3d0(actor: usize) {
    platform::write_u16(actor + 0x104, 0);
    platform::write_u16(
        actor + 0x102,
        platform::read_u16(actor + 0x102).wrapping_add(platform::read_u16(actor + 0xAC0)),
    );

    vcall1(actor + 0x60, 0x570, actor as u32);
    vcall1(actor + 0x60, 0x544, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let slot = call_f64_1(
        crate::platform::rel(0x80C0_EB30),
        platform::read_f32(actor + 0xAC) as f64,
        actor as u32,
    ) as u8 as i8 as i32;
    let mut index = slot + 1;
    if index == 6 {
        index = 4;
    }
    let entry =
        platform::read_u32((actor as isize + index as isize * 4 + 0xEA0) as usize) as usize;

    let mut probe = vcall0(entry + 0x394, 0x28) as usize;
    let mut first_pair = true;
    if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FC20)) == 0 {
        probe = vcall0(entry + 0x394, 0x28) as usize;
        if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FC60)) == 0 {
            first_pair = false;
        }
    }
    let mut second_pair = true;
    if !first_pair {
        probe = vcall0(entry + 0x394, 0x28) as usize;
        if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FCA0)) == 0 {
            second_pair = false;
        }
    }

    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        vcall1(actor + 0x60, 0x564, actor as u32);
        vcall1(actor + 0x60, 0x534, actor as u32);
        if platform::read_f32(actor + 0xEC) < platform::read_f32(crate::platform::rel(0x80C5_7690)) {
            if second_pair {
                platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_76D0)));
            } else {
                class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_D7AC));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 17 - state hooks, flag helpers, probes and phase selectors
// (0x80C0EB30..0x80C56B20)
// ---------------------------------------------------------------------------

/// Converts a world-space height into a clamped slot index.
///
/// `// inferred:` the `61.3333` divisor at `0x80C57660` and the integer result
/// match the slot lookup described at the call site in [`fn_80c0ee40`], where
/// the index selects one entry of the six-slot partner array at `+0xEA0`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0eb30`, address `0x80C0EB30`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0eb30_FUN_80c0eb30.c`.
///
/// # Arguments
/// * `height` - world-space height; the original receives it in `f1` as `f64`.
/// * `actor` - actor whose slot origin is the `f32` at `+0xED0`.
///
/// # Returns
/// The truncated value in `0..5`, or `0` below the origin.
///
/// # Side effects
/// None; the function only reads memory.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the double subtraction, the single-precision division and both clamp
/// bounds are literal.
pub unsafe fn fn_80c0eb30(height: f64, actor: usize) -> i32 {
    let step = platform::read_f32(crate::platform::rel(0x80C5_7660)); // 61.333332
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7690)); // 0.0
    let limit = platform::read_f32(crate::platform::rel(0x80C5_769C)); // 5.0

    let scaled = ((height - platform::read_f32(actor + 0xED0) as f64) as f32) / step;
    let clamped = if zero <= scaled {
        if limit < scaled {
            limit
        } else {
            scaled
        }
    } else {
        zero
    };
    clamped as i32
}

/// Counts acceleration steps until a running value crosses zero.
///
/// The start value is the `f32` at `+0x20` of the table at `+0x754`; each
/// iteration adds the actor acceleration `+0x114`. The loop is a `do/while`, so
/// the result is always at least one.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0eba0`, address `0x80C0EBA0`, size 80 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0eba0_FUN_80c0eba0.c`.
///
/// # Arguments
/// * `actor` - actor with the table pointer at `+0x754` and acceleration
///   `+0x114`.
///
/// # Returns
/// The number of additions performed.
///
/// # Side effects
/// None.
///
/// # Safety
/// The table at `+0x754` must be readable up to `+0x20`.
///
/// # Confidence
/// high - the accumulator, the step and the loop condition are literal.
pub unsafe fn fn_80c0eba0(actor: usize) -> i32 {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7690)); // 0.0
    let table = platform::read_u32(actor + 0x754) as usize;
    let mut value = platform::read_f32(table + 0x20);
    let acceleration = platform::read_f32(actor + 0x114);
    let mut steps = 0i32;

    loop {
        steps += 1;
        value += acceleration;
        if !(zero < value) {
            break;
        }
    }
    steps
}

/// Derives an edge flag from the `+0xED9` latch and then arms it.
///
/// `countLeadingZeros(*(byte *)(this + 0xED9)) >> 5` is `1` only when the
/// latch is zero, so `+0xED8` receives a one-shot "first edge" marker. The
/// helper `0x800AC0B0` runs between the store and the latch write.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0feb0`, address `0x80C0FEB0`, size 68 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0feb0_FUN_80c0feb0.c`.
///
/// # Arguments
/// * `this` - actor with the `+0xED8`/`+0xED9` edge pair.
///
/// # Side effects
/// Writes `+0xED8`, calls `0x800AC0B0`, writes `+0xED9 = 1`.
///
/// # Safety
/// `this + 0xED9` must be readable and writable.
///
/// # Confidence
/// medium - the bit expression and stores are exact; the export prints
/// `0x800AC0B0` without arguments, so its inputs are unknown.
pub unsafe fn fn_80c0feb0(this: usize) {
    let latch = platform::read_u8(this + 0xED9) as u32;
    platform::write_u8(this + 0xED8, (latch.leading_zeros() >> 5) as u8);
    platform::call1(0x800A_C0B0, this as u32);
    platform::write_u8(this + 0xED9, 1);
}

/// Runs the base effect teardown and releases the sub-object at `+0x148`.
///
/// This is the second variant of [`fn_80c05380`]: it uses the alternate
/// teardown `0x800AE500` and the alternate release `0x8008C330`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c102a0`, address `0x80C102A0`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c102a0_FUN_80c102a0.c`.
///
/// # Arguments
/// * `this` - owner of the embedded object at `+0x148`.
///
/// # Side effects
/// Two calls; the second releases the sub-object.
///
/// # Safety
/// `this + 0x148` must be a live embedded object.
///
/// # Confidence
/// high - both call targets and the offset are literal.
pub unsafe fn fn_80c102a0(this: usize) {
    platform::call0(0x800A_E500);
    platform::call1(0x8008_C330, (this + 0x148) as u32);
}

/// Runs a per-frame helper and dispatches the `+0x494` phase entry.
///
/// [`fn_80c0ebf0`] always runs first. Only when the `+0x500` halfword is zero
/// does the actor vtable slot `+0x494` receive the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c109a0`, address `0x80C109A0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c109a0_FUN_80c109a0.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x500` halfword and the vtable at `+0x60`.
///
/// # Side effects
/// One ordinary call and possibly one virtual call.
///
/// # Safety
/// The vtable at `+0x60` must be valid when `+0x500` is zero.
///
/// # Confidence
/// medium - the guard and slot are literal; the export drops the argument of
/// `0x80C0EBF0`, whose translated signature requires the actor.
pub unsafe fn fn_80c109a0(this: usize) {
    fn_80c0ebf0(this);
    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
        vcall1(this + 0x60, 0x494, this as u32);
    }
}
