//! `daWmKiller_c`: the Bullet Bill cannon objects of the map (`cobKiller`,
//! `cobRotary`), 15 functions.
//!
//! Start at [`da_wm_killer_create_model`] (it loads the model pair and its animation). The
//! fields are typed by the [`DaWmKiller`] view of guest memory
//! (`layouts/worldmap/daWmKiller_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecLookupSpawnAnchor807682b0Template;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::{DBaseActor, DWmActor, DWmDemoActor, DaWmKiller, FBase, Rec80768350Slot, Rec807683a0Slot, Rec807683c0Slot, Rec80768470Actor, Rec80768680Candidate, WmAnmChr};
use super::engine::*;

/// `"cobKiller"`
const STR_COBKILLER: usize = 0x8081_5EB8;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_5EA8;
/// `"cobRotary"`
const STR_COBROTARY: usize = 0x8081_5EC4;
/// `"Killer"`
const STR_KILLER: usize = 0x8081_5ED0;
/// `"smoke"`
const STR_SMOKE: usize = 0x8081_5ED8;
/// `daWmKiller_c`'s vtable.
const VTABLE: u32 = 0x8081_5EE0;


/// Initialises the unnamed `0x250`-byte actor next to the item family.
///
/// # Original
/// - Ghidra: `FUN_80767a60` at `0x80767A60` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767a60_FUN_80767a60.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs vtable `0x80815EE0`, clears `+0x184` to `-1`,
/// initialises the manager `+0x18C`, the animation object `+0x1A8` and the
/// `0x34`-byte slot `+0x1B4` (vtable `0x807E3E98`), and clears `+0x208`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and call is literal; the class name stays
/// `// unknown:` because no string is reachable from this body.
pub unsafe fn da_wm_killer_ctor(actor: usize) -> usize {
    let killer = DaWmKiller::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    killer.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmKiller::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, killer.heap_allocator_addr());
    abi_call1!(SMDL_CT, killer.model_addr());
    abi_call1!(FANM_CT, killer.chr_anim_addr());
    platform::write_u32(killer.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    killer.set_unk_208(0);
    actor
}


// ---------------------------------------------------------------------------
// Wave 47: Killer projectile and its launcher (0x80767D60..0x80769600)
//
// Two cooperating objects. The projectile is the `cobKiller` / `cobRotary`
// actor selected by the halfword at `+4 >> 16`: it owns a NW4R layout at
// `+0x7C`, a model at `+0x1A8`, a second model/animation object at `+0x1B4`,
// a ten-entry spawn array at `+0x214`, the spawn point at `+0x1EC..+0x1F4`,
// the lookup anchor at `+0x1F8..+0x200` and the state word at `+0x20C`.
// The launcher installs vtable `0x808161C0`, keeps its model at `+0x1A4`, a
// pointer to the live projectile at `+0x1B4` and the fire/respawn state at
// `+0x1B0`. All field roles are `// inferred:` from the shared accessors and
// from the offsets the two objects copy between each other.
// ---------------------------------------------------------------------------

