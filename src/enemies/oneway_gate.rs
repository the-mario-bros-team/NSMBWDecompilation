//! `daEnOnewayGate_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Steps the facing offset toward the per-side turn clamp.
///
/// The halfword pair at `0x80B30A38`/`0x80B30A3C` gives the step and clamp for
/// the byte at `+0x348` (`-2560`/`-16384` on side 0, `2560`/`16384` on side
/// 1). The step is added to `+0x556`, the value is clamped once its magnitude
/// reaches the clamp, and `+0x104 = +0x554 + +0x556`. When the clamp fires the
/// actor switches state to `0x80B768C8`.
///
/// # Original
/// - Ghidra: `FUN_80ad9b70` at `0x80AD9B70` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9b70_FUN_80ad9b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the table values were read from the image and both comparisons are
/// literal.
pub unsafe fn da_en_oneway_gate_execute_state_open(this: usize) {
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(crate::platform::rel(EN80_DAT_80B30A3C) + index);
    let step = read_i16(crate::platform::rel(EN80_DAT_80B30A38) + index);

    let stepped = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16).wrapping_add(step);
    crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(stepped as u16);

    let limit_abs = call1(EN80_FN_802DE514, limit as i32 as u32) as i32;
    let stepped_abs = call1(EN80_FN_802DE514, (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(limit as u16);
    }

    let total = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_554().wrapping_add(crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B768C8),
        );
    }
}

/// Switches state when the overlap test finds no player nearby.
///
/// The `+0x500` halfword must be zero and `0x80AD98B0` (the four-player overlap
/// test, left untranslated) must report non-zero; the actor then switches
/// through class slot `+0xD4` to `0x80B76908`.
///
/// # Original
/// - Ghidra: `FUN_80ad9c80` at `0x80AD9C80` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9c80_FUN_80ad9c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; gate word `+0x500`.
///
/// # Side effects
/// May change the actor state.
///
/// # Safety
/// The class vtable must be readable; `0x80AD98B0` is called by address.
///
/// # Confidence
/// medium - the guard and the state key are literal; the callee is a
/// not-translated helper whose GQR-noise export prevents a faithful body.
pub unsafe fn da_en_oneway_gate_execute_state_open_wait(this: usize) {
    if (crate::game::layouts::DEn::at(this as usize).timer_0() as i16) != 0 {
        return;
    }
    if call1(crate::platform::rel(EN80_FN_80AD98B0), this as u32) == 0 {
        return;
    }
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        crate::platform::rel(EN80_NAME_80B76908),
    );
}

/// Second turn step; it uses the mirrored table pair and the other state key.
///
/// The halfword pair at `0x80B30A40`/`0x80B30A44` gives the step and clamp
/// (`2560`/`16384` on side 0, `-2560`/`-16384` on side 1). The flow is
/// otherwise identical to [`da_en_oneway_gate_execute_state_open`], but the state switch key is
/// `0x80B76848`.
///
/// # Original
/// - Ghidra: `FUN_80ad9d10` at `0x80AD9D10` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9d10_FUN_80ad9d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side `+0x348`, angle words `+0x554`/`+0x556`,
///   facing `+0x104`.
///
/// # Side effects
/// Writes `+0x556`, `+0x104` and may change state.
///
/// # Safety
/// The class vtable must be readable and the side byte `0` or `1`.
///
/// # Confidence
/// high - the mirrored table values were read from the image and the state key
/// is literal.
pub unsafe fn da_en_oneway_gate_execute_state_close(this: usize) {
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(crate::platform::rel(EN80_DAT_80B30A44) + index);
    let step = read_i16(crate::platform::rel(EN80_DAT_80B30A40) + index);

    let stepped = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16).wrapping_add(step);
    crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(stepped as u16);

    let limit_abs = call1(EN80_FN_802DE514, limit as i32 as u32) as i32;
    let stepped_abs = call1(EN80_FN_802DE514, (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16) as i32 as u32) as i32;
    if limit_abs <= stepped_abs {
        crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_556(limit as u16);
    }

    let total = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_554().wrapping_add(crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_556() as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((total as u16) as i16);

    if limit_abs <= stepped_abs {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B76848),
        );
    }
}


