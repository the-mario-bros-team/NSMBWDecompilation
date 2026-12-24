//! `daObjSnow_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8071a400Interface};
use crate::game::bases::*;
use crate::game::layouts::{DaObjSnow};
use crate::game::layouts::{FBase};



/// Loads `g3d/env_snow.brres` in one of its two six-pane layouts.
///
/// # Original
/// `FUN_8071A400`, `0x8071A400`, 340 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071a400_FUN_8071a400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - snow environment object; accessor `+0x524`, resource `+0x540`,
///   geometry `+0x544`, variant byte `+0x17B6`, timer `+0x17C0`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// For variant `1` binds `wmy_bgsnow_5/4/3`; otherwise binds
/// `wmy_bgsnow_2/0/1`. It then sets the variant byte, timer and timer word.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both branches and all six pane names are explicit.
pub unsafe fn load_env_snow_8071a400(actor: usize) -> u32 {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjSnow::OFFSET_UNK_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8B68u32),
        crate::platform::rel(0x8080_8B54u32)
    );
    DaObjSnow::at(actor).set_unk_540(resource);

    if (FBase::at(actor).params() & 0xFF) == 1 {
        let pane5 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8B74u32));
        let pane4 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8B84u32));
        let pane3 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8B94u32));
        let mut p3 = crate::platform::GuestLocal::new( [pane3]);
        let mut p4 = crate::platform::GuestLocal::new( [pane4]);
        let mut p5 = crate::platform::GuestLocal::new( [pane5]);
        // observed: seven-argument geometry constructor at +0x544.
        platform::call7(
            0x8000_7BC0,
            (actor + DaObjSnow::OFFSET_UNK_544) as u32,
            p3.as_mut_ptr() as u32,
            p4.as_mut_ptr() as u32,
            p5.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + DaObjSnow::OFFSET_UNK_524) as u32,
        );
        DaObjSnow::at(actor).set_unk_17b6(1);
    } else {
        let pane2 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8BA4u32));
        let pane0 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8BB4u32));
        let pane1 = abi_call2!(0x8023_9F20, actor + DaObjSnow::OFFSET_UNK_540, crate::platform::rel(0x8080_8BC4u32));
        let mut p1 = crate::platform::GuestLocal::new( [pane1]);
        let mut p0 = crate::platform::GuestLocal::new( [pane0]);
        let mut p2 = crate::platform::GuestLocal::new( [pane2]);
        platform::call7(
            0x8000_7BC0,
            (actor + DaObjSnow::OFFSET_UNK_544) as u32,
            p1.as_mut_ptr() as u32,
            p0.as_mut_ptr() as u32,
            p2.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + DaObjSnow::OFFSET_UNK_524) as u32,
        );
        DaObjSnow::at(actor).set_unk_17b6(0);
    }
    DaObjSnow::at(actor).set_unk_17c0(platform::read_u32(crate::platform::rel(0x807C_CE98)));
    DaObjSnow::at(actor).set_unk_17c4(0);
    abi_call1!(0x8006_90E0, actor + DaObjSnow::OFFSET_UNK_524);
    1
}

/// Draw step of the snow: once per frame calls slot `+0x10` of the object at
/// `+0x544` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8071ad90` at `0x8071_AD90` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ad90_FUN_8071ad90.c`
///
/// # Arguments
/// * `this` - live actor; cached token `+0x538`, interface object `+0x544`.
///
/// # Returns
/// Always `1`, matching the `li r3,1` in the epilogue.
///
/// # Side effects
/// Reads the global frame token via `0x8016_A5D0()`; when it differs from
/// `+0x538`, dispatches interface slot `0x10` with `r3 = this + 0x544`.
///
/// # Safety
/// `this` must be live and `+0x544` must hold a valid interface object.
///
/// # Confidence
/// high - the `cmpl` of `+0x538` against the `call0` result, the slot `0x10`
/// load at the `+0x544` vtable and the constant `1` return are explicit.
pub unsafe fn resync_frame_interface_8071ad90(this: usize) -> u32 {
    let current = call0_ret(0x8016_A5D0);
    if DaObjSnow::at(this).unk_538() != current {
        let interface = DaObjSnow::at(this).unk_544() as usize;
        abi_call1!(ActUnk8071a400Interface::at(interface).unk_10() as usize, this + DaObjSnow::OFFSET_UNK_544);
    }
    1
}
