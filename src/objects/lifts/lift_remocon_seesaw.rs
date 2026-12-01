//! `daLiftRemoconSeesaw_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0x560`-byte `remo_lift` actor in place.
///
/// # Original
/// `FUN_806D15A0`, `0x806D15A0`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d15a0_FUN_806d15a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object (at least `0x560` bytes).
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the base constructor, installs the temporary vtable `0x803073C0` and
/// then `0x807FAA14`, the interface table `0x807FAAF8`, the self pointer at
/// `+0x458`, the model accessor at `+0x460`, the NW4R model/clip blocks at
/// `+0x480`/`+0x4C0`, and the animation block at `+0x508`.
///
/// # Safety
/// `actor` must point to writable `0x560`-byte storage and the main.dol
/// constructors must be available.
///
/// # Confidence
/// high - every store and constructor call is explicit.
pub unsafe fn fn_806d15a0(actor: usize) -> usize {
    abi_call1!(0x8006_6FC0, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, 0x8030_73C0);
    abi_call1!(0x800D_B130, actor + 0x3D0);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_AA14));
    platform::write_u32(actor + 0x454, crate::platform::rel(0x807F_AAF8));
    platform::write_u32(actor + 0x458, actor as u32);
    abi_call1!(0x8006_9020, actor + 0x460);
    platform::write_u32(actor + 0x47C, 0);
    abi_call1!(0x8016_9CD0, actor + 0x480);
    abi_call1!(0x8016_8D10, actor + 0x4C0);
    platform::write_u32(actor + 0x4C0, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x4F8, 0);
    platform::write_u32(actor + 0x4FC, 0x8032_95D8);
    platform::write_u32(actor + 0x500, 0);
    platform::write_u32(actor + 0x504, 0);
    abi_call1!(0x8016_A5E0, actor + 0x508);
    platform::write_u32(actor + 0x524, 0);
    platform::write_u32(actor + 0x4FC, 0x8032_9548);
    actor
}

/// Resets the `+0x3D0` sub-object and reports success.
///
/// # Original
/// `FUN_806D18C0`, `0x806D18C0`, 40 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d18c0_FUN_806d18c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800DAED0` on the `+0x3D0` sub-object.
///
/// # Safety
/// `actor + 0x3D0` must be an initialised sub-object.
///
/// # Confidence
/// high - the single call and constant return are explicit.
pub unsafe fn fn_806d18c0(actor: usize) -> u32 {
    abi_call1!(0x800D_AED0, actor + 0x3D0);
    1
}

/// Rebuilds the `+0x7C` transform and pushes it into the model and colour
/// blocks of the `remo_lift` actor.
///
/// # Original
/// `FUN_806D1A90`, `0x806D1A90`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1a90_FUN_806d1a90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; position floats `+0xAC..+0xB4`, yaw
///   `+0x104`, matrix `+0x7C`, model `+0x480`, colour `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds `+0x7C` with `0x801C0BD0`, applies the yaw halfword with
/// `0x8016EEF0`, copies the matrix into the model with `0x8016A170`, applies
/// the colour with `0x8016A150`, and runs the model update `0x8016A1A0(_, 0)`.
///
/// # Safety
/// `actor` must be live and the two sub-objects initialised.
///
/// # Confidence
/// high - all four calls and the five source offsets are explicit.
pub unsafe fn fn_806d1a90(actor: usize) {
    let matrix = actor + 0x7C;
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        matrix as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, matrix, yaw.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + 0x480, matrix);
    abi_call2!(0x8016_A150, actor + 0x480, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x480, 0);
}

