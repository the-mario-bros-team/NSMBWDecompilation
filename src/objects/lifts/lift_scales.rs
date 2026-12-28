//! `daLiftScales_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806d9260Element};
use crate::game::layouts::{FBase};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaLiftScales};
use crate::game::layouts::{DaLiftScalesBase, DaLiftScalesNode};


/// Enters the loading state when a player steps onto the lift.
///
/// # Original
/// - Ghidra: `FUN_806da220` at `0x806DA220` (128 bytes)
/// - Symbol: `daLiftScales_c::executeState_NoDisp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da220_FUN_806da220.c`
///
/// # Arguments
/// * `this` - lift actor; trigger masks `+0x358`/`+0x35C`, span `+0x5A0`,
///   state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When either mask intersects the global pad words at `0x8042A078`/
/// `0x8042A07C`, copies `+0x5A0` into `+0x5AC`, re-requests the contact volumes
/// ([`spawn_lift_scales_children_806d9e80`]), runs the paired-single rebuild `0x806D9FC0`, and switches
/// the state to `0x8082DA28`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// high - the two mask tests, the copy, the state pointer and both callees are
/// literal.
pub unsafe fn execute_state_no_disp_806da220(this: usize) {
    let pressed = (platform::read_u32(platform::read_u32(0x8042_A078) as usize + 4) & DaLiftScales::at(this).unk_35c()) != 0
        || (platform::read_u32(platform::read_u32(0x8042_A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358)) != 0;
    if pressed {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(f32::from_bits(crate::game::layouts::DaLiftScales::at(this as usize).unk_5a0()));
        crate::platform::in_frame(crate::platform::rel(0x806D_9E80u32), || spawn_lift_scales_children_806d9e80(this));
        // unknown: 0x806D9FC0 rebuilds the same matrix; its export contains
        // unrecovered GQR lane extraction, so it is invoked by address.
        abi_call1!(crate::platform::rel(0x806D_9FC0), this);
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DA28));
    }
}

/// Steps toward the exit state when the riders leave the lift.
///
/// # Original
/// - Ghidra: `FUN_806da2e0` at `0x806DA2E0` (268 bytes)
/// - Symbol: `daLiftScales_c::executeState_HoldStop()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da2e0_FUN_806da2e0.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, trigger masks `+0x358`/`+0x35C`,
///   state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With the exit flag set and no pad input, drops every rider ([`call_80162510_on_lift_scales_children_806d9f70`])
/// and enters state `0x8082D9E8`. Otherwise rebuilds the matrix, re-runs
/// [`classify_lift_scales_load_806da120`], and for every selected slot calls [`advance_lift_scales_step_phases_806db9f0`] before
/// entering `0x8082DA68`.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the guards, the state pointers and the `2` seed of the slot mask are
/// literal; `0x806D9FC0` is called by address for the reason given in
/// [`execute_state_no_disp_806da220`].
pub unsafe fn execute_state_hold_stop(this: usize) {
    if DaLiftScales::at(this).unk_5b4() != 0 {
        let flags = platform::read_u32(0x8042_A078) as usize;
        let low = platform::read_u32(flags) & platform::read_u32(this + DActor::OFFSET_UNK_358);
        let high = platform::read_u32(flags + 4) & DaLiftScales::at(this).unk_35c();
        if low | high == 0 {
            crate::platform::in_frame(crate::platform::rel(0x806D_9F70u32), || call_80162510_on_lift_scales_children_806d9f70(this));
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D9E8));
            return;
        }
    }

    // unknown: 0x806D9FC0, see [`execute_state_no_disp_806da220`].
    abi_call1!(crate::platform::rel(0x806D_9FC0), this);
    let selection = crate::platform::in_frame(crate::platform::rel(0x806D_A120u32), || classify_lift_scales_load_806da120(this));
    if selection != 0 {
        let mut bit = 2u32;
        let mut node = abi_call1!(0x8016_25B0, this) as usize;
        while node != 0 {
            if (selection & bit) != 0 {
                advance_lift_scales_step_phases_806db9f0(node);
            }
            bit >>= 1;
            node = abi_call1!(0x8016_25D0, node) as usize;
        }
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DA68));
    }
}

