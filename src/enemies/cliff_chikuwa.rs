//! `daEnCliffChikuwa_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgListNode, CliffChikuwaChild, DActor, DaEnCliffChikuwa};

/// Module data at `0x80B2_C268`.
const DATA_80B2C268: usize = 0x80B2_C268;
/// Module data at `0x80B2_C2A0`.
const DATA_80B2C2A0: usize = 0x80B2_C2A0;
/// Module data at `0x80B7_0618`.
const TOKEN_80B70618: u32 = 0x80B7_0618;
/// Module data at `0x80B2_C26C`.
const F32_80B2C26C: usize = 0x80B2_C26C;
/// Module data at `0x80B2_C268`.
const F32_80B2C268: usize = 0x80B2_C268;
/// Module data at `0x8042_A200`.
const DATA_8042A200: usize = 0x8042_A200;
/// Module data at `0x80B2_C28C`.
const DATA_80B2C28C: usize = 0x80B2_C28C;
/// Module data at `0x80B2_C290`.
const F32_80B2C290: usize = 0x80B2_C290;
/// Module data at `0x80B7_0658`.
const STATE_80B70658: usize = 0x80B7_0658;
/// Module data at `0x80B2_C298`.
const F32_80B2C298: usize = 0x80B2_C298;
/// Module data at `0x80B2_C29C`.
const F32_80B2C29C: usize = 0x80B2_C29C;
/// Module data at `0x80B7_0698`.
const STATE_80B70698: usize = 0x80B7_0698;
/// Module data at `0x8037_7C48`.
const WORD_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B3_E410`.
const STR_LIFT_RAKKA_ASHIBA: u32 = 0x80B3_E410;
/// Module data at `0x80B3_E3F4`.
const STR_G3D_LIFT_RAKKA_ASHIBA: u32 = 0x80B3_E3F4;
/// Module data at `0x80B2_C26C`.
const DATA_80B2C26C: usize = 0x80B2_C26C;


/// Ramps `+0xDC` by `0.05` per frame, clamps it at `1.0` and fires the `+0xD4`
/// callback at the ceiling.
///
/// # Original
/// - Ghidra: `FUN_80a398c0` at `0x80A398C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a398c0_FUN_80a398c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xDC` is the ramp, `+0x5B0` the motion-record block,
///   `+0x60` the class vtable and `+0xE0`/`+0xE4` the two mirrors.
///
/// # Side effects
/// Writes `+0xDC`, `+0xE0` and `+0xE4`; at the ceiling also resets `+0x5B0` and
/// dispatches vtable `+0xD4` with the `main.dol` token `0x80B70618`.
///
/// # Safety
/// The class vtable and the motion block must be live.
///
/// # Confidence
/// high - the `fcmpo`/`cror 2,1,2`/`bne` idiom is `>=` (and unordered is
/// skipped), and the two trailing stores reload `+0xDC` after the merge.
pub unsafe fn da_en_cliff_chikuwa_execute_state_zoom_up(this: usize) {
    let cliff_chikuwa = DaEnCliffChikuwa::at(this);
    let ceiling = read_f32(crate::platform::rel(DATA_80B2C268));
    let value = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(crate::platform::rel(DATA_80B2C2A0));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(value);

    if ceiling <= value {
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(ceiling);
        let _ = call1(W136_FN_800DAE80, cliff_chikuwa.unk_5b0_addr());
        let _ = call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(TOKEN_80B70618),
        );
    }

    // observed: the stream reloads `+0xDC` here, so both mirrors receive the
    // final (clamped or incremented) value.
    let final_value = crate::game::layouts::DBaseActor::at(this as usize).scale().x();
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(final_value);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(final_value);
}

// --- 128d.2 `0x80A39650` `brakesmoke` warning step ---------------------------

/// Steps the `brakesmoke` warning state: clip choice, timer and side flip.
///
/// With no hit child ([`cliff_chikuwa_has_player_or_yoshi_occupant_80a395a0`]) the body seeds `+0x624 = 16`,
/// `+0x620 = 0x5A`, clears the facing and the side words and holds the resting
/// clip. Otherwise it holds the `1.0` clip, counts both timers down, calls
/// [`cliff_chikuwa_toggle_61c_and_value_on_frame_bit_2_80a39560`] above one, and while `+0x620 < 0x10` flips the side every
/// second frame through the `0x80B2C28C` halfword table. At `0x620 == 0` it
/// seeds the `-0.1875` fall speed and switches to `0x80B70658`.
///
/// # Original
/// - Ghidra: `FUN_80a39650` at `0x80A39650` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39650_FUN_80a39650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0x584` the clip holder, `+0x620` the
///   warning timer, `+0x624` the state timer, `+0x104` the side halfword,
///   `+0x114` the fall speed, `+0x61C` the side flag, `+0x628` the cleared word.
///
/// # Side effects
/// Writes five words, may flip the side and may switch state.
///
/// # Safety
/// The class vtable at `+0x60` and the clip holder must be live.
///
/// # Confidence
/// high - both tables, both timers and the frame bit are literal; the field
/// roles follow the already-translated [`cliff_chikuwa_toggle_61c_and_value_on_frame_bit_2_80a39560`] of the same class.
pub unsafe fn da_en_cliff_chikuwa_execute_state_wait(this: usize) {
    if cliff_chikuwa_has_player_or_yoshi_occupant_80a395a0(this) == 0 {
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_624(0x10);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_620(0x5A);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_628(0);
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(F32_80B2C26C)) as f64,
            (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32,
            0,
        );
        return;
    }

    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(crate::platform::rel(F32_80B2C268)) as f64,
        (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32,
        0,
    );

    if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32) != 0 {
        crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_624(((crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32) - 1) as u32);
    }
    let timer = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_624() as i32;
    if timer < 2 {
        if timer == 1 {
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_628(0);
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
        }
    } else {
        cliff_chikuwa_toggle_61c_and_value_on_frame_bit_2_80a39560(this);
    }

    if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_620() as i32) < 0x10 {
        if platform::read_u32(DATA_8042A200) & 2 != 0 {
            let side = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_61c() ^ 1;
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(side);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((platform::read_u16(crate::platform::rel(DATA_80B2C28C) + side as usize * 2)) as i16);
        }
        if (crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_620() as i32) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(F32_80B2C290)));
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
            crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(0);
            switch_state(this, crate::platform::rel(STATE_80B70658));
        }
    }
}

