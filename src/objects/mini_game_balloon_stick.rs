//! `daMiniGameBalloonStick_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads `g3d/MG_balloon.brres` for the balloon pole or its centre model.
///
/// # Original
/// `FUN_806F7690`, `0x806F7690`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f7690_FUN_806f7690.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - balloon object; accessor `+0x590`, resource `+0x5AC`, model
///   `+0x5B0`, centre selector `+0x574`, anchor `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, resolves `MG_balloon_pole` (or `MG_balloon_center` when
/// `+0x574` is non-zero), binds it and copies it to the anchor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both pane names and the selector are explicit.
pub unsafe fn fn_806f7690(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x590,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_2034u32),
        crate::platform::rel(0x8080_201Cu32)
    );
    platform::write_u32(actor + 0x5AC, resource);

    let pane = if platform::read_u32(actor + 0x574) != 0 {
        crate::platform::rel(0x8080_2040u32)
    } else {
        crate::platform::rel(0x8080_2058u32)
    };
    let model = abi_call2!(0x8023_9E30, actor + 0x5AC, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x5B0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x590,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x5B0);
    abi_call2!(0x8016_A000, actor + 0x5B0, actor + 0x524);
    abi_call1!(0x8006_90E0, actor + 0x590);
}

/// Re-arms the two mover sub-objects when the frame changes.
///
/// Compares the stored frame at `+0x5A4` with `0x8016A5D0` and, when they
/// differ, invalidates the `+0x5F0` and `+0x5B0` movers through their `+0x10`
/// virtual.
///
/// # Original
/// - Ghidra: `FUN_806F7940` at `0x806F7940` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7940_FUN_806f7940.c`
///
/// # Arguments
/// * `actor` - balloon actor; frame word `+0x5A4`, movers `+0x5B0`/`+0x5F0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Up to two mover invalidations; no stores of its own.
///
/// # Safety
/// Both movers must be live.
///
/// # Confidence
/// medium - the compare and both virtuals are literal; the frame identity of
/// `0x8016A5D0` is `// inferred:` from the identical frame compare at
/// `0x80744C50` in this file.
pub unsafe fn fn_806f7940(actor: usize) -> u32 {
    let current = call0_ret(0x8016_A5D0);
    if platform::read_u32(actor + 0x5A4) != current {
        vmethod0(actor + 0x5F0, 0x10);
        vmethod0(actor + 0x5B0, 0x10);
    }
    1
}

/// Copies the actor position into its mover and selects the pole variant.
///
/// Writes the `0x807CC294` table entry indexed by bit 0 of the actor flags
/// (stride `0x20`) to `+0x58C`, then moves the `+0xAC`/`+0xB0` position into the
/// `+0x628` mover and invalidates it.
///
/// # Original
/// - Ghidra: `FUN_806F7A40` at `0x806F7A40` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7a40_FUN_806f7a40.c`
///
/// # Arguments
/// * `actor` - balloon actor; flags `+4`, position `+0xAC`, mover `+0x628`,
///   variant word `+0x58C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two position writes into the mover, one invalidate and one table read.
///
/// # Safety
/// The mover must be initialised and bit 0 of `+4` must index the table.
///
/// # Confidence
/// high - the table index, the two mover calls and the store are literal.
pub unsafe fn fn_806f7a40(actor: usize) {
    // observed: Ghidra sizes the scratch value as two words; the NW4R
    // translation call reads a VEC3, so three words are reserved here.
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        0.0f32,
    ]);
    let variant = (platform::read_u32(actor + 4) & 1) as usize;
    platform::write_u32(actor + 0x58C, platform::read_u32(crate::platform::rel(0x807C_C294) + variant * 0x20));
    // observed: the four integer arguments are r3..r6; the f1 argument that
    // 0x806EC420 also supplies is not set at this call site.
    abi_call4!(
        0x800C_10F0,
        actor + 0x628,
        position.as_mut_ptr() as u32,
        0,
        1
    );
    abi_call1!(0x800C_1580, actor + 0x628);
}

