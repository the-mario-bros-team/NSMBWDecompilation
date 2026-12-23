//! `dScWorld9DeMo_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DScWorld9DeMo, DScene};
use crate::game::layouts::{DInfo, GXRenderModeObj};
use crate::game::layouts::{DYesNoWindow};
use crate::game::layouts::{ScSystemObject};
use crate::game::layouts::{UirScWorld9DeMoGateOwner};
use crate::game::layouts::{UirScWorld9DeMoWorld};
use crate::game::layouts::{ScWorld9DeMoRow4};


/// Constructs the object whose class vtable is `0x8081E718`.
///
/// # Original
/// `FUN_807AF9C0`, `0x807AF9C0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/807af9c0_FUN_807af9c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x800E19B0`, `0x8015FC90`, `0x8015F600`, `0x802BF3D0` and
/// `0x802BFF30`; writes `+0x60`, `+0x70..+0x88`, `+0x134..+0x1B8`,
/// `+0x11C..+0x120`, and the global `0x80833A10`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn sc_world9_de_mo_construct(actor: usize) -> usize {
    let world9_de_mo = DScWorld9DeMo::at(actor);
    let scene_base = DScene::at(actor);
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_E718));
    world9_de_mo.set_unk_74(crate::platform::rel(0x8081_E798));
    world9_de_mo.set_unk_78(crate::platform::rel(0x807D_1018));
    world9_de_mo.set_unk_7c(crate::platform::rel(0x8081_E7C8));
    world9_de_mo.set_unk_80(crate::platform::rel(0x8081_E7E0));
    world9_de_mo.set_unk_84(actor as u32);
    world9_de_mo.set_unk_88(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_3A20u32)
    );
    world9_de_mo.set_unk_74(crate::platform::rel(0x8081_E768));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_E680u32), 10);
    // unknown: 0x802BF3D0 constructs the sub-object at +0xD4.
    abi_call1!(0x802B_F3D0, actor + 0xD4);

    let third = platform::read_u32(crate::platform::rel(0x807D_07C8));
    let second = platform::read_u32(crate::platform::rel(0x807D_07C4));
    let first = platform::read_u32(crate::platform::rel(0x807D_07C0));
    world9_de_mo.set_unk_134(0x8035_0078);
    world9_de_mo.set_unk_198(f32::from_bits(first));
    world9_de_mo.set_unk_19c(f32::from_bits(second));
    world9_de_mo.set_unk_1a0(f32::from_bits(first));
    world9_de_mo.set_unk_1a4(f32::from_bits(first));
    world9_de_mo.set_unk_1a8(f32::from_bits(first));
    world9_de_mo.set_unk_1ac(f32::from_bits(first));
    world9_de_mo.set_unk_1b0(f32::from_bits(first));
    world9_de_mo.set_unk_1b4(f32::from_bits(third));
    world9_de_mo.set_unk_1b8(f32::from_bits(first));
    // unknown: 0x802BFF30 constructs the sub-object at +0x1BC.
    abi_call1!(0x802B_FF30, actor + 0x1BC);
    let fourth = platform::read_u32(crate::platform::rel(0x807D_07D0));
    world9_de_mo.set_unk_11c(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_07CC))));
    world9_de_mo.set_unk_120(f32::from_bits(fourth));
    scene_base.set_unk_70((actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_3A10), actor as u32);
    actor
}

/// Resets the shared `0x8042A040` object through three calls.
///
/// The word at `0x8042A040` is loaded once and passed to `0x800E1690`,
/// `0x800E04B0` and `0x800E0540` in that order.
///
/// # Original
/// - Ghidra: `FUN_807b0280` at `0x807B0280` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0280_FUN_807b0280.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three calls on the shared object.
///
/// # Safety
/// `[0x8042A040]` must hold a live object accepted by all three callees.
///
/// # Confidence
/// medium - the load and all three call targets are literal; the object's role
/// is not visible in this REL.
pub unsafe fn sc_world9_de_mo_initialize_state_now_save() {
    let object = platform::read_u32(0x8042_A040);
    abi_call1!(0x800E_1690, object);
    abi_call1!(0x800E_04B0, object);
    abi_call1!(0x800E_0540, object);
}

