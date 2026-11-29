//! `daKameckForCastleDemo_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises a `0x968`-byte object in place with three model holders, two
/// callback tables, a sound emitter and an animation controller.
///
/// # Original
/// `FUN_806AB6E0`, `0x806ab6e0`, 472 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ab6e0_FUN_806ab6e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`fn_806ab680`].
///
/// # Returns
/// Nothing. The C reads `this` through the `0x802DCD68` register-save thunk.
///
/// # Side effects
/// Calls the actor base constructor `0x80094E80`; writes the vtable
/// `0x807F3FF0` at `+0x60`; builds the accessor `+0x524`, model holders
/// `+0x544`/`+0x5BC`, transforms `+0x584`/`+0x5FC` (vtable `0x807E3E98`), two
/// interface blocks at `+0x644` and `+0x6C0` with `0x18`-stride callback
/// tables (`0x80685B50`/`0x80685BA0`, counts 3 and 7), `0x800E8130` at
/// `+0x6A8` and `+0x784`, the transform at `+0x79C`, and the sound/animation
/// object at `+0x8B4` with its `0x807F4308`/`0x807F42C8` vtables, constants
/// and `8`-stride callback table at `+0x928` (6 entries,
/// `0x806AB8C0`/`0x806AB8E0`).
///
/// # Safety
/// `actor` must point to a whole writable object and all base/NW4R helpers
/// must be initialised.
///
/// # Confidence
/// high - every table geometry, vtable and field offset is explicit; the
/// class name is `// unknown:`.
pub unsafe fn fn_806ab6e0(actor: usize) {
    // observed: 0x802DCD68 supplies `this`; omitted.
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_3FF0));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call1!(0x8016_8D10, actor + 0x584);
    platform::write_u32(actor + 0x584, crate::platform::rel(0x807E_3E98));
    abi_call1!(0x8016_9CD0, actor + 0x5BC);
    abi_call1!(0x8016_8D10, actor + 0x5FC);
    platform::write_u32(actor + 0x5FC, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x650, 0x8035_0068);
    platform::write_u32(actor + 0x64C, (actor + 0x650) as u32);
    platform::write_u32(actor + 0x648, 0);
    platform::write_u32(actor + 0x654, (actor + 0x644) as u32);
    platform::write_u32(actor + 0x658, 0);
    platform::write_u32(actor + 0x65C, 0);
    platform::write_u32(actor + 0x644, crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x660,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        3
    );
    abi_call1!(0x800E_8130, actor + 0x6A8);
    platform::write_u32(actor + 0x6D0, (actor + 0x6C0) as u32);
    platform::write_u32(actor + 0x6CC, 0x8035_0068);
    platform::write_u32(actor + 0x6C8, (actor + 0x6CC) as u32);
    platform::write_u32(actor + 0x6C4, 0);
    platform::write_u32(actor + 0x6D4, 0);
    platform::write_u32(actor + 0x6D8, 0);
    platform::write_u32(actor + 0x6C0, crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x6DC,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        7
    );
    abi_call1!(0x800E_8130, actor + 0x784);
    abi_call1!(0x802D_7AA0, actor + 0x79C);
    platform::write_u32(actor + 0x79C, crate::platform::rel(0x807E_2740));
    abi_call3!(
        0x8019_7300,
        actor + 0x8B4,
        0,
        platform::read_u32(platform::read_u32(0x8042_A488) as usize + 0x5BC)
    );
    platform::write_u32(actor + 0x8B4, crate::platform::rel(0x807F_4308));
    platform::write_u32(actor + 0x918, platform::read_u32(crate::platform::rel(0x807C_A59C)));
    platform::write_u32(actor + 0x91C, 0);
    platform::write_u32(actor + 0x920, platform::read_u32(crate::platform::rel(0x807C_A59C)));
    platform::write_u32(actor + 0x924, platform::read_u32(crate::platform::rel(0x807C_A5A0)));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x928,
        crate::platform::rel(0x806A_B8C0u32),
        crate::platform::rel(0x806A_B8E0u32),
        8,
        6
    );
    abi_call3!(0x8027_5570, actor + 0x8B4, 0, 4);
    platform::write_u32(actor + 0x908, 6);
    platform::write_u32(actor + 0x90C, 1);
    platform::write_u32(actor + 0x8B4, crate::platform::rel(0x807F_42C8));
    // observed: 0x802DCDB4 is the matching save/restore epilogue; omitted.
}
