//! `daLiftSlideKinoko_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806dce40Field};
use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaLiftSlideKinoko, FBase};
use crate::game::layouts::{DActor, DaLiftSlideKinokoChild};
use crate::game::layouts::{DaLiftSlideKinokoNode};


/// Steps one bite/gear countdown and re-applies the plane heights.
///
/// # Original
/// - Ghidra: `FUN_806ddf50` at `0x806DDF50` (204 bytes)
/// - Symbol: `daLiftSlideKinoko_c::executeState_StretchMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ddf50_FUN_806ddf50.c`
///
/// # Arguments
/// * `actor` - lift actor; countdown `+0x724`, phase `+0x720`, interface
///   `+0x394`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x724`; at zero it switches the interface to state `0x8082DD28`.
/// Otherwise it advances `+0x720` by `0x2C8`, clamps a negative result to
/// `0x8000`, and posts sound `0x2C3` through `0x80199390` with the actor id and
/// the position copied by `0x8006A4B0`. It finally stores the phase-to-height
/// conversion from `0x806DDA10` into `+0x710` and calls [`recompute_lift_slide_planes_806ddaf0`].
///
/// # Safety
/// `actor` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - the countdown, the wrap, the sound id and the two calls are literal.
pub unsafe fn execute_state_stretch_move(actor: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(actor as usize)
        .unk_724()
        .wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_724(remaining);
    if remaining == 0 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_DD28),
        );
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(actor as usize)
            .unk_720()
            .wrapping_add(0x2C8);
        crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_720(phase);
        if (phase as i16) < 0 {
            crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_720(0x8000);
        }
        let sound = platform::read_u32(0x8042_9D60);
        let id = FBase::at(actor).id();
        let mut position = crate::platform::GuestLocal::new([0u32; 3]);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            actor + DBaseActor::OFFSET_POS
        );
        abi_call5!(
            0x8019_9390,
            sound,
            0x2C3,
            id,
            position.as_mut_ptr() as u32,
            0
        );
    }
    let height = call_u32x2_f32(
        crate::platform::rel(0x806D_DA10),
        actor as u32,
        crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).unk_720() as u32,
    );
    crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_710(height);
    crate::platform::call1(crate::platform::rel(0x806D_DAF0usize), actor as u32);
}

/// Steps the second bite/gear countdown and re-applies the plane heights.
///
/// # Original
/// - Ghidra: `FUN_806de1c0` at `0x806DE1C0` (204 bytes)
/// - Symbol: `daLiftSlideKinoko_c::executeState_ShrinkMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de1c0_FUN_806de1c0.c`
///
/// # Arguments
/// * `actor` - lift actor; countdown `+0x724`, phase `+0x720`, interface
///   `+0x394`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`execute_state_stretch_move`] with three differences: the state is
/// `0x8082DE28`, the phase step is `0x2C8` clamped to `0` when it does not go
/// negative, and the sound id is `0x2C4`.
///
/// # Safety
/// `actor` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - the clamp direction, the state pointer and the sound id are literal and
/// differ from [`execute_state_stretch_move`] exactly as the export shows.
pub unsafe fn execute_state_shrink_move(actor: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(actor as usize)
        .unk_724()
        .wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_724(remaining);
    if remaining == 0 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_DE28),
        );
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(actor as usize)
            .unk_720()
            .wrapping_add(0x2C8);
        crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_720(phase);
        if (phase as i16) >= 0 {
            crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_720(0);
        }
        let sound = platform::read_u32(0x8042_9D60);
        let id = FBase::at(actor).id();
        let mut position = crate::platform::GuestLocal::new([0u32; 3]);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            actor + DBaseActor::OFFSET_POS
        );
        abi_call5!(
            0x8019_9390,
            sound,
            0x2C4,
            id,
            position.as_mut_ptr() as u32,
            0
        );
    }
    let height = call_u32x2_f32(
        crate::platform::rel(0x806D_DA10),
        actor as u32,
        crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).unk_720() as u32,
    );
    crate::game::layouts::DaLiftSlideKinoko::at(actor as usize).set_unk_710(height);
    crate::platform::call1(crate::platform::rel(0x806D_DAF0usize), actor as u32);
}