/// Reads the mover position back into the actor's offset fields.
///
/// Invalidates the `+0x628` mover, copies its translation into `+0xAC`/`+0xB0`
/// and stops there; the pair [`fn_806f7a40`] performs the opposite direction.
///
/// # Original
/// - Ghidra: `FUN_806F7AB0` at `0x806F7AB0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7ab0_FUN_806f7ab0.c`
///
/// # Arguments
/// * `actor` - balloon actor; position `+0xAC`, mover `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// The mover must be initialised.
///
/// # Confidence
/// high - the two mover calls and both stores are literal.
pub unsafe fn fn_806f7ab0(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x628);
    // observed: three words reserved for the VEC3 the getter writes.
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x628);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(position[1]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(position[0]);
}

/// Three-mode oscillation driver.
///
/// # Original
/// - Ghidra: `FUN_806F7BB0` at `0x806F7BB0` (1004 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7bb0_FUN_806f7bb0.c`
///
/// # Arguments
/// * `this` - oscillating prop: mode at `+0x56C`, position/velocity at
///   `+0x57C`/`+0x580`, direction bytes at `+0x578`/`+0x579`/`+0x57A`, angle at
///   `+0x104`, step at `+0x584`/`+0x588`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clamps the position, the angle and the step for the selected mode, runs the
/// `+0x5B0` slot, calls `0x806F7AB0` and emits the `0x8082EC70` cell when the
/// global `0x8082ED60` exists and its `+0xE0` byte is clear.
///
/// # Safety
/// `this` must be a live prop with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the four clamp constants come from the pool at `0x807CC2E0..0x807CC328`
/// and every branch is literal; the mode-3 `0x4330` ladder is a signed
/// short-to-float conversion.
pub unsafe fn fn_806f7bb0(this: usize) {
    let mode = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_56c();
    if mode == 1 {
        let step = platform::read_f32(crate::platform::rel(0x807C_C300)); // 0.04
        if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_579() == 0 {
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_580(step);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57c(crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57c() - step);
        } else {
            let velocity = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_580() + platform::read_f32(crate::platform::rel(0x807C_C2FC));
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_580(velocity);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57c(crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57c() + velocity);
        }
        if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57c() < platform::read_f32(crate::platform::rel(0x807C_C304))
            || crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_579() == 0
        {
            if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57c() <= platform::read_f32(crate::platform::rel(0x807C_C2E0))
                && crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_579() == 0
            {
                crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57c(platform::read_f32(crate::platform::rel(0x807C_C2E0)));
                crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_580(platform::read_f32(crate::platform::rel(0x807C_C2E4)));
                crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_579(1);
            }
        } else {
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57c(platform::read_f32(crate::platform::rel(0x807C_C304)));
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_580(platform::read_f32(crate::platform::rel(0x807C_C2E4)));
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_579(0);
        }
    } else if mode == 2 {
        let limit = platform::read_f32(crate::platform::rel(0x807C_C310)); // 25.6
        let fast = platform::read_f32(crate::platform::rel(0x807C_C308)); // 1.07
        let slow = platform::read_f32(crate::platform::rel(0x807C_C30C)); // 0.94
        if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_578() == 0 {
            let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
            let rate = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_584() * if angle < 0 { slow } else { fast };
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_584(rate);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_sub(rate as i32 as i16) as u16) as i16);
        } else {
            let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
            let rate = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_584() * if angle < 1 { fast } else { slow };
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_584(rate);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_add(rate as i32 as i16) as u16) as i16);
        }
        if (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 >= 0x4000
            && crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_578() != 0
        {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0x4000) as i16);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_584(limit);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_578(0);
        } else if ((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16) < -0x3FFF
            && crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_578() == 0
        {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0xC000 as u16) as i16);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_584(limit);
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_578(1);
        }
    } else if mode == 3 {
        let damp = platform::read_f32(crate::platform::rel(0x807C_C318)); // 0.95
        let gain = platform::read_f32(crate::platform::rel(0x807C_C314)); // 1.06
        let cap = platform::read_f32(crate::platform::rel(0x807C_C2F8)); // 2000.0
        if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57a() == 0 {
            let raw = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_588() * damp;
            let step = raw as i32 as i16;
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_588(step as f32);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16).wrapping_add(step) as u16) as i16);
        } else {
            let mut raw = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_588() * gain;
            if cap <= raw {
                raw = cap;
            }
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_588(raw);
            let step = raw as i32 as i16;
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16).wrapping_add(step) as u16) as i16);
        }
        // observed: `(2^52+2^31 ladder) * 0x8042DCD8` is a signed short scaled
        // by the imported constant.
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as f32
            * platform::read_f32(0x8042_DCD8);
        let forward = crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_57a() != 0;
        if angle < platform::read_f32(crate::platform::rel(0x807C_C2E4))
            || platform::read_f32(crate::platform::rel(0x807C_C31C)) <= angle
            || !forward
        {
            if angle < platform::read_f32(crate::platform::rel(0x807C_C2E4))
                && platform::read_f32(crate::platform::rel(0x807C_C320)) <= angle
                && !forward
            {
                crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_588(platform::read_f32(crate::platform::rel(0x807C_C324)));
                crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57a(1);
            }
        } else {
            crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57a(0);
        }
    }

    vmethod0(this + 0x5B0, 0x1C);
    abi_call1!(crate::platform::rel(0x806F_7AB0), this);
    let global = platform::read_u32(crate::platform::rel(0x8082_ED60)) as usize;
    if global != 0 && platform::read_u8(global + 0xE0) == 0 {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_EC70));
    }
}