/// Counts the departure delay down and leaves the lift when it expires.
///
/// # Original
/// - Ghidra: `FUN_806da410` at `0x806DA410` (236 bytes)
/// - Symbol: `daLiftScales_c::executeState_HoldStopMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da410_FUN_806da410.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, delay byte `+0x5BC`, state
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same quiet-exit branch as [`execute_state_hold_stop`]. Otherwise rebuilds the matrix,
/// re-runs [`classify_lift_scales_load_806da120`], and either enters the waiting state `0x8082DA28`
/// when the load is empty or decrements `+0x5BC` and enters `0x8082DAA8` when it
/// reaches zero.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the branches, the byte decrement and the three state pointers are
/// literal; `0x806D9FC0` is called by address, see [`execute_state_no_disp_806da220`].
pub unsafe fn execute_state_hold_stop_move(this: usize) {
    let quiet = (platform::read_u32(platform::read_u32(0x8042_A078) as usize + 4) & DaLiftScales::at(this).unk_35c()) == 0
        && (platform::read_u32(platform::read_u32(0x8042_A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358)) == 0;
    if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4() != 0 && quiet {
        crate::platform::in_frame(crate::platform::rel(0x806D_9F70u32), || call_80162510_on_lift_scales_children_806d9f70(this));
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D9E8));
        return;
    }

    // unknown: 0x806D9FC0, see [`execute_state_no_disp_806da220`].
    abi_call1!(crate::platform::rel(0x806D_9FC0), this);
    if crate::platform::in_frame(crate::platform::rel(0x806D_A120u32), || classify_lift_scales_load_806da120(this)) == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DA28));
        return;
    }

    let next = crate::game::layouts::DaLiftScales::at(this as usize).unk_5bc().wrapping_sub(1);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bc(next);
    if next == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DAA8));
    }
}

/// Counts the departure delay down without rebuilding the lift.
///
/// # Original
/// - Ghidra: `FUN_806da890` at `0x806DA890` (172 bytes)
/// - Symbol: `daLiftScales_c::executeState_Still()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da890_FUN_806da890.c`
///
/// # Arguments
/// * `this` - lift actor; exit flag `+0x5B4`, delay byte `+0x5BC`, state
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If the exit flag is set and no pad input arrives, drops the riders
/// ([`call_80162510_on_lift_scales_children_806d9f70`]) and enters `0x8082D9E8`; then always decrements `+0x5BC`
/// and enters `0x8082DB28` when it reaches zero.
///
/// # Safety
/// `this` must be live and the state interface initialised.
///
/// # Confidence
/// medium - the guard, the decrement and both state pointers are literal; the
/// difference from [`execute_state_hold_stop_move`] (no matrix rebuild, no early return) is
/// `// observed:`.
pub unsafe fn execute_state_still(this: usize) {
    if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4() != 0 {
        let quiet = (platform::read_u32(platform::read_u32(0x8042_A078) as usize + 4) & DaLiftScales::at(this).unk_35c()) == 0
            && (platform::read_u32(platform::read_u32(0x8042_A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358)) == 0;
        if quiet {
            crate::platform::in_frame(crate::platform::rel(0x806D_9F70u32), || call_80162510_on_lift_scales_children_806d9f70(this));
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D9E8));
        }
    }

    let next = crate::game::layouts::DaLiftScales::at(this as usize).unk_5bc().wrapping_sub(1);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bc(next);
    if next == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DB28));
    }
}

// ---------------------------------------------------------------------------
// Wave 149: rider tilt, rail height, broom ride, course ramps, castle gate,
// boss key and forest-manager course sync (0x8066DDC0..0x80794C00)
// ---------------------------------------------------------------------------

