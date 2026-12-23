//! `daEnWoodBox_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80b28f30};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor, DEn};
use crate::game::layouts::{DaEnBlockMain, DaEnWoodBox};
use crate::game::layouts::{DaEnWoodBoxBase, DaEnWoodBoxOther};


/// Clears the velocity triple and arms the first `+0x738` contact step.
///
/// # Original
/// - Ghidra: `FUN_80b29910` at `0x80B29910` (128 bytes)
/// - Symbol: `daEnWoodBox_c::initializeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29910_FUN_80b29910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x738` gates the arming path.
///
/// # Side effects
/// Writes `0.0` to `+0xE8`, `+0xEC` and `+0xF0`, clears `+0x724`, then either
/// probes `+0x1EC` and arms `+0x710 = 0xC1`/`+0x728 = 1`, or clears `+0x728`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - every store and both guards are literal; the `0x80072BC0` probe is
/// inferred from its use in [`update_wood_box_contact_80b297a0`].
pub unsafe fn initialize_state_wait_80b29910(this: usize) {
    let zero = platform::read_u32(crate::platform::rel(W137_DAT_80B32CE0));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    DaEnWoodBox::at(this).set_contact_flag(0);
    if DaEnWoodBox::at(this).disarm_flag() == 0 {
        if call1(W137_FN_80072BC0, (this + DActor::OFFSET_BC) as u32) != 0 {
            DaEnWoodBox::at(this).set_contact_flag(1);
        }
        DaEnWoodBox::at(this).set_unk_710(0xC1);
        DaEnWoodBox::at(this).set_lift_armed(1);
    } else {
        DaEnWoodBox::at(this).set_lift_armed(0);
    }
}

/// Per-frame step of the `+0x734` rotation actor.
///
/// # Original
/// - Ghidra: `FUN_80b299a0` at `0x80B299A0` (104 bytes)
/// - Symbol: `daEnWoodBox_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b299a0_FUN_80b299a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// Moves `+0x704` into `+0xE8`, clears `+0x704`, calls `0x800955F0(this)`,
/// clears `+0xE8` again, then runs [`update_wood_box_contact_80b297a0`] and [`update_wood_box_break_80b29450`].
///
/// # Safety
/// `this` must be live and the two sibling steps callable.
///
/// # Confidence
/// medium - the two copies and both clears are literal; `0x8006CDE0` is a
/// `main.dol` `+0xEC` ramp and takes `this`, read from its own export.
pub unsafe fn execute_state_wait_80b299a0(this: usize) {
    let _ = call1(W137_FN_8006CDE0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(DaEnWoodBox::at(this).stored_speed_x());
    DaEnWoodBox::at(this).set_stored_speed_x(read_f32(crate::platform::rel(W137_DAT_80B32CE0)));
    let _ = call1(W137_FN_800955F0, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W137_DAT_80B32CE0)));
    crate::platform::in_frame(crate::platform::rel(0x80B2_97A0u32), || update_wood_box_contact_80b297a0(this));
    crate::platform::in_frame(crate::platform::rel(0x80B2_9450u32), || update_wood_box_break_80b29450(this));
}


/// Allocates and constructs one `daEnWoodBox_c` actor (size `0x748`).
///
/// Observed layout: temporary vtable `0x80301EA8`, animation object at
/// `+0x534`, final vtable `0x80B6DB9C`, model at `+0x698`, and an
/// `0x80169CD0` owner at `+0x6B8`.
///
/// # Original
/// - Ghidra: `FUN_80b28b20` at `0x80B28B20` (120 bytes)
/// - Symbol: `daEnWoodBox_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28b20_FUN_80b28b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and every field are explicit.
pub unsafe fn alloc_wrturn_actor() -> usize {
    let base = call1(FN_801628C0, 0x748) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B6_DB9C));
        call1(FN_80069020, (base + 0x698) as u32);
        DaEnWoodBoxBase::at(base).set_unk_6b4(0);
        call1(FN_80169CD0, (base + 0x6B8) as u32);
    }
    base
}