// --- 128d.3 `0x80A397B0` `brakesmoke` respawn step ---------------------------

/// Runs the `brakesmoke` respawn step: clip probe, position reset and state swap.
///
/// The body copies the actor position four units higher, hands it with radius
/// `1.2` to `0x80097170` (a landing probe), then asks `0x80064F50` for the frame
/// commit. On success it resets the three scales to `0.0`, restores the position
/// from the `+0x610` cache, resets the `+0x5B0` motion helper, holds the resting
/// clip and switches to `0x80B70698`.
///
/// # Original
/// - Ghidra: `FUN_80a397b0` at `0x80A397B0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a397b0_FUN_80a397b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `brakesmoke` actor; `+0xAC`/`+0xB0`/`+0xB4` position, `+0x610`
///   the cached spawn position, `+0xDC`/`+0xE0`/`+0xE4` the scale triple,
///   `+0x5B0` the motion helper, `+0x584` the clip holder.
///
/// # Side effects
/// One probe call, three position/scale resets and one state switch.
///
/// # Safety
/// The actor, its clip holder and the class vtable must be live.
///
/// # Confidence
/// medium - every store and call is literal; the role of `0x80097170`'s radius
/// is inferred from its `1.2` argument and the sibling respawn steps.
pub unsafe fn da_en_cliff_chikuwa_execute_state_down_move(this: usize) {
    let cliff_chikuwa = DaEnCliffChikuwa::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    write_f32(
        point.as_mut_ptr() as usize + 4,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(F32_80B2C298)),
    );
    point[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        read_f32(crate::platform::rel(F32_80B2C29C)) as f64,
        this as u32,
        point.as_mut_ptr() as u32,
    );

    if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 2) != 0 {
        let reset = read_f32(crate::platform::rel(F32_80B2C26C));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(reset);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(reset);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(reset);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_610()));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_614()));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_618()));
        call1(D_RIDE_CTR_RELEASE, cliff_chikuwa.unk_5b0_addr());
        call3_f64(ANM_TEX_PAT_SET_FRAME, reset as f64, (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32, 0);
        switch_state(this, crate::platform::rel(STATE_80B70698));
    }
}


