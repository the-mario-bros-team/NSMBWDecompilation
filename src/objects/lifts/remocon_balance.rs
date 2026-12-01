//! `daRemoconBalance_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `remo_lift_up` actor, loads its three parts and selects the
/// first state.
///
/// # Original
/// `FUN_806CEB40`, `0x806CEB40`, 664 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ceb40_FUN_806ceb40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r28,r3` right after it is the actor, and the epilogue `bl` was
///   being passed `next_state`, which is simply the routine's `r3` return.
///
/// # Arguments
/// - `actor`: the `remo_lift_up` actor, incoming `r3`.
///
/// # Returns
/// The next state word (`1` when the target was installed, `2` otherwise).
///
/// # Side effects
/// Copies the spawn position to `+0x5F0..+0x5F8`, seeds the variant-dependent
/// height `+0xB4`, the colour `+0xDC..+0xE4`, the collision block `+0x1EC`, the
/// bounding values `+0x318..+0x344` and the eight-word record at `+0x5D8`.
/// Loads the three parts through [`fn_806cf880`], [`fn_806cf350`] and
/// [`fn_806cf250`], then switches to `0x8082D4D0` (no target) or
/// `0x8082D550`/`0x8082D510` (target found).
///
/// # Safety
/// `actor` must be live, and the `main.dol` tables
/// `0x8042BB08`/`0x8042BB0C`/`0x80429F7C` must be readable.
///
/// # Confidence
/// medium - every field, branch and call is explicit, but `0x800DB180` has no
/// export and takes five arguments printed as `(double)`; the meaning of the
/// `+0x04` bitfields is also `// inferred:` from this use.
pub unsafe fn fn_806ceb40(actor: usize) -> u32 {
    let flags = crate::game::layouts::FBase::at(actor as usize).params();

    let height = if (flags >> 0x1C) & 1 == 0 {
        platform::read_u32(crate::platform::rel(0x807C_B448))
    } else {
        platform::read_u32(crate::platform::rel(0x807C_B444))
    };
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(height));
    platform::write_u32(actor + 0x5F0, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_u32(actor + 0x5F4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0x5F8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    fn_806cf880(actor);
    // observed: the C writes `FUN_806cf880(iVar5)`, and the callee takes that
    // word in `r3` (`mr r27,r3` after its prologue `bl`).
    abi_call1!(0x8004_3CA0, actor);

    let colour = platform::read_u32(crate::platform::rel(0x807C_B44C));
    platform::write_u8(actor + 0x430, 0xFF);
    platform::write_u32(actor + 0x62C, 0);
    platform::write_u8(actor + 0x665, platform::read_u8(actor + 0x665) & 0x7F);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(colour));

    // unknown: 0x8006D090 binds the collision block +0x1EC to the actor and
    // the four-word record at 0x807CB438.
    abi_call5!(0x8006_D090, actor + 0x1EC, actor, 0, 0, crate::platform::rel(0x807C_B438u32));

    platform::write_u8(actor + 0x41A, platform::read_u8(0x8042_9D28));
    // unknown: 0x800DB180 installs the bounding box +0x3D0 from five floats
    // and five words; the export does not name the operation.
    call_f64x5_u32x5(
        0x800D_B180,
        platform::read_f32(crate::platform::rel(0x807C_B450)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B450)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B454)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B458)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B45C)) as f64,
        (actor + 0x3D0) as u32,
        actor as u32,
        0,
        1,
        0,
    );

    platform::write_u32(actor + 0x438, platform::read_u32(crate::platform::rel(0x807C_B460)));
    platform::write_u32(actor + 0x43C, 0);
    platform::write_u32(actor + 0x434, 2);

    let mut next_state = 2u32;
    if (flags & 1) == 0 || platform::read_i32(0x8042_9F7C + 0xAF4) >= 0 {
        let spread_a = platform::read_f32(crate::platform::rel(0x807C_B46C)) + platform::read_f32(0x8042_BB0C);
        let spread_b = platform::read_f32(crate::platform::rel(0x807C_B46C)) + platform::read_f32(0x8042_BB08);
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_B450)));
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_B450)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B464))));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_B468))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_338(spread_a);
        crate::game::layouts::DActor::at(actor as usize).set_unk_33c(spread_a);
        crate::game::layouts::DActor::at(actor as usize).set_unk_340(spread_b);
        crate::game::layouts::DActor::at(actor as usize).set_unk_344(spread_b);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
        abi_call1!(0x800D_AE80, actor + 0x3D0);

        let variant = (flags >> 4) & 3;
        platform::write_u32(actor + 0x63C, variant);
        if variant == 0 {
            platform::write_u8(actor + 0x65E, 1);
        } else if variant == 1 {
            platform::write_u8(actor + 0x65E, platform::read_u8(0x8042_9CA0));
        }
        platform::write_u8(actor + 0x662, 0);
        platform::write_u32(actor + 0x62C, (flags >> 8) & 1);

        call_u32x9(
            0x800D_F860,
            (actor + 0x5D8) as u32,
            0x40,
            0x20,
            2,
            0x800,
            0,
            0,
            8,
            0x80,
        );

        let target = fn_806cff90();
        // observed: the C writes `FUN_806cff90(iVar5)`, but its export prints
        // no arguments and looks up type 0x1CF globally.
        if target == 0 {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D4D0));
        } else {
            fn_806cff80(actor, target);
            fn_806cf350(actor);
            fn_806cf250(actor);
            if variant == 2 {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D550));
            } else {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D510));
            }
        }
        next_state = 1;
    }
    next_state
}

