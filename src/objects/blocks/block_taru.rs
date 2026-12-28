//! `daBlockTaru_c`: 28 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80653b60, DaBlockTaruC};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaBlockTaru};
use crate::game::layouts::{DaBlockTaruOther, DaBlockTaruRider, DaBlockTaruSubObject, FBase};
use crate::game::layouts::{DaBlockTaruNode, DaBlockTaruOut};


/// Advances the mover, snaps the position after a teleport and reports the
/// mover state as slot `6`.
///
/// # Original
/// - Ghidra: `FUN_806551D0` at `0x806551D0` (148 bytes)
/// - Symbol: `daBlockTaru_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806551d0_FUN_806551d0.c`
///
/// # Arguments
/// * `actor` - platform actor; `+0xEC` vertical speed, `+0xAC` x, `+0xB8` the
///   snap target.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CDE0`, `0x8006CD40`, `0x80072BC0`, `0x8006FA40` and
/// `0x800651C0` with the two-word record from `0x80429D08`/`0x80429D0C`.
///
/// # Safety
/// `actor` must be live and the mover at `+0x1EC` constructed.
///
/// # Confidence
/// medium - the guards and stores are literal; `0x800651C0`'s `6` and the
/// two-word record role are `// inferred:`.
pub unsafe fn execute_state_wait_806551d0(actor: usize) {
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
    }
    if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
    }

    let mut axes = crate::platform::GuestLocal::new( [
        platform::read_u32(0x8042_9D08),
        platform::read_u32(0x8042_9D0C),
    ]);
    abi_call3!(0x8006_51C0, actor as u32, 6, axes.as_mut_ptr() as u32);
}

/// Re-enters the platform actor: clears the direction bit and resets the mover range through `0x8007FBF0`.
///
/// # Original
/// - Ghidra: `FUN_80655270` at `0x80655270` (144 bytes)
/// - Symbol: `daBlockTaru_c::initializeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655270_FUN_80655270.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot at `+0x38D`, flags at `+0x120`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`skew_orientation`], `0x8008C3E0` and `0x8007FBF0`, writes `+0x284`,
/// `+0x100`, `+0x102` and clears bit 1 of `+0x120`.
///
/// # Safety
/// `actor` must be live with the `+0x148` animation block constructed.
///
/// # Confidence
/// medium - every store and call is literal; the role of the four range floats
/// and of `+0x284` is `// inferred:` from the neighbouring bodies.
pub unsafe fn initialize_state_carry_80655270(actor: usize) {
    // observed: the export drops the actor argument of 0x80653C50.
    skew_orientation(actor);
    DaBlockTaru::at(actor).set_owner_slot_copy(DActor::at(actor).owner_player() as u8);
    DBaseActor::at(actor).angle().set_x((0xC000 as u16) as i16);
    DBaseActor::at(actor).angle().set_y((0) as i16);
    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor as u32, crate::platform::rel(0x807E_5B80u32));

    // unknown: 0x8007FBF0 installs a symmetric mover range (four floats plus
    // the mover and a zero).
    call_f32x4_u32x2(
        0x8007_FBF0,
        -platform::read_f32(crate::platform::rel(0x8082_8768)),
        platform::read_f32(crate::platform::rel(0x8082_8764)),
        platform::read_f32(crate::platform::rel(0x8082_8768)),
        platform::read_f32(crate::platform::rel(0x807C_8850)),
        (actor + DaBlockTaru::OFFSET_TIMER) as u32,
        0,
    );

    DBaseActor::at(actor).set_flags_120(DBaseActor::at(actor).flags_120() & !2);
}

/// Detaches the rider from this platform and re-arms its own state flags.
///
/// # Original
/// - Ghidra: `FUN_80655300` at `0x80655300` (92 bytes)
/// - Symbol: `daBlockTaru_c::finalizeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655300_FUN_80655300.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot byte at `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900` and `0x8012E510`, clears bits 0-1 of `+0x12C`, sets bit 1
/// of `+0x120` and resets the orientation block through [`reset_orientation`].
///
/// # Safety
/// `actor` must be live and the player manager initialised.
///
/// # Confidence
/// high - the masks, the calls and their arguments are literal.
pub unsafe fn finalize_state_carry_80655300(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        DActor::at(actor).owner_player() as i32 as u32
    );
    abi_call2!(0x8012_E510, player, actor as u32);
    DActor::at(actor).set_unk_12c(DActor::at(actor).unk_12c() & 0xFFFF_FFFC);
    DBaseActor::at(actor).set_flags_120(DBaseActor::at(actor).flags_120() | 2);
    reset_orientation(actor);
}

