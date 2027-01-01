//! `daWmIbara_c`: the World 5 bramble (`CS_W5_Ibara` model), 10 functions.
//!
//! Start at [`da_wm_ibara_create_model`] (it loads the model and its clips). The fields are
//! typed by the [`DaWmIbara`] view of guest memory
//! (`layouts/worldmap/daWmIbara_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecBindEffectInstances807900b0Record;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmIntCell;
use crate::game::layouts::{DBaseActor, DInfo, DWmDemoActor, DaWmIbara, Rec80790280ClipObject};
use super::engine::*;

/// Data table at `0x8081_A938`, indexed by `da_wm_ibara_create_model`.
const TBL_8081A938: usize = 0x8081_A938;

/// Data table at `0x8081_ABA0`, indexed by `cache_ibara_node_ids_807901e0`.
const TBL_8081ABA0: usize = 0x8081_ABA0;

/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_A950;
/// `"CS_W5_Ibara"`
const STR_CS_W5_IBARA: usize = 0x8081_A968;


/// Constructs the course-tree node's resource, transform and interface members.
///
/// Chains the base constructor `0x800F5FD0`, writes the `-1` id at `+0x184`,
/// installs the `0x8081ABF8` vtable at `+0x60`, initialises the four member
/// blocks at `+0x188`, `+0x1A4`, `+0x1B0` and `+0x1F4`, and finally installs
/// the two `0x807E3E98`/`0x80329578` interface vtables around the `+0x1E8`
/// group.
///
/// # Original
/// - Ghidra: `FUN_8078f500` at `0x8078F5_00` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f500_FUN_8078f500.c`
///
/// # Arguments
/// * `this` - storage for the whole node object.
///
/// # Returns
/// `this`, as the constructor convention requires.
///
/// # Side effects
/// Initialises every member block listed above and overwrites `+0x1E8` twice.
///
/// # Safety
/// `this` must point to a writable object of at least `0x214` bytes.
///
/// # Confidence
/// high - the two `addi`-built vtable addresses decode to `0x807E3E98`,
/// `0x803295D8` and `0x80329578`, and every store is literal.
pub unsafe fn da_wm_ibara_ctor(this: usize) -> usize {
    let ibara = DaWmIbara::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    ibara.set_unk_184(-1);
    platform::write_u32(this + DaWmIbara::OFFSET_VPTR, crate::platform::rel(0x8081_ABF8));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x188);
    abi_call1!(SMDL_CT, this + 0x1A4);
    abi_call1!(FANM_CT, this + 0x1B0);
    ibara.set_unk_1ec(0);
    ibara.set_unk_1b0(crate::platform::rel(0x807E_3E98));
    ibara.set_unk_1e8(0x8032_95D8);
    ibara.set_unk_1f0(0);
    abi_call1!(M_ALLOCATOR_CT, this + 0x1F4);
    ibara.set_unk_210(0);
    ibara.set_unk_1e8(0x8032_9578);
    this
}


// ---------------------------------------------------------------------------
// Scene effect tables and the shared animation pair (0x807900B0..0x80794590)
// ---------------------------------------------------------------------------

/// Binds one effect instance per named entry of the active record.
///
/// Reads the `0x44`-byte record selected by the actor's `+0x214` index and
/// walks its name-pointer table at `0x8081AA40`. For every entry that does not
/// match the marker string at `0x8081AB94` it creates effect `0x2D` on the
/// `+0x1A4` layout and stores the handle in the `+0x21C` array.
///
/// # Original
/// - Ghidra: `FUN_807900b0` at `0x807900B0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807900b0_FUN_807900b0.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `mr r24,r3` is the incoming actor.
///
/// # Arguments
/// * `this` - the actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to `0x11` handles to `+0x21C..+0x25C` and creates layout
/// animations through `0x80103410`.
///
/// # Safety
/// The actor, its `+0x1A4` layout and the effect manager `0x8042A26C` must be
/// live.
///
/// # Confidence
/// medium - the bound, stride and stores are literal; the record index at
/// `+0x214` and the marker string are named only by address.
pub unsafe fn bind_effect_instances_807900b0(this: usize) {
    let ibara = DaWmIbara::at(this);
    let mut slot = 0usize;
    while slot < 0x11 {
        // 0x807900E4: the record index is loaded again for every entry.
        let record = crate::platform::rel(0x8081_AA40) + ibara.unk_214() as usize * 0x44;
        let name = RecBindEffectInstances807900b0Record::at(record).unk_0(slot);
        // observed: 0x802E1AB4 returns 0 when `name` matches 0x8081AB94 and
        // the loop then stops before creating that entry's effect.
        if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8081_AB94u32)) == 0 {
            break;
        }
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            0x2D,
            this + 0x1A4,
            name,
            0,
            0
        );
        WmWordCell::at(this + DaWmIbara::OFFSET_UNK_21C + slot * 4).set_value(handle);
        slot += 1;
    }
}

