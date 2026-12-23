//! `dLiftAllhitDraw2_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{DLiftAllhitDraw2};
use crate::game::layouts::{DLiftAllhitDraw2Camera};


// ---------------------------------------------------------------------------
// 0x800BFD80
// ---------------------------------------------------------------------------

/// Places the lift twice: once at its own origin and once at the mirror point.
///
/// The first placement uses `this+0x1C` with the three floats at `this+0x453C`
/// and the `u16` at `+0x4548`, plus the three bytes at `+0x454A..+0x454C`.
/// When the game mode is `1`, x is shifted by the camera's `+0x8FEA0` float and
/// the second placement runs at `this+0x22AC`.
///
/// # Original
/// - Ghidra: `FUN_800bfd80` at `0x800BFD80` (200 bytes)
/// - Symbol: `dLiftAllhitDraw2_c::draw( void )`
/// - Evidence: `work/ghidra/main-gb/export/800bfd80_FUN_800bfd80.c`
/// - observed: `iVar6 = FUN_802dcd74();`, the `+0x454a`/`+0x454b`/`+0x454c`
///   byte loads, `sVar5 = *(short *)(iVar6 + 0x4548);`,
///   `FUN_800bfb10(iVar6 + 0x1c,iVar6 + 0x453c,...);`, the
///   `*(int *)(unaff_r13 + -0x5478) == 1` branch with the `+0x8fea0` shift and
///   the second `FUN_800bfb10(iVar6 + 0x22ac,...);`, then `FUN_802dcdc0();`.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two full cell placements.
///
/// # Safety
/// `this + 0x1C..+0x454C` must be readable and writable as described.
///
/// # Confidence
/// high - every load, branch and call is literal; only the arity comes from
/// the `0x802DCD74` prologue helper.
pub unsafe fn draw_800bfd80(this: usize) {
    let byte_a = DLiftAllhitDraw2::at(this).unk_454a();
    let byte_b = DLiftAllhitDraw2::at(this).unk_454b();
    let byte_c = DLiftAllhitDraw2::at(this).unk_454c();
    // observed: `lha r28,0x4548(r3)`: the angle travels sign-extended in r8.
    let angle = DLiftAllhitDraw2::at(this).unk_4548() as i32 as u32;
    // observed: `bl 0x800BFB10`, called through the game as the original does:
    // its callees (0x800BF7D0, 0x800BF970, 0x800BE880, 0x800BF6E0) each sit a
    // frame lower, and the model's calc reached from 0x800BE880 must see the
    // same stack.
    platform::call6(
        0x800B_FB10,
        (this + 0x1c) as u32,
        (this + DLiftAllhitDraw2::OFFSET_UNK_453C) as u32,
        byte_a as u32,
        byte_b as u32,
        byte_c as u32,
        angle,
    );
    if read_i32(G_GAME_MODE) == 1 {
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        let shift = DLiftAllhitDraw2Camera::at(camera).unk_8fea0();
        // observed: the shifted position is `r1 + 8`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            DLiftAllhitDraw2::at(this).unk_453c(),
            DLiftAllhitDraw2::at(this).unk_4540(),
            DLiftAllhitDraw2::at(this).unk_4544(),
        ]);
        // `fcmpo; bge`: anything not below the bound (NaN included) subtracts.
        if !(position[0] < read_f32(W100_F_68F0)) {
            position[0] -= shift;
        } else {
            position[0] += shift;
        }
        platform::call6(
            0x800B_FB10,
            (this + 0x22ac) as u32,
            position.as_mut_ptr() as u32,
            byte_a as u32,
            byte_b as u32,
            byte_c as u32,
            angle,
        );
    }
}
