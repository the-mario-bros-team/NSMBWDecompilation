//! `daObjKinoko_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaObjKinoko};
use crate::game::layouts::{DActor, DaObjKinokoSlot};
use crate::game::layouts::{DaObjKinokoNode};


/// Allocates `0x650` bytes and constructs the actor whose vtable is
/// `0x80806B9C`, with three callback tables.
///
/// # Original
/// `FUN_80711E90`, `0x80711E90`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/80711e90_FUN_80711e90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020` and `0x802DC9A0` three
/// times; writes `+0x60`, `+0x394`, `+0x3B0`, `+0x3B4`, `+0x480` and
/// `+0x504`.
///
/// # Safety
/// The allocator, base constructor and callback-table builder must be
/// initialised.
///
/// # Confidence
/// high - allocation, vtable and all three table geometries are explicit;
/// the class identity is `// unknown:`.
pub unsafe fn class_init_80711e90() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x650) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_6B9C));
        abi_call1!(0x8006_9020, object + 0x394);
        DaObjKinoko::at(object).set_unk_3b0(0);
        // unknown: 0x802DC9A0 builds callback tables (stride 0x40 / 0x2C / 0x60).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3B4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x480,
            crate::platform::rel(0x806C_9590u32),
            0x8016_6A70,
            0x2C,
            3
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x504,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            3
        );
    }
    object
}

/// Resets the four 0x60-byte child slots of the block.
///
/// # Original
/// - Ghidra: `FUN_80712030` at `0x80712030` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712030_FUN_80712030.c`
///
/// # Arguments
/// * `actor` - owner of the four slots at `+0x504`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80` once per slot; the loop covers `+0x504..+0x624`.
///
/// # Safety
/// Every slot must be an initialised object.
///
/// # Confidence
/// high - the stride, the bound and the callee are literal; the callee's role is
/// `// unknown:`.
pub unsafe fn call_800dae80_on_kinoko_records_80712030(actor: usize) {
    let mut slot = actor + 0x504;
    while slot < actor + 0x624 {
        abi_call1!(0x800D_AE80, slot);
        slot += 0x60;
    }
}

/// Releases the four 0x60-byte child slots through virtual slot `+0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80712080` at `0x80712080` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712080_FUN_80712080.c`
///
/// # Arguments
/// * `actor` - owner of the four slots at `+0x504`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four virtual `+0x0C` calls on the slots themselves.
///
/// # Safety
/// Every slot must hold a valid vtable.
///
/// # Confidence
/// high - the loop body, stride and bound are literal.
pub unsafe fn call_vfunc_0c_on_kinoko_records_80712080(actor: usize) {
    let mut slot = actor + 0x504;
    while slot < actor + 0x624 {
        vmethod0(slot, 0x0C);
        slot += 0x60;
    }
}

/// Second reset pass over the four 0x60-byte child slots.
///
/// # Original
/// - Ghidra: `FUN_807120e0` at `0x807120E0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807120e0_FUN_807120e0.c`
///
/// # Arguments
/// * `actor` - owner of the four slots at `+0x504`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0` once per slot, in the same `+0x504..+0x624` window as
/// [`call_800dae80_on_kinoko_records_80712030`]; the two callees differ.
///
/// # Safety
/// Every slot must be an initialised object.
///
/// # Confidence
/// high - the stride, the bound and the callee are literal.
pub unsafe fn teardown_child_slots_807120e0(actor: usize) {
    let mut slot = actor + 0x504;
    while slot < actor + 0x624 {
        abi_call1!(0x800D_AED0, slot);
        slot += 0x60;
    }
}