/// Builds the default transform and binds the first visible part at `+0x488`.
///
/// # Original
/// `FUN_806CEFC0`, `0x806CEFC0`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cefc0_FUN_806cefc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; model part `+0x488`, angle `+0x650`,
///   pitch `+0x104`, colour/scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a 60-byte transform from the actor position, adds the model angle
/// `0x800DF890(+0x5D8)` to `+0x650`, writes the X and Z angles, then copies the
/// transform and the colour vector into the part adapter.
///
/// # Safety
/// `actor` must be live and the part adapter constructed.
///
/// # Confidence
/// high - the transform sequence and the two angle writes are explicit.
pub unsafe fn fn_806cefc0(actor: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        transform.as_mut_ptr() as u32,
    );

    let mut angle_x = crate::platform::GuestLocal::new( [(abi_call1!(0x800D_F890, actor + 0x5D8) as u16)
        .wrapping_add(platform::read_u16(actor + 0x650))]);
    abi_call2!(
        0x8016_ECB0,
        transform.as_mut_ptr() as u32,
        angle_x.as_mut_ptr() as u32
    );
    let mut angle_z = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(
        0x8016_EEF0,
        transform.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, actor + 0x488, transform.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + 0x488, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x488, 0);
}

/// Places the second visible part at `+0x4C8` between the actor and its target.
///
/// # Original
/// `FUN_806CF060`, `0x806CF060`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf060_FUN_806cf060.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; target selector `+0x5EC`, part `+0x4C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When target `0x80162D00(+0x5EC)` is nonzero, builds the mixed position
/// (actor X/Z, target Y), converts it with `0x80064AF0`/`0x801C0BD0`, writes
/// the three angles and copies the transform plus `+0xDC` into the part
/// adapter.
///
/// # Safety
/// `actor` must be live; the target pointer must be `0` or a live actor.
///
/// # Confidence
/// high - the mixed X/Y/Z sources and the three angle writes are explicit.
pub unsafe fn fn_806cf060(actor: usize) {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x5EC)) as usize;
    if target != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
            platform::read_f32(target + 0xB0),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1
        );

        let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            transform.as_mut_ptr() as u32,
        );
        abi_call2!(
            0x8016_EDD0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(1) as *mut u16) as u32
        );
        abi_call2!(
            0x8016_ECB0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(0) as *mut u16) as u32
        );
        abi_call2!(
            0x8016_EEF0,
            transform.as_mut_ptr() as u32,
            (angles.as_mut_ptr().add(2) as *mut u16) as u32
        );

        abi_call2!(0x8016_A170, actor + 0x4C8, transform.as_mut_ptr() as u32);
        abi_call2!(0x8016_A150, actor + 0x4C8, actor + 0xDC);
        abi_call2!(0x8016_A1A0, actor + 0x4C8, 0);
    }
}