/// Loads `g3d/remo_lift.brres` and binds its pane, change mark and animation.
///
/// # Original
/// `FUN_806D1B10`, `0x806D1B10`, 440 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1b10_FUN_806d1b10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; accessor `+0x460`, resource `+0x47C`,
///   model `+0x480`, clip `+0x4C0`, animation `+0x4FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_remo_lift_807fa9ec` from `s_g3d_remo_lift_brres_807fa9d8`, binds
/// the model with priority `0x23`, adds the `change_mark` node, binds the
/// animation with the shared table `+0x454`, and leaves the resource accessor
/// in the released state.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the change-mark pane and every binding call are
/// explicit.
pub unsafe fn fn_806d1b10(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x460,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_A9ECu32),
        crate::platform::rel(0x807F_A9D8u32)
    );
    platform::write_u32(actor + 0x47C, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x47C, crate::platform::rel(0x807F_A9ECu32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x480,
        model_slot.as_mut_ptr() as u32,
        actor + 0x460,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x480);
    abi_call2!(0x8016_A000, actor + 0x480, actor + 0x454);

    let mark = abi_call2!(0x8023_A0B0, actor + 0x47C, crate::platform::rel(0x807F_A9F8u32));
    // observed: `&local_2C` and `&local_30` overlap in the C; the visible
    // words are reconstructed as [model, model] and [mark, model].
    let mut model_pair = crate::platform::GuestLocal::new( [model, model]);
    let mut mark_pair = crate::platform::GuestLocal::new( [mark, model]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x4C0,
        model_pair.as_mut_ptr() as u32,
        mark_pair.as_mut_ptr() as u32,
        actor + 0x460,
        0
    );
    let mut mark_slot = crate::platform::GuestLocal::new( [mark]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x4C0,
        actor + 0x480,
        mark_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_B510)),
        (actor + 0x480) as u32,
        (actor + 0x4C0) as u32,
    );

    let animated = abi_call2!(0x8023_A200, actor + 0x47C, crate::platform::rel(0x807F_A9ECu32));
    platform::write_u32(actor + 0x4F8, animated);
    let mut animated_pair = crate::platform::GuestLocal::new( [model, mark]);
    let mut animated_record = crate::platform::GuestLocal::new( [animated, model, mark]);
    abi_call6!(
        0x8016_6830,
        actor + 0x4FC,
        animated_pair.as_mut_ptr() as u32,
        animated_record.as_mut_ptr() as u32,
        actor + 0x460,
        0,
        1
    );
    let mut animated_slot = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x4F8)]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x4FC,
        actor + 0x480,
        animated_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x480, 0x18, (actor + 0x4FC) as u32);
    let home = platform::read_f32(crate::platform::rel(0x807C_B51C));
    call_f32_u32x2(0x8016_6EF0, home, (actor + 0x4FC) as u32, 0);
    call_f32_u32x2(0x8016_6F10, home, (actor + 0x4FC) as u32, 0);
    abi_call1!(0x8006_90E0, actor + 0x460);
}

/// Spawns the `Wm_en_burst_s` burst at the lift position.
///
/// # Original
/// `FUN_806D1CD0`, `0x806D1CD0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1cd0_FUN_806d1cd0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the effect spawner `0x8016C890` with the
/// `s_Wm_en_burst_s_807faa04` name and a three-word position whose Z comes from
/// the REL constant `0x807CB538`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the string, position fields and spawn call are explicit.
pub unsafe fn fn_806d1cd0(actor: usize) {
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_B538)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_AA04u32),
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Tracks which player rides the `remo_lift` and advances its animation.
///
/// # Original
/// `FUN_806D1D30`, `0x806D1D30`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1d30_FUN_806d1d30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; rider byte `+0x430`, previous count
///   `+0x554`, transition word `+0x538`, animation `+0x4FC`, model `+0x480`,
///   clip `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the rider's player object through `0x8005F900`, derives the rider
/// count from `player + 0x14D4`, starts or stops the animation, spawns the
/// burst through [`fn_806d1cd0`] on transitions, and clears `+0x538` when
/// `0x80169020` reports the clip finished.
///
/// # Safety
/// `actor` must be live; when `+0x430 != -1` the player table must contain that
/// slot.
///
/// # Confidence
/// medium - all branches and stores are explicit; `0x8005F900` prints no
/// argument in this C file, so the rider byte is passed as the slot
/// (`// observed:` the same convention as `0x806CF700` and `0x806517C0`).
pub unsafe fn fn_806d1d30(actor: usize) {
    let rider = platform::read_u8(actor + 0x430) as i8;
    let mut count = 0u32;
    if rider != -1 {
        // observed: the C drops the index argument of 0x8005F900.
        let player = abi_call1!(0x8005_F900, rider as i32 as u32) as usize;
        let raw = platform::read_u32(player + 0x14D4) as u8 as i8;
        count = raw.wrapping_add(1) as u32;
    }

    let previous = platform::read_u8(actor + 0x554) as i8;
    if previous as i32 != count as i32 {
        if previous == 0 {
            platform::write_u8(actor + 0x4F4, 1);
            platform::write_u32(actor + 0x538, 1);
            fn_806d1cd0(actor);
        } else if count == 0 {
            platform::write_u8(actor + 0x4F4, 3);
            platform::write_u32(actor + 0x538, 2);
            fn_806d1cd0(actor);
        }
    }

    if platform::read_u32(actor + 0x538) != 2 {
        // observed: `CONCAT44(0x43300000, count ^ 0x80000000)` minus the double
        // at 0x807CB530 is the compiler's unsigned-int-to-double conversion.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u64 ^ 0x8000_0000))
            - read_f64(crate::platform::rel(0x807C_B530));
        call_f32_u32x2(0x8016_6EF0, converted as f32, (actor + 0x4FC) as u32, 0);
    }
    platform::write_u8(actor + 0x554, count as u8);

    if platform::read_u32(actor + 0x538) != 0 {
        vmethod0(actor + 0x480, 0x1C);
        if abi_call1!(0x8016_9020, actor + 0x4C0) != 0 {
            if platform::read_u32(actor + 0x538) == 2 {
                let home = platform::read_f32(crate::platform::rel(0x807C_B51C));
                call_f32_u32x2(0x8016_6EF0, home, (actor + 0x4FC) as u32, 0);
            }
            platform::write_u32(actor + 0x538, 0);
        }
    }
}

