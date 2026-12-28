//! `daEnPataBlock_c`: 19 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80add260Byte, ActUnk80add260Cell, ActUnk80add260Holder};
use crate::game::layouts::{ActUnk80add350, DaEnPataBlockC};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnBlockMain, DaEnPataBlock, FBase};
use crate::game::layouts::{DaEnPataBlockContact};


/// Frame step that integrates the three offsets into the position block.
///
/// # Original
/// - Ghidra: `FUN_80ade300` at `0x80ADE300` (116 bytes)
/// - Symbol: `daEnPataBlock_c::executeState_Fly_Normal()`
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ade300_FUN_80ade300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the model node, `+0xE8..+0xF0` the three
///   offsets and `+0x888..+0x890` the accumulated position.
///
/// # Side effects
/// Runs the node's `+0x1C` slot, adds the three offsets and forwards to
/// `0x80ADDA40`.
///
/// # Safety
/// The `+0x6B8` node must be live.
///
/// # Confidence
/// high - one vtable call, three adds and one tail helper.
pub unsafe fn execute_state_fly_normal(this: usize) {
    let vtable = DaEnPataBlock::at(this).model_node() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32);
    DaEnPataBlock::at(this).accum_position().set_x(DaEnPataBlock::at(this).accum_position().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    DaEnPataBlockC::at(this).set_unk_88c(DaEnPataBlock::at(this).accum_position().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    DaEnPataBlockC::at(this).set_unk_890(DaEnPataBlock::at(this).accum_position().z() + crate::game::layouts::DBaseActor::at(this as usize).speed().z());
    call1(crate::platform::rel(W130_FN_80ADDA40), this as u32);
}

/// Frame step without the offset integration, byte-shorter sibling of
/// [`execute_state_fly_normal`].
///
/// # Original
/// - Ghidra: `FUN_80ade450` at `0x80ADE450` (68 bytes)
/// - Symbol: `daEnPataBlock_c::executeState_Fly_UpDown()`
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ade450_FUN_80ade450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the model node.
///
/// # Side effects
/// Runs the node's `+0x1C` slot and forwards to `0x80ADDA40`.
///
/// # Safety
/// The `+0x6B8` node must be live.
///
/// # Confidence
/// high - the whole body is those two calls.
pub unsafe fn execute_state_fly_up_down(this: usize) {
    let vtable = DaEnPataBlock::at(this).model_node() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32);
    call1(crate::platform::rel(W130_FN_80ADDA40), this as u32);
}