/// Initialises the projectile after the model/animation objects exist.
///
/// Reads the killer-anchor transform and the spawn anchor, clears the two
/// trigger fields `+0x20C`/`+0x210`, and for the `cobKiller` variant (type 1)
/// hands the offset from the live position to the anchor to `0x800F6410`.
///
/// # Original
/// - Ghidra: `FUN_80767D60` at `0x80767D60` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767d60_FUN_80767d60.c`
///
/// # Arguments
/// * `actor` - the projectile actor; model at `+0x1A8`, positions in `+0xAC`
///   and `+0x1F8` families.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_wm_killer_calc_model`], [`compute_spawn_point_807681e0`], [`lookup_spawn_anchor_807682b0`] and `0x800F6410`;
/// writes `+0x20C`, `+0x210`.
///
/// # Safety
/// `actor` and its model objects must be live.
///
/// # Confidence
/// high - the calls, the two clears and the variant guard are literal; the
/// Ghidra call to `da_wm_killer_calc_model` lost its argument list, which is restored from
/// the body of that function.
pub unsafe fn init_bullet_cannon_80767d60(actor: usize) {
    let killer = DaWmKiller::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8076_80A0u32), || da_wm_killer_calc_model(actor));

    let mut spawn = crate::platform::GuestLocal::new( [0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_81E0u32), || compute_spawn_point_807681e0(spawn.as_mut_ptr() as usize, actor));
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_82B0u32), || lookup_spawn_anchor_807682b0(anchor.as_mut_ptr() as usize, actor));

    killer.set_unk_20c(0);
    killer.set_unk_210(0);

    if fbase.params() >> 16 == 1 {
        // observed: the three float locals are the anchor words that
        // lookup_spawn_anchor_807682b0 just wrote; 0x800F6410 receives the offset from the
        // live position.
        let delta = crate::platform::GuestLocal::new( [
            killer.unk_1f8() - body.pos().x(),
            killer.unk_1fc() - body.pos().y(),
            killer.unk_200() - body.pos().z(),
        ]);
        abi_call2!(0x800F_6410, actor, delta.as_ptr() as u32);
    }
}

/// Loads the `cobKiller` or `cobRotary` model pair and binds the animation.
///
/// Variant 0 loads `cobKiller`/`cobKillerShot`, variant 1 loads
/// `cobRotary`/`cobRotaryShot`; both bind the model through `0x8016A3A0`, the
/// clip through `0x801650D0`, set the visible byte `+0x1E8` and forward the
/// animation to the model's `+0x18` virtual.
///
/// # Original
/// - Ghidra: `FUN_80767E20` at `0x80767E20` (492 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767e20_FUN_80767e20.c`
///
/// # Arguments
/// * `actor` - the projectile actor; resource arena at `+0x18C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the resource arena (`0x800690C0`), loads two BRRES resources,
/// creates the model (`0x80239E30`), the clip table (`0x801650D0`), applies
/// both speed constants (`0x801680E0`, `0x80168FE0`), sets `+0x1E8` and calls
/// the model virtual; frees the arena with `0x800690E0`.
///
/// # Safety
/// `actor` must be writable and the stage archive at `G_RES_MNG` loaded.
///
/// # Confidence
/// medium - both resource strings and every call are literal, but the two
/// local blocks are inferred from the matching loaders elsewhere in the file.
pub unsafe fn da_wm_killer_create_model(actor: usize) {
    let killer = DaWmKiller::at(actor);
    let fbase = FBase::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        killer.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    let variant = fbase.params() >> 16;
    if variant == 0 {
        let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            crate::platform::rel(STR_COBKILLER),
            crate::platform::rel(STR_G3D_MODEL_BRRES)
        )]);
        let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, holder.as_mut_ptr() as u32, crate::platform::rel(STR_COBKILLER))]);
        abi_call6!(
            SMDL_CREATE,
            killer.model_addr(),
            model.as_mut_ptr() as u32,
            killer.heap_allocator_addr(),
            0x20,
            1,
            0
        );
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_ANM_CHR, holder.as_mut_ptr() as u32, platform::read_u32(crate::platform::rel(0x8081_5E8Cusize)))]);
        let mut model_copy = crate::platform::GuestLocal::new( [model[0]]);
        abi_call5!(
            ANM_CHR_CREATE,
            killer.chr_anim_addr(),
            model_copy.as_mut_ptr() as u32,
            clip.as_mut_ptr() as u32,
            killer.heap_allocator_addr(),
            0
        );
        WmAnmChr::at(killer.chr_anim_addr() as usize).set_unk_34(1);
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_EFD4)),
            killer.chr_anim_addr(),
        );
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_EFD4)),
            killer.chr_anim_addr(),
        );
        vmethod1(actor + 0x1A8, 0x18, killer.chr_anim_addr());
    } else if variant == 1 {
        // observed: the rotary variant repeats the same sequence with the
        // cobRotary / cobRotaryShot names.
        let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            crate::platform::rel(STR_COBROTARY),
            crate::platform::rel(STR_G3D_MODEL_BRRES)
        )]);
        let mut model = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_MDL, holder.as_mut_ptr() as u32, crate::platform::rel(STR_COBROTARY))]);
        abi_call6!(
            SMDL_CREATE,
            killer.model_addr(),
            model.as_mut_ptr() as u32,
            killer.heap_allocator_addr(),
            0x20,
            1,
            0
        );
        let mut clip = crate::platform::GuestLocal::new( [abi_call2!(RES_FILE_GET_RES_ANM_CHR, holder.as_mut_ptr() as u32, platform::read_u32(crate::platform::rel(0x8081_5EA0usize)))]);
        let mut model_copy = crate::platform::GuestLocal::new( [model[0]]);
        abi_call5!(
            ANM_CHR_CREATE,
            killer.chr_anim_addr(),
            model_copy.as_mut_ptr() as u32,
            clip.as_mut_ptr() as u32,
            killer.heap_allocator_addr(),
            0
        );
        WmAnmChr::at(killer.chr_anim_addr() as usize).set_unk_34(1);
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_EFD4)),
            killer.chr_anim_addr(),
        );
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_EFD4)),
            killer.chr_anim_addr(),
        );
        vmethod1(actor + 0x1A8, 0x18, killer.chr_anim_addr());
    }

    abi_call1!(0x800F_2A20, killer.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, killer.heap_allocator_addr());
}

