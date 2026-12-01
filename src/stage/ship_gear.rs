//! `daShipGear_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads `g3d/obj_Hgear.brres` and the pane selected by the variant word.
///
/// # Original
/// `FUN_80734D70`, `0x80734d70`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80734d70_FUN_80734d70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - gear object from [`fn_80734950`]; accessor `+0x3D0`,
///   resource `+0x3EC`, model `+0x3F0`, variant `+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, selects an `obj_Hgear_S` pane from the pointer table at
/// `0x8080D8C8` using the signed word at `+0x514`, binds it at priority
/// `0x20`, then closes the accessor.
///
/// # Safety
/// `actor` must be live, `+0x514` must index an existing table entry, and
/// the NW4R resource manager must be initialised.
///
/// # Confidence
/// high - the table base and index field are explicit.
pub unsafe fn fn_80734d70(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_D8E8u32),
        crate::platform::rel(0x8080_D8D4u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let variant = platform::read_i32(actor + 0x514) as usize;
    let pane = platform::read_u32(crate::platform::rel(0x8080_D8C8) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Advances the four-channel audio state of a rotating actor.
///
/// # Original
/// - Ghidra: `FUN_80734e30` at `0x80734E30` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734e30_FUN_80734e30.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: the head `bl` target
///   is `0x802DCD74` (`_savegpr`) and the tail `bl` is `0x802DCDC0`
///   (`_restgpr`); neither is emitted. Loop bound is `cmpi cr0,28,r28,4` +
///   `bc 12,0` (four slots).
///
/// # Arguments
/// * `this` - live actor; pending flags `+0x534..+0x537`, latched flags
///   `+0x538..+0x53B`, angle `+0x51C`, gain `+0x520`, output `+0x524..+0x530`,
///   ready word `+0x518`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x518` and the four output floats, then for each slot whose latched
/// flag is `1` and whose pending flag is `0` fades `160.0 * [+0x520]` through the
/// sine of the GQR3 sample at `+0x51C`, negates it when `+0x348` is zero and
/// stores `0.5 *` that value; finally shifts `+0x534..+0x537` into
/// `+0x538..+0x53B` and clears the pending bytes.
///
/// # Safety
/// `this` must be writable over `+0x348..+0x53B`.
///
/// # Confidence
/// high - the salt constants are literal (`0x807CD8CC`=160.0, `0x807CD8D0`=0.0,
/// `0x807CD8E0`=0.00390625, `0x807CD8E4`=0.5); the sample is `lha 0x51C` ->
/// `sth` -> `psq_l ...,1,3` with GQR3 = 0x00050005, i.e. the stored halfword
/// reinterpreted as an unsigned 16-bit sample.
pub unsafe fn fn_80734e30(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_D8D0));
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_518(0);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_524(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_528(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_52c(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_530(zero);

    let gain = platform::read_f32(crate::platform::rel(0x807C_D8CC));
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_D8E0));
    let half = platform::read_f32(crate::platform::rel(0x807C_D8E4));

    for slot in 0..4usize {
        if platform::read_u8(this + 0x538 + slot) == 1
            && platform::read_u8(this + 0x534 + slot) == 0
        {
            // observed: `lha 0x51C` -> `sth` -> `psq_l f0,0x0(r30),1,3`.
            let sample = crate::game::layouts::DaShipGear::at(this as usize).unk_51c() as f32;
            let sine = f32_of_f32(0x8023_7BD0, inverse256 * sample);
            let mut value = (gain * crate::game::layouts::DaShipGear::at(this as usize).unk_520()) * sine;
            if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                value = -value;
            }
            platform::write_f32(this + 0x524 + slot * 4, half * value);
            crate::game::layouts::DaShipGear::at(this as usize).set_unk_518(1);
        }
    }

    // observed: all four bytes are read before the writes, then shifted up and
    // the pending bytes are cleared.
    let pending = [
        crate::game::layouts::DaShipGear::at(this as usize).unk_534(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_535(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_536(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_537(),
    ];
    for slot in 0..4usize {
        platform::write_u8(this + 0x538 + slot, pending[slot]);
        platform::write_u8(this + 0x534 + slot, 0);
    }
}

/// Marks the slot of a `kind` 1/2 child in the caller's `+0x534` byte array.
///
/// Reads the child kind at `actor+0x38C`. Only kinds `1` and `2` are handled:
/// the child's `+0x6C` virtual (vtable at `actor+0x60`) returns a pointer to a
/// slot byte, and that byte (sign-extended, as `extsb r0,r0` requires) indexes
/// the `+0x534` table, whose entry is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80734d00` at `0x8073_4D00` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734d00_FUN_80734d00.c`
///
/// # Arguments
/// * `this` - object owning the `+0x534` slot table.
/// * `actor` - child object; kind byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this[+0x534 + (s8)slot] = 1`.
///
/// # Safety
/// `actor` must be live; its `+0x60` vtable slot `+0x6C` must return a readable
/// byte pointer, and `this` must have room for the indexed byte.
///
/// # Confidence
/// high - the kind test, the `lwz r12,0x60` / slot `0x6C` dispatch and the
/// `lbz`+`extsb` sign extension are all explicit; the `+0x6C` slot is modelled
/// with [`actor_method0`], which reads the vtable at `obj+0x60`.
pub unsafe fn fn_80734d00(this: usize, actor: usize) {
    let kind = platform::read_u8(actor + 0x38C);
    if kind == 1 || kind == 2 {
        let slot_ptr = actor_method0(actor, 0x6C) as usize;
        // observed: `lbz r0,0(r3)` + `extsb r0,r0`, then `add r3,r31,r0`.
        let index = platform::read_u8(slot_ptr) as i8 as isize;
        platform::write_u8((this as isize + 0x534 + index) as usize, 1);
    }
}