/// Counts down the effect timer; on expiry resets the `+0x394` interface,
/// otherwise advances the visual phase.
///
/// # Original
/// - Ghidra: `FUN_806de0b0` at `0x806DE0B0` (132 bytes)
/// - Symbol: `daLiftSlideKinoko_c::executeState_ShrinkReady()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de0b0_FUN_806de0b0.c`
///
/// # Arguments
/// * `this` - object with timer `+0x724`, phase `+0x722` and interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer byte; on expiry calls the `+0x18` virtual of `this+0x394`
/// with the descriptor `0x8082DDA8`, otherwise evaluates one discarded sine and
/// steps the phase by `0x800`.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a live interface object.
///
/// # Confidence
/// medium - the countdown, branch, phase step and sine argument are literal;
/// the reset target is a virtual call and `0x8082DDA8` is a BSS cell whose
/// contents are never written by this REL.
pub unsafe fn execute_state_shrink_ready(this: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_724().wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_724(remaining);

    if remaining == 0 {
        // observed: `lwzu r12,916(r3)` moves the receiver to `this+0x394`.
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DDA8));
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_722();
        let _discarded = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0)),
        );
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_722(phase.wrapping_add(0x800));
    }
}

/// Byte-for-byte twin of [`execute_state_shrink_ready`] with the `0x8082DEA8` reset
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_806de320` at `0x806DE320` (132 bytes)
/// - Symbol: `daLiftSlideKinoko_c::executeState_StretchReady()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de320_FUN_806de320.c`
///
/// # Arguments
/// * `this` - object with timer `+0x724`, phase `+0x722` and interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`execute_state_shrink_ready`]; only the interface argument (`0x8082DEA8` rather
/// than `0x8082DDA8`) and one branch displacement differ.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a live interface object.
///
/// # Confidence
/// medium - the two ranges differ in exactly two words; both are transcribed
/// literally, and the reset descriptor is a BSS cell.
pub unsafe fn execute_state_stretch_ready(this: usize) {
    let remaining = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_724().wrapping_sub(1);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_724(remaining);

    if remaining == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DEA8));
    } else {
        let phase = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_722();
        let _discarded = f32_of_f32(
            0x8023_7BD0,
            phase as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0)),
        );
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_722(phase.wrapping_add(0x800));
    }
}


/// Loads `g3d/lift_kinoko_yoko.brres` and its two stalk panes.
///
/// # Original
/// `FUN_806DD650`, `0x806DD650`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/806dd650_FUN_806dd650.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D4`, resource `+0x3F0`, parts
///   `+0x3F4`/`+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_kinoko_yoko_807fbfc8` from
/// `s_g3d_lift_kinoko_yoko_brres_807fbfac` and binds the `_kuki_U` pane with
/// priority `0x25` and `_kuki_T` with `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both pane names, priorities and the accessor release are explicit.
pub unsafe fn load_lift_slide_kinoko_resources_806dd650(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_BFC8u32),
        crate::platform::rel(0x807F_BFACu32)
    );
    DaLiftSlideKinoko::at(actor).set_brres_resource(resource);

    let stalk_u = abi_call2!(0x8023_9E30, actor + DaLiftSlideKinoko::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_BFE0u32));
    let mut stalk_u_slot = crate::platform::GuestLocal::new( [stalk_u]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F4,
        stalk_u_slot.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);

    let stalk_t = abi_call2!(0x8023_9E30, actor + DaLiftSlideKinoko::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_BFF8u32));
    let mut stalk_t_slot = crate::platform::GuestLocal::new( [stalk_t]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x434,
        stalk_t_slot.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x434);
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}