/// Selects one of two layout names for the pane at `+0x74`.
///
/// `0x800E0450` is asked about the shared object at `0x8042A040`; only a zero
/// answer proceeds. The word at `[0x80429FB8]+0x78` then picks between the
/// layout names `0x80833BA0` and `0x80833C20`, which are passed to virtual
/// `+0x18` on the pane record at `this+0x74`.
///
/// # Original
/// - Ghidra: `FUN_807b02d0` at `0x807B02D0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b02d0_FUN_807b02d0.c`
///
/// # Arguments
/// * `this` - screen object whose `+0x74` is the NW4R pane record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800E0450` query and at most one virtual layout selection.
///
/// # Safety
/// `this+0x74` must hold a live pane and both main.dol cells must be loaded.
///
/// # Confidence
/// medium - both names, the gate and the vtable slot are literal; the meaning
/// of the `+0x78` word is inferred from the two layout strings.
pub unsafe fn sc_world9_de_mo_execute_state_now_save(this: usize) {
    let world9_de_mo = DScWorld9DeMo::at(this);
    let manager = platform::read_u32(0x8042_A040);
    if abi_call1!(0x800E_0450, manager) != 0 {
        return;
    }

    let name = if platform::read_u32(platform::read_u32(0x8042_9FB8) as usize + 0x78) == 0 {
        crate::platform::rel(0x8083_3BA0u32)
    } else {
        crate::platform::rel(0x8083_3C20u32)
    };
    let vtable = world9_de_mo.unk_74() as usize;
    let method = platform::read_u32(vtable + 0x18) as usize;
    abi_call2!(method, (this + 0x74) as u32, name);
}

/// Clears a state bit and a flag, then shows a prompt when the pane byte is
/// clear.
///
/// The body runs only when `*(u8*)(*(u32*)(this+0xC0)+0x297)` is zero. It clears
/// bit `0x20` of the state word at `ret+0x1D8` from `0x80109340`, clears the
/// object returned by `0x80107F10` through `0x80108160`, and asks the singleton
/// at `0x8042A468` for `0x900` through virtual `+0x20`. A non-zero answer shows
/// the prompt `0x80833BE0` through the pane at `this+0x74`, virtual `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_807b03b0` at `0x807B03B0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b03b0_FUN_807b03b0.c`
///
/// # Arguments
/// * `this` - screen object: pane source `+0xC0`, prompt pane `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two state writes, three calls on main.dol objects and at most one virtual
/// prompt selection.
///
/// # Safety
/// `this+0xC0`, `this+0x74` and the main.dol singletons must be live.
///
/// # Confidence
/// medium - the mask, both gates and all five calls are literal; the object
/// roles are inferred from the surrounding screen code.
pub unsafe fn sc_world9_de_mo_execute_state_save_end_window_on_stage(this: usize) {
    let world9_de_mo = DScWorld9DeMo::at(this);
    let source = world9_de_mo.yes_no_window() as usize;
    if DYesNoWindow::at(source).unk_297() != 0 {
        return;
    }

    let state = call0_ret(0x8010_9340) as usize;
    let system_view = ScSystemObject::at(state);
    system_view.set_unk_1d8(system_view.unk_1d8() & 0xFFFF_FFDF);
    let object = call0_ret(0x8010_7F10);
    abi_call2!(0x8010_8160, object, 0);

    let manager = platform::read_u32(0x8042_A468) as usize;
    let vtable = platform::read_u32(manager) as usize;
    let method = platform::read_u32(vtable + 0x20) as usize;
    if abi_call2!(method, manager as u32, 0x900) != 0 {
        let vtable = world9_de_mo.unk_74() as usize;
        let show = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(show, (this + 0x74) as u32, crate::platform::rel(0x8083_3BE0u32));
    }
}

