//! `daFloorJrCMgr_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80686240Accepted, Rec80686240State, Rec80686350Record, RecDaFloorJrCMgrExecuteStateIdleElement, RecDaFloorJrCMgrExecuteStateIdlePlayerObject};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaFloorJrCMgr};
use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 17: remaining in-place constructors (0x806856E0..0x807B1700)
//
// These thirteen constructors were the last untranslated members of the
// `0x80064110`/`0x80066FC0`/`0x800E19B0` actor-constructor families. None of
// them contains a class string, so every class attribution below is
// `// unknown:`; the bodies, vtables and field offsets are explicit.
// ---------------------------------------------------------------------------

/// Constructs the actor whose class vtable is `0x807EDE64`.
///
/// The object is built in place. It receives a shared base constructor, the
/// class vtable at `+0x60`, two interface groups (`+0x394` and `+0x3D4`), a
/// `0x807EDF98` helper block at `+0x458`, a `0x807EDF48` block at `+0x4D4`, and
/// two `0x802DC9A0` callback tables at `+0x474` and the surrounding state data.
///
/// # Original
/// `FUN_806856E0`, `0x806856E0`, 392 bytes,
/// `work/ghidra/rel-d_basesNP/export/806856e0_FUN_806856e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064110`, `0x8015FC90` twice and `0x802DC9A0`; writes `+0x60`,
/// `+0x394..+0x3EC`, `+0x410`, `+0x458..+0x4EC`.
///
/// # Safety
/// `actor` must point to a whole writable object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - every store and both interface wrappers are explicit; the class
/// identity is `// unknown:`.
pub unsafe fn da_floor_jr_c_mgr_da_floor_jr_c_mgr_c(actor: usize) {
    // observed: 0x802DCD60 is a compiler save/restore helper that returns
    // `this`; it has no Rust-visible effect beyond supplying `actor`.
    abi_call1!(0x8006_4110, actor);
    DaFloorJrCMgr::at(actor).set_unk_394(crate::platform::rel(0x807E_DFE8));
    platform::write_u32(actor + DActor::OFFSET_VPTR, 0x8030_EBB8);
    DaFloorJrCMgr::at(actor).set_unk_398(crate::platform::rel(0x807E_E058));
    DaFloorJrCMgr::at(actor).set_unk_39c(crate::platform::rel(0x807D_1018));
    DaFloorJrCMgr::at(actor).set_unk_3a0(crate::platform::rel(0x807E_E088));
    DaFloorJrCMgr::at(actor).set_unk_3a4(crate::platform::rel(0x807E_E0A0));
    DaFloorJrCMgr::at(actor).set_unk_3a8(actor as u32);
    DaFloorJrCMgr::at(actor).set_unk_3ac(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DaFloorJrCMgr::OFFSET_UNK_3B0,
        actor + DaFloorJrCMgr::OFFSET_UNK_39C,
        actor + DaFloorJrCMgr::OFFSET_UNK_3A0,
        0x8037_7A04
    );

    DaFloorJrCMgr::at(actor).set_unk_3d4(crate::platform::rel(0x807E_E058));
    DaFloorJrCMgr::at(actor).set_unk_398(crate::platform::rel(0x807E_E028));
    DaFloorJrCMgr::at(actor).set_unk_3d8(crate::platform::rel(0x807D_1018));
    DaFloorJrCMgr::at(actor).set_unk_3dc(crate::platform::rel(0x807E_E088));
    DaFloorJrCMgr::at(actor).set_unk_3e0(crate::platform::rel(0x807E_E0A0));
    DaFloorJrCMgr::at(actor).set_unk_3e4(actor as u32);
    DaFloorJrCMgr::at(actor).set_unk_3e8(0);
    abi_call4!(
        0x8015_FC90,
        actor + DaFloorJrCMgr::OFFSET_UNK_3EC,
        actor + DaFloorJrCMgr::OFFSET_UNK_3D8,
        actor + DaFloorJrCMgr::OFFSET_UNK_3DC,
        0x8037_7A04
    );

    DaFloorJrCMgr::at(actor).set_unk_410((actor + DaFloorJrCMgr::OFFSET_UNK_398) as u32);
    DaFloorJrCMgr::at(actor).set_unk_394(crate::platform::rel(0x807E_DFA8));
    DaFloorJrCMgr::at(actor).set_unk_3d4(crate::platform::rel(0x807E_E028));
    platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x807E_DE64));
    DaFloorJrCMgr::at(actor).set_unk_464(0x8035_0068);
    DaFloorJrCMgr::at(actor).set_unk_460((actor + DaFloorJrCMgr::OFFSET_UNK_464) as u32);
    DaFloorJrCMgr::at(actor).set_unk_45c(0);
    DaFloorJrCMgr::at(actor).set_unk_468((actor + DaFloorJrCMgr::OFFSET_UNK_458) as u32);
    DaFloorJrCMgr::at(actor).set_unk_46c(0);
    DaFloorJrCMgr::at(actor).set_unk_470(0);
    DaFloorJrCMgr::at(actor).set_unk_458(crate::platform::rel(0x807E_DF98));
    // unknown: 0x802DC9A0 builds a callback table (stride 0x18, 4 entries).
    abi_call5!(
        0x802D_C9A0,
        actor + DaFloorJrCMgr::OFFSET_UNK_474,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    DaFloorJrCMgr::at(actor).set_unk_4d8(0);
    DaFloorJrCMgr::at(actor).set_unk_4dc(0);
    DaFloorJrCMgr::at(actor).set_unk_4d4(crate::platform::rel(0x807E_DF48));
    DaFloorJrCMgr::at(actor).set_unk_4e0(crate::platform::rel(0x807E_E144));
    DaFloorJrCMgr::at(actor).set_unk_4e4(0);
    DaFloorJrCMgr::at(actor).set_unk_4e8(0);
    DaFloorJrCMgr::at(actor).set_unk_4ec(0);
    // observed: 0x802DCDAC is a compiler save/restore thunk; omitted.
}