/// Places the third visible part at `+0x508` from the cached scale block.
///
/// # Original
/// `FUN_806CF160`, `0x806CF160`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf160_FUN_806cf160.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; position `+0x5FC..+0x604`, scale
///   `+0x634`, part `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a transform from `+0x5FC..+0x604`, converts the angles with
/// `0x80064AF0`, writes X/Y/Z, and copies the transform and the scale vector
/// `{0x807CB44C, +0x634, 0x807CB44C}` into the part adapter.
///
/// # Safety
/// `actor` must be live and the part adapter constructed.
///
/// # Confidence
/// high - the vectors, angle order and three copies are explicit.
pub unsafe fn fn_806cf160(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x5FC),
        platform::read_f32(actor + 0x600),
        platform::read_f32(actor + 0x604),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    // observed: the C keeps local_50 = +0x634 between the two colour words,
    // forming the three-float scale vector passed to 0x8016A150 below.
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        platform::read_f32(actor + 0x634),
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );

    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        transform.as_mut_ptr() as u32,
    );
    abi_call2!(
        0x8016_EDD0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(1) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_ECB0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(0) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_EEF0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(2) as *mut u16) as u32
    );

    abi_call2!(0x8016_A170, actor + 0x508, transform.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, actor + 0x508, scale.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, actor + 0x508, 0);
}

/// Rebuilds the visible rope/cart attachment at `+0x50C`.
///
/// # Original
/// `FUN_806CF250`, `0x806CF250`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf250_FUN_806cf250.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; source object `+0x50C`, scale `+0x634`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Checks the source against the type descriptor `0x802F8FF0` with virtual
/// slot `+0x08`, builds an NW4R scene adapter with `0x8025C660`, resolves the
/// draw node through `0x8025C420`/`0x8023CC90`, enables it with `0x801C7100`,
/// and places the scaled node with `0x8025C470`/`0x801C0C60`/`0x8023CFA0`.
///
/// # Safety
/// `actor` must be live; the source object, if any, must expose the tested
/// virtual.
///
/// # Confidence
/// medium - the call sequence is explicit, but the overlapping C locals
/// (`local_80`/`local_84`, `auStack_48` and `auStack_78`) are reconstructed as
/// separate word buffers.
pub unsafe fn fn_806cf250(actor: usize) {
    let mut descriptor = crate::platform::GuestLocal::new( [0x802F_8FF0u32]);
    let mut source = platform::read_u32(actor + 0x50C) as usize;
    let mut matches = false;
    if source != 0 {
        if vmethod1(source, 0x08, descriptor.as_mut_ptr() as u32) != 0 {
            matches = true;
        }
    }
    if !matches {
        source = 0;
    }

    let mut adapter = crate::platform::GuestLocal::new( [0u32; 15]);
    abi_call3!(0x8025_C660, adapter.as_mut_ptr() as u32, source, 0);
    let mut draw_node = crate::platform::GuestLocal::new( [0u32; 2]);
    draw_node[0] = abi_call2!(0x8025_C420, adapter.as_mut_ptr() as u32, 0);
    let node = abi_call2!(0x8023_CC90, draw_node.as_mut_ptr() as u32, 0);
    abi_call3!(0x801C_7100, node, 1, 1);

    let mut scale_node = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, adapter.as_mut_ptr() as u32, 0));
    let mut vector = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        platform::read_f32(actor + 0x634),
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        vector.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (scale_node.as_mut_ptr() as *mut u32) as u32,
        0,
        vector.as_mut_ptr() as u32
    );
}

