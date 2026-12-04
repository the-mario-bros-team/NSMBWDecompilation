//! `daWmIsland_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `WS` actor: base object, vtable and three animation slots.
///
/// # Original
/// - Ghidra: `FUN_80765d90` at `0x80765D90` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765d90_FUN_80765d90.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the `0x8006C6D0` base constructor, installs vtable `0x80815BB8`,
/// initialises the manager `+0x128`, the animation manager `+0x144`, the
/// animation object `+0x184` (vtable `0x807E3E98`) and the three `0x34`-byte
/// animation slots `+0x1BC`, `+0x1E8` and `+0x214`, and clears the bytes
/// `+0x1C0`, `+0x1C4`, `+0x1E4`, `+0x1EC`, `+0x1F0`, `+0x210`, `+0x218`,
/// `+0x21C`, `+0x23C`, `+0x240` and `+0x274`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and callee address is literal; only the class
/// name is `// unknown:`.
pub unsafe fn fn_80765d90(actor: usize) -> usize {
    abi_call1!(0x8006_C6D0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_5BB8));
    abi_call1!(0x8006_9020, actor + 0x128);
    abi_call1!(0x8016_9CD0, actor + 0x144);
    abi_call1!(0x8016_8D10, actor + 0x184);
    platform::write_u32(actor + 0x1C0, 0);
    platform::write_u32(actor + 0x184, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x1BC, 0x8032_95D8);
    platform::write_u32(actor + 0x1C4, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1C8);
    platform::write_u32(actor + 0x1E4, 0);
    platform::write_u32(actor + 0x1BC, 0x8032_9578);
    platform::write_u32(actor + 0x1E8, 0x8032_95D8);
    platform::write_u32(actor + 0x1EC, 0);
    platform::write_u32(actor + 0x1F0, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1F4);
    platform::write_u32(actor + 0x210, 0);
    platform::write_u32(actor + 0x1E8, 0x8032_9518);
    platform::write_u32(actor + 0x214, 0x8032_95D8);
    platform::write_u32(actor + 0x218, 0);
    platform::write_u32(actor + 0x21C, 0);
    abi_call1!(0x8016_A5E0, actor + 0x220);
    platform::write_u32(actor + 0x23C, 0);
    platform::write_u32(actor + 0x214, 0x8032_9548);
    platform::write_u32(actor + 0x240, 0);
    platform::write_u8(actor + 0x274, 0);
    actor
}


/// Loads one `WS_W_X` variant into the second animation slot `+0x1BC`.
///
/// The pane name is built by formatting `WS_W_X` with `variant + 1`; the file
/// is opened through `0x800DF180` and the model created with `0x8023A270`
/// (the three-slot variant used by this class).
///
/// # Original
/// - Ghidra: `FUN_80766250` at `0x80766250` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766250_FUN_80766250.c`
///
/// # Arguments
/// * `actor` - the `WS` actor; variant word `+0x27C`, spawn copy `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the file handle in `+0x1BC`, binds the model through `0x80167420`
/// and `0x80167800`, then sets the frame through `0x80169F80`/`0x80167B40`.
///
/// # Safety
/// The `g3d/model.brres` resource must exist and `actor` must be live.
///
/// # Confidence
/// high - the format string, the two pane tables and the call chain are
/// literal; the class name is `// unknown:`.
pub unsafe fn fn_80766250(actor: usize) {
    let variant = platform::read_i32(actor + 0x27C) as u32;
    let mut name = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call4!(
        0x802E_16E8,
        name.as_mut_ptr() as u32,
        6,
        crate::platform::rel(0x8081_5B1Cu32),
        variant + 1
    );
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_5B28u32)
    )]);
    let model = abi_call2!(
        0x8023_A270,
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut node = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let mut slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_7420,
        actor + 0x1BC,
        node.as_mut_ptr() as u32,
        slot.as_mut_ptr() as u32,
        actor + 0x128,
        0,
        1
    );
    abi_call5!(
        0x8016_7800,
        actor + 0x1BC,
        actor + 0x144,
        slot.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x144) as u32,
        (actor + 0x1BC) as u32,
    );
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x1BC) as u32,
        0,
    );
}