/// Steers the rider's landing probe: picks the launch direction from the
/// rider's x, arms the `+0xE8`/`+0xEC`/`+0xF0` velocity triple and dispatches
/// the `+0x394` state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80655360` at `0x80655360` (576 bytes)
/// - Symbol: `daBlockTaru_c::executeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655360_FUN_80655360.c`
///
/// # Arguments
/// * `actor` - platform actor; direction byte `+0x348`, tilt table index
///   `+0x130`, one-shot flag `+0x6A1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the heading halfword `+0x69E`, calls `0x80056CF0` (query `0x46`),
/// `0x8006EF40`, `0x8006FA40`, [`claim_rider_anchor`], `0x80129910` and dispatches
/// `0x80828800` or `0x80828840` through the `+0x394` interface.
///
/// # Safety
/// `actor` must be live, its mover at `+0x1EC` constructed and the player
/// returned by `0x8005F900` valid.
///
/// # Confidence
/// medium - every branch, id and store is literal; the role of query `0x46`
/// and the meaning of the direction bit are `// inferred:`.
pub unsafe fn execute_state_carry_80655360(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        DActor::at(actor).owner_player() as i32 as u32
    ) as usize;

    let heading = platform::call1(0x8012_9910, player as u32) as u16;
    DaBlockTaru::at(actor).set_heading(heading
            .wrapping_add(DBaseActor::at(player).angle().y() as u16)
            .wrapping_add(0x4000));

    if (DActor::at(actor).unk_12c() & 1) != 0 {
        // observed: the tilt table at 0x807C8810 is indexed by `+0x130`.
        let index = DActor::at(actor).unk_130() as usize;
        DActor::at(actor).set_facing(DActor::at(actor).unk_130());
        let base = crate::game::layouts::Rel807C8810Record::at(crate::platform::rel(0x807C_8810)).entry(index);
        let extra = platform::read_f32(crate::platform::rel(0x807C_88AC)) * DBaseActor::at(player).speed().x();
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_88A0))));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
        DBaseActor::at(actor).speed().set_x(base + extra);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8800));
        return;
    }

    if abi_call2!(0x8005_6CF0, player as u32, 0x46) != 0 {
        return;
    }

    let x = DBaseActor::at(player).pos_change().x();
    let y = DBaseActor::at(player).pos_change().y();
    let z = DBaseActor::at(player).pos_change().z().to_bits();

    // observed: the dispatch below only runs when the rider is above the zero
    // constant *and* the mover reports a live block.
    let blocked = platform::read_f32(crate::platform::rel(0x807C_8850)) < y
        && abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0) != 0;
    if blocked {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8840));
        return;
    }

    // observed 0x806554A4..0x806554AC: r29 = 1 iff `x < 0` (`cntlzw` of the
    // `x >= 0` bit), and `xori r5,r29,1` is the table/facing value. So this
    // flag is the negative side.
    let direction = (!(x >= platform::read_f32(crate::platform::rel(0x807C_8850)))) as u32;
    let mut position = crate::platform::GuestLocal::new( [x, y, f32::from_bits(z)]);
    let mover = abi_call2!(
        0x8006_FA40,
        actor + DActor::OFFSET_BC,
        position.as_mut_ptr() as u32
    );

    if mover != 0 {
        let value = platform::read_u32(crate::platform::rel(0x807C_8818) + ((direction ^ 1) as usize) * 4);
        DActor::at(actor).set_facing((direction ^ 1) as u8);
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_88B0))));
        DBaseActor::at(actor).speed().set_x(f32::from_bits(value));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_88B4))));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
        DaBlockTaru::at(actor).set_one_shot(1);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8800));
        return;
    }

    let mut status = crate::platform::GuestLocal::<u32>::new( 0u32);
    if crate::platform::in_frame(crate::platform::rel(0x8065_4A50u32), || claim_rider_anchor(actor, direction, (status.as_mut_ptr() as *mut u32) as usize)) != 0 && *status != 0 {
        let value = platform::read_u32(crate::platform::rel(0x807C_8818) + ((direction ^ 1) as usize) * 4);
        DActor::at(actor).set_facing((direction ^ 1) as u8);
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_88B0))));
        DBaseActor::at(actor).speed().set_x(f32::from_bits(value));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_88B4))));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
        DaBlockTaru::at(actor).set_one_shot(1);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8800));
    }
}

/// Restores the platform for one player: rebuilds the `+0x3F0` model, the
/// `+0x430` animation, the heading triple and the per-slot occupancy byte.
///
/// # Original
/// - Ghidra: `FUN_806555A0` at `0x806555A0` (248 bytes)
/// - Symbol: `daBlockTaru_c::initializeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806555a0_FUN_806555a0.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot byte at `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8023A0B0`, `0x801651F0`, `0x80169F80`, `0x801680E0`,
/// `0x8008C3E0` and `0x8007F950`; writes `+0x100`, `+0x102`, `+0x284`,
/// `+0x684`, `+0x690`, `+0x69C`, `+0x69E`, `+0x6A2`, `+0x6A3` and one
/// `+0x6A4 + slot` byte.
///
/// # Safety
/// `actor` must be live with the `+0x3EC` archive and `+0x5A0` mover.
///
/// # Confidence
/// medium - every call and store is literal; the `0x9C0000` mask and the
/// `0x1E` occupancy seed are `// inferred:` from the wave-68 siblings.
pub unsafe fn initialize_state_throw_806555a0(actor: usize) {
    // observed: 0x8023A0B0 returns the animation handle for the name pointer.
    let animation = abi_call2!(0x8023_A0B0, actor + DaBlockTaru::OFFSET_BLOCK_BRRES, crate::platform::rel(0x807E_5BECu32));
    // `stw r3,0x8(r1)` / `addi r5,r1,8`: the handle goes by address.
    let handle = crate::platform::GuestLocal::at_frame(8, [animation]);
    abi_call4!(0x8016_51F0, actor + DaBlockTaru::OFFSET_ANIM_BLOCK, actor + DaBlockTaru::OFFSET_MODEL_HOLDER, handle.as_ptr() as usize, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8850)),
        (actor + DaBlockTaru::OFFSET_MODEL_HOLDER) as u32,
        (actor + DaBlockTaru::OFFSET_ANIM_BLOCK) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_8878)),
        (actor + DaBlockTaru::OFFSET_ANIM_BLOCK) as u32,
    );

    DBaseActor::at(actor).angle().set_x((0xC000 as u16) as i16);
    DBaseActor::at(actor).angle().set_y((0) as i16);
    DaBlockTaru::at(actor).set_heading(0);
    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor as u32, crate::platform::rel(0x807E_5BA4u32));
    abi_call1!(0x8007_F950, actor + DaBlockTaru::OFFSET_TIMER);

    // observed: `(uint)(int)cVar1 < 4` is an unsigned compare of the
    // sign-extended slot byte, so negative slots take the `0xFF` branch.
    let slot = DActor::at(actor).owner_player();
    if (slot as i32 as u32) < 4 {
        DaBlockTaru::at(actor).set_owner_slot_copy(slot as u8);
        platform::write_u32(actor + DaBlockTaru::OFFSET_ORIENTATION, platform::read_u32(actor + DaBlockTaru::OFFSET_ORIENTATION) | 0x9C_0000);
        DaBlockTaruC::at(actor).set_unk_690(DaBlockTaruC::at(actor).unk_690() | 0x9C_0000);
        platform::write_u8(actor + DaBlockTaru::OFFSET_OCCUPANCY + slot as i32 as u32 as usize, 0x1E);
    } else {
        DaBlockTaru::at(actor).set_owner_slot_copy(0xFF);
    }

    DaBlockTaru::at(actor).set_frame_counter(0);
    DaBlockTaru::at(actor).set_effect_latch(0);
    DaBlockTaru::at(actor).set_landing_done(0);
}

