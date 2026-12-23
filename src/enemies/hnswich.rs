//! `daEnHnswich_c`: 31 functions.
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

    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_888() != 0 {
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

    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() != 4 {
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
    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() == 4 {
        // inferred: the object at +0x5E8 is the receiver of vtable +0x14.
        let holder = crate::game::layouts::DaEnHnswich::at(actor as usize).unk_5e8() as usize;
        call1(
            platform::read_u32(holder + 0x14) as usize,
            (actor + 0x5E8) as u32,
        );
    }

    let variant = crate::game::layouts::DaEnHnswich::at(actor as usize).unk_874() as i32;
    if variant == 0 {
        fn_80a77970(actor);
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_888() != 0 {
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

    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() == 4 {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(FN_80198C30, sound, 0x28B, point.as_ptr() as u32, 0);
    } else {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(FN_80198C30, sound, 0x28A, point.as_ptr() as u32, 0);
    }

    call1(crate::platform::rel(FN_80A77BB0), actor as u32);
    crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a2(0);
    crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_864(0);

    let variant = crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c();
    if variant == 3 {
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            6,
            (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a8() as i8 as i32) as u32,
        );
    } else if variant == 4 {
        call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            7,
            (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a8() as i8 as i32) as u32,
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
    platform::in_frame(crate::platform::rel(0x80A7_79E0u32), || fn_80a779e0(actor));
    platform::in_frame(crate::platform::rel(0x80A7_7E60u32), || fn_80a77e60(actor));

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0
        && call1(FN_80169020, (actor + 0x584) as u32) != 0
    {
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_878() == 0 {
            let variant = crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() as u32;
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
    platform::in_frame(crate::platform::rel(0x80A7_79E0u32), || fn_80a779e0(actor));
    platform::in_frame(crate::platform::rel(0x80A7_7E60u32), || fn_80a77e60(actor));

    if platform::read_u8(actor + 0x355) == 0 {
        if call1(FN_800D87D0, platform::read_u32(DAT_8042A000)) == 0
            && call1(FN_80169020, (actor + 0x584) as u32) != 0
        {
            switch_state(actor, crate::platform::rel(DESC_80B72F68));
        }
    } else if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_880() == 0 {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) == 0
            && (platform::read_u32(actor + 0x358) & low_mask) == 0
        {
            call7_u32(
                FN_800E41C0,
                masks as u32,
                (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_89e() & 0xFF) as u32,
                0,
                0,
                0,
                0,
                0,
            );
            switch_state(actor, crate::platform::rel(DESC_80B72F68));
        }
    } else {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (platform::read_u32(actor + 0x35C) & high_mask) != 0
            || (platform::read_u32(actor + 0x358) & low_mask) != 0
        {
            call7_u32(
                FN_800E41C0,
                masks as u32,
                (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_89e() & 0xFF) as u32,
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
    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_890() == 0 {
        call1(FN_8008C330, (actor + 0x148) as u32);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_894(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_896(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_898(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_89a(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a4(0);

        let sound = platform::read_u32(DAT_80429D60);
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() == 4 {
            crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_5b8(3);
            call3(FN_80167B60, (actor + 0x5BC) as u32, 3, 0);
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(FN_80198C30, sound, 0x28C, point.as_ptr() as u32, 0);
            platform::in_frame(crate::platform::rel(0x80A7_7420u32), || fn_80a77420(actor, 1));
            platform::in_frame(crate::platform::rel(0x80A7_8140u32), || fn_80a78140(actor));
        }
    } else {
        let index = crate::game::layouts::DaEnHnswich::at(actor as usize).unk_890() as usize;
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a4(platform::read_u16(crate::platform::rel(DAT_80B2DDCC) + index * 2));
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
    if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8ad() == 0 {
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
    platform::in_frame(crate::platform::rel(0x80A7_79E0u32), || fn_80a779e0(actor));

    if (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a4() as i16) != 0 {
        let next = (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a4() as i16).wrapping_sub(1);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a4(next as u16);
    }

    if (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a4() as i16) == 1 {
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8ad() == 0 {
            call1(FN_8008C330, (actor + 0x148) as u32);
        }
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_894(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_896(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_898(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_89a(0);
        crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a4(0);

        let sound = platform::read_u32(DAT_80429D60);
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() == 4 {
            crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_5b8(3);
            call3(FN_80167B60, (actor + 0x5BC) as u32, 3, 0);
        } else {
            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(FN_80198C30, sound, 0x28C, point.as_ptr() as u32, 0);
            platform::in_frame(crate::platform::rel(0x80A7_7420u32), || fn_80a77420(actor, 1));
            platform::in_frame(crate::platform::rel(0x80A7_8140u32), || fn_80a78140(actor));
        }
    }

    if (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_8a4() as i16) == 0 {
        platform::in_frame(crate::platform::rel(0x80A7_7820u32), || fn_80a77820(actor));
        if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_89c() == 0 {
            platform::in_frame(crate::platform::rel(0x80A7_7E60u32), || fn_80a77e60(actor));
            if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
                if crate::game::layouts::DaEnHnswich::at(actor as usize).unk_88c() == 4 {
                    crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_5b8(1);
                    call3(FN_80167B60, (actor + 0x5BC) as u32, 1, 0);
                }
                crate::game::layouts::DaEnHnswich::at(actor as usize).set_unk_8a6(0xFF);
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
    platform::in_frame(crate::platform::rel(0x80A7_79E0u32), || fn_80a779e0(this));
    platform::in_frame(crate::platform::rel(0x80A7_7E60u32), || fn_80a77e60(this));

    let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    let variant = crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c();
    if !(frame >= read_f32(crate::platform::rel(W146_F32_80B2DD0C) + variant as usize * 4)) {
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


// ===========================================================================
// 5. Contact damage
// ===========================================================================

/// Contact callback: copies the other actor's player-character id onto the
/// owner and, when the owner is in its "can hurt player" mode, damages the
/// other actor.
///
/// Observed:
///
/// * only runs when the other actor's state byte `+0x38C` is 1 or 2;
/// * reads the other actor's character id through vtable `+0x6C`, treating the
///   `-1` sentinel as 0;
/// * queries vtable `+0xE0`; if it returns zero, stores the id at `+0x8A6`,
///   otherwise stores 0;
/// * always stores the id at `+0x8A7`, sets a per-id flag byte at
///   `+0x8A9 + id`, and sets the `u16` at `+0x8A0` to 1;
/// * when the owner word at `+0x874` is 1, sets the other actor's `+0xEC` to
///   `0x80B2DD9C`, looks up a sub-object at `+0x394`, tests a method at
///   `+0x14` with `&0x80B72F28`, and calls `0x80056370(other, this, 2)` when
///   the result is non-zero.
///
/// Ghidra renders that last test as `(int)(-uVar5 | uVar5) < 0`, the usual
/// sign-bit idiom for "non-zero"; it is translated as `!= 0`.
///
/// # Original
/// - Ghidra: `FUN_80a77540` at `0x80A77540` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77540_FUN_80a77540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` Ã¢-- enemy actor receiving the character-id bookkeeping.
/// * `other` Ã¢-- actor that touched it (player states 1 and 2 only).
///
/// # Side effects
/// Writes seven fields on `owner`, one speed field on `other`, and may call
/// the damage helper `0x80056370`.
///
/// # Safety
/// Both actors must be valid and their vtables/sub-objects mapped. The
/// `+0x8A9 + id` write assumes `id` is a small non-negative index (observed
/// range 0..2 after the `-1` -> 0 normalisation).
///
/// # Confidence
/// medium - the field flow and damage call are explicit; the class identity
/// and the exact meaning of the `+0x8A0` block are inferred.
pub unsafe fn fn_80a77540(owner: usize, other: usize) {
    let state = platform::read_u8(other + 0x38C);
    if state == 1 || state == 2 {
        let other_vtable = platform::read_u32(other + 0x60) as usize;
        let get_id = platform::read_u32(other_vtable + 0x6C) as usize;
        let id_ptr = call1(get_id, other as u32) as usize;
        let mut id = platform::read_u8(id_ptr) as i8;
        if id == -1 {
            id = 0;
        }

        // observed: the original re-reads the vtable pointer here rather than
        // reusing the one loaded for the id query.
        let other_vtable2 = platform::read_u32(other + 0x60) as usize;
        let get_mode = platform::read_u32(other_vtable2 + 0xE0) as usize;
        let mode = call1(get_mode, other as u32);

        if mode == 0 {
            platform::write_u8(owner + 0x8A6, id as u8);
        } else {
            platform::write_u8(owner + 0x8A6, 0);
        }
        platform::write_u8(owner + 0x8A7, id as u8);
        // observed: signed character index; -1 was normalised to 0 above.
        let flag_index = owner
            .wrapping_add(0x8A9)
            .wrapping_add(id as isize as usize);
        platform::write_u8(flag_index, if state == 2 { 1 } else { 0 });
        platform::write_u16(owner + 0x8A0, 1);

        if platform::read_u32(owner + 0x874) == 1 {
            write_f32(other + 0xEC, read_f32(crate::platform::rel(0x80B2_DD9C)));

            let sub_vtable = platform::read_u32(owner + 0x394) as usize;
            let get_sub = platform::read_u32(sub_vtable + 0x28) as usize;
            let sub = call1(get_sub, (owner + 0x394) as u32) as usize;

            let sub_vtable2 = platform::read_u32(sub) as usize;
            let test = platform::read_u32(sub_vtable2 + 0x14) as usize;
            let result = call2(test, sub as u32, crate::platform::rel(0x80B7_2F28));
            if result != 0 {
                call3(0x8005_6370, other as u32, owner as u32, 2);
            }
        }
    }
}

/// Allocates and constructs one `daEnHimanBros_c` actor (size `0x8B0`).
///
/// Observed layout: class vtable `0x80B4C090` at `+0x060`, a model block at
/// `+0x524`, a model holder at `+0x544`, an animation holder at `+0x584`
/// rewritten to `0x80B330E0`, two `0x803295D8`/`0x80329578` and
/// `0x803295D8`/`0x80329518` pairs around `+0x5BC` and `+0x5E8`, an animation
/// node at `+0x614` rewritten to `0x80B4C310`, and a second holder at `+0x754`.
///
/// # Original
/// - Ghidra: `FUN_80a76450` at `0x80A76450` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a76450_FUN_80a76450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnHimanBros_c` state table.
pub unsafe fn alloc_himan_bros_actor() -> usize {
    let actor = call1(FN_801628C0, 0x8B0) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x80B4_C090));
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(actor + 0x5BC, 0x8032_95D8);
        platform::write_u32(actor + 0x5C0, 0);
        platform::write_u32(actor + 0x5C4, 0);
        call1(FN_8016A5E0, (actor + 0x5C8) as u32);
        platform::write_u32(actor + 0x5BC, 0x8032_9578);
        platform::write_u32(actor + 0x5E4, 0);
        platform::write_u32(actor + 0x5E8, 0x8032_95D8);
        platform::write_u32(actor + 0x5EC, 0);
        platform::write_u32(actor + 0x5F0, 0);
        call1(FN_8016A5E0, (actor + 0x5F4) as u32);
        platform::write_u32(actor + 0x5E8, 0x8032_9518);
        platform::write_u32(actor + 0x610, 0);
        call1(FN_802D7AA0, (actor + 0x614) as u32);
        platform::write_u32(actor + 0x614, crate::platform::rel(0x80B4_C310));
        call1(FN_8007F7A0, (actor + 0x754) as u32);
    }
    actor
}

// ---------------------------------------------------------------------------
// 18c. `switch`-model object handlers (`0x80A77820..0x80A786A0`)
// ---------------------------------------------------------------------------
//
// The class's state table is absent from the export, so its descriptors keep
// `DESC_` names. The per-object variant word is `+0x88C` (0..4); variant 4
// uses the `_ko` model and every other variant the `_ob` model.

/// Releases the four per-player effects of the `switch` actor.
///
/// Observed: for slots 0..3 the byte at `+0x8A9 + slot` selects the lookup
/// (`0x8005F900` for 0, `0x8005FA60` otherwise); `0xFF` means "empty". A slot
/// whose `+0x894 + 2 * slot` flag is non-zero calls the player's virtual
/// `+0x3FC` blend slot with the two rates `6.0` and `0.0`.
///
/// The export obtains the actor from `0x802DCD74`, which is only the prologue
/// save fragment; the only caller `0x80A78A70` passes the actor in `r3`, so the
/// Rust takes it as an argument and omits the save/restore calls.
///
/// # Original
/// - Ghidra: `FUN_80a77820` at `0x80A77820` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77820_FUN_80a77820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose per-slot bytes are `+0x8A9..+0x8AC` and flags are
///   `+0x894..+0x89A`.
///
/// # Side effects
/// Four player lookups and up to four virtual blend calls.
///
/// # Safety
/// The player table and each fetched player's vtable must be valid.
///
/// # Confidence
/// medium - the loop is complete; the `0x802DCD74` return value is the hidden
/// actor argument and the blend slot's role is inferred.
pub unsafe fn fn_80a77820(actor: usize) {
    let mut slot = 0usize;
    while slot < 4 {
        let kind = platform::read_u8(actor + 0x8A9 + slot);

        if kind != 0xFF && platform::read_u16(actor + 0x894 + slot * 2) != 0 {
            let player = if kind == 0 {
                call1(FN_8005F900, slot as u32) as usize
            } else {
                call1(FN_8005FA60, slot as u32) as usize
            };
            let vtable = platform::read_u32(player + 0x60) as usize;
            call6_f64x2(
                platform::read_u32(vtable + 0x3FC) as usize,
                read_f32(crate::platform::rel(DAT_80B2DDA8)) as f64,
                read_f32(crate::platform::rel(DAT_80B2DD70)) as f64,
                player as u32,
                1,
                0,
                0,
            );
        }

        slot += 1;
    }
    // observed: the epilogue save fragment 0x802DCDC0 is not a real call.
}

/// Switches to `DESC_80B72E68` when the `+0x8A0` latch is set, else clears the
/// `+0x8A2` timer.
///
/// The latch word's low byte is copied to `+0x8A8` before the switch.
///
/// # Original
/// - Ghidra: `FUN_80a77970` at `0x80A77970` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77970_FUN_80a77970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the latch at `+0x8A0`, the source byte at `+0x8A7`
///   and the timer at `+0x8A2`.
///
/// # Side effects
/// Writes `+0x8A8` or `+0x8A2`; may switch state.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - the body is complete, but the export warns that it could not
/// recover a jump table at `0x80A77998`; the visible indirect call is treated
/// as the state switch, which matches the sibling at [`fn_80a779b0`].
pub unsafe fn fn_80a77970(actor: usize) {
    if platform::read_u16(actor + 0x8A0) != 0 {
        platform::write_u8(actor + 0x8A8, platform::read_u8(actor + 0x8A7));
        switch_state(actor, crate::platform::rel(DESC_80B72E68));
        return;
    }
    platform::write_u16(actor + 0x8A2, 0);
}

/// Switches to `DESC_80B72EA8` when the `+0x8A0` latch is set.
///
/// Unlike [`fn_80a77970`] this variant returns without touching `+0x8A2` when
/// the latch is clear.
///
/// # Original
/// - Ghidra: `FUN_80a779b0` at `0x80A779B0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a779b0_FUN_80a779b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the latch at `+0x8A0` and the source byte at
///   `+0x8A7`.
///
/// # Side effects
/// Writes `+0x8A8`; may switch state.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - same unrecovered-jump-table warning as [`fn_80a77970`].
pub unsafe fn fn_80a779b0(actor: usize) {
    if platform::read_u16(actor + 0x8A0) == 0 {
        return;
    }
    platform::write_u8(actor + 0x8A8, platform::read_u8(actor + 0x8A7));
    switch_state(actor, crate::platform::rel(DESC_80B72EA8));
}

/// Base update for the `switch` actor when variant `+0x874` is zero.
///
/// Runs the base update `0x8006CDE0`, the second step `0x800955F0` and, when
/// the `+0x1EC` probe reports contact, clears `+0xEC`.
///
/// # Original
/// - Ghidra: `FUN_80a779e0` at `0x80A779E0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a779e0_FUN_80a779e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the variant at `+0x874` and the arming word at
///   `+0x888`.
///
/// # Side effects
/// May write `+0xEC`.
///
/// # Safety
/// The `+0x1EC` physics object must be valid.
///
/// # Confidence
/// medium - complete flow; `0x8006CDE0` is printed without its actor argument
/// here, so r3 is assumed to still hold the actor (as at the other call
/// sites).
pub unsafe fn fn_80a779e0(actor: usize) {
    if (crate::game::layouts::DaEnHnswich::at(actor as usize).unk_874() as i32) == 0 && crate::game::layouts::DaEnHnswich::at(actor as usize).unk_888() != 0 {
        // observed: the export prints no arguments; r3 still holds the actor.
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2DD70))));
        }
    }
}

/// Steps the `+0x544` holder and the variant-4 `+0x5BC` holder.
///
/// # Original
/// - Ghidra: `FUN_80a77e60` at `0x80A77E60` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77e60_FUN_80a77e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the two holders at `+0x544` and `+0x5BC`.
///
/// # Side effects
/// Two virtual steps.
///
/// # Safety
/// Both holders' vtables must be valid.
///
/// # Confidence
/// high - both calls and the variant guard are explicit.
pub unsafe fn fn_80a77e60(actor: usize) {
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);

    if platform::read_i32(actor + 0x88C) != 4 {
        let holder = platform::read_u32(actor + 0x5BC) as usize;
        call1(
            platform::read_u32(holder + 0x14) as usize,
            (actor + 0x5BC) as u32,
        );
    }
}

/// Rebuilds the switch object's model and animation bindings.
///
/// The variant at `+0x88C` indexes three parallel pointer tables: the model
/// name (`switch`/`switch_koopa`), the `g3d/switch*.brres` path, and the
/// `switch_hatena` clip. The body resets the `+0x524` model holder, allocates
/// the model, binds it through `+0x544`, attaches the lower clip pair to
/// `+0x584`, and commits the blend. Variant 4 additionally binds an attack
/// clip pair at `+0x5E8`; every other variant binds a second lower pair at
/// `+0x5BC`.
///
/// `// observed:` the export opens with the `0x802DCD70` prologue fragment and
/// closes with `0x802DCDBC`. Both are register-save helpers, not real calls,
/// so the actor arrives as a parameter here.
///
/// # Original
/// - Ghidra: `FUN_80a771d0` at `0x80A771D0` (580 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a771d0_FUN_80a771d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the variant at `+0x88C`, the model holder at
///   `+0x524`, the animation holder at `+0x584` and the attack holder at
///   `+0x5E8`.
///
/// # Side effects
/// Resets and rebinds three animation holders and installs the model. Reads
/// three data pointer tables.
///
/// # Safety
/// Every pointer table entry must be a valid C string; the holders and the
/// model resource manager must be valid.
///
/// # Confidence
/// high - every lookup, branch and argument is explicit; the class label stays
/// `// inferred:` from the `switch` model names.
pub unsafe fn fn_80a771d0(actor: usize) {
    let variant = platform::read_i32(actor + 0x88C) as usize;

    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        platform::read_u32(crate::platform::rel(PTR_SWITCH_MODEL_80B4BEE8) + variant * 4),
        platform::read_u32(crate::platform::rel(PTR_G3D_SWITCH_80B4BF28) + variant * 4),
    );
    platform::write_u32(actor + 0x540, model);

    let hatena = call2(
        FN_80239E30,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(PTR_SWITCH_HATENA_80B4BF68) + variant * 4),
    );

    let mut hatena_slot = crate::platform::GuestLocal::new( [hatena]);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        hatena_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2DD88) + variant * 4),
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);

    let base_clip = call2(
        FN_8023A0B0,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(PTR_DOWN_SWITCH_80B4BFD8) + variant * 4),
    );
    let mut base_slot = crate::platform::GuestLocal::new( [base_clip]);
    let mut hatena_first = crate::platform::GuestLocal::new( [hatena]);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        hatena_first.as_mut_ptr() as u32,
        base_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    if variant != 4 {
        let second_clip = call2(
            FN_8023A270,
            (actor + 0x540) as u32,
            platform::read_u32(crate::platform::rel(PTR_DOWN_SWITCH_80B4BFEC) + variant * 4),
        );
        let mut second_slot = crate::platform::GuestLocal::new( [second_clip]);
        let mut hatena_second = crate::platform::GuestLocal::new( [hatena]);
        call6(
            FN_80167420,
            (actor + 0x5BC) as u32,
            hatena_second.as_mut_ptr() as u32,
            second_slot.as_mut_ptr() as u32,
            (actor + 0x524) as u32,
            0,
            1,
        );
        let mut second_ref = crate::platform::GuestLocal::new( [second_clip]);
        call5(
            FN_80167800,
            (actor + 0x5BC) as u32,
            (actor + 0x544) as u32,
            second_ref.as_mut_ptr() as u32,
            0,
            1,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(DAT_80B2DD80)) as f64,
            (actor + 0x544) as u32,
            (actor + 0x5BC) as u32,
        );
    }

    if variant == 4 {
        let attack_clip = call2(
            FN_8023A190,
            (actor + 0x540) as u32,
            platform::read_u32(crate::platform::rel(RAM_80B4BF94)),
        );
        let mut attack_first = crate::platform::GuestLocal::new( [hatena]);
        let mut attack_slot = crate::platform::GuestLocal::new( [attack_clip]);
        call6(
            FN_80165C30,
            (actor + 0x5E8) as u32,
            attack_first.as_mut_ptr() as u32,
            attack_slot.as_mut_ptr() as u32,
            (actor + 0x524) as u32,
            0,
            1,
        );

        let holder_vtable = platform::read_u32(actor + 0x544) as usize;
        call2(
            platform::read_u32(holder_vtable + 0x18) as usize,
            (actor + 0x544) as u32,
            (actor + 0x5E8) as u32,
        );

        let mut attack_ref = crate::platform::GuestLocal::new( [attack_clip]);
        call5(
            FN_80165FD0,
            (actor + 0x5E8) as u32,
            (actor + 0x544) as u32,
            attack_ref.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            FN_801662F0,
            read_f32(crate::platform::rel(DAT_80B2DD70)) as f64,
            (actor + 0x5E8) as u32,
            0,
        );
    }

    call1(FN_800690E0, (actor + 0x524) as u32);
    let mut base_ref = crate::platform::GuestLocal::new( [base_clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        base_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2DD80)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
}

/// Rebinds the switch object's open/closed animation for one side.
///
/// `upper == 0` selects the lower clip tables, any other value selects the
/// upper tables. The selected clip replaces the `+0x584` animation and is
/// committed with the standard blend. Variants other than 4 also rebind the
/// `+0x5BC` pair and store the side flag at `+0x860`.
///
/// # Original
/// - Ghidra: `FUN_80a77420` at `0x80A77420` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77420_FUN_80a77420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - switch object with the variant at `+0x88C`.
/// * `upper` - zero selects the lower clip tables; non-zero the upper ones.
///
/// # Side effects
/// Rebinds one or two animation holders and writes `+0x860` for variants
/// other than 4.
///
/// # Safety
/// The clip tables and the model holder must be valid.
///
/// # Confidence
/// high - the two table choices and the variant-4 guard are explicit.
pub unsafe fn fn_80a77420(actor: usize, upper: i32) {
    let variant = platform::read_i32(actor + 0x88C) as usize;
    let clip_table = if upper == 0 {
        crate::platform::rel(PTR_DOWN_SWITCH_80B4BFD8)
    } else {
        crate::platform::rel(PTR_UP_SWITCH_80B4C034)
    };
    let mut clip = call2(FN_8023A0B0,
        (actor + 0x540) as u32,
        platform::read_u32(clip_table + variant * 4),
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2DD80)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );

    if variant != 4 {
        let second_table = if upper == 0 {
            crate::platform::rel(PTR_DOWN_SWITCH_80B4BFEC)
        } else {
            crate::platform::rel(PTR_UP_SWITCH_80B4C048)
        };
        let second = call2(
            FN_8023A270,
            (actor + 0x540) as u32,
            platform::read_u32(second_table + variant * 4),
        );
        let mut second_slot = crate::platform::GuestLocal::new( [second]);
        call5(
            FN_80167800,
            (actor + 0x5BC) as u32,
            (actor + 0x544) as u32,
            second_slot.as_mut_ptr() as u32,
            0,
            1,
        );
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(DAT_80B2DD80)) as f64,
            (actor + 0x544) as u32,
            (actor + 0x5BC) as u32,
        );
        platform::write_i32(actor + 0x860, upper);
    }
}

/// Contact callback that records the other actor's character id.
///
/// This is the shorter sibling of [`fn_80a77540`]. For a touching actor in
/// state 1 or 2 it reads the character id through vtable `+0x6C`, queries
/// vtable `+0xE0`, stores the id at `+0x8A6` (or zero), mirrors it to `+0x8A7`,
/// sets the per-id byte at `+0x8A9` and arms `+0x8A0`. When `+0x874` is 1 it
/// also writes the `-2.0` speed into the other actor's `+0xEC`.
///
/// `// observed:` unlike the sibling, this body does not normalise the `-1`
/// character id; the raw byte is used as the index, exactly as in the export.
///
/// # Original
/// - Ghidra: `FUN_80a77680` at `0x80A77680` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77680_FUN_80a77680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - enemy that stores the bookkeeping block.
/// * `other` - actor that touched it; only states 1 and 2 are handled.
///
/// # Side effects
/// Writes five fields on `actor`, one speed word on `other` and may invoke two
/// virtual methods on `other`.
///
/// # Safety
/// Both actors and their vtables must be valid; the id is used as a byte
/// index into `+0x8A9`.
///
/// # Confidence
/// high - every branch, store and virtual slot is explicit; the sibling
/// [`fn_80a77540`] corroborates the field meanings.
pub unsafe fn fn_80a77680(actor: usize, other: usize) {
    let state = platform::read_u8(other + 0x38C);
    if state == 1 || state == 2 {
        let other_vtable = platform::read_u32(other + 0x60) as usize;
        let get_id = platform::read_u32(other_vtable + 0x6C) as usize;
        let id_ptr = call1(get_id, other as u32) as usize;
        let id = platform::read_u8(id_ptr) as i8;

        let other_vtable2 = platform::read_u32(other + 0x60) as usize;
        let get_mode = platform::read_u32(other_vtable2 + 0xE0) as usize;
        let mode = call1(get_mode, other as u32);

        if mode == 0 {
            platform::write_u8(actor + 0x8A6, id as u8);
        } else {
            platform::write_u8(actor + 0x8A6, 0);
        }
        platform::write_u8(actor + 0x8A7, id as u8);
        let flag_index = actor
            .wrapping_add(0x8A9)
            .wrapping_add(id as isize as usize);
        platform::write_u8(flag_index, if state == 2 { 1 } else { 0 });
        platform::write_u16(actor + 0x8A0, 1);

        if platform::read_u32(actor + 0x874) == 1 {
            write_f32(other + 0xEC, read_f32(crate::platform::rel(DAT_80B2DD9C)));
        }
    }
}

/// Contact callback that marks one per-character slot.
///
/// Both arguments are collision records: their `+4` word points at the actor.
/// For a touching actor in state 1 or 2 the character id selects the `u16`
/// slot at `+0x894 + id * 2`. A clear slot is marked and, depending on
/// `+0x874`, either the other actor's speed is set to `-3.0` (mode 1) or the
/// owner's `+0x89C` flag is set. State 3 writes the `2.0` speed instead.
///
/// # Original
/// - Ghidra: `FUN_80a77760` at `0x80A77760` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77760_FUN_80a77760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - collision record whose `+4` word is the enemy actor.
/// * `other` - collision record whose `+4` word is the touching actor.
///
/// # Side effects
/// Writes one per-id slot, one flag, and one speed word.
///
/// # Safety
/// Both records must have a valid actor pointer at `+4`; the id indexes the
/// `+0x894` halfword table.
///
/// # Confidence
/// high - the record indirection and all three paths are explicit; only the
/// collision-record role is `// inferred:` from the `+4` actor pointer.
pub unsafe fn fn_80a77760(owner: usize, other: usize) {
    let actor = platform::read_u32(owner + 4) as usize;
    let toucher = platform::read_u32(other + 4) as usize;
    let state = platform::read_u8(toucher + 0x38C);

    if state == 1 || state == 2 {
        let vtable = platform::read_u32(toucher + 0x60) as usize;
        let get_id = platform::read_u32(vtable + 0x6C) as usize;
        let id_ptr = call1(get_id, toucher as u32) as usize;
        let id = platform::read_u8(id_ptr) as i8;
        let slot = actor
            .wrapping_add(0x894)
            .wrapping_add((id as isize * 2) as usize);

        if platform::read_u16(slot) == 0 {
            if platform::read_i32(actor + 0x874) == 1 {
                platform::write_u16(slot, 1);
                write_f32(toucher + 0xEC, read_f32(crate::platform::rel(DAT_80B2DDA0)));
            } else {
                platform::write_u16(slot, 1);
                platform::write_u16(actor + 0x89C, 1);
            }
        }
    } else if state == 3 {
        write_f32(toucher + 0xEC, read_f32(crate::platform::rel(DAT_80B2DDA4)));
    }
}

/// Third `switch`-model registration callback (same body as
/// [`fn_80a76090`]).
///
/// The export stores this address in the same class plumbing as the two
/// callbacks translated in wave 16. It is the same shape: clear the state,
/// then run the second engine callback when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80a792e0` at `0x80A792E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a792e0_FUN_80a792e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `mode` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - byte-for-byte the same flow as [`fn_80a76090`].
pub unsafe fn fn_80a792e0(state: usize, mode: u32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if (mode as i32) > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` destructor forwarder of the `switch` block.
///
/// # Original
/// - Ghidra: `FUN_80a79400` at `0x80A79400` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79400_FUN_80a79400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a763f0`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a79400(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Second `0x802DCBFC` destructor forwarder of the `switch` block.
///
/// # Original
/// - Ghidra: `FUN_80a79430` at `0x80A79430` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a79430_FUN_80a79430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a79400`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a79430(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

/// Two-arm pad/button gate returning `1` or `2`.
///
/// # Original
/// - Ghidra: `FUN_80a77c30` at `0x80A77C30` (548 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a77c30_FUN_80a77c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x880` selects the arm, `+0x87C` is the "armed"
///   word, `+0x88C` the level index, `+0x5AC` the fallback level and
///   `+0x5BC`/`+0x584` the two animation holders.
///
/// # Returns
/// `2` when the pad gate fired but `+0x87C` is clear, `1` otherwise.
///
/// # Side effects
/// Turns the actor off with the `0x80B72E28` token when the masked pad state is
/// empty, otherwise applies the level to both holders, runs the sibling step
/// `0x80A77BB0` and raises the `0x80B72F28` token.
///
/// # Safety
/// The `+0x60` class vtable, the two holders and the four `main.dol` pad words
/// must be live.
///
/// # Confidence
/// high - both arms and all six call shapes are literal. The `cntlzw` +
/// `rlwinm 27,5,31` + `srawi 31` triple in arm B is the compiler's zero test
/// (the mask is MSB-numbered, so the shift extracts bits 0..26 of the rotated
/// word); it reduces to `both == 0` with a zero sign word.
pub unsafe fn fn_80a77c30(this: usize) -> i32 {
    let pads = platform::read_u32(W130_PTR_8042A078) as usize;
    let pad0 = platform::read_u32(pads);
    let pad1 = platform::read_u32(pads + 4);

    if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_880() as u32) == 0 {
        // 0x80A77C54: arm A, two independent masked terms.
        let masked = (pad0 & platform::read_u32(W130_MASK_80429D20))
            | (pad1 & platform::read_u32(W130_MASK_80429D24));
        if masked == 0 {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B72E28));
            return 1;
        }
    } else {
        // 0x80A77D40: arm B, `(pad0 | pad1) == 0` in the low term.
        let zero = if (pad0 | pad1) == 0 { 1u32 } else { 0 };
        let sign = ((zero as i32) >> 31) as u32;
        let masked = (zero & platform::read_u32(W130_MASK_80429D24))
            | (sign & platform::read_u32(W130_MASK_80429D20));
        if masked == 0 {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B72E28));
            return 1;
        }
    }

    // 0x80A77C84 / 0x80A77D80: the duplicated shared action.
    if crate::game::layouts::DaEnHnswich::at(this as usize).unk_87c() == 0 {
        return 2;
    }

    let index = crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32;
    if index == 4 {
        // observed: the four-arm level table is a five-entry `1.0` array, and
        // both `0x80167B20` calls pass `r4 = 0` (not the index).
        let level = read_f32(crate::platform::rel(W130_TABLE_80B2DD0C) + 4 * index as usize);
        call2_f64(W130_FN_80168FE0, level as f64, (this + 0x584) as u32);
        call3_f64(W130_FN_80167B20, level as f64, (this + 0x5BC) as u32, 0);
    } else {
        let level = crate::game::layouts::DaEnHnswich::at(this as usize).unk_5ac();
        call2_f64(W130_FN_80168FE0, level as f64, (this + 0x584) as u32);
        let frames = call2_ret_f32(W130_FN_80167B80, (this + 0x5BC) as u32, 0);
        call3_f64(W130_FN_80167B20, frames as f64, (this + 0x5BC) as u32, 0);
    }
    call1(crate::platform::rel(W130_FN_80A77BB0), this as u32);
    w130_state_call(this, crate::platform::rel(W130_TOKEN_80B72F28));
    1
}