/// Loads one `WS_W_X` variant into the third animation slot `+0x1E8`.
///
/// Same recipe as [`fn_80766250`] with the `0x8023A190` model creator and the
/// `0x80165C30`/`0x80165FD0`/`0x80166310` animation group.
///
/// # Original
/// - Ghidra: `FUN_80766340` at `0x80766340` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766340_FUN_80766340.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the file handle in `+0x1E8` and binds the model and frame.
///
/// # Safety
/// The `g3d/model.brres` resource must exist and `actor` must be live.
///
/// # Confidence
/// high - every callee and both stores are literal.
pub unsafe fn fn_80766340(actor: usize) {
    let variant = platform::read_i32(actor + 0x27C) as u32;
    let mut name = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call4!(
        0x802E_16E8,
        name.as_mut_ptr() as u32,
        6,
        crate::platform::rel(0x8081_5B1Cu32),
        variant + 1
    );
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_5B28u32)
    )]);
    let model = abi_call2!(
        0x8023_A190,
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut node = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let mut slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x1E8,
        node.as_mut_ptr() as u32,
        slot.as_mut_ptr() as u32,
        actor + 0x128,
        0,
        1
    );
    abi_call5!(
        0x8016_5FD0,
        actor + 0x1E8,
        actor + 0x144,
        slot.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x144) as u32,
        (actor + 0x1E8) as u32,
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x1E8) as u32,
        0,
    );
}

/// Loads the fourth `WS_W_X` variant and sets its playback rate.
///
/// The model goes into `+0x214` through the `0x80166830` animation group. The
/// rate is then selected from the current character id (`0x800B4600`), which
/// the export reconstructs as an integer-to-double conversion.
///
/// # Original
/// - Ghidra: `FUN_80766430` at `0x80766430` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766430_FUN_80766430.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the fourth model, stores `+0x214`, and calls `0x80166F10` with
/// `0x807CEF50`, then `0x80166EF0` with the character rate.
///
/// # Safety
/// The `g3d/model.brres` resource must exist and `actor` must be live.
///
/// # Confidence
/// medium - the model chain is literal; the character-to-rate table is an
/// inference from the five compare/branch pairs, and `0x807CEF58` is the
/// `2^52` bias of the int-to-double sequence.
pub unsafe fn fn_80766430(actor: usize) {
    let variant = platform::read_i32(actor + 0x27C) as u32;
    let mut name = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call4!(
        0x802E_16E8,
        name.as_mut_ptr() as u32,
        6,
        crate::platform::rel(0x8081_5B1Cu32),
        variant + 1
    );
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_5B28u32)
    )]);
    let model = abi_call2!(
        0x8023_A200,
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut node = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let mut slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_6830,
        actor + 0x214,
        node.as_mut_ptr() as u32,
        slot.as_mut_ptr() as u32,
        actor + 0x128,
        0,
        1
    );
    abi_call5!(
        0x8016_6BD0,
        actor + 0x214,
        actor + 0x144,
        slot.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x144) as u32,
        (actor + 0x214) as u32,
    );
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_EF50)),
        (actor + 0x214) as u32,
        0,
    );

    // inferred: 0x800B4600 returns the active character id; the five compares
    // map it onto the animation rate 1x..8x.
    let character = call0_ret(0x800B_4600) as u8;
    let rate = match character {
        3 => 2f32,
        2 => 7f32,
        5 => 8f32,
        4 => 3f32,
        _ => 1f32,
    };
    call_f32_u32x2(0x8016_6EF0, rate, (actor + 0x214) as u32, 0);
}