/// Registers the three `daEnCliffChikuwa_c` states.
///
/// Visible names, in link order: `Wait`, `Down`, `Zoom`. All three share state
/// vtable `0x80B3E784` and callback [`CB_CLIFF_CHIKUWA`]; none has an extra
/// word.
///
/// # Original
/// - Ghidra: `FUN_80a399e0` at `0x80A399E0` (636 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a399e0_FUN_80a399e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates three `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; all three parameter blocks must be readable.
///
/// # Confidence
/// high - three complete `StateID_*` strings.
pub unsafe fn register_cliff_chikuwa_states() {
    register_state(
        crate::platform::rel(0x80B7_0608),
        crate::platform::rel(0x80B7_0618),
        crate::platform::rel(0x80B3_E714),
        crate::platform::rel(0x80B3_E784),
        crate::platform::rel(0x80B3_E6A8),
        crate::platform::rel(CB_CLIFF_CHIKUWA),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0648),
        crate::platform::rel(0x80B7_0658),
        crate::platform::rel(0x80B3_E738),
        crate::platform::rel(0x80B3_E784),
        crate::platform::rel(0x80B3_E6CC),
        crate::platform::rel(CB_CLIFF_CHIKUWA),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_0688),
        crate::platform::rel(0x80B7_0698),
        crate::platform::rel(0x80B3_E760),
        crate::platform::rel(0x80B3_E784),
        crate::platform::rel(0x80B3_E6F0),
        crate::platform::rel(CB_CLIFF_CHIKUWA),
        None,
    );
}

/// Allocates and constructs one `0x630`-byte enemy actor.
///
/// The export calls the base constructor `0x80094E80` and installs vtable
/// `0x80B3E428`, then initialises the model holder at `+0x524`, the owner slot
/// at `+0x544`, the `0x803295D8`/`0x80329548` pair at `+0x584` (a sub-object
/// constructed at `+0x590`) and the motion helper at `+0x5B0`. This is the same
/// store sequence as [`da_en_net_noko_lr_c_class_init`] and [`alloc_rail_poly_child_actor`], with
/// different offsets and a larger allocation, so the class is an unnamed
/// member of that constructor family.
///
/// # Original
/// - Ghidra: `FUN_80a39050` at `0x80A39050` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39050_FUN_80a39050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 when the allocator failed.
///
/// # Side effects
/// Allocates `0x630` bytes and runs the base constructor plus five holder
/// initialisers; the `+0x584` word is written twice.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the base constructor's
/// receiver is inferred (Ghidra shows no visible argument), and the class label
/// comes from the shared layout, not from this export.
pub unsafe fn da_en_cliff_chikuwa_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x630) as usize;
    let cliff_chikuwa = DaEnCliffChikuwa::at(base as usize);
    if base != 0 {
        // inferred: base-actor constructor, receiver in r3 (no visible args).
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B3_E428));
        call1(D_HEAP_ALLOCATOR_CT, cliff_chikuwa.unk_524_addr());
        cliff_chikuwa.set_unk_540(0);
        call1(MDL_CT, cliff_chikuwa.unk_544_addr());
        cliff_chikuwa.set_unk_584(0x8032_95D8);
        cliff_chikuwa.set_unk_588(0);
        cliff_chikuwa.set_unk_58c(0);
        call1(M_ALLOCATOR_CT, cliff_chikuwa.unk_590_addr());
        cliff_chikuwa.set_unk_584(0x8032_9548);
        cliff_chikuwa.set_unk_5ac(0);
        call1(FN_800DB130, cliff_chikuwa.unk_5b0_addr());
    }
    base
}

/// Toggles the actor's alternate-flag word every second frame.
///
/// `0x8042A200` is the game frame counter; when bit 1 is set the word at
/// `+0x61C` is complemented and the two-byte value from the table at
/// `0x80B2C288 + flag * 2` is copied into `+0x628`.
///
/// # Original
/// - Ghidra: `FUN_80a39560` at `0x80A39560` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39560_FUN_80a39560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; flag at `+0x61C`, target halfword at `+0x628`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x61C` and `+0x628` when the frame gate is open.
///
/// # Safety
/// `this` must point at the `0x630`-byte actor built by [`da_en_cliff_chikuwa_c_class_init`].
///
/// # Confidence
/// medium - the gate, the xor and both writes are literal; the roles of the
/// frame bit and of the `0x80B2C288` table are inferred from their shape.
pub unsafe fn cliff_chikuwa_toggle_61c_and_value_on_frame_bit_2_80a39560(this: usize) {
    if platform::read_u32(DAT_8042A200) & 2 == 0 {
        return;
    }
    let flag = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_61c() ^ 1;
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_61c(flag);
    // unknown: 0x80B2C288 is a two-entry halfword table indexed by the flag.
    let value = platform::read_u16(crate::platform::rel(0x80B2_C288) + (flag as usize) * 2);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_628(value);
}