/// Loads the shared layout and opens the Mario-select pane.
///
/// Calls `0x80007610` with the singleton `[0x8042AE10]` and the five immediates
/// `0x24`, `8`, `2`, `1`, `1`, then forwards `this` and `1` to `0x807B0780`.
///
/// # Original
/// - Ghidra: `FUN_807b0840` at `0x807B0840` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0840_FUN_807b0840.c`
///
/// # Arguments
/// * `this` - forwarded unchanged to the layout loader.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One six-argument setup call and one two-argument layout call.
///
/// # Safety
/// `this` must be accepted by `0x807B0780` and `[0x8042AE10]` must be live.
///
/// # Confidence
/// medium - all six immediates and both call targets are literal; the
/// `0x80007610` contract is not visible in this REL.
pub unsafe fn sc_world9_de_mo_init_light(this: usize) {
    abi_call6!(
        0x8000_7610,
        platform::read_u32(0x8042_AE10),
        0x24,
        8,
        2,
        1,
        1
    );
    abi_call2!(crate::platform::rel(0x807B_0780), this, 1);
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_807afb30` at `0x807AFB30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807afb30_FUN_807afb30.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_block_when_count_positive_807afb30(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Re-runs the `0x900` request gate from the world flags.
///
/// # Original
/// - Ghidra: `FUN_807b00c0` at `0x807B00C0` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b00c0_FUN_807b00c0.c`
///
/// # Arguments
/// * `this` - owner of the `+0xC0` state object and the `+0x74` callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the `+0x284`/`+0x296`/`+0x299`/`+0x29A` flags and may fire the
/// `0x80833B20` callback.
///
/// # Safety
/// `this + 0xC0` and the `0x8042A468` allocator must be live.
///
/// # Confidence
/// high - the `0x8`/`0x4` flag tests, the `0x900` request and the
/// `0x800B53A0` fallback are literal, mirroring the Wave 168 state twins.
pub unsafe fn sc_world9_de_mo_execute_state_save_button_select(this: usize) {
    let world9_de_mo = DScWorld9DeMo::at(this);
    let state = world9_de_mo.yes_no_window() as usize;
    if DYesNoWindow::at(state).unk_297() != 0 {
        return;
    }
    let world = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let flags = platform::read_u32(ScWorld9DeMoRow4::at(world + index * 4).unk_4() as usize + 0x1C);
    if flags & 8 != 0 {
        DYesNoWindow::at(state).set_unk_284(1);
        return;
    }
    if flags & 4 != 0 {
        DYesNoWindow::at(state).set_unk_284(0);
        return;
    }

    let allocator = platform::read_u32(0x8042_A468) as usize;
    let allocated = vmethod1(allocator, 0x20, 0x900);
    if allocated == 0 {
        if abi_call1!(0x800B_53A0, 0) != 0 {
            DYesNoWindow::at(state).set_unk_299(1);
            DYesNoWindow::at(state).set_unk_284(1);
            vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3B20));
        }
        return;
    }

    DYesNoWindow::at(state).set_unk_296(1);
    if DYesNoWindow::at(state).unk_284() != 1 {
        DYesNoWindow::at(state).set_unk_29a(1);
        let frame = call0_ret(0x8010_9340) as usize;
        let system_view = ScSystemObject::at(frame);
        system_view.set_unk_1d8(system_view.unk_1d8() | 0x20);
        let handle = call0_ret(0x8010_7F10);
        abi_call2!(0x8010_8160, handle, 1);
    }
    vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3B20));
}

/// Unlinks the `+0x18` sub-object of a screen state and frees it.
///
/// # Original
/// - Ghidra: `FUN_807afb70` at `0x807A_FB70` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807afb70_FUN_807afb70.c`
///
/// # Arguments
/// * `this` - state object with a sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, the allocator free
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose `+0x18` interface is
/// destructible; a positive `free` must name an allocation owned by the caller.
///
/// # Confidence
/// high - `cmpi`/`bc 12,2`, the `addic.` on the forwarded `this + 0x18`, the
/// `cmpi cr0,31` signed `> 0` test and both call targets are literal. The inner
/// `this + 0x18 != 0` test is implied by `this != 0`, so it is kept only to
/// mirror the C.
pub unsafe fn destroy_member_then_free_when_flagged_807afb70(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_807afb70`] with one extra dead branch.
///
/// The REL keeps both 96- and 100-byte entries; the second repeats the
/// `this == 0` test at `0x807A_FBF4` before the `addic.` probe, which cannot be
/// taken after the first test failed. The Rust keeps both bodies so the original
/// call targets still resolve.
///
/// # Original
/// - Ghidra: `FUN_807afbd0` at `0x807A_FBD0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807afbd0_FUN_807afbd0.c`
///
/// # Arguments
/// * `this` - state object with a sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_807afb70`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_807afb70`].
///
/// # Confidence
/// high - the body matches `0x807AFB70` word for word apart from the redundant
/// `bc 12,2` at `0x807A_FBF4` (`beq` on the already-excluded `this == 0`).
pub unsafe fn destroy_member_then_free_when_flagged_807afbd0(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Sends the demo-state message when the mode manager reports exactly `1`.
///
/// # Original
/// - Ghidra: `FUN_807afef0` at `0x807A_FEF0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807afef0_FUN_807afef0.c`
///
/// # Arguments
/// * `this` - owner whose vtable word is `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the `0x8042A440` manager's vtable slot `+0x10` (`call0_ret`), and when
/// the answer is exactly `1` dispatches `0x80833A60` to the interface at `+0x74`
/// through slot `+0x18`.
///
/// # Safety
/// `[0x8042A440]` must be a live manager with a readable vtable, and `this+0x74`
/// a live interface once the message is sent.
///
/// # Confidence
/// high - `lwz r3,[0x8042A440]`, the `lwz 0x0(r3)`/`lwz 0x10(r12)`/`bctrl` chain,
/// the `cntlzw(value - 1)` + `rlwinm 27,5,31` test and the `lwz 0x74`/
/// `lwz 0x18`/`bctrl` dispatch are literal. `cntlzw(v - 1) >> 5 != 0` is exactly
/// `v == 1`, the same idiom as [`da_battle_game_execute_state_demo_start_wait`] at `+0x394`.
pub unsafe fn sc_world9_de_mo_execute_state_fade_in_end_wait(this: usize) {
    let manager = ptr_at(0x8042_A440);
    let value = vmethod0(manager, 0x10) as i32;
    // observed: Ghidra spells the test `countLeadingZeros(value - 1) >> 5`.
    if value.wrapping_sub(1).leading_zeros() >> 5 != 0 {
        vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3A60));
    }
}