/// Releases every live handle of the `+0x21C` effect array.
///
/// # Original
/// - Ghidra: `FUN_80790160` at `0x80790160` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80790160_FUN_80790160.c`
///
/// # Arguments
/// * `this` - actor that owns the `0x11` handles.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every non-negative handle calls `0x801034E0` and stores `-1`.
///
/// # Safety
/// `this` must be live and the effect manager `0x8042A26C` initialised.
///
/// # Confidence
/// high - the signed guard, the call and both stores are literal.
pub unsafe fn release_effect_handles_80790160(this: usize) {
    let mut slot = 0usize;
    while slot < 0x11 {
        if WmIntCell::at(this + DaWmIbara::OFFSET_UNK_21C + slot * 4).value() >= 0 {
            abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), WmWordCell::at(this + DaWmIbara::OFFSET_UNK_21C + slot * 4).value());
            WmWordCell::at(this + DaWmIbara::OFFSET_UNK_21C + slot * 4).set_value(0xFFFF_FFFF);
        }
        slot += 1;
    }
}

/// Creates one effect instance per entry of the `0x15`-entry name table.
///
/// Entries whose name matches the marker string at `0x8081AB94` get `-1`;
/// every other entry asks `0x80164F00` for a handle built from the `+0x1A4`
/// layout and stores it in the `+0x260` array.
///
/// # Original
/// - Ghidra: `FUN_807901e0` at `0x807901E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807901e0_FUN_807901e0.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` is the incoming actor.
///
/// # Arguments
/// * `this` - the actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x15` words to `+0x260..+0x2B0`, creates layout animations through
/// `0x80164F00`.
///
/// # Safety
/// The actor and its `+0x1A4` layout must be live.
///
/// # Confidence
/// medium - the table address, count and both stores are literal; the marker
/// string role is inferred from the `-1` branch.
pub unsafe fn cache_ibara_node_ids_807901e0(this: usize) {
    let mut slot = 0usize;
    while slot < 0x15 {
        let name = platform::read_u32(crate::platform::rel(TBL_8081ABA0) + slot * 4);
        if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8081_AB94u32)) == 0 {
            WmWordCell::at(this + DaWmIbara::OFFSET_UNK_260 + slot * 4).set_value(0xFFFF_FFFF);
        } else {
            let mut request = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, this + 0x1A4)]);
            let handle = abi_call2!(M3D_GET_NODE_ID, request.as_mut_ptr() as u32, name);
            WmWordCell::at(this + DaWmIbara::OFFSET_UNK_260 + slot * 4).set_value(handle);
        }
        slot += 1;
    }
}

