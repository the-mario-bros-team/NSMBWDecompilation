//! `daEnBossCastleLarry_c`: 24 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c050d0Actor};
use crate::game::layouts::{Rec80c04ef0Record, Rec80c04ef0TickTable, Rec80c05200Manager, Rec80c06980Current, RecGlobal80429e00};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEnBoss, DEnTorideKokoopa, DaEnBossCastleLarry};
use crate::game::bosses::*;


/// Two-state landing handler: per-frame model update, a downward-speed test
/// that reverses the vertical velocity and plays clip `0x523`, then a final
/// ground call.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c05d80`, address `0x80C05D80`, size 300 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05d80_FUN_80c05d80.c`.
///
/// # Arguments
/// * `actor` - boss actor with the model at `+0x604`, the animation block at
///   `+0x6AC`, the class vtable at `+0x60`, the animation controller at
///   `+0x544` and the state counter at `+0x360`.
///
/// # Side effects
/// State 1 (when `+0xEC` is below `0x80C572D8` and the ground probe
/// `0x80072BC0(+0x1EC)` is non-zero): scales `+0xEC` by `-0x80C5A274`, writes
/// the gravity constant `0x80C5A278` to `+0x114`, clears `+0x274`, calls the
/// `+0x550` slot with that constant as `f64`, plays clip `0x523`, state -> 2.
/// State 2 calls `0x80064F50(actor, 0)`.
///
/// # Safety
/// All offsets must be valid and the vtable slots must accept the argument
/// shapes printed by the export.
///
/// # Confidence
/// medium - stores, branch order and constants are exact; the `+0x550` slot
/// takes an `f64` first argument and is modelled with
/// [`vcall_f64_1`].
pub unsafe fn da_en_boss_castle_larry_execute_state_die_fumi(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    vcall1(actor + DaEnBossCastleLarry::OFFSET_UNK_6AC, 0x14, (actor + DaEnBossCastleLarry::OFFSET_UNK_6AC) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + DaEnBossCastleLarry::OFFSET_VPTR, 0x54C, actor as u32);

    let state = DActor::at(actor as usize).action_state() as i32;
    if state == 1 {
        if DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_72D8))
            && platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0
        {
            let impulse = platform::read_f32(crate::platform::rel(0x80C5_7310)) as f64;
            let velocity = platform::read_f32(crate::platform::rel(0x80C5_A274)) * -DBaseActor::at(actor as usize).speed().y();
            DBaseActor::at(actor as usize).speed().set_y(velocity);
            DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_A278))));
            DActor::at(actor as usize).bc().set_unk_88(0);
            vcall_f64_1(actor + DaEnBossCastleLarry::OFFSET_VPTR, 0x550, impulse, actor as u32);
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x523, 0);
            DActor::at(actor as usize).set_action_state(2);
        }
    } else if state == 2 {
        platform::call2(0x8006_4F50, actor as u32, 0);
    }
}

/// Linearly interpolates between two floats with the `0..1` clamp points.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c05cb0`, address `0x80C05CB0`, size 72 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05cb0_FUN_80c05cb0.c`.
///
/// # Arguments
/// * `t` - interpolation factor.
/// * `low` - pointer to the value used when `t < 0`.
/// * `high` - pointer to the value used when `t > 1`.
///
/// # Returns
/// `low`, `high`, or the single-precision interpolation
/// `low + (t * (high - low))`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `low` and `high` must point to readable `f32` values.
///
/// # Confidence
/// high - the two thresholds and the interpolation are literal.
pub unsafe fn lerp_clamped_f32_80c05cb0(t: f64, low: usize, high: usize) -> f64 {
    if t < platform::read_f32(crate::platform::rel(0x80C5_72D8)) as f64 {
        return platform::read_f32(low) as f64;
    }
    if (platform::read_f32(crate::platform::rel(0x80C5_7310)) as f64) < t {
        return platform::read_f32(high) as f64;
    }
    (platform::read_f32(low)
        + (t * (platform::read_f32(high) - platform::read_f32(low)) as f64) as f32) as f64
}