/// Computes the settled attach position and scale from the current target.
///
/// # Original
/// `FUN_806CF350`, `0x806CF350`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf350_FUN_806cf350.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; target selector `+0x5EC`, output
///   `+0x5FC..+0x604` and scale `+0x634`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the actor X into `+0x5FC`, offsets Y and Z by the target's Y
/// distance, and writes `+0x634` from the same distance scaled twice.
///
/// # Safety
/// `actor` must be live; the target pointer must be `0` or a live actor.
///
/// # Confidence
/// high - the three constants, the absolute difference and the four stores are
/// explicit.
pub unsafe fn fn_806cf350(actor: usize) {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x5EC)) as usize;
    let mut distance = platform::read_f32(crate::platform::rel(0x807C_B470));
    if target != 0 {
        distance = (crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - platform::read_f32(target + 0xB0)).abs();
    }
    let offset = platform::read_f32(crate::platform::rel(0x807C_B474)) * distance;
    let scale = distance * platform::read_f32(crate::platform::rel(0x807C_B478));
    let height = crate::game::layouts::DBaseActor::at(actor as usize).pos().z() - platform::read_f32(crate::platform::rel(0x807C_B468));

    platform::write_u32(actor + 0x5FC, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_f32(actor + 0x600, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + offset);
    platform::write_f32(actor + 0x604, height);
    platform::write_f32(actor + 0x634, scale);
}

/// Spawns the `Wm_en_burst_s` burst effect at the actor.
///
/// # Original
/// `FUN_806CF6A0`, `0x806CF6A0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf6a0_FUN_806cf6a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; effect origin `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016C890` with the effect name `0x807FA5FC` and a three-word
/// position whose Z comes from `0x807CB488`.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the string, position words and five arguments are explicit.
pub unsafe fn fn_806cf6a0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_B488)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_A5FCu32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Tweens the rider index and starts or finishes the two attached animations.
///
/// # Original
/// `FUN_806CF700`, `0x806CF700`, 380 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf700_FUN_806cf700.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; rider byte `+0x430`, previous index
///   `+0x614`, animation control `+0x57C`/`+0x60C`, part `+0x488`, layout
///   `+0x548`, animation blocks `+0x580`/`+0x5AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current player count through `0x8005F900`, starts or stops the
/// two animations with `0x80166EF0`, advances the visible part and clears the
/// animation control word when `0x80169020` reports completion.
///
/// # Safety
/// `actor` must be live and the animation blocks constructed.
///
/// # Confidence
/// medium - the control flow is explicit; `0x8005F900` prints no argument in
/// this C file, so the actor's `+0x430` rider byte is inferred as the slot.
pub unsafe fn fn_806cf700(actor: usize) {
    let rider = platform::read_u8(actor + 0x430) as i8;
    let mut count = 0u32;
    if rider != -1 {
        // observed: the C drops the index argument of 0x8005F900. The same
        // routine is called with a slot index in 0x806517C0; here the actor's
        // rider byte is the only candidate.
        let player = abi_call1!(0x8005_F900, rider as i32 as u32) as usize;
        let raw = platform::read_u32(player + 0x14D4) as u8 as i8;
        count = raw.wrapping_add(1) as u32;
    }

    let previous = platform::read_u8(actor + 0x614) as i8;
    if previous as i32 != count as i32 {
        if previous == 0 {
            platform::write_u8(actor + 0x57C, 1);
            platform::write_u32(actor + 0x60C, 1);
            fn_806cf6a0(actor);
        } else if count == 0 {
            platform::write_u8(actor + 0x57C, 3);
            platform::write_u32(actor + 0x60C, 2);
            fn_806cf6a0(actor);
        }
    }

    if platform::read_u32(actor + 0x60C) != 2 {
        // observed: `CONCAT44(0x43300000, count ^ 0x80000000)` minus the double
        // at 0x807CB480 is the compiler's unsigned-int-to-double conversion.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
            - read_f64(crate::platform::rel(0x807C_B480));
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + 0x580) as u32, 0);
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + 0x5AC) as u32, 0);
    }
    platform::write_u8(actor + 0x614, count as u8);

    if platform::read_u32(actor + 0x60C) != 0 {
        vmethod0(actor + 0x488, 0x1C);
        if abi_call1!(0x8016_9020, actor + 0x548) != 0 {
            if platform::read_u32(actor + 0x60C) == 2 {
                let home = platform::read_f32(crate::platform::rel(0x807C_B450));
                call_f32_u32x2(0x8016_6EF0, home, (actor + 0x580) as u32, 0);
                call_f32_u32x2(0x8016_6EF0, home, (actor + 0x5AC) as u32, 0);
            }
            platform::write_u32(actor + 0x60C, 0);
        }
    }
}