/// Reinitialises the `daWmFan`-style prop from its spawn flags and runs the
/// family's six setup passes.
///
/// # Original
/// - Ghidra: `FUN_806f7500` at `0x806F7500` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7500_FUN_806f7500.c`
///
/// # Arguments
/// * `this` - prop actor; packed spawn flags at `+0x004`, mode/quadrant words at
///   `+0x56C`/`+0x570`/`+0x574`, velocity and offset floats at
///   `+0xAC`/`+0xB0`/`+0xD0..+0xF0`/`+0x318..+0x344`, angle at `+0x100`.
///
/// # Returns
/// `1`, the constructor/init success value.
///
/// # Side effects
/// Writes about thirty floats/words, calls the five family setup helpers, emits
/// the `0x8082EBB0` cell through the `+0xD4` slot and resets `+0x590`.
///
/// # Safety
/// `this` must be a live prop with a valid class vtable at `+0x60`; the two
/// `main.dol` floats at `0x8042BB08`/`0x8042BB0C` must be initialised.
///
/// # Confidence
/// high - the flag extraction (`>>4 & 1`, `>>8 & 3`, `>>12 & 3`, `>>16 & 1`) and
/// all five pool constants (`0x807CC2E0`=1.0, `0x807CC2E4`=0.0,
/// `0x807CC2E8`=256.0, `0x807CC2EC`=48.0, `0x807CC2F0`=8.0) were re-read from
/// the raw words and the image. `0x8042BB08`/`0x8042BB0C` are `main.dol` floats
/// so they stay runtime reads; the export's four extra stack stores at
/// `r1+8..r1+0x14` are dead and omitted.
pub unsafe fn fn_806f7500(this: usize) -> u32 {
    let flags = crate::game::layouts::FBase::at(this as usize).params();
    crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_574((flags >> 4) & 1);

    abi_call1!(crate::platform::rel(0x806F_7690), this);

    let base = platform::read_f32(0x8042_BB08); // main.dol
    let other = platform::read_f32(0x8042_BB0C); // main.dol
    let quadrant = (flags >> 12) & 3;
    let mode = (flags >> 8) & 3;
    let span = platform::read_f32(crate::platform::rel(0x807C_C2E8)) + base; // 256.0 + base

    let one = platform::read_f32(crate::platform::rel(0x807C_C2E0)); // 1.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_C2E4)); // 0.0
    let forty_eight = platform::read_f32(crate::platform::rel(0x807C_C2EC)); // 48.0

    // observed: the stores below follow the raw word order; the "r5"/"r4"/"r3"
    // register names in the listing are FPRs and do not alias the GPR
    // flag-extraction results used at the end of the block.
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
    crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_57c(one);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(zero);
    crate::game::layouts::DActor::at(this as usize).set_unk_338(other);
    crate::game::layouts::DActor::at(this as usize).set_unk_33c(other);
    crate::game::layouts::DActor::at(this as usize).set_unk_340(span);
    crate::game::layouts::DActor::at(this as usize).set_unk_344(span);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(zero);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(zero);
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(forty_eight);
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(forty_eight);
    crate::game::layouts::DActor::at(this as usize).unk_328().set_x(base);
    crate::game::layouts::DActor::at(this as usize).unk_328().set_y(other);
    crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_570(quadrant);
    crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_56c(mode);

    if crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).unk_574() != 0 && mode != 0 {
        crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_56c(0);
    }

    let step = platform::read_f32(crate::platform::rel(0x807C_C2F0)); // 8.0
    if (flags >> 16) & 1 == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() - step);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + step);
    }

    abi_call1!(crate::platform::rel(0x806F_7A40), this);
    abi_call1!(crate::platform::rel(0x806F_7830), this);
    abi_call1!(crate::platform::rel(0x806F_80D0), this);
    let state = abi_call1!(crate::platform::rel(0x806F_8050), this);
    crate::game::layouts::DaMiniGameBalloonStick::at(this as usize).set_unk_568(state);
    abi_call1!(crate::platform::rel(0x806F_8160), this);

    actor_method1(this, 0xD4, crate::platform::rel(0x8082_EBB0));
    abi_call1!(0x8006_90E0, this + 0x590);
    1
}