/// Spawns ten `0x276` effect objects at the projectile anchor.
///
/// # Original
/// - Ghidra: `FUN_80768010` at `0x80768010` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768010_FUN_80768010.c`
///
/// # Arguments
/// * `actor` - the projectile actor; anchor at `+0x1EC..+0x1F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F2A00` ten times and stores the handles at `+0x214 + i * 4`;
/// the effect id' is `i | (type << 8)`.
///
/// # Safety
/// `actor` must be writable and the effect manager initialised.
///
/// # Confidence
/// high - the loop bound, the id composition and the ten stores are literal.
pub unsafe fn spawn_cannon_bullets_80768010(actor: usize) {
    let killer = DaWmKiller::at(actor);
    let fbase = FBase::at(actor);
    let actor_type = fbase.params() & 0xFF;
    for index in 0..10u32 {
        // `addi r6,r1,8`: 0x800F2A00 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            killer.unk_1ec(),
            killer.unk_1f0(),
            killer.unk_1f4(),
        ]);
        let handle = abi_call5!(
            0x800F_2A00,
            0x276,
            actor,
            index | (actor_type << 8),
            position.as_mut_ptr() as u32,
            0
        );
        WmWordCell::at(actor + DaWmKiller::OFFSET_UNK_214 + index as usize * 4).set_value(handle);
    }
}

/// Applies the projectile's matrix, angles and colour to the model.
///
/// Builds the matrix from `+0xAC..+0xB4`, applies the three halfword angles
/// from `+0x100`, `+0x102`, `+0x104`, then binds `+0x7C` and `+0xDC` to the
/// model at `+0x1A8`.
///
/// # Original
/// - Ghidra: `FUN_807680A0` at `0x807680A0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807680a0_FUN_807680a0.c`
///
/// # Arguments
/// * `actor` - the projectile actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150`, `0x8016A1A0`.
///
/// # Safety
/// `actor` and the model at `+0x1A8` must be live.
///
/// # Confidence
/// medium - the angle and matrix arguments are explicit, but the exact engine
/// API of `0x8016EF50` is not named.
pub unsafe fn da_wm_killer_calc_model(actor: usize) {
    let killer = DaWmKiller::at(actor);
    let body = DBaseActor::at(actor);
    let angle_x = body.angle().x() as u16;
    let angle_y = body.angle().y() as u16;
    let angle_z = body.angle().z() as u16;

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra printed only the matrix argument.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = angle_x;
    y[0] = angle_y;
    z[0] = angle_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, killer.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, killer.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, killer.model_addr(), 0);
}

