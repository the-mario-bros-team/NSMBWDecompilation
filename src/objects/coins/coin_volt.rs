//! `daEnCoinVolt_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a45100Flag, ActUnk80a45100Source};
use crate::game::layouts::{ActUnk80a45280};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnCoinVolt, FBase};
use crate::game::layouts::{DaEnCoinVoltCurrent, DaEnCoinVoltTarget};


/// Re-scans for a class-`0x23C` match and, if one exists, re-applies its
/// lane offset and switches to state `0x80353930`.
///
/// # Original
/// - Ghidra: `FUN_80a45780` at `0x80A45780` (100 bytes)
/// - Symbol: `daEnCoinVolt_c::executeState_SearchID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45780_FUN_80a45780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; key byte at `+0xADC`, class vtable at `+0x60`.
///
/// # Side effects
/// Calls [`find_volt_partner_80a45650`], then [`copy_source_word_to_unk_acc_80a456b0`] and [`apply_volt_offset_80a456c0`] with the
/// match, then the class `+0xD4` set-state method.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// medium - the guard and all three calls are literal; the export prints
/// [`find_volt_partner_80a45650`] with no argument, so `this` is passed by inference.
pub unsafe fn execute_state_search_id_80a45780(this: usize) {
    let found = crate::platform::in_frame(crate::platform::rel(0x80A4_5650u32), || find_volt_partner_80a45650(this));
    if found != 0 {
        copy_source_word_to_unk_acc_80a456b0(this, found);
        crate::platform::in_frame(crate::platform::rel(0x80A4_56C0u32), || apply_volt_offset_80a456c0(this));
        let set_state =
            platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, EN59_STATE_80353930);
    }
}


/// Allocating constructor of the first `0xAE8`-byte actor in this block.
///
/// Same sub-object chain as [`class_init_80a44830`], plus the second model block at
/// `+0x8D0` and the second animation bank at `+0x8F0`..`+0xA2C`. The class
/// vtable written last is `0x80B41444`.
///
/// # Original
/// - Ghidra: `FUN_80a45100` at `0x80A45100` (384 bytes)
/// - Symbol: `daEnCoinVolt_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45100_FUN_80a45100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD6C` entry call and the `0x802DCDB8` exit
///   call; they are the `_savegpr_25`/`_restgpr_25` pair.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates and initialises `0xAE8` bytes; writes the temporary vtables
/// `0x80301EA8`/`0x80B3A828`/`0x80302D78` and the class vtable `0x80B41444`;
/// clears `+0x768`, `+0x8EC`, `+0x8A0`, `+0x8A4`, `+0x8C4`, `+0xA24`,
/// `+0xA28`, `+0xA48`..`+0xA50`, `+0xAC4` and `+0xAC8`.
///
/// # Safety
/// Must run on a PowerPC target with the REL loaded.
///
/// # Confidence
/// high - size, vtables and every sub-object offset are literal.
pub unsafe fn class_init_80a45100() -> usize {
    let actor = call1(EN59_FN_801628C0, 0xAE8) as usize;
    if actor != 0 {
        call1(EN59_FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80301EA8);
        call1(EN59_FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3A828));
        call1(EN59_FN_800145B0, (actor + 0x698) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, EN59_VT_80302D78);
        call1(EN59_FN_80069020, (actor + 0x74C) as u32);
        DaEnCoinVolt::at(actor).set_unk_768(0);
        call1(EN59_FN_80169CD0, (actor + 0x76C) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7AC) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x7EC) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinVolt::OFFSET_UNK_82C) as u32);
        DaEnCoinVolt::at(actor).set_unk_82c(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinVolt::OFFSET_UNK_864) as u32);
        DaEnCoinVolt::at(actor).set_unk_864(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinVolt::at(actor).set_unk_89c(EN59_VT_803295D8);
        DaEnCoinVolt::at(actor).set_unk_8a0(0);
        DaEnCoinVolt::at(actor).set_unk_8a4(0);
        call1(EN59_FN_8016A5E0, (actor + 0x8A8) as u32);
        DaEnCoinVolt::at(actor).set_unk_89c(EN59_VT_80329578);
        DaEnCoinVolt::at(actor).set_unk_8c4(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B3EED4));
        call1(EN59_FN_80069020, (actor + 0x8D0) as u32);
        DaEnCoinVolt::at(actor).set_unk_8ec(0);
        call1(EN59_FN_80169CD0, (actor + 0x8F0) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x930) as u32);
        call1(EN59_FN_80169CD0, (actor + 0x970) as u32);
        call1(EN59_FN_80168D10, (actor + DaEnCoinVolt::OFFSET_UNK_9B0) as u32);
        DaEnCoinVolt::at(actor).set_unk_9b0(crate::platform::rel(EN59_VT_80B330E0));
        call1(EN59_FN_80168D10, (actor + DaEnCoinVolt::OFFSET_UNK_9E8) as u32);
        DaEnCoinVolt::at(actor).set_unk_9e8(crate::platform::rel(EN59_VT_80B330E0));
        DaEnCoinVolt::at(actor).set_unk_a20(EN59_VT_803295D8);
        DaEnCoinVolt::at(actor).set_unk_a24(0);
        DaEnCoinVolt::at(actor).set_unk_a28(0);
        call1(EN59_FN_8016A5E0, (actor + 0xA2C) as u32);
        DaEnCoinVolt::at(actor).set_unk_a20(EN59_VT_80329578);
        DaEnCoinVolt::at(actor).set_unk_a48(0);
        DaEnCoinVolt::at(actor).set_unk_a4c(0);
        DaEnCoinVolt::at(actor).set_unk_a50(0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(EN59_VT_80B41444));
        DaEnCoinVolt::at(actor).set_unk_ac4(0);
        DaEnCoinVolt::at(actor).set_unk_ac8(0);
    }
    actor
}

