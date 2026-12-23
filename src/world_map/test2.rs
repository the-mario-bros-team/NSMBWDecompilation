//! `daWmTest2_c`: a test actor left in the world map code, 2 functions.
//!
//! Start at [`zero_position_floats_807c5e60`] (the constructor). The fields are typed by the
//! [`DaWmTest2`] view of guest memory (`layouts/worldmap/daWmTest2_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::GlobTbl80354e70;
use crate::game::layouts::{DaWmTest2, RetFBaseNw};
use super::engine::*;

/// Data table at `0x8035_4E70`, indexed by `bind_model_and_set_pose_807c5ea0`.
const TBL_80354E70: usize = 0x8035_4E70;


/// Zeroes the `+0xAC`, `+0xB0` and `+0xB4` floats, then runs `0x807C5EA0`.
///
/// # Original
/// - Ghidra: `FUN_807c5e60` at `0x807C5E60` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5e60_FUN_807c5e60.c`
///
/// # Arguments
/// * `this` - object whose three floats are cleared.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Three stores of `0x807D0BD8` (`0.0`) and the follow-up call.
///
/// # Safety
/// `this + 0xAC..+0xB7` must be writable.
///
/// # Confidence
/// high - the three stores, the zero constant and the `li r3,1` return are
/// literal.
pub unsafe fn zero_position_floats_807c5e60(this: usize) -> u32 {
    let test2 = DaWmTest2::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807D_0BD8));
    test2.set_unk_ac(zero);
    test2.set_unk_b0(zero);
    test2.set_unk_b4(zero);
    abi_call1!(crate::platform::rel(0x807C_5EA0), this);
    1
}

/// Allocates and constructs the `0x160`-byte `+0x138`-family object.
///
/// The factory half of the pair whose in-place constructor is the translated
/// [`da_wm_grid_ctor`]/[`da_wm_stop_ctor`] shape: `0x801628C0` supplies `0x160` bytes,
/// the shared base constructor `0x800F2710` runs on it, the class vtable
/// `0x80822858` is stored at `+0x60`, and the two members at `+0x138` and
/// `+0x154` are initialised. The only difference from those bodies is the
/// `+0x154` initialiser: this class uses `0x800D6CC0(member, 0)` instead of
/// `0x8016A2F0(member)`.
///
/// # Original
/// - Ghidra: `FUN_807c5e00` at `0x807C_5E00` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5e00_FUN_807c5e00.c`
///
/// # Arguments
/// None; the size is the immediate `li r3,0x160`.
///
/// # Returns
/// The new object, or `0` when the allocator answered null (the C tests
/// `iVar1 != 0` before the constructor calls).
///
/// # Side effects
/// Allocates `0x160` bytes and, on success, runs three constructors and writes
/// the vtable word.
///
/// # Safety
/// `0x801628C0` must be the live allocator and the class vtable
/// `0x80822858` must be a valid `+0x60` vtable for this class.
///
/// # Confidence
/// high - the allocation size, the vtable literal, both member offsets and all
/// three call targets are literal in the raw words; `0x800F2710` is entered
/// with `r3` still holding the allocated object, exactly as in
/// [`da_wm_grid_ctor`].
pub unsafe fn da_wm_test2_ctor() -> usize {
    let object = abi_call1!(F_BASE_NW, 0x160) as usize;
    let object_obj = RetFBaseNw::at(object);
    if object != 0 {
        abi_call1!(D_WM_ACTOR_CT, object);
        object_obj.set_unk_60(crate::platform::rel(0x8082_2858));
        abi_call1!(D_HEAP_ALLOCATOR_CT, object + 0x138);
        abi_call2!(D_PY_MDL_MNG_CT, object + 0x154, 0);
    }
    object
}

/// Binds the `+0x154` model holder from the slot-0 character table and plays
/// model frame `0xA9` with the `1.2`/`10.0`/`0.0` pose triple.
///
/// # Original
/// - Ghidra: `FUN_807c5ea0` at `0x807C5EA0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c5ea0_FUN_807c5ea0.c`
///
/// # Arguments
/// * `this` - object with the `+0x154` model holder and the `+0x158` model
///   pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D6DF0(this + 0x154, 0, byte, 0)`, where the byte is the low
/// 8 bits of `0x80354E70[*(0x80354E60)]` (the character of slot 0), then runs
/// the model's virtual slot `+0x5C` with `f1 = 0x807D0BDC` (`1.2`),
/// `f2 = 0x807D0BE0` (`10.0`), `f3 = 0x807D0BD8` (`0.0`), `r3 = model` and
/// `r4 = 0xA9`.
///
/// # Safety
/// `this` must be live, `*(this + 0x158)` must be a valid model, and the
/// `0x80354E60`/`0x80354E70` `main.dol` player tables must be initialised.
///
/// # Confidence
/// high - the table index chain, the `rlwinm ... 0,24,31` byte mask, the
/// `0x800D6DF0` argument order and the three `lfs` loads feeding
/// `f1/f2/f3` are literal; the pose-call shape matches the translated
/// `0x807C5E60` caller and `reapply_sub_player_animation_8077e5e0`.
pub unsafe fn bind_model_and_set_pose_807c5ea0(this: usize) {
    let test2 = DaWmTest2::at(this);
    let slot0_character = platform::read_u32(0x8035_4E60) as usize;
    let model_id = GlobTbl80354e70::at(TBL_80354E70).unk_0(slot0_character) & 0xFF;
    abi_call4!(D_PY_MDL_MNG_CREATE, this + 0x154, 0, model_id, 0);

    let model = test2.unk_158() as usize;
    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        platform::read_f32(crate::platform::rel(0x807D_0BDC)),
        platform::read_f32(crate::platform::rel(0x807D_0BE0)),
        platform::read_f32(crate::platform::rel(0x807D_0BD8)),
        model as u32,
        0xA9,
    );
}