/// Input callback that detonates or arms the projectile.
///
/// When the action is not `-1` and the owner is not already busy, pressing
/// `0x38` refreshes the eligibility byte `+0x208` through [`check_cannon_can_fire_80768590`];
/// the handler always sets the fired byte `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_80768150` at `0x80768150` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768150_FUN_80768150.c`
///
/// # Arguments
/// * `actor` - the projectile actor.
/// * `button` - the input id, `-1` when none.
/// * `pressed` - non-zero for a fresh press.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`check_cannon_can_fire_80768590`] and writes `+0x208` and `+0x139`.
///
/// # Safety
/// `actor` and its owner vtable must be live.
///
/// # Confidence
/// high - the guard, the `0x38` constant and the two stores are literal.
pub unsafe fn handle_cannon_cut_80768150(actor: usize, button: i32, pressed: i32) {
    let killer = DaWmKiller::at(actor);
    let demo = DWmDemoActor::at(actor);
    // observed: the actor's vtable is at +0x60 (slot +0x64), and r4/r5 still
    // hold `button`/`pressed` at the `bctrl`.
    if button != -1
        && abi_call3!(ptr_at(ptr_at(actor + DaWmKiller::OFFSET_VPTR) + 0x64), actor, button, pressed) == 0
    {
        if pressed != 0 && button == 0x38 {
            killer.set_unk_208(crate::platform::in_frame(crate::platform::rel(0x8076_8590u32), || check_cannon_can_fire_80768590(actor, 1)) as u8);
        }
        demo.set_unk_139(1);
    }
}

/// Computes the spawn point and stores the lookup anchor.
///
/// Starts from the live position with the `+0xB0` bias `0x807CEFD8`; when a
/// `Killer` node exists in the model at `+0x1A8` the node position replaces
/// it. The result is copied to `+0x1EC..+0x1F4`.
///
/// # Original
/// - Ghidra: `FUN_807681E0` at `0x807681E0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807681e0_FUN_807681e0.c`
///
/// # Arguments
/// * `out` - receives three `f32` position words.
/// * `actor` - the projectile actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168400`, `0x80164F00`, optionally `0x800FC4F0`; writes `out`
/// and `+0x1EC..+0x1F4`.
///
/// # Safety
/// `out` must hold three floats and `actor` must be live.
///
/// # Confidence
/// high - every step and both string addresses are explicit.
pub unsafe fn compute_spawn_point_807681e0(out: usize, actor: usize) {
    let killer = DaWmKiller::at(actor);
    let body = DBaseActor::at(actor);
    let mut holder = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, killer.model_addr())]);
    let node = abi_call2!(M3D_GET_NODE_ID, holder.as_mut_ptr() as u32, crate::platform::rel(STR_KILLER)) as i32;

    let mut position = [
        body.pos().x(),
        platform::read_f32(crate::platform::rel(0x807C_EFD8)) + body.pos().y(),
        body.pos().z(),
    ];
    if node >= 0 {
        let mut node_position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call3!(
            D_WM_LIB_GET_MODEL_NODE_POS,
            node_position.as_mut_ptr() as u32,
            killer.model_addr(),
            crate::platform::rel(STR_KILLER)
        );
        position = *node_position;
    }

    killer.set_unk_1ec(position[0]);
    killer.set_unk_1f0(position[1]);
    killer.set_unk_1f4(position[2]);
    platform::write_f32(out, position[0]);
    platform::write_f32(out + 4, position[1]);
    platform::write_f32(out + 8, position[2]);
}