/// Integrates the balance lift's rider tilt and posts the lift state messages.
///
/// This is the per-frame body of `daLiftScales_c`, the `lift_tenbin` balance
/// lift. It takes the rider load from [`classify_lift_scales_load_806da120`], integrates the platform
/// rate `+0x5B0`, damps it toward zero when the load is neutral, clamps it to
/// `-3.5..3.5`, rejects a zero crossing against the previous rate, adds it to
/// the accumulated tilt `+0x5AC` against the ceiling `+0x5A8`, plays sound
/// `0x2B5` on every non-zero step and posts one of the three state messages
/// (`0x8082D9E8`, `0x8082DA28`, `0x8082DAE8`) through the interface at
/// `+0x394`. When the tilt hits a stop it selects one of the four rider slots
/// into `+0x5BD` and copies that rider's position relative to the lift into
/// `+0x530..+0x538`.
///
/// # Original
/// - Ghidra: `FUN_806da520` at `0x806DA520` (804 bytes)
/// - Symbol: `daLiftScales_c::executeState_HoldMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da520_FUN_806da520.c`
///
/// # Arguments
/// * `this` - `daLiftScales_c` actor; rider masks `+0x358`/`+0x35C`, presence
///   word `+0x5B4`, tilt ceiling `+0x5A8`, tilt `+0x5AC`, rate `+0x5B0`,
///   selected slot byte `+0x5BD`, rider offset `+0x530..+0x538`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5AC`, `+0x5B0`, `+0x530..+0x538` and `+0x5BD`; drops every rider
/// ([`call_80162510_on_lift_scales_children_806d9f70`]) and posts `0x8082D9E8`, then returns, when the
/// presence word is set but no pad word matches; posts up to one state message;
/// plays cue `0x2B5` through `0x80199390` with the audio manager from
/// `0x80429D60`.
///
/// # Safety
/// `this` must be a live lift actor and `0x8042A078` must hold the two-word
/// rider mask when the presence word is non-zero.
///
/// # Confidence
/// high - the gate, both rate constants, the `-3.5`/`3.5` clamp, the two state
/// words and the three message blocks are literal. `observed:` the two
/// `load == 1` / `load == 2` rate arms are `fsubs`/`fadds` of the same
/// `0.020751953125` literal, and the `else` arm is the `0.078125` decay.
pub unsafe fn execute_state_hold_move(this: usize) {
    let present = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b4();
    let mut hit = false;
    if present != 0 {
        // `0x8042A078` holds a pointer to a two-word rider mask in main.dol BSS.
        let mask = platform::read_u32(0x8042_A078) as usize;
        hit = (FBase::at(mask).id() & platform::read_u32(this + DActor::OFFSET_UNK_358)) != 0
            || (FBase::at(mask).params() & DaLiftScales::at(this).unk_35c()) != 0;
    }
    if present != 0 && !hit {
        crate::platform::in_frame(crate::platform::rel(0x806D_9F70u32), || call_80162510_on_lift_scales_children_806d9f70(this));
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_D9E8));
        return;
    }

    let load = crate::platform::in_frame(crate::platform::rel(0x806D_A120u32), || classify_lift_scales_load_806da120(this));
    let mut rate = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0();
    if load == 1 {
        rate -= platform::read_f32(crate::platform::rel(0x807C_B8C0)); // 0.020751953125
    } else if load == 2 {
        rate += platform::read_f32(crate::platform::rel(0x807C_B8C0));
    } else {
        let step = platform::read_f32(crate::platform::rel(0x807C_B8BC)); // 0.078125
        if rate >= 0.0 {
            rate -= step;
            if rate < 0.0 {
                rate = 0.0;
            }
        } else {
            rate += step;
            if rate > 0.0 {
                rate = 0.0;
            }
        }
    }

    let low = platform::read_f32(crate::platform::rel(0x807C_B8C4)); // -3.5
    let high = platform::read_f32(crate::platform::rel(0x807C_B8C8)); // 3.5
    if rate < low {
        rate = low;
    } else if rate > high {
        rate = high;
    }

    // observed: the previous rate is still at `+0x5B0` here, so a sign change
    // against it is suppressed before the accumulation.
    let previous = crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0();
    if (rate > 0.0 && previous < 0.0) || (rate < 0.0 && previous > 0.0) {
        rate = 0.0;
    }

    let ceiling = crate::game::layouts::DaLiftScales::at(this as usize).unk_5a8();
    let sum = crate::game::layouts::DaLiftScales::at(this as usize).unk_5ac() + rate;
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(sum);
    let mut stop = 0u32;
    if sum > ceiling {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(ceiling);
        stop = load & 2;
        rate = 0.0;
    } else if sum < 0.0 {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5ac(0.0);
        stop = load & 1;
        rate = 0.0;
    }

    if rate != 0.0 {
        let mut out = crate::platform::GuestLocal::new( [0u8; 8]);
        let mut cue = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x()
                + platform::read_f32(crate::platform::rel(0x807C_B88C)) * crate::game::layouts::DaLiftScales::at(this as usize).unk_5a4(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        let sound_object = platform::read_u32(0x8042_9D60);
        let sound_actor_id = FBase::at(this).id();
        abi_call2!(0x8006_A4B0, out.as_mut_ptr(), cue.as_mut_ptr());
        abi_call5!(
            0x8019_9390,
            sound_object,
            0x2B5u32,
            sound_actor_id,
            out.as_mut_ptr(),
            0u32
        );
    }

    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5b0(rate);
    crate::platform::in_frame(crate::platform::rel(0x806D_9FC0u32), || set_lift_scales_child_heights_806d9fc0(this));

    if stop != 0 {
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_538(0.0);
        crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bd(0xFF);
        let mut node = abi_call1!(0x8016_25B0, this) as usize;
        while node != 0 {
            for slot in 0..4usize {
                if platform::read_u8(node + DaLiftScalesNode::OFFSET_UNK_584 + slot) != 0 {
                    let x = DaLiftScalesNode::at(node).unk_ac();
                    let y = DaLiftScalesNode::at(node).unk_b0();
                    let z = DaLiftScalesNode::at(node).unk_b4();
                    // observed: the two absolute stores at `0x806DA77C`/`0x806DA788`
                    // are overwritten two instructions later; kept for fidelity.
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(x);
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(y);
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_530(x - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_534(y - crate::game::layouts::DBaseActor::at(this as usize).pos().y());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_538(z - crate::game::layouts::DBaseActor::at(this as usize).pos().z());
                    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_5bd(slot as u8);
                    break;
                }
            }
            if crate::game::layouts::DaLiftScales::at(this as usize).unk_5bd() as i8 >= 0 {
                break;
            }
            // observed: `0x801625D0` is entered with the node still in `r3`.
            node = abi_call1!(0x8016_25D0, node) as usize;
        }
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DAE8));
    } else if crate::game::layouts::DaLiftScales::at(this as usize).unk_5b0() == 0.0 && load == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DA28));
    }
}