/// Per-frame callback of the platform actor: advances the rider effect, seeds
/// the `+0x69C` frame counter and dispatches the fall state.
///
/// # Original
/// - Ghidra: `FUN_806556B0` at `0x806556B0` (420 bytes)
/// - Symbol: `daBlockTaru_c::executeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806556b0_FUN_806556b0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   two `_restgpr_27` epilogue calls (`0x802DCDC0`, one for the `+0x6A1`
///   early exit and one for the shared tail). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the actor, so `r3` is the incoming
///   argument rather than an accessor result.
///
/// # Arguments
/// - `actor`: the platform actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x3F0` virtual `+0x1C`, `0x8006CDE0`, `0x8006CD40`,
/// [`landing_effects`], `0x8006EF40`, `0x8006FA40`, `0x80072BC0`,
/// `0x8006A4B0`, `0x80199390` (`0x2CE`) and `0x80198C30` (`0x2D0`).
///
/// # Safety
/// The current actor, its mover at `+0x1EC` and the effect managers must be
/// live.
///
/// # Confidence
/// medium - every guard, id and store is literal; the `0x2CE`/`0x2D0` effect
/// ids and the frame formula are `// inferred:`.
pub unsafe fn execute_state_throw_806556b0(actor: usize) {
    vmethod0(actor + DaBlockTaru::OFFSET_MODEL_HOLDER, 0x1C);
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);
    crate::platform::in_frame(crate::platform::rel(0x8065_4B90u32), || landing_effects(actor));
    abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0);

    let moved = abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    let alive = abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC);

    if alive == 0 {
        DaBlockTaru::at(actor).set_effect_latch(0);
    } else if DaBlockTaru::at(actor).one_shot() != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8840));
        return;
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
        let identity = FBase::at(actor).id();
        let frames = (crate::game::layouts::DBaseActor::at(actor as usize).speed().x()
            * (platform::read_f32(crate::platform::rel(0x807C_88B8))
                / (platform::read_f32(crate::platform::rel(0x807C_88BC)) * platform::read_f32(crate::platform::rel(0x8082_8750)))))
            as i32;
        DaBlockTaru::at(actor).set_frame_counter(frames as u16);

        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        let sound_object = platform::read_u32(0x8042_9D60);
        abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_9390,
            sound_object,
            0x2CE,
            identity,
            record.as_mut_ptr() as u32,
            0
        );

        if DaBlockTaru::at(actor).effect_latch() == 0 {
            let mut other = crate::platform::GuestLocal::new( [0u32; 2]);
            let sound_object = platform::read_u32(0x8042_9D60);
            abi_call2!(0x8006_A4B0, other.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                sound_object,
                0x2D0,
                other.as_mut_ptr() as u32,
                0
            );
        }
        DaBlockTaru::at(actor).set_effect_latch(1);
    }

    let frames = DaBlockTaru::at(actor).frame_counter();
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(frames)) as i16);

    // observed: `(int)(-u | u) < 0` is the sign test of the mover result.
    if moved != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8840));
    }
}


// ---------------------------------------------------------------------------
// Wave 120: 0x8065 bucket, `0x80655DA0..0x8065C210`
// ---------------------------------------------------------------------------

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_80655da0` at `0x80655DA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655da0_FUN_80655da0.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged, the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` whenever `object` is non-null (the C's comma
/// operator runs it before the `free` test) and `0x802B9280(object)` when
/// `free > 0`.
///
/// # Safety
/// `object` must be null or a live object built by the matching constructor.
///
/// # Confidence
/// high - the comma expression, both guards and both call arguments are literal.
pub unsafe fn destroy_80655da0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80655ec0` at `0x80655EC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ec0_FUN_80655ec0.c`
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
pub unsafe fn call_interface_slot_18_80655ec0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80655ef0` at `0x80655EF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ef0_FUN_80655ef0.c`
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
pub unsafe fn call_interface_slot_24_80655ef0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the `block_taru` model and animation.
///
/// # Original
/// `FUN_80654300`, `0x80654300`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/80654300_FUN_80654300.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_block_taru_807e5be0` from `s_g3d_block_taru_brres_807e5bc8` and
/// writes `+0x3EC` and the model holder `+0x3F0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings and every call are explicit.
pub unsafe fn load_models(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBlockTaru::OFFSET_RES_ACCESSOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_5BE0u32),
        crate::platform::rel(0x807E_5BC8u32)
    );
    DaBlockTaru::at(actor).set_block_brres(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaBlockTaru::OFFSET_BLOCK_BRRES, crate::platform::rel(0x807E_5BE0u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 5]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + DaBlockTaru::OFFSET_MODEL_HOLDER,
        binding.as_mut_ptr() as u32,
        actor + DaBlockTaru::OFFSET_RES_ACCESSOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaBlockTaru::OFFSET_MODEL_HOLDER);

    let clip = abi_call2!(0x8023_A0B0, actor + DaBlockTaru::OFFSET_BLOCK_BRRES, crate::platform::rel(0x807E_5BECu32));
    let mut animation = crate::platform::GuestLocal::new( [model; 1]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip; 1]);
    abi_call5!(
        0x8016_50D0,
        actor + DaBlockTaru::OFFSET_ANIM_BLOCK,
        animation.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        actor + DaBlockTaru::OFFSET_RES_ACCESSOR,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaBlockTaru::OFFSET_RES_ACCESSOR);
}

/// Resets the six-word orientation block at `+0x684`.
///
/// # Original
/// - Ghidra: `FUN_80653C20` at `0x80653C20` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653c20_FUN_80653c20.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x684..+0x698` words are the default orientation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six words: `0, 0, 0x10000, 0, 0x8000, 0x8000`.
///
/// # Safety
/// `actor` must be writable at `+0x684`.
///
/// # Confidence
/// high - the six stores and their values are literal; the field roles stay
/// `// unknown:`.
pub unsafe fn reset_orientation(actor: usize) {
    platform::write_u32(actor + DaBlockTaru::OFFSET_ORIENTATION, 0);
    ActUnk80653b60::at(actor).set_unk_688(0);
    ActUnk80653b60::at(actor).set_unk_68c(0x1_0000);
    ActUnk80653b60::at(actor).set_unk_690(0);
    ActUnk80653b60::at(actor).set_unk_694(0x8000);
    ActUnk80653b60::at(actor).set_unk_698(0x8000);
}

/// Skews two words of the orientation block at `+0x68C` and `+0x694`.
///
/// # Original
/// - Ghidra: `FUN_80653C50` at `0x80653C50` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653c50_FUN_80653c50.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x68C` and `+0x694` words are rewritten.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0xC000` at `+0x68C` and `0x3000` at `+0x694`.
///
/// # Safety
/// `actor` must be writable at those offsets.
///
/// # Confidence
/// high - both stores are literal; their meaning stays `// unknown:`.
pub unsafe fn skew_orientation(actor: usize) {
    ActUnk80653b60::at(actor).set_unk_68c(0xC000);
    ActUnk80653b60::at(actor).set_unk_694(0x3000);
}

