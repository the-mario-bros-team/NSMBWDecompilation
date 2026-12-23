//! `dScMulti_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ScMultiReadU32Array};
use crate::game::bases::*;
use crate::game::layouts::{DScMulti, DScene};
use crate::game::layouts::{GXRenderModeObj};
use crate::game::layouts::{DYesNoWindow};
use crate::game::layouts::{ScMultiHolder};
use crate::game::layouts::{UirScMultiScene};
use crate::game::layouts::{UirScMultiPad};
use crate::game::layouts::{UirScMultiWorld};
use crate::game::layouts::{ScMultiRow8};


/// Constructs a `dScMulti_c` screen in place.
///
/// Runs base constructor `0x800E19B0`, installs class vtable `0x8081E0D0` at
/// `+0x60`, builds the NW4R interface group, creates the ten-entry callback
/// table at `+0xB0`, and copies the two configuration vectors into `+0x120`
/// and `+0x19C..+0x1BC`.
///
/// # Original
/// `FUN_807ad000`, `0x807AD000`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ad000_FUN_807ad000.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015FC90`, `0x8015F600` (callback table) and `0x802BF3D0` /
/// `0x802BFF30` (two sub-object constructors); writes `+0x70`, `+0x74`,
/// `+0x78..+0x88`, `+0x120..+0x124`, `+0x138`, `+0x19C..+0x1BC`, and the
/// global `0x80833890`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dScMulti_c` table and vtable family.
pub unsafe fn sc_multi_construct(actor: usize) -> usize {
    let multi = DScMulti::at(actor);
    let scene_base = DScene::at(actor);
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here, as with 0x8006C420 above.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_E0D0));
    multi.set_unk_74(crate::platform::rel(0x8081_E150));
    multi.set_unk_78(crate::platform::rel(0x807D_1018));
    multi.set_unk_7c(crate::platform::rel(0x8081_E180));
    multi.set_unk_80(crate::platform::rel(0x8081_E198));
    multi.set_unk_84(actor as u32);
    multi.set_unk_88(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_38A0u32)
    );
    multi.set_unk_74(crate::platform::rel(0x8081_E120));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_E038u32), 10);
    // unknown: 0x802BF3D0 constructs the sub-object at +0xD8.
    abi_call1!(0x802B_F3D0, actor + 0xD8);
    let v0 = platform::read_u32(crate::platform::rel(0x807D_0768));
    let v1 = platform::read_u32(crate::platform::rel(0x807D_076C));
    let v2 = platform::read_u32(crate::platform::rel(0x807D_0770));
    multi.set_unk_138(0x8035_0078);
    multi.set_unk_19c(f32::from_bits(v0));
    multi.set_unk_1a0(f32::from_bits(v1));
    multi.set_unk_1a4(f32::from_bits(v0));
    multi.set_unk_1a8(f32::from_bits(v0));
    multi.set_unk_1ac(f32::from_bits(v0));
    multi.set_unk_1b0(f32::from_bits(v0));
    multi.set_unk_1b4(f32::from_bits(v0));
    multi.set_unk_1b8(f32::from_bits(v2));
    multi.set_unk_1bc(f32::from_bits(v0));
    // unknown: 0x802BFF30 constructs the sub-object at +0x1C0.
    abi_call1!(0x802B_FF30, actor + 0x1C0);
    let v3 = platform::read_u32(crate::platform::rel(0x807D_0778));
    multi.set_unk_120(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0774))));
    multi.set_unk_124(f32::from_bits(v3));
    scene_base.set_unk_70((actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_3890), actor as u32);
    actor
}