/// Raises either the "blocked" or the "resume" prompt of a paused scene.
///
/// # Original
/// - Ghidra: `FUN_807aff90` at `0x807AFF90` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aff90_FUN_807aff90.c`
/// - Raw words: `lwz r4,0xB8(r3)` + `lbz r0,0x2B8(r4)` + `cmpi` + `bc 4,2`
///   returns when the byte is non-zero. Then `lbz r0,0xD0(r3)` + `cmpi` +
///   `bc 12,2` takes the `0x8010xxxx` path when the byte is zero, else
///   `lwzu r12,0x74(r3)` + `lwz r12,0x18(r12)` + `bctrl` with
///   `r4 = 0x80833AA0`.
///   Zero path: `bl 0x80109340`; `lwz r0,0x1D8(r3)` + `ori r0,r0,0x20` +
///   `stw r0,0x1D8(r3)`; `bl 0x80107F10`; `li r4,1` + `bl 0x80108160`;
///   `lwz r12,0x74(r31)` + `addi r3,r31,0x74` + `lwz r12,0x18(r12)` +
///   `bctrl` with `r4 = 0x80833B60`.
///
/// # Arguments
/// * `this` - screen object: gate owner at `+0xB8`, mode byte at `+0xD0`, pane
///   vtable pointer at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Optionally sets bit `0x20` of the state word at `+0x1D8` of the object from
/// `0x80109340`, calls `0x80108160(obj, 1)` with the object from `0x80107F10`,
/// and selects one prompt through pane virtual `+0x18`.
///
/// # Safety
/// `this`, the object at `this+0xB8` and the pane at `this+0x74` must be live.
///
/// # Confidence
/// high - both gates, the two prompt addresses and the `0x20` mask are literal;
/// the `+0x74`-relative vtable call follows the established
/// [`sc_world9_de_mo_execute_state_now_save`] pattern.
pub unsafe fn sc_world9_de_mo_execute_state_world9_on_stage_anime_end_wait(this: usize) {
    let world9_de_mo = DScWorld9DeMo::at(this);
    let gate_owner = world9_de_mo.unk_b8() as usize;
    let gate_owner_fields = UirScWorld9DeMoGateOwner::at(gate_owner);
    if gate_owner_fields.unk_2b8() != 0 {
        return;
    }

    if world9_de_mo.unk_d0() != 0 {
        let vtable = world9_de_mo.unk_74() as usize;
        let method = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(method, (this + 0x74) as u32, crate::platform::rel(0x8083_3AA0u32));
        return;
    }

    let state = call0_ret(0x8010_9340) as usize;
    let system_view = ScSystemObject::at(state);
    system_view.set_unk_1d8(system_view.unk_1d8() | 0x20);
    let system = call0_ret(0x8010_7F10);
    abi_call2!(0x8010_8160, system, 1);

    let vtable = world9_de_mo.unk_74() as usize;
    let method = platform::read_u32(vtable + 0x18) as usize;
    abi_call2!(method, (this + 0x74) as u32, crate::platform::rel(0x8083_3B60u32));
}

