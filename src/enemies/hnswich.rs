//! `daEnHnswich_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Sets up the switch actor's physics block and resets the model variant.
///
/// When `+0x888` is armed, writes the vertical speed `-0.1875` at `+0x114`,
/// clears `+0xE8`/`+0xEC`, and binds the five-word block `0x80B2DD40` to the
/// `+0x1EC` physics object. For every variant but 4 it then calls
/// [`fn_80a77420`] with flag 0.
///
/// # Original
/// - Ghidra: `FUN_80a77ec0` at `0x80A77EC0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77ec0_FUN_80a77ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the arming word at `+0x888` and the variant at
///   `+0x88C`.
///
/// # Side effects
/// Writes `+0x114`, `+0xE8`, `+0xEC` and the physics block; may rebind the
/// variant animation.
///
/// # Safety
/// The `+0x1EC` physics object and the variant animation object must be valid.
///
/// # Confidence
/// high - every store and the guard are explicit; the `+0x114` role is
/// `// inferred:` as a vertical speed.
pub unsafe fn fn_80a77ec0(actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(DAT_80B2DD70));

    if platform::read_i32(actor + 0x888) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DDC4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
        call5(
            FN_8006D090,
            (actor + 0x1EC) as u32,
            actor as u32,
            crate::platform::rel(DAT_80B2DD40) as u32,
            0,
            0,
        );
    }

    if platform::read_i32(actor + 0x88C) != 4 {
        call2(crate::platform::rel(FN_80A77420), actor as u32, 0);
    }
}

/// Per-frame dispatcher over the variant word `+0x874`.
///
/// For the `_ko` variant (`+0x88C == 4`) it steps the `+0x5E8` holder first.
/// Variant 0 runs [`fn_80a77970`] and, when `+0x888` is armed, the base updates
/// plus the `+0xEC` clear. Variant 1 runs [`fn_80a779b0`]; other variants do
/// nothing.
///
/// # Original
/// - Ghidra: `FUN_80a77f50` at `0x80A77F50` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77f50_FUN_80a77f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x874` and the model variant at
///   `+0x88C`.
///
/// # Side effects
/// Up to three virtual calls and one write to `+0xEC`.
///
/// # Safety
/// The `+0x544`, `+0x5E8` and `+0x1EC` objects must be valid.
///
/// # Confidence
/// medium - the branch tree is explicit; the `+0x5E8` virtual call is printed
/// without arguments, so the actor offset is passed by inference.
pub unsafe fn fn_80a77f50(actor: usize) {
    if platform::read_i32(actor + 0x88C) == 4 {
        // inferred: the object at +0x5E8 is the receiver of vtable +0x14.
        let holder = platform::read_u32(actor + 0x5E8) as usize;
        call1(
            platform::read_u32(holder + 0x14) as usize,
            (actor + 0x5E8) as u32,
        );
    }

    let variant = platform::read_i32(actor + 0x874);
    if variant == 0 {
        fn_80a77970(actor);
        if platform::read_i32(actor + 0x888) != 0 {
            call1(FN_8006CDE0, actor as u32);
            call1(FN_800955F0, actor as u32);
            if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DD70))));
            }
        }
    } else if variant == 1 {
        fn_80a779b0(actor);
    }
}