/// Maps the current pad's controller class onto the `CS_W5` pointer mode.
///
/// The cut-scene `CS_W5` (world-5 "Ibara") input-mode mapper. It reads the pad
/// manager at `0x80429F7C`, builds the slot's controller name through
/// `0x800F9370`, asks `0x800F9840` for its class, and then writes the pointer
/// mode into the two per-slot arrays `+0x320`/`+0x348` through
/// `0x800BBC50`/`0x800BBC60`. Classes `4`, `5` and `7` pass the mode through
/// unchanged; the remainder depends on the controller name (`"W502"`/`"W5G0"`,
/// `"W503"`/`"W505"`) and the pad sub-type at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_8078fc80` at `0x8078FC80` (680 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078fc80_FUN_8078fc80.c`
///
/// # Arguments
/// * `_this` - unused; the body works entirely on the pad manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the current slot's mode words in the pad manager and compares the
/// 0x28-byte stack name buffer against four literals.
///
/// # Safety
/// The pad manager at `0x80429F7C` must be initialised; `0x800F9370` writes
/// into the 0x28-byte stack buffer provided here.
///
/// # Confidence
/// high - the four literals, the class gate, both sub-type ladders and every
/// mode value are literal in the words at `0x8078FC80..0x8078FF24`.
pub unsafe fn advance_course_ibara_state_8078fc80(_this: usize) {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(manager);
    let slot = call0_ret(crate::platform::rel(0x8077_14F0)) & 0xFF;
    let player = info.unk_54() & 0xFF;
    let class = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, player);
    let sub_type = info.unk_60();
    let mode = abi_call2!(D_INFO_GET_IBARA_NOW, manager, slot);
    let mut name = crate::platform::GuestLocal::new( [0u8; 0x28]);
    abi_call3!(
        D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO,
        slot,
        player,
        (name.as_mut_ptr() as *mut [u8; 0x28]) as usize
    );

    // Classes 4/5 and class 7 each pass the mode through unchanged; the binary
    // uses two separate arms (`0x8078FCE4` and `0x8078FCF0`) with the same body.
    if class.wrapping_sub(4) <= 1 {
        abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, mode);
        return;
    }
    if class == 7 {
        abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, mode);
        return;
    }

    let name_ptr = (name.as_ptr() as *const [u8; 0x28]) as usize;
    // "W502" / "W5G0": mode 1 and 2 become 3, mode 3 becomes 1.
    let is_w502 = abi_call2!(0x802E_1AB4, name_ptr, crate::platform::rel(0x8081_A974u32)) == 0
        || abi_call2!(0x802E_1AB4, name_ptr, crate::platform::rel(0x8081_A97Cu32)) == 0;
    if is_w502 && sub_type == 1 {
        abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
        if mode == 1 || mode == 2 {
            abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 3);
        } else if mode == 3 {
            abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 1);
        }
        return;
    }

    // "W503" / "W505": mode 1 and 2 become 3, mode 3 becomes 2.
    let is_w503 = abi_call2!(0x802E_1AB4, name_ptr, crate::platform::rel(0x8081_A984u32)) == 0
        || abi_call2!(0x802E_1AB4, name_ptr, crate::platform::rel(0x8081_A98Cu32)) == 0;
    if is_w503 && sub_type == 1 {
        abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
        if mode == 1 || mode == 2 {
            abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 3);
        } else if mode == 3 {
            abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 2);
        }
        return;
    }

    // Sub-type fallback: 1..=5 rotate 1->2, 2->3, 3->1; 0 passes through.
    if sub_type.wrapping_sub(1) > 4 {
        if sub_type != 0 {
            return;
        }
        abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, mode);
        return;
    }
    abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, mode);
    if mode == 1 {
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 2);
    } else if mode == 2 {
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 3);
    } else if mode == 3 {
        abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 1);
    }
}

