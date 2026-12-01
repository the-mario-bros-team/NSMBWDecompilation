//! `daWmNote_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `0x1A0`-byte sub-object pair of a course-side actor.
///
/// # Original
/// - Ghidra: `FUN_807760b0` at `0x807760B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807760b0_FUN_807760b0.c`
///
/// # Arguments
/// - `this`: object being constructed.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores the constant `0x808173C8`
/// into `+0x60`, passes the same constant to `0x80069020(this + 0x184, ..)`
/// and initialises `this + 0x1A0` through `0x8016A2F0`.
///
/// # Safety
/// `this` must point to zeroed storage of at least `0x1A0` bytes.
///
/// # Confidence
/// medium - the store order and every argument are literal; the three callees
/// are named by address only and `0x808173C8` is a `.data` descriptor.
pub unsafe fn fn_807760b0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_73C8));
    abi_call2!(0x8006_9020, this + 0x184, crate::platform::rel(0x8081_73C8u32));
    abi_call1!(0x8016_A2F0, this + 0x1A0);
    this
}


/// Resets the actor's interpolated pose to its current position.
///
/// # Original
/// - Ghidra: `FUN_80776360` at `0x80776360` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776360_FUN_80776360.c`
///
/// # Arguments
/// - `this`: actor; position `+0xAC..+0xB4`, pose target `+0x128..+0x134`,
///   reset flag `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1AC` and copies the three position floats plus the `50.0`
/// constant at `0x807CF480` into `+0x128..+0x134`.
///
/// # Safety
/// `this` must be a live actor with a readable position triple.
///
/// # Confidence
/// high - one flag store and four float copies, all offsets literal.
pub unsafe fn fn_80776360(this: usize) {
    platform::write_u8(this + 0x1AC, 0);
    platform::write_f32(this + 0x128, platform::read_f32(this + 0xAC));
    platform::write_f32(this + 0x12C, platform::read_f32(this + 0xB0));
    platform::write_f32(this + 0x130, platform::read_f32(this + 0xB4));
    platform::write_f32(this + 0x134, platform::read_f32(crate::platform::rel(0x807C_F480)));
}

/// Runs the world-map actor's `31`/`32` actions: a 60-frame approach to a scene
/// node followed by an idle countdown.
///
/// # Original
/// - Ghidra: `FUN_80776440` at `0x80776440` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776440_FUN_80776440.c`
///
/// # Arguments
/// * `this` - the 604-byte actor built by `0x80776750`; heading `+0x102`,
///   finished byte `+0x139`, active byte `+0x1AC`, phase `+0x1B0`, node id
///   `+0x1B4`, node position `+0x1B8..+0x1C0`, timer `+0x1C4` and position
///   `+0xAC..+0xB4`.
/// * `action` - `31`, `32`, any other value, or `-1` for "no transition".
/// * `flag` - non-zero runs the action's entry block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, heading, node id/position and timer, publishes `*this`
/// into `*(u32*)0x8042A284 + 0x5F0`, and may set `+0x139`.
///
/// # Safety
/// `this` must be live and `0x8042A18C`/`0x8042A1A0`/`0x8042A284` must be
/// initialised.
///
/// # Confidence
/// medium - all offsets, constants and the four call sites are literal;
/// `0x80772BD0` and `0x80160AE0` are address-named and the action ids are
/// `// inferred:` from their blocks.
pub unsafe fn fn_80776440(this: usize, action: i32, flag: i32) {
    let world = platform::read_u32(0x8042_A18C);
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let shared = platform::read_u32(0x8042_A284) as usize;

    if action == -1 {
        return;
    }

    if flag != 0 {
        if action == 31 {
            platform::write_u8(this + 0x1AC, 1);
            platform::write_f32(this + 0xAC, platform::read_f32(player + 0xAC));
            // observed: 0x807CF480 is 50.0f.
            platform::write_f32(this + 0xB0, platform::read_f32(player + 0xB0) + 50.0);
            platform::write_f32(this + 0xB4, platform::read_f32(player + 0xB4));
            // observed: 0xC000 is -90 degrees.
            platform::write_u16(this + 0x102, 0xC000);
            // unknown: 0x80772BD0 looks up a scene node id.
            let node = abi_call3!(crate::platform::rel(0x8077_2BD0), world, 1, 0xFFFF_FFFF);
            platform::write_u32(this + 0x1B4, node);
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(0x8010_0200, point.as_mut_ptr() as u32, world, node);
            platform::write_f32(this + 0x1B8, point[0]);
            // observed: 0x807CF484 is 10.0f.
            platform::write_f32(this + 0x1BC, point[1] + 10.0);
            platform::write_f32(this + 0x1C0, point[2]);
            platform::write_i32(this + 0x1C4, 60);
        } else if action == 32 {
            platform::write_u32(shared + 0x604, 1);
            platform::write_u32(shared + 0x5F4, 0);
            platform::write_u32(shared + 0x5F0, platform::read_u32(this));
            platform::write_u8(shared + 0x624, 0);
            platform::write_u32(shared + 0x608, 0);
            platform::write_i32(this + 0x1B0, 0);
        }
    }

    if action == 31 {
        if platform::read_i32(this + 0x1C4) > 0 {
            platform::write_i32(this + 0x1C4, platform::read_i32(this + 0x1C4) - 1);
        }
        if platform::read_i32(this + 0x1C4) == 0 {
            platform::write_u8(this + 0x139, 1);
        }
    } else if action == 32 {
        match platform::read_i32(this + 0x1B0) {
            0 => {
                let mut point = crate::platform::GuestLocal::new( [
                    platform::read_f32(this + 0x1B8),
                    platform::read_f32(this + 0x1BC),
                    platform::read_f32(this + 0x1C0),
                ]);
                // unknown: 0x80160AE0 steers the first vector toward the second
                // by `step`, bounded by `max`/`min`, and returns the remaining
                // distance. 0x807CF488 is 0.008f, 0x807CF484 10.0f,
                // 0x807CF48C 2.0f.
                let distance = call_f32x3_u32x2_f32(
                    0x8016_0AE0,
                    0.008,
                    10.0,
                    2.0,
                    (this + 0xAC) as u32,
                    point.as_mut_ptr() as u32,
                );
                // observed: the `cror 2,1,2` materialises `|d| >= eps`, so the
                // 60-frame countdown is armed only below 0x807CF490 (1.1920929e-7f).
                if !(distance.abs() >= 1.192_092_9e-7) {
                    platform::write_i32(this + 0x1C4, 60);
                    platform::write_i32(this + 0x1B0, 1);
                }
            }
            1 => {
                if platform::read_i32(this + 0x1C4) > 0 {
                    platform::write_i32(this + 0x1C4, platform::read_i32(this + 0x1C4) - 1);
                }
                if platform::read_i32(this + 0x1C4) == 0 {
                    platform::write_u8(this + 0x139, 1);
                }
            }
            _ => {}
        }
    } else {
        platform::write_u8(this + 0x139, 1);
    }
}