/// Event handler: either restarts a hit check or flags the actor for respawn.
///
/// # Original
/// - Ghidra: `FUN_80654240` at `0x80654240` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654240_FUN_80654240.c`
///
/// # Arguments
/// * `actor` - actor receiving the state byte at `+0x6A8`.
/// * `event` - event object; kind id at `+8`, state byte at `+0x38C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For kind `0x1A2`, calls the hit query through the interface at `+0x394` and
/// [`restart_hold_timer`] when it reports contact. Otherwise, for player states 1 and
/// 2, calls the event object's virtual `+0xE0` and writes state `5` at `+0x6A8`.
///
/// # Safety
/// `event` must be live and carry a valid interface at `+0x394` and vtable at
/// `+0x60`.
///
/// # Confidence
/// medium - the ids, offsets and calls are literal; the meaning of the state
/// byte `5` and of the queried record is `// unknown:`.
pub unsafe fn event_handler(actor: usize, event: usize) {
    if FBase::at(event).profile_name() == 0x1A2 {
        let interface = vmethod0(event + 0x394, 0x28) as usize;
        if vmethod1(interface, 0x14, crate::platform::rel(0x8082_8780)) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8065_4700u32), || restart_hold_timer(actor));
        }
        return;
    }

    let state = DActor::at(event).kind();
    if state == 1 || state == 2 {
        if actor_method0(event, 0xE0) != 0 {
            DaBlockTaru::at(actor).set_hit_state(5);
        }
    }
}

/// Reports whether the actor stands on the tagged ground surface.
///
/// # Original
/// - Ghidra: `FUN_80654580` at `0x80654580` (128 bytes)
/// - Extent: `0x80654580..0x80654600` (128 bytes), closing `blr` at `0x806545FC`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654580_FUN_80654580.c`
///
/// # Arguments
/// * `actor` - probe source; player mask byte at `+0x38F`.
///
/// # Returns
/// `1` when the ground probe answers bit `0x8000` and the surface query answers
/// type `3`, otherwise `0`.
///
/// # Side effects
/// Calls `0x8006CED0` (position read), `0x80070BA0` and `0x80070BF0`.
///
/// # Safety
/// `actor` must be live; the probes must be initialised.
///
/// # Confidence
/// medium - the masks and comparisons are literal; only the first two floats of
/// the position buffer are read by the C and the probe semantics are
/// `// unknown:`.
pub unsafe fn is_on_ground_surface(actor: usize) -> u32 {
    // observed: the C keeps only the first two floats of the 0x8006CED0 output.
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr(), actor);

    let mask = DActor::at(actor).layer() as u32;
    let ground = call_f32x2_u32(
        0x8007_0BA0,
        f32::from_bits(position[0]),
        f32::from_bits(position[1]),
        mask,
    );
    let surface = call_f32x2_u32(
        0x8007_0BF0,
        f32::from_bits(position[0]),
        f32::from_bits(position[1]),
        mask,
    );

    if (ground & 0x8000) == 0 || ((surface >> 0x10) & 0xFF) != 3 {
        0
    } else {
        1
    }
}

/// Scans the `+0x5AC` rider chain for a live player in contact state.
///
/// # Original
/// - Ghidra: `FUN_80654670` at `0x80654670` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654670_FUN_80654670.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x5AC` heads the rider chain.
///
/// # Returns
/// `1` when a rider is flagged by `+0x10D4 & 2` or answers `0x1C` to
/// `0x80056CF0`; otherwise `0`.
///
/// # Side effects
/// Walks the chain through `+0x6C` and calls `0x80056CF0` per rider.
///
/// # Safety
/// Every chain node and rider pointer must be live.
///
/// # Confidence
/// medium - the walk, the flag test and the query are literal; the meaning of
/// query id `0x1C` and of player states 1/2 is `// inferred:`.
pub unsafe fn has_contact_rider(actor: usize) -> u32 {
    let mut node = DaBlockTaru::at(actor).rider_chain_a() as usize;

    loop {
        if node == 0 {
            return 0;
        }

        let rider = DaBlockTaruNode::at(node).unk_4() as usize;
        if rider != 0 {
            let state = DActor::at(rider).kind();
            if state == 1 || state == 2 {
                if (DaBlockTaruRider::at(rider).unk_10d4() & 2) != 0 {
                    return 1;
                }
                if abi_call2!(0x8005_6CF0, rider, 0x1C) != 0 {
                    return 1;
                }
            }
        }

        node = DaBlockTaruNode::at(node).unk_6c() as usize;
    }
}

/// Restarts the actor's `+0x5A0` timer and marks the state byte.
///
/// # Original
/// - Ghidra: `FUN_80654700` at `0x80654700` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654700_FUN_80654700.c`
///
/// # Arguments
/// * `actor` - actor holding the timer at `+0x5A0` and the flag at `+0x6A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8007F950(actor + 0x5A0)` and writes `1` at `+0x6A0`.
///
/// # Safety
/// `actor` must be live and the timer object constructed.
///
/// # Confidence
/// high - the single call and the byte store are literal.
pub unsafe fn restart_hold_timer(actor: usize) {
    abi_call1!(0x8007_F950, actor + DaBlockTaru::OFFSET_TIMER);
    DaBlockTaru::at(actor).set_hold_flag(1);
}

/// Emits the `Wm_en_quicksand` effect at the actor's current position.
///
/// # Original
/// - Ghidra: `FUN_80654600` at `0x80654600` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654600_FUN_80654600.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x468` effect interface is used; the position is
///   read from `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads two position floats through `0x8006CED0`, fills the third word from
/// the constant at `0x807C8860` and calls virtual slot `+0xA0` with the
/// `Wm_en_quicksand` name pointer `0x807E5BF8`.
///
/// # Safety
/// `actor` must be live and carry a valid effect interface at `+0x468`.
///
/// # Confidence
/// high - the call shape, the string and the three-word record are literal;
/// the constant at `0x807C8860` keeps its raw bits (`// unknown:` value).
pub unsafe fn spawn_quicksand(actor: usize) {
    // observed: 0x8006CED0 writes the first two position words; the third word
    // is the constant below, so the record is built by hand.
    let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_CED0, record.as_mut_ptr() as u32, actor as u32);
    record[2] = platform::read_u32(crate::platform::rel(0x807C_8860));

    let vtable = DaBlockTaru::at(actor).effect_iface() as usize;
    let spawn = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        spawn,
        actor + DaBlockTaru::OFFSET_EFFECT_IFACE,
        crate::platform::rel(0x807E_5BF8u32), // observed: "Wm_en_quicksand"
        0,
        record.as_ptr() as u32,
        0,
        0
    );
}