/// Loads the `CS_W5_Ibara` model and binds its variant clip and texture-SRT
/// animation.
///
/// The variant word `+0x214` selects one of the five `CS_W5_Ibara_AB..CB`
/// transition clips in the pointer table at `0x8081A938`; the same clip name
/// drives the clip animation and the texture-SRT animation, and the two rate
/// pairs are seeded from `+0x1D8` unless the byte `+0x218` asks for `0.0`.
///
/// # Original
/// - Ghidra: `FUN_8078f880` at `0x8078F880` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078f880_FUN_8078f880.c`
///
/// # Arguments
/// * `actor` - the briar actor; allocator `+0x188`, model `+0x1A4`, clip
///   animation `+0x1B0`, visible byte `+0x1E4`, texture-SRT animation `+0x1E8`,
///   variant `+0x214`, rate selector `+0x218`, rate `+0x1D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the per-actor allocator, loads two archive members, writes the three
/// resource holders and `+0x1E4`, and destroys the allocator at the end.
///
/// # Safety
/// `+0x1A4`/`+0x1B0`/`+0x1E8` must expose a vtable with slot `+0x18`, the
/// cell `G_RES_MNG` must hold a live archive table, and `+0x214` must be in
/// `0..5` (the body performs no range check; values above 4 read a string tail).
///
/// # Confidence
/// medium - all 146 words decode and every string and float is read, but the
/// `0x80069xxx`/`0x800F2Axx` helpers are thin unledgered tail calls and
/// `0x8016A3A0`'s kind word is named by its shape, not by a symbol.
pub unsafe fn da_wm_ibara_create_model(actor: usize) {
    let ibara = DaWmIbara::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    let archive = platform::read_u32(G_RES_MNG);
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(0x8081_A960u32), crate::platform::rel(STR_G3D_MODEL_BRRES)));
    let variant = (ibara.unk_214() as u32) as usize;
    // observed: `0x8081A938` is `{0x8081A8E8, 0x8081A8F8, 0x8081A908,
    // 0x8081A918, 0x8081A928}`; variant 0 is `CS_W5_Ibara_AB`.
    let clip_name = platform::read_u32(crate::platform::rel(TBL_8081A938) + variant * 4);

    // The model/resource name is `CS_W5_Ibara`; the factories take the address
    // of the word holding the resource pointer.
    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, (resource.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(STR_CS_W5_IBARA)));
    abi_call6!(
        SMDL_CREATE,
        actor + 0x1A4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0x224,
        1,
        0
    );

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_ANM_CHR, (resource.as_mut_ptr() as *mut u32) as u32, clip_name));
    let mut model_copy = crate::platform::GuestLocal::new( *model);
    abi_call5!(
        ANM_CHR_CREATE,
        actor + 0x1B0,
        (model_copy.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0
    );
    vmethod1(actor + 0x1A4, 0x18, (actor + 0x1B0) as u32);
    ibara.set_unk_1e4(1);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FD8C)),
        (actor + 0x1B0) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_FD8C)),
        (actor + 0x1B0) as u32,
    );

    let mut tex = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, (resource.as_mut_ptr() as *mut u32) as u32, clip_name));
    let mut model_copy2 = crate::platform::GuestLocal::new( *model);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        actor + 0x1E8,
        (model_copy2.as_mut_ptr() as *mut u32) as u32,
        (tex.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0,
        1
    );
    vmethod1(actor + 0x1A4, 0x18, (actor + 0x1E8) as u32);
    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, actor + 0x1E8, 1, 0);
    call_f32_u32x2(
        ANM_TEX_SRT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FD8C)),
        (actor + 0x1E8) as u32,
        0,
    );
    call_f32_u32x2(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_FD8C)),
        (actor + 0x1E8) as u32,
        0,
    );

    // observed: this second `0x8023A270` call is kept by the compiler and its
    // result is discarded (`0x8078FA14`).
    let _ = abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, (resource.as_mut_ptr() as *mut u32) as u32, clip_name);

    if ibara.unk_218() == 0 {
        let rate = ibara.unk_1d8();
        call_f32_u32(BANM_SET_RATE, 0.0, (actor + 0x1B0) as u32);
        call_f32_u32(FANM_SET_FRAME, rate, (actor + 0x1B0) as u32);
        call_f32_u32x2(ANM_TEX_SRT_SET_RATE, 0.0, (actor + 0x1E8) as u32, 0);
        call_f32_u32x2(ANM_TEX_SRT_SET_FRAME, rate, (actor + 0x1E8) as u32, 0);
    } else {
        call_f32_u32(BANM_SET_RATE, 0.0, (actor + 0x1B0) as u32);
        call_f32_u32(FANM_SET_FRAME, 0.0, (actor + 0x1B0) as u32);
        call_f32_u32x2(ANM_TEX_SRT_SET_RATE, 0.0, (actor + 0x1E8) as u32, 0);
        call_f32_u32x2(ANM_TEX_SRT_SET_FRAME, 0.0, (actor + 0x1E8) as u32, 0);
    }

    abi_call1!(0x800F_2A10, actor + 0x1A4);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, actor + 0x188);
}

/// Maps the current pad's class pair onto the pointer mode of this object.
///
/// # Original
/// - Ghidra: `FUN_8078ff30` at `0x8078_FF30` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078ff30_FUN_8078ff30.c`
///
/// # Arguments
/// * `this` - object holding the mode word `+0x214` and the latch `+0x218`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the pad manager through `0x800BBC80`/`0x800BBC70`, writes `+0x214` and
/// `+0x218`, and on the fallback arm programs the slot with `0x800BBC60` /
/// `0x800BBC50`.
///
/// # Safety
/// The pad manager at `0x80429F7C` must be initialised.
///
/// # Confidence
/// high - the two queries, the equality gate, both ladders and the fallback
/// writes are literal; the layout mirrors the adjacent `advance_course_ibara_state_8078fc80`.
pub unsafe fn select_ibara_animation_by_state_change_8078ff30(this: usize) {
    let ibara = DaWmIbara::at(this);
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let slot = call0_ret(crate::platform::rel(0x8077_14F0)) & 0xFF;

    ibara.set_unk_214((5) as i32);
    let previous = abi_call2!(0x800B_BC80, manager, slot);
    let current = abi_call2!(D_INFO_GET_IBARA_NOW, manager, slot);

    if previous == current {
        match current {
            1 => ibara.set_unk_214((3) as i32),
            2 => ibara.set_unk_214((0) as i32),
            3 => ibara.set_unk_214((1) as i32),
            _ => {
                abi_call3!(D_INFO_SET_IBARA_OLD, manager, slot, 1);
                abi_call3!(D_INFO_SET_IBARA_NOW, manager, slot, 2);
                ibara.set_unk_214((0) as i32);
            }
        }
        ibara.set_unk_218(0);
        return;
    }

    if previous == 1 && current == 2 {
        ibara.set_unk_214((0) as i32);
    } else if previous == 1 && current == 3 {
        ibara.set_unk_214((1) as i32);
    } else if previous == 2 && current == 3 {
        ibara.set_unk_214((2) as i32);
    } else if previous == 3 && current == 1 {
        ibara.set_unk_214((3) as i32);
    } else if previous == 3 && current == 2 {
        ibara.set_unk_214((4) as i32);
    }
    ibara.set_unk_218(1);
}