/// `lift` spawn initialiser: fills the extents, the state-4 scale block and the
/// two per-side callback words.
///
/// # Original
/// - Ghidra: `FUN_80a77a50` at `0x80A77A50` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77a50_FUN_80a77a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned lift; `+0x88C` the state word, `+0x874` the side
///   index, `+0x744..+0x750` the four scale words, `+0x738`/`+0x73C` the two
///   callback words and `+0x754` the released holder.
///
/// # Side effects
/// Writes the orientation extents, the state-selected scale block, its
/// `+0x164..+0x170` copy and the two callback words, then calls `0x8008C3E0`,
/// `0x80A778F0` and `0x8007F900`.
///
/// # Safety
/// The actor and its `+0x148` slot must be live.
///
/// # Confidence
/// medium - every store and table index is literal; the two callback roles and
/// the `+0x738`/`+0x73C` pairing are inferred from the state entry that uses
/// them.
pub unsafe fn fn_80a77a50(this: usize) {
    let one = read_f32(crate::platform::rel(W132_DAT_80B2DD80));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(read_f32(crate::platform::rel(W132_DAT_80B2DD70)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(crate::platform::rel(W132_DAT_80B2DD74)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(read_f32(crate::platform::rel(W132_DAT_80B2DD70)));

    call3(
        W132_FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W132_DAT_80B2DD4C) as u32,
    );

    let state = crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32;
    if state == 4 {
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_744(read_f32(crate::platform::rel(W132_DAT_80B2DCFC)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_748(read_f32(crate::platform::rel(W132_DAT_80B2DD78)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_74c(read_f32(crate::platform::rel(W132_DAT_80B2DDB0)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_750(read_f32(crate::platform::rel(W132_DAT_80B2DD78)));
    } else {
        let small = read_f32(crate::platform::rel(W132_DAT_80B2DD74));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_744(read_f32(crate::platform::rel(W132_DAT_80B2DCEC)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_748(small);
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_74c(small);
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_750(small);
    }

    // 0x80A77AF8: the four-word scratch copy of the `+0x744` block.
    for index in 0..4 {
        let value = platform::read_u32(this + 0x744 + index * 4);
        platform::write_u32(this + 0x164 + index * 4, value);
    }

    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_838(one);
    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_83c(one);
    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_840(one);

    // 0x80A77B34: the side index is scaled by four and the state is re-read.
    let index = crate::game::layouts::DaEnHnswich::at(this as usize).unk_874() as usize * 4;
    let (low_table, high_table) = if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32) == 4 {
        (crate::platform::rel(W132_TABLE_80B2DD30), crate::platform::rel(W132_TABLE_80B2DD38))
    } else {
        (crate::platform::rel(W132_TABLE_80B2DD20), crate::platform::rel(W132_TABLE_80B2DD28))
    };
    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_738(platform::read_u32(low_table + index));
    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_73c(platform::read_u32(high_table + index));
    crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_740(0);

    call1(crate::platform::rel(W132_FN_80A778F0), this as u32);
    call1(W132_FN_8007F900, (this + 0x754) as u32);
}

/// Selects the `+0x72C` step from `+0x874`/`+0x88C` and tail-calls the
/// six-argument emitter.
///
/// # Original
/// - Ghidra: `FUN_80a77bb0` at `0x80A77BB0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a77bb0_FUN_80a77bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x874` is the variant, `+0x88C` the type, `+0x72C` the
///   height, `+0x728` resp. `+0x838` the two emitter records, `+0x38F` the
///   count word and `+0x754` the emitter receiver.
///
/// # Returns
/// The emitter's result (`0x8007FB10` is reached by a plain `b`).
///
/// # Side effects
/// Writes `+0x72C` for variants 0 and 1 only, then emits.
///
/// # Safety
/// The emitter records and the actor must be live.
///
/// # Confidence
/// high - all four constants and both `cmpli` compare against `4`; the six
/// argument registers are recovered from the six instructions the export lost.
pub unsafe fn fn_80a77bb0(this: usize) -> u32 {
    let variant = crate::game::layouts::DaEnHnswich::at(this as usize).unk_874();
    if variant == 0 {
        let step = if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32) == 4 {
            crate::platform::rel(W136_DAT_80B2DDB8)
        } else {
            crate::platform::rel(W136_DAT_80B2DDBC)
        };
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_72c(read_f32(step));
    } else if variant == 1 {
        let step = if (crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32) == 4 {
            crate::platform::rel(W136_DAT_80B2DDC0)
        } else {
            crate::platform::rel(W136_DAT_80B2DD74)
        };
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_72c(read_f32(step));
    }

    call6(
        W136_FN_8007FB10,
        (this + 0x754) as u32,
        this as u32,
        (this + 0x728) as u32,
        3,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        (this + 0x838) as u32,
    )
}

/// Writes the four-float `+0x728..+0x734` box selected by the type and
/// tail-calls the six-argument emitter.
///
/// # Original
/// - Ghidra: `FUN_80a778f0` at `0x80A778F0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a778f0_FUN_80a778f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x88C` is the type, `+0x728..+0x734` the box, `+0x38F` the
///   count word, `+0x838` the second emitter record and `+0x754` the receiver.
///
/// # Returns
/// The emitter's result (`0x8007FB10` is reached by a plain `b`).
///
/// # Side effects
/// Writes the box in the order `+0x728`, `+0x730`, `+0x72C`, `+0x734`, then
/// emits.
///
/// # Safety
/// The emitter records must be live.
///
/// # Confidence
/// high - all seven constants are in this REL image and the store order matches
/// the four `lfs` loads; the export stops at `halt_baddata` before the tail,
/// whose six instructions are plain code.
pub unsafe fn fn_80a778f0(this: usize) -> u32 {
    let type4 = (crate::game::layouts::DaEnHnswich::at(this as usize).unk_88c() as u32) == 4;
    if type4 {
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_728(read_f32(crate::platform::rel(W136_DAT_80B2DDAC)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_730(read_f32(crate::platform::rel(W136_DAT_80B2DDB0)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_72c(read_f32(crate::platform::rel(W136_DAT_80B2DDB4)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_734(read_f32(crate::platform::rel(W136_DAT_80B2DD70)));
    } else {
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_728(read_f32(crate::platform::rel(W136_DAT_80B2DD84)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_730(read_f32(crate::platform::rel(W136_DAT_80B2DD74)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_72c(read_f32(crate::platform::rel(W136_DAT_80B2DD78)));
        crate::game::layouts::DaEnHnswich::at(this as usize).set_unk_734(read_f32(crate::platform::rel(W136_DAT_80B2DD70)));
    }

    call6(
        W136_FN_8007FB10,
        (this + 0x754) as u32,
        this as u32,
        (this + 0x728) as u32,
        3,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        (this + 0x838) as u32,
    )
}