/// Plain release template for the course-setup scene stack.
///
/// # Original
/// - Ghidra: `FUN_807AD170` at `0x807AD170` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad170_FUN_807ad170.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and the release are literal.
pub unsafe fn free_object_when_flagged_807ad170(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Release template that also tears down the `+0x18` link object.
///
/// # Original
/// - Ghidra: `FUN_807AD1B0` at `0x807AD1B0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad1b0_FUN_807ad1b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the link at `+0x18` through `0x8015F9F0`, then optionally frees the
/// block through `0x802B9280`.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn destroy_member_then_free_when_flagged_807ad1b0(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Captures the 10x10 course grid into the two byte planes.
///
/// # Original
/// - Ghidra: `FUN_807AD420` at `0x807AD420` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad420_FUN_807ad420.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `lwz r4,188(r3)` and `mr r24,r3` use the incoming scene.
///
/// # Arguments
/// * `scene` - the course scene object, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of ten rows and ten columns calls `0x8062ED90` and writes the two
/// returned bytes into `screen + row*0x50 + col*8 + 0x770` (or `+0x400` when
/// bit `0x40` of `0x80429F80` is set), temporarily publishing the row index at
/// `holder + 0x500` and restoring it afterwards.
///
/// # Safety
/// The scene table, the holder and the 10x10 grid must be live.
///
/// # Confidence
/// medium - the strides, mask and index swap are literal; the two-byte output
/// layout of `0x8062ED90` is inferred from the stack order in the export.
pub unsafe fn sc_multi_initialize_state_fade_in_end_wait(scene: usize) {
    let scene_fields = UirScMultiScene::at(scene);
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    let holder = scene_fields.unk_bc() as usize;
    let holder_view = ScMultiHolder::at(holder);
    let saved = holder_view.unk_500();

    for row in 0..10usize {
        let base = screen + row * 0x50;
        for col in 0..10usize {
            holder_view.set_unk_500(row as u32);
            // inferred: the export declares `local_28` before `local_27[39]`,
            // so byte 0 is local_28 and byte 1 is local_27[0].
            let mut out = crate::platform::GuestLocal::new( [0u8; 40]);
            let ptr = out.as_mut_ptr();
            abi_call4!(
                crate::platform::rel(0x8062_ED90),
                holder,
                (ptr as usize + 1) as u32,
                ptr as u32,
                col as u32
            );
            if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
                ScMultiRow8::at(base + col * 8).set_unk_770(out[1]);
                ScMultiRow8::at(base + col * 8).set_unk_771(out[0]);
            } else {
                ScMultiRow8::at(base + col * 8).set_unk_400(out[1]);
                ScMultiRow8::at(base + col * 8).set_unk_401(out[0]);
            }
        }
    }

    holder_view.set_unk_500(saved);
}

/// Queues the exit page when the course-setup confirm is pressed.
///
/// # Original
/// - Ghidra: `FUN_807AD4F0` at `0x807AD4F0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad4f0_FUN_807ad4f0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// it pushes descriptor `0x808338E0` through the `+0x74` vtable.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the slot and descriptor are literal; their roles are inferred.
pub unsafe fn sc_multi_execute_state_fade_in_end_wait(screen: usize) {
    let manager = platform::read_u32(0x8042_A440) as usize;
    let result = vmethod0(manager, 0x10);
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_38E0));
    }
}

/// Drives the course-setup menu: row switch, confirm and cancel.
///
/// # Original
/// - Ghidra: `FUN_807AD720` at `0x807AD720` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad720_FUN_807ad720.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xC0` owner, `+0xBC` course table,
///   `+0xD0` selected row.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the owner byte `+0x295` is clear it leaves the screen and releases the
/// `0x8042A4A8` scene handle; otherwise it switches `+0xD0` on input bits `4`
/// and `8`, or on confirm (`0x900`) sets the owner's `+0x296`/`+0x298` flags
/// and pushes a descriptor. A `0x800B53A0` fallback sets `+0x299`.
///
/// # Safety
/// The screen, its owner and the input pad table must be live.
///
/// # Confidence
/// medium - every branch, mask and descriptor is literal; the `+0x295`/`+0x296`
/// flag roles are inferred from the branch order.
pub unsafe fn sc_multi_execute_state_return_title_final_confirm(screen: usize) {
    let multi = DScMulti::at(screen);
    let owner = multi.yes_no_window() as usize;

    if DYesNoWindow::at(owner).unk_295() == 0 {
        platform::write_u8(multi.holder() as usize + 0x510, 0);
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_38E0));
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
        return;
    }

    if DYesNoWindow::at(owner).unk_297() != 0 {
        return;
    }

    let pad = ScMultiReadU32Array::at(platform::read_u32(0x8042_9F50) as usize).unk_4(platform::read_u32(0x8042_A464) as usize) as usize;
    let pad_fields = UirScMultiPad::at(pad);
    let input = pad_fields.unk_1c();

    if (multi.selected_row() as i32) == 1 && (input & 4) != 0 {
        multi.set_selected_row(0);
        DYesNoWindow::at(owner).set_unk_284(0);
    } else if (multi.selected_row() as i32) == 0 && (input & 8) != 0 {
        multi.set_selected_row(1);
        DYesNoWindow::at(multi.yes_no_window() as usize).set_unk_284(1);
    } else {
        let confirm = vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900);
        if confirm == 0 {
            if abi_call1!(0x800B_53A0, 0) != 0 {
                DYesNoWindow::at(owner).set_unk_299(1);
                DYesNoWindow::at(owner).set_unk_284(1);
            }
        } else {
            DYesNoWindow::at(owner).set_unk_296(1);
            if (multi.selected_row() as i32) == 0 {
                DYesNoWindow::at(owner).set_unk_298(1);
                vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3960));
            }
        }
    }
}