/// Binds the `Env_world` scene resources of the fourth layout block.
///
/// # Original
/// - Ghidra: `FUN_807b06c0` at `0x807B06C0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b06c0_FUN_807b06c0.c`
/// - Raw words: the string block is `lis r31,0x8082` + `addi r31,r31,-6568`
///   = `0x8081E658`; `+0x94` = `Env_world`, `+0x50` =
///   `light/Layout3D.blight`, `+0x68` = `light/Layout3D.blmap`,
///   `+0x80` = `fog/Layout3D.bfog`.
///   `mr r25,r4`; `bl 0x80164B70(course)`; three
///   `bl 0x800DF180(archive+4,"Env_world",<part>)` each followed by
///   `bl 0x807AC270`/`0x807AC260`/`0x807AC280`; the lightmap owner is
///   `lwz r29,0x14(r26)`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, never read.
/// * `course` - handed to `0x80164B70` and `0x80164B80`.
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
/// high - byte-for-byte the [`bind_result_env_world_resources_807aecb0`] body with the `0x8081E658` string
/// block; all four names and the `+0x14` lightmap offset are literal.
pub unsafe fn bind_world9_env_world_resources_807b06c0(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let world_fields = UirScWorld9DeMoWorld::at(world);
    let light = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E6ECu32), crate::platform::rel(0x8081_E6A8u32));
    vmethod1(world, 0x08, light);
    let map = world_fields.unk_14() as usize;
    let lightmap = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E6ECu32), crate::platform::rel(0x8081_E6C0u32));
    vmethod1(map, 0x08, lightmap);
    let fog = abi_call1!(0x8016_4B80, course) as usize;
    let fog_res = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_E6ECu32), crate::platform::rel(0x8081_E6D8u32));
    vmethod1(fog, 0x08, fog_res);
}

/// Loads `MainSelect` from `scene/scene.brres` and starts the world scene.
///
/// # Original
/// - Ghidra: `FUN_807b0780` at `0x807B0780` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0780_FUN_807b0780.c`
/// - Raw words: `bl 0x802DCD74`/`0x802DCDC0` (compiler save/restore, dropped);
///   `mr r28,r4`; `bl 0x800DF180(r30+4,"Env_world","scene/scene.brres")`;
///   `bl 0x8023A2E0(&file,"MainSelect")`; `bl 0x802426D0(&a,&b)`;
///   `lfs f1,0x7C0(0x807D)` + `bl 0x802C8840`; `cmpi r28,1` + `bl 0x807B06C0`.
///
/// # Arguments
/// * `this` - incoming `r3`; not dereferenced here, only forwarded to
///   `0x807B06C0` in the `course == 1` branch.
/// * `course` - handed to `0x80164B70` and tested against `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `MainSelect` resource into a local pair, starts the world
/// animation through `0x802C8840(0.0, world, &entry, -1, 3)`, and when
/// `course == 1` also runs `0x807B06C0`.
///
/// # Safety
/// The `Env_world` archive group must be present and the world live.
///
/// # Confidence
/// high - the strings, the two-way pair call, the `-1`/`3` arguments and the
/// `1` test are literal, and `0x807D07C0` is `0.0f32` in the shipped REL.
/// The body is instruction-for-instruction the twin of [`start_main_select_world_807abe20`].
pub unsafe fn start_world9_main_select_world_807b0780(this: usize, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_E6ECu32),
        crate::platform::rel(0x8081_E6F8u32)
    )]);
    let handle = abi_call2!(0x8023_A2E0, file.as_mut_ptr() as u32, crate::platform::rel(0x8081_E70Cu32));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    // unknown: 0x802C8840 starts one scene animation; f1 carries the rate.
    call_f32_u32x4(
        0x802C_8840,
        platform::read_f32(crate::platform::rel(0x807D_07C0)),
        world as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );
    if course == 1 {
        abi_call2!(crate::platform::rel(0x807B_06C0), this, course);
    }
}