/// Loads the switch model in two steps.
///
/// Mode `+0x864 == 0` builds the model from `Wm_ko_switch` (variant 4) or
/// `Wm_ob_switch` (every other variant) through the `+0x614` object's `+0xA0`
/// slot, passing the side flag as the third `i16` of a three-short parameter
/// block, then moves to mode 1. Mode 1 polls the `+0xB0` slot with the same
/// block and moves to mode 2 when it returns zero. Mode 2 does nothing.
///
/// The `local_10..local_c` and `local_18..local_14` triples in the export are
/// the two three-short blocks `{0, 0, side}`; the side value `0x8000` is
/// written only for variant 1.
///
/// # Original
/// - Ghidra: `FUN_80a78000` at `0x80A78000` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78000_FUN_80a78000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the mode at `+0x864`, the model object at `+0x614`
///   and the side/variant words at `+0x874`/`+0x88C`.
///
/// # Side effects
/// Creates or polls one model and writes `+0x864`.
///
/// # Safety
/// The `+0x614` object's vtable and the model names must be valid.
///
/// # Confidence
/// high - both modes and all six arguments are explicit; the mode word's
/// meaning is `// inferred:` from the two-step pattern.
pub unsafe fn fn_80a78000(actor: usize) {
    let mode = platform::read_i32(actor + 0x864);
    if mode == 2 {
        return;
    }

    let vtable = platform::read_u32(actor + 0x614) as usize;
    if mode == 0 {
        let mut params = crate::platform::GuestLocal::new( [0i16; 3]);
        if platform::read_i32(actor + 0x874) == 1 {
            params[2] = -0x8000;
        }
        let name = if platform::read_i32(actor + 0x88C) == 4 {
            crate::platform::rel(STR_WM_KO_SWITCH)
        } else {
            crate::platform::rel(STR_WM_OB_SWITCH)
        };
        call6(
            platform::read_u32(vtable + 0xA0) as usize,
            (actor + 0x614) as u32,
            name as u32,
            0,
            (actor + 0x850) as u32,
            params.as_ptr() as u32,
            0,
        );
        platform::write_i32(actor + 0x864, 1);
    } else if mode == 1 {
        let mut params = crate::platform::GuestLocal::new( [0i16; 3]);
        if platform::read_i32(actor + 0x874) == 1 {
            params[2] = -0x8000;
        }
        let ready = call4(
            platform::read_u32(vtable + 0xB0) as usize,
            (actor + 0x614) as u32,
            (actor + 0x850) as u32,
            params.as_ptr() as u32,
            0,
        );
        if ready == 0 {
            platform::write_i32(actor + 0x864, 2);
        }
    }
}

/// Emits the `Wm_en_burst_s` effect at the actor position.
///
/// The position is `(+0xAC, +0xB0, 5500.0)`; for variant 1 the y coordinate is
/// raised by `8.0` (`0x80B2DD74`). The scale argument is the null pointer, so
/// the effect uses its default size.
///
/// # Original
/// - Ghidra: `FUN_80a78140` at `0x80A78140` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78140_FUN_80a78140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the position at `+0xAC` and the variant at `+0x874`.
///
/// # Side effects
/// Spawns one effect.
///
/// # Safety
/// The effect manager must be initialised.
///
/// # Confidence
/// high - the position, the offset and the null scale are explicit.
pub unsafe fn fn_80a78140(actor: usize) {
    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    let mut y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
    if platform::read_i32(actor + 0x874) != 1 {
        y += read_f32(crate::platform::rel(DAT_80B2DD74));
    }
    let position = crate::platform::GuestLocal::new( [x, y.to_bits(), platform::read_u32(crate::platform::rel(DAT_80B2DDC8))]);
    call5(
        FN_8016C890,
        crate::platform::rel(STR_WM_EN_BURST_S) as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Burst handler: plays a variant sound, resets the mode, then schedules the
/// break effect.
///
/// Variant 4 requests sound `0x28B`; every other variant requests `0x28A`. Both
/// use the position at `+0xAC`. The untranslated sibling `0x80A77BB0` then
/// rewrites the `+0x72C` word from the variant, `+0x8A2` and `+0x864` are
/// cleared, and variants 3/4 schedule effect `6`/`7` through `0x800E20A0`
/// with the two offsets `0x8042CC88`/`0x8042CC8C` and the side byte `+0x8A8`.
///
/// # Original
/// - Ghidra: `FUN_80a78220` at `0x80A78220` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78220_FUN_80a78220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x88C` and the side byte at
///   `+0x8A8`.
///
/// # Side effects
/// One sound request, one untranslated state write, two word clears and one
/// effect schedule.
///
/// # Safety
/// The sound manager, the `+0x614` object and the effect manager must be valid.
///
/// # Confidence
/// high - every branch and argument is explicit; the two `0x8042CC88` words
/// are read as `f32` like the sibling wave-15 call site.
pub unsafe fn fn_80a78220(actor: usize) {
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);

    if platform::read_i32(actor + 0x88C) == 4 {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(FN_80198C30, sound, 0x28B, point.as_ptr() as u32, 0);
    } else {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(FN_80198C30, sound, 0x28A, point.as_ptr() as u32, 0);
    }

    call1(crate::platform::rel(FN_80A77BB0), actor as u32);
    platform::write_u16(actor + 0x8A2, 0);
    platform::write_i32(actor + 0x864, 0);

    let variant = platform::read_i32(actor + 0x88C);
    if variant == 3 {
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            6,
            (platform::read_u8(actor + 0x8A8) as i8 as i32) as u32,
        );
    } else if variant == 4 {
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            7,
            (platform::read_u8(actor + 0x8A8) as i8 as i32) as u32,
        );
    }
}

