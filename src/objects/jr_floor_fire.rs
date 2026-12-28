//! `daJrFloorFire_c`: the plain floor-fire class, split out of the
//! mixed JR_FLOOR_FIRE piece whose manager bodies live in
//! `jr_floor_fire_mgr.rs` (lane Q segmentation, 2026-12-13).

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806a8590Model, ActUnk806a8590Other, ActUnk806a8590OtherVtable, ActUnk806a8590OwnerVtable};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaJrFloorFire};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaJrFloorFireEvent, DaJrFloorFireRecord};

/// Allocates `0x790` bytes and constructs an unnamed actor with two
/// transform blocks.
///
/// # Original
/// `FUN_806A8590`, `0x806a8590`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8590_FUN_806a8590.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls the actor base constructor `0x80094E80`, writes the vtable
/// `0x807F3288` at `+0x60`, builds the transform blocks at `+0x524` and
/// `+0x64C` (vtable `0x80310ED8`), and clears their `+0x638..+0x648` and
/// `+0x760..+0x770` fields.
///
/// # Safety
/// The allocator, base constructor and transform helper must be initialised.
///
/// # Confidence
/// high - every field offset and both transform blocks are explicit; the
/// class name is `// unknown:`.
pub unsafe fn construct_jr_floor_fire_806a8590() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x790) as usize;
    if actor != 0 {
        // observed: 0x802DCD74 is a compiler save/restore thunk; omitted.
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_3288));
        abi_call1!(0x802D_7AA0, actor + DaJrFloorFire::OFFSET_UNK_524);
        DaJrFloorFire::at(actor).set_unk_638(0);
        DaJrFloorFire::at(actor).set_unk_63c(0);
        DaJrFloorFire::at(actor).set_unk_640(0);
        DaJrFloorFire::at(actor).set_unk_641(0);
        DaJrFloorFire::at(actor).set_unk_644(0);
        DaJrFloorFire::at(actor).set_unk_648(0);
        DaJrFloorFire::at(actor).set_unk_524(0x8031_0ED8);
        abi_call1!(0x802D_7AA0, actor + DaJrFloorFire::OFFSET_UNK_64C);
        DaJrFloorFire::at(actor).set_unk_760(0);
        DaJrFloorFire::at(actor).set_unk_764(0);
        DaJrFloorFire::at(actor).set_unk_768(0);
        DaJrFloorFire::at(actor).set_unk_769(0);
        DaJrFloorFire::at(actor).set_unk_76c(0);
        DaJrFloorFire::at(actor).set_unk_770(0);
        DaJrFloorFire::at(actor).set_unk_64c(0x8031_0ED8);
    }
    // observed: 0x802DCDC0 is the matching save/restore epilogue; omitted.
    actor
}

/// Ends the fireplace actor with its burst effects and death sound.
///
/// The `+0xDC..+0xE4` velocity is scaled by `DAT_807CA4DC` into a 12-byte vector,
/// then two effects (`Wm_en_burst_m` at `0x807F3230` and
/// `Wm_en_firesnk_icehitsmk_h` at `0x807F3240`) spawn at `+0xAC` with that
/// vector, sound `0x51F` plays, and the actor is killed through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_806a8dd0` at `0x806A8DD0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8dd0_FUN_806a8dd0.c`
///
/// # Arguments
/// * `actor` - live fireplace actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect spawns, one sound, one 8-byte position record and the actor's
/// removal.
///
/// # Safety
/// `actor` must be live; the two effect systems must be initialised.
///
/// # Confidence
/// high - both resource names, the scale constant, the sound id and every call
/// argument are literal (the first name is the export's `s__Wm_en_burst_m + 1`).
pub unsafe fn delete_floor_fire_with_effects_806a8dd0(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_A4DC));
    let mut offset = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).scale().x() * scale,
        DBaseActor::at(actor).scale().y() * scale,
        DBaseActor::at(actor).scale().z() * scale,
    ]);

    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_3230u32), // "Wm_en_burst_m"
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        offset.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_3240u32), // "Wm_en_firesnk_icehitsmk_h"
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        offset.as_mut_ptr() as u32
    );

    let mut record = crate::platform::GuestLocal::new( [0u8; 8]);
    // 0x806A8E54: the sound object is loaded before the conversion.
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x51F,
        record.as_mut_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, actor);
}