// ---------------------------------------------------------------------------
// Wave 22 - factories, route/phase helpers, collision probe and chain utilities
// (0x80C05380..0x80C56EC0)
// ---------------------------------------------------------------------------

/// Runs the base effect teardown and releases the sub-object at `+0x148`.
///
/// `0x800AE420` performs the shared effect teardown and `0x8008C380` releases
/// the embedded object whose first byte is at `+0x148`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c05380`, address `0x80C05380`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05380_FUN_80c05380.c`.
///
/// # Arguments
/// * `this` - owner of the embedded object at `+0x148`.
///
/// # Side effects
/// Two calls; the second releases the sub-object.
///
/// # Safety
/// `this + 0x148` must be a live embedded object.
///
/// # Confidence
/// high - both call targets and the offset are literal; the same pair is used
/// by the already-translated wave-12 effect teardowns.
pub unsafe fn da_en_boss_castle_larry_initialize_state_demo_wait(this: usize) {
    platform::call1(0x800A_E420, this as u32);
    platform::call1(0x8008_C380, (this + DActor::OFFSET_CC) as u32);
}


/// Iggy actor factory: allocates the actor, installs the class vtable, and
/// registers two embedded animation controllers.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04b30`, address `0x80C04B30`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04b30_FUN_80c04b30.c`.
///
/// # Arguments
/// None; the allocator supplies the object.
///
/// # Returns
/// The new object, or null when allocation fails.
///
/// # Side effects
/// Allocates `0x1108` bytes (`0x801628C0`), runs the base constructor
/// (`0x800A88A0`), writes vtable `0x80C5A280` at `+0x60`, and installs two
/// `0x802DC9A0` controllers. The fields at `+0xE74/+0xE78` receive
/// `0x80C65B68` and the object's own address.
///
/// # Safety
/// Allocator and controller callbacks must be valid in the current REL/DOL
/// image. The returned object is uninitialized until this function returns.
///
/// # Confidence
/// high - field writes and callback addresses are exact; class role is inferred
/// from the Iggy vtable and neighbouring `StateID` strings.
pub unsafe fn da_en_boss_castle_larry_c_class_init() -> usize {
    let object = platform::call1(0x8016_28C0, 0x1108) as usize;
    if object != 0 {
        let this = object as u32;
        platform::call1(0x800A_88A0, object as u32);
        DaEnBossCastleLarry::at(object).set_unk_e74(crate::platform::rel(0x80C6_5B68));
        DaEnBossCastleLarry::at(object).set_self_ptr(this);
        platform::write_u32(object + DaEnBossCastleLarry::OFFSET_VPTR, crate::platform::rel(0x80C5_A280));
        platform::call5(
            0x802D_C9A0,
            this + (DaEnBossCastleLarry::OFFSET_UNK_EC0) as u32,
            crate::platform::rel(0x80C0_4C80),
            crate::platform::rel(0x80C0_4CC0),
            0x114,
            2,
        );
        platform::call5(
            0x802D_C9A0,
            this + (DaEnBossCastleLarry::OFFSET_UNK_10E8) as u32,
            crate::platform::rel(0x80C0_4C70),
            crate::platform::rel(0x80C0_0200),
            0x0C,
            2,
        );
    }
    object
}