/// Steps `block_pata` and records whether the step decreased `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80ade3a0` at `0x80ADE3A0` (136 bytes)
/// - Symbol: `daEnPataBlock_c::executeState_Fly_8Loop()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ade3a0_FUN_80ade3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x6B8` is a sub-object holding its vtable at offset 0 and
///   `+0x348` receives the direction byte.
///
/// # Side effects
/// Runs sub-object slot `+0x1C`, calls `0x80ADDAC0(this)` and writes `+0x348`.
///
/// # Safety
/// The sub-object vtable must be live.
///
/// # Confidence
/// high - the dispatch, the before/after read of `+0xAC` and the `fcmpo`/`cror`
/// predicate are literal; the single `psq_st` pairs only spill `f31`.
pub unsafe fn execute_state_fly_8_loop(this: usize) {
    let sub_object = DaEnPataBlock::at(this).model_node() as usize;
    let _ = call1(
        FBase::at(sub_object).manager().connect_node().next() as usize,
        (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32,
    );

    let before = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let _ = call1(crate::platform::rel(W135_FN_80ADDAC0), this as u32);
    let delta = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - before;

    // observed: `fcmpo` + `cror 2,1,2` + `bne`; the byte is 1 unless
    // `delta >= 0.0`, which also covers the unordered (NaN) case.
    crate::game::layouts::DActor::at(this as usize).set_facing(u8::from(!(delta >= read_f32(crate::platform::rel(W135_DAT_80B30B38)))));
}


/// Fourth deleting destructor of the bucket, identical to [`destruct_and_free_when_flagged_80adbf70`].
///
/// # Original
/// - Ghidra: `FUN_80ade970` at `0x80ADE970` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ade970_FUN_80ade970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - the body is byte-identical to [`destruct_and_free_when_flagged_80adbf70`].
pub unsafe fn destroy_state_id_80ade970(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder in front of the `0x8E8` constructor.
///
/// # Original
/// - Ghidra: `FUN_80adea90` at `0x80ADEA90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adea90_FUN_80adea90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn call_interface_slot_18_80adea90(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80adeac0` at `0x80ADEAC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adeac0_FUN_80adeac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80adea90`].
pub unsafe fn call_interface_slot_24_80adeac0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// `block_pata` spawn entry.
///
/// # Original
/// - Ghidra: `FUN_80add350` at `0x80ADD350` (536 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add350_FUN_80add350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawned actor; `+4` is the spawn task word, `+0x38F`/`+0x38D`
///   the scene and air/sea bytes, `+0x790` the contact slot, `+0x734` the
///   effect slot and `+0x6B8` the model holder.
///
/// # Returns
/// `1` on the spawn path, `0` when the ground query reports the cell occupied.
///
/// # Side effects
/// Sets `+0xB4 = 500`, runs the model binder, writes the scale/offset block,
/// installs the three contact callbacks at `0x80ADDB40`/`0x80ADDBD0`/
/// `0x80ADDD10`, binds the `fly_sea`/`fly_normal` clip and forwards the state
/// token through `0x80ADDA10`.
///
/// # Safety
/// The stage pointer at `0x80429DD0`, the archive handle used by
/// `0x80ADD570` and the callback trio must be live.
///
/// # Confidence
/// medium - every operand and store is literal, but the two floats copied from
/// `0x8042BB08`/`0x8042BB0C` live in `main.dol` and their values are outside
/// this REL. The `+0x348` byte is `(task >> 8) & 1` (`rlwinm r11,r0,24,31,31`).
pub unsafe fn setup_pata_block_80add350(this: usize) -> i32 {
    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let hit = call4(
        W130_FN_80077810,
        platform::read_u32(W130_PTR_80429DD0),
        (x as i32 as u32) & 0xFFFF,
        ((-y) as i32 as u32) & 0xFFFF,
        platform::read_u8(W130_PTR_EXT_80429D28) as u32,
    );
    if hit != 0 {
        call1(W130_FN_80162510, this as u32);
        return 0;
    }

    DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W130_DAT_80B30B30)));
    call1(crate::platform::rel(W130_FN_80ADD570), this as u32);

    let task = FBase::at(this).params();
    let one = read_f32(crate::platform::rel(W130_DAT_80B30B34));
    let zero = read_f32(crate::platform::rel(W130_DAT_80B30B38));
    DBaseActor::at(this).scale().set_x(one);
    DBaseActor::at(this).scale().set_y(one);
    DBaseActor::at(this).scale().set_z(one);
    DActor::at(this).visible_offset().set_x(zero);
    DActor::at(this).visible_offset().set_y(read_f32(crate::platform::rel(W130_DAT_80B30B3C)));
    DActor::at(this).visible_size().set_x(zero);
    DActor::at(this).visible_size().set_y(zero);
    DActor::at(this).unk_328().set_x(read_f32(W130_DAT_EXT_8042BB08));
    DActor::at(this).unk_328().set_y(read_f32(W130_DAT_EXT_8042BB0C));
    DActor::at(this).set_facing(((task >> 8) & 1) as u8);
    DaEnPataBlock::at(this).set_effect_kind(task & 0xF);

    // 0x80ADD474: both position triples are copies of `+0xAC..+0xB4`.
    let z = DBaseActor::at(this).pos().z();
    DaEnPataBlock::at(this).accum_position().set_x(x);
    DaEnPataBlock::at(this).accum_position().set_y(y);
    DaEnPataBlock::at(this).accum_position().set_z(z);
    DaEnPataBlock::at(this).rest_position().set_x(x);
    DaEnPataBlock::at(this).rest_position().set_y(y);
    DaEnPataBlock::at(this).rest_position().set_z(z);

    let _ = call12_f64x4(
        W130_FN_8007FA40,
        read_f32(crate::platform::rel(W130_DAT_80B30B40)) as f64,
        read_f32(crate::platform::rel(W130_DAT_80B30B44)) as f64,
        read_f32(crate::platform::rel(W130_DAT_80B30B44)) as f64,
        read_f32(crate::platform::rel(W130_DAT_80B30B40)) as f64,
        (this + 0x790) as u32,
        this as u32,
        crate::platform::rel(W130_FN_80ADDB40) as u32,
        crate::platform::rel(W130_FN_80ADDBD0) as u32,
        crate::platform::rel(W130_FN_80ADDD10) as u32,
        1,
        0,
        0,
    );
    DaEnPataBlock::at(this).set_unk_860(0x260);
    call1(W130_FN_8007F900, (this + 0x790) as u32);

    let sea = call2_f64_2u32(
        W130_FN_80075270,
        x as f64,
        y as f64,
        DActor::at(this).layer() as u32,
        0,
    );
    let clip = if sea == 0 {
        crate::platform::rel(W130_STR_FLY_NORMAL)
    } else {
        crate::platform::rel(W130_STR_FLY_SEA)
    };
    call3_f64(
        crate::platform::rel(W130_FN_80ADE240),
        read_f32(crate::platform::rel(W130_DAT_80B30B38)) as f64,
        this as u32,
        clip,
    );

    // 0x80ADD4F4: effect slot, then the cell index from `(task >> 12) & 3`.
    call3(W130_FN_80166F40, (this + 0x734) as u32, 1, 0);
    call3_f64(
        W130_FN_80169F80,
        read_f32(crate::platform::rel(W130_DAT_80B30B38)) as f64,
        (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32,
        (this + 0x734) as u32,
    );
    let cell = (task >> 12) & 3;
    call3_f64(
        W130_FN_80166EF0,
        (cell as f32) as f64,
        (this + 0x734) as u32,
        0,
    );
    call3_f64(
        W130_FN_80166F10,
        read_f32(crate::platform::rel(W130_DAT_80B30B38)) as f64,
        (this + 0x734) as u32,
        0,
    );
    call1(crate::platform::rel(W130_FN_80ADDA10), this as u32);
    1
}