/// Loads `g3d/lift_tenbin.brres` and its four car/line panes.
///
/// # Original
/// `FUN_806D96A0`, `0x806D96A0`, 356 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d96a0_FUN_806d96a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, parts
///   `+0x3F0`, `+0x430`, `+0x470`, `+0x4B0`, `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_tenbin_807fb74c` from `s_g3d_lift_tenbin_brres_807fb734` and
/// binds the `kassha` pane twice plus `lineA` twice and `lineB` once, with
/// priorities `0x20`/`0x25`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the five pane bindings and every string are explicit.
pub unsafe fn load_lift_scales_resources_806d96a0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_B74Cu32),
        crate::platform::rel(0x807F_B734u32)
    );
    DaLiftScales::at(actor).set_brres_resource(resource);

    let kassha = abi_call2!(0x8023_9E30, actor + DaLiftScales::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_B758u32));
    let mut kassha_a = crate::platform::GuestLocal::new( [kassha]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        kassha_a.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let kassha = abi_call2!(0x8023_9E30, actor + DaLiftScales::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_B758u32));
    let mut kassha_b = crate::platform::GuestLocal::new( [kassha]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x430,
        kassha_b.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x430);

    let line_a = abi_call2!(0x8023_9E30, actor + DaLiftScales::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_B76Cu32));
    let mut line_a_first = crate::platform::GuestLocal::new( [line_a]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x470,
        line_a_first.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x25,
        1,
        0
    );
    let line_a = abi_call2!(0x8023_9E30, actor + DaLiftScales::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_B76Cu32));
    let mut line_a_second = crate::platform::GuestLocal::new( [line_a]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x4B0,
        line_a_second.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x25,
        1,
        0
    );

    let line_b = abi_call2!(0x8023_9E30, actor + DaLiftScales::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_B780u32));
    let mut line_b_slot = crate::platform::GuestLocal::new( [line_b]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x4F0,
        line_b_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Allocates and constructs the unnamed `0x5C0`-byte lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d9260` at `0x806D9260` (220 bytes)
/// - Symbol: `daLiftScales_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9260_FUN_806d9260.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806d9260(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x5C0`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, installs the vtable `0x807FB7B0` at
/// `+0x60`, initialises the holder at `+0x3D0`, clears `+0x3EC` and builds four
/// arrays: two `0x40`-stride blocks at `+0x3F0` (2 elements) and `+0x470`
/// (3 elements) with the `0x80169CD0`/`0x80169D20` element helpers, and two
/// twelve-byte blocks at `+0x53C` and `+0x560` with `0x80601E60`/`0x80601CD0`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store, element size and element count is explicit;
/// the class identity is `// unknown:`.
pub unsafe fn class_init_806d9260() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5C0) as usize;
    if actor != 0 {
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_B7B0));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        DaLiftScales::at(actor).set_brres_resource(0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3F0,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            2,
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0x470,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3,
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0x53C,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            3,
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0x560,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            3,
        );
    }
    actor
}

/// Releases one lift actor of the `0x608`-byte copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806daf30` at `0x806DAF30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806daf30_FUN_806daf30.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of the `0x608` family built by
/// [`da_lift_scales_step_c`].
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_state_object_806daf30(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 94: the `0x806D` rider-sensing lift island (0x806D9810..0x806DCE40)
// ---------------------------------------------------------------------------
//
// Three neighbouring copies of the rideable-lift code island live between
// `0x806D9810` and `0x806DCE40`. They share the `dBase_c` layout recorded by
// waves 25 and 69: actor matrix at `+0x7C`, matrix source block at `+0xDC`,
// heading at `+0x104`, position at `+0xAC`/`+0xB0`/`+0xB4`, state interface at
// `+0x394`, and the `0x40`-stride NW4R model holders at `+0x3F0`, `+0x430`,
// `+0x470`, `+0x4B0` and `+0x4F0`.
//
// The first copy (`0x806D9810..0x806DA9B0`) owns three rig records at `+0x53C`,
// `+0x548` and `+0x554`, three matching matrix sources at `+0x560`, `+0x56C`
// and `+0x578`, the per-player flags at `+0x584..+0x589` and the rider counters
// at `+0x590`. Its handlers select a state by comparing those counters and
// rebuild the model transforms with `0x8016ECB0`/`0x8016EDD0`/`0x8016EEF0`.
//
// The second copy (`0x806DB6E0..0x806DBBD0`) replaces the rig records with the
// animation frames `+0x4C8`/`+0x4DC` and the `+0x55C`/`+0x560`/`+0x564`/`+0x568`
// rider history that drives the two board-size steps.
//
// The third copy (`0x806DC5B0..0x806DCE40`) reuses the `g3d/test_lift.brres`
// strings and adds the `+0x4A4`/`+0x4A5` steering pair: the child list at
// `+0x440` and the per-player contact scan pick a lateral direction, and
// `+0x4A0` clamps the heading.

/// Rebuilds the two ramp-length words from the current span.
///
/// # Original
/// - Ghidra: `FUN_806d9810` at `0x806D9810` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9810_FUN_806d9810.c`
///
/// # Arguments
/// * `this` - lift actor; span endpoints `+0x5A8`/`+0x5AC`, base height `+0xB0`,
///   outputs `+0x540`, `+0x54C`, `+0x564` and `+0x570`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four scaled words. `+0x540` is the base height minus `k * far`, and `+0x54C` is the base
/// height minus `k * (near - far)` (`k` is the `0x807CB88C` constant); `+0x564`/`+0x570` are the same span scaled by the
/// third constant.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - every load, product and store is literal; only the meaning of the
/// three constants at `0x807CB88C..0x807CB894` is `// inferred:`.
pub unsafe fn update_lift_scales_lengths_806d9810(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_B88C));
    let bias = platform::read_f32(crate::platform::rel(0x807C_B890));
    let ratio = platform::read_f32(crate::platform::rel(0x807C_B894));
    let near = crate::game::layouts::DaLiftScales::at(this as usize).unk_5a8();
    let far = crate::game::layouts::DaLiftScales::at(this as usize).unk_5ac();
    let span = near - far;
    let base = crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_540(base - scale * far);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_54c(base - scale * span);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_564(scale * (bias + far) * ratio);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_570(scale * ((bias + span) * ratio));
}