/// Loads the `WS_Select` base model and dispatches the variant models.
///
/// # Original
/// - Ghidra: `FUN_807665a0` at `0x807665A0` (532 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807665a0_FUN_807665a0.c`
///
/// # Arguments
/// * `actor` - the `WS` actor; variant word `+0x27C`, spawn copy `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the spawn copy, loads `WS_W_X`, binds it plus the `WS_Select` pane at
/// `+0x240` into the animation object `+0x184`, then runs the variant loaders
/// [`fn_80766250`], [`fn_80766340`] and [`fn_80766430`], enables
/// `0x800B3F50` and releases the manager `+0x128`.
///
/// # Safety
/// Both resources must exist and `actor` must be live.
///
/// # Confidence
/// high - the switch over `+0x27C` and every callee are literal.
pub unsafe fn fn_807665a0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x128,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let variant = platform::read_i32(actor + 0x27C) as u32;
    let mut name = crate::platform::GuestLocal::new( [0u8; 24]);
    abi_call4!(
        0x802E_16E8,
        name.as_mut_ptr() as u32,
        6,
        crate::platform::rel(0x8081_5B1Cu32),
        variant + 1
    );
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_5B28u32)
    )]);
    let model = abi_call2!(
        0x8023_9E30,
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x144,
        model_slot.as_mut_ptr() as u32,
        actor + 0x128,
        0x32F,
        1,
        0
    );

    let pane_file = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_5B38u32),
        crate::platform::rel(0x8081_5B28u32)
    );
    platform::write_u32(actor + 0x240, pane_file);
    let pane = abi_call2!(0x8023_A0B0, actor + 0x240, crate::platform::rel(0x8081_5B40u32));
    let mut model_holder = crate::platform::GuestLocal::new( [model]);
    let mut pane_holder = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x184,
        model_holder.as_mut_ptr() as u32,
        pane_holder.as_mut_ptr() as u32,
        actor + 0x128,
        0
    );
    abi_call4!(
        0x8016_51F0,
        actor + 0x184,
        actor + 0x144,
        pane_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x144) as u32,
        (actor + 0x184) as u32,
    );
    call_f32_u32x2(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x184) as u32,
        0,
    );

    match variant {
        0 => crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor)),
        1 => {
            crate::platform::in_frame(crate::platform::rel(0x8076_6250u32), || fn_80766250(actor));
            crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor));
        }
        2 | 3 | 4 => crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor)),
        5 | 6 => {
            crate::platform::in_frame(crate::platform::rel(0x8076_6250u32), || fn_80766250(actor));
            crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor));
        }
        7 => {
            crate::platform::in_frame(crate::platform::rel(0x8076_6340u32), || fn_80766340(actor));
            crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor));
        }
        8 => {
            crate::platform::in_frame(crate::platform::rel(0x8076_6250u32), || fn_80766250(actor));
            crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || fn_80766430(actor));
        }
        _ => {}
    }

    abi_call2!(0x800B_3F50, actor + 0x144, 1);
    abi_call1!(0x8006_90E0, actor + 0x128);
}

/// Selects the `WS_Select` pane for the pending variant index.
///
/// When `+0x26C` differs from the latched `+0x268`, the pane table
/// `0x80815BA4` is indexed and the clip table `0x807CEF60` selects the frame
/// set. Index `0` stops the pane instead and selects state `2`.
///
/// # Original
/// - Ghidra: `FUN_807667c0` at `0x807667C0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807667c0_FUN_807667c0.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x268`, `+0x270` and rebinds the `+0x184` animation object.
///
/// # Safety
/// `actor` and the `+0x240` model must be live.
///
/// # Confidence
/// medium - the tables and stores are literal; the meaning of `+0x270` is
/// inferred from its use in [`fn_80766df0`].
pub unsafe fn fn_807667c0(actor: usize) {
    let target = platform::read_i32(actor + 0x26C);
    if platform::read_i32(actor + 0x268) == target {
        return;
    }
    platform::write_i32(actor + 0x268, target);
    if target == 0 {
        call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_EF50)), (actor + 0x184) as u32);
        platform::write_u32(actor + 0x270, 2);
        return;
    }

    let pane = abi_call2!(
        0x8023_A0B0,
        actor + 0x240,
        platform::read_u32(crate::platform::rel(0x8081_5BA4) + (target as usize) * 4)
    );
    let mut pane_slot = crate::platform::GuestLocal::new( [pane]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x184,
        actor + 0x144,
        pane_slot.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x807C_EF60) + platform::read_i32(actor + 0x268) as usize * 4)
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_EF54)),
        (actor + 0x144) as u32,
        (actor + 0x184) as u32,
    );
    if platform::read_i32(actor + 0x268) == 4 {
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_EF50)), (actor + 0x184) as u32);
        platform::write_u32(actor + 0x270, 0);
    } else {
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_EF54)), (actor + 0x184) as u32);
        platform::write_u32(actor + 0x270, 1);
    }
}