/// Writes the effect anchor for one player slot on this platform actor.
///
/// When the rider's query `4` answers `0`, the position is taken from the
/// rider's model transform (`0x8012DE80` → `0x801C0BD0` → `0x801C0540`) and
/// decomposed by `0x8016F130`; otherwise the actor's own `+0xAC..+0xB4`
/// position is copied verbatim.
///
/// # Original
/// - Ghidra: `FUN_80654880` at `0x80654880` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654880_FUN_80654880.c`
///
/// # Arguments
/// * `out` - 12-byte output record (`x`, `y`, `z` words).
/// * `actor` - platform actor; player slot byte at `+0x38D`, position at
///   `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900` (slot to player), `0x80056CF0` (query `4`),
/// `0x8012DE80`, `0x801C0BD0`, `0x80056E30`, `0x801C0540` and `0x8016F130`.
///
/// # Safety
/// `out` must be writable for 12 bytes and the rider model must be live.
///
/// # Confidence
/// medium - the branch, the calls and the stores are literal; the meanings of
/// query id `4` and of the `+0x108` transform owner are `// inferred:`.
pub unsafe fn write_rider_anchor(out: usize, actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        DActor::at(actor).owner_player() as i32 as u32
    ) as usize;

    if abi_call2!(0x8005_6CF0, player as u32, 4) == 0 {
        // observed: 0x8012DE80 fills a three-float record from the rider.
        let mut source = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8012_DE80, source.as_mut_ptr() as u32, player as u32);

        // unknown: 0x801C0BD0 builds a 12-word transform from three floats.
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        call_f32x3_u32(
            0x801C_0BD0,
            source[0],
            source[1],
            source[2],
            matrix.as_mut_ptr() as u32,
        );

        // unknown: 0x80056E30 returns the object whose local transform sits at
        // `+0x108`.
        let model = abi_call1!(0x8005_6E30, player as u32) as usize;
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            (model + 0x108) as u32,
            matrix.as_mut_ptr() as u32
        );

        // observed: 0x8016F130 decomposes the transform into three words.
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x8016_F130,
            matrix.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        platform::write_u32(out, position[0]);
        DaBlockTaruOut::at(out).set_unk_4(position[1]);
        DaBlockTaruOut::at(out).set_unk_8(position[2]);
    } else {
        platform::write_u32(out, DBaseActor::at(actor).pos().x().to_bits());
        DaBlockTaruOut::at(out).set_unk_4(DBaseActor::at(actor).pos().y().to_bits());
        DaBlockTaruOut::at(out).set_unk_8(DBaseActor::at(actor).pos().z().to_bits());
    }
}

/// Ages the five player-occupancy bytes at `+0x6A4..+0x6A8` by one frame.
///
/// # Original
/// - Ghidra: `FUN_80654960` at `0x80654960` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654960_FUN_80654960.c`
///
/// # Arguments
/// * `actor` - actor whose four per-player bytes and the trailing byte are
///   decremented.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count - 1` to each nonzero byte in `+0x6A4..+0x6A7` and to `+0x6A8`.
///
/// # Safety
/// `actor` must be writable at `+0x6A4..+0x6A8`.
///
/// # Confidence
/// high - the loop bounds and the two decrements are literal.
pub unsafe fn age_occupancy(actor: usize) {
    let mut offset = 0x6A4;
    while offset < 0x6A8 {
        let value = platform::read_u8(actor + offset);
        if value != 0 {
            platform::write_u8(actor + offset, value - 1);
        }
        offset += 1;
    }

    let last = DaBlockTaru::at(actor).hit_state();
    if last != 0 {
        DaBlockTaru::at(actor).set_hit_state(last - 1);
    }
}

/// Writes the two effect anchor points for one slot of this platform actor.
///
/// # Original
/// - Ghidra: `FUN_806549A0` at `0x806549A0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806549a0_FUN_806549a0.c`
///
/// # Arguments
/// * `actor` - platform actor; its `+0xAC`/`+0xB4` frame the anchor.
/// * `rider` - rider actor supplying `+0xBC`, `+0xD4` and `+0x16C`.
/// * `slot` - index into the per-slot float step table at `0x807C8870`.
///
/// # Returns
/// The `r3` value left by `0x80075FD0`; the export declares the callee as
/// `void`, but [`claim_rider_anchor`] tests the result.
///
/// # Side effects
/// Calls `0x80075FD0` with two position triples, the player mask and two flags.
///
/// # Safety
/// `actor` and `rider` must be live; `slot` must stay below the table length.
///
/// # Confidence
/// medium - the arithmetic and both triples are literal; the meaning of
/// `0x80075FD0` and of the per-slot table is `// unknown:`.
pub unsafe fn write_anchor_pair(actor: usize, rider: usize, slot: u32) -> u32 {
    let step = crate::game::layouts::Rel807C8870Record::at(crate::platform::rel(0x807C_8870)).entry(slot as usize);
    let x = DBaseActor::at(actor).pos().x()
        + (platform::read_f32(crate::platform::rel(0x807C_8878)) + platform::read_f32(crate::platform::rel(0x8082_8768))) * step;
    let y = DBaseActor::at(rider).prev_pos().y() + DBaseActor::at(rider).center_offset().y();
    let z = DBaseActor::at(actor).pos().z();
    let raised =
        x + platform::read_f32(crate::platform::rel(0x807C_887C)) * DActor::at(rider).cc().unk_24() * step;

    let base = crate::platform::GuestLocal::new( [x, y, z]);
    let top = crate::platform::GuestLocal::new( [raised, y, z]);
    abi_call6!(
        0x8007_5FD0,
        base.as_ptr() as u32,
        top.as_ptr() as u32,
        0,
        DActor::at(actor).layer() as u32,
        1,
        0
    )
}