/// Iggy actor destructor: clear the embedded object, then free if requested.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04c10`, address `0x80C04C10`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04c10_FUN_80c04c10.c`.
///
/// # Arguments
/// * `this` - actor object; null is accepted.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A8B10(this, 0)` (base teardown), then `0x80162920(this)`
/// (release) when `free_it > 0`.
///
/// # Safety
/// `this` must be null or a valid Iggy actor.
///
/// # Confidence
/// high - identical shape to the shared state destructor, exact callees.
pub unsafe fn destroy_object_80c04c10(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Controller constructor: initialize the embedded object and install the
/// shared controller vtable `0x80C5A938`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04c80`, address `0x80C04C80`, size 60 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04c80_FUN_80c04c80.c`.
///
/// # Arguments
/// * `this` - controller sub-object; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802D7AA0` and writes vtable `0x80C5A938` at `+0x00`.
///
/// # Safety
/// `this` must be a writable controller object with the layout expected by
/// `0x802D7AA0`.
///
/// # Confidence
/// medium - the store and callee are exact; the export omits the call argument,
/// and `this` is passed here by inference from the sibling constructors at
/// `0x80C2E4D0`/`0x80C30150`, which call the same helper with a sub-object.
pub unsafe fn init_controller_vtable_80c04c80(this: usize) -> usize {
    platform::call1(0x802D_7AA0, this as u32);
    platform::write_u32(this, crate::platform::rel(0x80C5_A938));
    this
}

/// Controller destructor: clear the embedded object, then free if asked.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04cc0`, address `0x80C04CC0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04cc0_FUN_80c04cc0.c`.
///
/// # Arguments
/// * `this` - controller object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802D7B20(this, 0)`, then `0x802B9280(this)` when positive.
///
/// # Safety
/// `this` must be null or a valid controller object.
///
/// # Confidence
/// high - exact control flow and callees.
pub unsafe fn destroy_controller_80c04cc0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x802D_7B20, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Castle Iggy phase-object library (0x80C067C0..0x80C0E4C0)
// ---------------------------------------------------------------------------
//
// `// inferred:` this band belongs to the same actor family as
// [`da_en_boss_castle_ludwig_initialize_state_go_up_to_airship`] and [`da_en_boss_castle_ludwig_execute_state_demo_awake_end`]: it owns the six phase objects at
// `+0xEA0..+0xEB4`, the three rig objects at `+0x1140..+0x1148` and the
// phase-effect object at `+0x11BC`. The export contains no boss-name string
// for these addresses, so the docs describe mechanics and do not assign a
// boss.
//
// The constructors at `0x80C06B80` (0x1138 bytes) and `0x80C0A0D0` (0x12E8
// bytes) allocate through `0x801628C0`, install two different class vtables,
// and initialize a set of embedded sub-objects with `0x802D7AA0` or
// `0x802DC9A0`. The handlers after them perform the per-frame model update,
// clip binding and effect dispatch that the rest of this family uses.

/// Releases a boss sub-object after an optional teardown call.
///
/// `// observed:` the body calls `0x8015F800(this, 0)` and then, when
/// `free_it > 0`, frees through `0x802B9280(this)`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c067c0`, address `0x80C067C0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c067c0_FUN_80c067c0.c`.
///
/// # Arguments
/// * `this` - object to tear down, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`; may call the allocator release `0x802B9280`.
///
/// # Safety
/// `this` must be null or a valid object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn destroy_sub_object_80c067c0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Predicts how many fall steps fit above the ground table.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c050d0`, address `0x80C050D0`, size 212 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c050d0_FUN_80c050d0.c`.
///
/// # Arguments
/// * `actor` - falling object with height `+0xB0`, velocity `+0xEC`,
///   acceleration `+0x114`, minimum speed `+0xF8` and the two ground tables
///   at `+0xE98/+0xE9C`.
/// * `list` - `0` for the first table, `1` for the second.
///
/// # Returns
/// The number of steps taken before the ground table overtakes the predicted
/// height.
///
/// # Side effects
/// None; the loop only reads memory and calls the height probe `0x807131C0`.
///
/// # Safety
/// `actor` must be live and `list` must be `0` or `1`.
///
/// # Confidence
/// high - the loop condition, the minimum-speed clamp and the step count are
/// exact.
pub unsafe fn count_fall_steps_80c050d0(actor: usize, list: usize) -> i32 {
    let mut steps = 0i32;
    let mut height = DBaseActor::at(actor).pos().y();
    let mut speed = DBaseActor::at(actor).speed().y() as f64;
    let floor = platform::read_f32(crate::platform::rel(0x80C5_72D8)) as f64; // 0.0

    loop {
        let mut keep_going = floor < speed;
        if !keep_going {
            let ground = call_f32_2(
                crate::platform::rel(0x8071_31C0),
                Rec80c050d0Actor::at(actor).unk_e98_list(list),
                steps as u32,
            ) as f64;
            keep_going = ground <= height as f64;
        }
        if !keep_going {
            break;
        }

        speed = ((speed + DBaseActor::at(actor).gravity() as f64) as f32) as f64;
        let minimum = DBaseActor::at(actor).speed_target().y() as f64;
        if speed < minimum {
            speed = minimum;
        }
        steps += 1;
        height = (height as f64 + speed) as f32;
    }

    steps
}

/// Selects the adjacent route node with the closest x coordinate.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c05200`, address `0x80C05200`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c05200_FUN_80c05200.c`.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads the manager
///   from the incoming `r3` (`lwz r30,0xEAC(r3)`) and returns `r30`.
///
/// # Arguments
/// * `manager` - the route manager; the incoming `r3`.
///
/// # Returns
/// The selected node index, or the current index when none is better.
///
/// # Side effects
/// Tries node `current-1` and `current+1` (only indices below `5`) and compares
/// the node x with the reference position returned by `0x80C051B0`.
///
/// # Safety
/// The manager object and at least five node pointers must be initialized.
///
/// # Confidence
/// medium - the candidate set, the `FLT_MAX` seed and the comparison are exact.
pub unsafe fn select_closest_route_node_80c05200(manager: usize) -> u32 {
    let current = Rec80c05200Manager::at(manager).unk_eac();
    let deltas = [
        platform::read_i32(crate::platform::rel(0x80C5_7300)), // -1
        platform::read_i32(crate::platform::rel(0x80C5_7304)), // 1
    ];
    let mut best = 5u32;
    let mut best_distance = platform::read_f32(crate::platform::rel(0x80C5_7308)) as f64; // FLT_MAX

    let mut neighbor = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut reference = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut i = 0usize;
    while i < 2 {
        let candidate = current.wrapping_add(deltas[i] as u32);
        if candidate < 5 {
            platform::call2(
                0x8006_CED0,
                neighbor.as_mut_ptr() as u32,
                platform::read_u32(manager + candidate as usize * 4 + 0xE98),
            );
            platform::call2(
                crate::platform::rel(0x80C0_51B0),
                reference.as_mut_ptr() as u32,
                manager as u32,
            );
            let distance = (platform::read_f32(neighbor.as_ptr() as usize)
                - platform::read_f32(reference.as_ptr() as usize))
            .abs() as f64;
            if distance < best_distance {
                best = candidate;
                best_distance = distance;
            }
        }
        i += 1;
    }

    let result = if best < 5 { best } else { current };
    result
}

/// Probes two embedded slot objects against the floor and ticks their owners.
///
/// Each of the two `+0x10E8` slot positions is passed through the
/// `0x800757B0` ground probe with a `1500.0` probe height. The probed
/// coordinate is written back to `+0x10EC` and the slot owner is advanced
/// through class slot `+0xB0`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04ef0`, address `0x80C04EF0`, size 248 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04ef0_FUN_80c04ef0.c`.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads the actor from
///   the incoming `r3` (`lwz r12,0x394(r3)`, `mr r26,r3`) and ends `li r3,1`,
///   so the epilogue argument is the return value.
///
/// # Arguments
/// * `actor` - the boss actor; the incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls the `+0x394` controller tick, `0x800757B0` twice, class slot `+0xB0`
/// twice and increments `+0xEBC`.
///
/// # Safety
/// The actor, its two `+0xEC0` slot owners and the manager at `0x80429E00`
/// must be live.
///
/// # Confidence
/// medium - the two-slot loop and every offset are literal; the probe's
/// in/out argument split is reconstructed from the stack layout.
pub unsafe fn probe_slots_and_tick_80c04ef0(actor: usize) -> u32 {
    let tick_table = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let tick = Rec80c04ef0TickTable::at(tick_table).unk_10() as usize;
    platform::call1(tick, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);

    let probe_height = platform::read_f32(crate::platform::rel(0x80C5_72F8)); // 1500.0
    let manager = platform::read_u32(0x8042_9E00) as usize;

    let mut record = actor;
    let mut position = actor + DaEnBossCastleLarry::OFFSET_UNK_10E8;
    let mut owner = actor + DaEnBossCastleLarry::OFFSET_UNK_EC0;

    for _ in 0..2 {
        let mut input = crate::platform::GuestLocal::new( [
            Rec80c04ef0Record::at(record).unk_10e8(),
            RecGlobal80429e00::at(manager).unk_3c().to_bits(),
            probe_height.to_bits(),
        ]);
        let mut output = crate::platform::GuestLocal::new( [
            Rec80c04ef0Record::at(record).unk_10ec(),
            input[0],
            input[1],
            input[2],
        ]);

        platform::call5(
            0x8007_57B0,
            input.as_mut_ptr() as u32,
            output.as_mut_ptr() as u32,
            DActor::at(actor).layer() as u32,
            1,
            0xFFFF_FFFF,
        );

        Rec80c04ef0Record::at(record).set_unk_10ec(output[0]);
        vcall4(owner, 0xB0, owner as u32, position as u32, 0, 0);

        position += 0x0C;
        owner += 0x114;
        record += 0x0C;
    }

    DaEnBossCastleLarry::at(actor).set_unk_ebc(DaEnBossCastleLarry::at(actor).unk_ebc() + 1);
    1
}

/// Resolves a `+0x30` object chain and returns the first object that answers
/// "not done" through vtable slot `+0x0C`.
///
/// The recursive shape probes five links in one body (each failed probe moves
/// to `*(node + 0x30)`), then tail-calls itself with the link after the fifth
/// probed node. The result is the first object whose probe returned nonzero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c06980`, address `0x80C06980`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06980_FUN_80c06980.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose `+0x30` probe returns nonzero.
///
/// # Side effects
/// Five virtual calls per body plus one recursive body.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the five unrolled probes, the recursive tail and the returned node
/// are literal; the probe itself reuses the wave-3 [`chain_probe`] shape.
///
/// # Correction
/// The wave-20 body advanced once more before the recursive call (it recursed
/// on the seventh link instead of the sixth). The loop below now mirrors the
/// five probes and the `*(param_1 + 0x30)` argument exactly.
pub unsafe fn find_pending_chain_node_80c06980(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c06980Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C0_6980u32), || find_pending_chain_node_80c06980(Rec80c06980Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Both the candidate and the object name are cut at the first `:` (`0x3A`);
/// the object side always advances past the delimiter, the candidate only when
/// a delimiter is present. The two remaining strings are compared for equality.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c06a60`, address `0x80C06A60`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06a60_FUN_80c06a60.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call through slot `+0x20` and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - the byte flow is literal; the `0x802E1C40`/`0x802E1AB4` callees
/// are named as `strchr`/`strcmp` from their calling shape only.
pub unsafe fn compare_name_suffix_80c06a60(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let slot = object_method(object, 0x20);
    let lhs_text = platform::call1(slot, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// Wave 21 - chain resolvers, name comparators, releases and position helpers
// (0x80C051B0..0x80C56E00)
// ---------------------------------------------------------------------------

/// Copies the world position of a route manager into an output point.
///
/// `// inferred:` the "route" role comes from the only caller, `0x80C05200`,
/// which walks the route nodes at `+0xE98`.
///
/// `0x800AA2A0(manager)` returns a handle; `0x8005F900(handle)` resolves it to
/// the object whose `+0xAC`, `+0xB0` and `+0xB4` words are the X/Y/Z position.
/// The three words are copied verbatim into `out`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c051b0`, address `0x80C051B0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c051b0_FUN_80c051b0.c`.
///
/// # Arguments
/// * `out` - pointer to three writable words (the copied position).
/// * `manager` - route manager object handed to `0x800AA2A0`.
///
/// # Side effects
/// Writes three words through `out`; calls the two lookup helpers.
///
/// # Safety
/// `manager` must be a valid route manager and the resolved object must be
/// live. `out + 12` must be writable.
///
/// # Confidence
/// medium - the export prints both lookup calls without arguments; the
/// disassembly at `0x80C051C8`/`0x80C051CC` shows the handle returned by the
/// first call feeding the second, and the copy offsets are literal.
pub unsafe fn copy_player_position_80c051b0(out: usize, manager: usize) {
    let handle = platform::call1(0x800A_A2A0, manager as u32);
    let object = platform::call1(0x8005_F900, handle) as usize;
    // observed: the export loads Z, then Y, then X before the three stores.
    let position_z = DBaseActor::at(object).pos().z().to_bits();
    let position_y = DBaseActor::at(object).pos().y().to_bits();
    platform::write_u32(out, DBaseActor::at(object).pos().x().to_bits());
    platform::write_u32(out + 4, position_y);
    platform::write_u32(out + 8, position_z);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c06b20`, address `0x80C06B20`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06b20_FUN_80c06b20.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c06b20(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c06b50`, address `0x80C06B50`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06b50_FUN_80c06b50.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c06b50(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Wave 34: the 0x80C00000 bucket factory runs (24 bodies, 0x80C06820..0x80C0E060) ---
//
// Every body below is a 12-byte `lis`/`addi`/`blr` factory: the export is
// one literal return, either an opaque state word or the fixed address of a
// module-image data word. Runs are grouped by adjacent inventory entries;
// the per-body notes give the run extent and the neighbouring entries, so
// each block can be checked against `functions.tsv` without guessing.
// The owner registrar of each run is not named by any decompiled caller or
// data-section relocation in this module, so the entries are reported
// body-for-body only.

/// Returns the fixed address of the module-image word `DAT_80c6f7ec`.
///
/// `// inferred:` first of the 8-entry 12-byte constant-return run at
/// `0x80C06820..0x80C06890`; the previous inventory entry is `FUN_80c067c0`
/// at `0x80C067C0` (92 bytes); the next is `FUN_80c06830` at `0x80C06830` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c06820` at `0x80C06820` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06820_FUN_80c06820.c`
///
/// # Returns
/// `0x80C6F7EC`, the address of `DAT_80c6f7ec`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6f7ec_80c06820() -> usize {
    crate::platform::rel(0x80C6_F7EC)
}

/// Returns the fixed address of the module-image word `DAT_80c6f9ac`.
///
/// `// inferred:` entry 2 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06830` at `0x80C06830` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06830_FUN_80c06830.c`
///
/// # Returns
/// `0x80C6F9AC`, the address of `DAT_80c6f9ac`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6f9ac_80c06830() -> usize {
    crate::platform::rel(0x80C6_F9AC)
}

/// Returns the fixed address of the module-image word `DAT_80c6f96c`.
///
/// `// inferred:` entry 3 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06840` at `0x80C06840` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06840_FUN_80c06840.c`
///
/// # Returns
/// `0x80C6F96C`, the address of `DAT_80c6f96c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6f96c_80c06840() -> usize {
    crate::platform::rel(0x80C6_F96C)
}

/// Returns the opaque state word `0x80358204`.
///
/// `// inferred:` entry 4 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06850` at `0x80C06850` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06850_FUN_80c06850.c`
///
/// # Returns
/// `0x80358204`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 5 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358204_80c06850() -> u32 {
    0x8035_8204
}

/// Returns the opaque state word `0x80358184`.
///
/// `// inferred:` entry 5 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06860` at `0x80C06860` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06860_FUN_80c06860.c`
///
/// # Returns
/// `0x80358184`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 4 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358184_80c06860() -> u32 {
    0x8035_8184
}

/// Returns the opaque state word `0x80358744`.
///
/// `// inferred:` entry 6 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06870` at `0x80C06870` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06870_FUN_80c06870.c`
///
/// # Returns
/// `0x80358744`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 7 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358744_80c06870() -> u32 {
    0x8035_8744
}

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` entry 7 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06880` at `0x80C06880` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06880_FUN_80c06880.c`
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 10 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358704_80c06880() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` entry 8 of 8 in the 12-byte constant-return run at
/// `0x80C06820..0x80C06890` (head: [`get_static_80c6f7ec_80c06820`]).
///
/// # Original
/// - Ghidra: `FUN_80c06890` at `0x80C06890` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c06890_FUN_80c06890.c`
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 8 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803586c4_80c06890() -> u32 {
    0x8035_86C4
}