/// Loads `g3d_model.brres` and initialises the `+0x1A0` animation from it.
///
/// # Original
/// - Ghidra: `FUN_807762b0` at `0x807762B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807762b0_FUN_807762b0.c`
/// - Raw words: `addi r3,r3,388` is `this + 0x184`; `li r4,-1`, `li r6,0`,
///   `li r7,0x20` and `lwz r5,0x7c48(r4)` with `r4 = 0x8037`
///   (`0x80377C48`) are the five `0x800690C0` arguments;
///   `lwz r3,0xffffa038(r3)` with `r3 = 0x8043` is `0x8042A038` and `+4` is
///   its first field; `addi r5,r5,29616`/`addi r4,r31,29632` are
///   `0x808173B0` (`"g3d_model.brres"`) and `0x808173C0`; `addi r3,r1,12`
///   is the address of the local holding the `0x800DF180` result, which
///   `0x80239E30` reads; the write-back call is `0x8016A3A0` with
///   `(this+0x1A0, &slot, this+0x184, 0x20, 1, 0)`.
///
/// # Arguments
/// * `this` - actor with the resource block `+0x184` and the animation
///   `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x8016A3A0`,
/// `0x800F2A20`, `0x800690E0`.
///
/// # Safety
/// `0x8042A038` must be live and the resource block at `+0x184` initialised.
///
/// # Confidence
/// high - all six calls, both string/name addresses and the six-argument
/// write-back shape are literal; the `0x800DF180` result is passed by
/// address exactly as the raw `addi r3,r1,12` shows.
pub unsafe fn fn_807762b0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x184,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_73C0u32),
        crate::platform::rel(0x8081_73B0u32)
    );
    let mut binding = crate::platform::GuestLocal::new( [resource]);
    let object = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_9E30,
        binding.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_73C0u32)
    ));
    let object_address = (object.as_ptr() as *const u32) as u32;
    abi_call6!(
        0x8016_A3A0,
        this + 0x1A0,
        object_address,
        this + 0x184,
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, this + 0x1A0);
    abi_call1!(0x8006_90E0, this + 0x184);
}

/// Applies the model's halfword source angles and copies the transform to the
/// `+0x1A0` animation object.
///
/// # Original
/// - Ghidra: `FUN_80776390` at `0x80776390` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80776390_FUN_80776390.c`
/// - Raw words: identical to `0x8076D7F0` except that the last three calls
///   use `addi r3,r31,416`, i.e. `+0x1A0` instead of `+0x1A8`.
///
/// # Arguments
/// * `this` - actor with the position `+0xAC..+0xB4`, the matrix `+0x7C`,
///   the source angles `+0x100..+0x104`, the colour `+0xDC` and the
///   animation object `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150` and
/// `0x8016A1A0`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A0` initialised.
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_8076d7f0`] with the `+0x1A0`
/// animation target read out of the raw words.
pub unsafe fn fn_80776390(this: usize) {
    let source_x = platform::read_u16(this + 0x100);
    let source_y = platform::read_u16(this + 0x102);
    let source_z = platform::read_u16(this + 0x104);

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra printed only the matrix pointer.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );

    // observed: each local is a two-halfword slot; the C sets only element 0.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, this + 0x1A0, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A0, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A0, 0);
}