/// Loads `g3d/remo_lift_up.brres` and binds its three parts.
///
/// # Original
/// `FUN_806CF880`, `0x806CF880`, 676 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cf880_FUN_806cf880.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it (then `addi r3,r3,0x468`) is the actor,
///   and the epilogue `bl` was passed a literal `0` that never existed.
///
/// # Arguments
/// - `actor`: the `remo_lift_up` actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource accessor `+0x468`, loads the BRRES
/// (`0x807FA60C`) with the `remo_lift_up` name `0x807FA624`, builds the visible
/// part `+0x488` plus animation `+0x548`, the box part `+0x4C8` plus animation
/// `+0x5AC`, and the line part `+0x508`. The `change_mark` pane is
/// `0x807FA634`, the box pane `0x807FA640` and the line pane `0x807FA654`.
///
/// # Safety
/// `actor` must be live and the resource system initialised.
///
/// # Confidence
/// medium - every model name and call is explicit, but the overlapping C locals
/// (`local_2C`/`local_30` and `local_34`/`local_38`) are reconstructed as
/// adjacent word pairs.
pub unsafe fn fn_806cf880(actor: usize) {

    abi_call5!(
        0x8006_90C0,
        actor + 0x468,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_A624u32),
        crate::platform::rel(0x807F_A60Cu32)
    );
    platform::write_u32(actor + 0x484, holder);

    let model = abi_call2!(0x8023_9E30, actor + 0x484, crate::platform::rel(0x807F_A624u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x488,
        model_slot.as_mut_ptr() as u32,
        actor + 0x468,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x488);
    abi_call2!(0x8016_A000, actor + 0x488, actor + 0x454);

    let mark = abi_call2!(0x8023_A0B0, actor + 0x484, crate::platform::rel(0x807F_A634u32));
    // observed: `&local_2C` and `&local_30` overlap in the C; the two words
    // visible at each pointer are reconstructed as [model, model] and
    // [mark, model].
    let mut model_pair = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_pair = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x548,
        model_pair.as_mut_ptr() as u32,
        mark_pair.as_mut_ptr() as u32,
        actor + 0x468,
        0
    );
    let mut mark_slot = crate::platform::GuestLocal::new( [mark]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x548,
        actor + 0x488,
        mark_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B44C)),
        (actor + 0x488) as u32,
        (actor + 0x548) as u32,
    );

    let animated = abi_call2!(0x8023_A200, actor + 0x484, crate::platform::rel(0x807F_A624u32));
    let mut animated_pair = crate::platform::GuestLocal::new( [model, mark]);
    let mut animated_record = crate::platform::GuestLocal::new( [animated, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + 0x580,
        animated_pair.as_mut_ptr() as u32,
        animated_record.as_mut_ptr() as u32,
        actor + 0x468,
        0,
        1
    );
    let mut animated_slot = crate::platform::GuestLocal::new( [animated]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x580,
        actor + 0x488,
        animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x488, 0x18, (actor + 0x580) as u32);
    let home = platform::read_f32(crate::platform::rel(0x807C_B450));
    call_f32_u32x2(0x8016_6EF0, home, (actor + 0x580) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + 0x580) as u32, 0);

    let box_model = abi_call2!(0x8023_9E30, actor + 0x484, crate::platform::rel(0x807F_A640u32));
    let mut box_slot = crate::platform::GuestLocal::new( [box_model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x4C8,
        box_slot.as_mut_ptr() as u32,
        actor + 0x468,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x4C8);
    abi_call2!(0x8016_A000, actor + 0x4C8, actor + 0x45C);

    let box_animated = abi_call2!(0x8023_A200, actor + 0x484, crate::platform::rel(0x807F_A640u32));
    let mut box_pair = crate::platform::GuestLocal::new( [box_model, box_model]);
    let mut box_record = crate::platform::GuestLocal::new( [box_animated, box_model]);
    abi_call6!(
        0x8016_6830,
        actor + 0x5AC,
        box_pair.as_mut_ptr() as u32,
        box_record.as_mut_ptr() as u32,
        actor + 0x460,
        0,
        1
    );
    let mut box_animated_slot = crate::platform::GuestLocal::new( [box_animated]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x5AC,
        actor + 0x4C8,
        box_animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x4C8, 0x18, (actor + 0x5AC) as u32);
    call_f32_u32x2(0x8016_6EF0, home, (actor + 0x5AC) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + 0x5AC) as u32, 0);

    let line_model = abi_call2!(0x8023_9E30, actor + 0x484, crate::platform::rel(0x807F_A654u32));
    let mut line_slot = crate::platform::GuestLocal::new( [line_model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x508,
        line_slot.as_mut_ptr() as u32,
        actor + 0x468,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x508);
    abi_call1!(0x8006_90E0, actor + 0x468);
}