/// Re-applies the pending colour record to every material of the `WS` model.
///
/// The body runs only when `+0x284` differs from the latched `+0x280`; it then
/// walks the `0x8023B8C0` material count and, for each entry, matches the
/// `0x802F8FF0` type token before handing the handle to `0x8023D170`.
///
/// # Original
/// - Ghidra: `FUN_807668b0` at `0x807668B0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807668b0_FUN_807668b0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the `WS` model owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x280` and calls the material-handle setters.
///
/// # Safety
/// `actor` must be live with a `+0x144` model.
///
/// # Confidence
/// medium - the loop, the type token and the calls are literal; the roles of
/// `+0x280`/`+0x284` are inferred from the latch pattern.
pub unsafe fn fn_807668b0(actor: usize) {
    if platform::read_i32(actor + 0x280) != platform::read_i32(actor + 0x284) {
        platform::write_i32(actor + 0x280, platform::read_i32(actor + 0x284));
        let mut holder = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
        let count = abi_call1!(0x8023_B8C0, holder.as_mut_ptr() as u32);
        let mut index = 0u32;
        while index < count {
            let node = platform::read_u32(actor + 0x148) as usize;
            let mut material = 0usize;
            if node != 0 {
                let mut token = crate::platform::GuestLocal::new( [0x802F_8FF0u32]);
                if vmethod1(node, 8, token.as_mut_ptr() as u32) != 0 {
                    material = node;
                }
            }
            // 0x8025C660 fills a 76-byte iterator over the bound object.
            let mut iterator = crate::platform::GuestLocal::new( [0u32; 19]);
            abi_call3!(
                0x8025_C660,
                iterator.as_mut_ptr() as u32,
                material as u32,
                index
            );
            let mut handle = crate::platform::GuestLocal::new( [abi_call2!(
                0x8025_C510,
                iterator.as_mut_ptr() as u32,
                0
            )]);
            if handle[0] != 0 && abi_call1!(0x8023_D190, handle.as_mut_ptr() as u32) != 0xFFFF_FFFF {
                abi_call2!(
                    0x8023_D170,
                    handle.as_mut_ptr() as u32,
                    platform::read_i32(actor + 0x280) as u32
                );
            }
            index += 1;
        }
    }
}

/// Builds the rotated horizontal offset vector `(scale*a, 0, scale*b)`.
///
/// The two helpers `0x80237BD0` and `0x80237C40` are the sine/cosine pair used
/// throughout this actor family; the angle is a degree halfword scaled by
/// `0x807CEF74` (the degree-to-radian constant).
///
/// # Original
/// - Ghidra: `FUN_807669b0` at `0x807669B0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807669b0_FUN_807669b0.c`
///
/// # Arguments
/// * `scale` - radius in world units.
/// * `out` - receives three `f32` words.
/// * `angle` - degree halfword; see [`fn_80766f20`] for the two call sites.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`; the middle word is the constant at `0x807CEF50` (zero).
///
/// # Safety
/// `out` must hold three floats.
///
/// # Confidence
/// medium - the stores and the degree constant are literal; which of
/// `0x80237BD0`/`0x80237C40` is sine is `// inferred:` from the axis they feed.
pub unsafe fn fn_807669b0(scale: f32, _actor: usize, out: usize, angle: i16) {
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = platform::read_f32(crate::platform::rel(0x807C_EF74)) * angle as u16 as f32;
    // inferred: 0x80237BD0 is the sine helper (it feeds the x axis here).
    let a = f32_of_f32(0x8023_7BD0, radians);
    // inferred: 0x80237C40 is the cosine helper (it feeds the z axis here).
    let b = f32_of_f32(0x8023_7C40, radians);
    platform::write_f32(out, scale * a);
    platform::write_f32(out + 4, platform::read_f32(crate::platform::rel(0x807C_EF50)));
    platform::write_f32(out + 8, scale * b);
}