/// Registers the four `daEnOnewayGate_c` states.
///
/// States in link order: `CloseW` (truncated close-wait), `Open`, `OpenWa`
/// (truncated open-wait), `Close`. All four share vtable `0x80B5E1D8` and
/// callback `0x80ADA1A0`.
///
/// # Original
/// - Ghidra: `FUN_80ad9e60` at `0x80AD9E60` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9e60_FUN_80ad9e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four `daEnOnewayGate_c::StateID_*` strings.
pub unsafe fn register_oneway_gate_states() {
    register_state(
        crate::platform::rel(0x80B7_6838),
        crate::platform::rel(0x80B7_6848),
        crate::platform::rel(0x80B5_E150), // StateID_CloseW (truncated)
        crate::platform::rel(0x80B5_E1D8),
        crate::platform::rel(0x80B5_E0C0),
        crate::platform::rel(0x80AD_A1A0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_6878),
        crate::platform::rel(0x80B7_6888),
        crate::platform::rel(0x80B5_E174), // StateID_Open
        crate::platform::rel(0x80B5_E1D8),
        crate::platform::rel(0x80B5_E0E4),
        crate::platform::rel(0x80AD_A1A0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_68B8),
        crate::platform::rel(0x80B7_68C8),
        crate::platform::rel(0x80B5_E194), // StateID_OpenWa (truncated)
        crate::platform::rel(0x80B5_E1D8),
        crate::platform::rel(0x80B5_E108),
        crate::platform::rel(0x80AD_A1A0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_68F8),
        crate::platform::rel(0x80B7_6908),
        crate::platform::rel(0x80B5_E1B8), // StateID_Close
        crate::platform::rel(0x80B5_E1D8),
        crate::platform::rel(0x80B5_E12C),
        crate::platform::rel(0x80AD_A1A0),
        None,
    );
}

/// Allocating constructor of the `0x640`-byte ben actor.
///
/// Allocates `0x640` bytes, runs the base constructor, installs vtable
/// `0x80B5DE40` at `+0x60`, initialises the `+0x524` model block with its
/// cleared `+0x540` archive word, the `+0x544` owner object and the `+0x558`
/// animation object.
///
/// # Original
/// - Ghidra: `FUN_80ad9010` at `0x80AD9010` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9010_FUN_80ad9010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x640` bytes and initialises four sub-objects.
///
/// # Safety
/// The allocator and the three initialisers must be callable.
///
/// # Confidence
/// high - the size, the vtable and all four initialisers are literal.
pub unsafe fn da_en_oneway_gate_c_class_init() -> usize {
    let actor = call1(EN80_FN_801628C0, 0x640) as usize;
    if actor != 0 {
        call1(EN80_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5DE40));
        call1(EN80_FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(EN80_FN_8016A2F0, (actor + 0x544) as u32);
        call1(EN80_FN_8007F7A0, (actor + 0x558) as u32);
    }
    actor
}

/// Binds `g3d/ben.brres` and the per-side clip to the ben actor.
///
/// Observed sequence: reset the `+0x524` model block through `0x800690C0`
/// with the `0x80377C48` mask and length `0x20`; load the archive through
/// `0x800DF180(word at 0x8042A038 + 4, "ben", "g3d/ben.brres")` and store the
/// handle at `+0x540`; look up the clip named by the two-word table at
/// `0x80B5DE20` (indexed by the side byte `+0x348`) and bind it to `+0x544`
/// with the model block; finally finish both holders.
///
/// # Original
/// - Ghidra: `FUN_80ad9130` at `0x80AD9130` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9130_FUN_80ad9130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; side byte `+0x348`, model block `+0x524`,
///   archive word `+0x540`, animation holder `+0x544`.
///
/// # Side effects
/// Loads a BRRES archive, stores its handle and binds one clip.
///
/// # Safety
/// The model block, the archive helper and the clip table must be valid.
///
/// # Confidence
/// medium - the call order and the string addresses are literal; the argument
/// roles of `0x800DF180` and the unwritten words of the binding record are
/// `// inferred:`.
pub unsafe fn fn_80ad9130(this: usize) {
    call5(
        EN80_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN80_DAT_80377C48),
        0,
        0x20,
    );
    let archive = call3(
        EN80_FN_800DF180,
        platform::read_u32(EN80_DAT_8042A038).wrapping_add(4),
        crate::platform::rel(EN80_STR_80B5DE38),
        crate::platform::rel(EN80_STR_80B5DE28),
    );
    crate::game::layouts::DaEnOnewayGate::at(this as usize).set_unk_540(archive);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let clip_name = platform::read_u32(crate::platform::rel(EN80_PTR_80B5DE20) + side * 4);
    let clip = call2(EN80_FN_80239E30, (this + 0x540) as u32, clip_name);

    // observed: only the first word of the binding record is written here.
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = clip;
    call6(
        EN80_FN_8016A3A0,
        (this + 0x544) as u32,
        binding.as_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN80_FN_80064BF0, (this + 0x544) as u32);
    call1(EN80_FN_800690E0, (this + 0x524) as u32);
}