/// `block_pata` model binder.
///
/// # Original
/// - Ghidra: `FUN_80add570` at `0x80ADD570` (280 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add570_FUN_80add570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x698` is the archive chunk, `+0x6B4` the model,
///   `+0x6B8` the model node holder, `+0x6F8` the `fly_normal` animation holder
///   and `+0x734` the clip-group holder.
///
/// # Side effects
/// Opens the archive chunk, loads `g3d/block_pata.brres`, binds the
/// `block_pata` node, then binds the `fly_normal` clip to `+0x6F8` and its clip
/// group to `+0x734`.
///
/// # Safety
/// The archive handle at `0x8042A038` and the resource word at `0x80377C48`
/// must be live.
///
/// # Confidence
/// high - the three strings, the two holder layouts and every call argument are
/// literal; the two stack blocks are passed as `&block[1]`/`&block[0]` exactly
/// as the `addi r4/r5` pairs show.
pub unsafe fn bind_pata_model_80add570(this: usize) {
    call5(
        W130_FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W130_PTR_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W130_FN_800DF180,
        platform::read_u32(W130_PTR_8042A038) + 4,
        // observed 0x80ADD5B4 / 0x80ADD5BC: r4 is the name, r5 the path.
        crate::platform::rel(W130_STR_BLOCK_PATA),
        crate::platform::rel(W130_STR_BLOCK_PATA_BRRES),
    );
    DaEnPataBlock::at(this).set_model(model);

    let mut node = crate::platform::GuestLocal::new( [call2(W130_FN_80239E30, (this + DaEnPataBlock::OFFSET_MODEL) as u32, crate::platform::rel(W130_STR_BLOCK_PATA))]);
    call6(
        W130_FN_80169D90,
        (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0x23,
        1,
        0,
    );
    call1(W130_FN_80064BF0, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32);

    // 0x80ADD604: the clip word and the node share one two-word block; the
    // callee gets `&block[1]` first and `&block[0]` second.
    let clip = call2(W130_FN_8023A0B0, (this + DaEnPataBlock::OFFSET_MODEL) as u32, crate::platform::rel(W130_STR_FLY_NORMAL));
    let mut pair = crate::platform::GuestLocal::new( [clip, node[0]]);
    call5(
        W130_FN_801650D0,
        (this + 0x6F8) as u32,
        (pair.as_mut_ptr() as usize + 4) as u32,
        pair.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0,
    );

    let group = call2(W130_FN_8023A200, (this + DaEnPataBlock::OFFSET_MODEL) as u32, crate::platform::rel(W130_STR_BLOCK_PATA));
    DaEnPataBlock::at(this).set_clip_group(group);
    let mut second = crate::platform::GuestLocal::new( [group, node[0]]);
    call6(
        W130_FN_80166830,
        (this + 0x734) as u32,
        (second.as_mut_ptr() as usize + 4) as u32,
        second.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0,
        1,
    );
    call1(W130_FN_800690E0, (this + 0x698) as u32);
}

/// `block_pata` clip binder.
///
/// # Original
/// - Ghidra: `FUN_80ade240` at `0x80ADE240` (124 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ade240_FUN_80ade240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B4` is the model, `+0x6B8` the model node holder
///   and `+0x6F8` the animation holder.
/// - `clip`: the clip name word (`fly_sea` or `fly_normal` in this lane's
///   caller).
/// - `blend`: the blend value forwarded to `0x80169F80`.
///
/// # Side effects
/// Resolves the clip on the model, binds it to `+0x6F8`, forwards the blend and
/// sets the `1.0` blend on the holder.
///
/// # Safety
/// The model and both holders must be live.
///
/// # Confidence
/// high - the four calls are literal. Ghidra's two-argument declaration drops
/// `r4`, but the stream keeps the incoming clip word in `r4` for `0x8023A0B0`
/// (only `r3` is rewritten at `0x80ADE260`).
pub unsafe fn bind_pata_clip_80ade240(this: usize, clip: u32, blend: f32) {
    let mut name = crate::platform::GuestLocal::new( [call2(W130_FN_8023A0B0, (this + DaEnPataBlock::OFFSET_MODEL) as u32, clip)]);
    call4(
        W130_FN_801651F0,
        (this + 0x6F8) as u32,
        (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32,
        name.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W130_FN_80169F80,
        blend as f64,
        (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32,
        (this + 0x6F8) as u32,
    );
    call2_f64(
        W130_FN_801680E0,
        read_f32(crate::platform::rel(W130_DAT_80B30B34)) as f64,
        (this + 0x6F8) as u32,
    );
}

/// First `0x8007FA40` contact callback of the `block_pata` actor.
///
/// # Original
/// - Ghidra: `FUN_80addb40` at `0x80ADDB40` (144 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80addb40_FUN_80addb40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `block_pata` actor (incoming `r3`).
/// - `contact`: the contacting object (incoming `r4`); `+8` is its type word
///   and `+0x60` its class vtable.
///
/// # Side effects
/// When the contact is type `0xD` and owns node `0x1C` or `0x1F`, copies the
/// `vt[0x6C]` byte into `actor + 0x38D` and calls `0x80ADDE10(actor, 1)`.
///
/// # Safety
/// `contact` and its vtable must be live.
///
/// # Confidence
/// high - the type test, both node ids and the flag `1` are literal.
pub unsafe fn assign_pata_owner_80addb40(actor: usize, contact: usize) {
    if (FBase::at(contact).profile_name() as i16) != 0xD {
        return;
    }
    if call2(W130_FN_80056CF0, contact as u32, 0x1C) == 0
        && call2(W130_FN_80056CF0, contact as u32, 0x1F) == 0
    {
        return;
    }
    let vtable = platform::read_u32(contact + DBase::OFFSET_VPTR) as usize;
    let byte = call1(platform::read_u32(vtable + 0x6C) as usize, contact as u32) as usize;
    DActor::at(actor).set_owner_player((ActUnk80add260Byte::at(byte).unk_0()) as i8);
    call2(crate::platform::rel(W130_FN_80ADDE10), actor as u32, 1);
}

/// Second `0x8007FA40` contact callback of the `block_pata` actor.
///
/// # Original
/// - Ghidra: `FUN_80addbd0` at `0x80ADDBD0` (308 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80addbd0_FUN_80addbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `block_pata` actor (incoming `r3`).
/// - `contact`: the contacting object; `+8` its type, `+0xEC` its speed,
///   `+0x60` its vtable.
///
/// # Side effects
/// When the contact is type `0xD` and the speed test on `+0xEC` passes, copies the
/// `vt[0x6C]` byte of the contact into `actor + 0x38D`. With node `0x45` present the
/// test reads the `0x8013AAA0` owner's `+0xEC`, and the byte comes from the owner when
/// the contact's vtable slot `0xE0` returns nonzero, else from the contact; then calls
/// `0x80ADDE10(actor, 0)`.
///
/// # Safety
/// The contact and its optional owner object must be live.
///
/// # Confidence
/// high - the sentinel `-1`, both speed tests and the owner branch are literal.
pub unsafe fn pick_pata_owner_80addbd0(actor: usize, contact: usize) {
    if (FBase::at(contact).profile_name() as i16) != 0xD {
        return;
    }
    let mut byte: i8 = -1;
    if call2(W130_FN_80056CF0, contact as u32, 0x45) == 0 {
        if read_f32(crate::platform::rel(W130_DAT_80B30B38)) < DBaseActor::at(contact).speed().y() {
            let vtable = platform::read_u32(contact + DBase::OFFSET_VPTR) as usize;
            let cell = call1(platform::read_u32(vtable + 0x6C) as usize, contact as u32) as usize;
            byte = ActUnk80add260Cell::at(cell).unk_0() as i8;
        }
    } else {
        let owner = call1(W130_FN_8013AAA0, contact as u32) as usize;
        if owner == 0 {
            return;
        }
        if read_f32(crate::platform::rel(W130_DAT_80B30B38)) < DBaseActor::at(owner).speed().y() {
            let vtable = platform::read_u32(contact + DBase::OFFSET_VPTR) as usize;
            let pick_owner = call1(
                platform::read_u32(vtable + 0xE0) as usize,
                contact as u32,
            ) != 0;
            let source = if pick_owner { owner } else { contact };
            let vtable = platform::read_u32(source + DBase::OFFSET_VPTR) as usize;
            let cell = call1(platform::read_u32(vtable + 0x6C) as usize, source as u32) as usize;
            byte = ActUnk80add260Cell::at(cell).unk_0() as i8;
        }
    }
    if byte >= 0 {
        DActor::at(actor).set_owner_player((byte as u8) as i8);
        call2(crate::platform::rel(W130_FN_80ADDE10), actor as u32, 0);
    }
}

/// Third `0x8007FA40` contact callback of the `block_pata` actor.
///
/// # Original
/// - Ghidra: `FUN_80addd10` at `0x80ADDD10` (256 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80addd10_FUN_80addd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `block_pata` actor (incoming `r3`).
/// - `contact`: the contacting object; `+0x120` its flag word, `+0x175` a
///   state byte, `+8` its type and `+0x394` its kind-test owner.
///
/// # Side effects
/// Copies the `vt[0x6C]` byte of the contact into `actor + 0x38D` and calls
/// `0x80ADDE10(actor, 0)` when bit `0x800` of the flag word is set, `0x80065FC0` reports
/// no hit, and the state byte is 9. Otherwise (bit clear, a hit, or state byte not 9)
/// it fires only for types `0x36..0x3A` when the `0x80353A64` kind test matches.
///
/// # Safety
/// The contact, its `+0x394` owner and both vtables must be live.
///
/// # Confidence
/// high - the three-way guard, the type window and the kind test are literal.
pub unsafe fn assign_pata_owner_guarded_80addd10(actor: usize, contact: usize) {
    let flags = DaEnPataBlockContact::at(contact).unk_120();
    let guarded = (flags & 0x800) == 0
        || call2(W130_FN_80065FC0, contact as u32, 0) != 0
        || (DaEnPataBlockContact::at(contact).unk_175()) != 9;

    let mut fire = false;
    if guarded {
        let kind = DaEnPataBlockContact::at(contact).unk_8().wrapping_sub(0x36);
        if kind < 5 {
            let holder = DaEnPataBlockContact::at(contact).unk_394() as usize;
            let owner =
                call1(ActUnk80add260Holder::at(holder).unk_28() as usize, (contact + DaEnPataBlockContact::OFFSET_UNK_394) as u32) as usize;
            let matched = call2(
                platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
                owner as u32,
                W130_TOKEN_EXT_80353A64,
            );
            fire = matched != 0;
        }
    } else {
        fire = true;
    }

    if fire {
        let vtable = DaEnPataBlockContact::at(contact).unk_60() as usize;
        let cell = call1(platform::read_u32(vtable + 0x6C) as usize, contact as u32) as usize;
        DActor::at(actor).set_owner_player((ActUnk80add260Cell::at(cell).unk_0()) as i8);
        call2(crate::platform::rel(W130_FN_80ADDE10), actor as u32, 0);
    }
}

/// State dispatch of the `block_pata` actor.
///
/// # Original
/// - Ghidra: `FUN_80adda10` at `0x80ADDA10` (36 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80adda10_FUN_80adda10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+4` is the task word (bits 4..5 select the state) and
///   `+0x60` the class vtable.
///
/// # Side effects
/// Tail-calls the `+0xD4` class slot with the token selected from the four-word
/// table at `0x80B5F210`.
///
/// # Safety
/// The `+0x60` vtable must be live.
///
/// # Confidence
/// high - the raw words are `lwz`/`addis`/`addi`/`rlwinm 30,28,29`/`lwzx`/
/// `bctr`; the mask selects `((task >> 4) & 3) * 4` bytes of the in-REL table.
/// Ghidra's "could not recover jumptable" warning is that `lwzx`.
pub unsafe fn dispatch_pata_state_80adda10(this: usize) {
    let vtable = platform::read_u32(this + DBase::OFFSET_VPTR) as usize;
    let index = (((FBase::at(this).params() >> 4) & 3) * 4) as usize;
    let token = platform::read_u32(crate::platform::rel(W130_TABLE_80B5F210) + index);
    let _ = call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        token,
    );
}

/// Transform refresh of the `block_pata` model node.
///
/// # Original
/// - Ghidra: `FUN_80add930` at `0x80ADD930` (220 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add930_FUN_80add930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` is the position, `+0x100..+0x104` the
///   three angles, `+0xDC` the orientation block and `+0x6B8` the model node.
///
/// # Side effects
/// Builds `+0x7C` from the position and angles, then copies it into `+0x6B8`,
/// concatenates the `+0xDC` orientation and resets the node.
///
/// # Safety
/// The node at `+0x6B8` must be live.
///
/// # Confidence
/// high - the three rotation calls, the orientation source and the reset are
/// literal.
pub unsafe fn rebuild_pata_matrix_80add930(this: usize) {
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
        W130_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        W130_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016EDD0, angles[1]);
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016ECB0, angles[0]);
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016EEF0, angles[2]);
    call2(W130_FN_8016A170, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    call2(W130_FN_8016A150, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    call2(W130_FN_8016A1A0, (this + DaEnPataBlock::OFFSET_MODEL_NODE) as u32, 0);
}

/// `0x898`-byte constructor of the `block_pata` actor family.
///
/// # Original
/// - Ghidra: `FUN_80add260` at `0x80ADD260` (240 bytes)
/// - Symbol: `daEnPataBlock_c_classInit()`
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add260_FUN_80add260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Installs the base vtable, the contact slot at `+0x534`, the archive chunk at
/// `+0x698`, the model holder at `+0x6B8`, the animation holder at `+0x6F8`
/// (twice: the `0x80B330E0` vtable after the constructor), the effect slot at
/// `+0x734`, the grid record at `+0x760` and the second contact slot at
/// `+0x790`.
///
/// # Safety
/// The allocator and every sub-object constructor must be available.
///
/// # Confidence
/// high - every field and vtable word is literal. `0x80094E80` is called with
/// `r3 = this` even though Ghidra prints no argument: the stream sets `r3` once
/// at `0x80ADD284` and never reloads it before the call at `0x80ADD28C`.
pub unsafe fn class_init_80add260() -> usize {
    let actor = call1(W130_FN_801628C0, 0x898) as usize;
    if actor == 0 {
        return 0;
    }
    call1(W130_FN_80094E80, actor as u32);
    platform::write_u32(actor + DBase::OFFSET_VPTR, W130_VT_80301EA8);
    call1(W130_FN_8007F7A0, (actor + 0x534) as u32);
    platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W130_VT_80B5F220));
    call1(W130_FN_80069020, (actor + 0x698) as u32);
    DaEnPataBlock::at(actor).set_model(0);
    call1(W130_FN_80169CD0, (actor + DaEnPataBlock::OFFSET_MODEL_NODE) as u32);
    call1(W130_FN_80168D10, (actor + DaEnPataBlock::OFFSET_UNK_6F8) as u32);
    DaEnPataBlock::at(actor).set_unk_6f8(crate::platform::rel(W130_VT_80B330E0));
    DaEnPataBlock::at(actor).set_clip_group(0);
    DaEnPataBlock::at(actor).set_unk_734(W130_VT_803295D8);
    DaEnPataBlock::at(actor).set_unk_738(0);
    DaEnPataBlock::at(actor).set_unk_73c(0);
    call1(W130_FN_8016A5E0, (actor + 0x740) as u32);
    DaEnPataBlock::at(actor).set_unk_734(W130_VT_80329548);
    DaEnPataBlock::at(actor).set_unk_75c(0);
    call1(W130_FN_800145B0, (actor + 0x760) as u32);
    DaEnPataBlock::at(actor).set_list_node(0);
    DaEnPataBlock::at(actor).set_unk_788(0);
    DaEnPataBlock::at(actor).set_bob_phase(0);
    call1(W130_FN_8007F7A0, (actor + 0x790) as u32);
    DaEnPataBlock::at(actor).set_unk_874(0);
    actor
}