/// Leaves the course-setup scene and restores the game tempo.
///
/// # Original
/// - Ghidra: `FUN_807AD8C0` at `0x807AD8C0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad8c0_FUN_807ad8c0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xC0` owner byte `+0x297` gates the handler.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80614D40(0x10)`, releases the global screen through `0x800BB560`,
/// stops the scene through `0x800B0DB0(0)` and sets the exit mode `10` with
/// argument `2` or `1` depending on bit `0x20` of `0x80429F80`.
///
/// # Safety
/// The screen and both managers must be initialised.
///
/// # Confidence
/// high - the gate, the call order and the two mode words are literal.
pub unsafe fn sc_multi_execute_state_return_title_hit_animr_end_wait(screen: usize) {
    let multi = DScMulti::at(screen);
    if DYesNoWindow::at(multi.yes_no_window() as usize).unk_297() == 0 {
        abi_call1!(crate::platform::rel(0x8061_4D40), 0x10);
        abi_call1!(0x800B_B560, platform::read_u32(0x8042_9F7C));
        abi_call1!(0x800B_0DB0, 0);
        if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
            abi_call3!(0x800E_1E60, 10, 2, 0);
        } else {
            abi_call3!(0x800E_1E60, 10, 1, 0);
        }
    }
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_807ad210` at `0x807AD210` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ad210_FUN_807ad210.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015_F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B_9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - instruction-for-instruction the [`destroy_member_then_free_when_flagged_806357e0`] template; the extra
/// `beq` after the null test is the compiler's repeated `cmpi` guard, and
/// `addic. r3,r3,24` is the `+0x18 != 0` check.
pub unsafe fn destroy_member_then_free_when_flagged_807ad210(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Re-publishes the four player slots' save records after a course change.
///
/// When `[holder+0x510]` is set (holder = `[this+0xBC]`) it clears `+0xD4` and
/// dispatches descriptor `0x80833920` through the interface at `+0x74`.
/// Otherwise, when `+0x50F` is set, it reads the two bytes of the current save
/// (`0x8062ED90`), builds the same 16-byte record `0x8079F790` uses
/// (`record[5] = 0xFF`, `record[0xC..0x10]` = both bytes twice), refreshes the
/// four `0x80354E50`/`0x80354E70`/`0x80354E80` slot tables through
/// `0x800B4710` and submits the record with `0x800BB780`.
///
/// # Original
/// - Ghidra: `FUN_807ad590` at `0x807AD590` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad590_FUN_807ad590.c`
/// - Raw words: `bl 0x802DCD68` (save helper, dropped); `lwz r4,0xBC(r3)`;
///   `lbz r0,0x510(r4)`; `lwzu r12,0x74(r3)` + `lwz r12,0x18(r12)` + `bctr`;
///   `lbz r0,0x50F(r4)`; `bl 0x8062ED90(r4,r1+9,r1+8,[r4+0x4F4])`;
///   the `stb` ladder into `r1+0x15..0x1F`; `bl 0x800B4710` with
///   `0x80354E50/0x80354E60/0x80354E70/0x80354E80`; `bl 0x800BB780`.
///
/// # Arguments
/// * `this` - session object; holder at `+0xBC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0xD4` and dispatch, or rewrite the four slot tables and submit a
/// save record.
///
/// # Safety
/// `this`, the holder and its interface at `+0x74` must be live; the four slot
/// tables must be writable.
///
/// # Confidence
/// high - the two gate bytes, the `0x18` slot, the descriptor, the record byte
/// map and the `0x4F4` argument are literal. There is **no** `psq_*`
/// instruction anywhere in the shipped 300 bytes (the earlier deferral was
/// mistaken); the only save/restore helpers are `0x802DCD68`/`0x802DCDB4`,
/// which are dropped per the brief.
pub unsafe fn sc_multi_execute_state_select_course(this: usize) {
    let multi = DScMulti::at(this);
    let holder = multi.holder() as usize;
    let holder_view = ScMultiHolder::at(holder);

    if holder_view.unk_510() != 0 {
        multi.set_unk_d4(0);
        vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3920));
    } else if holder_view.unk_50f() != 0 {
        let mut bytes = crate::platform::GuestLocal::new( [0u8; 2]);
        abi_call4!(
            crate::platform::rel(0x8062_ED90),
            holder,
            (bytes.as_mut_ptr() as usize + 1) as u32,
            bytes.as_ptr() as u32,
            holder_view.unk_4f4()
        );
        let first = bytes[1];
        let second = bytes[0];

        let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
        record[5] = 0xFF;
        record[0xC] = first;
        record[0xD] = second;
        record[0xE] = first;
        record[0xF] = second;

        for slot in 0..4usize {
            if abi_call1!(0x800B_4710, slot as u32) != 0 {
                let index = platform::read_u32(0x8035_4E60 + slot * 4) as usize;
                platform::write_u32(0x8035_4E50 + slot * 4, 1);
                platform::write_u32(0x8035_4E70 + index * 4, 0);
                platform::write_u32(0x8035_4E80 + index * 4, 0);
            } else {
                platform::write_u32(0x8035_4E50 + slot * 4, 0);
            }
        }

        abi_call2!(
            0x800B_B780,
            platform::read_u32(0x8042_9F7C),
            record.as_ptr() as u32
        );
    }
}