/// Looks up the five-byte spawn key and stores the anchor position.
///
/// Copies the four-byte template at `0x80815E6C`, adds the actor type to its
/// last byte, terminates the key and asks the scene table `0x8042A18C` for the
/// matching transform; the result is stored at `+0x1F8..+0x200`.
///
/// # Original
/// - Ghidra: `FUN_807682B0` at `0x807682B0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807682b0_FUN_807682b0.c`
///
/// # Arguments
/// * `out` - receives three `f32` words.
/// * `actor` - the projectile actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80004364` (memcpy), `0x801006E0`; writes `out` and
/// `+0x1F8..+0x200`.
///
/// # Safety
/// `out` must hold three floats; the scene pointer must be valid.
///
/// # Confidence
/// medium - the memcpy and key composition are literal, but the key semantics
/// of `0x801006E0` are inferred from its transform output.
pub unsafe fn lookup_spawn_anchor_807682b0(out: usize, actor: usize) {
    let killer = DaWmKiller::at(actor);
    let fbase = FBase::at(actor);
    let template = platform::read_u32(crate::platform::rel(0x8081_5E6C)) as usize;
    let mut key = crate::platform::GuestLocal::new( [0u8; 5]);
    for index in 0..4 {
        key[index] = RecLookupSpawnAnchor807682b0Template::at(template).unk_0(index);
    }
    // observed: the C adds the low type byte to the last copied byte.
    key[3] = key[3].wrapping_add((fbase.params() & 0xFF) as u8);
    key[4] = 0;

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        DA_WM_MAP_GET_NODE_POS,
        platform::read_u32(0x8042_A18C),
        key.as_ptr() as u32,
        position.as_mut_ptr() as u32
    );

    killer.set_unk_1f8(position[0]);
    killer.set_unk_1fc(position[1]);
    killer.set_unk_200(position[2]);
    platform::write_f32(out, position[0]);
    platform::write_f32(out + 4, position[1]);
    platform::write_f32(out + 8, position[2]);
}

/// Reports whether slot `index` is an armed projectile.
///
/// # Original
/// - Ghidra: `FUN_80768350` at `0x80768350` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768350_FUN_80768350.c`
///
/// # Arguments
/// * `actor` - the launcher object; slot array at `+0x214`.
/// * `index` - slot index, negative for "none".
///
/// # Returns
/// `1` when the slot exists, is in state `2` and its `+0x1F9` byte is set;
/// otherwise `0` (and `1` for a negative index).
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` and the slot object must be live.
///
/// # Confidence
/// high - the two tests and the two constants are literal.
pub unsafe fn check_slot_armed_80768350(actor: usize, index: i32) -> u32 {
    if index < 0 {
        return 1;
    }
    let slot = WmWordCell::at(actor + DaWmKiller::OFFSET_UNK_214 + index as usize * 4).value() as usize;
    if Rec80768350Slot::at(slot).unk_1b0() == 2 && Rec80768350Slot::at(slot).unk_1f9() != 0 {
        1
    } else {
        0
    }
}

/// Marks slot `index` as detonated.
///
/// # Original
/// - Ghidra: `FUN_807683A0` at `0x807683A0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807683a0_FUN_807683a0.c`
///
/// # Arguments
/// * `actor` - the launcher object; slot array at `+0x214`.
/// * `index` - slot index, negative is ignored.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the slot byte `+0x204`.
///
/// # Safety
/// `actor` and the slot object must be live.
///
/// # Confidence
/// high - one guard and one store.
pub unsafe fn set_slot_byte_204_807683a0(actor: usize, index: i32) {
    if index < 0 {
        return;
    }
    let slot = WmWordCell::at(actor + DaWmKiller::OFFSET_UNK_214 + index as usize * 4).value() as usize;
    Rec807683a0Slot::at(slot).set_unk_204(1);
}

/// Writes the per-slot flag byte at `+0x1F8`.
///
/// # Original
/// - Ghidra: `FUN_807683C0` at `0x807683C0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807683c0_FUN_807683c0.c`
///
/// # Arguments
/// * `actor` - the launcher object; slot array at `+0x214`.
/// * `index` - slot index, negative is ignored.
/// * `value` - byte to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the slot byte `+0x1F8`.
///
/// # Safety
/// `actor` and the slot object must be live.
///
/// # Confidence
/// high - one guard and one store.
pub unsafe fn set_slot_flag_807683c0(actor: usize, index: i32, value: u8) {
    if index < 0 {
        return;
    }
    let slot = WmWordCell::at(actor + DaWmKiller::OFFSET_UNK_214 + index as usize * 4).value() as usize;
    Rec807683c0Slot::at(slot).set_unk_1f8(value);
}

/// Plays the projectile's burst: animation reset, smoke effect and sound.
///
/// # Original
/// - Ghidra: `FUN_807683E0` at `0x807683E0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807683e0_FUN_807683e0.c`
///
/// # Arguments
/// * `actor` - the projectile actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0`, `0x80168FE0`, `0x80103310` (the `smoke` effect) and
/// `0x80105240` (sound `99`).
///
/// # Safety
/// `actor`, the effect manager and the sound manager must be live.
///
/// # Confidence
/// high - both effect arguments and the sound id are literal.
pub unsafe fn play_projectile_burst_807683e0(actor: usize) {
    let killer = DaWmKiller::at(actor);
    let body = DBaseActor::at(actor);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EFDC)),
        killer.chr_anim_addr(),
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EFD4)),
        killer.chr_anim_addr(),
    );
    abi_call6!(
        0x8010_3310,
        platform::read_u32(0x8042_A26C),
        0x13,
        killer.model_addr(),
        crate::platform::rel(STR_SMOKE),
        0,
        0
    );
    abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, platform::read_u32(0x8042_A27C), 99, body.pos().addr, 1);
}