/// Builds the rotated vertical offset vector `(0, k*scale*a, scale*b)`.
///
/// Same helpers as [`fn_807669b0`], but the first component is zero and the
/// vertical component is additionally weighted by `0x807CEF78`.
///
/// # Original
/// - Ghidra: `FUN_80766a70` at `0x80766A70` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766a70_FUN_80766a70.c`
///
/// # Arguments
/// * `scale` - radius in world units.
/// * `out` - receives three `f32` words.
/// * `angle` - degree halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`; the first word is the constant at `0x807CEF50` (zero).
///
/// # Safety
/// `out` must hold three floats.
///
/// # Confidence
/// medium - as [`fn_807669b0`]; the vertical weight `0x807CEF78` is literal.
pub unsafe fn fn_80766a70(scale: f32, _actor: usize, out: usize, angle: i16) {
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = platform::read_f32(crate::platform::rel(0x807C_EF74)) * angle as u16 as f32;
    let a = f32_of_f32(0x8023_7BD0, radians);
    let b = f32_of_f32(0x8023_7C40, radians);
    platform::write_f32(out, platform::read_f32(crate::platform::rel(0x807C_EF50)));
    platform::write_f32(out + 4, platform::read_f32(crate::platform::rel(0x807C_EF78)) * (scale * a));
    platform::write_f32(out + 8, scale * b);
}

/// Blends the `+0x28C` target into the `+0x290`/`+0x294`/`+0x298` corner.
///
/// This is a plain linear interpolation: the fraction
/// `(target - anchor) / (0x807CEF7C * span)` scales the `anchor + span` corner.
///
/// # Original
/// - Ghidra: `FUN_80766b30` at `0x80766B30` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766b30_FUN_80766b30.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// The blended height value.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four loads, the divide and the two adds are literal; the return
/// is single precision even though Ghidra prints `double`.
pub unsafe fn fn_80766b30(actor: usize) -> f32 {
    let anchor = platform::read_f32(actor + 0x290);
    let span = platform::read_f32(actor + 0x298);
    let corner = platform::read_f32(actor + 0x294);
    let target = platform::read_f32(actor + 0x28C);
    anchor + (span + corner) * ((target - anchor) / (platform::read_f32(crate::platform::rel(0x807C_EF7C)) * span))
}

/// Returns the normalised height for the current run angle.
///
/// `(height - scale*sin(angle)) / height`, with the angle taken from the
/// `+0x2C8` halfword.
///
/// # Original
/// - Ghidra: `FUN_80766b70` at `0x80766B70` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766b70_FUN_80766b70.c`
///
/// # Arguments
/// * `scale` - the offset magnitude handed in by [`fn_80766f20`].
/// * `actor` - the `WS` actor.
///
/// # Returns
/// The ratio used to place the model along its run.
///
/// # Safety
/// `actor` must be live and `+0x29C` must be non-zero.
///
/// # Confidence
/// medium - the arithmetic is literal; the sine identity of `0x80237BD0` and
/// the `+0x29C` role as the travelled distance are `// inferred:`.
pub unsafe fn fn_80766b70(scale: f32, actor: usize) -> f32 {
    let angle = platform::read_u16(actor + 0x2C8) as i16;
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = platform::read_f32(crate::platform::rel(0x807C_EF74)) * angle as u16 as f32;
    let lift = f32_of_f32(0x8023_7BD0, radians);
    let height = platform::read_f32(actor + 0x29C);
    (height - scale * lift) / height
}