/// Allocates and constructs the unnamed `0x728`-byte lift actor.
///
/// # Original
/// - Ghidra: `FUN_806dce40` at `0x806DCE40` (204 bytes)
/// - Symbol: `daLiftSlideKinoko_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dce40_FUN_806dce40.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806dce40(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x728`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, installs the vtable `0x807FC010` at
/// `+0x60`, initialises the accessors `+0x3D4` and `+0x474`, clears `+0x3F0` and
/// `+0x490`, builds the motion holders `+0x3F4` and `+0x434`, and creates two
/// `0x802DC9A0` arrays: three `0x40`-stride elements at `+0x494` and three
/// `0x60`-stride elements at `+0x5BC`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store, element size and element count is explicit;
/// the class identity is `// unknown:`.
pub unsafe fn class_init_806dce40() -> usize {
    let this = abi_call1!(0x8016_28C0, 0x728) as usize;
    if this != 0 {
        abi_call1!(0x8006_6FC0, this);
        platform::write_u32(this + crate::game::layouts::DaLiftSlideKinoko::OFFSET_VPTR, crate::platform::rel(0x807F_C010));
        abi_call1!(0x8006_9020, this + 0x3D4);
        DaLiftSlideKinoko::at(this).set_brres_resource(0);
        abi_call1!(0x8016_9CD0, this + 0x3F4);
        abi_call1!(0x8016_9CD0, this + 0x434);
        abi_call1!(0x8006_9020, this + 0x474);
        DaLiftSlideKinoko::at(this).set_unk_490(0);
        abi_call5!(0x802D_C9A0, this + 0x494, 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        abi_call5!(0x802D_C9A0, this + 0x5BC, 0x800D_B130, crate::platform::rel(0x8066_91D0u32), 0x60, 3);
    }
    this
}

/// Places the lift's two stepping planes for the current frame.
///
/// # Original
/// - Ghidra: `FUN_806dd510` at `0x806DD510` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dd510_FUN_806dd510.c`
///
/// # Arguments
/// * `actor` - lift actor; height `+0xB0`, phase `+0x704`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6EC = phase * 0x807CB9CC - 0x807CB9B0` and
/// `+0x6E0 = 0x807CB9C4 + height + 0x807CB9D8 * phase`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two `f32` expressions and the four constants are literal.
pub unsafe fn place_lift_slide_planes_806dd510(actor: usize) {
    let base = platform::read_f32(crate::platform::rel(0x807C_B9C4)) + DBaseActor::at(actor).pos().y();
    let scaled = platform::read_f32(crate::platform::rel(0x807C_B9D8)) * DaLiftSlideKinoko::at(actor).cycle_phase();
    DaLiftSlideKinoko::at(actor).set_unk_6ec(DaLiftSlideKinoko::at(actor).cycle_phase() * platform::read_f32(crate::platform::rel(0x807C_B9CC))
            - platform::read_f32(crate::platform::rel(0x807C_B9B0)));
    DaLiftSlideKinoko::at(actor).set_plane_a_height(base + scaled);
}

// ---------------------------------------------------------------------------
// Wave 122: 0x806D bucket, part 2 (0x806DDA70..0x806DFF70)
// ---------------------------------------------------------------------------

/// Reports whether one child node is a live player that owns a specific mode.
///
/// # Original
/// - Ghidra: `FUN_806dda70` at `0x806DDA70` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dda70_FUN_806dda70.c`
///
/// # Arguments
/// * `owner` - the actor that owns the list; unused by the body.
/// * `node` - one child link of a `+0x5CC`-style list.
///
/// # Returns
/// `1` when the child's kind byte is `3`, bit `0` of `+0x4FC` is set and virtual
/// slot `+0x14` of the object returned by interface slot `+0x28` reports a
/// non-zero value for the query word `0x80353A64`; otherwise `0`.
///
/// # Side effects
/// None beyond the two virtual calls.
///
/// # Safety
/// `node` must be live, `node + 4` must hold the child actor, and its `+0x394`
/// interface must be constructed.
///
/// # Confidence
/// high - both virtual slots, the kind byte, the flag test and the query word are
/// literal; only the meaning of `0x80353A64` is `// unknown:`.
pub unsafe fn test_lift_slide_child_mode_806dda70(owner: usize, node: usize) -> u32 {
    let _ = owner;
    let child = DaLiftSlideKinokoNode::at(node).unk_4() as usize;
    if DaLiftSlideKinokoChild::at(child).unk_38c() == 3 && (DaLiftSlideKinokoChild::at(child).unk_4fc() & 1) != 0 {
        let queried = vmethod0(child + 0x394, 0x28) as usize;
        // observed: the C's `(-value | value) < 0` is the sign test of the
        // returned word, i.e. "not zero".
        let answer = vmethod1(queried, 0x14, 0x8035_3A64);
        if (answer as i32) != 0 {
            return 1;
        }
    }
    0
}

/// Recomputes the plane heights and mirror offsets from the current phase.
///
/// # Original
/// - Ghidra: `FUN_806ddaf0` at `0x806DDAF0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ddaf0_FUN_806ddaf0.c`
///
/// # Arguments
/// * `actor` - lift actor; phase `+0x710`, extent `+0x71C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-runs [`rescale_lift_slide_riders_806ddba0`], then
/// pushes `0x800DB2D0(0x807CB9E8, 0x807CB9EC, (1 + rate / 0x807CB98C), +0x5BC)`
/// and mirrors the resulting half-height into `+0x668` and `+0x6C8`, copying the
/// `+0x71C` word into `+0x66C` and `+0x6CC`.
///
/// # Safety
/// `actor` must be live and `+0x5BC` must be a writable transform record.
///
/// # Confidence
/// medium - the stores are literal; the export widens the single-precision
/// arithmetic to `double` because `0x800DB2D0` has no prototype, so the ratio is
/// rebuilt in `f32`.
pub unsafe fn recompute_lift_slide_planes_806ddaf0(actor: usize) {
    crate::platform::call1(crate::platform::rel(0x806D_DBA0usize), actor as u32);

    let span = platform::read_f32(crate::platform::rel(0x807C_B98C));
    let rate = platform::read_f32(crate::platform::rel(0x807C_B9D8))
        * DaLiftSlideKinoko::at(actor).unk_710();
    call_f32x3_u32(
        0x800D_B2D0,
        platform::read_f32(crate::platform::rel(0x807C_B9E8)),
        platform::read_f32(crate::platform::rel(0x807C_B9EC)),
        (rate + span) / span,
        (actor + 0x5BC) as u32,
    );

    let half = platform::read_f32(crate::platform::rel(0x807C_B9EC)) + rate;
    DaLiftSlideKinoko::at(actor).set_mirror_extent_a(DaLiftSlideKinoko::at(actor).extent());
    DaLiftSlideKinoko::at(actor).set_mirror_half_a(half);
    DaLiftSlideKinoko::at(actor).set_mirror_extent_b(DaLiftSlideKinoko::at(actor).extent());
    DaLiftSlideKinoko::at(actor).set_mirror_half_b(-half);
}

/// Flags the riders of both player lists and rescales their heights.
///
/// # Original
/// - Ghidra: `FUN_806ddba0` at `0x806DDBA0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ddba0_FUN_806ddba0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the ferry actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the two lists whose offsets come from the words at `0x807CB9F0` and
/// `0x807CB9F4` (`value * 0x60 + 0x5CC`): sets bit `3` of every node's `+0x30`
/// byte when [`test_lift_slide_child_mode_806dda70`] reports the node, then re-applies the
/// `+0x274 & 0x3F` test for kinds `3` and `0`. It computes
/// `0x807CB9F8 * (1 + 0x807CB9D8 * phase / 0x807CB98C)`, rescales the `+0x24`
/// height of every unflagged node of the first list by the ratio against `+0x714`
/// and finally stores the new total in `+0x714`.
///
/// # Safety
/// `actor` must be live and every chain node must be live.
///
/// # Confidence
/// medium - every offset, mask and constant is literal; the `double` division in
/// the export is the missing-prototype rendering of a single-precision divide,
/// and the two list selectors are read back from `.sdata` rather than assumed.
pub unsafe fn rescale_lift_slide_riders_806ddba0(actor: usize) {

    let mut index = 0usize;
    while index < 2 {
        let offset = crate::game::layouts::Rel807CB9F0Record::at(crate::platform::rel(0x807C_B9F0)).entry(index) as usize * 0x60 + 0x5CC;
        let mut node = platform::read_u32(actor + offset) as usize;
        while node != 0 {
            let child = DaLiftSlideKinokoNode::at(node).unk_4() as usize;
            if crate::platform::in_frame(crate::platform::rel(0x806D_DA70u32), || test_lift_slide_child_mode_806dda70(actor, node)) != 0 {
                DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() | 8);
            }
            let kind = DActor::at(child).kind() as i8;
            if kind == 3 || kind == 0 {
                if DActor::at(child).bc().unk_88() & 0x3F == 0 {
                    DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() & 0xF7);
                } else {
                    DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() | 8);
                }
            }
            node = DaLiftSlideKinokoNode::at(node).unk_c() as usize;
        }
        index += 1;
    }

    let span = platform::read_f32(crate::platform::rel(0x807C_B98C));
    let ratio = (platform::read_f32(crate::platform::rel(0x807C_B9D8)) * DaLiftSlideKinoko::at(actor).unk_710() + span)
        / span;
    let total = platform::read_f32(crate::platform::rel(0x807C_B9F8)) * ratio;

    let mut node = DaLiftSlideKinoko::at(actor).rider_list_head() as usize;
    while node != 0 {
        let child = DaLiftSlideKinokoNode::at(node).unk_4() as usize;
        if crate::platform::in_frame(crate::platform::rel(0x806D_DA70u32), || test_lift_slide_child_mode_806dda70(actor, node)) == 0 {
            let mut rescale = true;
            let kind = DActor::at(child).kind() as i8;
            if kind == 3 || kind == 0 {
                if DActor::at(child).bc().unk_88() & 0x3F == 0 {
                    DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() & 0xF7);
                } else {
                    rescale = false;
                    DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() | 8);
                }
            }
            if rescale {
                // observed 0x806DDCFC..0x806DDD08: `lfs f0,0x714` / `lfs f1,0x24` /
                // `fdivs f0,f31,f0` / `fmuls f0,f0,f1` - one rounding to binary32.
                let factor = total / DaLiftSlideKinoko::at(actor).total_height();
                DaLiftSlideKinokoNode::at(node).set_unk_24(factor * DaLiftSlideKinokoNode::at(node).unk_24());
            }
        } else {
            DaLiftSlideKinokoNode::at(node).set_unk_30(DaLiftSlideKinokoNode::at(node).unk_30() | 8);
        }
        node = DaLiftSlideKinokoNode::at(node).unk_c() as usize;
    }

    DaLiftSlideKinoko::at(actor).set_total_height(total);
}