/// Fills the four-direction offset table and applies one entry to the position.
///
/// The table at `0x80B76940` is built once, guarded by the byte at
/// `0x80B76938`; the eight words are the pairs `(0, -16)`, `(0, 16)`,
/// `(16, 0)` and `(-16, 0)` taken from `0x80B30A08/0A0C/0A10`. The word at
/// `+0x550` selects the pair and the two floats are added to `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80ad93c0` at `0x80AD93C0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad93c0_FUN_80ad93c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction word `+0x550`, position `+0xAC/+0xB0`.
///
/// # Side effects
/// May fill the `0x80B76940` table, then writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// The BSS table must be writable and `+0x550` must be within `0..4`.
///
/// # Confidence
/// high - the guard, all eight table words and both adds are literal; the
/// values were read from the REL image.
pub unsafe fn fn_80ad93c0(this: usize) {
    if platform::read_u8(crate::platform::rel(EN80_BSS_80B76938)) == 0 {
        write_f32(crate::platform::rel(EN80_BSS_80B76940), read_f32(crate::platform::rel(EN80_DAT_80B30A08)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x04, read_f32(crate::platform::rel(EN80_DAT_80B30A0C)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x08, read_f32(crate::platform::rel(EN80_DAT_80B30A08)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x0C, read_f32(crate::platform::rel(EN80_DAT_80B30A10)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x10, read_f32(crate::platform::rel(EN80_DAT_80B30A10)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x14, read_f32(crate::platform::rel(EN80_DAT_80B30A08)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x18, read_f32(crate::platform::rel(EN80_DAT_80B30A0C)));
        write_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x1C, read_f32(crate::platform::rel(EN80_DAT_80B30A08)));
        platform::write_u8(crate::platform::rel(EN80_BSS_80B76938), 1);
    }

    let index = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as i32) as usize;
    let dx = read_f32(crate::platform::rel(EN80_BSS_80B76940) + index * 8);
    let dy = read_f32(crate::platform::rel(EN80_BSS_80B76940) + 0x04 + index * 8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + dx);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + dy);
}

/// Snaps the facing angle to the per-direction centre.
///
/// The `s16` table at `0x80B30A18` holds `0` for direction 0 and `-32768` for
/// direction 1; the word at `+0x550` selects the entry written to `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_80ad9450` at `0x80AD9450` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9450_FUN_80ad9450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction word `+0x550`.
///
/// # Side effects
/// Writes the facing angle `+0x104`.
///
/// # Safety
/// `+0x550` must be `0` or `1`.
///
/// # Confidence
/// high - one indexed halfword load and one store.
pub unsafe fn fn_80ad9450(this: usize) {
    let index = (crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as i32) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((platform::read_u16(crate::platform::rel(EN80_DAT_80B30A18) + index * 2)) as i16);
}

/// Installs the three-callback animator on the `+0x558` object.
///
/// Two lazily-filled BSS tables are built first (guards at `0x80B76960` and
/// `0x80B76988`): `0x80B76968..0x80B76984` gets `-8, 40, -8, -8, -40, 8, 8, 8`
/// and `0x80B76990..0x80B769AC` gets `16, -32, 16, -32, 32, -16, 32, -16`. The
/// animator is then installed through `0x8007FA40` with the `-8.0`/`40.0`/
/// `8.0`/`8.0` range, the `+0x558` object, the actor, the three contact
/// callbacks and the trailing `1, 0, 0` flags, and finally enabled.
///
/// # Original
/// - Ghidra: `FUN_80ad9470` at `0x80AD9470` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9470_FUN_80ad9470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; animator object `+0x558`.
///
/// # Side effects
/// May fill two BSS tables and installs/enables the animator.
///
/// # Safety
/// The BSS tables must be writable and the animator callbacks callable.
///
/// # Confidence
/// high - every table word, the four float arguments and the three callback
/// addresses are literal.
pub unsafe fn fn_80ad9470(this: usize) {
    if platform::read_u8(crate::platform::rel(EN80_BSS_80B76960)) == 0 {
        write_f32(crate::platform::rel(EN80_BSS_80B76968), read_f32(crate::platform::rel(EN80_DAT_80B30A20)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x04, read_f32(crate::platform::rel(EN80_DAT_80B30A24)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x08, read_f32(crate::platform::rel(EN80_DAT_80B30A20)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x0C, read_f32(crate::platform::rel(EN80_DAT_80B30A20)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x10, read_f32(crate::platform::rel(EN80_DAT_80B30A28)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x14, read_f32(crate::platform::rel(EN80_DAT_80B30A2C)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x18, read_f32(crate::platform::rel(EN80_DAT_80B30A2C)));
        write_f32(crate::platform::rel(EN80_BSS_80B76968) + 0x1C, read_f32(crate::platform::rel(EN80_DAT_80B30A2C)));
        platform::write_u8(crate::platform::rel(EN80_BSS_80B76960), 1);
    }

    if platform::read_u8(crate::platform::rel(EN80_BSS_80B76988)) == 0 {
        write_f32(crate::platform::rel(EN80_BSS_80B76990), read_f32(crate::platform::rel(EN80_DAT_80B30A10)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x04, read_f32(crate::platform::rel(EN80_DAT_80B30A30)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x08, read_f32(crate::platform::rel(EN80_DAT_80B30A10)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x0C, read_f32(crate::platform::rel(EN80_DAT_80B30A30)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x10, read_f32(crate::platform::rel(EN80_DAT_80B30A34)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x14, read_f32(crate::platform::rel(EN80_DAT_80B30A0C)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x18, read_f32(crate::platform::rel(EN80_DAT_80B30A34)));
        write_f32(crate::platform::rel(EN80_BSS_80B76990) + 0x1C, read_f32(crate::platform::rel(EN80_DAT_80B30A0C)));
        platform::write_u8(crate::platform::rel(EN80_BSS_80B76988), 1);
    }

    call12_f64x4(
        EN80_FN_8007FA40,
        read_f32(crate::platform::rel(EN80_DAT_80B30A20)) as f64,
        read_f32(crate::platform::rel(EN80_DAT_80B30A24)) as f64,
        read_f32(crate::platform::rel(EN80_DAT_80B30A2C)) as f64,
        read_f32(crate::platform::rel(EN80_DAT_80B30A2C)) as f64,
        (this + 0x558) as u32,
        this as u32,
        crate::platform::rel(EN80_FN_80AD9580) as u32,
        crate::platform::rel(EN80_FN_80AD9660) as u32,
        crate::platform::rel(EN80_FN_80AD9740) as u32,
        1,
        0,
        0,
    );
    call1(EN80_FN_8007F900, (this + 0x558) as u32);
}

/// First contact callback of the ben animator.
///
/// The neighbour's mode byte `+0x38C` must be `1` or `2`, the child of the
/// `+0x394` sub-object must answer non-zero to the name `0x80B76848`, and the
/// pair `(direction, side)` must be `(2, 1)` or `(3, 0)`; only then does the
/// actor switch state to `0x80B76888`.
///
/// # Original
/// - Ghidra: `FUN_80ad9580` at `0x80AD9580` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9580_FUN_80ad9580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`.
/// - `other` - the contacting actor; its mode byte is `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - every guard, the direction/side pairs and the state key are literal.
pub unsafe fn fn_80ad9580(this: usize, other: usize) {
    let mode = platform::read_u8(other + 0x38C);
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let sub_vtable = platform::read_u32(sub as usize) as usize;
    let child = call1(platform::read_u32(sub_vtable + 0x28) as usize, sub) as usize;
    let child_vtable = platform::read_u32(child) as usize;
    let answer = call2(
        platform::read_u32(child_vtable + 0x14) as usize,
        child as u32,
        crate::platform::rel(EN80_NAME_80B76848),
    );
    if answer == 0 {
        return;
    }

    let direction = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    if (direction == 2 && side == 1) || (direction == 3 && side == 0) {
        let vtable = platform::read_u32(this + crate::game::layouts::DaEnOnewayGate::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B76888),
        );
    }
}

/// Mirror copy of [`fn_80ad9580`]: the side test is inverted.
///
/// The same neighbour-mode and name guards apply; the state switch then needs
/// `(direction, side)` to be `(2, 0)` or `(3, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80ad9660` at `0x80AD9660` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9660_FUN_80ad9660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`.
/// - `other` - the contacting actor; its mode byte is `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - identical to [`fn_80ad9580`] except for the two side values, which
/// are literal.
pub unsafe fn fn_80ad9660(this: usize, other: usize) {
    let mode = platform::read_u8(other + 0x38C);
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let sub_vtable = platform::read_u32(sub as usize) as usize;
    let child = call1(platform::read_u32(sub_vtable + 0x28) as usize, sub) as usize;
    let child_vtable = platform::read_u32(child) as usize;
    let answer = call2(
        platform::read_u32(child_vtable + 0x14) as usize,
        child as u32,
        crate::platform::rel(EN80_NAME_80B76848),
    );
    if answer == 0 {
        return;
    }

    let direction = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    if (direction == 2 && side == 0) || (direction == 3 && side == 1) {
        let vtable = platform::read_u32(this + crate::game::layouts::DaEnOnewayGate::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B76888),
        );
    }
}

/// Third contact callback: resolves the direction by an x comparison.
///
/// The same neighbour-mode and name guards apply. Direction 0 switches when
/// the other actor is behind the tested edge (side 0 compares
/// `other.x < this.x`, side 1 the reverse); direction 1 uses the opposite
/// comparison. Any other direction does nothing.
///
/// # Original
/// - Ghidra: `FUN_80ad9740` at `0x80AD9740` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad9740_FUN_80ad9740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - ben actor; direction `+0x550`, side `+0x348`, x at `+0xAC`.
/// - `other` - the contacting actor; x at `+0xAC`, mode at `+0x38C`.
///
/// # Side effects
/// May change the actor state through class slot `+0xD4`.
///
/// # Safety
/// Both vtables and both name words must be valid.
///
/// # Confidence
/// high - all four comparisons, both directions and the state key are literal.
pub unsafe fn fn_80ad9740(this: usize, other: usize) {
    let mode = platform::read_u8(other + 0x38C);
    if mode != 1 && mode != 2 {
        return;
    }

    let sub = (this + 0x394) as u32;
    let sub_vtable = platform::read_u32(sub as usize) as usize;
    let child = call1(platform::read_u32(sub_vtable + 0x28) as usize, sub) as usize;
    let child_vtable = platform::read_u32(child) as usize;
    let answer = call2(
        platform::read_u32(child_vtable + 0x14) as usize,
        child as u32,
        crate::platform::rel(EN80_NAME_80B76848),
    );
    if answer == 0 {
        return;
    }

    let direction = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let own_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let other_x = read_f32(other + 0xAC);

    let touching = if direction == 0 {
        if side == 0 {
            other_x < own_x
        } else {
            own_x < other_x
        }
    } else if direction == 1 {
        if side == 0 {
            own_x < other_x
        } else {
            other_x < own_x
        }
    } else {
        false
    };

    if touching {
        let vtable = platform::read_u32(this + crate::game::layouts::DaEnOnewayGate::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN80_NAME_80B76888),
        );
    }
}

/// Deleting destructor of the `0x4BA0`-byte one-way gate actor.
///
/// The base teardown `0x8015F800(object, 0)` runs for every non-null object;
/// a positive `mode` then hands the storage back to the heap through
/// `0x802B9280`. The body is byte-identical to [`fn_80adb3d0`] and to the
/// deleting destructor of every other class in this file.
///
/// # Original
/// - Ghidra: `FUN_80ada1a0` at `0x80ADA1A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada1a0_FUN_80ada1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed actor of this class.
///
/// # Confidence
/// high - the guard, the teardown call and the mode test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_oneway_gate_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W95_FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(W95_FN_802B9280, object as u32);
        }
    }
    object
}

/// First argument-swapping forwarder of the gate's destructor pair.
///
/// # Original
/// - Ghidra: `FUN_80ada2c0` at `0x80ADA2C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada2c0_FUN_80ada2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; neither the target's role nor the hidden
/// `r12` this-adjust pointer is established.
pub unsafe fn s_f_state_id_da_en_oneway_gate_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_oneway_gate_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80ada2f0` at `0x80ADA2F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ada2f0_FUN_80ada2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_oneway_gate_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_oneway_gate_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 129b.10 `0x80AD98B0` four-player overlap probe -------------------------

/// Tests the actor's `+0x348`/`+0x550` box against the four player actors.
///
/// Two 16-float offset tables are filled on first use from the four literals
/// at `0x80B30A20..2C`; both stay in BSS. The body then builds the two x/y
/// corner pairs `this + T1[idx]`/`this + T2[idx]` (with `idx = side*8 +
/// slot*2`) and accepts when a player's `+0xAC` box and `+0xB0` +
/// `+0x1030` height overlap.
///
/// # Original
/// - Ghidra: `FUN_80ad98b0` at `0x80AD98B0` (544 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad98b0_FUN_80ad98b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the container/actor; `+0x348` side byte, `+0x550` slot word,
///   `+0xAC`/`+0xB0` world position.
///
/// # Returns
/// `0` when a player overlaps, `1` when none does.
///
/// # Side effects
/// Fills the two BSS offset tables once; otherwise reads only.
///
/// # Safety
/// `0x8005F900` and the player actors must be live.
///
/// # Confidence
/// high - the self-initialising tables, the `8.0` box and all four
/// comparisons are literal; the five `stfd`/`psq_st` pairs are spills.
pub unsafe fn fn_80ad98b0(this: usize) -> u32 {
    if platform::read_u8(crate::platform::rel(0x80B7_69B0)) == 0 {
        let order = [0usize, 1, 2, 3, 2, 1, 0, 3, 2, 1, 0, 3, 2, 3, 0, 1];
        let pool = [crate::platform::rel(0x80B3_0A20usize), crate::platform::rel(0x80B3_0A24), crate::platform::rel(0x80B3_0A28), crate::platform::rel(0x80B3_0A2C)];
        for (i, entry) in order.iter().enumerate() {
            write_f32(crate::platform::rel(0x80B7_69B8) + i * 4, read_f32(pool[*entry]));
        }
        platform::write_u8(crate::platform::rel(0x80B7_69B0), 1);
    }
    if platform::read_u8(crate::platform::rel(0x80B7_69F8)) == 0 {
        let order = [1usize, 0, 3, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 2, 1, 0];
        let pool = [crate::platform::rel(0x80B3_0A20usize), crate::platform::rel(0x80B3_0A24), crate::platform::rel(0x80B3_0A28), crate::platform::rel(0x80B3_0A2C)];
        for (i, entry) in order.iter().enumerate() {
            write_f32(crate::platform::rel(0x80B7_6A00) + i * 4, read_f32(pool[*entry]));
        }
        platform::write_u8(crate::platform::rel(0x80B7_69F8), 1);
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let slot = crate::game::layouts::DaEnOnewayGate::at(this as usize).unk_550() as usize;
    let index = side * 8 + slot * 2;
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let x0 = x + read_f32(crate::platform::rel(0x80B7_69B8) + index * 4);
    let x1 = x + read_f32(crate::platform::rel(0x80B7_6A00) + index * 4);
    let y0 = y + read_f32(crate::platform::rel(0x80B7_69B8) + (index + 1) * 4);
    let y1 = y + read_f32(crate::platform::rel(0x80B7_6A00) + (index + 1) * 4);
    let half = read_f32(crate::platform::rel(0x80B3_0A2C));

    for i in 0..4 {
        let player = call1(0x8005_F900, i as u32) as usize;
        if player == 0 {
            continue;
        }
        let px = read_f32(player + 0xAC);
        let py = read_f32(player + 0xB0);
        if x0 <= px + half
            && px - half <= x1
            && y1 <= py + read_f32(player + 0x1030)
            && py <= y0
        {
            return 0;
        }
    }
    1
}
