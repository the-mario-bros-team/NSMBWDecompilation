//! `dfukidashiInfo_c`: 23 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{W45ColorTable0Data, W45ColorTable1Data, W45ColorTable2Data};
use crate::game::stage::*;
use crate::game::layouts::{DfukidashiInfo};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{DfukidashiPane};
use crate::game::layouts::{DfukidashiOverride};
use crate::game::layouts::{DfukidashiBalloon};
use crate::game::layouts::{DfukidashiSubject};
use crate::game::layouts::{FukidashiBalloon};
use crate::game::layouts::{UirDfukidashiInfoLink};
use crate::game::layouts::{UirDfukidashiInfoManager};
use crate::game::layouts::{UirDfukidashiInfoColour};
use crate::game::layouts::{UirDfukidashiInfoMotionState};
use crate::game::layouts::{DfukidashiInfoRow4};


// ---------------------------------------------------------------------------
// 0x800B14E0
// ---------------------------------------------------------------------------

/// Constructs the fukidashi (speech-balloon) object.
///
/// Installs the four interfaces the balloon exposes: the layout wrapper at `+4`
/// (built by `0x800C8950`), the `+0x19C` state-machine interface and the
/// `+0x1A0`/`+0x1A4` value objects, then hands the triplet to the shared
/// `0x8015FC90` state binder with the `StateID_StartWait` descriptor. The
/// `+0x238` "created" byte starts at zero and the interface is finally switched
/// to its runtime vtable `0x80315368`.
///
/// # Original
/// - Ghidra: `FUN_800b14e0` at `0x800B14E0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b14e0_FUN_800b14e0.c`
/// - observed: `*param_1 = &DAT_80315358; FUN_800c8950(param_1 + 1);` and the
///   nine interface stores followed by `FUN_8015fc90(...)`.
///
/// # Arguments
/// - `this`: start of the fukidashi object (at least `0x23C` bytes).
///
/// # Returns
/// `this`, so the constructor can be chained.
///
/// # Side effects
/// Writes the vtable and the interface words `+0x19C..+0x1B0`, builds the
/// layout at `+4`, binds the state triplet at `+0x1B4`, and clears the byte at
/// `+0x238`.
///
/// # Safety
/// `this..this+0x23C` must be writable and `0x800C8950` / `0x8015FC90` must be
/// callable with the listed pointers.
///
/// # Confidence
/// high - every store and both calls are literal; the interface roles follow
/// the sibling fukidashi bodies in this batch.
pub unsafe fn dfukidashi_info_ct(this: usize) -> usize {
    let this_fields = FukidashiBalloon::at(this);
    let info = DfukidashiInfo::at(this);
    this_fields.set_unk_0(0x8031_5358);
 // layout-wrapper vtable
    platform::call1(0x800C_8950, info.layout().addr);
    write_u32(info.state_mgr_addr() as usize, 0x8031_5398);
 // state interface vtable
    write_u32(this + DfukidashiInfo::OFFSET_STATE_MGR + 0x4, 0x802F_EAF8);
 // value object / descriptor
    write_u32(this + DfukidashiInfo::OFFSET_STATE_MGR + 0x8, 0x8031_53C8);
 // output value object
    write_u32(this + DfukidashiInfo::OFFSET_STATE_MGR + 0xC, 0x8031_53E0);
 // event descriptor
    write_u32(this + DfukidashiInfo::OFFSET_STATE_MGR + 0x10, this as u32);
 // back-pointer
    write_u32(this + DfukidashiInfo::OFFSET_STATE_MGR + 0x14, 0);
    platform::call4(
        0x8015_FC90,
        (this + DfukidashiInfo::OFFSET_STATE_MGR + 0x18) as u32,
        (this + DfukidashiInfo::OFFSET_STATE_MGR + 0x4) as u32,
        (this + DfukidashiInfo::OFFSET_STATE_MGR + 0x8) as u32,
        W45_STATE_START as u32,
    );
    info.set_unk_238(0);
    write_u32(info.state_mgr_addr() as usize, 0x8031_5368);
 // runtime state vtable
    this
}

// ---------------------------------------------------------------------------
// 0x800B15D0
// ---------------------------------------------------------------------------