/// Refreshes the four per-player presence words and rebases the plane when one
/// of them changes.
///
/// # Original
/// - Ghidra: `FUN_806ddd40` at `0x806DDD40` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ddd40_FUN_806ddd40.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the ferry actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Collects a four-slot presence map by asking virtual slot `+0x6C` of every
/// kind-`1`/kind-`2` child for its slot byte, walks both lists and then the first
/// list again to fill the map, compares it against the four words at
/// `+0x6F4..+0x700`, and copies `+0x5B6` into `+0x5A8` when any lane differs.
///
/// # Safety
/// `actor` must be live; the `+0x5CC` chains and every child's `+0x60` vtable
/// must be valid.
///
/// # Confidence
/// medium - all offsets, mask values and the final copy are literal; the callee
/// of virtual slot `+0x6C` is unprototyped, so the returned byte is read through
/// the returned pointer.
pub unsafe fn refresh_lift_slide_presence_806ddd40(actor: usize) {
    let mut presence = [0i32; 4];

    let mut index = 0usize;
    while index < 2 {
        let offset = crate::game::layouts::Rel807CB9F0Record::at(crate::platform::rel(0x807C_B9F0)).entry(index) as usize * 0x60 + 0x5CC;
        let mut node = platform::read_u32(actor + offset) as usize;
        while node != 0 {
            let child = DaLiftSlideKinokoNode::at(node).unk_4() as usize;
            let kind = DActor::at(child).kind() as i8;
            if kind == 1 || kind == 2 {
                let result = actor_method0(child, 0x6C) as usize;
                let slot = platform::read_u8(result) as i8;
                if slot != -1 && (slot as usize) < 4 {
                    presence[slot as usize] = 1;
                }
            }
            node = DaLiftSlideKinokoNode::at(node).unk_c() as usize;
        }
        index += 1;
    }

    // observed: the C repeats the scan over the first list a second time.
    let mut node = DaLiftSlideKinoko::at(actor).rider_list_head() as usize;
    while node != 0 {
        let child = DaLiftSlideKinokoNode::at(node).unk_4() as usize;
        let kind = DActor::at(child).kind() as i8;
        if kind == 1 || kind == 2 {
            let result = actor_method0(child, 0x6C) as usize;
            let slot = platform::read_u8(result) as i8;
            if slot != -1 && (slot as usize) < 4 {
                presence[slot as usize] = 1;
            }
        }
        node = DaLiftSlideKinokoNode::at(node).unk_c() as usize;
    }

    let mut changed = false;
    let mut pair = 0usize;
    while pair < 2 {
        let base = actor + 0x6F4 + pair * 8;
        let wanted = [presence[pair * 2], presence[pair * 2 + 1]];
        let mut lane = 0usize;
        while lane < 2 {
            let field = base + lane * 4;
            let current = ActUnk806dce40Field::at(field as usize).unk_0();
            if (current == 0 && wanted[lane] == 1) || (current == 1 && wanted[lane] == 0) {
                changed = true;
            }
            ActUnk806dce40Field::at(field as usize).set_unk_0(wanted[lane]);
            lane += 1;
        }
        pair += 1;
    }

    if changed {
        DaLiftSlideKinoko::at(actor).set_lane_state(DaLiftSlideKinoko::at(actor).unk_5b6());
    }
}