/// Registers the four `dScMulti_c` state descriptors.
///
/// The states are `FadeInEndWait`, `SelectCourse`, `ReturnTitleFinalConfirm`
/// and `ReturnTitleHitAnimrEndWait` (the `Animr` spelling is in the original
/// string). All use state vtable `0x8081E364` and destructor [`destroy_sc_multi_state_807ae2e0`].
///
/// # Original
/// `FUN_807adfa0`, `0x807ADFA0`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/807adfa0_FUN_807adfa0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four descriptors at `0x808338A0..0x8083398C` and pushes four
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_sc_multi_states_807adfa0() {
    register_state_desc(
        crate::platform::rel(0x8083_38A0),
        crate::platform::rel(0x8081_E2C0), // dScMulti_c::StateID_FadeInEndWait
        crate::platform::rel(0x8081_E364),
        crate::platform::rel(0x8081_E230),
        crate::platform::rel(0x807A_E2E0),
        crate::platform::rel(0x8083_3894),
    );
    register_state_desc(
        crate::platform::rel(0x8083_38E0),
        crate::platform::rel(0x8081_E2E4), // dScMulti_c::StateID_SelectCourse
        crate::platform::rel(0x8081_E364),
        crate::platform::rel(0x8081_E254),
        crate::platform::rel(0x807A_E2E0),
        crate::platform::rel(0x8083_38D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3920),
        crate::platform::rel(0x8081_E308), // dScMulti_c::StateID_ReturnTitleFinalConfirm
        crate::platform::rel(0x8081_E364),
        crate::platform::rel(0x8081_E278),
        crate::platform::rel(0x807A_E2E0),
        crate::platform::rel(0x8083_3910),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3960),
        crate::platform::rel(0x8081_E334), // dScMulti_c::StateID_ReturnTitleHitAnimrEndWait
        crate::platform::rel(0x8081_E364),
        crate::platform::rel(0x8081_E29C),
        crate::platform::rel(0x807A_E2E0),
        crate::platform::rel(0x8083_3950),
    );
}