/// Variant step: ends the animation and switches state.
///
/// Runs [`fn_80a779e0`] and [`fn_80a77e60`], then, once the `+0x500` timer is
/// zero and the clip has finished, either enters `DESC_80B72FE8` (variants 3
/// and 4) or retires the actor with `0x80064D10(actor, 1)` when `+0x878` is
/// zero, and `DESC_80B72FA8` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a785e0` at `0x80A785E0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a785e0_FUN_80a785e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the timer at `+0x500`, the flag at `+0x878` and the
///   variant at `+0x88C`.
///
/// # Side effects
/// Two virtual steps, one retirement or state change.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// medium - the branch tree is explicit; the `(variant - 3) < 2` unsigned test
/// and the `0x80064D10` retirement are `// inferred:` from their shapes.
pub unsafe fn fn_80a785e0(actor: usize) {
    fn_80a779e0(actor);
    fn_80a77e60(actor);

    if platform::read_u16(actor + 0x500) == 0
        && call1(FN_80169020, (actor + 0x584) as u32) != 0
    {
        if platform::read_i32(actor + 0x878) == 0 {
            let variant = platform::read_i32(actor + 0x88C) as u32;
            if variant.wrapping_sub(3) < 2 {
                switch_state(actor, crate::platform::rel(DESC_80B72FE8));
            } else {
                call2(FN_80064D10, actor as u32, 1);
            }
        } else {
            switch_state(actor, crate::platform::rel(DESC_80B72FA8));
        }
    }
}

/// Clears the `+0x124` byte and resets the two embedded holders.
///
/// Resets `+0x148` (`0x8008C380`) and the animation object at `+0x754`
/// (`0x8007F950`). The body is identical to the sibling at `0x80A78700`.
///
/// # Original
/// - Ghidra: `FUN_80a786a0` at `0x80A786A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a786a0_FUN_80a786a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the holders at `+0x148` and `+0x754`.
///
/// # Side effects
/// One byte clear and two holder resets.
///
/// # Safety
/// Both holders must be initialised.
///
/// # Confidence
/// high for the body - every store and call is explicit. `// unknown:` the
/// class that owns it: `+0x754` is initialised by the `daEnHimanBros_c`
/// constructor `0x80A76450`, so this may be a HimanBros cleanup rather than a
/// `switch`-model one.
pub unsafe fn fn_80a786a0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).set_draw_enabled(false);
    call1(FN_8008C380, (actor + 0x148) as u32);
    call1(FN_8007F950, (actor + 0x754) as u32);
}