/// Clamps the lift angle returned by the ground probe.
///
/// # Original
/// `FUN_806D1E70`, `0x806D1E70`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1e70_FUN_806d1e70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `remo_lift` actor; rider byte `+0x430`.
///
/// # Returns
/// A signed angle clamped to `-0x1A2B..=0x1A2C`. The out-of-range low value is
/// sign-extended `-0x1A2C` (`0xFFFFE5D4`).
///
/// # Side effects
/// Calls `0x800B3980` with the REL floats `0x807CB4F0`/`0x807CB4F4` and the
/// rider index.
///
/// # Safety
/// `actor` must be live and `0x800B3980` must accept the two-float prototype.
///
/// # Confidence
/// medium - the two clamps and both constants are explicit; the float
/// prototype is `// inferred:` from the `(double)` casts in the C.
pub unsafe fn fn_806d1e70(actor: usize) -> u32 {
    let angle = call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_B4F0)),
        platform::read_f32(crate::platform::rel(0x807C_B4F4)),
        platform::read_u8(actor + 0x430) as i8 as i32 as u32,
    ) as u16 as i16 as i32;
    if angle < 0x1A2C {
        if angle < -0x1A2B {
            0xFFFF_E5D4
        } else {
            angle as u32
        }
    } else {
        0x1A2C
    }
}

// ---------------------------------------------------------------------------
// Wave 122: 0x806D bucket, part 1 (0x806D1670..0x806D5A90)
// ---------------------------------------------------------------------------

/// Release helper: frees a heap object only when the caller asks for it.
///
/// # Original
/// - Ghidra: `FUN_806d1670` at `0x806D1670` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1670_FUN_806d1670.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage is returned to the heap.
///
/// # Returns
/// The same `object` pointer, as the C does.
///
/// # Side effects
/// Calls `0x802B9280` (the main.dol deallocator used by every release helper in
/// this file) when `object != 0` and `free > 0`. The export prints the call with
/// no argument because the prototype is unknown; `r3` still holds `object`.
///
/// # Safety
/// `object` must be a live heap block of this family.
///
/// # Confidence
/// high - the two guards, the single call and the returned pointer are literal;
/// the shape matches [`fn_806d4330`] without the interface teardown.
pub unsafe fn fn_806d1670(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Scales the signed `+0x430` byte through `0x800B3980`.
///
/// # Original
/// - Ghidra: `FUN_806d1ed0` at `0x806D1ED0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d1ed0_FUN_806d1ed0.c`
///
/// # Arguments
/// * `this` - object with the signed byte at `+0x430`.
///
/// # Returns
/// The callee's value.
///
/// # Side effects
/// Tail-calls `0x800B3980(5.0, 1.0, value)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `lbz`+`extsb`, the two `lfs` constants (`5.0f32`,
/// `1.0f32`) and the tail branch are literal.
pub unsafe fn fn_806d1ed0(this: usize) -> u32 {
    let value = platform::read_u8(this + 0x430) as i8 as i32;
    call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_B4F0)),
        platform::read_f32(crate::platform::rel(0x807C_B4F4)),
        value as u32,
    )
}