/// Spawn/placement initialiser for the first `0xAE8` actor: decodes the four
/// fields packed into the word at `+0x04`, snaps the actor to the next free
/// grid cell and installs the two effect callbacks.
///
/// # Original
/// - Ghidra: `FUN_80a45280` at `0x80A45280` (728 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45280_FUN_80a45280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; spawn word at `+0x04`, position at `+0xAC`/`+0xB0`/
///   `+0xB4`, target at `+0xAC4`.
///
/// # Returns
/// `1` when the grid cell was free and the actor was placed, `2` when the
/// cell was occupied (the caller's `0x80429D14` flag then gets bit `0`).
///
/// # Side effects
/// Copies the old position to `+0x6E8..+0x6F0`, quantises it for the
/// `0x80077810` grid probe, and on success:
/// `+0xAD0 = word[0..4)`, `+0xAD8 = (word >> 4) & 7` as a float,
/// `+0xADC = word >> 28`, `+0xACC = 0`; the vertical spawn value is `500.0`
/// (`0x80B2C788`) normally or `-3000.0` (`0x80B2C784`) when the grid object's
/// byte is non-zero or bit `8` of the word is set. The horizontal axis
/// (`+0xAD4`) is the x word for lanes `0..1` and the z word otherwise.
/// The actor is then re-parented to the grid object at `0x80429DD0` through
/// `0x80161800`/`0x80161750`, its matrix is refreshed, `+0x6A0` is set to
/// `0x1E`, the `0x800146B0` placement helper runs, the `0x80027310` mode is
/// chosen from `0x8042BB18`, the two callback slots `+0x6D4`/`+0x578` are set
/// to `0x80A3F360`, and the actor is either put in state `0x80B70CA8`
/// (no class-`0x23C` match) or positioned through [`copy_source_word_to_unk_acc_80a456b0`]/
/// [`apply_volt_offset_80a456c0`] and put in state `0x80353930`.
///
/// # Safety
/// The grid object and target slot must be valid; `this` writable.
///
/// # Confidence
/// medium - every store, table address and call is literal, but the packed
/// spawn-word fields and the two state descriptors are named from their use,
/// not from symbols.
pub unsafe fn create_volt_coin_80a45280(this: usize) -> u32 {
    DaEnCoinVolt::at(this).set_unk_6e8(DBaseActor::at(this).pos().x());
    DaEnCoinVolt::at(this).set_unk_6ec(DBaseActor::at(this).pos().y());
    DaEnCoinVolt::at(this).set_unk_6f0(DBaseActor::at(this).pos().z());

    let grid = call4(
        EN59_FN_80077810,
        platform::read_u32(EN59_DAT_80429DD0),
        (DBaseActor::at(this).pos().x() as i32 as u32) & 0xFFFF,
        ((-DBaseActor::at(this).pos().y()) as i32 as u32) & 0xFFFF,
        platform::read_u8(EN59_DAT_80429D28) as u32,
    );
    if grid != 0 {
        // observed 0x80A4530C..0x80A45314: `lbz` / `ori 1` / `stb` - a
        // one-byte read-modify-write of the object the global points at.
        let flag = platform::read_u32(EN59_DAT_80429D14) as usize;
        ActUnk80a45100Flag::at(flag).set_unk_0(ActUnk80a45100Flag::at(flag).unk_0() | 1);
        return 2;
    }

    let word = FBase::at(this).params();
    let lane = word & 0xF;
    let above = (word >> 8) & 1;
    let lift = (word >> 4) & 7;
    let y = DBaseActor::at(this).pos().y() - read_f32(crate::platform::rel(EN59_DAT_80B2C780));
    DBaseActor::at(this).pos().set_x(DBaseActor::at(this).pos().x() + read_f32(crate::platform::rel(EN59_DAT_80B2C780)));
    DBaseActor::at(this).pos().set_y(y);
    DaEnCoinVolt::at(this).set_unk_710(0);
    DaEnCoinVolt::at(this).set_unk_ad0((lane) as i32);
    DaEnCoinVolt::at(this).set_unk_ad8(lift as f32);
    DaEnCoinVolt::at(this).set_unk_adc((word >> 0x1C) as u8);
    DaEnCoinVolt::at(this).set_unk_acc(0);
    if platform::read_u8(EN59_DAT_80429D28) == 0 {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(EN59_DAT_80B2C788)));
    } else {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(EN59_DAT_80B2C784)));
    }
    if above != 0 {
        DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(EN59_DAT_80B2C784)));
        DaEnCoinVolt::at(this).set_unk_6f0(read_f32(crate::platform::rel(EN59_DAT_80B2C784)));
    }
    if lane < 2 {
        DaEnCoinVolt::at(this).set_unk_ad4(DBaseActor::at(this).pos().x());
    } else {
        DaEnCoinVolt::at(this).set_unk_ad4(DBaseActor::at(this).pos().y());
    }

    DActor::at(this).set_unk_36d(0);
    let previous = DaEnCoinVolt::at(this).unk_ac4() as usize;
    DBaseActor::at(this).scale().set_x(read_f32(crate::platform::rel(EN59_DAT_80B2C78C)));
    DBaseActor::at(this).scale().set_y(read_f32(crate::platform::rel(EN59_DAT_80B2C78C)));
    DBaseActor::at(this).scale().set_z(read_f32(crate::platform::rel(EN59_DAT_80B2C78C)));
    let current = platform::read_u32(EN59_DAT_80429DD0) as usize;
    if current != previous {
        if previous != 0 {
            // observed: the original adds 100 to the pointer and skips the
            // addend when the slot holds the -100 sentinel.
            let addend = if previous != 0xFFFF_FF9C { previous } else { 0 };
            let base = (previous as u32).wrapping_add(100);
            call3(
                EN59_FN_80161800,
                base,
                (this + DaEnCoinVolt::OFFSET_UNK_AC4) as u32,
                addend as u32,
            );
        }
        if current != 0 {
            let addend = if current != 0xFFFF_FF9C { current } else { 0 };
            let base = (current as u32).wrapping_add(100);
            call3(
                EN59_FN_80161750,
                base,
                (this + DaEnCoinVolt::OFFSET_UNK_AC4) as u32,
                addend as u32,
            );
        }
    }

    let handle = call2(EN59_FN_80078520, DaEnCoinVolt::at(this).unk_ac4(), 0);
    call2(EN59_FN_80014820, handle, (this + 0x698) as u32);
    DaEnCoinVolt::at(this).set_unk_6a0(0x1E);
    call4_f64x3(
        EN59_FN_800146B0,
        DaEnCoinVolt::at(this).unk_6e8() as f64,
        -(DaEnCoinVolt::at(this).unk_6ec() as f64),
        DBaseActor::at(this).pos().z() as f64,
        (this + 0x698) as u32,
    );
    let mode = if above == 0 {
        1
    } else {
        platform::read_u8(above as usize + EN59_DAT_8042BB18) as u32
    };
    let _ = crate::platform::in_frame(0x8002_7310, || crate::ui::hud::register_probe_record_2de8_80027310(this, mode));

    DaEnCoinVolt::at(this).set_unk_6d0(0);
    DaEnCoinVolt::at(this).set_unk_6d4(crate::platform::rel(EN59_FN_80A3F360) as u32);
    DaEnCoinVolt::at(this).set_unk_6d8(0);
    DaEnCoinVolt::at(this).set_unk_574(0);
    DaEnCoinVolt::at(this).set_unk_578(crate::platform::rel(EN59_FN_80A3F360) as u32);
    DaEnCoinVolt::at(this).set_unk_57c(0);
    DActor::at(this).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_DAT_80B2C790))));
    DActor::at(this).visible_offset().set_y(read_f32(crate::platform::rel(EN59_DAT_80B2C780)));
    DActor::at(this).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_DAT_80B2C794))));
    DActor::at(this).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN59_DAT_80B2C794))));

    let found = crate::platform::in_frame(crate::platform::rel(0x80A4_5650u32), || find_volt_partner_80a45650(this));
    let set_state =
        platform::read_u32(platform::read_u32(this + DBase::OFFSET_VPTR) as usize + 0xD4) as usize;
    if found == 0 {
        call2(set_state, this as u32, crate::platform::rel(EN59_STATE_80B70CA8));
    } else {
        copy_source_word_to_unk_acc_80a456b0(this, found);
        crate::platform::in_frame(crate::platform::rel(0x80A4_56C0u32), || apply_volt_offset_80a456c0(this));
        call2(set_state, this as u32, EN59_STATE_80353930);
    }
    1
}