/// Per-frame handler for the switch object's two movement modes.
///
/// Steps the base update and the holder, then either tests the water/ground
/// flag at `+0x355` or the `+0x880` mode:
///
/// * `+0x355 == 0`: when `0x800D87D0(0x8042A000)` is zero and the `+0x584`
///   clip has finished, enter `DESC_80B72F68`;
/// * `+0x880 == 0`: when neither mask bit in `+0x35C`/`+0x358` is set, play
///   the `+0x89E` sound through `0x800E41C0` and enter `DESC_80B72F68`;
/// * otherwise: when either mask bit is set, play the same sound with the
///   fourth argument 1 and enter `DESC_80B72F68`.
///
/// # Original
/// - Ghidra: `FUN_80a787d0` at `0x80A787D0` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a787d0_FUN_80a787d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the masks at `+0x358`/`+0x35C`, the sound id
///   at `+0x89E` and the class vtable at `+0x60`.
///
/// # Side effects
/// Two virtual steps, one input/rumble helper call and one state switch.
///
/// # Safety
/// The class vtable and the global mask pair must be mapped.
///
/// # Confidence
/// medium - the branch tree and masks are explicit; the seven-argument
/// `0x800E41C0` role is `// inferred:` from its argument shape.
pub unsafe fn fn_80a787d0(actor: usize) {
    fn_80a779e0(actor);
    fn_80a77e60(actor);

    if platform::read_u8(actor + 0x355) == 0 {
        if call1(FN_800D87D0, platform::read_u32(DAT_8042A000)) == 0
            && call1(FN_80169020, (actor + 0x584) as u32) != 0
        {
            switch_state(actor, crate::platform::rel(DESC_80B72F68));
        }
    } else if platform::read_i32(actor + 0x880) == 0 {
        let low_mask = platform::read_u32(DAT_8042A078);
        let high_mask = platform::read_u32(DAT_8042A078 + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) == 0
            && (platform::read_u32(actor + 0x358) & low_mask) == 0
        {
            call7_u32(
                FN_800E41C0,
                DAT_8042A078 as u32,
                (platform::read_u16(actor + 0x89E) & 0xFF) as u32,
                0,
                0,
                0,
                0,
                0,
            );
            switch_state(actor, crate::platform::rel(DESC_80B72F68));
        }
    } else {
        let low_mask = platform::read_u32(DAT_8042A078);
        let high_mask = platform::read_u32(DAT_8042A078 + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) != 0
            || (platform::read_u32(actor + 0x358) & low_mask) != 0
        {
            call7_u32(
                FN_800E41C0,
                DAT_8042A078 as u32,
                (platform::read_u16(actor + 0x89E) & 0xFF) as u32,
                0,
                1,
                0,
                0,
                0,
            );
            switch_state(actor, crate::platform::rel(DESC_80B72F68));
        }
    }
}

/// Starts or refreshes the switch object's exit/damage animation.
///
/// When the mode word at `+0x890` is zero the body resets `+0x148`, clears the
/// five per-id/timer halfwords, and either selects variant-4's `+0x5BC` exit
/// clip or plays sound `0x28C`, rebinds the upper animation and spawns the
/// burst effect. Otherwise the halfword at `+0x8A4` is loaded from the
/// per-variant timer table.
///
/// # Original
/// - Ghidra: `FUN_80a78940` at `0x80A78940` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78940_FUN_80a78940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the mode at `+0x890`, the variant at
///   `+0x88C` and the timer at `+0x8A4`.
///
/// # Side effects
/// Resets one holder, writes five halfwords, and may play a sound, rebind an
/// animation and spawn an effect.
///
/// # Safety
/// The animation holders and the sound manager must be valid.
///
/// # Confidence
/// high - both branches and every store are explicit; the sound id and effect
/// helper are already established by the wave-16 block.
pub unsafe fn fn_80a78940(actor: usize) {
    if platform::read_i32(actor + 0x890) == 0 {
        call1(FN_8008C330, (actor + 0x148) as u32);
        platform::write_u16(actor + 0x894, 0);
        platform::write_u16(actor + 0x896, 0);
        platform::write_u16(actor + 0x898, 0);
        platform::write_u16(actor + 0x89A, 0);
        platform::write_u16(actor + 0x8A4, 0);

        let sound = platform::read_u32(DAT_80429D60);
        if platform::read_i32(actor + 0x88C) == 4 {
            platform::write_u8(actor + 0x5B8, 3);
            call3(FN_80167B60, (actor + 0x5BC) as u32, 3, 0);
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(FN_80198C30, sound, 0x28C, point.as_ptr() as u32, 0);
            fn_80a77420(actor, 1);
            fn_80a78140(actor);
        }
    } else {
        let index = platform::read_i32(actor + 0x890) as usize;
        platform::write_u16(
            actor + 0x8A4,
            platform::read_u16(crate::platform::rel(DAT_80B2DDCC) + index * 2),
        );
    }
}

/// Releases the switch object's holder and animation node.
///
/// Resets `+0x148`, calls the untranslated cleanup at `0x80A778F0`, and - when
/// the `+0x8AD` byte is clear - releases the animation object at `+0x754`.
///
/// # Original
/// - Ghidra: `FUN_80a78a20` at `0x80A78A20` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78a20_FUN_80a78a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object being torn down.
///
/// # Side effects
/// Two holder resets and one conditional release.
///
/// # Safety
/// The holders and the cleanup target must be valid.
///
/// # Confidence
/// high - the guard and all three calls are explicit; `0x80A778F0` is kept by
/// address because its export ends in `halt_baddata()`.
pub unsafe fn fn_80a78a20(actor: usize) {
    call1(FN_8008C380, (actor + 0x148) as u32);
    call1(crate::platform::rel(FN_80A778F0), actor as u32);
    if platform::read_u8(actor + 0x8AD) == 0 {
        call1(FN_8007F900, (actor + 0x754) as u32);
    }
}

