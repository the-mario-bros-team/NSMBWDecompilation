//! `dWipeCircle_c`: 6 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DWipeCircle, SLytPaneS, SSoundManagerS, SWipeAlphaS};
use crate::ui::hud::*;


/// Constructs the `wipeCircle` transition scene.
///
/// Copies the first word of the caller's colour record, runs the shared base
/// constructor `0x8016DC00`, installs the `wipeCircle` scene vtable, builds the
/// layout holder at `+0x14`, publishes the object in the SDA slot at
/// `0x80429C30`, and clears the build flag at `+0x1C0`.
///
/// # Original
/// - Ghidra: `FUN_8001b3a0` at `0x8001B3A0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b3a0_FUN_8001b3a0.c`
///
/// # Arguments
/// - `this`: scene storage, at least `0x1C4` bytes.
/// - `colour`: pointer to the colour/parameter record; only its first word is
///   copied by the original.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and the build flag, initialises the layout holder, and
/// stores `this` at `SDA_BASE - 0x5A50`.
///
/// # Safety
/// `this` must be writable through `+0x1C0` and `colour` readable for one word.
///
/// # Confidence
/// medium - the Ghidra call prints two operands although the callee also reads a
/// third (`param_3`); that operand is not recovered, and the call stays
/// two-operand exactly as exported.
pub unsafe fn d_wipe_circle_construct(this: usize, colour: usize, status: u32) -> usize {
    // observed: `local_18[0] = *param_2` then the address of `local_18` is
    // passed, so the callee reads a stack copy of the first source word.
    let mut copied = crate::platform::GuestLocal::new(platform::read_u32(colour));
    // observed: `r5` (the `EStatus`) passes through to `0x8016DC00` untouched.
    platform::call3(
        FN_8016DC00,
        p32(this),
        p32(copied.as_mut_ptr() as usize),
        status,
    );
    DWipeCircle::at(this).set_unk_0(VT_WIPE_CIRCLE);
    platform::call1(FN_800C8950, p32(this + DWipeCircle::OFFSET_UNK_14));
    platform::write_u32(SDA_BASE - 0x5A50, p32(this));
    DWipeCircle::at(this).set_unk_1c0(0);
    this
}

/// Builds the `wipeCircle` layout on first use.
///
/// Loads `wipeCircle/wipeCircle.arc`, selects `wipeCircle_00.brlyt`, binds two
/// animations and two panes, stores the root pane, hides it and sets the state
/// word to `3`. When the build flag `+0x1C0` is already set, or the archive load
/// fails, the body returns without touching the layout.
///
/// # Original
/// - Ghidra: `FUN_8001b470` at `0x8001B470` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b470_FUN_8001b470.c`
///
/// # Arguments
/// - `this`: `wipeCircle` scene with its layout holder at `+0x14`.
///
/// # Returns
/// `1` when the layout is available, `0` when the archive load failed.
///
/// # Side effects
/// Loads an archive, binds animations/panes, writes `+0x1AC`, `+0x1B0`,
/// `+0x1B4`..`+0x1C2` and `+0x20`, and clears bit 0 of the root pane's `+0xBB`.
///
/// # Safety
/// `+0x14` and `+0x1AC` must hold live NW4R layout/pane objects and the tables
/// named above must be readable.
///
/// # Confidence
/// medium - the fixed names, guards and stores are literal, but the five
/// SDA/SDA2 tables are unnamed in the export.
pub unsafe fn d_wipe_circle_create_layout(this: usize) -> u32 {
    let wipe_circle = DWipeCircle::at(this);
    if wipe_circle.unk_1c0() != 0 {
        return 1;
    }
    let archive = platform::call3(
        FN_800C8CB0,
        p32(this + DWipeCircle::OFFSET_UNK_14),
        p32(S_WIPE_CIRCLE_ARC),
        0,
    );
    if archive == 0 {
        return 0;
    }
    let set_layout = vtable_method(this, 0x1C, 0x14);
    platform::call3(
        set_layout,
        p32(this + DWipeCircle::OFFSET_UNK_14),
        p32(S_WIPE_CIRCLE_BRLYT),
        0,
    );
    platform::call3(
        FN_800C8FB0,
        p32(this + DWipeCircle::OFFSET_UNK_14),
        p32(TABLE_WIPE_CIRCLE_ANIMS),
        2,
    );
    platform::call4(
        FN_800C90F0,
        p32(this + DWipeCircle::OFFSET_UNK_14),
        p32(TABLE_WIPE_CIRCLE_PANES),
        p32(TABLE_WIPE_CIRCLE_RES),
        2,
    );
    let root = platform::call1(FN_80007220, p32(this + DWipeCircle::OFFSET_UNK_14));
    wipe_circle.set_unk_1ac(root);
    platform::call4(
        FN_800C8DD0,
        p32(this + DWipeCircle::OFFSET_UNK_14),
        p32(TABLE_WIPE_CIRCLE_BIND),
        p32(this + DWipeCircle::OFFSET_UNK_1B0),
        1,
    );
    let zero = platform::read_u32(WIPE_ZERO_WORD);
    wipe_circle.set_unk_1b4(zero);
    wipe_circle.set_unk_1b8(zero);
    wipe_circle.set_unk_1c0(1);
    wipe_circle.set_unk_1c1(0);
    wipe_circle.set_unk_1c2(0);
    platform::call1(FN_800C9500, p32(this + DWipeCircle::OFFSET_UNK_14));
    let pane = wipe_circle.unk_1ac() as usize;
    SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE);
    wipe_circle.set_unk_20(0x9A);
    wipe_circle.set_unk_1bc(3);
    1
}

