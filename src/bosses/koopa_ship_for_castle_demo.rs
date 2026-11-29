//! `daKoopaShipForCastleDemo_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `KoopaShip` model actor and its six callback tables.
///
/// # Original
/// `FUN_806BF680`, `0x806bf680`, 564 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bf680_FUN_806bf680.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the object whose address arrives in `r3`; the export prints a
///   `void` prototype because `0x802DCD64` is a register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs vtable `0x807F74A8` at
/// `+0x60`, builds the `+0x524` accessor, `+0x544` animation,
/// `+0x584` transform and six `0x802DC9A0` callback tables at
/// `+0x5D8`, `+0x63C`, `+0x6A0`, `+0x734`, `+0x7C8` and `+0x85C`, each
/// followed by an `0x800E8130` block.
///
/// # Safety
/// `actor` must point to the whole object (the body writes through `+0x8BC`)
/// and the main.dol constructors must be available.
///
/// # Confidence
/// high - every table, vtable and constructor call is explicit; the class name
/// is `// inferred:` from the `KoopaShip` BRRES loaded by [`fn_806bfb80`].
pub unsafe fn fn_806bf680(actor: usize) {
    // observed: 0x802DCD64 saves the callee-saved registers and leaves the
    // incoming object pointer in r3; the C uses that value as `iVar1`.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_74A8));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call1!(0x8016_8D10, actor + 0x584);
    platform::write_u32(actor + 0x584, crate::platform::rel(0x807E_3E98));

    platform::write_u32(actor + 0x5C8, 0x8035_0068);
    platform::write_u32(actor + 0x5C4, (actor + 0x5C8) as u32);
    platform::write_u32(actor + 0x5C0, 0);
    platform::write_u32(actor + 0x5CC, (actor + 0x5BC) as u32);
    platform::write_u32(actor + 0x5D0, 0);
    platform::write_u32(actor + 0x5D4, 0);
    platform::write_u32(actor + 0x5BC, crate::platform::rel(0x807E_DF98));
    // unknown: 0x802DC9A0 builds a callback table (stride 0x18).
    abi_call5!(
        0x802D_C9A0,
        actor + 0x5D8,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + 0x608);

    platform::write_u32(actor + 0x62C, 0x8035_0068);
    platform::write_u32(actor + 0x628, (actor + 0x62C) as u32);
    platform::write_u32(actor + 0x624, 0);
    platform::write_u32(actor + 0x630, (actor + 0x620) as u32);
    platform::write_u32(actor + 0x634, 0);
    platform::write_u32(actor + 0x638, 0);
    platform::write_u32(actor + 0x620, crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x63C,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + 0x66C);

    platform::write_u32(actor + 0x694, (actor + 0x684) as u32);
    platform::write_u32(actor + 0x690, 0x8035_0068);
    platform::write_u32(actor + 0x68C, (actor + 0x690) as u32);
    platform::write_u32(actor + 0x688, 0);
    platform::write_u32(actor + 0x698, 0);
    platform::write_u32(actor + 0x69C, 0);
    platform::write_u32(actor + 0x684, crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x6A0,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + 0x700);

    platform::write_u32(actor + 0x728, (actor + 0x718) as u32);
    platform::write_u32(actor + 0x724, 0x8035_0068);
    platform::write_u32(actor + 0x720, (actor + 0x724) as u32);
    platform::write_u32(actor + 0x71C, 0);
    platform::write_u32(actor + 0x72C, 0);
    platform::write_u32(actor + 0x730, 0);
    platform::write_u32(actor + 0x718, crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x734,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + 0x794);

    platform::write_u32(actor + 0x7BC, (actor + 0x7AC) as u32);
    platform::write_u32(actor + 0x7B8, 0x8035_0068);
    platform::write_u32(actor + 0x7B4, (actor + 0x7B8) as u32);
    platform::write_u32(actor + 0x7B0, 0);
    platform::write_u32(actor + 0x7C0, 0);
    platform::write_u32(actor + 0x7C4, 0);
    platform::write_u32(actor + 0x7AC, crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x7C8,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + 0x828);

    platform::write_u32(actor + 0x850, (actor + 0x840) as u32);
    platform::write_u32(actor + 0x84C, 0x8035_0068);
    platform::write_u32(actor + 0x848, (actor + 0x84C) as u32);
    platform::write_u32(actor + 0x844, 0);
    platform::write_u32(actor + 0x854, 0);
    platform::write_u32(actor + 0x858, 0);
    platform::write_u32(actor + 0x840, crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x85C,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + 0x8BC);
    // observed: 0x802DCDB0 is a compiler register-restore thunk; omitted.
}