/// Positions one player's model on the lift and shows it.
///
/// # Original
/// - Ghidra: `FUN_806d9870` at `0x806D9870` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9870_FUN_806d9870.c`
///
/// # Arguments
/// * `this` - lift actor; model-holder array `+0x474` (stride `0x40`), player
///   positions `+0x560` (stride `0xC`).
/// * `slot` - player index; only the low byte is used.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the holder's model word at element `+4`, rejects it unless the virtual
/// `+8` type test accepts the tag `0x802F8FF0`, then binds a scoped NW4R handle,
/// shows the node, and writes the player position through
/// `0x801C0C60`/`0x8023CFA0`.
///
/// # Safety
/// `this` must be live and `slot` must index an initialised holder.
///
/// # Confidence
/// medium - the tag test, the null fallback and the two pointer arguments are
/// literal; the roles of `0x8025C660`/`0x8025C420`/`0x8025C470` and
/// `0x8023CC90`/`0x8023CFA0` are `// inferred:` from their call shape.
pub unsafe fn scale_lift_scales_line_806d9870(this: usize, slot: u32) {
    let element = this + (slot & 0xFF) as usize * 0x40 + 0x474;
    let mut model = ActUnk806d9260Element::at(element).unk_0() as usize;

    let mut accepted = false;
    if model != 0 {
        let type_tag = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0);
        let function = ptr_at(ptr_at(model) + 8);
        if abi_call2!(function, model, (type_tag.as_ptr() as *const u32) as u32) != 0 {
            accepted = true;
        }
    }
    if !accepted {
        model = 0;
    }

    // 56-byte scoped NW4R handle (`auStack_48`); the C never initialises it.
    let mut handle = crate::platform::GuestLocal::new( [0u32; 14]);
    abi_call3!(0x8025_C660, handle.as_mut_ptr() as u32, model, 0);
    let mut model_word = crate::platform::GuestLocal::new( [abi_call2!(0x8025_C420, handle.as_mut_ptr() as u32, 0)]);
    let node = abi_call2!(0x8023_CC90, model_word.as_mut_ptr() as u32, 0);
    abi_call3!(0x801C_7100, node, 1, 1);

    let mut pane_word = crate::platform::GuestLocal::new( [abi_call2!(0x8025_C470, handle.as_mut_ptr() as u32, 0)]);
    // 48-byte transform (`auStack_78`).
    let mut transform = crate::platform::GuestLocal::new( [0u32; 12]);
    let base = this + slot as usize * 0xC;
    call_f32x3_u32(
        0x801C_0C60,
        DaLiftScalesBase::at(base as usize).unk_560(),
        DaLiftScalesBase::at(base as usize).unk_564(),
        platform::read_f32(crate::platform::rel(0x807C_B87C)),
        transform.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        pane_word.as_mut_ptr() as u32,
        0,
        transform.as_mut_ptr() as u32
    );
}

/// Positions both player slots on the lift.
///
/// # Original
/// - Ghidra: `FUN_806d9990` at `0x806D9990` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9990_FUN_806d9990.c`
///
/// # Arguments
/// * `this` - lift actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`scale_lift_scales_line_806d9870`] for slot `0` and slot `1`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the two calls and both slot constants are literal.
pub unsafe fn scale_lift_scales_lines_0_and_1_806d9990(this: usize) {
    crate::platform::call2(crate::platform::rel(0x806D_9870usize), this as u32, 0);
    crate::platform::call2(crate::platform::rel(0x806D_9870usize), this as u32, 1);
}