/// Frees one board variant without running its interface release.
///
/// # Original
/// - Ghidra: `FUN_806858b0` at `0x806858B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806858b0_FUN_806858b0.c`
///
/// # Arguments
/// * `actor` - object to free; may be null.
/// * `free` - when positive, `0x802B9280` is called.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x802B9280(actor)` when `free > 0`.
///
/// # Safety
/// `actor` must be a live object or zero.
///
/// # Confidence
/// high - the two guards and the single call are explicit; the C prints the
/// call without an argument, matching the `abi_call1!` fixups used elsewhere
/// in this file.
pub unsafe fn free_when_flagged_806858b0(actor: usize, free: i32) -> usize {
    if actor != 0 && free > 0 {
        abi_call1!(0x802B_9280, actor);
    }
    actor
}

/// Releases one board sub-object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806858f0` at `0x806858F0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806858f0_FUN_806858f0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live sub-object at least `0x1C` bytes long, or zero.
///
/// # Confidence
/// high - the nested guards and both calls are explicit.
pub unsafe fn release_board_sub_object_806858f0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Releases the second board sub-object with the same body as
/// [`release_board_sub_object_806858f0`].
///
/// # Original
/// - Ghidra: `FUN_80685950` at `0x80685950` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685950_FUN_80685950.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live sub-object at least `0x1C` bytes long, or zero.
///
/// # Confidence
/// high - the two bodies are byte-for-byte the same shape; only the address
/// differs, so this is the second instantiation of one destructor template.
pub unsafe fn destroy_member_and_free_80685950(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Constructs one 0x18-byte interface record with vtable `0x807EDF8C`.
///
/// These records fill the four-entry table at `+0x474` of the object built by
/// [`da_floor_jr_c_mgr_da_floor_jr_c_mgr_c`]; the sibling destructor is `0x80685BA0`.
///
/// # Original
/// - Ghidra: `FUN_80685b50` at `0x80685B50` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685b50_FUN_80685b50.c`
///
/// # Arguments
/// * `record` - writable 0x18-byte element.
///
/// # Returns
/// The same `record` pointer.
///
/// # Side effects
/// Clears `+0x04` and `+0x08`, writes vtable `0x807EDF8C` at `+0x00`, and
/// builds the `0x800E8300` sub-object at `+0x0C`.
///
/// # Safety
/// `record` must be a writable 0x18-byte block.
///
/// # Confidence
/// high - the vtable value and all four stores/calls are explicit.
pub unsafe fn init_interface_record_80685b50(record: usize) -> usize {
    platform::write_u32(record + 4, 0);
    platform::write_u32(record + 8, 0);
    platform::write_u32(record, crate::platform::rel(0x807E_DF8C));
    abi_call1!(0x800E_8300, record + 0x0C);
    record
}

/// Fully tears down the object owned by [`da_floor_jr_c_mgr_da_floor_jr_c_mgr_c`].
///
/// # Original
/// - Ghidra: `FUN_80685db0` at `0x80685DB0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685db0_FUN_80685db0.c`
///
/// # Arguments
/// * `actor` - object to tear down; may be null.
/// * `free` - when positive, the storage is freed with `0x80162920`.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Releases the two helper blocks at `+0x4E0` (vtable `0x807EE144`, owned word
/// `+0x4E8`) and `+0x4D4` (vtable `0x807EDF70`, owned word `+0x4DC`) through
/// `0x802B9290`, releases the four-entry 0x18-byte table at `+0x474` with
/// `0x802DCA98`, releases `+0x458`/`+0x464` through `0x802BE7C0`, runs
/// `0x80067270`, then frees.
///
/// # Safety
/// `actor` must be an object built by [`da_floor_jr_c_mgr_da_floor_jr_c_mgr_c`] or zero.
///
/// # Confidence
/// medium - every block, vtable and call is explicit; the C drops the argument
/// of the second `0x802B9290` call and prints the `+0x4E0` test as
/// `param_1 != -0x4E0`, which is recorded below as an `// observed:` note.
pub unsafe fn da_floor_jr_c_mgr_destruct(actor: usize, free: i32) -> usize {
    if actor != 0 {
        // observed: `addic. r31,r3,0x4D4` and `addic. r0,r31,0xC` are the
        // compiler's null tests of the embedded blocks' addresses (`+0x4D4`,
        // `+0x4E0`), computed in 32 bits.
        if crate::platform::member_addr_nonzero(actor, 0x4D4) {
            if crate::platform::member_addr_nonzero(actor, 0x4E0) {
                DaFloorJrCMgr::at(actor).set_unk_4e0(crate::platform::rel(0x807E_E144));
                let owned = DaFloorJrCMgr::at(actor).unk_4e8();
                if owned != 0 {
                    abi_call1!(0x802B_9290, owned.wrapping_sub(0x10));
                    DaFloorJrCMgr::at(actor).set_unk_4e8(0);
                }
            }

            DaFloorJrCMgr::at(actor).set_unk_4d4(crate::platform::rel(0x807E_DF70));
            let owned = DaFloorJrCMgr::at(actor).unk_4dc();
            if owned != 0 {
                // observed: the C prints this call without an argument.
                abi_call1!(0x802B_9290, owned);
                DaFloorJrCMgr::at(actor).set_unk_4dc(0);
            }
        }

        abi_call4!(0x802D_CA98, actor + DaFloorJrCMgr::OFFSET_UNK_474, crate::platform::rel(0x8068_5BA0u32), 0x18, 4);
        // observed: `addic. r31,r29,0x458` guards both member destructors.
        if crate::platform::member_addr_nonzero(actor, DaFloorJrCMgr::OFFSET_UNK_458) {
            abi_call2!(0x802B_E7C0, actor + DaFloorJrCMgr::OFFSET_UNK_464, 0xFFFF_FFFF);
            abi_call2!(0x802B_E7C0, actor + DaFloorJrCMgr::OFFSET_UNK_458, 0);
        }
        abi_call2!(0x8006_7270, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Probes every player against the fourteen collision slots and reports the
/// accumulated height.
///
/// # Original
/// - Ghidra: `FUN_80686550` at `0x80686550` (1884 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80686550_FUN_80686550.c`
///
/// # Arguments
/// * `this` - owner object: fourteen player slots at `+0x420`, height state at
///   `+0x458`, and the inline array object at `+0x4D4` (count at `+0x4D8`,
///   resume index at `+0x4DC`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases every live slot through `0x80685140`, then walks the array object's
/// flagged elements, writing `+0x68E`/`+0x38D` on a height-band hit, emitting
/// the `0x5A2` sound context, feeding `0x80684FE0`/`0x80685010` with the
/// quantised height, and finishing with the `0x80685090`/`0x80685150`/
/// `0x80685260` sweeps. The loop never terminates on its own: the final sweep
/// returns once all fourteen slots have been consumed.
///
/// # Safety
/// `this` must be a live owner and every slot pointer must be valid or zero.
///
/// # Confidence
/// medium - the element layout (`+0x00`/`+0x04` floats, `+0x08` table index,
/// `+0x0C` byte) and the array object are only reachable through the five raw
/// offsets the export shows; the reconvergence at `0x80686A84` is written as the
/// equivalent nested loops with the flag-byte `break` preserved.
pub unsafe fn da_floor_jr_c_mgr_execute_state_idle(this: usize) {
    let five = platform::read_f32(crate::platform::rel(0x807C_9894)); // 5.0

    let mut slot = 0usize;
    while slot < 0x0E {
        let object = platform::read_u32(this + DaFloorJrCMgr::OFFSET_UNK_420 + slot * 4) as usize;
        if object != 0 {
            // observed: r3 still holds the object at the `bl`; the export
            // prints no argument because the callee has no prototype.
            abi_call1!(crate::platform::rel(0x8068_5140), object);
        }
        slot += 1;
    }

    let array = this + DaFloorJrCMgr::OFFSET_UNK_4D4;
    let mut current = scan_collision_flags(array, 0);

    loop {
        let found = scan_collision_flags(array, DaFloorJrCMgr::at(this as usize).unk_4d8());
        if current != found {
            // Not the element we were parked on: shift it and re-park.
            if !(-1 < current && current < platform::read_i32(array + 4)) {
                let refresh = ptr_at(platform::read_u32(array) as usize + 0x18);
                abi_call1!(refresh, array);
            }
            let element = platform::read_u32(array + 8) as usize + current as usize * 0x14;
            // observed 0x806866D8 / 0x80686958: `lwz r0,0x8(r22)` then `lbzx` off
            // 0x8042C1A0 - the field is a raw table index word, not a float.
            let weight_index = RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_8() as usize;
            // observed: 0x8042C1A0 is a signed byte table in main.dol.
            let weight = platform::read_u8(0x8042_C1A0 + weight_index) as i8 as f32;
            RecDaFloorJrCMgrExecuteStateIdleElement::at(element).set_unk_0(RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_0() + weight * five);
            current = advance_collision_flags(array, current);
            if RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_0() < DaFloorJrCMgr::at(this as usize).unk_4f4()
                || DaFloorJrCMgr::at(this as usize).unk_4f0() < RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_0()
            {
                let notify = ptr_at(DaFloorJrCMgr::at(this as usize).unk_4d4() as usize + 0x24);
                abi_call2!(notify, this + DaFloorJrCMgr::OFFSET_UNK_4D4, element);
            }
            continue;
        }

        // Same element: run the full fourteen-slot height sweep.
        let close = platform::read_f32(crate::platform::rel(0x807C_989C)); // 48.0
        let band = platform::read_f32(crate::platform::rel(0x807C_98A0)); // 28.0
        let step = platform::read_f32(crate::platform::rel(0x807C_98AC)); // 4.0
        let ceiling = platform::read_f32(crate::platform::rel(0x807C_98E0)); // 255.0
        let mut player = 0usize;
        loop {
            let player_object = platform::read_u32(this + DaFloorJrCMgr::OFFSET_UNK_420 + player * 4) as usize;
            let mut height = platform::read_f32(crate::platform::rel(0x807C_98C0)); // 0.0
            let mut inner = scan_collision_flags(array, 0);
            loop {
                let resume = scan_collision_flags(array, DaFloorJrCMgr::at(this as usize).unk_4d8());
                if inner != resume {
                    let element = platform::read_u32(array + 8) as usize + inner as usize * 0x14;
                    let anchor = RecDaFloorJrCMgrExecuteStateIdlePlayerObject::at(player_object).unk_ac();
                    // observed 0x806866D8 / 0x80686958: `lwz r0,0x8(r22)` then `lbzx` off
            // 0x8042C1A0 - the field is a raw table index word, not a float.
            let weight_index = RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_8() as usize;
                    let weight = platform::read_u8(0x8042_C1A0 + weight_index) as i8 as f32;
                    if 0.0 <= weight * (anchor - RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_4()) {
                        let delta = weight * (RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_0() - anchor);
                        // observed: the callee returns a float in f1
                        // (`fadds f25,f25,f1`), not in r3.
                        let gain = call_f32_ret_u32(
                            0x800E_85A0,
                            delta,
                            (this + DaFloorJrCMgr::OFFSET_UNK_458) as u32,
                        );
                        height += gain;
                        if (close - band) < delta && delta < (close + band) {
                            let hit = RecDaFloorJrCMgrExecuteStateIdleElement::at(element).unk_c();
                            RecDaFloorJrCMgrExecuteStateIdlePlayerObject::at(player_object).set_unk_68e(1);
                            RecDaFloorJrCMgrExecuteStateIdlePlayerObject::at(player_object).set_unk_38d(hit);
                        }
                        if abi_call3!(crate::platform::rel(0x8068_6240), this, player_object, element) != 0 {
                            let id = RecDaFloorJrCMgrExecuteStateIdlePlayerObject::at(player_object).unk_668();
                            let mut context = crate::platform::GuestLocal::new( [0u32; 2]);
                            abi_call2!(
                                0x8006_A4B0,
                                context.as_mut_ptr() as u32,
                                player_object + RecDaFloorJrCMgrExecuteStateIdlePlayerObject::OFFSET_UNK_AC
                            );
                            abi_call5!(
                                0x8019_8FC0,
                                platform::read_u32(0x8042_9D60),
                                0x5A2,
                                context.as_mut_ptr() as u32,
                                id as u16 as i16 as i32,
                                0
                            );
                        }
                    }
                    inner = advance_collision_flags(array, inner);
                    continue;
                }

                // Consume: quantise the accumulated height and feed both
                // helpers.
                // observed: the export prints the height before the player
                // pointer because 0x80684FE0 takes it in f1.
                call_f32_u32(crate::platform::rel(0x8068_4FE0), height, player_object as u32);
                let mut scaled = height * step;
                if ceiling < scaled {
                    scaled = ceiling;
                }
                let quantised = scaled as i32 as u32;
                let low = quantised & 0xFF;
                let byte0 = quantised;
                // observed 0x80686BC0..0x80686BDC: `mulli r3,r5,80` is scaled into
                // byte `+0x09` and `mulli r3,r5,20` into byte `+0x0A`.
                let byte1 = (low * 0x50) as f32 / ceiling;
                let byte2 = (low * 0x14) as f32 / ceiling;
                let byte3 = ((low * 0x100 - low) as f32) / ceiling;
                let packed = (byte0 & 0xFF)
                    | ((byte1 as i32 as u32 & 0xFF) << 8)
                    | ((byte2 as i32 as u32 & 0xFF) << 16)
                    | ((byte3 as i32 as u32 & 0xFF) << 24);
                let mut record = crate::platform::GuestLocal::new( [packed, packed]);
                abi_call2!(
                    crate::platform::rel(0x8068_5010),
                    player_object,
                    record.as_mut_ptr() as u32
                );
                break;
            }

            player += 1;
            if 0xD < player {
                // observed: the tail sweeps the same fourteen slots twice.
                let mut first = 0usize;
                while first < 0x0E {
                    let object = platform::read_u32(this + DaFloorJrCMgr::OFFSET_UNK_420 + first * 4) as usize;
                    if object != 0 {
                        abi_call1!(crate::platform::rel(0x8068_5090), object);
                        abi_call1!(crate::platform::rel(0x8068_5150), object);
                    }
                    first += 1;
                }
                let mut second = 0usize;
                while second < 0x0E {
                    let object = platform::read_u32(this + DaFloorJrCMgr::OFFSET_UNK_420 + second * 4) as usize;
                    if object != 0 {
                        abi_call1!(crate::platform::rel(0x8068_5260), object);
                    }
                    second += 1;
                }
                return;
            }
        }
    }
}

/// Deleting destructor for one array element built by the `0x802BE7C0`
/// sub-object family.
///
/// Runs the element teardown `0x802BE7C0(element, 0)` and, when the caller's
/// free flag is positive, releases the storage with `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80685ba0` at `0x8068_5BA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80685ba0_FUN_80685ba0.c`
///
/// # Arguments
/// * `element` - array element, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802BE7C0(element, 0)` and optionally `0x802B9280(element)`.
///
/// # Safety
/// `element` must be null or a live element; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - byte-identical in shape to [`destroy_lemmy_element_80672be0`]; both guards and both call
/// targets are explicit in the raw words.
pub unsafe fn release_element_80685ba0(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x802B_E7C0, element, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Returns the `+0x348` variant's table offset relative to `*out`.
///
/// The byte at `this + 0x348` indexes the signed-byte table at `0x8042_C1A0`
/// in `main.dol`. The loaded char is widened to a float through the compiler's
/// `2^52 + 2^31` double-magic sequence (`0x807C_98D0`), multiplied by the
/// single constant `48.0` at `0x807C_989C`, and subtracted from the float
/// pointed to by the second argument.
///
/// # Original
/// - Ghidra: `FUN_806861e0` at `0x8068_61E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806861e0_FUN_806861e0.c`
///
/// # Arguments
/// * `this` - object carrying the variant byte at `+0x348`.
/// * `out` - readable `f32` used as the base value.
///
/// # Returns
/// `*out - (table[variant] as i8 as f32) * 48.0`, rounded to single precision
/// (`fsubs`/`fmuls`).
///
/// # Side effects
/// None; both inputs are only read.
///
/// # Safety
/// `this` must be live far enough to cover `+0x348`, `out` must be a readable
/// `f32`, and the `main.dol` table must be mapped.
///
/// # Confidence
/// high - the table base/index, the signed extension, the `0x43300000` magic
/// pair and the `48.0` multiplier are all explicit in the raw words. Ghidra
/// labels the return `double` only because of the `lfd` pair; the value is
/// produced by `fsubs f1,f0,f1`, so it is returned as `f32`.
pub unsafe fn offset_x_by_facing_sign_806861e0(this: usize, out: usize) -> f32 {
    let index = DActor::at(this as usize).facing() as usize;
    let offset = platform::read_u8(0x8042_C1A0 + index) as i8 as f32;
    platform::read_f32(out) - offset * 48.0
}

/// Resets the eight shape floats and re-registers four `0x18`-byte records.
///
/// # Original
/// - Ghidra: `FUN_806860e0` at `0x806860E0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806860e0_FUN_806860e0.c`
///
/// # Arguments
/// * `this` - owner of the `+0x464` list and the `+0x474` record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x480/+0x488/+0x498/+0x4C8` (`0.0`), `+0x4A0` (`1.0`), `+0x4B0`
/// (`32.0`), `+0x4B8` (`48.0`), `+0x4D0` (`144.0`); calls `0x802BE800` four
/// times with `+0x464` and `+0x474 + i*0x18`, incrementing `+0x470` each time.
///
/// # Safety
/// `this` must be live and the `+0x464` container must be initialised.
///
/// # Confidence
/// high - every constant (`0x807C989C`/`0x807C98C0`/`0x807C98C4`/
/// `0x807C98D8`/`0x807C98DC`), store and loop bound is explicit.
pub unsafe fn set_floats_and_append_records_806860e0(this: usize) {
    // observed: one shared `0.0` value is reused for four of the stores.
    let zero = platform::read_f32(crate::platform::rel(0x807C_98C0));
    DaFloorJrCMgr::at(this as usize).set_unk_488(zero);
    DaFloorJrCMgr::at(this as usize).set_unk_480(zero);
    DaFloorJrCMgr::at(this as usize).set_unk_4a0(platform::read_f32(crate::platform::rel(0x807C_98D8)));
    DaFloorJrCMgr::at(this as usize).set_unk_498(zero);
    DaFloorJrCMgr::at(this as usize).set_unk_4b8(platform::read_f32(crate::platform::rel(0x807C_989C)));
    DaFloorJrCMgr::at(this as usize).set_unk_4b0(platform::read_f32(crate::platform::rel(0x807C_98C4)));
    DaFloorJrCMgr::at(this as usize).set_unk_4d0(platform::read_f32(crate::platform::rel(0x807C_98DC)));
    DaFloorJrCMgr::at(this as usize).set_unk_4c8(zero);

    for index in 0..4u32 {
        abi_call2!(
            0x802B_E800,
            this + DaFloorJrCMgr::OFFSET_UNK_464,
            this + DaFloorJrCMgr::OFFSET_UNK_474 + index as usize * 0x18
        );
        let count = DaFloorJrCMgr::at(this as usize).unk_470();
        DaFloorJrCMgr::at(this as usize).set_unk_470(count + 1);
    }
}

/// Fills a virtual-provided record with two floats, two words and a byte.
///
/// # Original
/// - Ghidra: `FUN_80686350` at `0x80686350` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80686350_FUN_80686350.c`
///
/// # Arguments
/// * `this` - object with its interface pointer at `+0x4D4`.
/// * `value` - speed written to both leading floats (single precision; the
///   only caller loads it with `lfs`).
/// * `owner` - word stored at `+0x10`.
/// * `index` - word stored at `+0x8`.
/// * `flag` - byte stored at `+0xC`.
///
/// # Returns
/// `true` when the virtual returned a record, `false` when it returned null.
///
/// # Side effects
/// Calls virtual `+0x1C` of the `+0x4D4` interface and writes the 0x14-byte
/// record it returns.
///
/// # Safety
/// `this` must be live and the `+0x4D4` interface must be initialised.
///
/// # Confidence
/// high - the `lwzu` receiver, the five stores and the null test are
/// raw-word verified; the caller `80685090` fixes the register roles
/// (`r3` handle, `f1` speed, `r4` owner, `r5` index, `r6` flag).
pub unsafe fn fill_provided_record_80686350(this: usize, value: f32, owner: u32, index: u32, flag: u8) -> bool {
    // observed: `lwzu r12,0x4d4(r3)` makes the receiver `this+0x4D4` itself.
    let record = vmethod0(this + DaFloorJrCMgr::OFFSET_UNK_4D4, 0x1C) as usize;
    if record == 0 {
        return false;
    }
    Rec80686350Record::at(record).set_unk_0(value);
    Rec80686350Record::at(record).set_unk_4(value);
    Rec80686350Record::at(record).set_unk_8(index);
    Rec80686350Record::at(record).set_unk_c(flag);
    Rec80686350Record::at(record).set_unk_10(owner);
    true
}

/// Tests whether `other`'s horizontal offsets move toward `state`.
///
/// `state` is a four-word record: two floats at `+0`/`+4`, a signed-byte-table
/// index at `+8`, and a previously accepted actor at `+0x10`. The variant byte
/// comes from the `0x8042C1A0` table and scales both the entry test and the
/// exit test; the final gate compares the `+0x668` slot word.
///
/// # Original
/// - Ghidra: `FUN_80686240` at `0x80686240` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80686240_FUN_80686240.c`
///
/// # Arguments
/// * `this` - actor passed to [`offset_x_by_facing_sign_806861e0`] (variant byte at `+0x348`).
/// * `other` - candidate actor; position x `+0xAC`, slot `+0x668`.
/// * `state` - record above; its `+0x10` word must already be non-null.
///
/// # Returns
/// `1` when `state + 0x10` is rewritten to `other`, else `0`.
///
/// # Side effects
/// Calls [`offset_x_by_facing_sign_806861e0`]; may write `state + 0x10`.
///
/// # Safety
/// `state` must be readable through `+0x10`, its index must address the signed
/// byte table at `0x8042C1A0`, and the old `state + 0x10` actor must be live.
///
/// # Confidence
/// high - the raw words show three argument registers (`r3`, `r4`, `r5`), the
/// `xoris`/`0x43300000` signed-byte widenings, the two `fcmpo` + `cror 2,1,2`
/// folds to `>= 0.0`, and the `subf`/`mullw`/`cmpwi 1` gate. The Ghidra export
/// aliases the saved `r3` and the `r4` actor; the raw `lfs f31,0xac(r4)` and
/// `lwz r0,0x668(r30)` force `other = r4`, and `stw r30,0x10(r31)` stores
/// `other`, not `this`.
pub unsafe fn replace_record_actor_if_adjacent_80686240(this: usize, other: usize, state: usize) -> u32 {
    if Rec80686240State::at(state).unk_10() == 0 {
        return 0;
    }

    let index = Rec80686240State::at(state).unk_8() as usize;
    let variant = platform::read_u8(0x8042_C1A0 + index) as i8;

    let dx = DBaseActor::at(other).pos().x() - Rec80686240State::at(state).unk_4();
    if 0.0 <= variant as f32 * dx {
        let previous = offset_x_by_facing_sign_806861e0(this, state);
        if 0.0 <= variant as f32 * (previous - DBaseActor::at(other).pos().x()) {
            let accepted = Rec80686240State::at(state).unk_10() as usize;
            let delta = DBaseActor::at(other).unk_668()
                .wrapping_sub(Rec80686240Accepted::at(accepted).unk_668());
            if (variant as i32).wrapping_mul(delta as i32) == 1 {
                Rec80686240State::at(state).set_unk_10(other as u32);
                return 1;
            }
        }
    }
    0
}


/// Allocates `0x500` bytes and runs the constructor at `0x806856E0`.
///
/// # Original
/// - Ghidra: `FUN_806856b0` at `0x806856B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806856b0_FUN_806856b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x500)` and, when the result is non-null, calls
/// `0x806856E0` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x806856E0` must accept the
/// `0x500`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da_floor_jr_c_mgr_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x500) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8068_56E0), object) as usize
}

/// Constructs the `0x14`-stride array manager described by the two arguments.
///
/// Stores the element count at `+4`, resolves the heap (the caller's handle, or
/// the default global at `0x8042_AE10` when it is `0`), allocates
/// `count * 0x14` bytes through `0x802B9270(size, heap, 4)`, stores the base at
/// `+8`, then dispatches vtable slot `+0x14` with `(this, heap)`.
///
/// # Original
/// - Ghidra: `FUN_80687380` at `0x8068_7380` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80687380_FUN_80687380.c`
///
/// # Arguments
/// * `this` - manager; `+0x04` count, `+0x08` array, vtable at `+0x00`.
/// * `count` - element count; the array is `count * 0x14` bytes.
/// * `heap` - heap handle, or `0` to use the default `0x8042_AE10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One heap allocation and one virtual call.
///
/// # Safety
/// `count` must be positive and `this` must own a valid vtable.
///
/// # Confidence
/// high - the `mulli r3,r0,20` size, the `li r5,4` alignment, the default-heap
/// load and the `+0x14` slot are literal. Same template as [`allocate_element_array_806a7f30`],
/// which differs only in its `4`-byte stride.
pub unsafe fn construct_array_manager_80687380(this: usize, count: i32, heap: usize) {
    platform::write_i32(this + 4, count);
    let heap = if heap == 0 {
        platform::read_u32(0x8042_AE10) as usize
    } else {
        heap
    };
    let array = abi_call3!(0x802B_9270, (count as u32) * 0x14, heap, 4) as usize;
    platform::write_u32(this + 8, array as u32);

    abi_call2!(object_method(this, 0x14), this, heap);
}

/// Deleting destructor for a `0x8015F800`-based state object.
///
/// Runs the shared state/name destructor `0x8015F800(state, 0)` and, when the
/// caller's free flag is positive, releases the object with `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_806876d0` at `0x8068_76D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806876d0_FUN_806876d0.c`
///
/// # Arguments
/// * `state` - state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - the null test, the `free > 0` test and both call targets are
/// explicit; byte-identical in shape to [`destruct_and_free_when_flagged_806511d0`].
pub unsafe fn release_state_object_806876d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806877f0` at `0x806877F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806877f0_FUN_806877f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806877f0` at `0x806877F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806877f0_FUN_806877f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806877f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80687820` at `0x80687820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80687820_FUN_80687820.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80687820` at `0x80687820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80687820_FUN_80687820.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_80687820(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
