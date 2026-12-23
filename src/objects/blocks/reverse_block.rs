//! `daReverseBlock_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaReverseBlock};
use crate::game::layouts::{DaReverseBlockBase};


// ---------------------------------------------------------------------------
// Wave 54: adjacent `0x8072A8E0` / rotating-pedestal helpers
// ---------------------------------------------------------------------------

/// Clears the eight state words at `+0x584..+0x5A0`.
///
/// # Original
/// - Ghidra: `FUN_8072ac00` at `0x8072ac00` (40 bytes)
/// - Symbol: `daReverseBlock_c::resetPlayerData()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ac00_FUN_8072ac00.c`
///
/// # Arguments
/// * `this` - object built by [`class_init_8072a8e0`] (the `0x5A8`-byte constructor).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x584`, `+0x588`, `+0x58C`, `+0x590`, `+0x594`, `+0x598`,
/// `+0x59C` and `+0x5A0`.
///
/// # Safety
/// `this` must be live for `+0x584..+0x5A4`.
///
/// # Confidence
/// high - the eight stores are literal; the owning class is `// inferred:` from
/// the constructor size.
pub unsafe fn reset_player_data(this: usize) {
    for index in 0..8usize {
        platform::write_u32(this + DaReverseBlock::OFFSET_UNK_584 + index * 4, 0);
    }
}

/// Updates the rider's flag byte from one 8-byte slot when the slot disagrees with the actor.
///
/// # Original
/// - Ghidra: `FUN_8072ad60` at `0x8072AD60` (100 bytes)
/// - Symbol: `daReverseBlock_c::updatePlayer(dAcPy_c* player, int index)`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ad60_FUN_8072ad60.c`
///
/// # Arguments
/// * `actor` - live `0x5A8`-byte actor; slot array at `+0x584`.
/// * `rider` - rider/candidate actor; its flag byte is at `+0x38F`.
/// * `slot` - slot index, `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the slot words `+0x584 + slot*8` and `+0x588 + slot*8`. When the second
/// word is zero and the first is non-zero while the rider flag is already `1`,
/// the rider flag is written back as `0`; when the second word is non-zero and
/// the rider flag is `0`, it is written as `1`. Otherwise nothing is written.
///
/// # Safety
/// `slot` must be below 4 and `rider` must be a live actor.
///
/// # Confidence
/// medium - the reads and the single store are literal; the "second word" role
/// and the asymmetry of the two branches are `// unknown:`.
pub unsafe fn update_player(actor: usize, rider: usize, slot: u32) {
    let base = actor + slot as usize * 8;
    let first = DaReverseBlockBase::at(base as usize).unk_584();
    let second = DaReverseBlockBase::at(base as usize).unk_588();
    let flag = DActor::at(rider).layer() as i8;

    let mut write = false;
    let mut value = 0u8;
    if second == 0 {
        if first != 0 && flag == 1 {
            write = true;
            value = 0;
        }
    } else if flag == 0 {
        write = true;
        value = 1;
    }

    if write {
        DActor::at(rider).set_layer(value);
    }
}


/// Allocates `0x5A8` bytes and constructs the actor whose vtable is
/// `0x8080BA44`, with three `0x8008C200` subobjects.
///
/// # Original
/// `FUN_8072A8E0`, `0x8072A8E0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072a8e0_FUN_8072a8e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110` and `0x8008C200` three times; writes
/// `+0x60`, `+0x394`, `+0x438` and `+0x4DC`.
///
/// # Safety
/// The allocator, base constructor and `0x8008C200` initialiser must be
/// initialised.
///
/// # Confidence
/// high - allocation and every call offset are explicit; the class identity
/// is `// unknown:`.
pub unsafe fn class_init_8072a8e0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5A8) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_BA44));
        abi_call1!(0x8008_C200, object + 0x394);
        abi_call1!(0x8008_C200, object + 0x438);
        abi_call1!(0x8008_C200, object + 0x4DC);
    }
    object
}