/// Saves the currently playing animation frames.
///
/// Variants `1`, `5`, `6` and `8` park the `+0x1BC` clip frame in `+0x2B8`,
/// variant `7` parks the `+0x1E8` clip frame in `+0x2BC`, and the `+0x184`
/// pane frame is always parked in `+0x2B4`.
///
/// # Original
/// - Ghidra: `FUN_80766be0` at `0x80766BE0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766be0_FUN_80766be0.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2B8`, `+0x2BC` and `+0x2B4` and rewinds each clip to frame zero.
///
/// # Safety
/// `actor` and its animation objects must be live.
///
/// # Confidence
/// medium - every branch is literal; the frame getters are identified by their
/// matching setters in [`fn_80766d20`].
pub unsafe fn fn_80766be0(actor: usize) {
    let variant = platform::read_i32(actor + 0x27C);
    match variant {
        1 | 5 | 6 | 8 => {
            let frame = call_u32x2_f32(0x8016_7B30, (actor + 0x1BC) as u32, 0);
            platform::write_f32(actor + 0x2B8, frame);
            call_f32_u32x2(
                0x8016_7B40,
                platform::read_f32(crate::platform::rel(0x807C_EF50)),
                (actor + 0x1BC) as u32,
                0,
            );
        }
        7 => {
            let frame = call_u32x2_f32(0x8016_6300, (actor + 0x1E8) as u32, 0);
            platform::write_f32(actor + 0x2BC, frame);
            call_f32_u32x2(
                0x8016_6310,
                platform::read_f32(crate::platform::rel(0x807C_EF50)),
                (actor + 0x1E8) as u32,
                0,
            );
        }
        _ => {}
    }
    let frame = call_f32_1(0x8016_80C0, (actor + 0x184) as u32);
    platform::write_f32(actor + 0x2B4, frame);
    call_f32_u32x2(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_EF50)),
        (actor + 0x184) as u32,
        0,
    );
}

/// Restores the animation frames saved by [`fn_80766be0`].
///
/// # Original
/// - Ghidra: `FUN_80766d20` at `0x80766D20` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766d20_FUN_80766d20.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-seeks the `+0x1BC`/`+0x1E8` clip and the `+0x184` pane to the parked
/// frames.
///
/// # Safety
/// `actor` and its animation objects must be live.
///
/// # Confidence
/// high - the four setters and their frame sources are literal.
pub unsafe fn fn_80766d20(actor: usize) {
    let variant = platform::read_i32(actor + 0x27C);
    match variant {
        1 | 5 | 6 | 8 => {
            call_f32_u32x2(
                0x8016_7B40,
                platform::read_f32(actor + 0x2B8),
                (actor + 0x1BC) as u32,
                0,
            );
        }
        7 => {
            call_f32_u32x2(
                0x8016_6310,
                platform::read_f32(actor + 0x2BC),
                (actor + 0x1E8) as u32,
                0,
            );
        }
        _ => {}
    }
    call_f32_u32x2(
        0x8016_80E0,
        platform::read_f32(actor + 0x2B4),
        (actor + 0x184) as u32,
        0,
    );
}