/// Rebuilds the shared screen display list.
///
/// # Original
/// - Ghidra: `FUN_807af520` at `0x807AF520` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af520_FUN_807af520.c`
/// - Raw words: the fixed prologue `0x80163220`, `0x800067B0`, `0x801C4EA0`,
///   `0x80164E70`, `0x80164EC0`, `0x80164B50(1)`, `0x8006CAE0`,
///   `0x80164C10(1)`, `0x80164CD0(1)`, `0x80164D60(1)`, `0x80164D50`,
///   `0x80164E30`, `0x80164E40`; the `lbz 0xAFC(screen)` gate around the two
///   four-trip `0x80093F10(0, i + 0xB)` / `0x80093F10(0, i + 7)` loops; the
///   `0x800067C0`, `0x80163170`, `0x80164B90(1)`, `0x80164B50(0)` epilogue.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the NW4R display-list prologue, resets the eight font slots
/// `0xB..0xE`/`0x7..0xA` when the byte at `0x80429F7C + 0xAFC` is set, and runs
/// the matching epilogue.
///
/// # Safety
/// The NW4R display list and the global screen object must be initialised.
///
/// # Confidence
/// high - the call order, both loops and the global byte are literal and
/// byte-for-byte the same sequence as [`game_setup_draw_func`] minus its trailing
/// `0x80093F10(0, 2)`.
pub unsafe fn draw_world9_scene_807af520() {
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

    let screen = platform::read_u32(0x8042_9F7C) as usize;
    if DInfo::at(screen).unk_afc() != 0 {
        for i in 0..4u32 {
            abi_call2!(0x8009_3F10, 0, i + 0xB);
        }
        for i in 0..4u32 {
            abi_call2!(0x8009_3F10, 0, i + 7);
        }
    }

    platform::call0(0x8000_67C0);
    platform::call0(0x8016_3170);
    abi_call1!(0x8016_4B90, 1);
    abi_call1!(0x8016_4B50, 0);
}

/// Returns `1` when `0x80162A20` reports zero.
///
/// # Original
/// - Ghidra: `FUN_807af940` at `0x807AF940` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807af940_FUN_807af940.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// `1` when the callee returns `0`, otherwise `0`.
///
/// # Side effects
/// Only the callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80162A20`.
///
/// # Confidence
/// high - the call, `cntlzw` and `rlwinm 27,5,31` implement `value == 0`;
/// the export's `countLeadingZeros >> 5` agrees.
pub unsafe fn check_world9_query_zero_807af940(this: usize) -> u32 {
    if abi_call1!(0x8016_2A20, this) == 0 {
        1
    } else {
        0
    }
}


/// Registers the ten `dScWorld9DeMo_c` state descriptors.
///
/// The world-9 demo scene uses the fade-in, world-on-stage, save-window
/// and save-end states, the save-error state and the next-scene wait. All
/// use the shared state vtable `0x8081EB8C` and the destructor
/// [`destroy_world9_state_807b13f0`].
///
/// # Original
/// `FUN_807b0c50`, `0x807B0C50`, 1,952 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b0c50_FUN_807b0c50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 10 0x30-byte descriptors from `0x80833A20` through
/// `0x80833C60` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
/// The first node is `descriptor - 0x0C` (`0x80833A14`);
/// the other nodes sit at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all ten state strings, the parameter blocks and the shared
/// vtable are explicit.
pub unsafe fn register_world9_states_807b0c50() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8083_3A20),
        crate::platform::rel(0x8081_E9E0), // dScWorld9DeMo_c::StateID_FadeInEndWait
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E878),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3A14),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3A60),
        crate::platform::rel(0x8081_EA08), // dScWorld9DeMo_c::StateID_World9OnStageAnimeEndWait
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E89C),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3A50),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3AA0),
        crate::platform::rel(0x8081_EA40), // dScWorld9DeMo_c::StateID_SaveWindowOpen
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E8C0),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3A90),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3AE0),
        crate::platform::rel(0x8081_EA68), // dScWorld9DeMo_c::StateID_SaveButtonSelect
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E8E4),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3AD0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3B20),
        crate::platform::rel(0x8081_EA94), // dScWorld9DeMo_c::StateID_SaveWindowClose
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E908),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3B10),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3B60),
        crate::platform::rel(0x8081_EAC0), // dScWorld9DeMo_c::StateID_NowSave
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E92C),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3B50),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3BA0),
        crate::platform::rel(0x8081_EAE4), // dScWorld9DeMo_c::StateID_SaveEndWindowOnStage
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E950),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3B90),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3BE0),
        crate::platform::rel(0x8081_EB14), // dScWorld9DeMo_c::StateID_SaveEndAnimeWait
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E974),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3BD0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3C20),
        crate::platform::rel(0x8081_EB40), // dScWorld9DeMo_c::StateID_SaveError
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E998),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3C10),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3C60),
        crate::platform::rel(0x8081_EB64), // dScWorld9DeMo_c::StateID_NextSceneWait
        crate::platform::rel(0x8081_EB8C),
        crate::platform::rel(0x8081_E9BC),
        crate::platform::rel(0x807B_13F0),
        crate::platform::rel(0x8083_3C50),
    );
}