/// Destroys one registered `dScMulti_c` state object.
///
/// # Original
/// `FUN_807ae2e0`, `0x807AE2E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ae2e0_FUN_807ae2e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_sc_multi_state_807ae2e0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807adbf0` at `0x807ADBF0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adbf0_FUN_807adbf0.c`
///
/// # Arguments
/// * `_this` - ignored first argument.
/// * `value` - copied into `r3` by `mr r3,r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `value` must be valid for `0x801648B0`.
///
/// # Confidence
/// high - `mr r3,r4` and the tail `b` are literal; this is one of seven
/// identical forwarders.
pub unsafe fn forward_to_release_table_entry_807adbf0(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Initialises one pane's two rectangles and the `+0x19C` scale block.
///
/// Reads the screen width/height from `[0x8042A480]` (`+6`/`+4`), builds the
/// rect at `+0xD8` and the second rect at `+0x1C0` through `0x802BF420` /
/// `0x802BFFF0`, publishes the `6000.0`/`1.0` block at `+0x19C..+0x1BC` and
/// binds the record returned by `0x80164B20(1)`.
///
/// # Original
/// - Ghidra: `FUN_807adc00` at `0x807ADC00` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adc00_FUN_807adc00.c`
///
/// # Arguments
/// * `this` - pane object; rect A `+0xD8`, record block `+0x138`, scale block
///   `+0x19C`, rect B `+0x1C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rectangles and the nine-word block, and calls the two virtual
/// slots `+0xD8[0x28]` and `+0x138[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; `0x802DCC4C` is the compiler's
/// float-to-int helper used by the height branch.
///
/// # Confidence
/// high - instruction-for-instruction the same body as [`init_world9_screen_view_807b08b0`] with the
/// object shifted down by one word (`+0xD4`/`+0x134`/`+0x198`/`+0x1BC` ->
/// `+0xD8`/`+0x138`/`+0x19C`/`+0x1C0`) and `+0x1A4 = 6000.0`, `+0x1B8 = 1.0`
/// from `0x807D077C`/`0x807D0770`. The dimensions, both rect calls, the nine
/// stores and both virtual slots are literal; `0x800B54B0`'s result is only
/// tested for non-zero.
pub unsafe fn init_multi_screen_view_807adc00(this: usize) {
    let multi = DScMulti::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]); // observed: `undefined4 local_48[2]` at `r1+8`
    record[0] = abi_call1!(0x8016_4B20, 1);

    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let efb_height = GXRenderModeObj::at(screen).efb_height() as f32;
    let fb_width = GXRenderModeObj::at(screen).fb_width() as f32;
    let mut view_width = fb_width;
    if call0_ret(0x800B_54B0) as u8 != 0 {
        // observed: `0x802DCC4C` is the compiler's float-to-int helper and the
        // result is converted back through the `0x43300000` pair.
        view_width = call_f32_i32(
            0x802D_CC4C,
            view_width * platform::read_f32(0x8042_8750),
        ) as u32 as f32;
    }

    call_f32x4_u32(0x802B_F420, efb_height, 0.0, 0.0, view_width, (this + 0xD8) as u32);
    call_f32x4_u32(
        0x802B_FFF0,
        0.0,
        0.0,
        fb_width,
        efb_height,
        (this + 0x1C0) as u32,
    );

    // observed: `lfs` of the `0.0` / `6000.0` / `1.0` pool words at
    // `0x807D0768`, `0x807D077C` and `0x807D0770`.
    let zero = platform::read_f32(crate::platform::rel(0x807D_0768));
    multi.set_unk_19c(zero);
    multi.set_unk_1a0(zero);
    multi.set_unk_1a4(platform::read_f32(crate::platform::rel(0x807D_077C)));
    multi.set_unk_1a8(zero);
    multi.set_unk_1ac(zero);
    multi.set_unk_1b0(zero);
    multi.set_unk_1b4(zero);
    multi.set_unk_1b8(platform::read_f32(crate::platform::rel(0x807D_0770)));
    multi.set_unk_1bc(zero);

    abi_call2!(0x802C_0150, this + 0x1C0, record.as_mut_ptr());
    let vtable = multi.unk_d8() as usize;
    abi_call2!(ptr_at(vtable + 0x28), this + 0xD8, record.as_mut_ptr());
    let vtable = multi.unk_138() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x138);
    abi_call2!(0x802B_E880, this + 0x138, record.as_mut_ptr());
}

/// Binds the `Wm_mr_`-family material and runs its 188-byte continuation.
///
/// The twin of [`game_setup_load_scene`] for the pane object prepared by
/// [`init_multi_screen_view_807adc00`]: same six-word material key, different continuation.
///
/// # Original
/// - Ghidra: `FUN_807adb90` at `0x807ADB90` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807adb90_FUN_807adb90.c`
///
/// # Arguments
/// * `this` - pane object, forwarded as `r3` to `0x807A_DAD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the material key `(0x24, 8, 2, 1, 1)` through `0x8000_7610` on the
/// render resource at `0x8042_AE10`, then tail-calls `0x807A_DAD0(this, 1)`.
///
/// # Safety
/// The render resource and `this` must be live.
///
/// # Confidence
/// high - the word stream is identical to `0x807ABEE0` except for the
/// continuation target, and both keys are literal.
pub unsafe fn call_80007610_then_807adad0_807adb90(this: usize) {
    abi_call6!(0x8000_7610, platform::read_u32(0x8042_AE10), 0x24, 8, 2, 1, 1);
    abi_call2!(crate::platform::rel(0x807A_DAD0), this, 1);
}