/// Tears down the `0x728`-byte lift object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806de400` at `0x806DE400` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806de400_FUN_806de400.c`
///
/// # Arguments
/// * `object` - object built by [`class_init_806dce40`]; may be null.
/// * `free` - when positive, the storage is released after teardown.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Destroys the three `0x60`-byte records at `+0x5BC` and the three `0x40`-byte
/// records at `+0x494`, releases the `+0x474` holder, both model holders
/// (`+0x434`, `+0x3F4`) and the accessor at `+0x3D4`, runs the base destructor
/// `0x800671B0`, and finally frees through `0x80162920` when `free > 0`.
///
/// # Safety
/// `object` must be a live object of this family; `free` must reflect ownership.
///
/// # Confidence
/// high - every record size, holder offset and call is literal; the
/// `+0x474 != 0` test is the compiler's always-true address check and is kept as
/// the export prints it.
pub unsafe fn destroy_lift_slide_kinoko_806de400(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call4!(
            0x802D_CA98,
            object + 0x5BC,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            3
        );
        if (object as u32).wrapping_add(0x474) != 0 {
            abi_call4!(0x802D_CA98, object + 0x494, 0x8016_9D20, 0x40, 3);
            abi_call2!(0x8006_9060, object + 0x474, 0xFFFF_FFFF);
        }
        abi_call2!(0x8016_9D20, object + 0x434, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + 0x3F4, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x3D4, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Tears down the actor through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806deb00` at `0x806DEB00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806deb00_FUN_806deb00.c`
///
/// # Arguments
/// * `actor` - actor to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of this family.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_state_object_806deb00(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Re-selects the pose offset for the current 348-step cycle.
///
/// # Original
/// - Ghidra: `FUN_806dd730` at `0x806DD730` (736 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dd730_FUN_806dd730.c`
///
/// # Arguments
/// * `this` - object; its sub-object at `+0x394` must carry a live vtable whose
///   slot `0x18` accepts one descriptor pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this[0x720]` (s16), `this[0x722]` (s16, two cases only),
/// `this[0x724]` (u8) and `this[0x710]` (f32), and calls the `+0x18` virtual of
/// `this+0x394` with one of the eight zero-fill descriptors.
///
/// # Safety
/// `this+0x394` must be a valid object with a live vtable.
///
/// # Confidence
/// medium - the dispatch, both stores, the countdown byte and all eight
/// descriptors are literal; the two `qr3` cases depend on the main.dol GQR3
/// word, and the `% 348` magic multiplier (`0x2F159903`) is trusted as the
/// unsigned remainder the spec lane verified numerically.
pub unsafe fn select_lift_slide_pose_806dd730(this: usize) {
    // observed: main.dol frame counter at 0x8042A200; bit 4 of the flags word
    // at `+4` (`0x806DD760 rlwinm 28,31,31`) adds 174 before the `% 348` reduction.
    let mut counter = platform::read_u32(0x8042_A200);
    if (FBase::at(this).params() >> 4) & 1 != 0 {
        counter = counter.wrapping_add(174);
    }
    let step = (counter % 348) as i32;

    // observed: the eight cases are a signed `blt` chain, not a jump table. The
    // descriptors live in this REL's zero-fill segment at 0x8082DCD8 + the
    // offsets shown below.
    let boundary;
    let descriptor;
    let mut offset_720: u16 = 0;
    let mut angle: Option<u16> = None;
    if step < 80 {
        boundary = 80;
        descriptor = crate::platform::rel(0x8082_DE28); // +0x150
    } else if step < 112 {
        boundary = 112;
        descriptor = crate::platform::rel(0x8082_DE68); // +0x190
        angle = Some((((step - 80) as u16) & 0x1F) << 11);
    } else if step < 128 {
        boundary = 128;
        descriptor = crate::platform::rel(0x8082_DEA8); // +0x1D0
    } else if step < 174 {
        boundary = 174;
        descriptor = crate::platform::rel(0x8082_DCE8); // +0x010
        offset_720 = ((step - 128) * 712) as u16;
    } else if step < 254 {
        boundary = 254;
        descriptor = crate::platform::rel(0x8082_DD28); // +0x050
        offset_720 = 0x8000;
    } else if step < 286 {
        boundary = 286;
        descriptor = crate::platform::rel(0x8082_DD68); // +0x090
        offset_720 = 0x8000;
        angle = Some((((step - 254) as u16) & 0x1F) << 11);
    } else if step < 302 {
        boundary = 302;
        descriptor = crate::platform::rel(0x8082_DDA8); // +0x0D0
        offset_720 = 0x8000;
    } else {
        boundary = 348;
        descriptor = crate::platform::rel(0x8082_DDE8); // +0x110
        offset_720 = (((step - 302) * 712) - 0x8000) as u16;
    }

    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_720(offset_720);
    if let Some(half) = angle {
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_722(half);
        // observed: the qr3 conversion and the sine call whose result no later
        // word reads - only the halfword store above survives.
        // `sth` then `psq_l ..,1,3`: widened unsigned.
        let radians = half as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0));
        let _discarded_sine = f32_of_f32(0x8023_7BD0, radians);
    }
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_724((boundary - step) as u8);

    // observed: the shared tail advances r3 to `this+0x394` with `lwzu` (or the
    // explicit `addi`/`lwz` pair in the two middle cases) and passes the case
    // descriptor in r4.
    vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, descriptor);

    // observed: `lhz r4,0x720` then `compute_lift_slide_height_806dda10(this, half)`, whose f32 result
    // lands in `+0x710`. 0x806DDA10 is still untranslated, hence `abi`-style.
    let half = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_720() as u32;
    let value = call_u32x2_f32(crate::platform::rel(0x806D_DA10), this as u32, half);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_710(value);
}