/// Closes one wipe scene when its build flag is set and its state word is not
/// `3`.
///
/// The `+0x1C0` build flag is required and the `+0x1BC` state word must differ
/// from `3`. The close path forwards `(this, 0x802EE038)` to the unresolved stub
/// `0x802DCBFC`, resets the layout at `+0x14` through `0x800C9560`, then calls
/// virtual slot `+0x10` of the layout. The function always reports success.
///
/// # Original
/// - Ghidra: `FUN_8001b580` at `0x8001B580` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b580_FUN_8001b580.c`
///
/// # Arguments
/// - `this`: wipe scene with the layout at `+0x14`.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// One stub call, one layout reset and one virtual call when the guard passes.
///
/// # Safety
/// `+0x14` must be a live layout and `+0x1C` its vtable holder.
///
/// # Confidence
/// high - the guard, both stores and the three calls are literal; the
/// `0x802EE038` operand is the 12-byte record table the dispatch indexes, and
/// [`interface_call2`] now forwards it in `r4` as well as deriving `r12`.
pub unsafe fn d_wipe_circle_calc(this: usize) -> u32 {
    let wipe_circle = DWipeCircle::at(this);
    if wipe_circle.unk_1c0() != 0 && wipe_circle.unk_1bc() != 3 {
        // observed: `mulli r0,r0,12` / `add r12,r4,r0` / `bl 0x802DCBFC` with
        // r3 = this and r4 = 0x802EE038.
        let _ = interface_call2::<u32>(
            DAT_802EE038,
            p32(this),
            wipe_circle.unk_1bc().wrapping_mul(12),
            p32(DAT_802EE038),
        );
        platform::call1(FN_800C9560, p32(this + DWipeCircle::OFFSET_UNK_14));
        let close = vtable_method(this, 0x1C, 0x10);
        platform::call1(close, p32(this + DWipeCircle::OFFSET_UNK_14));
    }
    1
}

/// Advances the `wipeCircle` state gate once its animation has stopped.
///
/// The layout at `+0x14` is asked for its current animation (`-1`); a non-zero
/// answer returns immediately. Otherwise virtual slot `+0x10` of the scene is
/// queried: state `2` marks the fade-in at `+0x04`, sets bit 0 at `+0x08` and
/// hides the root pane; every other state clears `+0x04` and sets bit 1. Both
/// paths then copy the SDA word [`WIPE_ZERO_WORD`] into `+0x1B4`/`+0x1B8` and
/// store the state word `3` at `+0x1BC`.
///
/// # Original
/// - Ghidra: `FUN_8001b920` at `0x8001B920` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b920_FUN_8001b920.c`
///
/// # Arguments
/// - `this`: wipe scene with the layout at `+0x14` and root pane at `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two bytes, four words and one pane visibility bit.
///
/// # Safety
/// `+0x1AC` must hold a live pane and `+0x14` a live layout.
///
/// # Confidence
/// medium - the guard, both branches and the five stores are literal; the scene
/// state values come from an unidentified virtual method.
pub unsafe fn d_wipe_circle_anime_end_check(this: usize) {
    let wipe_circle = DWipeCircle::at(this);
    if platform::call2(FN_800C9610, p32(this + DWipeCircle::OFFSET_UNK_14), 0xFFFF_FFFF) != 0 {
        return;
    }

    let query = vtable_method(this, 0, 0x10);
    let state = platform::call1(query, p32(this));
    if state == 2 {
        wipe_circle.set_unk_4(1);
        wipe_circle.set_unk_8(wipe_circle.unk_8() | 1);
        let pane = wipe_circle.unk_1ac() as usize;
        SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE);
    } else {
        wipe_circle.set_unk_4(0);
        wipe_circle.set_unk_8(wipe_circle.unk_8() | 2);
    }

    let zero = platform::read_u32(WIPE_ZERO_WORD);
    wipe_circle.set_unk_1b4(zero);
    wipe_circle.set_unk_1b8(zero);
    wipe_circle.set_unk_1bc(3);
}