/// Mixed per-frame handler: timer countdown, exit animation and state switch.
///
/// Steps the base update and decrements the `+0x8A4` timer. At exactly 1 it
/// runs the same exit path as [`fn_80a78940`] (variant-4 clip or sound `0x28C`
/// with rebind and burst). Once the timer reaches zero it always steps the
/// `+0x584` holder through [`fn_80a77820`]; if the `+0x89C` flag is clear and
/// the clip has finished it selects variant-4's `+0x5BC` clip, writes `0xFF`
/// to `+0x8A6` and enters `DESC_80B72E28`.
///
/// # Original
/// - Ghidra: `FUN_80a78a70` at `0x80A78A70` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78a70_FUN_80a78a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the timer at `+0x8A4`, the flag at `+0x89C`
///   and the class vtable at `+0x60`.
///
/// # Side effects
/// One countdown, at most one sound/effect pair, and one state switch.
///
/// # Safety
/// The animation holders and the class vtable must be valid.
///
/// # Confidence
/// high - the comma-expression in the export is kept as an unconditional
/// [`fn_80a77820`] step guarded only by the timer test.
pub unsafe fn fn_80a78a70(actor: usize) {
    fn_80a779e0(actor);

    if read_i16(actor + 0x8A4) != 0 {
        let next = read_i16(actor + 0x8A4).wrapping_sub(1);
        platform::write_u16(actor + 0x8A4, next as u16);
    }

    if read_i16(actor + 0x8A4) == 1 {
        if platform::read_u8(actor + 0x8AD) == 0 {
            call1(FN_8008C330, (actor + 0x148) as u32);
        }
        platform::write_u16(actor + 0x894, 0);
        platform::write_u16(actor + 0x896, 0);
        platform::write_u16(actor + 0x898, 0);
        platform::write_u16(actor + 0x89A, 0);
        platform::write_u16(actor + 0x8A4, 0);

        let sound = platform::read_u32(DAT_80429D60);
        if platform::read_i32(actor + 0x88C) == 4 {
            platform::write_u8(actor + 0x5B8, 3);
            call3(FN_80167B60, (actor + 0x5BC) as u32, 3, 0);
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(FN_80198C30, sound, 0x28C, point.as_ptr() as u32, 0);
            fn_80a77420(actor, 1);
            fn_80a78140(actor);
        }
    }

    if read_i16(actor + 0x8A4) == 0 {
        fn_80a77820(actor);
        if read_i16(actor + 0x89C) == 0 {
            fn_80a77e60(actor);
            if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
                if platform::read_i32(actor + 0x88C) == 4 {
                    platform::write_u8(actor + 0x5B8, 1);
                    call3(FN_80167B60, (actor + 0x5BC) as u32, 1, 0);
                }
                platform::write_u8(actor + 0x8A6, 0xFF);
                switch_state(actor, crate::platform::rel(DESC_80B72E28));
            }
        }
    }
}

/// Hnswich release helper: clears the `+0x124` byte, unlinks the collision area
/// and the `+0x754` list node.
///
/// # Original
/// - Ghidra: `FUN_80a78700` at `0x80A78700` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78700_FUN_80a78700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Hnswich actor; `+0x148` is the collision area and `+0x754` the
///   list link.
///
/// # Side effects
/// `write_u8(+0x124, 0)`, `0x8008C380(this + 0x148)` and
/// `0x8007F950(this + 0x754)`.
///
/// # Safety
/// The actor, its collision area and the list node must be valid.
///
/// # Confidence
/// high - the four stores/arguments and both calls are literal; the sixteen
/// words are identical to the already translated [`fn_80a786a0`] apart from the
/// two `bl` displacements.
pub unsafe fn fn_80a78700(this: usize) {
    // observed: the original keeps a second entry even though the body is a copy
    // of 0x80A786A0; the repo convention is one Rust body per entry.
    crate::game::layouts::DBaseActor::at(this as usize).set_draw_enabled(false);
    call1(W138_FN_8008C380, (this + 0x148) as u32);
    call1(W138_FN_8007F950, (this + 0x754) as u32);
}

