//! `dWmPyCam2_c`: 10 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Per-frame update for the `0x80C53C60` effect body.
///
/// If the global object's `+0xB4` lies between this object's `+0x68` and
/// `+0x5C` bounds, the delta against the global `+0xC0` is added to `+0x2C`.
/// The body then calls two virtual slots (`+0x80`, then `+0x54` with the first
/// result), steps the interval object at `+0x7C`, integrates the three
/// velocities `+0x94/+0x98/+0x9C` into `+0x24/+0x28/+0x2C`, updates the `+0x74`
/// flag word through `0x80C56240`, and copies the integrated position to
/// `+0x0C/+0x10/+0x14`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53c60`, address `0x80C53C60`, size 356 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53c60_FUN_80c53c60.c`.
///
/// # Arguments
/// * `this` - effect/interval object; its own vtable pointer lives at `+0x04`.
///
/// # Side effects
/// The global `0x8042A1A0` object is read, never written. Two virtual calls,
/// one interval step and five position stores.
///
/// # Safety
/// The global object and the `+0x04` vtable must be live.
///
/// # Confidence
/// medium - the virtual slots and interval helper are exact, but the roles of
/// the global object and of `0x80C56240` are inferred from the field layout.
pub unsafe fn fn_80c53c60(this: usize) {
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let sample = platform::read_f32(global + 0xB4);
    let inside = platform::read_f32(this + 0x68) <= sample
        && sample <= platform::read_f32(this + 0x5C);
    if inside {
        let delta = sample - platform::read_f32(global + 0xC0);
        platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + delta);
    }

    let handle = vcall1(this + 0x04, 0x80, this as u32);
    vcall2(this + 0x04, 0x54, this as u32, handle);
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(this + 0x7C));

    platform::write_f32(this + 0x24, platform::read_f32(this + 0x24) + platform::read_f32(this + 0x94));
    platform::write_f32(this + 0x28, platform::read_f32(this + 0x28) + platform::read_f32(this + 0x98));
    platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + platform::read_f32(this + 0x9C));

    platform::call3(
        crate::platform::rel(0x80C5_6240),
        this as u32,
        1,
        platform::read_u8(this + 0xA4) as u32,
    );

    platform::write_u32(this + 0x0C, platform::read_u32(this + 0x24));
    platform::write_u32(this + 0x10, platform::read_u32(this + 0x28));
    platform::write_u32(this + 0x14, platform::read_u32(this + 0x2C));
}

/// Resolves a hit between the segment at `+0x128`/`+0x134` and the world.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c543b0`, address `0x80C543B0`, size 244 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c543b0_FUN_80c543b0.c`.
///
/// # Arguments
/// * `magnitude` - signed impulse magnitude; its absolute value is stored.
/// * `actor` - object with the embedded collider at `+4` and the two segment
///   endpoints `+0x128`/`+0x134`.
/// * `direction` - three-word vector copied to `+0x11C/+0x120/+0x124`.
///
/// # Side effects
/// Sets flag bit `8` through `0x80C56240`, calls collider slot `+0x24`,
/// writes the result byte `+0x140`, and on a hit stores the magnitude at
/// `+0x118`, the direction, the relative offset `+0xB8..+0xC0`, and clears
/// `+0x285/+0x286`.
///
/// # Safety
/// The collider vtable and the two endpoints must be initialized.
///
/// # Confidence
/// high - the collider call and all stores are literal.
pub unsafe fn fn_80c543b0(magnitude: f64, actor: usize, direction: usize) {
    if platform::read_u32(actor + 0x78) & 8 != 0 {
        platform::call3(crate::platform::rel(0x80C5_6240), actor as u32, 8, 1);
    }

    let hit = vcall3(
        actor + 4,
        0x24,
        actor as u32,
        (actor + 0x128) as u32,
        (actor + 0x134) as u32,
    );
    platform::write_u8(actor + 0x140, hit as u8);

    if hit as u8 != 0 {
        platform::write_f32(actor + 0x118, magnitude.abs() as f32);
        platform::write_u32(actor + 0x11C, platform::read_u32(direction));
        platform::write_u32(actor + 0x120, platform::read_u32(direction + 4));
        platform::write_u32(actor + 0x124, platform::read_u32(direction + 8));
        platform::write_f32(
            actor + 0xB8,
            platform::read_f32(actor + 0x134) - platform::read_f32(actor + 0xC),
        );
        platform::write_f32(
            actor + 0xBC,
            platform::read_f32(actor + 0x138) - platform::read_f32(actor + 0x10),
        );
        platform::write_f32(
            actor + 0xC0,
            platform::read_f32(actor + 0x13C) - platform::read_f32(actor + 0x14),
        );
        platform::write_u8(actor + 0x286, 0);
        platform::write_u8(actor + 0x285, 0);
    }
}