/// Reports whether any child linked from `+0x5C0` is in a "hit" substate.
///
/// Walks the `+0x0C`-linked list. A non-null child payload counts when its
/// `+0x38C` class byte is `1` and its `+0x1090` word is not `3`, or when that
/// byte is `2`.
///
/// # Original
/// - Ghidra: `FUN_80a395a0` at `0x80A395A0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a395a0_FUN_80a395a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; list head at `+0x5C0`.
///
/// # Returns
/// `1` when at least one child matched, otherwise `0`.
///
/// # Side effects
/// None; the walk only reads.
///
/// # Safety
/// Every list node must have a readable `+0x0C` link and every non-null
/// payload must be a full actor with the `+0x38C`/`+0x1090` fields.
///
/// # Confidence
/// medium - the loop, both comparisons and the link offsets are literal; the
/// meaning of the class bytes is inferred from their constant comparisons.
pub unsafe fn cliff_chikuwa_has_player_or_yoshi_occupant_80a395a0(this: usize) -> u32 {
    let mut result = 0;
    let mut node = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_5c0() as usize;
    while node != 0 {
        let child = AgListNode::at(node as usize).occupant() as usize;
        let child_obj = CliffChikuwaChild::at(child as usize);
        let child_act = DActor::at(child as usize);
        if child != 0 {
            if child_act.kind() == 1
                && child_obj.unk_1090() != 3
            {
                result = 1;
            }
            if child_act.kind() == 2 {
                result = 1;
            }
        }
        node = AgListNode::at(node as usize).next() as usize;
    }
    result
}