/// Collects which player slots still occupy the `remo_lift_up` actor.
///
/// # Original
/// `FUN_806CFD00`, `0x806CFD00`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cfd00_FUN_806cfd00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; rider list `+0x3E0`, slot words
///   `+0x618/+0x61C` per pair, height record `+0x5D8`/`+0x5E6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the rider list, marks the rider index reported by the entity's
/// virtual `+0x6C`, then compares the six-word slot array with the two actor
/// pairs and copies `+0x5E6` to `+0x5D8` when any pair changed.
///
/// # Safety
/// `actor` must be live; each list entity must expose the `+0x60` sub-object
/// with a valid virtual `+0x6C`.
///
/// # Confidence
/// medium - the C's `local_28[6]` overlaps the two pair reads; the Rust models
/// it as a six-word array and documents the reconstruction.
pub unsafe fn fn_806cfd00(actor: usize) {
    // observed: local_28 is a six-word array in the C; only [0..3] are cleared
    // explicitly and [2..5] are read back by the loop below. All six are
    // cleared here so no uninitialised word is read.
    let mut slots = [0i32; 6];

    let mut entry = platform::read_u32(actor + 0x3E0) as usize;
    while entry != 0 {
        let entity = platform::read_u32(entry + 4) as usize;
        let status = platform::read_u8(entity + 0x38C) as i8;
        if status == 1 || status == 2 {
            let sub_object = platform::read_u32(entity + 0x60) as usize;
            // observed: the C drops the receiver of the virtual call; the
            // sub-object at +0x60 is the only candidate.
            let index = platform::read_u8(vmethod0(sub_object, 0x6C) as usize) as i8;
            if index != -1 {
                let index = index as usize;
                if index < slots.len() {
                    slots[index] = 1;
                }
            }
        }
        entry = platform::read_u32(entry + 0x0C) as usize;
    }

    let mut changed = false;
    for pair in 0..2usize {
        let base = 2 + pair * 2;
        let slot_address = actor + 0x618 + pair * 8;
        let next_a = slots[base];
        let next_b = slots[base + 1];

        if platform::read_i32(slot_address) == 0 && next_a == 1 {
            changed = true;
        }
        if platform::read_i32(slot_address) == 1 && next_a == 0 {
            changed = true;
        }
        platform::write_i32(slot_address, next_a);

        if platform::read_i32(slot_address + 4) == 0 && next_b == 1 {
            changed = true;
        }
        if platform::read_i32(slot_address + 4) == 1 && next_b == 0 {
            changed = true;
        }
        platform::write_i32(slot_address + 4, next_b);
    }

    if changed {
        platform::write_u16(actor + 0x5D8, platform::read_u16(actor + 0x5E6));
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ceac0` at `0x806CEAC0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ceac0_FUN_806ceac0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_806ceac0(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ceb00` at `0x806CEB00` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ceb00_FUN_806ceb00.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_806ceb00(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Counts the live state-`1`/`2` children of an actor and accumulates their
/// status bits into a caller word.
///
/// # Original
/// - Ghidra: `FUN_806cfb30` at `0x806CFB30` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cfb30_FUN_806cfb30.c`
///
/// The export declares the body `void` and loses both arguments because the
/// prologue goes through `0x802DCD74` (`_savegpr_26`). The raw words show
/// `mr r27,r3` / `mr r28,r4` and `stw r30,0x0(r4)` immediately afterwards, so
/// `r3` is `this` and `r4` is the out word. The trailing `0x802DCDC0` is
/// `_restgpr_26`; it preserves `r3`, which the body sets to the counter with
/// `mr r3,r30`. Neither helper is emitted. The walk mirrors the already
/// translated [`fn_806d3680`] (same `+0x3E0` chain, `+0x0C` next, `+0x04`
/// actor, `+0x38C` kind, `0x8006EF40(actor + 0x1EC, 0)` probe,
/// `0x800656C0(actor, slot, flag)` dispatch).
///
/// # Arguments
/// * `this` - owner actor; child chain head `+0x3E0`, sign byte `+0x665`,
///   reported slot byte `+0x430`.
/// * `out` - caller word written at entry with `0` and then OR-ed with `1`,
///   `2` and `4`.
///
/// # Returns
/// The number of children seen in kind `1` or `2`.
///
/// # Side effects
/// Writes `out`, conditionally writes `+0x459` and `+0x34A` of the kind-`3`
/// children and the kind-`0`/id-`0x19B` children, and calls `0x800656C0` with
/// the owner's slot byte.
///
/// # Safety
/// `this`, `out` and every node of the `+0x3E0` chain must be live.
///
/// # Confidence
/// high - the kind dispatch (`cmpli 1`/`2`/`3` then the `kind == 0` fall-back),
/// the three `rlwinm`-mask tests (`MB 30` = `0x2`, `MB 26` = `0x20`,
/// `MB 25` = `0x40`), the `rlwinm 25,31,31` sign test on `+0x665`, the id
/// ladder `0x85` / `0x193` / `0x191` / `0x3C` / `0x19B` and the
/// `+ 0x807CB45C (-92.0) < 0x807CB450 (0.0)` fold were all re-read from the
/// raw words; `0x800656C0`'s second argument is the `extsb`-widened byte.
pub unsafe fn fn_806cfb30(this: usize, out: usize) -> u32 {
    platform::write_u32(out, 0);

    let bias = platform::read_f32(crate::platform::rel(0x807C_B45C)); // -92.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_B450)); // 0.0
    let mut count = 0u32;
    let mut node = platform::read_u32(this + 0x3E0) as usize;

    while node != 0 {
        let actor = platform::read_u32(node + 4) as usize;
        let kind = platform::read_u8(actor + 0x38C);
        if kind == 1 || kind == 2 {
            count += 1;
            let flags = platform::read_u32(actor + 0x10D4);
            if platform::read_u8(this + 0x665) & 0x80 == 0 && flags & 0x2 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 1);
            }
            if flags & 0x20 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 2);
            }
            if flags & 0x40 != 0 {
                platform::write_u32(out, platform::read_u32(out) | 4);
            }
        } else if kind == 3 {
            if abi_call2!(0x8006_EF40, actor + 0x1EC, 0) != 0 {
                let height = platform::read_f32(node + 0x24) + bias;
                platform::write_u8(actor + 0x459, (height < zero) as u8);

                let id = platform::read_u16(actor + 8);
                if id == 0x85 {
                    platform::write_u8(actor + 0x34A, platform::read_u8(actor + 0x34A) | 4);
                } else {
                    // observed: the C tests 0x193, then 0x191, then 0x3C.
                    let flag =
                        if id == 0x193 || id == 0x191 || id == 0x3C { 1 } else { 0 };
                    abi_call3!(
                        0x8006_56C0,
                        actor,
                        platform::read_u8(this + 0x430) as i8 as i32 as u32,
                        flag
                    );
                }
            }
        } else if kind == 0
            && platform::read_u16(actor + 8) == 0x19B
            && abi_call2!(0x8006_EF40, actor + 0x1EC, 0) != 0
        {
            platform::write_u8(actor + 0x34A, platform::read_u8(actor + 0x34A) | 4);
        }

        node = platform::read_u32(node + 0xC) as usize;
    }

    count
}