/// Rebuilds the model transform from the position and the source angles.
///
/// Builds the transform at `+0x7C` from the three floats at `+0xAC..+0xB4` with
/// `0x801C0BD0`, applies the signed halfword angles `+0x100`, `+0x102` and
/// `+0x104` through `0x8016EF50`, then copies the matrix to the animation object
/// at `+0x1A4`, installs the parent matrix from `+0xDC` and sets draw mode `0`.
///
/// # Original
/// - Ghidra: `FUN_8078fad0` at `0x8078FA_D0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078fad0_FUN_8078fad0.c`
///
/// # Arguments
/// * `this` - live node: position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   transform `+0x7C`, parent `+0xDC`, animation object `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform at `+0x7C` and the animation object's matrix/colour
/// state.
///
/// # Safety
/// `this` must be a live node of this class.
///
/// # Confidence
/// high - the body is character-for-character the already-translated
/// [`da_wm_anchor_calc_model`] with the animation object moved from `+0x1A8` to `+0x1A4`;
/// the angle loads are `lha` and are copied bit-exactly into `u16` slots.
pub unsafe fn da_wm_ibara_calc_model(this: usize) {
    let body = DBaseActor::at(this);
    // observed: f1..f3 are the position arguments and the integer r3 is the
    // matrix pointer, exactly as in da_wm_anchor_calc_model.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each local is a two-halfword slot; the C sets only element 0
    // and leaves the second halfword unspecified.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = body.angle().x() as u16;
    y[0] = body.angle().y() as u16;
    z[0] = body.angle().z() as u16;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    // unknown: 0x8016A170 copies the matrix, 0x8016A150 installs the parent
    // matrix and 0x8016A1A0 sets draw mode 0.
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1A4, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1A4, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, this + 0x1A4, 0u32);
}

