//! `daWmPeach_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a course-side actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80776750` at `0x80776750` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776750_FUN_80776750.c`
///
/// # Arguments
/// * `actor` - writable actor storage, at least `0x21C` bytes.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, stores vtable
/// `0x808174B8` at `+0x60`, initialises the `+0x184` resource object, clears
/// `+0x1A0`, initialises the `+0x1A4` motion object and builds the two-slot
/// `0x38`-byte array at `+0x1E4` with constructor `0x806F0060` and destructor
/// `0x8064B270`.
///
/// # Safety
/// `actor` must be zeroed, aligned and large enough for the whole object.
///
/// # Confidence
/// high - the vtable, every offset and the five `0x802DC9A0` arguments are
/// literal. The `r4` descriptor is still live at the `0x80069020` call, so it
/// is forwarded exactly as the sibling constructor [`fn_807760b0`] does.
pub unsafe fn fn_80776750(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; Ghidra loses
    // its `this` argument, so the actor is passed explicitly.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_74B8));
    abi_call2!(0x8006_9020, actor + 0x184, crate::platform::rel(0x8081_74B8u32));
    platform::write_u32(actor + 0x1A0, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A4);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    actor
}


/// Loads the `peach` actor model and its two `Fly_wmap_B1` panes.
///
/// # Original
/// - Ghidra: `FUN_807769f0` at `0x807769f0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807769f0_FUN_807769f0.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; the object under construction is the incoming `r3` (`mr r24,r3`).
///
/// # Arguments
/// * `this` - the actor under construction, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `0x80817484` wrapper, loads `g3d/peach.brres` (`0x808174A0`)
/// and the `peach` model (`0x808174B0`), installs the model at `+0x1A4`,
/// fills the two `0x38`-stride pane records at `+0x1E4` from the names at
/// `0x80817488` (colour bytes at `0x807CF4B8`, clip time `0x807CF4C0`),
/// calls the model vtable slot `+0x18`, then [`fn_80776b50`]. Finishes with
/// `0x800F2A30` and `0x800690E0`.
///
/// # Safety
/// Must run on the target with the actor under construction.
///
/// # Confidence
/// high - every address, pool size and loop bound is literal.
pub unsafe fn fn_807769f0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x184,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_74B0u32),
        crate::platform::rel(0x8081_74A0u32)
    );
    platform::write_u32(this + 0x1A0, archive);
    let model = abi_call2!(0x8023_9E30, this + 0x1A0, crate::platform::rel(0x8081_74B0u32));
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        this + 0x1A4,
        model_word.as_mut_ptr() as u32,
        this + 0x184,
        0x20,
        1,
        0
    );
    for index in 0..2usize {
        let name = platform::read_u32(crate::platform::rel(0x8081_7488) + index * 4);
        let pane = abi_call2!(0x8023_A0B0, this + 0x1A0, name);
        let mut model_arg = crate::platform::GuestLocal::new( [model]);
        let mut pane_arg = crate::platform::GuestLocal::new( [pane]);
        let record = this + 0x1E4 + index * 0x38;
        abi_call5!(
            0x8016_50D0,
            record,
            model_arg.as_mut_ptr() as u32,
            pane_arg.as_mut_ptr() as u32,
            this + 0x184,
            0
        );
        platform::write_u8(record + 0x34, platform::read_u8(crate::platform::rel(0x807C_F4B8) + index));
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_F4C0)),
            record as u32,
        );
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_F4C0)),
            record as u32,
        );
    }
    vmethod1(this + 0x1A4, 0x18, (this + 0x1E4) as u32);
    crate::platform::in_frame(crate::platform::rel(0x8077_6B50u32), || fn_80776b50(this));
    abi_call1!(0x800F_2A30, this + 0x1A4);
    abi_call1!(0x8006_90E0, this + 0x184);
}

/// Places the `peach` actor's model from its position and three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_80776b50` at `0x80776b50` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776b50_FUN_80776b50.c`
///
/// # Arguments
/// * `this` - actor; position at `+0xAC..+0xB4`, angles at
///   `+0x100..+0x104`, matrix at `+0x7C`, model at `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the transform at `+0x7C` (`0x801C0BD0`), applies the three
/// angles (`0x8016EF50`), copies the matrix into the model (`0x8016A170`),
/// installs the parent transform (`0x8016A150`) and enables the draw adapter
/// (`0x8016A1A0`).
///
/// # Safety
/// The actor and its model must be live.
///
/// # Confidence
/// high - the position words are the lost `f32` arguments of `0x801C0BD0`
/// (the same shape as [`fn_80650d40`]); all other calls are literal.
pub unsafe fn fn_80776b50(this: usize) {
    // observed: the three position words are the lost arguments of 0x801C0BD0.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(this + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(this + 0x104));
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + 0x1A4, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A4, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A4, 0);
}

/// Clears the secondary pane pointer at `+0x258`.
///
/// # Original
/// - Ghidra: `FUN_80776c10` at `0x80776c10` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776c10_FUN_80776c10.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `this + 0x258` (the same slot the `LeftDoor` pane record
/// occupies in the `cobPeachCastle` actor).
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn fn_80776c10(this: usize) {
    platform::write_u32(this + 0x258, 0);
}

/// Tail-branches to [`fn_80776c10`].
///
/// # Original
/// - Ghidra: `FUN_80776c00` at `0x80776C00` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776c00_thunk_FUN_80776c10.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the body is the single tail branch `b 0x80776C10`.
pub unsafe fn fn_80776c00(this: usize) {
    fn_80776c10(this)
}

/// Dispatches virtual slot `0x14` on the `0x1A4` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_807769b0` at `0x807769B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807769b0_FUN_807769b0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x1A4`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x1A4) + 0x14)(this + 0x1A4)`.
///
/// # Safety
/// `this + 0x1A4` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_807769b0(this: usize) -> u32 {
    vmethod0(this + 0x1A4, 0x14);
    1
}

/// Binds the shared `+0x1A4` holder to one `0x38`-byte animation part.
///
/// # Original
/// - Ghidra: `FUN_80776C80` at `0x80776C80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776c80_FUN_80776c80.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor.
/// * `part` - part index; the part object is `this + part * 0x38 + 0x1E4`.
/// * `clip_rate` - rate applied to the shared `+0x1A4` holder.
/// * `part_rate` - rate applied to the part object through `0x801680E0`.
/// * `part_step` - step applied to the part object through `0x80168FE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets two speeds on the part animation, resets the `+0x1A4` holder, and
/// re-binds it to the part object.
///
/// # Safety
/// `this` must be live and `part` must index an existing part object.
///
/// # Confidence
/// high - the three `fmr` moves at `0x80776CA0..0x80776CA8` prove the float
/// argument rotation that Ghidra's `param_4`/`param_5` prototype hides.
pub unsafe fn fn_80776c80(
    this: usize,
    part: i32,
    clip_rate: f32,
    part_rate: f32,
    part_step: f32,
) {
    let part_object = this + part as usize * 0x38 + 0x1E4;

    // unknown: 0x8016_80E0/0x8016_8FE0 set the two animation speeds.
    call_f32_u32(0x8016_80E0, part_rate, part_object as u32);
    call_f32_u32(0x8016_8FE0, part_step, part_object as u32);
    abi_call2!(0x8016_8520, this + 0x1A4, 0);
    call_f32_u32x2(
        0x8016_9F80,
        clip_rate,
        (this + 0x1A4) as u32,
        part_object as u32,
    );
}