/// Binds the `Env_world` resources of the second (alternate) layout.
///
/// # Original
/// - Ghidra: `FUN_807ada10` at `0x807ADA10` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ada10_FUN_807ada10.c`
/// - Raw words: identical to [`bind_setup_env_world_resources_807abd60`] except the string base
///   `lis/addi 0x8081E000`: `+0xA4` = `Env_world` (`0x8081E0A4`), `+0x60`
///   (`0x8081E060`), `+0x78` (`0x8081E078`), `+0x90` (`0x8081E090`).
///
/// # Arguments
/// * `_unused` - incoming `r3`, never read.
/// * `course` - handed to `0x80164B70` / `0x80164B80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads three BRRES sub-resources and passes each to slot `+0x08` of the
/// world, its `+0x14` lightmap child and the fog manager.
///
/// # Safety
/// The archive group and the three virtual objects must be live.
///
/// # Confidence
/// high - instruction-for-instruction the [`bind_setup_env_world_resources_807abd60`] twin with a `+0x34`
/// shifted string block at `0x8081E000`, all four names verified in the REL.
pub unsafe fn bind_multi_env_world_resources_807ada10(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let world_fields = UirScMultiWorld::at(world);
    let light = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E0A4u32), crate::platform::rel(0x8081_E060u32));
    vmethod1(world, 0x08, light);
    let map = world_fields.unk_14() as usize;
    let lightmap = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E0A4u32), crate::platform::rel(0x8081_E078u32));
    vmethod1(map, 0x08, lightmap);
    let fog = abi_call1!(0x8016_4B80, course) as usize;
    let fog_res = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E0A4u32), crate::platform::rel(0x8081_E090u32));
    vmethod1(fog, 0x08, fog_res);
}