// --- 126b.7 `0x80ADDA40` `block_pata` position commit ------------------------

/// Commits the `+0x888` block to the actor position with a `16.0` vertical bob.
///
/// `+0x78C` advances `0x200` and its new value feeds `16.0 * sin`. x and z are
/// plain copies of `+0x888`/`+0x890`; y is `+0x88C + 16.0 * sin`. The three
/// stores are ordered x, z, y.
///
/// # Original
/// - Ghidra: `FUN_80adda40` at `0x80ADDA40` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adda40_FUN_80adda40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `block_pata` actor; `+0x78C` the `s16` height phase,
///   `+0x888/+0x88C/+0x890` the source x/y/z.
///
/// # Side effects
/// Writes `+0x78C` and the position `+0x0AC/0x0B0/0x0B4`; calls `0x80237BD0`.
///
/// # Safety
/// None beyond the `this` pointer.
///
/// # Confidence
/// high - the unconditional `0x200` step, the `16.0` amplitude, both copies and
/// the store order are literal; the `qr3` load is the pinned u16 widen.
pub unsafe fn update_pata_bob_80adda40(this: usize) {
    let phase = DaEnPataBlock::at(this).bob_phase().wrapping_add(0x200);
    DaEnPataBlock::at(this).set_bob_phase((phase as u16) as i16);
    let bob = w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W144_F32_80B30B50)));

    DBaseActor::at(this).pos().set_x(DaEnPataBlock::at(this).accum_position().x());
    ActUnk80add350::at(this).set_unk_b4(DaEnPataBlock::at(this).accum_position().z());
    ActUnk80add350::at(this).set_unk_b0(DaEnPataBlock::at(this).accum_position().y() + read_f32(crate::platform::rel(W130_DAT_80B30B3C)) * bob);
}