/// Per-frame driver: freezes the animation while the global gate is set and
/// otherwise steps the `+0x270` rotation state.
///
/// `0x80600510` returns `1` when both `0x8042A2DC` and `0x8042A2DD` are
/// non-zero. While it is set the frames are parked once; when it clears they
/// are restored once. In the running branch the state drives the `+0x102`
/// yaw: state `1` adds `+0x2CA`, state `2` computes the per-frame step
/// `-(yaw / +0x2D0)` and switches to state `3`, and state `3` walks that step
/// back to zero.
///
/// # Original
/// - Ghidra: `FUN_80766df0` at `0x80766DF0` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766df0_FUN_80766df0.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x270`, `+0x2CC`, `+0x278` and the yaw halfword `+0x102`.
///
/// # Safety
/// `actor` must be live and `+0x2D0` must be non-zero in state `2`.
///
/// # Confidence
/// high - the gate, the three states and every offset are literal.
pub unsafe fn fn_80766df0(actor: usize) {
    if call0_ret(crate::platform::rel(0x8060_0510)) == 0 {
        if platform::read_u8(actor + 0x278) != 0 {
            platform::write_u8(actor + 0x278, 0);
            crate::platform::in_frame(crate::platform::rel(0x8076_6D20u32), || fn_80766d20(actor));
        }
        let state = platform::read_i32(actor + 0x270);
        if state != 0 {
            let mut yaw = platform::read_u16(actor + 0x102) as i16 as i32;
            match state {
                1 => {
                    yaw += platform::read_u16(actor + 0x2CA) as i16 as i32;
                }
                2 => {
                    platform::write_u32(actor + 0x270, 3);
                    // `divw` by zero gives -1 for a negative dividend, 0 otherwise.
                    let step = yaw
                        .checked_div(platform::read_i32(actor + 0x2D0))
                        .unwrap_or(if yaw < 0 { -1 } else { 0 }) as i16;
                    platform::write_u16(actor + 0x2CC, (-step) as u16);
                }
                3 => {
                    let step = platform::read_u16(actor + 0x2CC) as i16 as i32;
                    if yaw < 0 {
                        yaw += step;
                        if yaw >= 0 {
                            yaw = 0;
                            platform::write_u32(actor + 0x270, 0);
                        }
                    } else {
                        yaw += step;
                        if yaw < 1 {
                            yaw = 0;
                            platform::write_u32(actor + 0x270, 0);
                        }
                    }
                }
                _ => {}
            }
            // observed: the export rewrites the two neighbouring yaw halfwords
            // with their own values; they are kept for fidelity.
            platform::write_u16(actor + 0x100, platform::read_u16(actor + 0x100));
            platform::write_u16(actor + 0x102, yaw as u16);
            platform::write_u16(actor + 0x104, platform::read_u16(actor + 0x104));
        }
    } else if platform::read_u8(actor + 0x278) == 0 {
        platform::write_u8(actor + 0x278, 1);
        crate::platform::in_frame(crate::platform::rel(0x8076_6BE0u32), || fn_80766be0(actor));
    }
}