/// Tests whether the projectile may arm at its current position.
///
/// Player slot 0 in state `0x38` returns the cached `+0x208` byte; the
/// `cobKiller` variant (`type 0`) tests the collision sphere at `+0x128`;
/// every other variant refuses while the player is in one of the four
/// carrying states and otherwise uses [`check_any_cannon_in_view_80768680`].
///
/// # Original
/// - Ghidra: `FUN_80768590` at `0x80768590` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768590_FUN_80768590.c`
///
/// # Arguments
/// * `actor` - the projectile actor.
/// * `immediate` - when zero, allows the `+0x208` cached answer.
///
/// # Returns
/// Non-zero when arming is allowed.
///
/// # Side effects
/// Calls `0x801015E0`, `0x800FE040`, `0x807995C0`, `0x807995A0` and
/// [`check_any_cannon_in_view_80768680`].
///
/// # Safety
/// `actor` and the main.dol player objects must be live.
///
/// # Confidence
/// medium - every call and constant is literal; the four state ids are the
/// engine's carrying states, inferred from the surrounding player code.
pub unsafe fn check_cannon_can_fire_80768590(actor: usize, immediate: i32) -> u32 {
    let killer = DaWmKiller::at(actor);
    let wm = DWmActor::at(actor);
    let fbase = FBase::at(actor);
    if immediate == 0
        && abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, platform::read_u32(0x8042_A1AC)) == 0x38
    {
        return killer.unk_208() as u32;
    }

    if fbase.params() & 0xFF == 0 {
        return abi_call2!(
            D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE,
            platform::read_u32(0x8042_A284) + 0x4F8,
            wm.saved_pos().addr
        );
    }

    let player = platform::read_u32(0x8042_A1A0);
    let mut carrying = false;
    if abi_call1!(crate::platform::rel(0x8079_95C0), player) == 0x17
        || abi_call1!(crate::platform::rel(0x8079_95C0), player) == 0x25
        || abi_call1!(crate::platform::rel(0x8079_95A0), player) == 0x25
        || abi_call1!(crate::platform::rel(0x8079_95A0), player) == 0x17
    {
        carrying = true;
    }

    // observed 0x8076863c: the overlap probe is called unconditionally; the
    // carrying test only discards its result.
    let overlap = crate::platform::in_frame(crate::platform::rel(0x8076_8680u32), || check_any_cannon_in_view_80768680()) != 0;

    if !carrying && overlap {
        1
    } else {
        0
    }
}