/// Damped height term `amp * (1 - cos(angle))`.
///
/// # Original
/// - Ghidra: `FUN_806dda10` at `0x806DDA10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dda10_FUN_806dda10.c`
///
/// # Arguments
/// * `this` - object with amplitude `+0x70C`.
/// * `angle` - 1/65536-turn angle.
///
/// # Returns
/// `this[0x70C] * (1.0 - cos(angle/256))` in `f1`.
///
/// # Side effects
/// One cosine call; no memory writes.
///
/// # Safety
/// `this` must be readable at `+0x70C`.
///
/// # Confidence
/// high - `fneg`/`fmuls`/`fadds` after one cosine; Ghidra renders `double`
/// only because of the `psq_st` prologue, and the call sites read `f1`.
pub unsafe fn compute_lift_slide_height_806dda10(this: usize, angle: i16) -> f32 {
    let amplitude = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_70c();
    let cosine = f32_of_f32(
        0x8023_7C40,
        (angle as u16) as f32 * platform::read_f32(crate::platform::rel(0x807C_B9E0)),
    );
    amplitude - amplitude * cosine
}

/// Re-runs the `+0x394` base reset, the three sub-movers and the `+0x5A8` lane
/// state, read through `0x800DF890`, then re-seats the seat vector at `+0x474`.
///
/// # Original
/// - Ghidra: `FUN_806dd1a0` at `0x806DD1A0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dd1a0_FUN_806dd1a0.c`
///
/// # Arguments
/// * `this` - live `Yoshi`-style actor; `+0x394` listener, `+0x5BC` sub-object
///   block with embedded objects at `+0x61C`/`+0x67C`, `+0x5A8` source,
///   `+0x710` radius and position `+0xAC..+0xB4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Dispatches four virtual slots, writes the `+0x5B6`/`+0x5AC`/`+0x5AE`/
/// `+0x5B2`/`+0x5B4` halfwords, `+0x590..+0x594`, `+0x598`, and calls
/// `0x800C0750`/`0x80064F50`.
///
/// # Safety
/// Every vtable at `+0x394`, `+0x5BC`, `+0x61C` and `+0x67C` must be live.
///
/// # Confidence
/// high - the `32.0`/`0.0625`/`0.5` pool values, the halfword constants and
/// the `0x800DF890` halfword result are literal; the `0x8016A150` scale slot
/// holds three `1.0`s from `0x807CC110`, matching the raw `stfs` triple.
pub unsafe fn update_lift_slide_806dd1a0(this: usize) -> u32 {
    // `lwz r12,0x394(r3)`: the interface is embedded at `+0x394`; that word is
    // its vtable.
    let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
    abi_call1!(platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE) as usize, this + DActorState::OFFSET_STATE_MGR);
    // observed: `FUN_806ddd40` is a `_savegpr`-style body whose Rust twin takes
    // no argument; the raw stream passes this actor in `r3`, so call the
    // original address with the live receiver.
    abi_call1!(crate::platform::rel(0x806D_DD40), this);
    place_lift_slide_planes_806dd510(this);
    abi_call1!(crate::platform::rel(0x806D_D550), this);
    vmethod0(this + 0x5BC, 0xC);
    vmethod0(this + 0x61C, 0xC);
    vmethod0(this + 0x67C, 0xC);

    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_5b6(0x80);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_5ac(0x10);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_5ae(1);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_5b2(0x20);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_5b4(0x10);

    let state = platform::call1(0x800D_F890, (this + DaLiftSlideKinoko::OFFSET_LANE_STATE) as u32);
    let radius = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_710();
    let raised = platform::read_f32(crate::platform::rel(0x807C_B9C8)) + radius;
    let scaled = radius * platform::read_f32(crate::platform::rel(0x807C_B9CC));

    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_590(state as u16);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_592(0);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_594(0);
    crate::game::layouts::DaLiftSlideKinoko::at(this as usize).set_unk_598(scaled);

    // observed: the seat is `r1 + 0x10`.
    let mut seat = crate::platform::GuestLocal::at_frame(0x10, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() - platform::read_f32(crate::platform::rel(0x807C_B9D8)) * raised,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    // observed: 0x800C0750 also stores `f1` (still `raised`, from
    // `fadds f1,f0,f3`) at `r3 + 0x128`.
    let place = crate::platform::guest_fn!(0x800C_0750usize, fn(u32, u32, f32));
    place((this + 0x474) as u32, seat.as_mut_ptr() as u32, raised);
    abi_call2!(0x8006_4F50, this, 0);
    1
}