// --- 126b.8 `0x80ADDAC0` `block_pata` height spring --------------------------

/// Publishes the `block_pata` height spring, then runs the position commit.
///
/// Both phases advance unconditionally (`+0x78C` by `0x200`, `+0x78E` by
/// `0x100`), but only `+0x78E` feeds this body:
/// `+0x888 = +0x87C + 36.0 * sin`. The tail call to [`update_pata_bob_80adda40`] then
/// advances `+0x78C` a second time and writes the final position.
///
/// # Original
/// - Ghidra: `FUN_80addac0` at `0x80ADDAC0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80addac0_FUN_80addac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `block_pata` actor; `+0x78C`/`+0x78E` the `s16` phases,
///   `+0x87C` the spring base, `+0x888` the height output.
///
/// # Side effects
/// Writes `+0x78C`, `+0x78E`, `+0x888`; calls `0x80237BD0` and [`update_pata_bob_80adda40`].
///
/// # Safety
/// None beyond the `this` pointer.
///
/// # Confidence
/// high - both steps, the `36.0` amplitude and the tail call are literal; the
/// double advance of `+0x78C` (once here, once in the tail) is part of the
/// original contract.
pub unsafe fn update_pata_spring_80addac0(this: usize) {
    DaEnPataBlock::at(this).set_bob_phase((DaEnPataBlock::at(this).bob_phase().wrapping_add(0x200)) as i16);
    let phase = DaEnPataBlock::at(this).spring_phase().wrapping_add(0x100);
    DaEnPataBlock::at(this).set_spring_phase((phase as u16) as i16);

    let spring = DaEnPataBlock::at(this).rest_position().x()
        + read_f32(crate::platform::rel(W144_F32_80B30B54))
            * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W144_F32_80B30B50)));
    DaEnPataBlock::at(this).accum_position().set_x(spring);

    crate::platform::in_frame(crate::platform::rel(0x80AD_DA40u32), || update_pata_bob_80adda40(this));
}