/// Scans every live class-`0x23C` object for the one whose byte `+0x438`
/// equals the actor's `+0xADC`.
///
/// # Original
/// - Ghidra: `FUN_80a45650` at `0x80A45650` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45650_FUN_80a45650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; key byte at `+0xADC`.
///
/// # Returns
/// The first matching object, or `0` when the enumeration ends.
///
/// # Side effects
/// Repeatedly calls the class enumerator `0x80162D50(0x23C, previous)`.
///
/// # Safety
/// The enumerated objects must remain valid during the scan.
///
/// # Confidence
/// medium - the loop and both comparisons are literal; class `0x23C` and
/// byte `+0x438` are named from the call shape only.
pub unsafe fn find_volt_partner_80a45650(this: usize) -> usize {
    let mut current = 0u32;
    loop {
        current = call2(EN59_FN_80162D50, 0x23C, current);
        if current == 0 {
            return 0;
        }
        if DaEnCoinVolt::at(this).unk_adc() == DaEnCoinVoltCurrent::at(current as usize).unk_438() {
            return current as usize;
        }
    }
}

/// Stores the first word of the selected object into the actor's `+0xACC`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80a456b0` at `0x80A456B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a456b0_FUN_80a456b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; slot at `+0xACC`.
/// - `source` - Object whose first word is copied.
///
/// # Side effects
/// One word write.
///
/// # Safety
/// `source` must be readable.
///
/// # Confidence
/// high - a single literal load/store.
pub unsafe fn copy_source_word_to_unk_acc_80a456b0(this: usize, source: usize) {
    DaEnCoinVolt::at(this).set_unk_acc(ActUnk80a45100Source::at(source).unk_0());
}