/// Applies wipe mode `0` or `1` to a transition scene.
///
/// Mode `0` clears the mode word at `+0x04`, sets the alpha byte at `+0x1B0` to
/// `0xFF`, and selects animation set `1`; mode `1` stores mode `1`, alpha `0`,
/// and animation set `0`. Both paths show the root pane at `+0x1AC`, reset the
/// layout at `+0x14` and call virtual slot `+0x10` of the layout. Other modes
/// are ignored.
///
/// # Original
/// - Ghidra: `FUN_8001ba20` at `0x8001BA20` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ba20_FUN_8001ba20.c`
///
/// # Arguments
/// - `this`: transition scene.
/// - `mode`: `0` or `1`; any other value does nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mode word, alpha byte, animation selection and pane visibility.
///
/// # Safety
/// `+0x1B0` must point at a pane and `+0x14` at a live layout.
///
/// # Confidence
/// high - both branches and every store are literal.
pub unsafe fn d_wipe_circle_set_status(this: usize, mode: i32) {
    let wipe_circle = DWipeCircle::at(this);
    if mode == 0 {
        wipe_circle.set_unk_4(0);
        let alpha = wipe_circle.unk_1b0() as usize;
        SWipeAlphaS::at(alpha as usize).set_alpha(0xFF);
        platform::call3(FN_800C93D0, p32(this + DWipeCircle::OFFSET_UNK_14), 1, 0);
        let pane = wipe_circle.unk_1ac() as usize;
        SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE | 1);
        platform::call1(FN_800C9560, p32(this + DWipeCircle::OFFSET_UNK_14));
        let reset = vtable_method(this, 0x1C, 0x10);
        platform::call1(reset, p32(this + DWipeCircle::OFFSET_UNK_14));
    } else if mode == 1 {
        wipe_circle.set_unk_4(1);
        let alpha = wipe_circle.unk_1b0() as usize;
        SWipeAlphaS::at(alpha as usize).set_alpha(0);
        platform::call3(FN_800C93D0, p32(this + DWipeCircle::OFFSET_UNK_14), 0, 0);
        let pane = wipe_circle.unk_1ac() as usize;
        SLytPaneS::at(pane as usize).set_flags(SLytPaneS::at(pane as usize).flags() & 0xFE | 1);
        platform::call1(FN_800C9560, p32(this + DWipeCircle::OFFSET_UNK_14));
        let reset = vtable_method(this, 0x1C, 0x10);
        platform::call1(reset, p32(this + DWipeCircle::OFFSET_UNK_14));
    }
}