/// Asks for the effect anchor of every live rider in front of or behind the
/// platform that has the mask bit.
///
/// # Original
/// - Ghidra: `FUN_80654A50` at `0x80654A50` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654a50_FUN_80654a50.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r25,r3`/`mr r26,r4`/`mr r27,r5` right after it are exactly the
///   three named arguments, and the epilogue `bl` was being passed `claimed`,
///   which is simply the routine's `r3` return.
///
/// # Arguments
/// * `actor` - the platform actor, incoming `r3`.
/// * `slot` - slot index, incoming `r4`; zero selects the forward walk.
/// * `out` - optional status word: `0` when untouched, `1` when a rider was
///   claimed, `2` when [`write_anchor_pair`] reported an effect.
///
/// # Returns
/// `1` when a rider was claimed, `0` otherwise.
///
/// # Side effects
/// Walks the `+0x5B4` rider chain through `0x80075230`, writes `out` and calls
/// [`write_anchor_pair`] for each such rider.
///
/// # Safety
/// The owner chain, every rider and `out` (when nonzero) must be valid.
///
/// # Confidence
/// medium - the walk, the masks `0x40`/`0x20` and the comparisons are literal;
/// the meaning of the three status values is `// inferred:`.
pub unsafe fn claim_rider_anchor(actor: usize, slot: u32, out: usize) -> u32 {
    let forward = slot == 0;

    if out != 0 {
        platform::write_u32(out, 0);
    }

    let mut claimed = 0u32;
    let mut node = DaBlockTaru::at(actor).rider_chain_b() as usize;
    while node != 0 {
        let rider = DaBlockTaruNode::at(node).unk_4() as usize;
        if rider != 0 {
            let state = DActor::at(rider).kind();
            if state == 1 || state == 2 {
                let rider_x = DBaseActor::at(rider).pos().x();
                let actor_x = DBaseActor::at(actor).pos().x();
                let in_front = if forward {
                    actor_x <= rider_x
                } else {
                    rider_x <= actor_x
                };
                if in_front {
                    let mask = if forward { 0x40 } else { 0x20 };
                    if out != 0 && (DaBlockTaruRider::at(rider).unk_10d4() & mask) != 0 {
                        platform::write_u32(out, 1);
                        if crate::platform::in_frame(crate::platform::rel(0x8065_49A0u32), || write_anchor_pair(actor, rider, slot)) != 0 {
                            platform::write_u32(out, 2);
                        }
                    }
                    claimed = 1;
                }
            }
        }
        node = abi_call2!(0x8007_5230, node as u32, (actor + DaBlockTaru::OFFSET_TIMER) as u32) as usize;
    }

    claimed
}

/// Spawns one of three rider-dependent effects on the first frame after a
/// landing query answers.
///
/// The ground query `0x80075270` returns `1`/`2` (spawn `0x282` and start the
/// bounce), `3` (spawn `0x284`) or `4` (spawn `0x283`). Each branch builds the
/// effect position from the actor's `+0xAC` x, the queried ground height and
/// the constant `0x807C8884`, then arms the actor's `+0xE8`/`+0xEC`/`+0x114`
/// velocity words.
///
/// # Original
/// - Ghidra: `FUN_80654B90` at `0x80654B90` (672 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654b90_FUN_80654b90.c`
///
/// # Arguments
/// * `actor` - platform actor; the one-shot flag is `+0x6A3`, the player mask
///   `+0x38F` and the variant byte `+0x2D1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80075270`, `0x80076530`, `0x800929F0`, `0x8006A4B0`,
/// `0x80198C30` (effect ids `0x282`/`0x283`/`0x284`), `0x80078410` and writes
/// five actor words.
///
/// # Safety
/// `actor` must be live and the effect/sound managers initialised.
///
/// # Confidence
/// medium - every id, branch and store is literal; the roles of
/// `0x800929F0`/`0x80078410` and of the three variant ids are `// inferred:`.
pub unsafe fn landing_effects(actor: usize) {
    if DaBlockTaru::at(actor).landing_done() != 0 {
        return;
    }

    let mask = DActor::at(actor).layer() as u32;
    // observed: the C seeds local_78[0] with 0x807C8850 and passes its address;
    // the query overwrites it with the ground height.
    let mut ground = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_8850))]);
    let query = call_f32x2_u32x2(
        0x8007_5270,
        DBaseActor::at(actor).pos().x(),
        platform::read_f32(crate::platform::rel(0x807C_8880)) + DBaseActor::at(actor).pos().y(),
        mask,
        ground.as_mut_ptr() as u32,
    );
    let height = ground[0];

    if query == 1 || query == 2 {
        // observed: f1 = x, f2 = the ground height the query left at r1+8.
        let variant = crate::platform::guest_fn!(0x8007_6530usize, fn(u32, u32, u32, f32, f32) -> u32)(
            mask,
            DaBlockTaru::at(actor).variant() as u32,
            0,
            DBaseActor::at(actor).pos().x(),
            f32::from_bits(height),
        );
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x(),
            f32::from_bits(height),
            platform::read_f32(crate::platform::rel(0x807C_8884)),
        ]);
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_8878)); 3]);
        abi_call5!(
            0x8009_29F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            (variant < 3) as u32 | (mask << 0x10),
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32
        );

        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x8006_A4B0,
            record.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x282,
            record.as_mut_ptr() as u32,
            0
        );
        call_f32x2_u32x2(
            0x8007_8410,
            position[0],
            position[1],
            platform::read_u32(0x8042_9DD0),
            4,
        );

        let down = platform::read_f32(crate::platform::rel(0x807C_888C));
        let speed = DBaseActor::at(actor).speed().x() * platform::read_f32(crate::platform::rel(0x807C_8890));
        let clamp = DBaseActor::at(actor).speed().y() < down;
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8888))));
        DBaseActor::at(actor).speed_target().set_y(down);
        DBaseActor::at(actor).speed().set_x(speed);
        if clamp {
            DBaseActor::at(actor).speed().set_y(down);
        }
        DaBlockTaru::at(actor).set_landing_done(1);
    } else if query == 4 {
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x(),
            f32::from_bits(height),
            platform::read_f32(crate::platform::rel(0x807C_8884)),
        ]);
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_8878)); 3]);
        abi_call5!(
            0x8009_29F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            (mask << 0x10) | 7,
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32
        );

        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x8006_A4B0,
            record.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x283,
            record.as_mut_ptr() as u32,
            0
        );
        call_f32x2_u32x2(
            0x8007_8410,
            position[0],
            position[1],
            platform::read_u32(0x8042_9DD0),
            6,
        );
        DaBlockTaru::at(actor).set_landing_done(1);
    } else if query == 3 {
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x(),
            f32::from_bits(height),
            platform::read_f32(crate::platform::rel(0x807C_8884)),
        ]);
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_8878)); 3]);
        abi_call5!(
            0x8009_29F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            (mask << 0x10) | 5,
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32
        );

        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x8006_A4B0,
            record.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x284,
            record.as_mut_ptr() as u32,
            0
        );
        call_f32x2_u32x2(
            0x8007_8410,
            position[0],
            position[1],
            platform::read_u32(0x8042_9DD0),
            6,
        );
        DaBlockTaru::at(actor).set_landing_done(1);
    }
}