/// Runs the scene phase transition and publishes the flash block.
///
/// The function copies the player position into `+0x3C/+0x48`, copies it into
/// `+0x54/+0x60`, sets the staging byte `0x80C6C81C` to `4`, and selects one of
/// the phases `0`/`2`/`3`/`4` from the three scene tables. The fallback is
/// phase `5`, which either announces a discard through `0x8079A350` or snaps
/// the actor back to its base position. Staging `5`/`6` is chosen when the
/// `+0x60` scene word is already set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53860`, address `0x80C53860`, size 1024 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53860_FUN_80c53860.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r27,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Many `f32` position copies, the staging word, `0x80C71158..0x80C71178`
/// zeroes, the `+0x6C/+0x78` class slots, and a final
/// [`fn_80c508f0`] call on `+0x7C`.
///
/// # Safety
/// The manager, the scene tables and the actor must be live.
///
/// # Confidence
/// medium - the nested discovery chain and all constants are literal; the
/// scene tables' row meaning is inferred from their masks.
pub unsafe fn fn_80c53860(actor: usize) {
    let manager = platform::read_u32(0x8042_A18C) as usize;
    let row = platform::read_i32(manager + 0x338C) as isize;
    let scene = (manager as isize + row * 0xBF8 + 0x1A0) as usize;
    let stage = (manager as isize + row * 0x16518 + 0x3394) as usize;
    let other = platform::read_u32(0x8042_A1A0) as usize;

    platform::call2(0x800F_1040, scene as u32, (actor + 0x3C) as u32);
    platform::call2(0x800F_1160, scene as u32, (actor + 0x48) as u32);

    let raised_y = platform::read_f32(actor + 0x44) + 130.0; // 0x80C592D8
    let dropped_z = platform::read_f32(actor + 0x50) + -100.0; // 0x80C592DC

    platform::write_u32(actor + 0x54, platform::read_u32(actor + 0x3C));
    platform::write_u32(actor + 0x58, platform::read_u32(actor + 0x40));
    platform::write_f32(actor + 0x5C, raised_y);
    platform::write_u32(actor + 0x60, platform::read_u32(actor + 0x48));
    platform::write_u32(actor + 0x64, platform::read_u32(actor + 0x4C));
    platform::write_f32(actor + 0x68, dropped_z);
    platform::write_u32(actor + 0x24, platform::read_u32(actor + 0x3C));
    platform::write_u32(actor + 0x28, platform::read_u32(actor + 0x40));
    platform::write_u32(actor + 0x2C, platform::read_u32(actor + 0x44));

    platform::write_u32(crate::platform::rel(0x80C6_C81C), 4);

    if platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0x60) == 0 {
        let slot = platform::read_u32(other + 0x22C);
        let mut phase = 5i32;

        if platform::call3(0x800F_57A0, stage as u32, slot, 4) != 0
            && (platform::call2(0x800F_10B0, scene as u32, 0) != 0
                || platform::call2(0x800F_10B0, scene as u32, 1) != 0)
        {
            phase = 0;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 8) != 0
            && platform::call2(0x800F_10B0, scene as u32, 2) != 0
        {
            phase = 2;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x10) != 0
            && platform::call2(0x800F_10B0, scene as u32, 3) != 0
        {
            phase = 3;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x20) != 0
            && platform::call2(0x800F_10B0, scene as u32, 4) != 0
        {
            phase = 4;
        }

        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        if phase != 5 {
            platform::call3(
                0x800F_10D0,
                scene as u32,
                phase as u32,
                point.as_mut_ptr() as u32,
            );
            platform::write_f32(actor + 0x24, point[0]);
            platform::write_f32(actor + 0x28, point[1]);
            platform::write_f32(actor + 0x2C, point[2]);

            let vtable = platform::read_u32(actor + 4) as usize;
            let function = platform::read_u32(vtable + 0x6C) as usize;
            platform::call1(function, actor as u32);
        }

        if platform::call1(crate::platform::rel(0x8079_A350), other as u32) == 0 {
            if phase == 5 {
                if platform::call2(crate::platform::rel(0x8079_A4B0), other as u32, slot) == 0 {
                    let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
                    let vtable = platform::read_u32(actor + 4) as usize;
                    let function = platform::read_u32(vtable + 0x78) as usize;
                    platform::call2(
                        function,
                        fallback.as_mut_ptr() as u32,
                        actor as u32,
                    );
                    platform::write_f32(actor + 0x24, fallback[0]);
                    platform::write_f32(actor + 0x28, fallback[1]);
                    platform::write_f32(actor + 0x2C, fallback[2]);
                } else {
                    platform::write_u32(actor + 0x24, platform::read_u32(actor + 0x3C));
                    platform::write_u32(actor + 0x28, platform::read_u32(actor + 0x40));
                    platform::write_u32(actor + 0x2C, platform::read_u32(actor + 0x44));
                }
            }
        } else {
            let zero = platform::read_u32(crate::platform::rel(0x80C5_92B8));
            platform::write_u32(crate::platform::rel(0x80C7_1158), zero);
            platform::write_u32(crate::platform::rel(0x80C7_115C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1160), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1164), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1168), zero);
            platform::write_u32(crate::platform::rel(0x80C7_116C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1170), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1174), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1178), zero);
            platform::write_u32(crate::platform::rel(0x80C6_C81C), 5);
        }
    } else {
        let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
        let vtable = platform::read_u32(actor + 4) as usize;
        let function = platform::read_u32(vtable + 0x78) as usize;
        platform::call2(function, fallback.as_mut_ptr() as u32, actor as u32);
        platform::write_f32(actor + 0x24, fallback[0]);
        platform::write_f32(actor + 0x28, fallback[1]);
        platform::write_f32(actor + 0x2C, fallback[2]);
        platform::write_u32(crate::platform::rel(0x80C6_C81C), 6);
    }

    fn_80c508f0(0.2, 15.0, 1.0, 0.05, actor + 0x7C);
}