/// Follows the current player with the `wipeCircle` pane and advances its
/// state.
///
/// The body zeroes the pane translation, then, when the pending byte `+0x1C1`
/// is set, clears it and computes a new `x`/`y`: either the stored
/// `+0x1B4`/`+0x1B8` pair (when `+0x1C2` is set) or the player record's
/// `+0xAC`/`+0xB0` position lifted by the 4x7 ramp table, transformed through
/// `0x800B33D0`. The pane is re-read from `+0x1AC` before every store.
///
/// # Original
/// - Ghidra: `FUN_8001b620` at `0x8001B620` (684 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001b620_FUN_8001b620.c`
///
/// # Arguments
/// - `this`: `wipeCircle` scene built by [`d_wipe_circle_create_layout`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pane translation `+0x2C..+0x34`, copies the 28-word follow table
/// at `0x803525E8` once (behind `SDA_BASE - 0x5A4C`), and clears `+0x1C1` or
/// `+0x1C2`.
///
/// # Safety
/// `+0x1AC` must hold a live pane and the SDA pointers at `-0x59EC`/`-0x5920`
/// must be initialised.
///
/// # Confidence
/// medium - the guard chain, the block copies, the loop bounds and every store
/// are literal. Ghidra renders the quantised `psq_l` loads of the follow table
/// with `ldexpf`/`unaff_GQR0` noise (the same artefact as [`homebutton_home_button_init_volume`]), so
/// the table entry is read as one `f32`; the entry type and the meaning of
/// `SDA2_BASE - 0x7E8C` are inferred.
pub unsafe fn d_wipe_circle_center_pos_set(this: usize) {
    let wipe_circle = DWipeCircle::at(this);
    // observed: `uVar1` is the SDA2 word also stored into `+0x1B4`/`+0x1B8`
    // by the builder, so the same constant is reused here.
    let zero = platform::read_u32(WIPE_ZERO_WORD);
    let pane = wipe_circle.unk_1ac() as usize;
    SLytPaneS::at(pane as usize).set_pos_x(zero);
    SLytPaneS::at(pane as usize).set_pos_y(zero);
    SLytPaneS::at(pane as usize).set_pos_z(zero);

    if wipe_circle.unk_1c1() == 0 {
        return;
    }
    wipe_circle.set_unk_1c1(0);

    let position;
    if wipe_circle.unk_1c2() != 0 {
        position = [
            crate::game::layouts::RecDWipeCircleCenterPosSetThis::at(this as usize).unk_1b4(),
            crate::game::layouts::RecDWipeCircleCenterPosSetThis::at(this as usize).unk_1b8(),
        ];
        wipe_circle.set_unk_1c2(0);
    } else {
        // observed: the SDA record at `-0x59EC` publishes the player number at
        // `+0x80`; the flag at `-0x5459` forces player 0.
        let mut player =
            SSoundManagerS::at(platform::read_u32(G_SDA_59EC) as usize).unk_80();
        if platform::read_u8(G_SDA_5459) != 0 {
            player = 0;
        }
        let record = if player < 0 {
            0
        } else {
            platform::call1(FN_8005F900, player as u32) as usize
        };
        if record == 0 {
            return;
        }

        // observed: two source blocks are copied into the follow table once:
        // 14 words, then 7 words, then that 7-word row is duplicated. The
        // sources are separate SDA2 literals 8 bytes apart (`lfs` from
        // `r2-0x6BE0`, `-0x6BD8`, ...).
        if platform::read_u8(G_SDA_5A4C) == 0 {
            let mut word = 0usize;
            while word < 14 {
                crate::game::layouts::GlbTableWipeCircleFollowAt803525e8::at(TABLE_WIPE_CIRCLE_FOLLOW as usize).set_unk_0(word,
                    platform::read_u32(WIPE_CIRCLE_FOLLOW_SRC_A + word * 8),
                );
                word += 1;
            }
            let mut word = 0usize;
            while word < 7 {
                crate::game::layouts::GlbTableWipeCircleFollowAt803525e8::at(TABLE_WIPE_CIRCLE_FOLLOW as usize).set_unk_38(word,
                    platform::read_u32(WIPE_CIRCLE_FOLLOW_SRC_B + word * 8),
                );
                word += 1;
            }
            let mut word = 0usize;
            while word < 7 {
                crate::game::layouts::GlbTableWipeCircleFollowAt803525e8::at(TABLE_WIPE_CIRCLE_FOLLOW as usize).set_unk_54(word,
                    crate::game::layouts::GlbTableWipeCircleFollowAt803525e8::at(TABLE_WIPE_CIRCLE_FOLLOW as usize).unk_38(word),
                );
                word += 1;
            }
            platform::write_u8(G_SDA_5A4C, 1);
        }

        // observed: `row = [0x80354E60][player]` and
        // `column = [0x80354E70][row]`, with no bounds check.
        let row = crate::game::layouts::GlbTableWipeCircleRowsAt80354e60::at(TABLE_WIPE_CIRCLE_ROWS as usize).unk_0(player as usize);
        let column = crate::game::layouts::GlbTableWipeCircleColumnsAt80354e70::at(TABLE_WIPE_CIRCLE_COLUMNS as usize).unk_0(row as usize);
        let lift = platform::read_f32(
            TABLE_WIPE_CIRCLE_FOLLOW + (row * 7 + column) as usize * 4,
        );
        let mut vector = crate::platform::GuestLocal::new([
            DBaseActor::at(record as usize).pos().x(),
            DBaseActor::at(record as usize).pos().y() + platform::read_f32(F32_SDA2_WIPE_LIFT) * lift,
            DBaseActor::at(record as usize).pos().z(),
        ]);
        platform::call1(
            FN_800B33D0,
            p32(vector.as_mut_ptr() as usize),
        );
        position = [vector[0], vector[1]];
    }

    let pane = wipe_circle.unk_1ac() as usize;
    crate::game::layouts::RecDWipeCircleCenterPosSetPane::at(pane as usize).set_pos_x( position[0]);
    crate::game::layouts::RecDWipeCircleCenterPosSetPane::at(pane as usize).set_pos_y( position[1]);
    SLytPaneS::at(pane as usize).set_pos_z(zero);
}