/// Builds the platform actor after allocation.
///
/// # Original
/// - Ghidra: `FUN_80654E30` at `0x80654E30` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654e30_FUN_80654e30.c`
///
/// # Arguments
/// * `actor` - freshly allocated actor.
///
/// # Returns
/// `1` in `r3`, as the C's final `return 1`.
///
/// # Side effects
/// Resets the position/velocity block, builds the `+0x148` animation and
/// `+0x1EC` mover, registers the movement range through `0x8007FA40` with
/// [`event_handler`] as callback, and publishes the `+0x394` interface.
///
/// # Safety
/// `actor` must have the full `0x6B0`-byte layout and the managers used by the
/// sub-object constructors must be live.
///
/// # Confidence
/// medium - every call and store is literal; the meaning of `0x801` at `+0x670`
/// and of the four constants is `// unknown:`.
pub unsafe fn build_80654e30(actor: usize) -> u32 {
    DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8894))));
    DActor::at(actor).set_owner_player((0xFF as u8) as i8);
    crate::platform::in_frame(crate::platform::rel(0x8065_4300u32), || load_models(actor));

    let zero = platform::read_f32(crate::platform::rel(0x807C_8850));
    let word = platform::read_u32(crate::platform::rel(0x807C_8898));
    let other = platform::read_u32(crate::platform::rel(0x807C_889C));
    DActor::at(actor).visible_offset().set_x(zero);
    DActor::at(actor).visible_offset().set_y(f32::from_bits(word));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(other));
    DBaseActor::at(actor).center_offset().set_x(zero);
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(word));
    DBaseActor::at(actor).center_offset().set_z(zero);

    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor as u32, crate::platform::rel(0x807E_5B5Cu32));
    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    reset_orientation(actor);
    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor as u32,
        crate::platform::rel(0x807C_8820u32),
        actor + DaBlockTaru::OFFSET_ORIENTATION,
        actor + DaBlockTaru::OFFSET_ORIENTATION + 12
    );

    // unknown: 0x8007FA40 registers the mover range and its state callback.
    call_f64x4_u32x8(
        0x8007_FA40,
        -(platform::read_f32(crate::platform::rel(0x8082_8758)) as f64),
        platform::read_f32(crate::platform::rel(0x8082_8754)) as f64,
        platform::read_f32(crate::platform::rel(0x8082_8758)) as f64,
        platform::read_f32(crate::platform::rel(0x807C_8850)) as f64,
        (actor + DaBlockTaru::OFFSET_TIMER) as u32,
        actor as u32,
        crate::platform::rel(0x8065_4240), // event_handler, the per-frame event handler
        0,
        0,
        1,
        0,
        0,
    );

    DaBlockTaru::at(actor).set_layer_copy(DActor::at(actor).layer());
    DaBlockTaru::at(actor).set_unk_670(0x801);
    abi_call1!(0x8007_F900, actor + DaBlockTaru::OFFSET_TIMER);
    vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8780));
    1
}

/// Per-frame driver: ages the occupancy bytes, refreshes the rider latch and
/// either answers the `+0x6A0` hold state or runs the ground probe.
///
/// # Original
/// - Ghidra: `FUN_80654F60` at `0x80654F60` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80654f60_FUN_80654f60.c`
///
/// # Arguments
/// * `actor` - platform actor; hold flag at `+0x6A0`, interface at `+0x394`.
///
/// # Returns
/// `1` in `r3`, as the C's final `return 1`.
///
/// # Side effects
/// Calls [`age_occupancy`], [`has_contact_rider`], [`restart_hold_timer`], `0x80064F50`,
/// virtual slots `+0x10`/`+0x18`, `0x8007FDA0`, [`is_on_ground_surface`] and
/// [`spawn_quicksand`].
///
/// # Safety
/// `actor` must be a live platform actor with a valid `+0x394` interface.
///
/// # Confidence
/// high - every call, guard and descriptor is literal; the argument the export
/// drops for [`age_occupancy`] is the actor itself.
pub unsafe fn execute_frame(actor: usize) -> u32 {
    age_occupancy(actor);
    if crate::platform::call1(crate::platform::rel(0x8065_4670usize), actor as u32) != 0 {
        crate::platform::call1(crate::platform::rel(0x8065_4700usize), actor as u32);
    }

    if DaBlockTaru::at(actor).hold_flag() == 0 {
        // unknown: 0x80064F50 answers the "object still busy" query.
        if abi_call2!(0x8006_4F50, actor as u32, 0) == 0 {
            vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
            abi_call1!(0x8007_FDA0, actor + DaBlockTaru::OFFSET_TIMER);
            if crate::platform::call1(crate::platform::rel(0x8065_4580usize), actor as u32) != 0 {
                crate::platform::call1(crate::platform::rel(0x8065_4600usize), actor as u32);
            }
        }
    } else {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_8840),
        );
    }
    1
}

/// Releases the animation and mover blocks of the platform actor.
///
/// # Original
/// - Ghidra: `FUN_80655060` at `0x80655060` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655060_FUN_80655060.c`
///
/// # Arguments
/// * `actor` - platform actor; animation at `+0x148`, mover at `+0x5A0`.
///
/// # Returns
/// `1` in `r3`, the C's unconditional `return 1`.
///
/// # Side effects
/// Calls `0x8008C380` and `0x8007F950`.
///
/// # Safety
/// Both sub-objects must have been constructed.
///
/// # Confidence
/// high - both calls and the constant return are literal.
pub unsafe fn release_blocks(actor: usize) -> u32 {
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    abi_call1!(0x8007_F950, actor + DaBlockTaru::OFFSET_TIMER);
    1
}

/// Fires sound event `0x15F` at the transform of `this`.
///
/// Builds a 28-byte transform from `this`, copies it into an 8-byte payload and
/// submits it to the singleton at `0x80429D60`.
///
/// # Original
/// - Ghidra: `FUN_80653b60` at `0x80653B60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653b60_FUN_80653b60.c`
///
/// # Arguments
/// * `this` - source object (an actor transform) forwarded to `0x8006CED0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 28 stack bytes and 8 more, then submits one sound request.
///
/// # Safety
/// `0x8006CED0` must accept `this` as its source transform and the singleton
/// cell `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the three call targets, their argument registers (`r3` = stack
/// buffers, `r4` = `this`, id `0x15F`, `r6 = 0`) and the stack spans
/// (`r1+0x10..0x2C` and `r1+8..0x10`) are literal.
pub unsafe fn play_sound_15f(this: usize) {
    // unknown: 0x8006CED0 composes the 28-byte transform from `this`; the same
    // two-stage shape (compose, then copy into a smaller payload) appears at
    // 0x8006CED0/0x8006A4B0 call sites throughout this module.
    let mut transform = crate::platform::GuestLocal::new( [0u32; 7]);
    abi_call2!(0x8006_CED0, transform.as_mut_ptr() as u32, this);
    let sound = platform::read_u32(0x8042_9D60);
    let mut payload = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        payload.as_mut_ptr() as u32,
        transform.as_ptr() as u32
    );
    abi_call4!(0x8019_8C30, sound, 0x15F, payload.as_ptr() as u32, 0);
}