/// Fifth argument-swapping `0x802DCBFC` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b29d70` at `0x80B29D70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29d70_FUN_80b29d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`s_f_state_id_da_en_water_paipo_execute_state`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_water_paipo_execute_state`].
pub unsafe fn call_interface_slot_18_80b29d70(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second record-dispose forwarder, byte-identical to [`s_f_state_virtual_id_da_en_wrturn_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80b29c50` at `0x80B29C50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29c50_FUN_80b29c50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record`, `mode`: as [`s_f_state_virtual_id_da_en_wrturn_destruct`].
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// As [`s_f_state_virtual_id_da_en_wrturn_destruct`].
///
/// # Safety
/// `record`, when non-zero, must be a live state record.
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_en_wrturn_destruct`].
pub unsafe fn destroy_state_id_80b29c50(record: u32, mode: i32) -> u32 {
    if record != 0 {
        call2(W129_FN_8015F800, record, 0);
        if mode > 0 {
            call1(W129_FN_802B9280, record);
        }
    }
    record
}

/// Copies a class-3 object's `+0x440` triple into its `+0x704` block.
///
/// # Original
/// - Ghidra: `FUN_80b29100` at `0x80B29100` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29100_FUN_80b29100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the source actor.
/// - `other`: the receiving object; both `+0x38C` (class) and `+0x08` (id)
///   must match.
///
/// # Side effects
/// Copies three words from `this+0x440..0x448` to `other+0x704..0x70C`.
///
/// # Safety
/// Both objects must be live.
///
/// # Confidence
/// high - the two guards and the three word copies are literal.
pub unsafe fn copy_wood_move_offset_80b29100(this: usize, other: usize) {
    if DActor::at(other).kind() != 3 {
        return;
    }
    if DaEnWoodBoxOther::at(other).unk_8() != 0x21B {
        return;
    }
    DaEnWoodBoxOther::at(other).set_unk_704(DEn::at(this).move_offset().x().to_bits());
    DaEnWoodBoxOther::at(other).set_unk_708(DEn::at(this).move_offset().y().to_bits());
    DaEnWoodBoxOther::at(other).set_unk_70c(DEn::at(this).move_offset().z().to_bits());
}

/// Raw vtable forwarder of the `+0x6B8` model node.
///
/// # Original
/// - Ghidra: `FUN_80b28f30` at `0x80B28F30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28f30_FUN_80b28f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is its model node.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls the node's `+0x14` vtable slot. Ghidra prints no argument because
/// `r3` is reloaded to `this + 0x6B8`, so the receiver is the node.
///
/// # Safety
/// The `+0x6B8` node and its vtable must be live.
///
/// # Confidence
/// medium - the slot and the constant return are literal, but the receiver of
/// the indirect call is `this + 0x6B8`, set by the `lwzu` that updates `r3`.
pub unsafe fn call_member_6b8_slot_14_80b28f30(this: usize) -> u32 {
    // `lwzu r12,0x6B8(r3)`: the node is embedded at `+0x6B8` (its vtable is
    // its first word) and `r3` becomes `this + 0x6B8`, the receiver.
    let node = this + 0x6B8;
    let vtable = platform::read_u32(node) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, node as u32);
    1
}

/// `box_wood` model binder.
///
/// # Original
/// - Ghidra: `FUN_80b292d0` at `0x80B292D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b292d0_FUN_80b292d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x698` is the archive chunk, `+0x6B4` the model,
///   `+0x6B8` the node holder, `+0x730` the variant index.
///
/// # Side effects
/// Loads `g3d/box_wood.brres` and binds the variant name selected from the
/// pointer array at `0x80B6DAC0`.
///
/// # Safety
/// The archive handle at `0x8042A038` must be live and `+0x730` must index a
/// valid entry of the `box_wood_2X2` name array.
///
/// # Confidence
/// high - the table indexing and both strings are literal; the variant names
/// themselves are read from the in-REL pointer array.
pub unsafe fn bind_wood_box_model_80b292d0(this: usize) {
    call5(
        W129_FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W129_PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(W129_PTR_8042A038);
    let model = call3(
        W129_FN_800DF180,
        archive + 4,
        crate::platform::rel(W129_STR_BOX_WOOD),
        crate::platform::rel(W129_STR_BOX_WOOD_BRRES),
    );
    DaEnWoodBox::at(this).set_model_handle(model);
    let variant = DaEnWoodBox::at(this).variant() as usize;
    let name = crate::game::layouts::W129Table80b6dac0Record::at(crate::platform::rel(W129_TABLE_80B6DAC0)).entry(variant);
    let mut node = crate::platform::GuestLocal::new(call2(W129_FN_80239E30, (this + DaEnWoodBox::OFFSET_MODEL_HANDLE) as u32, name));
    call6(
        W129_FN_80169D90,
        (this + 0x6B8) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0x20,
        1,
        0,
    );
    call1(W129_FN_80064BF0, (this + 0x6B8) as u32);
    call1(W129_FN_800690E0, (this + 0x698) as u32);
}

/// Releases the `+0x534` node.
///
/// # Original
/// - Ghidra: `FUN_80b28f60` at `0x80B28F60` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28f60_FUN_80b28f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x534` is the node to unlink.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// `0x8007F950(this+0x534)`.
///
/// # Safety
/// `this` and its `+0x534` node must be live.
///
/// # Confidence
/// medium - the call target, the `+0x534` argument and the constant return are
/// literal; the unlink semantics are read from `0x8007F950`'s own export.
pub unsafe fn forward_to_d_bg_ctr_release_80b28f60(this: usize) -> u32 {
    let _ = call1(W137_FN_8007F950, (this + 0x534) as u32);
    1
}

/// `box_iron` model binder.
///
/// # Original
/// - Ghidra: `FUN_80b29390` at `0x80B29390` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29390_FUN_80b29390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x698` is the archive chunk, `+0x6B4` the model,
///   `+0x6B8` the node holder, `+0x730` the variant index.
///
/// # Side effects
/// Loads `g3d/box_iron.brres`, binds the `box_iron_*` name selected from the
/// pointer table at `0x80B6DB30`, and commits the holder.
///
/// # Safety
/// The archive handle at `0x8042A038` and `+0x730`'s table entry must be valid.
///
/// # Confidence
/// high - both strings, the pointer table and the six calls are literal, and the
/// body is the `box_iron` twin of the translated [`bind_wood_box_model_80b292d0`].
pub unsafe fn bind_iron_box_model_80b29390(this: usize) {
    call5(
        W137_FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W137_PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(W137_PTR_8042A038);
    let model = call3(
        W137_FN_800DF180,
        archive + 4,
        crate::platform::rel(W137_STR_BOX_IRON) as u32,
        crate::platform::rel(W137_STR_BOX_IRON_BRRES) as u32,
    );
    DaEnWoodBox::at(this).set_model_handle(model);
    let variant = DaEnWoodBox::at(this).variant() as usize;
    let name = crate::game::layouts::W137Table80b6db30Record::at(crate::platform::rel(W137_TABLE_80B6DB30)).entry(variant);
    let mut node = crate::platform::GuestLocal::new(call2(W137_FN_80239E30, (this + DaEnWoodBox::OFFSET_MODEL_HANDLE) as u32, name));
    call6(
        W137_FN_80169D90,
        (this + 0x6B8) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0x20,
        1,
        0,
    );
    call1(W137_FN_80064BF0, (this + 0x6B8) as u32);
    call1(W137_FN_800690E0, (this + 0x698) as u32);
}

/// Per-frame step of the `+0x734` break/attach state.
///
/// # Original
/// - Ghidra: `FUN_80b29450` at `0x80B29450` (844 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29450_FUN_80b29450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x72C` is the hit state, `+0x730` the variant,
///   `+0x734` the break latch, `+0x694` the sound id.
///
/// # Side effects
/// Resolves the hit mode through `0x800212C0`, advances the `+0x72C` state
/// machine (`0x800223C0`/`0x80021910`/`0x80066740`), emits the `0x3C` hit
/// request plus `0x80022490`, raises the three `Wm_ob_cmnbox*` effects with the
/// `0.5`/`0.7` scale block, emits effect `0x27F`, calls `0x80092830`, unlinks
/// `+0x534` and shuts the actor down through `0x80162510`.
///
/// # Safety
/// The actor, its scene manager and all effect managers must be live.
///
/// # Confidence
/// medium - the branch structure, the state table at `0x80B32D08`, the float
/// tables and all stores are literal; the `main.dol` helper roles and the
/// `0x27F` effect id are inferred from this cluster.
pub unsafe fn update_wood_box_break_80b29450(this: usize) {
    if DaEnWoodBox::at(this).break_latch() == 1 {
        return;
    }
    if DaEnWoodBox::at(this).shutdown_flag() != 0 {
        let _ = call1(W137_FN_80162510, this as u32);
        return;
    }

    DaEnBlockMain::at(this).set_hit_player(0xFF);
    let mut attached = false;
    // observed 0x80B294A8: `rlwinm r0,r3,0,24,31` keeps only the low byte.
    let mode = call1(W137_FN_800212C0, this as u32) as u8;
    if mode == 2 || mode == 3 {
        attached = true;
    }
    if (DaEnBlockMain::at(this).hit_mask() & 0x0E) != 0 {
        attached = true;
    }
    if (DaEnWoodBox::at(this).unk_2cc() & 0x04) != 0 {
        attached = true;
    }
    if !attached {
        return;
    }

    // observed: `r1 + 0x40`, which reaches 0x80064610 (directly and through
    // 0x80066740); it keeps the address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x40, [
        DBaseActor::at(this).pos().x().to_bits(),
        DBaseActor::at(this).pos().y().to_bits(),
        DBaseActor::at(this).pos().z().to_bits(),
    ]);
    let mut launched = false;
    let state = DaEnWoodBox::at(this).hit_state();
    if state == 9 {
        if call2(W137_FN_800223C0, this as u32, 0) == 0 {
            DaEnWoodBox::at(this).set_hit_state(3);
        } else {
            launched = true;
        }
    } else if state == 0x0E {
        let _ = call2(W137_FN_80021910, this as u32, 3);
        launched = true;
    } else if state == 10 {
        let _ = call4(
            W137_FN_80066740,
            platform::read_u32(W137_PTR_80429D40),
            position.as_mut_ptr() as u32,
            5,
            DActor::at(this).layer() as u32,
        );
        launched = true;
    }

    let state = DaEnWoodBox::at(this).hit_state() as u32;
    if state != 0 && !launched {
        let sound_index = DaEnBlockMain::at(this).hit_player() as i8;
        let sound_index = if sound_index == -1 { 0 } else { sound_index as u32 };
        let table_entry = crate::game::layouts::W137Table80b32d08Record::at(crate::platform::rel(W137_TABLE_80B32D08)).entry(state as usize);
        let lift = crate::game::layouts::W137Table80b32d48Record::at(crate::platform::rel(W137_TABLE_80B32D48)).entry(state as usize);
        let y = f32::from_bits(position[1]) + lift;
        position[1] = y.to_bits();

        let request = table_entry | (sound_index << 16) | 0x0A00_0000;
        let _ = call5(
            W137_FN_80064610,
            0x3C,
            request,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
        let signed_index = DaEnBlockMain::at(this).hit_player() as i8;
        if signed_index != -1 {
            let _ = call6(
                W137_FN_80022490,
                this as u32,
                position.as_mut_ptr() as u32,
                table_entry,
                signed_index as i32 as u32,
                0,
                0,
            );
        }
    }

    // observed 0x80B29640: the effect vector lifts y by `+0x720`; the plain
    // position (with the 16.0 drop) is what `0x80092830` receives.
    let mut effect_position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x().to_bits(),
        (f32::from_bits(DBaseActor::at(this).pos().y().to_bits()) + DaEnWoodBox::at(this).effect_lift()).to_bits(),
        DBaseActor::at(this).pos().z().to_bits(),
    ]);
    let mut message_position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x().to_bits(),
        DBaseActor::at(this).pos().y().to_bits(),
        DBaseActor::at(this).pos().z().to_bits(),
    ]);
    let mut effect_position_copy = crate::platform::GuestLocal::new( [0u32; 2]);

    // observed: `+0x730 == 0` uses the `16.0` drop and the `0.5` scale block;
    // the other variant uses the `0.7` block and no drop.
    let (scale, request) = if DaEnWoodBox::at(this).variant() == 0 {
        message_position[1] =
            (f32::from_bits(message_position[1]) - read_f32(crate::platform::rel(W137_DAT_80B32CF4))).to_bits();
        (
            [read_f32(crate::platform::rel(W137_DAT_80B32CDC)); 3],
            2,
        )
    } else {
        ([read_f32(crate::platform::rel(W137_DAT_80B32D88)); 3], 1)
    };
    let mut scale_words = crate::platform::GuestLocal::new( [
        scale[0].to_bits(),
        scale[1].to_bits(),
        scale[2].to_bits(),
    ]);

    let _ = call5(
        W137_FN_8016C890,
        crate::platform::rel(W137_STR_CMNBOX_SMOKE) as u32,
        0,
        effect_position.as_mut_ptr() as u32,
        0,
        scale_words.as_mut_ptr() as u32,
    );
    let _ = call5(
        W137_FN_8016C890,
        crate::platform::rel(W137_STR_CMNBOX_GRAIN) as u32,
        0,
        effect_position.as_mut_ptr() as u32,
        0,
        scale_words.as_mut_ptr() as u32,
    );
    let _ = call5(
        W137_FN_8016C890,
        crate::platform::rel(W137_STR_CMNBOX_PIECE) as u32,
        0,
        effect_position.as_mut_ptr() as u32,
        0,
        scale_words.as_mut_ptr() as u32,
    );

    let _ = call2(
        W137_FN_8006A4B0,
        effect_position_copy.as_mut_ptr() as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
    );
    let _ = call5(
        W137_FN_80198FC0,
        platform::read_u32(W137_PTR_80429D60),
        0x27F,
        effect_position_copy.as_mut_ptr() as u32,
        DaEnWoodBox::at(this).variant() as u16 as i16 as i32 as u32,
        0,
    );
    let _ = call4(
        W137_FN_80092830,
        platform::read_u32(W137_PTR_80429EE8),
        message_position.as_mut_ptr() as u32,
        request,
        0xFFFF_FFFF,
    );
    let _ = call1(W137_FN_8007F950, (this + 0x534) as u32);
    let _ = call1(W137_FN_80162510, this as u32);
}