/// Per-frame step of the fireplace actor.
///
/// When the `+0x04` flags have bit `0` set, the actor is advanced through
/// `0x8006CDE0` and `0x800955F0` and its `+0xEC` speed is floored at
/// `DAT_807CA4E0`. The two model panes at `+0x524` and `+0x64C` then receive
/// `Wm_jr_fireplace` / `Wm_jr_fireplace_ind` at the position with the `+0xDC`
/// offset. The `+0x778` and `+0x774` timers count down; the first firing runs
/// `0x8008C330(+0x148)` and the second hitting zero releases the `+0x524` pane
/// and kills the actor.
///
/// # Original
/// - Ghidra: `FUN_806a8ee0` at `0x806A8EE0` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8ee0_FUN_806a8ee0.c`
///
/// # Arguments
/// * `actor` - live fireplace actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two pane animations, two timer updates and, on expiry, one release and the
/// actor's removal.
///
/// # Safety
/// The two panes and the `+0x1EC` status block must be live.
///
/// # Confidence
/// high - both resource names, the two timers, the paragraph constants and every
/// call argument are literal.
pub unsafe fn da_jr_floor_fire_execute_state_burn(actor: usize) {
    if FBase::at(actor).params() & 1 != 0 {
        abi_call1!(0x8006_CDE0, actor);
        abi_call1!(0x8009_55F0, actor);
        if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0
            && DBaseActor::at(actor).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A4E0))
        {
            DBaseActor::at(actor).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A4E0)));
        }
    }

    // observed: the 12-byte point is the position with the Y adjusted upward.
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = DBaseActor::at(actor).pos().x().to_bits();
    point[1] = (DBaseActor::at(actor).pos().y() + platform::read_f32(crate::platform::rel(0x807C_A4A4))).to_bits();
    point[2] = DBaseActor::at(actor).pos().z().to_bits();

    let model = DaJrFloorFire::at(actor).unk_524() as usize;
    abi_call6!(
        ActUnk806a8590Model::at(model).unk_a0() as usize,
        actor + DaJrFloorFire::OFFSET_UNK_524,
        crate::platform::rel(0x807F_3260u32), // "Wm_jr_fireplace"
        0,
        point.as_mut_ptr() as u32,
        0,
        actor + DBaseActor::OFFSET_SCALE
    );
    let other = DaJrFloorFire::at(actor).unk_64c() as usize;
    abi_call6!(
        ActUnk806a8590Other::at(other).unk_a0() as usize,
        actor + DaJrFloorFire::OFFSET_UNK_64C,
        crate::platform::rel(0x807F_3270u32), // "Wm_jr_fireplace_ind"
        0,
        point.as_mut_ptr() as u32,
        0,
        actor + DBaseActor::OFFSET_SCALE
    );

    if DaJrFloorFire::at(actor).unk_778() != 0 {
        DaJrFloorFire::at(actor).set_unk_778(DaJrFloorFire::at(actor).unk_778() - 1);
    }
    if DaJrFloorFire::at(actor).unk_778() == 0 {
        abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    }

    let remaining = DaJrFloorFire::at(actor).unk_774() - 1;
    DaJrFloorFire::at(actor).set_unk_774(remaining);
    if remaining < 0 {
        abi_call1!(ActUnk806a8590Model::at(model).unk_10() as usize, actor + DaJrFloorFire::OFFSET_UNK_524);
        abi_call1!(0x8016_2510, actor);
    }
}

/// Destroys one registered `daJrFloorFire_c` state object of vtable `0x807F388C`.
///
/// # Original
/// - Ghidra: `FUN_806a9430` at `0x806A9430` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9430_FUN_806a9430.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - identical shape to [`destruct_and_free_when_flagged_806a93d0`]; second state vtable of the same
/// class cluster. Which of the two vtable slots belongs to `StateID_Burn` and
/// which to `StateID_Vanish` is not proven, so no state name is claimed.
pub unsafe fn destruct_and_free_when_flagged_806a9430(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806a9550` at `0x806A9550` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9550_FUN_806a9550.c`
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
pub unsafe fn call_interface_slot_18_806a9550(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a9580` at `0x806A9580` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9580_FUN_806a9580.c`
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
pub unsafe fn call_interface_slot_24_806a9580(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Handles one collision for the fireplace actor.
///
/// When the other actor's `+0x38C` byte is `1`, its vtable slot `+0x3F4` runs
/// with `(other, owner, 0)` and the owner switches to the state descriptor
/// `0x8082BBC8` through class slot `+0xD4`. Otherwise a `+0x2D` event byte of
/// `2` sets bit `1` of `+0xA1` and runs [`delete_floor_fire_with_effects_806a8dd0`].
///
/// # Original
/// - Ghidra: `FUN_806a8b90` at `0x806A8B90` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8b90_FUN_806a8b90.c`
///
/// # Arguments
/// * `record` - the owner's collision record; `+0x04` owner, `+0xA1` flags.
/// * `event` - the event; `+0x04` the other actor, `+0x2D` the event kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls in the hit branch; the burst body plus a flag write in the
/// fire branch.
///
/// # Safety
/// Both records must be live; the owner's class vtable must be valid.
///
/// # Confidence
/// medium - every offset and call slot is literal; that `+0x38C == 1` means
/// "hit by a player" is inferred from the identical test in [`handle_collision_owner_806a6450`].
pub unsafe fn react_floor_fire_collision_806a8b90(record: usize, event: usize) {
    let other = DaJrFloorFireEvent::at(event).unk_4() as usize;
    let owner = DaJrFloorFireRecord::at(record).unk_4() as usize;

    if DActor::at(other).kind() == 1 {
        let other_vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
        abi_call3!(
            ActUnk806a8590OtherVtable::at(other_vtable).unk_3f4() as usize,
            other,
            owner,
            0
        );
        let owner_vtable = platform::read_u32(owner + DBase::OFFSET_VPTR) as usize;
        abi_call2!(
            ActUnk806a8590OwnerVtable::at(owner_vtable).unk_d4() as usize,
            owner,
            crate::platform::rel(0x8082_BBC8u32)
        );
    } else if DaJrFloorFireEvent::at(event).unk_2d() == 2 {
        DaJrFloorFireRecord::at(record).set_unk_a1(DaJrFloorFireRecord::at(record).unk_a1() | 2);
        crate::platform::in_frame(crate::platform::rel(0x806A_8DD0u32), || delete_floor_fire_with_effects_806a8dd0(owner));
    }
}