/// Fires sound event `0x160` at the transform of `this`.
///
/// Byte-for-byte the same body as [`play_sound_15f`] with the next sound id.
///
/// # Original
/// - Ghidra: `FUN_80653bc0` at `0x80653BC0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653bc0_FUN_80653bc0.c`
///
/// # Arguments
/// * `this` - source object (an actor transform) forwarded to `0x8006CED0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 28 stack bytes and 8 more, then submits one sound request.
///
/// # Safety
/// Same as [`play_sound_15f`]; `0x80429D60` must be initialised.
///
/// # Confidence
/// high - identical to `0x80653B60` except for `li r4,352` (`0x160`), verified
/// word by word against the REL.
pub unsafe fn play_sound_160(this: usize) {
    // unknown: 0x8006CED0 composes the 28-byte transform from `this`.
    let mut transform = crate::platform::GuestLocal::new( [0u32; 7]);
    abi_call2!(0x8006_CED0, transform.as_mut_ptr() as u32, this);
    let sound = platform::read_u32(0x8042_9D60);
    let mut payload = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        payload.as_mut_ptr() as u32,
        transform.as_ptr() as u32
    );
    abi_call4!(0x8019_8C30, sound, 0x160, payload.as_ptr() as u32, 0);
}

/// Tests an incoming record against one of the actor's two cached extents.
///
/// # Original
/// - Ghidra: `FUN_80653ce0` at `0x80653CE0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80653ce0_FUN_80653ce0.c`
///
/// # Arguments
/// * `this` - actor holding the candidate extents `+0x70` and `+0x74`.
/// * `other` - record whose `+4` word points at a sub-object with the float
///   `+0xEC`; the byte at `+0x2D` picks the extent (`0x0B` = `+0x74`,
///   anything else = `+0x70`).
///
/// # Returns
/// `1` when the selected extent is negative and `-extent` times the float at `0x807C8854` is below the
/// table entry selected by the sign of `other->[+4]->+0xEC`, otherwise `0`.
///
/// # Side effects
/// None; pure reads.
///
/// # Safety
/// `[other+4]` must resolve to a readable object and both records must expose
/// the fields above.
///
/// # Confidence
/// high - the two `fcmpo`/`bge` pairs match Ghidra's `<` tests, `cntlzw` of the
/// `0.0 < x` predicate folds to the 0/1 index, and the table at `0x807C8848`
/// reads `[2.0, 2.0]` with `0.0`/`2.0` at `+8`/`+0xC`.
pub unsafe fn check_taru_extent_80653ce0(this: usize, other: usize) -> u32 {
    let sub_object = DaBlockTaruOther::at(other).unk_4() as usize;
    let probe = DaBlockTaruSubObject::at(sub_object).unk_ec();

    // observed: `cntlzw` of the `0.0 < probe` predicate yields 1 when the
    // comparison is false, i.e. index 1 for `probe <= 0.0`, index 0 otherwise.
    let index = if platform::read_f32(crate::platform::rel(0x807C_8850)) < probe {
        0
    } else {
        1
    };

    let extent = if DaBlockTaruOther::at(other).unk_2d() == 0x0B {
        f32::from_bits(DBaseActor::at(this).actor_link_next())
    } else {
        f32::from_bits(DBaseActor::at(this).actor_link_prev())
    };

    let zero = platform::read_f32(crate::platform::rel(0x807C_8850));
    if extent < zero
        && platform::read_f32(crate::platform::rel(0x807C_8854)) * -extent
            < crate::game::layouts::Rel807C8848Record::at(crate::platform::rel(0x807C_8848)).entry(index)
    {
        1
    } else {
        0
    }
}

/// State `Quit`, entry: tail call of `0x80654740`.
///
/// # Original
/// - Address: `0x80655860` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_block_taru_initialize_state_quit(this: usize) {
    burst_block_taru_80654740(this);
}

/// Ends the barrel: plays sound 719 at its screen position, starts three
/// effects at its position plus the offset at `+0xD0`, and removes it through
/// `0x80064D10(this, 0)`. The two effect scales are function statics built on
/// first use.
///
/// # Original
/// - Address: `0x80654740` (`d_basesNP`), 316 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// medium - calls, constants and offsets are literal; the sound and effect roles are inferred. Not proven by a run.
pub unsafe fn burst_block_taru_80654740(this: usize) {
    let sound = crate::platform::read_u32(0x8042_9D60);
    let mut screen = crate::platform::GuestLocal::new([0u32; 2]);
    crate::platform::call2(0x8006_A4B0, screen.as_mut_ptr() as u32, (this + 0xAC) as u32);
    crate::platform::call4(0x8019_8C30, sound, 719, screen.as_mut_ptr() as u32, 0);

    let mut position = crate::platform::GuestLocal::new([0f32; 3]);
    position[0] = crate::platform::read_f32(this + 0xAC) + crate::platform::read_f32(this + 0xD0);
    position[1] = crate::platform::read_f32(this + 0xB0) + crate::platform::read_f32(this + 0xD4);
    position[2] = crate::platform::read_f32(crate::platform::rel(0x807C_8860));

    let statics: usize = crate::platform::rel(0x8082_8750);
    for (guard, scale, value) in [(0x120, 0x124, crate::platform::rel(0x807C_8864usize)), (0x130, 0x134, crate::platform::rel(0x807C_8868usize))] {
        if crate::platform::read_u8(statics + guard) == 0 {
            let value = crate::platform::read_f32(value);
            crate::platform::write_f32(statics + scale, value);
            crate::platform::write_f32(statics + scale + 4, value);
            crate::platform::write_f32(statics + scale + 8, value);
            crate::platform::write_u8(statics + guard, 1);
        }
    }

    for (name, scale) in [(0x807E_5C08u32, 0x124), (0x807E_5C1C, 0x134), (0x807E_5C30, 0x124)] {
        crate::platform::call5(0x8016_C890, crate::platform::rel(name), 0, position.as_mut_ptr() as u32, 0, (statics + scale) as u32);
    }
    crate::platform::call2(0x8006_4D10, this as u32, 0);
}