/// Places the lift's two mid-level parts from its position and heading.
///
/// # Original
/// - Ghidra: `FUN_806d99d0` at `0x806D99D0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d99d0_FUN_806d99d0.c`
///
/// # Arguments
/// * `this` - lift actor; heading `+0x100`/`+0x102`/`+0x5BA`, offset `+0x5A4`,
///   model parts `+0x3F0` and `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the actor matrix twice (the second time at the `+0x5A4` offset) and
/// pushes it into the two `0x40`-stride holders through
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0`, then advances each holder with
/// virtual `+0x14`.
///
/// # Safety
/// `this` must be live with both holders initialised.
///
/// # Confidence
/// medium - every offset, angle and call order is literal, but
/// `0x80064AF0(position, angles, 1)` is unresolved and its effect on the two
/// records is `// unknown:`.
pub unsafe fn place_lift_scales_parts_806d99d0(this: usize) {
    let heading_x = crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16;
    let heading_y = crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16;
    let heading_z = crate::game::layouts::DaLiftScales::at(this as usize).unk_5ba();

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_B890)) + crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B890)),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_B8B4)))
            - platform::read_f32(0x8042_BB90) * platform::read_f32(crate::platform::rel(0x807C_B8B8)),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [heading_x, heading_y, heading_z]);
    // unknown: 0x80064AF0 consumes a position and a three-angle record.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, yaw.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, this + 0x3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x3F0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x3F0, 0);
    vmethod0(this + 0x3F0, 0x14);

    // Second pass: the same matrix shifted by the rider offset `+0x5A4`.
    position[0] = (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DaLiftScales::at(this as usize).unk_5a4())
        - platform::read_f32(crate::platform::rel(0x807C_B890));
    position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B890));
    position[2] = (crate::game::layouts::DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_B8B4)))
        - platform::read_f32(0x8042_BB90) * platform::read_f32(crate::platform::rel(0x807C_B8B8));
    let mut angles_second = crate::platform::GuestLocal::new( [heading_x, heading_y, heading_z]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles_second.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut yaw_second = crate::platform::GuestLocal::new( [angles_second[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, yaw_second.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, this + 0x430, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x430, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x430, 0);
    vmethod0(this + 0x430, 0x14);
}

/// Rebuilds the three rig points and their three model parts.
///
/// # Original
/// - Ghidra: `FUN_806d9bf0` at `0x806D9BF0` (648 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9bf0_FUN_806d9bf0.c`
///
/// # Arguments
/// * `this` - lift actor; rig records `+0x53C`, `+0x548`, `+0x554`, parts
///   `+0x470`, `+0x4B0`, `+0x4F0`, matrix sources `+0x560`, `+0x56C`, `+0x578`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the actor matrix ([`place_lift_scales_parts_806d99d0`]), then for each rig record builds
/// the matrix from the record's x/y/z, installs the three angle lanes and pushes
/// it into the matching part with virtual `+0x14`.
///
/// # Safety
/// `this` must be live and all three parts initialised.
///
/// # Confidence
/// medium - the three blocks and their offsets are literal; the height bias is
/// applied to the first two records only, and the `0x80064AF0` call remains
/// `// unknown:`.
pub unsafe fn rebuild_lift_scales_rig_806d9bf0(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806D_99D0u32), || place_lift_scales_parts_806d99d0(this));

    // (rig record, model part, matrix source, add the height bias)
    for (record, part, source, biased) in [
        (0x53Cusize, 0x470usize, 0x560usize, true),
        (0x548, 0x4B0, 0x56C, true),
        (0x554, 0x4F0, 0x578, false),
    ] {
        let lift = if biased {
            platform::read_f32(crate::platform::rel(0x807C_B8B4))
        } else {
            0.0
        };
        let mut position = crate::platform::GuestLocal::new( [
            platform::read_f32(this + record),
            platform::read_f32(this + record + 4),
            platform::read_f32(this + record + 8) + lift,
        ]);
        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        abi_call3!(
            0x8006_4AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1
        );
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            (this + DBaseActor::OFFSET_MATRIX) as u32,
        );
        abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, (angles.as_mut_ptr().add(1) as *mut u16) as u32);
        abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, (angles.as_mut_ptr().add(0) as *mut u16) as u32);
        abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (angles.as_mut_ptr().add(2) as *mut u16) as u32);
        abi_call2!(0x8016_A170, this + part, this + DBaseActor::OFFSET_MATRIX);
        abi_call2!(0x8016_A150, this + part, this + source);
        abi_call2!(0x8016_A1A0, this + part, 0);
        vmethod0(this + part, 0x14);
    }
}