/// Latches the `+0x728` lift state and raises the chosen appear effect.
///
/// # Original
/// - Ghidra: `FUN_80b297a0` at `0x80B297A0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b297a0_FUN_80b297a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x728` is the latch, `+0x724` the contact flag,
///   `+0x734` the variant, `+0x730` the per-player slot index.
///
/// # Side effects
/// When the latch is clear, arms `+0x710 = 0xC1` and `+0x728 = 1` if
/// `0x80072BC0` reports free and otherwise returns; with the latch set, a contact copies
/// `+0x20C..+0x214` into `+0x440..+0x448` and (for `+0x724 == 0`) plays the `0x280`/`0x27E`
/// effect.
///
/// # Safety
/// The actor and the effect manager must be live.
///
/// # Confidence
/// medium - the two branches, every store and each effect id are literal; the
/// `0x800D8C60`/`0x80198FC0` roles are inferred from sibling bodies.
pub unsafe fn update_wood_box_contact_80b297a0(this: usize) {
    if DaEnWoodBox::at(this).lift_armed() == 0 {
        if call1(W137_FN_80072BC0, (this + DActor::OFFSET_BC) as u32) == 0 {
            DaEnWoodBox::at(this).set_unk_710(0xC1);
            DaEnWoodBox::at(this).set_lift_armed(1);
        }
        return;
    }

    let mut contact = 0u32;
    if call1(W137_FN_80072BC0, (this + DActor::OFFSET_BC) as u32) == 0 {
        let zero = platform::read_u32(crate::platform::rel(W137_DAT_80B32CE0));
        DEn::at(this).move_offset().set_x(f32::from_bits(zero));
        DEn::at(this).move_offset().set_y(f32::from_bits(zero));
        DEn::at(this).move_offset().set_z(f32::from_bits(zero));
    } else {
        contact = 1;
        DBaseActor::at(this).speed().set_y(read_f32(crate::platform::rel(W137_DAT_80B32CE0)));
        DEn::at(this).move_offset().set_x(f32::from_bits(DaEnWoodBox::at(this).unk_20c()));
        ActUnk80b28f30::at(this).set_unk_444(DaEnWoodBox::at(this).unk_210());
        ActUnk80b28f30::at(this).set_unk_448(DaEnWoodBox::at(this).unk_214());
        if DaEnWoodBox::at(this).contact_flag() == 0 {
            let slot = DaEnWoodBox::at(this).variant() as u16 as i16 as i32 as u32;
            let manager = platform::read_u32(W137_PTR_80429D60);
            if DaEnWoodBox::at(this).break_latch() == 1 {
                let _ = call5(W137_FN_800D8C60, platform::read_u32(W137_PTR_8042A008), 6, 1, 0, 0);
                let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
                let _ = call2(
                    W137_FN_8006A4B0,
                    position.as_mut_ptr() as u32,
                    (this + DBaseActor::OFFSET_POS) as u32,
                );
                let _ = call5(
                    W137_FN_80198FC0,
                    manager,
                    0x280,
                    position.as_mut_ptr() as u32,
                    slot,
                    0,
                );
            } else {
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                let _ = call2(
                    W137_FN_8006A4B0,
                    position.as_mut_ptr() as u32,
                    (this + DBaseActor::OFFSET_POS) as u32,
                );
                let _ = call5(
                    W137_FN_80198FC0,
                    manager,
                    0x27E,
                    position.as_mut_ptr() as u32,
                    slot,
                    0,
                );
            }
        }
    }
    DaEnWoodBox::at(this).set_contact_flag(contact);
}