/// Collects the player-slot mask of every actor attached to the four child slots.
///
/// The owner is the incoming `r3`. For each of the four `0x60`-byte records at
/// `+0x504` the attached list at `+0x10` is walked through its `+0x0C` links. An
/// attached object with kind byte `+0x38C == 1` contributes its character index
/// (byte returned by class virtual `+0x6C`) and, through `0x8012DBE0`, its
/// rider's index; kind `2` contributes its own index only. The mask is the
/// routine's `r3` return.
///
/// # Original
/// - Ghidra: `FUN_80712130` at `0x80712130` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712130_FUN_80712130.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `addi r28,r3,0x504` right after it consumes the incoming owner, and
///   the epilogue `bl` was being passed `mask`, which is simply the `r3` return
///   (`mr r3,r29` directly before it).
/// - Restored: the kind-`1` branch also requires `0x8013AAA0(object) == 0`
///   (`bl 0x8013AAA0` / `cmpwi r3,0` / `bne` past the bit set, `0x80712194`);
///   that gate was missing from the translated body.
///
/// # Arguments
/// - `owner`: the frame's current actor, incoming `r3`.
///
/// # Returns
/// The four-bit player mask.
///
/// # Side effects
/// Four lists are walked; each character index below `4` sets one bit.
///
/// # Safety
/// `owner`, all four records, every list node and every vtable must be live.
///
/// # Confidence
/// medium - the loops, the kind tests, the `0x8013AAA0` gate and the shift are
/// literal; only the physical meaning of the owner beyond its `+0x504` slot
/// walk is inferred.
pub unsafe fn collect_player_slot_mask_80712130(owner: usize) -> u32 {
    let mut mask = 0u32;
    let mut slot = owner + 0x504;
    while slot < owner + 0x624 {
        let mut node = DaObjKinokoSlot::at(slot as usize).unk_10() as usize;
        while node != 0 {
            let object = DaObjKinokoNode::at(node).unk_4() as usize;
            let kind = DActor::at(object).kind();
            if kind == 1 {
                // observed: the class vtable is read from +0x60 but the receiver
                // passed to slot +0x6C is the object itself.
                let vtable = platform::read_u32(object + DBase::OFFSET_VPTR) as usize;
                let name = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, object) as usize;
                let index = platform::read_u8(name) as i8 as i32;
                if (index as u32) < 4 && abi_call1!(0x8013_AAA0, object) == 0 {
                    mask |= 1u32 << index;
                    let rider = abi_call1!(0x8012_DBE0, object) as usize;
                    if rider != 0 {
                        let vtable = platform::read_u32(rider + DBase::OFFSET_VPTR) as usize;
                        let name =
                            abi_call1!(platform::read_u32(vtable + 0x6C) as usize, rider) as usize;
                        let index = platform::read_u8(name) as i8 as i32;
                        if (index as u32) < 4 {
                            mask |= 1u32 << index;
                        }
                    }
                }
            } else if kind == 2 {
                let vtable = platform::read_u32(object + DBase::OFFSET_VPTR) as usize;
                let name = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, object) as usize;
                let index = platform::read_u8(name) as i8 as i32;
                if (index as u32) < 4 {
                    mask |= 1u32 << index;
                }
            }
            node = DaObjKinokoNode::at(node).unk_c() as usize;
        }
        slot += 0x60;
    }
    mask
}

/// Rebuilds the block's `+0x7C` transform from its position and two angles.
///
/// # Original
/// - Ghidra: `FUN_80712610` at `0x80712610` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712610_FUN_80712610.c`
///
/// # Arguments
/// * `actor` - live block actor; position at `+0xAC`, angles at `+0x626` and
///   `+0x63A`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Builds the matrix at `+0x7C` with `0x801C0BD0`, applies the two halfword
/// angles with `0x8016ECB0`/`0x8016EEF0`, and hands the matrix to the part at
/// `+0x3B4` through `0x800BC6B0`.
///
/// # Safety
/// `actor`, the part at `+0x3B4` and the matrix scratch must be live.
///
/// # Confidence
/// high - the calls, offsets and the constant return are literal.
pub unsafe fn update_obj_kinoko_transform_80712610(actor: usize) -> u32 {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [DaObjKinoko::at(actor).unk_626()]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle.as_mut_ptr() as u32);
    let mut angle = crate::platform::GuestLocal::new( [DaObjKinoko::at(actor).unk_63a()]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle.as_mut_ptr() as u32);
    call_f32_u32x2(
        0x800B_C6B0,
        platform::read_f32(crate::platform::rel(0x807C_CB64)),
        (actor + 0x3B4) as u32,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    1
}

/// Loads the `obj_kinoko` model and binds its variant animation table.
///
/// # Original
/// - Ghidra: `FUN_80711f60` at `0x8071_1F60` (204 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80711f60_FUN_80711f60.c`
///
/// # Arguments
/// * `this` - mushroom actor; pane interface `+0x394`, model holder `+0x3B0`,
///   animation `+0x3B4`.
/// * `variant` - row index into the 24-byte `0x807C_CB00` clip table.
/// * `f1`, `f2`, `f3` - the three `f1`/`f2`/`f3` inputs the export prints as
///   `undefined8` parameters.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens and closes the `+0x394` pane, stores the BRRES handle at `+0x3B0`,
/// and binds the model at `+0x3B4`.
///
/// # Safety
/// `this` must be live, `0x8042_A038`/`0x8037_7C48` must be initialised, and
/// `variant < 0x100` so the clip-table row stays in range.
///
/// # Confidence
/// high - the three floats are saved/restored literally, `r4` is the variant
/// (`mulli 24`), the strings are `obj_kinoko`/`g3d/obj_kinoko.brres`, and the
/// pane/model calls use `this+0x394`/`+0x3B0`/`+0x3B4`.
pub unsafe fn load_kinoko_model_80711f60(this: usize, variant: u32, f1: f32, f2: f32, f3: f32) {
    abi_call5!(
        0x8006_90C0,
        this + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_6B90u32),
        crate::platform::rel(0x8080_6B78u32)
    );
    DaObjKinoko::at(this).set_unk_3b0(resource);

    let clips = crate::platform::rel(0x807C_CB00usize).wrapping_add(variant as usize * 24);
    call_f32x3_u32x4(
        0x800B_C2E0,
        f1,
        f2,
        f3,
        (this + 0x3B4) as u32,
        (this + 0x394) as u32,
        (this + DaObjKinoko::OFFSET_UNK_3B0) as u32,
        clips as u32,
    );

    abi_call1!(0x8006_90E0, this + 0x394);
}