/// Rebuilds the `WS` actor transform from its ladder geometry.
///
/// The body composes two rotated offsets ([`fn_807669b0`], [`fn_80766a70`])
/// onto the `+0x244..+0x24C` pivot, scales the model by the blended factor of
/// [`fn_80766b30`], applies the [`fn_80766b70`] height ratio along the run
/// axis, adds the two vertical trims `+0x2AC` and `+0x2C0`, and finally writes
/// the matrix and the three yaw halfwords.
///
/// # Original
/// - Ghidra: `FUN_80766f20` at `0x80766F20` (752 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80766f20_FUN_80766f20.c`
///
/// # Arguments
/// * `actor` - the `WS` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x294`, `+0x25C..+0x264`, `+0x250..+0x258`, `+0x2AC` and the
/// matrix `+0x7C`, then rebinds the animation object `+0x144`.
///
/// # Safety
/// `actor` and every referenced model object must be live.
///
/// # Confidence
/// medium - the arithmetic and the stores are literal, but the meaning of the
/// `+0x244` pivot, the `+0x2A8..+0x2C0` trims and the variant-`8` special case
/// are `// inferred:` from this body alone.
pub unsafe fn fn_80766f20(actor: usize) {
    let angle_x = platform::read_u16(actor + 0x100);
    let angle_y = platform::read_u16(actor + 0x102);
    let angle_z = platform::read_u16(actor + 0x104);

    let mut offset_a = crate::platform::GuestLocal::new( [0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_69B0u32), || fn_807669b0(
        platform::read_f32(actor + 0x288),
        actor,
        offset_a.as_mut_ptr() as usize,
        ((platform::read_u16(actor + 0x2C4) as i16 as i32)
            + (platform::read_u16(actor + 0x2C6) as i16 as i32)) as i16,
    ));

    let mut offset_b = crate::platform::GuestLocal::new( [0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_6A70u32), || fn_80766a70(
        offset_a[2],
        actor,
        offset_b.as_mut_ptr() as usize,
        platform::read_u16(actor + 0x2C8) as i16,
    ));

    let base_y = platform::read_f32(actor + 0x248) + platform::read_f32(actor + 0xB0);
    let base_z = platform::read_f32(actor + 0x24C) + platform::read_f32(actor + 0xB4);

    // observed: the export first computes x = (+0x244 + +0xAC) + offset_b[0] +
    // offset_a[0] and then overwrites it in both branches below, so that dead
    // candidate is not reproduced.
    let mut x;
    let mut y = base_y + offset_b[1];
    let mut z = base_z + offset_b[2];

    platform::write_f32(actor + 0x294, z);
    if platform::read_i32(actor + 0x27C) == 8 {
        platform::write_f32(actor + 0x294, platform::read_f32(crate::platform::rel(0x807C_EF50)));
    }

    let blend = fn_80766b30(actor);
    let width = platform::read_f32(actor + 0x2A0);
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xDC) * blend * width,
        platform::read_f32(actor + 0xE0) * blend * width,
        platform::read_f32(actor + 0xE4) * blend * width,
    ]);
    abi_call2!(0x8016_A150, actor + 0x144, scale.as_mut_ptr() as u32);
    platform::write_f32(actor + 0x25C, scale[0]);
    platform::write_f32(actor + 0x260, scale[1]);
    platform::write_f32(actor + 0x264, scale[2]);

    let ratio = crate::platform::in_frame(crate::platform::rel(0x8076_6B70u32), || fn_80766b70(
        // observed 0x80767070/0x80767074: `fadds f1,f2,f1` (0x248 + b[1]) then
        // `fadds f1,f0,f1` (a[1] + that).
        offset_a[1] + (platform::read_f32(actor + 0x248) + offset_b[1]),
        actor,
    ));
    if platform::read_i32(actor + 0x27C) == 8 {
        x = platform::read_f32(actor + 0x244) + platform::read_f32(actor + 0xAC);
        z = platform::read_f32(actor + 0x24C) + platform::read_f32(actor + 0xB4);
        y = platform::read_f32(actor + 0x248)
            + platform::read_f32(actor + 0xB0)
            + platform::read_f32(actor + 0x2A4);
    } else {
        x = platform::read_f32(actor + 0xAC)
            + ratio * (offset_a[0] + (platform::read_f32(actor + 0x244) + offset_b[0]));
    }

    let limit = platform::read_f32(actor + 0x2B0);
    if limit != platform::read_f32(crate::platform::rel(0x807C_EF50)) {
        let step = platform::read_f32(actor + 0x2AC) + platform::read_f32(actor + 0x2A8);
        platform::write_f32(actor + 0x2AC, step);
        if platform::read_f32(crate::platform::rel(0x807C_EF50)) <= limit {
            if step > limit {
                platform::write_f32(actor + 0x2AC, limit);
            }
        } else if step < limit {
            platform::write_f32(actor + 0x2AC, limit);
        }
        y += platform::read_f32(actor + 0x2AC);
    }
    y += platform::read_f32(actor + 0x2C0);
    if platform::read_u8(actor + 0x277) != 0 {
        z += platform::read_f32(crate::platform::rel(0x807C_EF80));
    }

    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);
    platform::write_f32(actor + 0x250, x);
    platform::write_f32(actor + 0x254, y);
    platform::write_f32(actor + 0x258, z);

    let mut yaw = crate::platform::GuestLocal::new( [angle_x]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, yaw.as_mut_ptr() as u32);
    *yaw = [angle_y];
    abi_call2!(0x8016_EDD0, actor + 0x7C, yaw.as_mut_ptr() as u32);
    *yaw = [angle_z];
    abi_call2!(0x8016_EEF0, actor + 0x7C, yaw.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + 0x144, actor + 0x7C);
    abi_call2!(0x8016_A1A0, actor + 0x144, 0);
}