// --- 128c.10 `0x80A78350` `daEnHnswich_c` switch/course command --------------

/// Commands the switch actor's course slots at the end of its clip.
///
/// The `+0x884` mode decides which course slot is pulsed with `+0x87C * 10`:
/// mode 1 slot 0, mode 2 slot 1, mode 3 both. `+0x355` additionally writes the
/// `+0x8A6` layer byte and issues the seven-argument `0x800E41C0` command,
/// inverted when `+0x880` is set. Cue `8` is suppressed by a non-zero `+0x86C`
/// and by bit 3 of `0x80429F80`. The body then selects one of the two state
/// descriptors `0x80B72EE8`/`0x80B72F28` from `+0x87C`/`+0x878`.
///
/// # Original
/// - Ghidra: `FUN_80a78350` at `0x80A78350` (616 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a78350_FUN_80a78350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnHnswich_c` actor; `+0x88C` the threshold index, `+0x884`
///   the command mode, `+0x87C`/`+0x880` the slot and direction, `+0x878` the
///   reserve flag, `+0x355` the layer flag, `+0x8A6` the layer byte, `+0x89E`
///   the effect id, `+0x85C`/`+0x86C` the two command words, `+0x844`/`+0x848`
///   the layer-effect floats.
///
/// # Side effects
/// Two step calls, one layer effect, up to three course commands, one sound cue
/// and one state switch.
///
/// # Safety
/// The class vtable and the four `main.dol` manager objects must be live.
///
/// # Confidence
/// high - every mode arm, both suppression tests and the two descriptors are
/// literal; `0x800B1100` is called with the same five-word shape as
/// [`fn_80a88d50`].
pub unsafe fn fn_80a78350(this: usize) {
    fn_80a779e0(this);
    fn_80a77e60(this);

    let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    let variant = crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c();
    if frame < read_f32(crate::platform::rel(W146_F32_80B2DD0C) + variant as usize * 4) {
        return;
    }

    let mut cue = false;

    if crate::game::layouts::DaEnHnswich::at(this as usize).unk_878() == 0 {
        call5_f64x2(
            FN_800B1100,
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_844() as f64,
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_848() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
    }

    let mode = crate::game::layouts::DaEnHnswich::at(this as usize).unk_884();
    if mode != 0 {
        cue = true;
        let value = ((crate::game::layouts::DaEnHnswich::at(this as usize).unk_87c() as i32) * 10) as u32;
        if mode == 1 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 0, value);
        } else if mode == 2 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 1, value);
        } else if mode == 3 {
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 0, value);
            call3(W146_FN_800D8800, platform::read_u32(DAT_8042A000), 1, value);
        }
    }

    if platform::read_u8(this + 0x355) != 0 {
        platform::write_u8(
            platform::read_u32(DAT_8042A078) as usize + 0x6C8,
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_8a6(),
        );
        let direction = if crate::game::layouts::DaEnHnswich::at(this as usize).unk_880() == 0 { 1 } else { 0 };
        platform::call7(
            FN_800E41C0,
            platform::read_u32(DAT_8042A078),
            (crate::game::layouts::DaEnHnswich::at(this as usize).unk_89e() & 0xFF) as u32,
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_87c() & 0xFF,
            direction,
            0,
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_85c(),
            crate::game::layouts::DaEnHnswich::at(this as usize).unk_86c(),
        );
        if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_87c() as i32) != 0 {
            cue = true;
        }
    }

    if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_86c() as i32) != 0 {
        cue = false;
    }
    if platform::read_u32(W146_DAT_80429F80) & 8 != 0 {
        cue = false;
    }
    if cue {
        call2(
            W146_FN_8019BC50,
            platform::read_u32(W146_DAT_8042A4A8),
            8,
        );
    }

    if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_87c() as i32) == 0 {
        switch_state(this, crate::platform::rel(W146_STATE_80B72EE8));
    } else if crate::game::layouts::DaEnHnswich::at(this as usize).unk_878() == 0 {
        switch_state(this, crate::platform::rel(W146_STATE_80B72EE8));
    } else {
        switch_state(this, crate::platform::rel(W146_STATE_80B72F28));
    }
}