/// Normaliser that reuses the `0x80A35B10` skeleton entry in the
/// `0x80A39xxx` block.
///
/// Byte-identical to [`chorobon_release_state_descriptor_80a35b10`]; it sits directly after the
/// `daEnCliffChikuwa_c` registration at `0x80A399E0` and its allocator at
/// `0x80A39DE0`, so it is that block's descriptor normaliser.
///
/// # Original
/// - Ghidra: `FUN_80a39c60` at `0x80A39C60` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39c60_FUN_80a39c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn s_f_state_id_da_en_cliff_chikuwa_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Deleting-destructor forwarder belonging to the `0x80A39C60` normaliser.
///
/// # Original
/// - Ghidra: `FUN_80a39d80` at `0x80A39D80` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39d80_FUN_80a39d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_cliff_chikuwa_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of [`s_f_state_id_da_en_cliff_chikuwa_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a39db0` at `0x80A39DB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39db0_FUN_80a39db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_cliff_chikuwa_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Binds the `lift_rakka_ashiba` model and its damage animation holder.
///
/// # Original
/// - Ghidra: `FUN_80a39410` at `0x80A39410` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39410_FUN_80a39410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` the model holder, `+0x540` the loaded model,
///   `+0x544` the model record and `+0x584` the damage holder.
///
/// # Side effects
/// Resets and fills the model holder, binds both records, dispatches the record
/// vtable slot `+0x18`, applies the two zero rates and releases the holder.
///
/// # Safety
/// The archive manager at `0x8042A038` and the record vtable must be live.
///
/// # Confidence
/// medium - every call and argument is literal; the argument roles of
/// `0x80166830`/`0x80166BD0` are inferred from the identical wave-130 binder.
pub unsafe fn cliff_chikuwa_bind_lift_model_80a39410(this: usize) {
    let cliff_chikuwa = DaEnCliffChikuwa::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cliff_chikuwa.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(PTR_8042A038) + 4,
        crate::platform::rel(STR_LIFT_RAKKA_ASHIBA),
        crate::platform::rel(STR_G3D_LIFT_RAKKA_ASHIBA),
    );
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_540(model);

    let mut node = crate::platform::GuestLocal::new( call2(
        RES_FILE_GET_RES_MDL,
        (this + DaEnCliffChikuwa::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_LIFT_RAKKA_ASHIBA),
    ));
    call6(
        MDL_CREATE,
        cliff_chikuwa.unk_544_addr(),
        ((node.as_ptr() as *const u32)) as u32,
        cliff_chikuwa.unk_524_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, cliff_chikuwa.unk_544_addr());

    let mut damage = crate::platform::GuestLocal::new( call2(
        RES_FILE_GET_RES_ANM_TEX_PAT,
        (this + DaEnCliffChikuwa::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_LIFT_RAKKA_ASHIBA),
    ));
    call6(
        ANM_TEX_PAT_CREATE,
        (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32,
        ((node.as_ptr() as *const u32)) as u32,
        ((damage.as_ptr() as *const u32)) as u32,
        cliff_chikuwa.unk_524_addr(),
        0,
        1,
    );
    call5(
        ANM_TEX_PAT_SET_ANM,
        (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32,
        cliff_chikuwa.unk_544_addr(),
        ((damage.as_ptr() as *const u32)) as u32,
        0,
        1,
    );

    // 0x80A39508: record vtable `+0x18` with `r3 = +0x544`, `r4 = +0x584`.
    w131_vt1(cliff_chikuwa.unk_544_addr() as usize, 0x18, (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32);

    let zero = read_f32(crate::platform::rel(DATA_80B2C26C));
    call3_f64(ANM_TEX_PAT_SET_FRAME, zero as f64, (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32, 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, zero as f64, (this + DaEnCliffChikuwa::OFFSET_UNK_584) as u32, 0);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cliff_chikuwa.unk_524_addr());
}

// --- 132b.20 `0x80A390F0` eight-band state initialiser ----------------------

/// Initialises the eight-band actor and dispatches its first state.
///
/// [`cliff_chikuwa_bind_lift_model_80a39410`] refreshes the class block first. The position is copied into
/// the saved record `+0xB8..+0xC0` and into `+0x610..+0x618`, the three scale
/// words `+0xDC..+0xE4` become `0x80B2C268`, and the ten-argument animator
/// installer `0x800DB180` receives the five constants `0x80B2C26C`,
/// `0x80B2C26C`, `0x80B2C270`, `0x80B2C274`, `0x80B2C278` plus
/// `(this+0x5B0, this, 0, 1, 0)`. The `+0x5B0` animator is committed by
/// `0x800DAE80` after `+0x5F2 = 0`, `+0x5FA = *(u8 *)0x80429D28`, `+0x5F7 = 8`
/// and `+0x5EC |= 0x4000`. The eight-band parameters are then written
/// (`+0x62C..+0x62F = 0xFF`, `+0x62A = 4`, `+0x320`/`+0x324`/`+0x318`/`+0x31C`
/// from the four constants at `0x80B2C258..0x80B2C264`) and state `0x80B70618`
/// is dispatched.
///
/// # Original
/// - Ghidra: `FUN_80a390f0` at `0x80A390F0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a390f0_FUN_80a390f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` position, `+0x5B0` animator, `+0x5EC`
///   flags, `+0x60` vtable.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Copies the position twice, installs one animator, writes eleven words and
/// dispatches state `0x80B70618`.
///
/// # Safety
/// The actor and the `0x800DB180` animator layout must be valid.
///
/// # Confidence
/// medium - the stores, the five installer doubles and the state word are
/// literal; the eight-band constants' roles are `// inferred:` from their
/// positions, and the `0x800DB180` record is the same ten-argument shape the
/// wave-101 lane documented.
pub unsafe fn da_en_cliff_chikuwa_create(this: usize) -> u32 {
    let cliff_chikuwa = DaEnCliffChikuwa::at(this);
    platform::in_frame(crate::platform::rel(0x80A3_9410u32), || cliff_chikuwa_bind_lift_model_80a39410(this));

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_x(f32::from_bits(x));
    crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_y(f32::from_bits(y));
    crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_z(f32::from_bits(z));
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_610(x);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_614(y);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_618(z);

    let scale = read_f32(crate::platform::rel(0x80B2_C268));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(scale);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(scale);

    w101_call10_f64x5(
        W101_FN_800DB180,
        read_f32(crate::platform::rel(0x80B2_C26C)) as f64,
        read_f32(crate::platform::rel(0x80B2_C26C)) as f64,
        read_f32(crate::platform::rel(0x80B2_C270)) as f64,
        read_f32(crate::platform::rel(0x80B2_C274)) as f64,
        read_f32(crate::platform::rel(0x80B2_C278)) as f64,
        cliff_chikuwa.unk_5b0_addr(),
        this as u32,
        0,
        1,
        0,
    );

    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_5f2(0);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_5fa(platform::read_u8(0x8042_9D28));
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_5f7(8);
    let flags = crate::game::layouts::DaEnCliffChikuwa::at(this as usize).unk_5ec() | 0x4000;
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_5ec(flags);
    call1(W90_FN_800DAE80, cliff_chikuwa.unk_5b0_addr());

    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_62c(0xFF);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_62d(0xFF);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_62e(0xFF);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_62f(0xFF);
    crate::game::layouts::DaEnCliffChikuwa::at(this as usize).set_unk_62a(4);

    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(crate::platform::rel(0x80B2_C258)));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(0x80B2_C25C)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B2_C260)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B2_C264)));

    w130_state_call(this, crate::platform::rel(0x80B7_0618));
    1
}