/// Reports whether any non-`cobKiller` projectile overlaps the player.
///
/// Walks the `0x275` actor list from `0x80162D50` and stops at the first
/// projectile with a non-zero type whose collision sphere at `+0x128` hits
/// the player sphere at `0x8042A284 + 0x4F8`.
///
/// # Original
/// - Ghidra: `FUN_80768680` at `0x80768680` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768680_FUN_80768680.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when such a projectile exists, otherwise `0`.
///
/// # Side effects
/// Calls `0x80162D50` and `0x800FE040`.
///
/// # Safety
/// The actor list and the player collision manager must be initialised.
///
/// # Confidence
/// high - the list walk and the type/collision guards are literal.
pub unsafe fn check_any_cannon_in_view_80768680() -> u32 {
    let mut actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x275, 0);
    loop {
        if actor == 0 {
            return 0;
        }
        let candidate = actor as usize;
        if Rec80768680Candidate::at(candidate).unk_4() & 0xFF != 0
            && abi_call2!(
                D_WM_VIEW_CLIP_CHECK_CLIP_SPHERE,
                platform::read_u32(0x8042_A284) + 0x4F8,
                candidate + 0x128
            ) != 0
        {
            return 1;
        }
        actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x275, actor);
    }
}

/// Picks the nearest candidate actor of type `0x275` and latches its id.
///
/// Walks every live actor of type `0x275` with `0x8006C500`, converts each
/// actor's `+0x1F8..+0x200` position into a camera-relative offset with
/// `0x801C1650`, takes the magnitude through `0x802BE470` and keeps the low
/// byte of the actor's `+0x4` id in `+0x204`.
///
/// # Original
/// - Ghidra: `FUN_80768470` at `0x8076_8470` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80768470_FUN_80768470.c`
/// - Raw words: `bl 0x8006C500` twice with `r3=0x275` and `r4=0`/`r4=actor`;
///   `lfs`/`stfs` of the camera at `0x8042A1A0 + 0xAC..0xB4`; `bl 0x801C1650`
///   with `r3=r1+0x14`, `r4=r1+8`; `fc00f840` + `mfcr` + `rlwinm.` fold the
///   `fabs`/`frsp` result against `0x807CEFBC` (= 300.0).
///
/// # Arguments
/// * `this` - actor whose scanning byte `+0x204` is written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the camera position at `0x8042A1A0 + 0xAC..0xB4` and the `0x275`
/// actor list; writes `+0x204` (the id, or `0xFFFFFFFF`).
///
/// # Safety
/// `this`, the camera global and every `0x275` actor must be live.
///
/// # Confidence
/// high - the walk, the vector call, the `300.0` threshold, the `0xFF` mask and
/// both `+0x204` arms are literal; `0x801C1650` returns the squared distance
/// in `f1`, which the following `0x802BE470` (square root) takes from `f1`.
pub unsafe fn latch_in_range_candidate_80768470(this: usize) {
    let killer = DaWmKiller::at(this);
    let mut actor = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x275, 0) as usize;
    if actor == 0 {
        return;
    }

    let camera = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(camera);
    let mut offset = crate::platform::GuestLocal::new( [
        demo.unk_ac(),
        demo.unk_b0(),
        demo.unk_b4(),
    ]);

    while actor != 0 {
        let position = crate::platform::GuestLocal::new( [
            Rec80768470Actor::at(actor).unk_1f8(),
            Rec80768470Actor::at(actor).unk_1fc(),
            Rec80768470Actor::at(actor).unk_200(),
        ]);
        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(
            0x801C_1650,
            offset.as_mut_ptr() as u32,
            position.as_ptr() as u32,
        );
        let distance = call_f32_f32(MATH_F32_SQRT, squared).abs();
        let id = Rec80768470Actor::at(actor).unk_4() & 0xFF;
        if platform::read_f32(crate::platform::rel(0x807C_EFBC)) <= distance {
            if killer.unk_204() == id {
                killer.set_unk_204(0xFFFF_FFFF);
            }
        } else {
            killer.set_unk_204(id);
        }
        actor = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x275, actor) as usize;
    }
}