/// Forwards to the `0x802DCBFC` deleting destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80b29da0` at `0x80B29DA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b29da0_FUN_80b29da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; the adjustor is `first + 0x24`.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn call_interface_slot_24_80b29da0(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 132b.2 `0x80B28F90` three-axis pivot matrix build ----------------------

/// Rebuilds the `+0x7C` matrix as a pivoted three-axis frame.
///
/// The position and the three `s16` angles are copied to the stack, `d` is
/// `16.0 * *(f32 *)(this + 0x6FC)`, and `0x80064AF0` builds the angle frame.
/// The matrix is then translated by `+d` on Y, rotated Y, translated by `+d` on Y again,
/// rotated X, translated by `-d` on Y, rotated Z, and handed to the `+0x6B8` node
/// wrapper together with the `+0xDC` point, which is finalised in mode `(2, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80b28f90` at `0x80B28F90` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28f90_FUN_80b28f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x100`/`+0x102`/`+0x104` the
///   three `s16` angles, `+0x6FC` the `f32` half-length, `+0x7C` the matrix and
///   `+0xDC` the point handed to the `+0x6B8` node.
///
/// # Side effects
/// Overwrites `+0x7C` six times (three writes and three concats) and updates the
/// `+0x6B8` scene node.
///
/// # Safety
/// `this`, its `+0x6B8` node and its `+0xDC` point must be live.
///
/// # Confidence
/// high - the order Y/translate/X/translate/Z, both `(0, +-d, 0)` translations
/// and the node calls are literal; `+0x100..+0x104` are `lha` halfwords.
pub unsafe fn rebuild_wood_pivot_matrix_80b28f90(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x().to_bits(),
        DBaseActor::at(this).pos().y().to_bits(),
        DBaseActor::at(this).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let length = read_f32(crate::platform::rel(0x80B3_2CF4)) * DaEnWoodBox::at(this).pivot_length();
    call4_f64_f64_f64(
        FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        (f32::from_bits(position[1]) + length) as f64,
        f32::from_bits(position[2]) as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, FN_8016EDD0, angles[1]);

    let mut offset_forward = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        FN_801C0BD0,
        read_f32(crate::platform::rel(0x80B3_2CE0)) as f64,
        length as f64,
        read_f32(crate::platform::rel(0x80B3_2CE0)) as f64,
        offset_forward.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        offset_forward.as_ptr() as u32,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    w130_rotate(this + DBaseActor::OFFSET_MATRIX, FN_8016ECB0, angles[0]);

    let mut offset_back = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        FN_801C0BD0,
        read_f32(crate::platform::rel(0x80B3_2CE0)) as f64,
        -length as f64,
        read_f32(crate::platform::rel(0x80B3_2CE0)) as f64,
        offset_back.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
        offset_back.as_ptr() as u32,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    w130_rotate(this + DBaseActor::OFFSET_MATRIX, FN_8016EEF0, angles[2]);
    call2(FN_8016A170, (this + 0x6B8) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (this + 0x6B8) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (this + 0x6B8) as u32, 0);
    call3(W150_FN_8016A0F0, (this + 0x6B8) as u32, 2, 1);
}