/// Seeds a model node from the actor's `+0x3F8` target through the `0x802F8FF0`
/// type word and applies the `+0x6EC` height as a one-axis scale.
///
/// # Original
/// - Ghidra: `FUN_806dd550` at `0x806DD550` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dd550_FUN_806dd550.c`
///
/// # Arguments
/// * `this` - lift actor; target pointer `+0x3F8`, height `+0x6EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tests the `+0x3F8` target against the type word `0x802F8FF0` through
/// `virtual +0x08`, builds a scratch record with `0x8025C660`, resolves a model
/// with `0x8025C420`/`0x8023CC90`, enables it with `0x801C7100`, then builds a
/// `(1.0, +0x6EC, 1.0)` scale matrix with `0x801C0C60` and applies it through
/// `0x8023CFA0`.
///
/// # Safety
/// `this` must be live and the `+0x3F8` target valid when non-zero.
///
/// # Confidence
/// high - the accepted/cleared target flag, the `0x8025C4xx`/`0x8023Cxxx` call
/// chain, the `1.0` at `0x807CB9B0` and the `+0x3F8`/`+0x6EC` offsets are all
/// literal in the raw stream and match the already-translated `rebuild_rope_attachment`
/// twin; only the render-chain roles are `// unknown:`.
pub unsafe fn scale_lift_slide_model_node_806dd550(this: usize) {
    let mut descriptor = crate::platform::GuestLocal::new( [0x802F_8FF0u32]);
    let mut target = crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_3f8() as usize;
    if target == 0 || vmethod1(target, 0x08, descriptor.as_mut_ptr() as u32) == 0 {
        target = 0;
    }

    let mut adapter = crate::platform::GuestLocal::new( [0u32; 15]);
    let mut handle = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut vector = crate::platform::GuestLocal::new( [0u32; 12]);

    abi_call3!(0x8025_C660, adapter.as_mut_ptr() as u32, target, 0);
    handle[0] = abi_call2!(0x8025_C420, adapter.as_mut_ptr() as u32, 0);
    let model = abi_call2!(0x8023_CC90, handle.as_mut_ptr() as u32, 0);
    abi_call3!(0x801C_7100, model, 1, 1);

    let mut scale_node = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, adapter.as_mut_ptr() as u32, 0));
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(crate::platform::rel(0x807C_B9B0)),
        crate::game::layouts::DaLiftSlideKinoko::at(this as usize).unk_6ec(),
        platform::read_f32(crate::platform::rel(0x807C_B9B0)),
        vector.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (scale_node.as_mut_ptr() as *mut u32) as u32,
        0,
        vector.as_mut_ptr() as u32
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806dec20` at `0x806DEC20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dec20_FUN_806dec20.c`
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
pub unsafe fn call_interface_slot_18_806dec20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806dec50` at `0x806DEC50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dec50_FUN_806dec50.c`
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
pub unsafe fn call_interface_slot_24_806dec50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