/// Moves the actor by the manager's velocity and notifies the owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53f90`, address `0x80C53F90`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53f90_FUN_80c53f90.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24..+0x2C`.
/// * `notify` - non-zero runs the `+4` vtable slot `+0x4C`.
///
/// # Side effects
/// Adds the manager `+0xAC - +0xB8` delta to the actor X and the three
/// `0x80C71170..0x80C71178` accumulators.
///
/// # Safety
/// The manager at `0x8042A1A0` and the actor vtable must be live.
///
/// # Confidence
/// high - the only non-zero delta and all five writes are literal.
pub unsafe fn fn_80c53f90(actor: usize, notify: i32) {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let delta_x = platform::read_f32(manager + 0xAC) - platform::read_f32(manager + 0xB8);

    let y = platform::read_f32(actor + 0x28) + zero;
    let z = platform::read_f32(actor + 0x2C) + zero;

    platform::write_f32(actor + 0x24, platform::read_f32(actor + 0x24) + delta_x);
    platform::write_f32(actor + 0x28, y);
    platform::write_f32(actor + 0x2C, z);

    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + delta_x);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + zero);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + zero);

    if notify != 0 {
        let vtable = platform::read_u32(actor + 4) as usize;
        let function = platform::read_u32(vtable + 0x4C) as usize;
        platform::call1(function, actor as u32);
    }
}

/// Builds an interpolated position and applies the source offset.
///
/// The function copies `source + 0x24..0x2C` into `out`, replaces the X with
/// `x`, and, when `blend` is zero, rebuilds the point through
/// [`fn_80c566f0`]. The final X is then shifted by `end_x - start_x`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55220`, address `0x80C55220`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55220_FUN_80c55220.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the base position `+0x24..+0x2C`.
/// * `blend` - zero selects the [`fn_80c566f0`] rebuild path.
/// * `base`, `start`, `end` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out` and calls [`fn_80c566f0`] on the blend
/// path.
///
/// # Safety
/// All four pointers must address three readable floats and `out` must be
/// writable.
///
/// # Confidence
/// medium - the call order and the final offset are literal; the helper is
/// now [`fn_80c566f0`].
pub unsafe fn fn_80c55220(
    out: usize,
    source: usize,
    blend: i32,
    base: usize,
    start: usize,
    end: usize,
) {
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 4, platform::read_u32(source + 0x28));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
    platform::write_u32(out, platform::read_u32(base));

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_80c566f0(
            local.as_mut_ptr() as usize,
            source,
            base,
            start,
            end,
        );
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out, platform::read_u32(base));
    }

    platform::write_f32(
        out,
        platform::read_f32(out) + (platform::read_f32(end) - platform::read_f32(start)),
    );
}