/// Re-applies the lane offset selected by `+0xAD0` using the selected
/// object's width at `+0x434` and the actor's lift value at `+0xAD8`.
///
/// # Original
/// - Ghidra: `FUN_80a456c0` at `0x80A456C0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a456c0_FUN_80a456c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Actor; slot at `+0xACC`, lane at `+0xAD0`, base coordinate at
///   `+0xAD4`, lift at `+0xAD8`.
///
/// # Side effects
/// Resolves the object with `0x80162D00(slot)`. Lane `0` adds the scaled
/// width to x, lane `1` subtracts it from x, lane `2` adds it to z and every
/// other lane subtracts it from z.
///
/// # Safety
/// The resolved object must be readable; `this` writable.
///
/// # Confidence
/// medium - all four branches and both field reads are literal; the axes are
/// inferred from the four-way pattern.
pub unsafe fn apply_volt_offset_80a456c0(this: usize) {
    let target = call1(EN59_FN_80162D00, DaEnCoinVolt::at(this).unk_acc()) as usize;
    if target != 0 {
        let lane = DaEnCoinVolt::at(this).unk_ad0();
        let delta = DaEnCoinVoltTarget::at(target).unk_434() * DaEnCoinVolt::at(this).unk_ad8();
        match lane {
            0 => DBaseActor::at(this).pos().set_x(DaEnCoinVolt::at(this).unk_ad4() + delta),
            1 => DBaseActor::at(this).pos().set_x(DaEnCoinVolt::at(this).unk_ad4() - delta),
            2 => ActUnk80a45280::at(this).set_unk_b0(DaEnCoinVolt::at(this).unk_ad4() + delta),
            _ => ActUnk80a45280::at(this).set_unk_b0(DaEnCoinVolt::at(this).unk_ad4() - delta),
        }
    }
}

/// Deleting destructor for the `0xAE0`-byte actor in this block.
///
/// # Original
/// - Ghidra: `FUN_80a45ab0` at `0x80A45AB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45ab0_FUN_80a45ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - Object to tear down; may be null.
/// - `free_flag` - positive values free the allocation.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for a positive flag, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live instance or null.
///
/// # Confidence
/// high - the null test, the base call and the free test are literal.
pub unsafe fn destroy_state_id_80a45ab0(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        call2(EN59_FN_8015F800, this as u32, 0);
        if free_flag > 0 {
            call1(EN59_FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80A45BD0`.
///
/// # Original
/// - Ghidra: `FUN_80a45bd0` at `0x80A45BD0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45bd0_FUN_80a45bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is unknown.
pub unsafe fn call_interface_slot_18_80a45bd0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder at `0x80A45C00`.
///
/// # Original
/// - Ghidra: `FUN_80a45c00` at `0x80A45C00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a45c00_FUN_80a45c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical to [`call_interface_slot_18_80a45bd0`]; only the address differs.
pub unsafe fn call_interface_slot_24_80a45c00(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
