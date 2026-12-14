//! `dWmPyCam1_c`: 5 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Returns the scenario-dependent boss phase id.
///
/// The global object at `0x8042A1A0` holds the mode word at `+0x240`. Mode `4`
/// returns `6` unless the staging word at `0x80C6C81C` is zero; mode `5`
/// returns `1` unless the word is one; every other mode returns `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c525a0`, address `0x80C525A0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c525a0_FUN_80c525a0.c`.
///
/// # Returns
/// `0`, `1` or `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The global at `0x8042A1A0` must point to a readable object.
///
/// # Confidence
/// medium - the phase ids and comparisons are exact; the meaning of the staging
/// byte is inferred.
pub unsafe fn fn_80c525a0() -> u32 {
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let mode = platform::read_i32(global + 0x240);
    let staging = platform::read_u32(crate::platform::rel(0x80C6_C81C));

    if mode == 4 {
        if staging != 0 {
            return 0;
        }
    } else if mode == 5 && staging != 1 {
        return 1;
    }
    6
}

/// Moves the actor along X against the target and updates the contact vector.
///
/// The function copies the two points to `+0x128..+0x13C`, asks the class slot
/// `+0x24` whether the points are acceptable, and, when they are, builds the
/// `+0xD0..+0xD8` contact vector, its length at `+0xF4`, and accumulates it
/// into `+0x10C..+0x114`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52730`, address `0x80C52730`, size 628 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52730_FUN_80c52730.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the side test is skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, possible feedback writes to
/// `+0x10C..+0x114`, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats and the class vtable at `+4` must be
/// valid.
///
/// # Confidence
/// medium - the branch tree and every arithmetic step are literal; the GQR
/// staging in the export is a spill of single-precision stores.
pub unsafe fn fn_80c52730(actor: usize, enabled: i32, from: usize, to: usize) {
    platform::write_u32(actor + 0x128, platform::read_u32(from));
    platform::write_u32(actor + 0x12C, platform::read_u32(from + 4));
    platform::write_u32(actor + 0x130, platform::read_u32(from + 8));
    platform::write_u32(actor + 0x134, platform::read_u32(to));
    platform::write_u32(actor + 0x138, platform::read_u32(to + 4));
    platform::write_u32(actor + 0x13C, platform::read_u32(to + 8));

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let from_x = platform::read_f32(from);
    if enabled == 0 || from_x == platform::read_f32(to) {
        if enabled != 0 {
            platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
            platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
            platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        if (mode != 0 || from_x <= platform::read_f32(actor + 0x24))
            && (mode != 1 || platform::read_f32(actor + 0x24) <= from_x)
        {
            let vtable = platform::read_u32(actor + 4) as usize;
            let function = platform::read_u32(vtable + 0x24) as usize;
            let accepted =
                platform::call3(function, actor as u32, from as u32, to as u32) as u8;
            platform::write_u8(actor + 0x140, accepted);

            if accepted != 0 {
                // The six contact components reset before the new vector.
                platform::write_f32(actor + 0xC4, zero);
                platform::write_f32(actor + 0xC8, zero);
                platform::write_f32(actor + 0xCC, zero);
                platform::write_f32(actor + 0xDC, zero);
                platform::write_f32(actor + 0xE0, zero);
                platform::write_f32(actor + 0xE4, zero);

                let mut dx;
                let mut dy;
                if platform::call1(0x800F_A150, from as u32) == 0 {
                    let mut edge = platform::read_f32(actor + 0x3C);
                    if edge <= from_x {
                        edge = platform::read_f32(actor + 0x24);
                    }
                    dy = platform::read_f32(from + 4) - platform::read_f32(actor + 0x28);
                    dx = from_x - edge;
                } else {
                    dy = zero;
                    dx = zero;
                }

                let dz = zero - platform::read_f32(actor + 0xE4);
                platform::write_f32(actor + 0xD0, dx);
                let dy_delta = dy - platform::read_f32(actor + 0xE0);
                let dx_delta = dx - platform::read_f32(actor + 0xDC);
                platform::write_f32(actor + 0xD4, dy);
                platform::write_f32(actor + 0xD8, zero);
                platform::write_u8(actor + 0xF8, 1);

                let mut delta = crate::platform::GuestLocal::new( [dx_delta, dy_delta, dz]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);
                let z_total = platform::read_f32(actor + 0x114) + zero;

                platform::write_f32(actor + 0xF4, length);
                platform::write_f32(
                    actor + 0x10C,
                    platform::read_f32(actor + 0x10C) + dx,
                );
                platform::write_f32(
                    actor + 0x110,
                    platform::read_f32(actor + 0x110) + dy,
                );
                platform::write_f32(actor + 0x114, z_total);
            }
        }
    } else {
        platform::write_u32(actor + 0x10C, platform::read_u32(0x8037_7DC8));
        platform::write_u32(actor + 0x110, platform::read_u32(0x8037_7DCC));
        platform::write_u32(actor + 0x114, platform::read_u32(0x8037_7DD0));
    }
}

/// Builds a position from the source block and the three offset points.
///
/// The X/Z words come from `source + 0x24`/`+0x2C`; the Y is
/// `a.y + (c.y - b.y)`. When `blend` is zero the point is first rebuilt by
/// [`fn_80c566f0`] and the Z is re-read from `a + 8`. The final Z always adds
/// `c.z - b.z`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c536f0`, address `0x80C536F0`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c536f0_FUN_80c536f0.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the `+0x24..+0x2C` position.
/// * `blend` - zero selects the [`fn_80c566f0`] rebuild.
/// * `a`, `b`, `c` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// All five pointers must address three readable/writable floats.
///
/// # Confidence
/// medium - the stores and the branch are literal; the vectors are passed as
/// raw word copies exactly as the export prints them.
pub unsafe fn fn_80c536f0(
    out: usize,
    source: usize,
    blend: i32,
    a: usize,
    b: usize,
    c: usize,
) {
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 4, platform::read_u32(source + 0x28));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
    platform::write_u32(out + 8, platform::read_u32(a + 8));

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_80c566f0(local.as_mut_ptr() as usize, source, a, b, c);
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out + 8, platform::read_u32(a + 8));
    }

    platform::write_f32(
        out + 8,
        platform::read_f32(out + 8)
            + (platform::read_f32(c + 8) - platform::read_f32(b + 8)),
    );
}