/// Returns the phase id selected by the current scene mode.
///
/// Mode `2` selects phase `4` unless the staging word is already `4`; mode `3`
/// selects phase `5` unless the staging word is already `5`; every other case
/// selects phase `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53ec0`, address `0x80C53EC0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53ec0_FUN_80c53ec0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `4`, `5` or `6`.
///
/// # Side effects
/// Reads the manager at `0x8042A1A0` and the staging word at `0x80C6C81C`.
///
/// # Safety
/// The manager pointer must be live.
///
/// # Confidence
/// high - the mode tests and the three results are literal.
pub unsafe fn fn_80c53ec0() -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let mode = platform::read_i32(manager + 0x240);
    if mode == 2 {
        if platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 4 {
            return 4;
        }
    } else if mode == 3 && platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 5 {
        return 5;
    }
    6
}

/// Constructs the `owner == 2` effect object.
///
/// Runs the shared initializer [`fn_80c55db0`] with owner `2`, then replaces the
/// sub-object vtable at `+0x04` with `0x80C6C650`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c537c0`, address `0x80C537C0`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c537c0_FUN_80c537c0.c`.
///
/// # Arguments
/// * `this` - object to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole initializer block and the vtable at `+0x04`.
///
/// # Safety
/// `this` must cover every field written by [`fn_80c55db0`].
///
/// # Confidence
/// high - the owner constant and the vtable word are literal.
pub unsafe fn fn_80c537c0(this: usize) -> usize {
    platform::in_frame(crate::platform::rel(0x80C5_5DB0u32), || fn_80c55db0(this, 2));
    platform::write_u32(this + 0x04, crate::platform::rel(0x80C6_C650));
    this
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53800`, address `0x80C53800`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53800_FUN_80c53800.c`.
///
/// # Arguments
/// * `this` - object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls [`fn_80c55f30`]`(this, 0)` and, when `free_it > 0`, `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn fn_80c53800(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Copies a three-float point and clamps its Z between two bounds.
///
/// The point is copied verbatim first. When the upper bound at `+0x44` is
/// below the copied Z, Z is replaced by that bound; when the lower bound at
/// `+0x50` is above Z, Z is replaced by the lower bound.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53e80`, address `0x80C53E80`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53e80_FUN_80c53e80.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `bounds` - object with the upper bound at `+0x44` and lower at `+0x50`.
/// * `point` - pointer to the three-float source.
///
/// # Side effects
/// Three stores, plus at most two Z corrections.
///
/// # Safety
/// `point + 12` and `bounds + 0x54` must be readable, `out + 12` writable.
///
/// # Confidence
/// high - the copy, both comparisons and both clamp stores are literal; the
/// export's `(float)` cast on the Z word is the `lfs` at `0x80C53E80`.
pub unsafe fn fn_80c53e80(out: usize, bounds: usize, point: usize) {
    let z = platform::read_f32(point + 8);
    let y = platform::read_f32(point + 4);
    let x = platform::read_f32(point);
    platform::write_f32(out, x);
    platform::write_f32(out + 4, y);
    platform::write_f32(out + 8, z);

    let upper = platform::read_f32(bounds + 0x44);
    if upper < z {
        platform::write_f32(out + 8, upper);
    }
    let lower = platform::read_f32(bounds + 0x50);
    if lower <= platform::read_f32(out + 8) {
        return;
    }
    platform::write_f32(out + 8, lower);
}

/// Copies a travel segment and updates the contact vector.
///
/// The function copies the two points into `+0x128..+0x13C`. When `enabled` is
/// zero or the two Z coordinates match, it optionally clears
/// `+0x10C..+0x114`, gates on the staging word `0x80C6C81C` (`5`/`4` against
/// the limit `+0x2C`), and asks the class slot `+0x24` whether the points are
/// acceptable. When they are, it builds the `+0xD0..+0xD8` contact vector, its
/// length at `+0xF4` through `0x801C14C0`, and accumulates it into
/// `+0x10C..+0x114`. If `0x800FA1D0` rejects the point, the vertical/horizontal
/// deltas fall back to the actor's `+0x44`/`+0x2C`/`+0x28` limits. When the two
/// points differ the X component of the contact vector is zero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c54050`, address `0x80C54050`, size 864 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c54050_FUN_80c54050.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the Z equality and reset tests are skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, the contact vector and length writes,
/// possible accumulator updates, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats, the class vtable at `+4` must be valid,
/// and `0x800FA1D0`/`0x801C14C0` must accept the values.
///
/// # Confidence
/// medium - the branch tree, every arithmetic step and both mode constants are
/// literal; the export's GQR staging is paired-single register noise, the roles
/// of `0x800FA1D0` and the class check are inferred, and the sibling
/// [`fn_80c52730`] shows the same contact shape with different offsets.
pub unsafe fn fn_80c54050(actor: usize, enabled: i32, from: usize, to: usize) {
    platform::write_u32(actor + 0x128, platform::read_u32(from));
    platform::write_u32(actor + 0x12C, platform::read_u32(from + 4));
    platform::write_u32(actor + 0x130, platform::read_u32(from + 8));
    platform::write_u32(actor + 0x134, platform::read_u32(to));
    platform::write_u32(actor + 0x138, platform::read_u32(to + 4));
    platform::write_u32(actor + 0x13C, platform::read_u32(to + 8));

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // observed: 0.0
    let from_x = platform::read_f32(from);
    let from_z = platform::read_f32(from + 8);

    if enabled == 0 || from_z == platform::read_f32(to + 8) {
        if enabled != 0 {
            platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
            platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
            platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        if (mode != 5 || from_z <= platform::read_f32(actor + 0x2C))
            && (mode != 4 || platform::read_f32(actor + 0x2C) <= from_z)
        {
            let same_point = from_x == platform::read_f32(to)
                && platform::read_f32(from + 4) == platform::read_f32(to + 4)
                && from_z == platform::read_f32(to + 8);

            let accepted = if same_point {
                platform::write_u8(actor + 0x140, 1);
                true
            } else {
                let vtable = platform::read_u32(actor + 4) as usize;
                let function = platform::read_u32(vtable + 0x24) as usize;
                let verdict =
                    platform::call3(function, actor as u32, from as u32, to as u32) as u8;
                platform::write_u8(actor + 0x140, verdict);
                verdict != 0
            };

            if accepted {
                // The six contact components reset before the new vector.
                platform::write_f32(actor + 0xC4, zero);
                platform::write_f32(actor + 0xC8, zero);
                platform::write_f32(actor + 0xCC, zero);
                platform::write_f32(actor + 0xDC, zero);
                platform::write_f32(actor + 0xE0, zero);
                platform::write_f32(actor + 0xE4, zero);

                let mut dy = zero;
                let mut dz = zero;
                if platform::call1(0x800F_A1D0, from as u32) == 0 {
                    dy = platform::read_f32(from + 4) - platform::read_f32(actor + 0x28);
                    dz = if platform::read_f32(actor + 0x44) <= from_z {
                        from_z - platform::read_f32(actor + 0x44)
                    } else {
                        from_z - platform::read_f32(actor + 0x2C)
                    };
                }

                let dx = if same_point {
                    platform::read_f32(from) - platform::read_f32(actor + 0x24)
                } else {
                    zero
                };
                let dx_delta = dx - platform::read_f32(actor + 0xDC);
                let dy_delta = dy - platform::read_f32(actor + 0xE0);
                let dz_delta = dz - platform::read_f32(actor + 0xE4);

                platform::write_f32(actor + 0xD0, dx);
                platform::write_f32(actor + 0xD4, dy);
                platform::write_f32(actor + 0xD8, dz);
                platform::write_u8(actor + 0xF8, 1);

                let mut delta = crate::platform::GuestLocal::new( [dx_delta, dy_delta, dz_delta]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);

                platform::write_f32(actor + 0xF4, length);
                platform::write_f32(
                    actor + 0x10C,
                    platform::read_f32(actor + 0x10C) + dx,
                );
                platform::write_f32(
                    actor + 0x110,
                    platform::read_f32(actor + 0x110) + dy,
                );
                platform::write_f32(
                    actor + 0x114,
                    platform::read_f32(actor + 0x114) + dz,
                );
            }
        }
    } else {
        platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
        platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
        platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
    }
}