/// Requests the two contact volumes the lift places under its rig points.
///
/// # Original
/// - Ghidra: `FUN_806d9e80` at `0x806D9E80` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9e80_FUN_806d9e80.c`
///
/// # Arguments
/// * `this` - lift actor; span `+0x5A4`/`+0x5A8`/`+0x5AC`, flag word `+0x5B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064680` twice with id `0x1FB`: the first request carries the flag
/// word with bit `0x10` set, the second the raw flag word. The second request
/// reuses the z component built for the first one.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - both six-argument calls, the id and the `0x10` mask are literal; the
/// semantics of `0x80064680` are `// unknown:`.
pub unsafe fn spawn_lift_scales_children_806d9e80(this: usize) {
    // observed: `r1 + 8`, whose address 0x80064680 keeps in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() - platform::read_f32(crate::platform::rel(0x807C_B89C)),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - crate::game::layouts::DaLiftScales::at(this as usize).unk_5ac())
            + platform::read_f32(crate::platform::rel(0x807C_B884)),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z() - platform::read_f32(crate::platform::rel(0x807C_B890)),
    ]);
    abi_call6!(
        0x8006_4680,
        0x1FB,
        this,
        (crate::game::layouts::DaLiftScales::at(this as usize).unk_5b8() | 0x10) as u32,
        point.as_mut_ptr() as u32,
        0,
        0
    );

    point[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DaLiftScales::at(this as usize).unk_5a4();
    point[1] = crate::game::layouts::DaLiftScales::at(this as usize).unk_5ac()
        + (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - crate::game::layouts::DaLiftScales::at(this as usize).unk_5a8())
        + platform::read_f32(crate::platform::rel(0x807C_B884));
    abi_call6!(
        0x8006_4680,
        0x1FB,
        this,
        crate::game::layouts::DaLiftScales::at(this as usize).unk_5b8() as u32,
        point.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Drops every rider held by the lift.
///
/// # Original
/// - Ghidra: `FUN_806d9f70` at `0x806D9F70` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9f70_FUN_806d9f70.c`
///
/// # Arguments
/// * `this` - lift actor whose `+0x14` payload heads the rider list; its four
///   callers forward their own `this` in `r3` (`work/rel-d_basesNP`,
///   `0x806DA334`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the player list returned by `0x801625B0` (next node `0x801625D0`) and
/// calls `0x80162510` on every entry.
///
/// # Safety
/// The player list must be initialised.
///
/// # Confidence
/// medium - the loop shape is literal; the three list accessors are unnamed, so
/// `0x80162510` is only known to take the node.
pub unsafe fn call_80162510_on_lift_scales_children_806d9f70(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this) as usize;
    while node != 0 {
        abi_call1!(0x8016_2510, node);
        node = abi_call1!(0x8016_25D0, node) as usize;
    }
}

/// Advances the animation of every player standing on the lift.
///
/// # Original
/// - Ghidra: `FUN_806da050` at `0x806DA050` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da050_FUN_806da050.c`
///
/// # Arguments
/// * `this` - lift actor whose `+0x14` payload heads the rider list; the class
///   caller forwards its own `this` in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the player list (`0x801625B0`/`0x801625D0`) and calls [`advance_lift_scales_step_phases_806db9f0`]
/// on every entry, which steps each player's two frame counters.
///
/// # Safety
/// The player list must be initialised.
///
/// # Confidence
/// medium - the loop is literal; the list accessors are unnamed.
pub unsafe fn advance_lift_scales_child_phases_806da050(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this) as usize;
    while node != 0 {
        advance_lift_scales_step_phases_806db9f0(node);
        node = abi_call1!(0x8016_25D0, node) as usize;
    }
}

/// Classifies the lift's rider load as empty, single or mixed.
///
/// # Original
/// - Ghidra: `FUN_806da120` at `0x806DA120` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da120_FUN_806da120.c`
///
/// # Arguments
/// * `this` - lift actor; per-slot counters `+0x590`, presence words read from
///   each player's `+0x56C`.
///
/// # Returns
/// `0` when no rider is present, `3` when the first two recorded counters are
/// equal, and otherwise `1` or `2` depending on the sign of the counter
/// difference.
///
/// # Side effects
/// Clears `+0x590`/`+0x594` first, then rewrites them (and any further slots) from
/// the player list. Presence is gathered with [`check_lift_scales_step_presence_806dba30`] into a shift
/// register.
///
/// # Safety
/// `this` must be live and the player list initialised.
///
/// # Confidence
/// medium - the stores, the shift register and the difference test are literal;
/// the two counters are `// inferred:` to be rider counts per slot.
pub unsafe fn classify_lift_scales_load_806da120(this: usize) -> u32 {
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_590(0);
    crate::game::layouts::DaLiftScales::at(this as usize).set_unk_594(0);

    let mut mask = 0u32;
    let mut slot = 0usize;
    let mut node = abi_call1!(0x8016_25B0, this) as usize;
    while node != 0 {
        mask = (mask << 1) | check_lift_scales_step_presence_806dba30(node) as u32;
        crate::game::layouts::DaLiftScales::at(this).set_arr_590(slot, DaLiftScalesNode::at(node).unk_56c());
        slot += 1;
        node = abi_call1!(0x8016_25D0, node) as usize;
    }

    if mask == 0 {
        return 0;
    }
    let first = crate::game::layouts::DaLiftScales::at(this as usize).unk_590();
    let second = crate::game::layouts::DaLiftScales::at(this as usize).unk_594();
    if first == second {
        return 3;
    }
    // observed: Ghidra folds "first < second" into the sign of
    // `((first ^ second) >> 1) - (first & second)`.
    let difference = first ^ second;
    let folded = ((difference as i32) >> 1).wrapping_sub((difference & first) as i32);
    // observed 0x806DA1C0: `rlwinm r3,r0,1,31,31` keeps the sign bit, and
    // 0x806DA1C4: `addi r30,r3,1` adds one to it.
    1 + ((folded as u32) >> 31)
}