// --- 130b.3 `0x80ADDE10` bubble/impact state entry --------------------------

/// Shared "enter the hurt/knockback state" body of the bubble actor family.
///
/// The body refuses to run while any of the three state tokens
/// `0x80352A34`/`0x80352A74`/`0x80B76DA8` is registered, latches `+0x390`,
/// emits the `0xB` cell effect when `+0x878` selects it, calls the paired
/// impact body [`create_pata_block_item_80ade060`], re-links the `+0x784`
/// record to the current cell object, writes the `+0x760` position record with
/// its `50`-frame timer, and switches to `0x80352A34` or `0x80352A74` from the
/// `variant` argument.
///
/// # Original
/// - Ghidra: `FUN_80adde10` at `0x80ADDE10` (580 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adde10_FUN_80adde10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` state holder, `+0x878` effect kind,
///   `+0x87C`/`+0x880` effect position, `+0x38F` owner byte, `+0x784` list node.
/// - `variant`: `r4`; `0` selects `0x80352A34`, any other value `0x80352A74`.
///
/// # Side effects
/// Writes `+0x390`, `+0x768`, `+0x76C..+0x774` and the tilt triple; re-links a
/// list node; calls `0x800777B0`, `0x80022600`-style record plumbing and the
/// class `+0xD4` slot.
///
/// # Safety
/// `this`, the state holder and the cell global must be live.
///
/// # Confidence
/// high - the three guards, both `8.0` biases and the two state tokens are
/// literal; the `(u16)(s32)` casts are the two `fctiwz` truncations.
pub unsafe fn enter_pata_hit_state_80adde10(this: usize, variant: u32) {
    for token in [0x8035_2A34, 0x8035_2A74, crate::platform::rel(0x80B7_6DA8u32)] {
        let manager = this + crate::game::layouts::DActorState::OFFSET_STATE_MGR;
        let vtable = platform::read_u32(manager) as usize;
        let state = crate::platform::call1(platform::read_u32(vtable + 0x28) as usize, manager as u32);
        let state_vtable = platform::read_u32(state as usize) as usize;
        if call2(platform::read_u32(state_vtable + 0x14) as usize, state, token) != 0 {
            return;
        }
    }

    DActor::at(this).set_unk_390(true);

    if DaEnPataBlock::at(this).effect_kind() == 0xB {
        let x = (DaEnPataBlock::at(this).rest_position().x() as i32 as u16) as u32;
        let y = ((-DaEnPataBlock::at(this).rest_position().y()) as i32 as u16) as u32;
        call4(
            0x8007_77B0,
            platform::read_u32(DAT_80429DD0),
            x,
            y,
            DActor::at(this).layer() as u32,
        );
    }

    call2(crate::platform::rel(0x80AD_E060), this as u32, variant);

    w148_relink(DAT_80429DD0, this + DaEnPataBlock::OFFSET_LIST_NODE);
    call2(
        0x8001_4820,
        call2(
            0x8007_8520,
            DaEnPataBlock::at(this).list_node(),
            0,
        ),
        (this + 0x760) as u32,
    );

    let bias = read_f32(crate::platform::rel(0x80B3_0B44));
    DaEnPataBlock::at(this).set_unk_768(50);
    DaEnPataBlock::at(this).record_position().set_x(DBaseActor::at(this).pos().x() - bias);
    DaEnPataBlock::at(this).record_position().set_y(-(DBaseActor::at(this).pos().y() + bias));
    DaEnPataBlock::at(this).record_position().set_z(DBaseActor::at(this).pos().z());

    let zero = platform::read_u32(crate::platform::rel(0x80B3_0B38));
    DBaseActor::at(this).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(this).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(this).speed().set_z(f32::from_bits(zero));

    switch_state(
        this,
        if variant == 0 {
            0x8035_2A34
        } else {
            0x8035_2A74
        },
    );
}