/// Initialises the variant-selected `remo_lift` sibling actor body.
///
/// # Original
/// - Ghidra: `FUN_806d16b0` at `0x806D16B0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d16b0_FUN_806d16b0.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `lhz r0,0x8(r3)` +
///   `cmpli cr0,0,r0,0x1FD` (so `0x1FD` is the tall variant), and the constant
///   pool base is `lis r31,0x807D` / `addi r31,r31,-0x4B20` = `0x807CB4E0`.
///
/// # Arguments
/// * `this` - live actor; colour `+0xDC..+0xE4`, collision `+0x1EC`/`+0x3D0`,
///   vtable holder `+0x394`, bounding block `+0x318..+0x344`.
///
/// # Returns
/// `1`, the success value the export returns.
///
/// # Side effects
/// Loads the `remo_lift` parts ([`fn_806d1b10`]), runs `0x80043CA0`, writes the
/// colour word `0x807CB510` (1.0) to `+0xDC/+0xE0/+0xE4`, clears `+0x104` and
/// `+0x412`, sets `+0x430` to `0xFF`, copies the main.dol byte `0x80429D28` to
/// `+0x41A`, installs the bounding box at `+0x3D0` (height `148.0` when the
/// halfword at `+8` is `0x1FD`, else `116.0`), sets `+0x438` to `32.0 + height`,
/// `+0x434` to `3`, calls virtual `+0x18` of the `+0x394` holder with
/// `0x8082D590`, and lifts `+0x340`/`+0x344` by the main.dol float
/// `0x8042BB08`.
///
/// # Safety
/// `this` must be a writable actor with a live `+0x394` holder and a valid
/// vtable slot `+0x18`; `0x8042BB08` and `0x80429D28` must be readable.
///
/// # Confidence
/// high - every store, the variant test and all eight pool constants are literal
/// (`0x807CB510`=1.0, `0x807CB514`=148.0, `0x807CB518`=116.0,
/// `0x807CB51C`=0.0, `0x807CB520`=8.0, `0x807CB524`=32.0, `0x807CB528`=96.0,
/// `0x807CB52C`=80.0); `0x800DB180` itself has no export, so only its
/// argument pattern is reproduced (the file's `call_f64x5_u32x5` shim).
pub unsafe fn fn_806d16b0(this: usize) -> u32 {
    // observed: the variant flag is latched before the two setup calls.
    let tall = platform::read_u16(this + 8) == 0x1FD;

    fn_806d1b10(this);
    abi_call1!(0x8004_3CA0, this);

    let colour = platform::read_f32(crate::platform::rel(0x807C_B510));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(colour);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(colour);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    platform::write_u8(this + 0x430, 0xFF);

    let height = if tall {
        platform::read_f32(crate::platform::rel(0x807C_B514))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_B518))
    };

    platform::write_u8(this + 0x41A, platform::read_u8(0x8042_9D28));

    // unknown: 0x800DB180 installs the bounding box +0x3D0 from five floats
    // and five words; f1/f2 = 0.0, f3 = 8.0, f4/f5 = +/- the variant height.
    call_f64x5_u32x5(
        0x800D_B180,
        platform::read_f32(crate::platform::rel(0x807C_B51C)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B51C)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_B520)) as f64,
        height as f64,
        -(height as f64),
        (this + 0x3D0) as u32,
        this as u32,
        0,
        1,
        0,
    );

    platform::write_u8(this + 0x412, 0);
    platform::write_f32(this + 0x438, platform::read_f32(crate::platform::rel(0x807C_B524)) + height);
    platform::write_u32(this + 0x434, 3);
    platform::write_u32(this + 0x43C, 0);
    vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D590));

    // observed: `lfs f2,0xffffbb08(r4)` with `lis r4,0x8043` is the main.dol
    // float 0x8042BB08, added to both upper bounds.
    let lift = platform::read_f32(0x8042_BB08);
    let zero = platform::read_f32(crate::platform::rel(0x807C_B51C));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(zero);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(zero);
    crate::game::layouts::DActor::at(this as usize).set_unk_340(platform::read_f32(crate::platform::rel(0x807C_B528)) + lift);
    crate::game::layouts::DActor::at(this as usize).set_unk_344(platform::read_f32(crate::platform::rel(0x807C_B52C)) + lift);
    1
}