/// Releases one lift actor of the first copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806da9b0` at `0x806DA9B0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806da9b0_FUN_806da9b0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `this` pointer, as the C does.
///
/// # Side effects
/// Releases the two `0xC`-stride rig arrays at `+0x560` and `+0x53C` with
/// `0x80601CD0`, the `0x40`-stride part arrays at `+0x470` (3 elements) and
/// `+0x3F0` (2 elements) with `0x80169D20`, then the accessor `+0x3D0` and the
/// base object.
///
/// # Safety
/// `this` must be a live object of this family.
///
/// # Confidence
/// high - every array base, stride, element count and release call is literal.
pub unsafe fn destroy_lift_scales_806da9b0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x560, crate::platform::rel(0x8060_1CD0u32), 0xC, 3);
        abi_call4!(0x802D_CA98, this + 0x53C, crate::platform::rel(0x8060_1CD0u32), 0xC, 3);
        abi_call4!(0x802D_CA98, this + 0x470, 0x8016_9D20, 0x40, 3);
        abi_call4!(0x802D_CA98, this + 0x3F0, 0x8016_9D20, 0x40, 2);
        abi_call2!(0x8006_9060, this + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Pushes every registered rider onto one of two height planes.
///
/// # Original
/// - Ghidra: `FUN_806d9fc0` at `0x806D9FC0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d9fc0_FUN_806d9fc0.c`
///
/// # Arguments
/// * `actor` - lift actor; height `+0xB0`, plane offsets `+0x5A8`/`+0x5AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Computes two target heights through `0x807CB884` and walks the global rider
/// list (`0x801625B0` / `0x801625D0`), writing the first height into `+0xB0` of
/// every node whose `+0x589` byte is `1` and the second height otherwise.
///
/// # Safety
/// `actor` must be live and the rider list initialised.
///
/// # Confidence
/// high - both expressions, the list helpers and the two stores are literal; the
/// paired-single prologue only widens the same `f32` loads.
pub unsafe fn set_lift_scales_child_heights_806d9fc0(actor: usize) {
    let lift = platform::read_f32(crate::platform::rel(0x807C_B884));
    let height_a =
        lift + (DBaseActor::at(actor).pos().y() - DaLiftScales::at(actor).unk_5ac());
    // observed: `fadds f0,+0x5AC,(+0xB0 - +0x5A8)` first, `lift` added last.
    let height_b = lift
        + (DaLiftScales::at(actor).unk_5ac()
            + (DBaseActor::at(actor).pos().y() - DaLiftScales::at(actor).unk_5a8()));

    let mut node = abi_call1!(0x8016_25B0, actor) as usize;
    while node != 0 {
        if DaLiftScalesNode::at(node).unk_589() == 1 {
            DaLiftScalesNode::at(node).set_unk_b0(height_a);
        } else {
            DaLiftScalesNode::at(node).set_unk_b0(height_b);
        }
        node = platform::call1(0x8016_25D0, node as u32) as usize;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806db050` at `0x806DB050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db050_FUN_806db050.c`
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
pub unsafe fn call_interface_slot_18_806db050(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806db080` at `0x806DB080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db080_FUN_806db080.c`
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
pub unsafe fn call_interface_slot_24_806db080(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `Still`, entry: sets the byte `+0x5BC` to 16 and advances the riders
/// (tail call of `0x806DA050`).
///
/// # Original
/// - Address: `0x806DA850` (`d_basesNP`), 12 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_lift_scales_initialize_state_still(this: usize) {
    crate::platform::write_u8(this + 0x5BC, 16);
    advance_lift_scales_child_phases_806da050(this);
}

/// State `Release`, entry: tail call of `0x806DA0A0`.
///
/// # Original
/// - Address: `0x806DA940` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_lift_scales_initialize_state_release(this: usize) {
    release_lift_scales_children_806da0a0(this);
}

/// Switches every child in the actor's list to the state at `0x8082DBA8`,
/// through the state manager each holds at `+0x58C`.
///
/// # Original
/// - Address: `0x806DA0A0` (`d_basesNP`), 104 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn release_lift_scales_children_806da0a0(this: usize) {
    let mut node = crate::platform::call1(0x8016_25B0, this as u32) as usize;
    while node != 0 {
        vmethod1(node + 0x58C, 0x18, crate::platform::rel(0x8082_DBA8));
        node = crate::platform::call1(0x8016_25D0, node as u32) as usize;
    }
}