// --- 134b.6 `0x80ADE060` impact effect record --------------------------------

/// Emits the impact effect record for the actor's current position.
///
/// The record is `{f32 x, f32 y - 8.0, f32 z + 16.0, u8 kind from +0x38D,
/// 3 pad, u32 id, flags[3]}`. The id comes from the `0x80B30AF0` table
/// `{0x11, 1, 2, 3, 4, 5, 6, 7}` indexed by `+0x878`. With two or more
/// players and a selector other than `1` the multi-player call is used with
/// `players - 1`; otherwise the single-player call is used. `+0x68D` is set to
/// `mode + 2` first.
///
/// # Original
/// - Ghidra: `FUN_80ade060` at `0x80ADE060` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ade060_FUN_80ade060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the effect owner; `+0xAC`/`+0xB0`/`+0xB4` position, `+0x38D`
///   kind byte, `+0x878` effect selector, `+0x68D` mode byte.
/// - `mode`: small mode value stored as `mode + 2`.
///
/// # Side effects
/// Writes `+0x68D` and hands a 24-byte record to `0x80022810` or `0x80022B10`.
///
/// # Safety
/// `+0x878` must stay inside the eight-entry id table.
///
/// # Confidence
/// medium - the record layout, the id table and the `8`/`16` offsets are
/// literal; `0x80022810`/`0x80022B10` are outside this REL and only their
/// argument shape is established, with `r6`/`r7` staged explicitly.
pub unsafe fn create_pata_block_item_80ade060(actor: usize, mode: i8) {
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(W152_F32_80B30B44));
    let z = DBaseActor::at(actor).pos().z() + read_f32(crate::platform::rel(W152_F32_80B30B3C));

    let players = call0_ret_u32(W152_FN_8005FEF0);
    let selector = DaEnPataBlock::at(actor).effect_kind();
    let id = crate::game::layouts::W152U3280b30af0Record::at(crate::platform::rel(W152_U32_80B30AF0)).entry(selector as usize);
    DaEnBlockMain::at(actor).set_move_dir(mode.wrapping_add(2) as u8);

    let mut record = crate::platform::GuestLocal::new( [0u8; 24]);
    record[0..4].copy_from_slice(&x.to_bits().to_be_bytes());
    record[4..8].copy_from_slice(&y.to_bits().to_be_bytes());
    record[8..12].copy_from_slice(&z.to_bits().to_be_bytes());
    record[12] = DActor::at(actor).owner_player() as u8;
    record[16..20].copy_from_slice(&id.to_be_bytes());

    if selector == 1 || players < 2 {
        // observed: the single-player record leaves all three flag bytes zero.
        call5(
            W152_FN_80022810,
            actor as u32,
            record.as_ptr() as u32,
            0,
            id,
            0,
        );
    } else {
        record[20] = 1;
        record[21] = 1;
        call5(
            W152_FN_80022B10,
            actor as u32,
            record.as_ptr() as u32,
            players - 1,
            0,
            1,
        );
    }
}