/// Starts and finishes the actor's ride animation for mode `4` events.
///
/// With `mode == 4` and a non-zero third argument, restarts the two animation
/// channels at rate `1.0`, rebuilds the `+0x21C` effect array through
/// [`bind_effect_instances_807900b0`], and, when the animation has finished, submits a zeroed
/// `0x6E` interface sound at `0x8042A27C`. The mode-`4` tail releases the effect
/// array and sets the finished byte; every other mode sets the finished byte
/// directly.
///
/// # Original
/// - Ghidra: `FUN_8078fb80` at `0x8078FB80` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8078fb80_FUN_8078fb80.c`
///
/// # Arguments
/// * `this` - actor; channels `+0x1E8`/`+0x1B0`, effects `+0x21C`, byte `+0x139`.
/// * `mode` - event id; `-1` is ignored.
/// * `active` - when zero the animation restart block is skipped.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x139`, starts animation channels, calls `0x80105240`, and runs the
/// effect spawn/release pair.
///
/// # Safety
/// `this` must be live and `0x8042A27C` the audio manager.
///
/// # Confidence
/// high - the `-1` guard, the `(active != 0 && mode == 4)` conjunction, the two
/// `1.0` channel restarts, the `0x6E` sound and the branch polarity of the tail
/// (`beq` keeps `mode == 4` on the release path) are literal. `0x807900B0` is
/// entered with `this` in `r3`; the wrapper recovers `r3` through the
/// `0x802DCD68` save helper, so it is called with an explicit `abi_call1!`.
pub unsafe fn handle_ibara_animation_event_8078fb80(this: usize, mode: i32, active: i32) {
    let demo = DWmDemoActor::at(this);
    if mode == -1 {
        return;
    }

    if active != 0 && mode == 4 {
        call_f32_u32x2(
            ANM_TEX_SRT_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_FD90)),
            (this + 0x1E8) as u32,
            0,
        );
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_FD90)),
            (this + 0x1B0) as u32,
        );
        abi_call1!(crate::platform::rel(0x8079_00B0), this);

        if abi_call1!(FANM_IS_STOP, this + 0x1B0) == 0 {
            let silence = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_FD8C)); 3]);
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x6E,
                silence.as_ptr() as u32,
                1,
            );
        }
    }

    if mode == 4 {
        if abi_call2!(ANM_TEX_SRT_IS_STOP, this + 0x1E8, 0) != 0
            && abi_call1!(FANM_IS_STOP, this + 0x1B0) != 0
        {
            crate::platform::in_frame(crate::platform::rel(0x8079_0160u32), || release_effect_handles_80790160(this));
            demo.set_unk_139(1);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Refreshes the collision clips recorded at `+0x260` and their flag bit.
///
/// For the up to `0x15` clip ids in `+0x260`, converts the source at `+0x1A4`
/// with [`crate::engine::dsys::forward_to_80168230_c_800fc560`] into `+0x2B4`, stamps `+0x2C0` with
/// `120.0`, resolves the
/// id through `0x80168400`/`0x8023B2A0` and sets or clears bit `0x100` of the
/// clip's `+0x14` word depending on the `0x800FE040` sphere test against the
/// collision manager's `+0x4F8`.
///
/// # Original
/// - Ghidra: `FUN_80790280` at `0x8079_0280` (268 bytes), declared `void` and
///   taking no arguments.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80790280_FUN_80790280.c`
/// - Raw words: the leading `psq_st f31`/`lfs`/`stfs` block is the GQR0 store
///   noise around `_savegpr_27` (`bl 0x802DCD74` keeps `r3`, so `r27` is the
///   real first argument); `lwz r5,0x260(r30)` + `addi r30,r30,4` is the
///   `+0x260` id array; `cmpi cr0,5,r5,0` + `bc 12,0` is the `clip_id < 0`
///   break; `lfs r31,0xFFFFFD94` at `0x807D` is `120.0`; the `0x100` flag
///   pair is `rlwinm r0,r0,0,24,22` (clear) and `ori r0,r0,0x100` (set), the
///   identical shape as [`update_cloud_node_visibility_807603d0`].
///
/// # Arguments
/// * `this` - lift object: clip ids `+0x260`, source `+0x1A4`, output
///   `+0x2B4..+0x2BC` and stamp `+0x2C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`crate::engine::dsys::forward_to_80168230_c_800fc560`], `0x80168400`, `0x8023B2A0`,
/// `0x800FE040` and writes the
/// `+0x2B4..+0x2C0` block plus each clip's `+0x14` flag word.
///
/// # Safety
/// `this` and the collision manager at `0x8042A284` must be live.
///
/// # Confidence
/// high - the loop bound, the id stride, the four calls and both flag arms are
/// literal and match the translated sibling [`update_cloud_node_visibility_807603d0`]; the only
/// `// inferred:` item is the exact meaning of `+0x2C0`.
pub unsafe fn update_node_view_clipping_80790280(this: usize) {
    let ibara = DaWmIbara::at(this);
    let collision = platform::read_u32(0x8042_A284) as usize;

    for index in 0..0x15usize {
        let clip_id = WmIntCell::at(this + DaWmIbara::OFFSET_UNK_260 + index * 4).value();
        if clip_id < 0 {
            break;
        }

        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // observed: r5 still holds the slot's clip id (the `lwz r5,0x260(r30)`
        // of the loop test), and 0x800FC560 binds it.
        abi_call3!(
            0x800F_C560,
            position.as_mut_ptr() as u32,
            (this + 0x1A4) as u32,
            clip_id as u32
        );
        ibara.set_unk_2b4(position[0]);
        ibara.set_unk_2b8(position[1]);
        ibara.set_unk_2bc(position[2]);
        ibara.set_unk_2c0(platform::read_f32(crate::platform::rel(0x807C_FD94)));

        let mut part = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, this + 0x1A4)]);
        let clip_object =
            abi_call2!(RES_MDL_GET_RES_NODE_8023B2A0, part.as_mut_ptr() as u32, clip_id as u32) as usize;
        let overlap = abi_call2!(
            D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE,
            (collision + 0x4F8) as u32,
            (this + 0x2B4) as u32
        ) != 0;

        if clip_object != 0 {
            let flags = Rec80790280ClipObject::at(clip_object).unk_14();
            Rec80790280ClipObject::at(clip_object).set_unk_14(if overlap {
                    flags | 0x100
                } else {
                    flags & !0x100
                });
        }
    }
}
