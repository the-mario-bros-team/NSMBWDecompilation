//! `dSequenceBG_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{SequenceBgRelArray};
use crate::game::bases::*;
use crate::game::layouts::{DSequenceBG};
use crate::game::layouts::{SequenceBgRow4};


/// Constructs the `dSelectPlayer_c` screen object.
///
/// Installs the class vtable at `+0x60`, constructs the NW4R layout object at
/// `+0x74`, and clears the state byte at `+0x27C`.
///
/// # Original
/// `FUN_8063FFA0`, `0x8063FFA0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063ffa0_FUN_8063ffa0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - zeroed screen storage.
///
/// # Returns
/// The same `screen` pointer.
///
/// # Side effects
/// Calls `0x8006C420`, writes the vtable at `+0x60`, constructs the layout at
/// `+0x74` with `0x800C8950`, and clears `+0x27C`.
///
/// # Safety
/// `screen` must be writable for at least `0x280` bytes and zeroed enough for
/// the layout constructor.
///
/// # Confidence
/// high - every store and both calls are explicit; the class name comes from
/// the adjacent `dSelectPlayer_c` registration strings.
pub unsafe fn sequence_bg_construct(screen: usize) -> usize {
    let sequence_bg = DSequenceBG::at(screen);
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, screen);
    platform::write_u32(screen + DSequenceBG::OFFSET_VPTR, crate::platform::rel(0x807E_1A08));
    abi_call1!(0x800C_8950, screen + DSequenceBG::OFFSET_LAYOUT);
    sequence_bg.set_unk_27c(0);
    screen
}


/// Loads and binds the `sequenceBG` layout for the `dSelectPlayer_c` screen.
///
/// Calls `0x800C8CB0` with the archive name `sequenceBG/sequenceBG.arc`; when
/// that succeeds it loads `sequenceBG_00.brlyt` through virtual slot `+0x14`
/// of the layout object at `+0x74` (whose vtable word is at `+0x7C`), binds the
/// nine `sequenceBG_00_inWindow.brlan` animations, binds `A00_Window` with the
/// data at `0x807C8180`, stores the returned handle at `+0x20C`, and binds the
/// 0x1B `P_BG50` panes into the array at `+0x210`.
///
/// # Original
/// `FUN_80640180`, `0x80640180`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/80640180_FUN_80640180.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - constructed `dSelectPlayer_c` object.
///
/// # Returns
/// `true` when the archive loaded, `false` otherwise.
///
/// # Side effects
/// Loads the archive/layout/animations, writes `+0x20C`, and fills the pane
/// array at `+0x210`.
///
/// # Safety
/// `screen`, its layout at `+0x74`, and the NW4R archive API must be valid.
///
/// # Confidence
/// high - the archive, layout, animation and pane strings are explicit. The
/// names of the NW4R helpers are left as addresses.
pub unsafe fn load_sequence_bg_layout_80640180(screen: usize) -> bool {
    let sequence_bg = DSequenceBG::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DSequenceBG::OFFSET_LAYOUT, crate::platform::rel(0x807E_18D0u32), 0);
    if loaded != 0 {
        // observed: vtable word is at +0x7C while `this` is +0x74.
        let vtable = sequence_bg.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, screen + DSequenceBG::OFFSET_LAYOUT, crate::platform::rel(0x807E_18ECu32), 0);
        abi_call3!(0x800C_8FB0, screen + DSequenceBG::OFFSET_LAYOUT, crate::platform::rel(0x807E_16CCu32), 9);
        abi_call4!(
            0x800C_90F0,
            screen + DSequenceBG::OFFSET_LAYOUT,
            crate::platform::rel(0x807E_1750u32),
            crate::platform::rel(0x807C_8180u32),
            9
        );
        let handle = abi_call1!(0x8000_7220, screen + DSequenceBG::OFFSET_LAYOUT);
        sequence_bg.set_unk_20c(handle);
        abi_call4!(
            0x800C_8E40,
            screen + DSequenceBG::OFFSET_LAYOUT,
            crate::platform::rel(0x807E_1864u32),
            screen + 0x210,
            0x1B
        );
    }
    loaded != 0
}

/// Loads the `sequenceBGTexture` masks and applies them to the select-screen
/// panes.
///
/// The function walks the null-terminated texture-name table at `0x807E1970`
/// (`msk_BG50.tpl`, `msk_BG40.tpl`, ... `msk_cloud.tpl`). For each entry it
/// clears a 136-byte stack buffer, appends `sequenceBGTexture/` and the entry
/// name, loads the texture through `0x800DF180`, selects the pane object with
/// the parallel index table at `0x807C81A4`, invokes virtual slot `+0x68` on
/// it, and attaches the texture to the heap object returned by `0x802B3300`.
///
/// # Original
/// `FUN_80640240`, `0x80640240`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/80640240_FUN_80640240.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - constructed select-screen object. Ghidra lost the argument
///   because the body starts with the outlined `0x802DCD6C` register save.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads up to seven textures and writes the pane objects at
/// `screen + 0x210 + index * 4`.
///
/// # Safety
/// `screen`, the layout pane array at `+0x210`, the texture tables and the
/// resource manager at `0x8042A038` must be live.
///
/// # Confidence
/// medium - the loop, string tables and call sequence are explicit; the exact
/// roles of `0x800046B4`, `0x802E1A68`, `0x802B3300`, `0x802B4C60` and virtual
/// slot `+0x68` are inferred from shape.
pub unsafe fn apply_sequence_bg_masks_80640240(screen: usize) {
    // observed: 0x802DCD6C/0x802DCDB8 are the outlined register save/restore
    // pair; Ghidra's `iVar1` is the incoming `screen` in r3.
    let mut name = crate::platform::GuestLocal::new( [0u8; 136]);
    let mut index = 0usize;

    loop {
        let texture_name = SequenceBgRelArray::at(crate::platform::rel(0x807E_1970)).unk_0(index as usize);
        if texture_name == 0 {
            break;
        }

        abi_call3!(0x8000_46B4, name.as_mut_ptr() as u32, 0, 100);
        abi_call3!(
            0x802E_1A68,
            name.as_mut_ptr() as u32,
            crate::platform::rel(0x807E_19F4u32),
            99
        );
        abi_call3!(
            0x802E_1A68,
            name.as_mut_ptr() as u32,
            texture_name,
            99
        );

        let texture = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x807E_19E0u32),
            name.as_mut_ptr() as u32
        );

        let pane_index = SequenceBgRelArray::at(crate::platform::rel(0x807C_81A4)).unk_0(index as usize) as usize;
        let pane = SequenceBgRow4::at(screen + pane_index * 4).unk_210() as usize;
        let material = vmethod0(pane, 0x68);

        let heap = abi_call1!(0x802B_3300, material);
        abi_call3!(0x802B_4C60, heap, texture, 0);

        index += 1;
    }
}