/// Destroys one registered `dScWorld9DeMo_c` state object.
///
/// # Original
/// `FUN_807b13f0`, `0x807B13F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b13f0_FUN_807b13f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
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
pub unsafe fn destroy_world9_state_807b13f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Initialises one pane's two rectangles and the `+0x198` scale block.
///
/// Reads the screen width/height from `[0x8042A480]` (`+6`/`+4`), builds the
/// rect at `+0xD4` and the second rect at `+0x1BC` through `0x802BF420` /
/// `0x802BFFF0`, publishes the `6000.0`/`1.0` block at `+0x198..+0x1B8` and
/// binds the record returned by `0x80164B20(1)`.
///
/// # Original
/// - Ghidra: `FUN_807b08b0` at `0x807B08B0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b08b0_FUN_807b08b0.c`
///
/// # Arguments
/// * `this` - pane object; rect A `+0xD4`, record block `+0x134`, scale block
///   `+0x198`, rect B `+0x1BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rectangles and the nine-word block, and calls the two virtual
/// slots `+0xD4[0x28]` and `+0x134[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; `0x802DCC4C` is the compiler's
/// float-to-int helper used by the height branch.
///
/// # Confidence
/// medium - the dimensions, both rect calls, the nine stores and both virtual
/// slots are literal; `0x800B54B0`'s result is only tested for non-zero.
pub unsafe fn init_world9_screen_view_807b08b0(this: usize) {
    let world9_de_mo = DScWorld9DeMo::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]); // observed: `undefined4 local_48[2]`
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

    call_f32x4_u32(0x802B_F420, efb_height, 0.0, 0.0, view_width, (this + 0xD4) as u32);
    // observed 0x807B09B8: the second rect re-reads the raw height/width
    // from the screen; the scaled value only feeds 0x802BF420.
    call_f32x4_u32(
        0x802B_FFF0,
        0.0,
        0.0,
        fb_width,
        efb_height,
        (this + 0x1BC) as u32,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807D_07C0));
    world9_de_mo.set_unk_198(zero);
    world9_de_mo.set_unk_19c(zero);
    world9_de_mo.set_unk_1a0(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_07D4))));
    world9_de_mo.set_unk_1a4(zero);
    world9_de_mo.set_unk_1a8(zero);
    world9_de_mo.set_unk_1ac(zero);
    world9_de_mo.set_unk_1b0(zero);
    world9_de_mo.set_unk_1b4(platform::read_f32(crate::platform::rel(0x807D_07C8)));
    world9_de_mo.set_unk_1b8(zero);

    abi_call2!(0x802C_0150, this + 0x1BC, record.as_mut_ptr());
    let vtable = world9_de_mo.unk_d4() as usize;
    abi_call2!(ptr_at(vtable + 0x28), this + 0xD4, record.as_mut_ptr());
    let vtable = world9_de_mo.unk_134() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x134);
    abi_call2!(0x802B_E880, this + 0x134, record.as_mut_ptr());
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807b08a0` at `0x807B08A0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b08a0_FUN_807b08a0.c`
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
pub unsafe fn forward_to_release_table_entry_807b08a0(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807b0bf0` at `0x807B0BF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0bf0_FUN_807b0bf0.c`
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
/// - Ghidra: `FUN_807b0bf0` at `0x807B0BF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0bf0_FUN_807b0bf0.c`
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
pub unsafe fn call_interface_slot_18_807b0bf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807b0c20` at `0x807B0C20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0c20_FUN_807b0c20.c`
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
/// - Ghidra: `FUN_807b0c20` at `0x807B0C20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b0c20_FUN_807b0c20.c`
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
pub unsafe fn call_interface_slot_c_807b0c20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