/// Applies the offset of one model node (`body`, `tire_R`, `tire_L`) to a
/// transform handle.
///
/// # Original
/// - Ghidra: `FUN_806cf400` at `0x806CF400` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cf400_FUN_806cf400.c`
///
/// # Arguments
/// * `this` - object whose `+4` word points at the configuration block that
///   holds the signed 16-bit angles at `+0x100`, `+0x102`, `+0x104` and `+0x656`.
/// * `_unused` - never read.
/// * `transform` - handle passed to the position accessors `0x80241710`
///   (read) and `0x80241AA0` (write).
/// * `model` - handle resolved through `0x8023B300` into a structure whose
///   `+8` word is an offset to the node name.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the model node position, adds an angle-derived delta to one component
/// and writes it back. `body` adjusts the second component, `tire_R`/`tire_L`
/// the first.
///
/// # Safety
/// `this+4` and the strings at `0x807FA5DC`/`0x807FA5E4`/`0x807FA5EC` must be
/// readable, and `transform` must be a live position handle.
///
/// # Confidence
/// high - the three node names, the offsets `0x100`/`0x102`/`0x104`/`0x656`,
/// the `-90`/`16384` angle-to-degree scaling (`(-90 * v) / 16384`, truncating
/// toward zero, with the sign of `v` flipped for `tire_L`) and the two
/// component slots are all literal. The `extsh`/`neg` pair at `0x806CF54C` is a
/// field-order quirk of the scratch decoder (`extsh r3,r0`, `neg r4,r3`); the
/// values used are the sign-extended halfword, not the pointer.
pub unsafe fn fn_806cf400(this: usize, _unused: usize, transform: usize, model: usize) {
    // unknown: 0x8023B300 resolves the model handle; `+8` is the offset of the
    // resource name, or 0 when the handle has none.
    let node = abi_call1!(0x8023_B300, model) as usize;
    let offset = platform::read_u32(node + 8) as usize;
    let name = if offset != 0 { node + offset } else { 0 };

    // unknown: 0x802E1AB4 is a string comparison; 0 means equal.
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5DCu32)) == 0 {
        let config = platform::read_u32(this + 4) as usize;
        // observed: the original also loads the signed halfwords at `+0x100`
        // and `+0x102` into a stack record that is never read again.
        let angle = platform::read_u16(config + 0x104) as i16 as i32;
        // observed: `(-90 * angle) / 16384`, truncated toward zero, then
        // converted to f32 (the `0x43300000` magic-double pair).
        let delta = ((-90 * angle) / 16384) as f32;

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8024_1710, transform, position.as_mut_ptr() as u32);
        position[1] += delta;
        abi_call2!(0x8024_1AA0, transform, position.as_ptr() as u32);
    }

    // observed: the node name is re-read before the two tyre comparisons.
    let offset = platform::read_u32(node + 8) as usize;
    let name = if offset != 0 { node + offset } else { 0 };
    let mut kind = 0u32;
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5E4u32)) == 0 {
        kind = 1;
    } else if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x807F_A5ECu32)) == 0 {
        kind = 2;
    }

    if kind != 0 {
        let config = platform::read_u32(this + 4) as usize;
        let raw = platform::read_u16(config + 0x656) as i16 as i32;
        // observed: `neg` + `extsh`, i.e. the 16-bit negation `tire_L` needs.
        let angle = if kind == 2 { (-raw) as i16 as i32 } else { raw };
        let delta = ((-90 * angle) / 16384) as f32;

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8024_1710, transform, position.as_mut_ptr() as u32);
        position[0] += delta;
        abi_call2!(0x8024_1AA0, transform, position.as_ptr() as u32);
    }
}