/// Loads `MainSelect` from the alternate `scene/scene.brres` layout and starts
/// the world.
///
/// # Original
/// - Ghidra: `FUN_807adad0` at `0x807ADAD0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adad0_FUN_807adad0.c`
/// - Raw words: `bl 0x802DCD74`/`bl 0x802DCDC0` are the `_savegpr`/`_restgpr`
///   helpers and are dropped; `mr r27,r3` (dead), `mr r28,r4`.
///   The string block is `lis r31,0x8082` + `addi r31,r31,-8192` = `0x8081E000`
///   with `+0xA4` = `Env_world`, `+0xB0` = `scene/scene.brres`,
///   `+0xC4` = `MainSelect`. Flow:
///   `bl 0x800DF180(r30+4,"Env_world","scene/scene.brres")`;
///   `bl 0x8023A2E0(&file,"MainSelect")`; `bl 0x802426D0(&a,&b)`;
///   `lfs f1,0x768(0x807D)` + `addi r4,r1,8` + `li r5,-1` + `li r6,3` +
///   `bl 0x802C8840`; then `cmpi r28,1` + `bl 0x807ADA10`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, dead in this body (only `mr r27,r3`).
/// * `course` - handed to `0x80164B70` and tested against `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `MainSelect` resource into a local pair, starts the world
/// animation through `0x802C8840(0.0, world, &entry, -1, 3)`, and when
/// `course == 1` also runs [`bind_multi_env_world_resources_807ada10`].
///
/// # Safety
/// The `Env_world` archive group must be present and the world live.
///
/// # Confidence
/// high - instruction-for-instruction the same body as [`start_main_select_world_807abe20`] with the
/// `0x8081E000` string block; all three names and the `1` test are literal, and
/// `0x807D0768` reads as `0.0f32` in the shipped REL.
pub unsafe fn start_multi_main_select_world_807adad0(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_E0A4u32),
        crate::platform::rel(0x8081_E0B0u32)
    )]);
    let handle = abi_call2!(0x8023_A2E0, file.as_mut_ptr() as u32, crate::platform::rel(0x8081_E0C4u32));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    call_f32_u32x4(
        0x802C_8840,
        platform::read_f32(crate::platform::rel(0x807D_0768)),
        world as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );
    if course == 1 {
        crate::platform::in_frame(crate::platform::rel(0x807A_DA10u32), || bind_multi_env_world_resources_807ada10(_unused, course));
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807adf40` at `0x807ADF40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adf40_FUN_807adf40.c`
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
/// - Ghidra: `FUN_807adf40` at `0x807ADF40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adf40_FUN_807adf40.c`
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
pub unsafe fn call_interface_slot_18_807adf40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807adf70` at `0x807ADF70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adf70_FUN_807adf70.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807adf70` at `0x807ADF70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807adf70_FUN_807adf70.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_807adf70(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}


/// Rebuilds the course-setup scene display list.
///
/// # Original
/// - Ghidra: `FUN_807ACCA0` at `0x807ACCA0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807acca0_FUN_807acca0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the display-list prologue, clears font slots `3` and `2`, and runs the
/// matching epilogue.
///
/// # Safety
/// The NW4R display list must be initialised.
///
/// # Confidence
/// high - the fixed call sequence is literal.
pub unsafe fn draw_course_setup_scene_807acca0() {
    platform::call0(0x8016_3220);
    platform::call0(0x8000_67B0);
    platform::call0(0x801C_4EA0);
    platform::call0(0x8016_4E70);
    platform::call0(0x8016_4EC0);
    abi_call1!(0x8016_4B50, 1);
    platform::call0(0x8006_CAE0);
    abi_call1!(0x8016_4C10, 1);
    abi_call1!(0x8016_4CD0, 1);
    abi_call1!(0x8016_4D60, 1);
    platform::call0(0x8016_4D50);
    platform::call0(0x8016_4E30);
    platform::call0(0x8016_4E40);
    platform::call0(0x8000_67C0);
    platform::call0(0x8016_3170);
    abi_call2!(0x8009_3F10, 0, 3);
    abi_call2!(0x8009_3F10, 0, 2);
    abi_call1!(0x8016_4B90, 1);
    abi_call1!(0x8016_4B50, 0);
}

/// Tests the three course-setup keys and returns whether all are pressed.
///
/// # Original
/// - Ghidra: `FUN_807ACD30` at `0x807ACD30` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807acd30_FUN_807acd30.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `0x8008F620` reports key `0x2C0` pressed after both `0x2BD` and
/// `0x2E3` returned `1`; `0` otherwise.
///
/// # Safety
/// The input manager must be initialised.
///
/// # Confidence
/// high - the key ids, the early exits and the final `clz(x - 1) >> 5` test
/// are literal.
pub unsafe fn check_course_setup_keys_pressed_807acd30() -> u32 {
    if abi_call1!(0x8008_F620, 0x2BD) != 1 {
        return 0;
    }
    if abi_call1!(0x8008_F620, 0x2E3) != 1 {
        return 0;
    }
    let third = abi_call1!(0x8008_F620, 0x2C0);
    third.wrapping_sub(1).leading_zeros() >> 5
}

/// Runs the scene's per-frame model update and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807ACD90` at `0x807ACD90` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807acd90_FUN_807acd90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls `0x8006A6F0`.
///
/// # Safety
/// The scene manager must be live.
///
/// # Confidence
/// high - one call and a constant return are literal.
pub unsafe fn forward_to_daudio_loadscenesnd_void_807acd90() -> u32 {
    platform::call0(0x8006_A6F0);
    1
}

/// Allocates the `0x2CF` resource for the course-setup scene.
///
/// # Original
/// - Ghidra: `FUN_807ACF30` at `0x807ACF30` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807acf30_FUN_807acf30.c`
///
/// # Arguments
/// * `scene` - scene object receiving the handle.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls `0x80162B00(0x2CF, scene, 0, 0)` and stores the result at `+0xB8`.
///
/// # Safety
/// `scene` must be a live allocation target.
///
/// # Confidence
/// high - the resource id, the four arguments and the store are literal.
pub unsafe fn allocate_course_setup_resource_807acf30(scene: usize) -> u32 {
    let scene_fields = UirScMultiScene::at(scene);
    let handle = abi_call4!(0x8016_2B00, 0x2CF, scene, 0, 0);
    scene_fields.set_unk_b8(handle);
    1
}