/// Constructs the actor owning the `+0x5F0` mover and the `+0x5B0` sub-object.
///
/// Runs the shared base constructor `0x80094E80`, installs vtable `0x808020A0`
/// at `+0x60` and the sub-vtable `0x80802320` at `+0x524`, stores the
/// self-pointer at `+0x528`, initialises the `+0x590` animation holder, clears
/// `+0x5AC`, builds the `+0x5B0` mover through `0x80169CD0`, builds the
/// `+0x5F0` block through `0x80168D10` and overwrites its first word with the
/// `0x807E3E98` vtable, and finally initialises `+0x628`.
///
/// # Original
/// - Ghidra: `FUN_806f7430` at `0x806F7430` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806f7430_FUN_806f7430.c`
///
/// # Arguments
/// * `actor` - writable `0x718`-byte storage (the size requested by
///   [`fn_806f7400`]).
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Writes two vtable pointers, one self-pointer, `+0x5AC` and the `+0x5F0`
/// vtable; calls five initialisers.
///
/// # Safety
/// `actor` must be at least `0x718` bytes and suitably aligned.
///
/// # Confidence
/// high - every vtable, offset and callee is explicit in the raw words; the
/// `0x718` allocation is already recorded in [`fn_806f7400`].
pub unsafe fn fn_806f7430(actor: usize) -> usize {
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_20A0));
    platform::write_u32(actor + 0x524, crate::platform::rel(0x8080_2320));
    platform::write_u32(actor + 0x528, actor as u32);
    abi_call1!(0x8006_9020, actor + 0x590);
    platform::write_u32(actor + 0x5AC, 0);
    abi_call1!(0x8016_9CD0, actor + 0x5B0);
    abi_call1!(0x8016_8D10, actor + 0x5F0);
    platform::write_u32(actor + 0x5F0, crate::platform::rel(0x807E_3E98));
    abi_call1!(0x800C_0D70, actor + 0x628);
    actor
}

/// Rebuilds the `+0x05B0` model transform from the actor position and rotation.
///
/// # Original
/// - Ghidra: `FUN_806f7830` at `0x806F_7830` (220 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7830_FUN_806f7830.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model holder `+0x5B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x7C` matrix, the three rotation components and the model
/// holder transform at `+0x5B0`.
///
/// # Safety
/// `this` must be live and the holder at `+0x5B0` initialised.
///
/// # Confidence
/// high - every load, call and offset is literal; the C's `(double)` casts come
/// from the unprototyped callee, the raw words use `lfs` (single precision).
pub unsafe fn fn_806f7830(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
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
        (this + 0x7C) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + 0x7C, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + 0x7C, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + 0x7C, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + 0x5B0, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x5B0, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x5B0, 0);
}