/// Releases a fukidashi-related object when the release count is positive.
///
/// The export prints `FUN_802b9280()` without operands; the sibling release
/// bodies (`0x800B0440`, `0x800B1610`, `0x800B2C30`) pass the object, so the
/// same argument is restored here.
///
/// # Original
/// - Ghidra: `FUN_800b15d0` at `0x800B15D0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b15d0_FUN_800b15d0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }`
///
/// # Arguments
/// - `this`: object to release.
/// - `release`: release depth; only a positive value frees.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A positive `release` hands `this` to the allocator, so it must not be used
/// afterwards.
///
/// # Confidence
/// medium - the guard is literal; the free argument is dropped by the export and
/// restored from the sibling release helpers.
pub unsafe fn s_f_state_fct_dt(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        // inferred: Ghidra dropped the argument to the allocator function.
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B16E0
// ---------------------------------------------------------------------------

/// Destroys the fukidashi object and optionally frees it.
///
/// Clears the `r13-0x5748` global, releases the `+0x1B4` state triplet, then
/// tears the `+4` layout wrapper down through `0x800C89A0(..., -1)`.
///
/// # Original
/// - Ghidra: `FUN_800b16e0` at `0x800B16E0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b16e0_FUN_800b16e0.c`
/// - observed: `*(unaff_r13 + -0x5748) = 0;` and
///   `FUN_800c89a0(param_1 + 4,0xffffffff);`
///
/// # Arguments
/// - `this`: fukidashi object.
/// - `release`: release depth; only a positive value frees.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a live fukidashi object; a positive `release` frees it.
///
/// # Confidence
/// high - the guard, the state teardown and the layout teardown are literal.
pub unsafe fn dfukidashi_info_dt(this: usize, release: i32) -> usize {
    let info = DfukidashiInfo::at(this);
    if this != 0 {
        write_u32(W45_G_FUKIDASHI_RELEASE, 0);
        let state = (this as u32).wrapping_add(DfukidashiInfo::OFFSET_STATE_MGR as u32);
        let sub = state.wrapping_add(0x18);
        if state != 0 && sub != 0 {
            platform::call2(0x8015_F9F0, sub, 0);
        }
        platform::call2(0x800C_89A0, info.layout().addr, 0xffff_ffff);
        if release > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B1760
// ---------------------------------------------------------------------------

/// Builds the fukidashi layout on first use.
///
/// Stores the owner id at `+0x88`, loads `fukidashiInfo_16.brlyt`, binds the
/// `inFukidashi` animation, the `A00_fukidashi` material animation, the
/// `P_afterImageUD1` pane (`+0x1FC`), and a second pane table at `+0x214`.
/// It then caches the root pane at `+0x1F4`, forces its `+0xBB` bit 0 on,
/// stops animation channels 0 and 1, resets the timer/kind fields, and marks
/// `+0x238` created. A second call is a no-op returning `1`.
///
/// # Original
/// - Ghidra: `FUN_800b1760` at `0x800B1760` (428 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1760_FUN_800b1760.c`
/// - observed: the `+0x238` guard, the `0x800C8FB0` / `0x800C90F0` /
///   `0x80007220` / `0x800C8E40` / `0x800C8EB0` sequence and the final block of
///   `+0x1D8..+0x23A` stores.
///
/// # Arguments
/// - `this`: fukidashi object.
/// - `owner`: owner id stored at `+0x88`.
///
/// # Returns
/// `1` in every path (the original never returns `0`).
///
/// # Side effects
/// Allocates the NW4R layout subtree and writes the balloon's default timing,
/// animation and colour fields.
///
/// # Safety
/// `this` must be a constructed fukidashi object; the NW4R layout and
/// animation services must be initialised.
///
/// # Confidence
/// medium - the call order and stores are literal; the meaning of `+0x1F4`,
/// `+0x1FC`, `+0x208`, `+0x214` and the `0x208` triple is inferred from the
/// sibling bodies.
pub unsafe fn dfukidashi_info_create_layout(this: usize, owner: u32) -> u32 {
    let info = DfukidashiInfo::at(this);
    if info.unk_238() == 0 {
        info.layout().set_resource_accessor(owner);
        // +0xC holds the layout vtable; slot +0x14 mounts the brlyt resource.
        let layout_vtable = info.layout().sub_vtable() as usize;
        let mount = read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        platform::call3(mount, info.layout().addr, W45_LAYOUT_NAME as u32, 0);
        platform::call3(
            0x800C_8FB0,
            info.layout().addr,
            W45_ANIM_NAME as u32,
            7,
        );
        platform::call4(
            0x800C_90F0,
            info.layout().addr,
            W45_MATERIAL_ANIM_NAME as u32,
            W45_MATERIAL_PATTERN as u32,
            7,
        );
        let root = platform::call1(0x8000_7220, info.layout().addr);
        info.set_unk_1f4(root);
 // inferred: root pane of the layout
        platform::call4(
            0x800C_8E40,
            info.layout().addr,
            W45_PANE_AFTERIMAGE as u32,
            (this + 0x1fc) as u32,
            6,
        );
        platform::call4(
            0x800C_8EB0,
            info.layout().addr,
            W45_PANE_NAME_ARRAY as u32,
            (this + 0x214) as u32,
            2,
        );
        let root = info.unk_1f4() as usize;
        // root pane +0xBB bit 0 = visible
        LytPane::at(root as usize).set_flags_bb((LytPane::at(root as usize).flags_bb() & 0xfe) | 1);
        platform::call3(0x800C_93D0, info.layout().addr, 0, 0);
        platform::call3(0x800C_93D0, info.layout().addr, 1, 0);
        platform::call1(0x800C_9560, info.layout().addr);
        // inferred: +0x208 is the text pane whose translation is reset here.
        let text = info.unk_208() as usize;
        LytPane::at(text as usize).translate().set_x(f32::from_bits(read_u32(W45_SDA2_ZERO)));
        // observed: the export self-assigns the y and z words.
        LytPane::at(text as usize).translate().set_y(LytPane::at(text as usize).translate().y());
        LytPane::at(text as usize).translate().set_z(LytPane::at(text as usize).translate().z());
        // Layout vtable slot +0x10 lays the subtree out.
        let layout_vtable = info.layout().sub_vtable() as usize;
        let layout = read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
        platform::call1(layout, info.layout().addr);
        let zero = read_u32(W45_SDA2_ZERO);
        let root = info.unk_1f4() as usize;
        LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xfe);
        info.set_unk_1d8(0);
        info.set_unk_1dc(f32::from_bits(zero));
        info.set_unk_1e0(f32::from_bits(zero));
        info.set_unk_1e4(f32::from_bits(zero));
        info.set_unk_224(0);
        info.set_unk_228(0x1e0);
        info.set_unk_22c(0);
        info.set_unk_238(1);
        info.set_unk_239(0);
        info.set_unk_23a(0);
        info.set_unk_1f0(3);
        info.set_unk_230(0xffff_ffff);
        info.set_unk_1e8(f32::from_bits(read_u32(W45_SDA2_WORD_5D50)));
        info.set_unk_1ec(f32::from_bits(read_u32(W45_SDA2_WORD_5D4C)));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800B1910
// ---------------------------------------------------------------------------

/// Releases every fukidashi sub-object when the `+0x239` flag is set.
///
/// # Original
/// - Ghidra: `FUN_800b1910` at `0x800B1910` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1910_FUN_800b1910.c`
/// - observed: `if (*(char *)(param_1 + 0x239) != '\0')` followed by the
///   `+0x19C` slot `+0x10`, `FUN_800b1a90`, `FUN_800b19c0`, `0x800C9560` and
///   the `+0xC` slot `+0x10`.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Tears down the state interface, the pane binding and the layout wrapper.
///
/// # Safety
/// `+0x19C` and `+0x0C` must hold live interfaces.
///
/// # Confidence
/// medium - the first virtual call prints no operands; it is translated as a
/// zero-argument call exactly as printed.
pub unsafe fn dfukidashi_info_execute(this: usize) {
    let info = DfukidashiInfo::at(this);
    if info.unk_239() != 0 {
        let state_vtable = read_u32(info.state_mgr_addr() as usize) as usize;
        let first = read_u32(state_vtable + crate::game::vslot::S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE) as usize;
        // observed: `lwzu r12,0x19c(r3)`: r3 = this + 0x19C at the `bctrl`.
        platform::call1(first, info.state_mgr_addr());
        crate::platform::in_frame(0x800B_1A90, || dfukidashi_info_position_set(this));
        crate::platform::in_frame(0x800B_19C0, || dfukidashi_info_controller_connect_check(this));
        platform::call1(0x800C_9560, info.layout().addr);
        let layout_vtable = info.layout().sub_vtable() as usize;
        let second = read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_COPY_TRANSLATED_MATRIX) as usize;
        platform::call1(second, info.layout().addr);
    }
}

// ---------------------------------------------------------------------------
// 0x800B1990
// ---------------------------------------------------------------------------

/// Unlinks the fukidashi layout node when the balloon is active.
///
/// # Original
/// - Ghidra: `FUN_800b1990` at `0x800B1990` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1990_FUN_800b1990.c`
/// - observed: `if (*(char *)(param_1 + 0x239) == '\0') return;
///   thunk_FUN_80163850(param_1 + 4);`
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Safety
/// `this+4` must be a linked list node while `+0x239` is set.
///
/// # Confidence
/// high - one guard and one call.
pub unsafe fn dfukidashi_info_draw(this: usize) {
    let info = DfukidashiInfo::at(this);
    if info.unk_239() == 0 {
        return;
    }
    platform::call1(0x8016_3850, info.layout().addr);
}

// ---------------------------------------------------------------------------
// 0x800B19C0
// ---------------------------------------------------------------------------

/// Tracks the global fukidashi owner id and notifies the pane when it changes.
///
/// Compares the word found through `r13-0x5730` with `+0x1F0`; on a change it
/// stores the new id, mirrors `id != 0` into the course-manager byte `+0x3D9`
/// and sends the new id to pane `+0x218` through `0x800C9A60`.
///
/// # Original
/// - Ghidra: `FUN_800b19c0` at `0x800B19C0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b19c0_FUN_800b19c0.c`
/// - observed: the `+0x1F0` compare, the `0x3D9` byte write and the
///   `FUN_800c9a60(*(param_1 + 0x218), uVar1, 0, 0x5a, 0)` call.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes `+0x1F0`, the course-manager `+0x3D9` byte and drives the text pane.
///
/// # Safety
/// The `r13-0x5730` chain and `+0x218` must be live objects.
///
/// # Confidence
/// medium - the chain and the pane role are inferred from the sole writer of
/// `+0x1F0` and the course-manager byte.
pub unsafe fn dfukidashi_info_controller_connect_check(this: usize) {
    let info = DfukidashiInfo::at(this);
    let link = read_u32(W45_G_FUKIDASHI_GLOBAL) as usize;
    let link_fields = UirDfukidashiInfoLink::at(link);
    let owner = link_fields.unk_4() as usize;
    let source = read_i32(owner + 8);
    if source != (info.unk_1f0() as i32) {
        info.set_unk_1f0(source as u32);
        let frame = call0_ret(0x800C_DC60);
        let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
        let manager_fields = UirDfukidashiInfoManager::at(manager);
        manager_fields.set_unk_3d9((source != 0) as u8);
        platform::call5(0x800C_9A60, info.unk_218(), frame, 0, 0x5a, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x800B1A50
// ---------------------------------------------------------------------------

/// Writes the balloon's collision/motion triple from a two-level index table.
///
/// The table address is `base + row * 0x1C + column * 4`; the produced x/y
/// offsets go to `+0x1DC`/`+0x1E0` and `+0x1E4` is reset to zero.
///
/// # Original
/// - Ghidra: `FUN_800b1a50` at `0x800B1A50` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1a50_FUN_800b1a50.c`
/// - observed: `iVar2 = param_3 * 4 + param_2 * 0x1c;` and the two table reads
///   from `DAT_802f09c0` / `DAT_802f0a30`.
///
/// # Arguments
/// - `this`: fukidashi object.
/// - `row`: outer table index (`param_2`).
/// - `column`: inner table index (`param_3`).
///
/// # Side effects
/// Writes `+0x1DC`, `+0x1E0` and `+0x1E4`.
///
/// # Safety
/// The table index must stay inside the shipped 0x1C-byte rows.
///
/// # Confidence
/// high - the two loads and three stores are literal.
pub unsafe fn dfukidashi_info_set_pos_offset(this: usize, row: i32, column: i32) {
    let info = DfukidashiInfo::at(this);
    info.set_unk_1e4(f32::from_bits(read_u32(W45_SDA2_ZERO)));
    let offset = column.wrapping_mul(4).wrapping_add(row.wrapping_mul(0x1c)) as usize;
    info.set_unk_1dc(f32::from_bits(read_u32(0x802F_09C0 + offset)));
    info.set_unk_1e0(f32::from_bits(read_u32(0x802F_0A30 + offset)));
}

// ---------------------------------------------------------------------------
// 0x800B1A90
// ---------------------------------------------------------------------------

/// Positions the balloon over its current subject.
///
/// Resolves the subject actor from `+0x21C` via `0x8005F900`, asks
/// `0x8012DBE0` for a higher-priority actor, copies the actor position (or the
/// override vector at `+0x1D8`) and adds the `+0x1DC..+0x1E4` offsets. The
/// resulting vector is transformed by `0x800B33D0` and written into the text
/// pane at `+0x2C..+0x34` (y = `+0x30`, z = `+0x34`).
///
/// # Original
/// - Ghidra: `FUN_800b1a90` at `0x800B1A90` (320 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1a90_FUN_800b1a90.c`
/// - observed: the `0x8005f900` lookup, the `0x8012dbe0` fallback, the three
///   float adds and the `FUN_800b33d0(&local_24)` transform.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes the text pane translation and the `+0x1D8`-selected source position.
///
/// # Safety
/// The subject lookup must succeed and `this+0x1D8` must be either null or a
/// three-float vector.
///
/// # Confidence
/// medium - the actor fields `+0xAC..+0xB4`, `+0x1090`, `+0x14D4` and the
/// transform callee are inferred from the sibling code.
pub unsafe fn dfukidashi_info_position_set(this: usize) {
    let info = DfukidashiInfo::at(this);
    let subject = platform::call1(0x8005_F900, info.unk_21c()) as usize;
    let subject_view = DfukidashiSubject::at(subject);
    if subject == 0 {
        return;
    }
    // observed: `subject` (0x8005F900's result) is still in r3 for 0x8012DBE0.
    let other = platform::call1(0x8012_DBE0, subject as u32) as usize;
    let subject_view_2 = DfukidashiSubject::at(other);
    let mut position = crate::platform::GuestLocal::new( [0.0_f32;
 3]);
    if other == 0 {
        dfukidashi_info_set_pos_offset(
            this,
            subject_view.unk_14d4() as i32,
            subject_view.unk_1090() as i32,
        );
        let override_pos = info.unk_1d8() as usize;
        let override_view = DfukidashiOverride::at(override_pos);
        if override_pos == 0 {
            position[2] = subject_view.unk_b4();
            position[1] = subject_view.unk_b0();
            position[0] = subject_view.unk_ac();
        } else {
            position[2] = override_view.unk_8();
            position[1] = override_view.unk_4();
            position[0] = DfukidashiOverride::at(override_pos).unk_0();
        }
    } else {
        dfukidashi_info_set_pos_offset(
            this,
            subject_view_2.unk_14d4() as i32,
            subject_view_2.unk_1090() as i32,
        );
        position[2] = subject_view_2.unk_b4();
        position[1] = subject_view_2.unk_b0();
        position[0] = subject_view_2.unk_ac();
    }
    position[0] += info.unk_1dc();
    position[1] += info.unk_1e0();
    position[2] += info.unk_1e4();
    platform::call1(0x800B_33D0, position.as_mut_ptr() as u32);
    let pane = info.unk_1f4() as usize;
    LytPane::at(pane as usize).translate().set_x(position[0]);
    LytPane::at(pane as usize).translate().set_y(position[1]);
    LytPane::at(pane as usize).translate().set_z(f32::from_bits(read_u32(W45_SDA2_ZERO)));
}

// ---------------------------------------------------------------------------
// 0x800B1BD0
// ---------------------------------------------------------------------------

/// Refreshes the balloon's four text-colour panes.
///
/// Lazily fills the three `RGBA8` tables at `0x80358918` / `0x80358928` /
/// `0x80358938`, selects a colour row from the character id through
/// `0x80354E60` (row 0 when kind `8` and `r13-0x569E` is clear), and pushes two
/// colours into each of the four panes at `+0x1FC..+0x208`. It finishes by
/// copying the third table's bytes into the text pane's `+0x18..+0x1E`
/// halfwords.
///
/// # Original
/// - Ghidra: `FUN_800b1bd0` at `0x800B1BD0` (724 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1bd0_FUN_800b1bd0.c`
/// - Removed: the modelled `0x802DCD6C`/`0x802DCDB8` calls. They are the
///   `_savegpr_25`/`_restgpr_25` compiler helpers (register spill/restore
///   only) at `0x800B1BE0`/`0x800B1E90`; the balloon is the incoming `r3`.
/// - observed: the three guarded colour-table initialisers, the
///   `DAT_80354e60` row lookup, the four-iteration `+0x1FC` loop and the
///   `0x80358938 + iVar4` byte reads.
///
/// # Arguments
/// - `param_1`: balloon object (`r3`).
///
/// # Side effects
/// Writes three global colour tables, all four pane colour slots and the text
/// pane's four channel halfwords.
///
/// # Safety
/// `param_1` must be a live balloon and the pane vtables must expose a
/// callable `+0x28` colour setter and `+0x68` text-pane getter.
///
/// # Confidence
/// medium - the byte tables and stores are literal; the pane getter call prints
/// no operands and the `+0x18..+0x1E` halfwords are inferred channel order.
pub unsafe fn dfukidashi_info_color_set(param_1: usize) {
    let balloon = param_1;
    let balloon_view = DfukidashiBalloon::at(balloon);
    if read_u8(W45_G_COLOR_FLAG_0) == 0 {
        write_u32(W45_COLOR_TABLE_0, 0xFAE6_E6FF);
        W45ColorTable0Data::at(W45_COLOR_TABLE_0).set_unk_4(0xF0FF_F0FF);
        W45ColorTable0Data::at(W45_COLOR_TABLE_0).set_unk_8(0xF0FA_FAFF);
        W45ColorTable0Data::at(W45_COLOR_TABLE_0).set_unk_c(0xFAFA_E6FF);
        write_u8(W45_G_COLOR_FLAG_0, 1);
    }
    if read_u8(W45_G_COLOR_FLAG_1) == 0 {
        write_u32(W45_COLOR_TABLE_1, 0xF06E_6EFF);
        W45ColorTable1Data::at(W45_COLOR_TABLE_1).set_unk_4(0x64C8_64FF);
        W45ColorTable1Data::at(W45_COLOR_TABLE_1).set_unk_8(0x648C_DCFF);
        W45ColorTable1Data::at(W45_COLOR_TABLE_1).set_unk_c(0xFFDC_50FF);
        write_u8(W45_G_COLOR_FLAG_1, 1);
    }
    let mut row = read_u32(W45_COLOR_INDEX + (balloon_view.unk_21c() as usize) * 4) as i32;
    if balloon_view.unk_220() == 8 && read_u8(W45_G_COLOR_SUPPRESS) == 0 {
        row = 0;
    }
    let offset = row.wrapping_mul(4) as usize;
    let primary = read_u32(W45_COLOR_TABLE_0 + offset);
    let outline = read_u32(W45_COLOR_TABLE_1 + offset);
    let mut index = 0usize;
    while index < 4 {
        let pane = DfukidashiInfoRow4::at(balloon + index * 4).unk_1fc() as usize;
        let vtable = DfukidashiPane::at(pane).unk_0() as usize;
        let setter = read_u32(vtable + 0x28) as usize;
        let mut slot0 = crate::platform::GuestLocal::new( primary);
        platform::call3(setter, pane as u32, 0, (slot0.as_mut_ptr() as *mut u32) as u32);
        let mut slot1 = crate::platform::GuestLocal::new( primary);
        platform::call3(setter, pane as u32, 1, (slot1.as_mut_ptr() as *mut u32) as u32);
        let mut slot2 = crate::platform::GuestLocal::new( outline);
        platform::call3(setter, pane as u32, 2, (slot2.as_mut_ptr() as *mut u32) as u32);
        let mut slot3 = crate::platform::GuestLocal::new( outline);
        platform::call3(setter, pane as u32, 3, (slot3.as_mut_ptr() as *mut u32) as u32);
        index += 1;
    }
    if read_u8(W45_G_COLOR_FLAG_2) == 0 {
        write_u32(W45_COLOR_TABLE_2, 0xFFB4_B4FF);
        W45ColorTable2Data::at(W45_COLOR_TABLE_2).set_unk_4(0x64FF_64FF);
        W45ColorTable2Data::at(W45_COLOR_TABLE_2).set_unk_8(0x8CFA_FFFF);
        W45ColorTable2Data::at(W45_COLOR_TABLE_2).set_unk_c(0xFFF0_6EFF);
        write_u8(W45_G_COLOR_FLAG_2, 1);
    }
    // observed: a virtual call on the `+0x20C` holder, which stays in r3.
    let holder = balloon_view.unk_20c() as usize;
    let vtable = read_u32(holder) as usize;
    let getter = read_u32(vtable + 0x68) as usize;
    let pane = platform::call1(getter, holder as u32) as usize;
    let pane_view = DfukidashiPane::at(pane);
    let colour = W45_COLOR_TABLE_2 + offset;
    let colour_fields = UirDfukidashiInfoColour::at(colour);
    pane_view.set_unk_18(colour_fields.unk_0() as u16);
    pane_view.set_unk_1a(colour_fields.unk_1() as u16);
    pane_view.set_unk_1c(colour_fields.unk_2() as u16);
    pane_view.set_unk_1e(colour_fields.unk_3() as u16);
}

// ---------------------------------------------------------------------------
// 0x800B1EB0
// ---------------------------------------------------------------------------

/// Computes the balloon's alpha/scale animation values.
///
/// When the motion query `0x801DD1D0` returns zero, the balloon's `+0x1E8` and
/// `+0x1EC` are copied and the x value is scaled from the `u16` at
/// `[[r13-0x5200]]+6` using the `0x43300000` `f64` conversion trick. The
/// results go to `+0x94..+0xA0` and the query result selects the `+0xA4` byte.
///
/// # Original
/// - Ghidra: `FUN_800b1eb0` at `0x800B1EB0` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1eb0_FUN_800b1eb0.c`
/// - observed: `CONCAT44(0x43300000,(uint)*(ushort *)(**(int **)(unaff_r13 +
///   -0x5200) + 6))` minus `DAT_...6b30`, then `DAT_...6b38 * (...)`, and the
///   five stores at `+0x94..+0xA4`.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes `+0x94` (zero), `+0x98..+0xA0` (computed values) and `+0xA4`.
///
/// # Safety
/// The `r13-0x5200` chain must be readable and the `u16` at `+6` must be the
/// intended motion value.
///
/// # Confidence
/// medium - the integer-to-float sequence is literal; the `+0x94..+0xA4` roles
/// are inferred from the stores.
pub unsafe fn dfukidashi_info_scissor_mask_set(this: usize) {
    let info = DfukidashiInfo::at(this);
    let zero = read_f32(W45_SDA2_ZERO);
    let moving = call0_ret(0x801D_D1D0) as u8;
    let mut x = zero;
    let mut y = zero;
    let mut z = zero;
    if moving == 0 {
        z = info.unk_1ec();
        y = info.unk_1e8();
        // observed: `**(int **)(r13-0x5200)` is two loads, then the u16 at +6.
        let motion_owner = read_u32(W45_G_MOTION_STATE) as usize;
        let motion_state = read_u32(motion_owner) as usize;
        let motion_state_fields = UirDfukidashiInfoMotionState::at(motion_state);
        let raw = f64::from_bits(0x4330_0000_0000_0000 | motion_state_fields.unk_6() as u64);
        let value = (raw - read_f64(W45_SDA2_2P52)) as f32;
        x = read_f32(W45_SDA2_MOTION_SCALE) * (value - info.unk_1ec());
    }
    write_f32(this + DfukidashiInfo::OFFSET_LAYOUT + 0x90, zero);
    write_f32(this + DfukidashiInfo::OFFSET_LAYOUT + 0x94, x);
    write_f32(this + DfukidashiInfo::OFFSET_LAYOUT + 0x98, y);
    write_f32(this + DfukidashiInfo::OFFSET_LAYOUT + 0x9C, z);
    write_u8(this + DfukidashiInfo::OFFSET_LAYOUT + 0xA0, (moving == 0) as u8);
}

// ---------------------------------------------------------------------------
// 0x800B1F80
// ---------------------------------------------------------------------------

/// Stops both balloon animation channels and clears the timer.
///
/// # Original
/// - Ghidra: `FUN_800b1f80` at `0x800B1F80` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1f80_FUN_800b1f80.c`
/// - observed: `FUN_800c9500(param_1 + 4);` then `+0x224 = 0` and
///   `FUN_800c93d0(param_1 + 4,0,0);`
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Safety
/// `this+4` must be a live layout wrapper.
///
/// # Confidence
/// high - three literal operations.
pub unsafe fn dfukidashi_info_initialize_state_start_wait(this: usize) {
    let info = DfukidashiInfo::at(this);
    platform::call1(0x800C_9500, info.layout().addr);
    info.set_unk_224(0);
    platform::call3(0x800C_93D0, info.layout().addr, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x800B1FD0
// ---------------------------------------------------------------------------

/// `StartWait` state of the speech bubble: refreshes the colour panes, then
/// changes to the next state.
///
/// # Original
/// - Ghidra: `FUN_800b1fd0` at `0x800B1FD0` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b1fd0_FUN_800b1fd0.c`
/// - observed: `FUN_800b1bd0();` and the `+0x19C` slot `+0x18` call with
///   `&DAT_80358998`.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Rewrites the balloon colours and changes the state.
///
/// # Safety
/// `this+0x19C` must hold a live state interface.
///
/// # Confidence
/// high - the two calls and the descriptor address are literal.
pub unsafe fn dfukidashi_info_execute_state_start_wait(this: usize) {
    let info = DfukidashiInfo::at(this);
    crate::platform::in_frame(0x800B_1BD0, || dfukidashi_info_color_set(this));
    let state = info.state_mgr_addr() as usize;
    let vtable = read_u32(state) as usize;
    let slot = read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
    platform::call2(slot, state as u32, W45_STATE_ON_STAGE as u32);
}

// ---------------------------------------------------------------------------
// 0x800B2070
// ---------------------------------------------------------------------------

/// Shows or hides the balloon's secondary pane for the current kind.
///
/// Saves the `+0x210` object's x/y/z, forces the root pane's `+0xBB` bit 0 on,
/// and then selects "visible" for kinds `3..8` and `0x13..0x15`, "hidden" for
/// `0..2` and `9..0x12`, and leaves the value untouched for negative kinds and
/// kinds above `0x15`. The x word is replaced by the `-0x6B28` or `-0x6B3C`
/// small-data float and the triple is stored back.
///
/// # Original
/// - Ghidra: `FUN_800b2070` at `0x800B2070` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2070_FUN_800b2070.c`
/// - observed: the `+0x220` range tests, the `+0xBB` bit updates, the two
///   `FUN_800c92f0` calls and the restored `+0x210` triple.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes the `+0x214` pane visibility and the `+0x210` object's `+0x2C` word;
/// then calls [`dfukidashi_info_scissor_mask_set`].
///
/// # Safety
/// `+0x210`, `+0x214` and `+0x1F4` must hold live panes/objects.
///
/// # Confidence
/// medium - the control flow is literal; the `+0x210` triple is inferred as a
/// translation vector.
pub unsafe fn dfukidashi_info_initialize_state_on_stage_start(this: usize) {
    let info = DfukidashiInfo::at(this);
    let target = info.unk_210() as usize;
    let z = LytPane::at(target as usize).translate().z().to_bits();
    let y = LytPane::at(target as usize).translate().y().to_bits();
    let mut x = LytPane::at(target as usize).translate().x().to_bits();
    let root = info.unk_1f4() as usize;
    LytPane::at(root as usize).set_flags_bb((LytPane::at(root as usize).flags_bb() & 0xfe) | 1);
    let kind = info.unk_220() as i32;
    // observed 0x800B20B4..0x800B20F0: visible = kind 3..8, and kind 0x11..0x12
    // (17..18); hidden = 0..2, 9..16, 19..21; the rest is left untouched.
    if (kind >= 3 && kind <= 8) || (kind >= 0x11 && kind <= 0x12) {
        let pane = info.unk_214() as usize;
        LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xfe) | 1);
        platform::call3(0x800C_92F0, info.layout().addr, 1, 0);
        x = read_u32(W45_SDA2_VISIBLE_X);
    } else if kind >= 0 && kind <= 0x15 {
        let pane = info.unk_214() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xfe);
        platform::call3(0x800C_92F0, info.layout().addr, 0, 0);
        x = read_u32(W45_SDA2_ZERO);
    }
    let target = info.unk_210() as usize;
    LytPane::at(target as usize).translate().set_x(f32::from_bits(x));
    LytPane::at(target as usize).translate().set_y(f32::from_bits(y));
    LytPane::at(target as usize).translate().set_z(f32::from_bits(z));
    crate::platform::in_frame(0x800B_1EB0, || dfukidashi_info_scissor_mask_set(this));
}

// ---------------------------------------------------------------------------
// 0x800B2180
// ---------------------------------------------------------------------------

/// Sends the `Move` state event when the balloon animation has finished.
///
/// # Original
/// - Ghidra: `FUN_800b2180` at `0x800B2180` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2180_FUN_800b2180.c`
/// - observed: `FUN_800c9610(param_1 + 4,0xffffffff)` then the `+0x19C` slot
///   `+0x18` call with `&DAT_803589d8`.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Safety
/// `this+4` must be a live layout wrapper.
///
/// # Confidence
/// high - one query, one call.
pub unsafe fn dfukidashi_info_execute_state_on_stage_start(this: usize) {
    let info = DfukidashiInfo::at(this);
    if platform::call2(0x800C_9610, info.layout().addr, 0xffff_ffff) == 0 {
        let state = info.state_mgr_addr() as usize;
        let vtable = read_u32(state) as usize;
        let slot = read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        platform::call2(slot, state as u32, W45_STATE_MOVE as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800B2230
// ---------------------------------------------------------------------------

/// Advances the balloon timer and sends the exit event when it reaches zero.
///
/// The `+0x224` timer advances by `+0x234` until a forced value at `+0x230`
/// wins; the `+0x23A` flag resets it. For kind `1`, when both stage-slot bytes
/// are clear, a negative forced value leaves the timer alone. Reaching zero
/// marks the course-manager byte `+0xB56` and sends `StateID_Exit`.
///
/// # Original
/// - Ghidra: `FUN_800b2230` at `0x800B2230` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2230_FUN_800b2230.c`
/// - observed: the `+0x224`/`+0x230`/`+0x234`/`+0x23A` sequence, the
///   `FUN_800b2350`/`FUN_800b2360` pair and the `+0xB56` byte write.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes the timer fields and possibly the course-manager byte; queues the
/// exit event.
///
/// # Safety
/// The course manager (`r13-0x5704`) and the state interface must be live.
///
/// # Confidence
/// high - every branch and store is literal.
pub unsafe fn dfukidashi_info_execute_state_move(this: usize) {
    let info = DfukidashiInfo::at(this);
    let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
    if (info.unk_224() as i32) != 0 {
        let timer = (info.unk_224() as i32).wrapping_add(info.unk_234() as i32);
        info.set_unk_224(timer as u32);
    }
    if (info.unk_230() as i32) >= 0 {
        info.set_unk_224(info.unk_230());
        info.set_unk_234(0xffff_ffff);
    }
    if info.unk_23a() != 0 {
        info.set_unk_224(0);
    }
    if (info.unk_220() as i32) == 1 && info_get_world_no() == 0 && info_get_course_no() == 0 {
        if (info.unk_230() as i32) < 0 {
            return;
        }
        info.set_unk_224(0);
    }
    if (info.unk_230() as i32) >= 0 {
        info.set_unk_230(0xffff_ffff);
    }
    if (info.unk_224() as i32) == 0 {
        if (info.unk_220() as i32) == 1 && info.unk_23a() == 0 {
            let id = (info.unk_21c() as i32) as usize;
            write_u8(manager + id + 0xb56, 1);
        }
        let state = info.state_mgr_addr() as usize;
        let vtable = read_u32(state) as usize;
        let slot = read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        platform::call2(slot, state as u32, W45_STATE_EXIT as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800B2370
// ---------------------------------------------------------------------------

/// Marks the balloon's course-manager visibility cells for the current id.
///
/// When `+0x23A` is set and either stage-slot byte is non-zero, it sets the
/// cell at `manager + id*0x16 + kind + 0xAFE`. Kind `8` additionally sets the
/// `+0xB06` byte and the three cells `+0x16`, `+0x2C`, `+0x42` past that base,
/// then clears `+0x23A`.
///
/// # Original
/// - Ghidra: `FUN_800b2370` at `0x800B2370` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2370_FUN_800b2370.c`
/// - observed: the `0x80315B9C` / `0x80315B9D` test, the `id*0x16 + kind +
///   0xAFE` write and the kind-`8` block.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Side effects
/// Writes up to five course-manager bytes and clears `+0x23A`.
///
/// # Safety
/// The course manager must be live and `id`/`kind` must be in table range.
///
/// # Confidence
/// high - all offsets are literal; the table is inferred to be the balloon's
/// per-character visibility grid.
pub unsafe fn dfukidashi_info_finalize_state_move(this: usize) {
    let info = DfukidashiInfo::at(this);
    platform::call2(0x800C_9490, info.layout().addr, info.unk_22c());
    if info.unk_23a() != 0 {
        let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
        let manager_fields = UirDfukidashiInfoManager::at(manager);
        let id = (info.unk_21c() as i32) as usize;
        let kind = (info.unk_220() as i32) as usize;
        if read_u8(STAGE_SLOT_ID) != 0 || read_u8(STAGE_SLOT_MODE) != 0 {
            write_u8(manager + id * 0x16 + kind + 0xafe, 1);
        }
        if (info.unk_220() as i32) == 8 {
            let base = manager + 0xafe;
            manager_fields.set_unk_b06(1);
            write_u8(base + kind + 0x16, 1);
            write_u8(base + kind + 0x2c, 1);
            write_u8(base + kind + 0x42, 1);
        }
        info.set_unk_23a(0);
    }
}

// ---------------------------------------------------------------------------
// 0x800B2450
// ---------------------------------------------------------------------------

/// Clears the override position and sends `StartWait` when the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_800b2450` at `0x800B2450` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2450_FUN_800b2450.c`
/// - observed: the `0x800C9610` query, the `+0x1D8` clear and the `+0x19C`
///   slot `+0x18` call with `&DAT_80358958`.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Safety
/// `this+4` and `this+0x19C` must be live objects.
///
/// # Confidence
/// high - literal.
pub unsafe fn dfukidashi_info_execute_state_exit(this: usize) {
    let info = DfukidashiInfo::at(this);
    if platform::call2(0x800C_9610, info.layout().addr, 0xffff_ffff) == 0 {
        info.set_unk_1d8(0);
        let state = info.state_mgr_addr() as usize;
        let vtable = read_u32(state) as usize;
        let slot = read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        platform::call2(slot, state as u32, W45_STATE_START as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800B24B0
// ---------------------------------------------------------------------------

/// Clears the balloon's stage visibility cell and stops it.
///
/// The cell is cleared when both stage-slot bytes are zero, or when no forced
/// timer is pending; the timer step and the `+0x239` flag are cleared, the
/// layout is stopped and the root pane loses its visible bit.
///
/// # Original
/// - Ghidra: `FUN_800b24b0` at `0x800B24B0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b24b0_FUN_800b24b0.c`
/// - observed: the `FUN_800b2350`/`FUN_800b2360` test, the `+0xB56` clear,
///   `+0x234 = 0`, `+0x239 = 0`, `0x800C9500` and the `+0xBB` bit clear.
///
/// # Arguments
/// - `this`: fukidashi object.
///
/// # Safety
/// The course manager and the layout wrapper must be live.
///
/// # Confidence
/// high - every store and call is literal.
pub unsafe fn dfukidashi_info_finalize_state_exit(this: usize) {
    let info = DfukidashiInfo::at(this);
    let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
    let id = (info.unk_21c() as i32) as usize;
    if info_get_world_no() == 0 && info_get_course_no() == 0 {
        write_u8(manager + id + 0xb56, 0);
    } else if (info.unk_230() as i32) >= 0 {
        write_u8(manager + id + 0xb56, 0);
    }
    info.set_unk_234(0);
    info.set_unk_239(0);
    platform::call1(0x800C_9500, info.layout().addr);
    let root = info.unk_1f4() as usize;
    LytPane::at(root as usize).set_flags_bb(LytPane::at(root as usize).flags_bb() & 0xfe);
}

// ---------------------------------------------------------------------------
// 0x800B2890
// ---------------------------------------------------------------------------

/// Forwards a two-argument value pair to the shared dispatcher `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_800b2890` at `0x800B2890` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2890_FUN_800b2890.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: value passed as the third dispatcher argument.
/// - `second`: value used for both the first and second arguments.
///
/// # Safety
/// `0x802DCBFC` must accept this three-word call shape.
///
/// # Confidence
/// high - the argument duplication is literal.
pub unsafe fn s_f_state_id_execute_state_800b2890(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x800B28C0
// ---------------------------------------------------------------------------

/// Second copy of the `0x802DCBFC` forwarding wrapper at `0x800B2890`.
///
/// # Original
/// - Ghidra: `FUN_800b28c0` at `0x800B28C0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b28c0_FUN_800b28c0.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: value passed as the third dispatcher argument.
/// - `second`: value used for both the first and second arguments.
///
/// # Safety
/// Same as [`s_f_state_id_execute_state_800b2890`].
///
/// # Confidence
/// high - literal duplicate.
pub unsafe fn s_f_state_id_initialize_state_800b28c0(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

// ---------------------------------------------------------------------------
// 0x800B2C30
// ---------------------------------------------------------------------------

/// Releases the embedded `+0` value object and optionally frees `this`.
///
/// This is the destroy helper registered for every `dfukidashiInfo_c` state
/// record by [`sinit_d_fukidashi_info_cpp`].
///
/// # Original
/// - Ghidra: `FUN_800b2c30` at `0x800B2C30` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2c30_FUN_800b2c30.c`
/// - observed: `FUN_8015f800(param_1,0);` then a guarded
///   `FUN_802b9280(param_1)`.
///
/// # Arguments
/// - `this`: state record to release.
/// - `release`: release depth; only a positive value frees.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a registered state record; a positive `release` frees it.
///
/// # Confidence
/// high - both calls and their arguments are literal.
pub unsafe fn s_f_state_id_dt(this: usize, release: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if release > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B19B0
// ---------------------------------------------------------------------------

/// Runs the `0x800C9930` destructor on the `+0x04` sub-object.
///
/// # Original
/// - Ghidra: `FUN_800b19b0` at `0x800B19B0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b19b0_FUN_800b19b0.c`
/// - observed: `FUN_800c9930(param_1 + 4);`.
///
/// # Arguments
/// - `this`: owner of the sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One destructor call on `this+0x04`.
///
/// # Safety
/// `this+0x04` must be a live `0x800C9930` object.
///
/// # Confidence
/// high - the single call and its argument are literal.
pub unsafe fn dfukidashi_info_do_delete(this: usize) -> u32 {
    platform::call1(0x800C_9930, (this + 4) as u32)
}