/// Integrates the local position and the two global accumulators.
///
/// The X/Y fields at `+0x24`/`+0x28` advance by the constant at `0x80C592B8`;
/// the Z field at `+0x2C` advances by the difference of the scene object's
/// fields at `+0xB4` and `+0xC0`, where the scene pointer is read from
/// `0x8042A1A0`. The same deltas are added to the globals at
/// `0x80C71170..0x80C71178`. A nonzero `update` dispatches vtable slot
/// `+0x4C` on the `+4` sub-object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52670`, address `0x80C52670`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52670_FUN_80c52670.c`.
///
/// # Arguments
/// * `this` - object with the `+0x24..+0x2C` position.
/// * `update` - nonzero to dispatch the `+0x4C` slot.
///
/// # Side effects
/// Six float accumulations and one optional virtual call.
///
/// # Safety
/// `this` and the three globals must be writable; the vtable at `+4` must be
/// valid when `update` is nonzero.
///
/// # Confidence
/// medium - every offset and store is literal; the receiver of the argument-less
/// virtual call is supplied as `this` from the vtable-at-`+4` shape.
pub unsafe fn fn_80c52670(this: usize, update: i32) {
    let step = platform::read_f32(crate::platform::rel(0x80C5_92B8));
    let scene = platform::read_u32(0x8042_A1A0) as usize;
    let z_step = platform::read_f32(scene + 0xB4) - platform::read_f32(scene + 0xC0);

    platform::write_f32(this + 0x24, platform::read_f32(this + 0x24) + step);
    platform::write_f32(this + 0x28, platform::read_f32(this + 0x28) + step);
    platform::write_f32(this + 0x2C, platform::read_f32(this + 0x2C) + z_step);
    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + z_step);

    if update != 0 {
        vcall1(this + 4, 0x4C, this as u32);
    }
}

/// Destroys an object through [`fn_80c55f30`], then releases it if asked.
///
/// Same shape as [`fn_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51ec0`, address `0x80C51EC0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51ec0_FUN_80c51ec0.c`.
///
/// # Confidence
/// high - byte-identical to [`fn_80c53800`] after relocation.
pub unsafe fn fn_80c51ec0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || fn_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}
