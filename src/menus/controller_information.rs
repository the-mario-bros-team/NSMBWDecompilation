//! `dControllerInformation_c`: 3 functions.
//!
//! Moved from `src/game/profile.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::profile::*;
use crate::game::layouts::{DControllerInformation};


/// Constructs a controller-information object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80500240` at `0x80500240` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500240_FUN_80500240.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x8006c420(); *(param_1+0x60) = &DAT_80502f60;
///   func_0x800c8950(param_1+0x70); *(param_1+0x208) = 0;`
///
/// # Arguments
/// - `param_1`: 0x210-byte object storage.
///
/// # Returns
/// `param_1`.
///
/// # Side effects
/// Runs the `main.dol` base constructor, replaces the `+0x60` vtable with
/// `0x80502F60`, constructs the embedded layout at `+0x70`, and clears the byte
/// at `+0x208`.
///
/// # Safety
/// `param_1` must point to writable storage of at least `0x209` bytes.
///
/// # Confidence
/// high - every store is observed; the base constructor argument is confirmed
/// in the `main.dol` export.
pub unsafe fn controller_information_ctor(param_1: usize) -> usize {
    let controller_information = DControllerInformation::at(param_1);
    // observed: 0x8006C420 takes the object in r3.
    call1(0x8006_C420, param_1 as u32);
    write_u32(param_1 + DControllerInformation::OFFSET_VPTR, crate::platform::rel(0x8050_2F60));
    call1(0x800C_8950, controller_information.layout().addr);
    controller_information.set_unk_208(0);
    param_1
}


// ---------------------------------------------------------------------------
// Controller-information overlay
// ---------------------------------------------------------------------------

/// Allocates and constructs a 0x210-byte controller-information object.
///
/// # Original
/// - Ghidra: `FUN_80500210` at `0x80500210` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500210_FUN_80500210.c`
/// - synthetic base: 0x80500000
/// - observed: `iVar1 = func_0x801628c0(0x210); if (iVar1 != 0)
///   FUN_80500240();`
///
/// # Arguments
/// None.
///
/// # Side effects
/// Calls the `main.dol` allocator `0x801628C0` (size `0x210`; it zero-fills the
/// block) and then [`controller_information_ctor`] on the result. The original
/// C omits the constructor argument because Ghidra lost `r3`; the allocator
/// return is the only live value at that point.
///
/// # Safety
/// The `main.dol` heap must be available.
///
/// # Confidence
/// medium - allocation and null test are observed; the argument is inferred
/// from the allocator result and the known constructor signature.
pub unsafe fn create_controller_information() -> usize {
    let object = call1(0x8016_28C0, 0x210);
    if object != 0 {
        controller_information_ctor(object as usize);
    }
    object as usize // r3: the new actor (the constructor returns it), or 0
}

/// Loads the `ControllerInformation` archive and binds its layout and three
/// animation groups.
///
/// The archive is `ControllerInformation/ControllerInformation.arc`, the layout
/// is `ControllerInformation_07.brlyt`, and the three `brlan` names are held in
/// the pointer arrays at `0x80502EC0`, `0x80502ED8` and `0x80502F08`.
///
/// # Original
/// - Ghidra: `FUN_805003a0` at `0x805003A0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805003a0_FUN_805003a0.c`
/// - synthetic base: 0x80500000
/// - observed: archive bind, virtual layout build at vtable `+0x14`, then
///   `0x800C8FB0`, `0x800C90F0` and `0x800C8F20` bind calls.
///
/// # Arguments
/// - `param_1`: controller-information object base.
///
/// # Returns
/// `true` when the archive bind succeeded, `false` otherwise.
///
/// # Side effects
/// Loads an archive and constructs/binds layout animations. On failure only the
/// archive probe has run.
///
/// # Safety
/// `param_1` must be a constructed controller-information object and the
/// archive must be present in the game's file system.
///
/// # Confidence
/// high - all call arguments and the early-out are observed. The individual
/// NW4R call semantics are named only at the level the C proves.
pub unsafe fn controller_information_load_layout(param_1: usize) -> bool {
    let controller_information = DControllerInformation::at(param_1);
    let layout = controller_information.layout().addr as usize;

    // unknown: 0x800C8CB0 is an archive/binding probe; its third argument is 0.
    let loaded = call3(0x800C_8CB0, layout as u32, crate::platform::rel(0x8050_2F10), 0) != 0;
    if loaded {
        let vtable = controller_information.layout().sub_vtable() as usize;
        let build = read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        // observed: virtual slot +0x14 builds the layout from the .brlyt name.
        call3(build, layout as u32, crate::platform::rel(0x8050_2F40), 0);

        // Three .brlan names: in2btn, loop2btn, hit2btn.
        call3(0x800C_8FB0, layout as u32, crate::platform::rel(0x8050_2EC0), 3);
        // Three pane names (A00_2btn_00) plus the table at 0x805020B0.
        call4(
            0x800C_90F0,
            layout as u32,
            crate::platform::rel(0x8050_2ED8),
            crate::platform::rel(0x8050_20B0),
            3,
        );
        // Two pane names (T_contInfo_00/01), table at 0x805020C0, count 2.
        call5(
            0x800C_8F20,
            layout as u32,
            crate::platform::rel(0x8050_2F08),
            crate::platform::rel(0x8050_20C0),
            0x68,
            2,
        );
    }
    loaded
}
