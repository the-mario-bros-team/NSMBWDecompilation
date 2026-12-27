//! `daWmKoopaShip_c`: the Koopa airship of the world map, 33 functions.
//!
//! Start at [`build_ship_prop_actor_8076ecf0`] (it loads the model resources). The fields are
//! typed by the [`DaWmKoopaShip`] view of guest memory
//! (`layouts/worldmap/daWmKoopaShip_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmKoopaShipSetupFound;
use crate::game::layouts::RecResolveShipRouteEntryController;
use crate::game::layouts::RecRunBoardingStateTableEntry;
use crate::game::layouts::RecRunBoardingStateTableSpawned;
use crate::game::layouts::RecRunShipTakeoffStateMachineRider;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::Rec80770970Probe;
use crate::game::layouts::{ActorProf272, ActorProf280, DBaseActor, DWCamera, DWmDemoActor, DaWmKoopaShip, DaWmPlayer, FBase, Obj808327E0, Obj808327EC, Rec8076e660Found, Rec8076eaa0Manager, Rec8076ef80First, Rec8076ef80Object, Rec8076ef80Second, Rec8076ff80Record, Rec807706b0Owner, Rec80770aa0Actor, Rec80770c50Owner, RecDaWmKoopaShipSetupActor, WmKoopaShipUnk1e0, WmKoopaShipUnk4b4};
use super::engine::*;

/// Data table at `0x8081_6D30`, indexed by `build_ship_prop_actor_8076ecf0`.
const TBL_80816D30: usize = 0x8081_6D30;

/// Data table at `0x8083_2800`, indexed by `run_boarding_state_table_8076ef80`.
const TBL_80832800: usize = 0x8083_2800;

/// Data table at `0x8083_2880`, indexed by `run_boarding_state_table_8076ef80`.
const TBL_80832880: usize = 0x8083_2880;

/// `"cobKoopaShip"`
const STR_COBKOOPASHIP: usize = 0x8081_6D68;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_6D58;
/// `"cobKoopaShip_SV"`
const STR_COBKOOPASHIP_SV: usize = 0x8081_6D78;


// ---------------------------------------------------------------------------
// Wave 75: ship actor tail and forest-manager dial lists (0x807700F0..0x807731E0)
//
// Two clusters from the `0x8077` bucket:
//  - the tail of the ship actor whose model panes are `propellerFront` and
//    `cobKoopaShip` (`0x807700F0..0x807713B0`). It keeps two state words at
//    `+0x478` and `+0x4A0`, a shared countdown at `+0x498`, the active byte at
//    `+0x124`, the position at `+0xAC..+0xB4` and the model at `+0x1A0`;
//  - three 0xA8-byte dial lists owned by the `0x5C7F4`-byte manager that wave 56
//    constructed in `da_wm_map_ctor` (`0x80772AD0..0x807731E0`).
// ---------------------------------------------------------------------------

/// Advances the ship actor's re-position step and republishes its position.
///
/// # Original
/// - Ghidra: `FUN_807700f0` at `0x807700f0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807700f0_FUN_807700f0.c`
///
/// # Arguments
/// * `actor` - the ship actor; live position `+0xAC..+0xB4`.
///
/// # Returns
/// The word `0x80103B40` returns for the global cursor at `0x808327E4`.
///
/// # Side effects
/// Asks `0x80103C80` for a new position, measures it against the stored one with
/// `0x801C1650`/`0x802BE470`, and when the step exceeds the constant at
/// `0x807CF2A4` hands the difference vector to the mover `0x800F6410`. The new
/// position is written to `+0xAC..+0xB4` in every case.
///
/// # Safety
/// `actor` must be a live ship object, the global cursor at `0x808327E4` must
/// hold a handle valid for `0x80103D90`/`0x80103B40`/`0x80103C80`, and the
/// helper `0x801C1650` must leave three readable floats at the target pointer.
///
/// # Confidence
/// medium - every call, offset and store is literal; `0x801C1650` and
/// `0x802BE470` survive only as address-only calls, so their internal argument
/// split is `// unknown:`.
pub unsafe fn advance_reposition_step_807700f0(actor: usize, target: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let cursor = platform::read_u32(crate::platform::rel(0x8083_27E4));
    // observed: `r4` (the target position) passes straight through to
    // 0x80103D90, which copies it into the cursor.
    abi_call2!(D_WM_ROUTE_MANAGER_UPDATE_END_POS, cursor, target);
    let result = abi_call1!(D_WM_ROUTE_MANAGER_CALCULATE, cursor);

    // observed: the export keeps six floats. `&local_1c` is the second triple,
    // so index 0..3 is the step vector and index 3..6 the new position.
    let mut frame = crate::platform::GuestLocal::new( [0f32; 6]);
    abi_call2!(0x8010_3C80, frame.as_mut_ptr().add(3) as u32, cursor);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call_u32x2_f32(
        0x801C_1650,
        frame.as_mut_ptr().add(3) as u32,
        body.pos().addr,
    );
    let distance = f32_of_f32(0x802B_E470, squared);
    if platform::read_f32(crate::platform::rel(0x807C_F2A4)) < distance {
        let step = crate::platform::GuestLocal::new( [
            frame[3] - body.pos().x(),
            frame[4] - body.pos().y(),
            frame[5] - body.pos().z(),
        ]);
        // observed: `0x800F6410(actor, &local_3c)` moves the actor by the vector.
        abi_call2!(0x800F_6410, actor, step.as_ptr() as u32);
    }

    body.pos().set_x(frame[3]);
    body.pos().set_y(frame[4]);
    body.pos().set_z(frame[5]);
    result
}

/// Rebuilds the `propellerFront` and `cobKoopaShip` panes of the ship model.
///
/// # Original
/// - Ghidra: `FUN_807701c0` at `0x807701c0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807701c0_FUN_807701c0.c`
///
/// # Arguments
/// * `actor` - the ship actor; model `+0x1A0`, pane group `+0x448`, and the two
///   pane slots at `+0x3D8` and `+0x410`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases both panes through `0x800DFBE0`, rebuilds them with
/// `0x800DFB00` from the name tables `0x80816DD0` (`propellerFront`, index `5`)
/// and `0x80816E94` (`cobKoopaShip`, index `0x0D`), binds them as group slots
/// `0`/`1` of `+0x448` with rate `0x807CF2A8`, sets their clip speeds from
/// `0x80816C30`/`0x80816C2C`, and starts the group animation.
///
/// # Safety
/// The model at `+0x1A0` and the pane group at `+0x448` must be live.
///
/// # Confidence
/// high - both name tables, both indices and every call are literal.
pub unsafe fn attach_ship_propeller_animations_807701c0(actor: usize) {
    let koopa_ship = DaWmKoopaShip::at(actor);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, actor + 0x3D8);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, actor + 0x410);
    abi_call5!(
        0x800D_FB00,
        koopa_ship.model_addr(),
        actor + 0x3D8,
        5,
        crate::platform::rel(0x8081_6DD0u32),
        0
    );
    abi_call5!(
        0x800D_FB00,
        koopa_ship.model_addr(),
        actor + 0x410,
        0x0D,
        crate::platform::rel(0x8081_6E94u32),
        0
    );

    let rate = platform::read_f32(crate::platform::rel(0x807C_F2A8));
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        rate,
        (actor + 0x448) as u32,
        0,
        (actor + 0x3D8) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        rate,
        (actor + 0x448) as u32,
        1,
        (actor + 0x410) as u32,
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x8081_6C30)),
        (actor + 0x410) as u32,
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x8081_6C2C)),
        (actor + 0x3D8) as u32,
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        rate,
        koopa_ship.model_addr(),
        (actor + 0x448) as u32,
    );
}

/// Runs the ship actor's six-state approach machine (`+0x478`).
///
/// # Original
/// - Ghidra: `FUN_807702a0` at `0x807702a0` (892 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807702a0_FUN_807702a0.c`
///
/// # Arguments
/// * `actor` - the ship actor; state `+0x478`, countdown `+0x498`, variant flag
///   `+0x490`, target `+0x480..+0x488`, delay halfword `+0x494`, ride handle
///   `+0x1E0`, height offset `+0x10C` and active byte `+0x124`.
///
/// # Returns
/// `1` once state `0x0C` has handed the ride over, otherwise `0`.
///
/// # Side effects
/// State `1` spawns or re-reads the vehicle through `0x8006C500(0x272, 0)` and
/// moves the actor to it (in world `2` it also stores a `3000 / frames` delay).
/// State `8` raises `+0xB0` by `speed / frames` per frame and, in world `2`,
/// replays the delay cue through `0x800F64C0`. State `9`/`10` drive the height
/// offset and the two move calls `0x8006CC00`/`0x8006CD40`. State `0x0C` clears
/// `+0x124`, claims `0x8076E660(3)` and publishes it through `0x808327EC`.
///
/// # Safety
/// `actor` must be a live ship object; the spawned ride must be a real actor.
///
/// # Confidence
/// medium - the state values, every constant and every store are literal; the
/// meaning of states `9`..`0x0C` and of `0x8006C500` is `// inferred:` from the
/// surrounding offsets.
pub unsafe fn run_ship_takeoff_state_machine_807702a0(actor: usize) -> u32 {
    let koopa_ship = DaWmKoopaShip::at(actor);
    let body = DBaseActor::at(actor);
    let mut finished = 0u32;
    let state = koopa_ship.unk_478();

    if state == 1 {
        if koopa_ship.unk_498() < 1 {
            // observed: only world 2 stores the 3000/frames delay halfword.
            if platform::read_u8(0x8042_A24D) == 2 {
                let frames = platform::read_u16(crate::platform::rel(0x8081_6C64)) as i16 as i32;
                koopa_ship.set_unk_494((3000i32 / frames) as u16);
            }
            koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C64)) as i16 as i32);
            koopa_ship.set_unk_478(8);
        } else {
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
            // inferred: 0x8006C500(type, 0) returns the actor of that type.
            let vehicle = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x272, 0) as usize;
    let vehicle_obj = ActorProf272::at(vehicle);
            koopa_ship.set_unk_1e0(vehicle as u32);
            body.pos().set_x(f32::from_bits(vehicle_obj.unk_ac()));
            body.pos().set_y(vehicle_obj.unk_b0());
            let z = vehicle_obj.unk_b4();
            body.pos().set_z(z);
            body.pos().set_z(z + platform::read_f32(crate::platform::rel(0x8081_6BF4)));
            body.pos().set_y(vehicle_obj.unk_b0()
                    + platform::read_f32(crate::platform::rel(0x807C_F300)) * platform::read_f32(crate::platform::rel(0x8081_6BF0)));
            // observed: `0x800F6410(actor, &DAT_80377DD4)` applies a fixed nudge.
            abi_call2!(0x800F_6410, actor, 0x8037_7DD4);
            if koopa_ship.unk_490() != 0 {
                let step = crate::platform::GuestLocal::new( [
                    koopa_ship.unk_480() - body.pos().x(),
                    koopa_ship.unk_484() - body.pos().y(),
                    koopa_ship.unk_488() - body.pos().z(),
                ]);
                abi_call2!(0x800F_6410, actor, step.as_ptr() as u32);
            }
        }
    } else if state == 8 {
        if koopa_ship.unk_498() < 1 {
            koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C86)) as i16 as i32);
            koopa_ship.set_unk_478(9);
        } else {
            let frames = platform::read_u16(crate::platform::rel(0x8081_6C64)) as i16 as i32;
            let rise = platform::read_f32(crate::platform::rel(0x807C_F300)) * platform::read_f32(crate::platform::rel(0x8081_6BF0));
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
            // observed: `CONCAT44(0x43300000, frames ^ 0x80000000)` minus the
            // constant at 0x807CF318 is the compiler's int-to-double conversion.
            body.pos().set_y(body.pos().y() + rise / (frames as f64 as f32));
            if platform::read_u8(0x8042_A24D) == 2 {
                let delay = koopa_ship.unk_494() as i16 as i32;
                abi_call3!(0x800F_64C0, actor, delay, 1);
            }
        }
    } else if state == 9 {
        body.set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x8081_6C74))));
        koopa_ship.set_unk_478(10);
    } else if state == 10 {
        platform::call1(D_BASE_ACTOR_CALC_SPEED, actor as u32);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, actor);
        body.set_forward_speed(body.forward_speed() + platform::read_f32(crate::platform::rel(0x8081_6C78)));
        if koopa_ship.unk_490() == 0 {
            let y = body.pos().y();
            body.pos().set_y(platform::read_f32(crate::platform::rel(0x807C_F304)) * (platform::read_f32(crate::platform::rel(0x807C_F320)) + y)
                    + platform::read_f32(crate::platform::rel(0x807C_F324)) * y);
        }
        let mut done = false;
        if koopa_ship.unk_490() != 0 {
            done = koopa_ship.unk_480() < body.pos().x();
        }
        if !done {
            done = platform::read_f32(crate::platform::rel(0x8081_6C7C)) < body.forward_speed();
        }
        if done {
            koopa_ship.set_unk_498(5);
            koopa_ship.set_unk_478(0x0B);
        }
    } else if state == 0x0B {
        if koopa_ship.unk_498() < 1 {
            koopa_ship.set_unk_478(0x0C);
        } else {
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
        }
    } else if state == 0x0C {
        body.set_draw_enabled(false);
        if koopa_ship.unk_490() != 0 {
            // inferred: 0x8076E660(type) is the spawn-by-type factory used by
            // da_wm_koopa_ship_setup; type 3 is the ride this actor hands over to.
            let rider = abi_call1!(crate::platform::rel(0x8076_E660), 3) as usize;
            if rider != 0 {
                platform::write_u32(crate::platform::rel(0x8083_27EC), (rider + 0xAC) as u32);
                RecRunShipTakeoffStateMachineRider::at(rider).set_unk_124(1);
                platform::write_u16(crate::platform::rel(0x8083_27E8), platform::read_u16(crate::platform::rel(0x8083_27E8)) & 0xFFFE);
            }
        }
        finished = 1;
    }

    finished
}

/// Converts a frame count into the per-frame rise distance.
///
/// # Original
/// - Ghidra: `FUN_80770620` at `0x80770620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770620_FUN_80770620.c`
///
/// # Arguments
/// * `_unused` - first parameter; never read by the export.
/// * `frames` - unsigned frame count.
///
/// # Returns
/// `(0x807CF328 * (0x807CF330 * 0x80816BF4)) / frames`, truncated to single
/// precision. The `(double)` return is Ghidra's rendering of the
/// `(double)(float)` cast chain, not a genuine double result.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; every operand is a constant.
///
/// # Confidence
/// medium - the arithmetic and the conversion constant are literal; the
/// double-to-float truncation is inferred from the C cast order.
pub unsafe fn convert_frames_to_rise_distance_80770620(_unused: u32, frames: u32) -> f64 {
    // observed: `lfd` of the double 3.1415926 at 0x807C_F328, `fmul`/`fdiv` in
    // double, and `frames` through `xoris` / the 2^52 + 2^31 bias (signed).
    let scale = read_f64(crate::platform::rel(0x807C_F328));
    let span = (platform::read_f32(crate::platform::rel(0x807C_F330)) * platform::read_f32(crate::platform::rel(0x8081_6BF4))) as f64;
    (scale * span / frames as i32 as f64) as f32 as f64
}

/// Re-arms the ship actor's second state machine.
///
/// # Original
/// - Ghidra: `FUN_80770680` at `0x80770680` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770680_FUN_80770680.c`
///
/// # Arguments
/// * `actor` - the ship actor; countdown `+0x498`, state `+0x4A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the halfword at `0x80816C5E` into `+0x498`, sets state `6`, then
/// overwrites `+0x498` with the halfword at `0x80816C86`. The first store is
/// dead in the export but is kept because it is an observable write.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - three literal stores, including the overwrite.
pub unsafe fn rearm_second_state_machine_80770680(actor: usize) {
    let koopa_ship = DaWmKoopaShip::at(actor);
    koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C5E)) as i16 as i32);
    koopa_ship.set_unk_4a0(6);
    koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C86)) as i16 as i32);
}

/// Runs the ship actor's second five-state machine (`+0x4A0`).
///
/// # Original
/// - Ghidra: `FUN_807706b0` at `0x807706b0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807706b0_FUN_807706b0.c`
///
/// # Arguments
/// * `actor` - the ship actor; state `+0x4A0`, countdown `+0x498`, height
///   `+0xB0`, accumulator `+0x4A8`, height offset `+0x10C`, flag `+0x139`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `3` raises `+0xB0` by `speed / frames` and accumulates `+0x4A8`;
/// state `7` drives the two move calls and the `+0x10C` ramp; state `8` writes
/// `2` to `+0x370` of the object at `0x80429F7C` and sets `+0x139`.
///
/// # Safety
/// `actor` must be live and `0x80429F7C` must hold a live object.
///
/// # Confidence
/// medium - every branch and constant is literal; the role of the `+0x370`
/// word and of `0x8006CC00`/`0x8006CD40` is `// unknown:`.
pub unsafe fn run_second_state_machine_807706b0(actor: usize) {
    let koopa_ship = DaWmKoopaShip::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    let state = koopa_ship.unk_4a0();

    if state == 2 {
        if koopa_ship.unk_498() < 1 {
            koopa_ship.set_unk_4a0(3);
        } else {
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
        }
    } else if state == 3 {
        let frames = platform::read_u16(crate::platform::rel(0x8081_6C64)) as i16 as i32;
        let rise = platform::read_f32(crate::platform::rel(0x807C_F300)) * platform::read_f32(crate::platform::rel(0x8081_6BF0));
        let y = body.pos().y() + rise / (frames as f64 as f32);
        body.pos().set_y(y);
        koopa_ship.set_unk_4a8(koopa_ship.unk_4a8() + platform::read_f32(crate::platform::rel(0x8081_6C68)));
        if platform::read_f32(crate::platform::rel(0x8081_6C6C)) < y {
            koopa_ship.set_unk_4a0(6);
            koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C86)) as i16 as i32);
        }
    } else if state == 6 {
        if koopa_ship.unk_498() < 1 {
            koopa_ship.set_unk_4a0(7);
            body.set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x8081_6C74))));
        } else {
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
        }
    } else if state == 7 {
        platform::call1(D_BASE_ACTOR_CALC_SPEED, actor as u32);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, actor);
        let offset = body.forward_speed() + platform::read_f32(crate::platform::rel(0x8081_6C78));
        body.set_forward_speed(offset);
        if platform::read_f32(crate::platform::rel(0x8081_6C7C)) < offset {
            koopa_ship.set_unk_4a0(8);
        }
    } else if state == 8 {
        let owner = platform::read_u32(0x8042_9F7C) as usize;
        Rec807706b0Owner::at(owner).set_unk_370(2);
        demo.set_unk_139(1);
    }
}

/// Clears the ship actor's arrival counter.
///
/// # Original
/// - Ghidra: `FUN_80770830` at `0x80770830` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770830_FUN_80770830.c`
///
/// # Arguments
/// * `actor` - the ship actor; arrival state `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `+0x4B0 = 0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn set_field_4b0_80770830(actor: usize) {
    let koopa_ship = DaWmKoopaShip::at(actor);
    koopa_ship.set_unk_4b0((0) as i32);
}

/// Runs the ship actor's arrival/warp machine (`+0x4B0`).
///
/// # Original
/// - Ghidra: `FUN_80770840` at `0x80770840` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770840_FUN_80770840.c`
///
/// # Arguments
/// * `actor` - the ship actor; state `+0x4B0`, countdown `+0x498`, position
///   `+0xAC`.
///
/// # Returns
/// `1` when machine state `0` finds the actor already on the far side, or when
/// state `4` has finished; otherwise `0`.
///
/// # Side effects
/// Builds a five-word probe with `0x80775860`, tests the position with
/// `check_reached_stage_side_80770970`, starts the warp effect `0x8079E030` with the camera at
/// `0x8042A1A0` and polls it with `0x8079E1E0`.
///
/// # Safety
/// `actor` must be live and `0x8042A1A0` must hold a live camera object.
///
/// # Confidence
/// medium - every call and store is literal; `0x80775860`, `0x8079E030` and
/// `0x8079E1E0` have no surviving prototype, so their roles are `// inferred:`
/// from the probe buffer and the state order.
pub unsafe fn run_arrival_warp_machine_80770840(actor: usize) -> u32 {
    let koopa_ship = DaWmKoopaShip::at(actor);
    let body = DBaseActor::at(actor);
    let mut result = 0u32;
    let mut probe = crate::platform::GuestLocal::new( [0u32; 5]);
    let state = koopa_ship.unk_4b0();

    if state == 0 {
        abi_call2!(
            crate::platform::rel(0x8077_5860),
            probe.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C)
        );
        if crate::platform::in_frame(crate::platform::rel(0x8077_0970u32), || check_reached_stage_side_80770970(actor, probe.as_ptr() as *const f32)) == 0 {
            result = 1;
        } else {
            koopa_ship.set_unk_4b0((2) as i32);
            koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C88)) as i16 as i32);
        }
    } else if state == 1 {
        if koopa_ship.unk_498() < 1 {
            koopa_ship.set_unk_4b0((2) as i32);
        } else {
            koopa_ship.set_unk_498(koopa_ship.unk_498() - 1);
        }
    } else if state == 2 {
        abi_call2!(
            crate::platform::rel(0x8077_5860),
            probe.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C)
        );
        abi_call3!(
            crate::platform::rel(0x8079_E030),
            platform::read_u32(0x8042_A1A0),
            body.pos().addr,
            probe.as_ptr() as u32
        );
        koopa_ship.set_unk_4b0((3) as i32);
    } else if state == 3 {
        if abi_call1!(crate::platform::rel(0x8079_E1E0), platform::read_u32(0x8042_A1A0)) != 0 {
            koopa_ship.set_unk_4b0((4) as i32);
        }
    } else if state == 4 {
        result = 1;
    }

    result
}

/// Tests whether the actor has reached a camera-dependent side of the stage.
///
/// # Original
/// - Ghidra: `FUN_80770970` at `0x80770970` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770970_FUN_80770970.c`
///
/// # Arguments
/// * `actor` - the ship actor; height `+0xB4` and lateral position `+0xAC`.
/// * `probe` - three floats; `probe[0]` is the lateral limit and `probe[2]` the
///   height limit.
///
/// # Returns
/// `1` when the actor is past the limit selected by `0x800FC040`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `probe` must point at three readable floats.
///
/// # Confidence
/// medium - the compares and the two outcomes are literal; the meaning of the
/// `0x800FC040` result is `// inferred:` from the two asymmetric limits.
pub unsafe fn check_reached_stage_side_80770970(actor: usize, probe: *const f32) -> u32 {
    let body = DBaseActor::at(actor);
    let mut result = 0u32;
    let side = call0_ret(0x800F_C040);
    if side == 0 {
        if body.pos().z() < WmFloatCell::at(probe as usize + Rec80770970Probe::OFFSET_UNK_0 + (2) * 4).value() {
            result = 1;
        }
    } else if side == 1 && platform::read_f32(probe as usize) < body.pos().x() {
        result = 1;
    }
    result
}

/// Starts the `cobKoopaShip` hand-over effect for one rider.
///
/// # Original
/// - Ghidra: `FUN_807709f0` at `0x807709f0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807709f0_FUN_807709f0.c`
///
/// # Arguments
/// * `actor` - the ship actor; active byte `+0x124`, model `+0x1A0`, effect
///   handle `+0x4B4` and the flag byte `+0x4B8`.
/// * `value` - byte copied to `+0x4B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `+0x124` is set: stores `value`, arms `0x801038F0`, builds an
/// eight-byte probe from the model and the name `cobKoopaShip` (`0x80816D68`),
/// lowers the probe word by `0x807CF334`, then emits the two screen effects
/// `0x80103390` (id `0x29`) and `0x80105240` (id `0x3C`).
///
/// # Safety
/// `actor` must be live and the two effect managers at `0x8042A26C` /
/// `0x8042A27C` must be initialised.
///
/// # Confidence
/// medium - every call, id and offset is literal; the probe layout is inferred
/// from the `auStack_18`/`local_14` pair and the effect ids stay `// unknown:`.
pub unsafe fn start_handover_effect_807709f0(actor: usize, value: u8) {
    let koopa_ship = DaWmKoopaShip::at(actor);
    let body = DBaseActor::at(actor);
    if !body.draw_enabled() {
        return;
    }

    koopa_ship.set_unk_4b8(value);
    call_f32_u32x3(
        0x8010_38F0,
        platform::read_f32(crate::platform::rel(0x807C_F2A4)),
        koopa_ship.unk_4b4(),
        1,
        0xFFFF_FFFF,
    );

    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    abi_call3!(D_WM_LIB_GET_MODEL_NODE_POS, probe.as_mut_ptr() as u32, koopa_ship.model_addr(), crate::platform::rel(STR_COBKOOPASHIP));
    probe[1] = (f32::from_bits(probe[1]) - platform::read_f32(crate::platform::rel(0x807C_F334))).to_bits();
    abi_call5!(
        D_WM_EFFECT_MANAGER_PLAY_EFFECT,
        platform::read_u32(0x8042_A26C),
        0x29,
        probe.as_ptr() as u32,
        0,
        0
    );
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        0x3C,
        probe.as_ptr() as u32,
        1
    );
}

/// Broadcasts [`start_handover_effect_807709f0`] to every live ship actor.
///
/// # Original
/// - Ghidra: `FUN_80770aa0` at `0x80770aa0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770aa0_FUN_80770aa0.c`
///
/// # Arguments
/// * `value` - byte forwarded to `start_handover_effect_807709f0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the `0x284`-type actor chain with `0x80162D50` and calls
/// `start_handover_effect_807709f0` on each actor whose `+0x124` byte is set.
///
/// # Safety
/// The actor chain must be stable for the duration of the walk.
///
/// # Confidence
/// high - the chain walk, the type id and the flag test are literal.
pub unsafe fn broadcast_to_ship_actors_80770aa0(value: u32) {
    let mut actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
    while actor != 0 {
        if Rec80770aa0Actor::at(actor).unk_124() != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_09F0u32), || start_handover_effect_807709f0(actor, value as u8));
        }
        actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, actor) as usize;
    }
}

/// Re-activates the first live actor of five candidate types.
///
/// # Original
/// - Ghidra: `FUN_80770b20` at `0x80770b20` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770b20_FUN_80770b20.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// First clears `+0x124` on every `0x284` actor, then walks the five type ids
/// at `0x807CF338..0x807CF348`; the first type that `0x8076E660` resolves gets
/// `+0x124 = 1` and the function calls `0x80770BE0` and returns.
///
/// # Safety
/// The actor chain must be stable. The callee `0x80770BE0` is the rejected
/// bad-instruction export; the argument it would receive is not visible here.
///
/// # Confidence
/// low - the loop, the table and the flag writes are literal, but the export
/// calls `0x80770BE0` with no argument while that callee reads `+0xAC`, so the
/// call is recorded as-is with no invented operand.
pub unsafe fn da_wm_koopa_ship_setup() {
    let mut actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
    while actor != 0 {
        RecDaWmKoopaShipSetupActor::at(actor).set_unk_124(0);
        actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, actor) as usize;
    }

    let kinds = [
        platform::read_u32(crate::platform::rel(0x807C_F338)),
        platform::read_u32(crate::platform::rel(0x807C_F33C)),
        platform::read_u32(crate::platform::rel(0x807C_F340)),
        platform::read_u32(crate::platform::rel(0x807C_F344)),
        platform::read_u32(crate::platform::rel(0x807C_F348)),
    ];
    for kind in kinds {
        let found = abi_call1!(crate::platform::rel(0x8076_E660), kind) as usize;
        if found != 0 {
            RecDaWmKoopaShipSetupFound::at(found).set_unk_124(1);
            abi_call1!(crate::platform::rel(0x8077_0BE0), found);
            return;
        }
    }
}

/// Reports whether the REL global at `0x808327E0` is live and past its third
/// state.
///
/// # Original
/// - Ghidra: `FUN_8076fe40` at `0x8076FE40` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076fe40_FUN_8076fe40.c`
///
/// # Arguments
/// None; the object pointer is the REL BSS word `0x808327E0`.
///
/// # Returns
/// `1` when the pointer is non-zero and `*(i32*)(ptr + 8) >= 3`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x808327E0` must be mapped; when non-zero it must point to a readable
/// object.
///
/// # Confidence
/// high - the zero test, the `+8` load and the signed `3` comparison are the
/// whole body.
pub unsafe fn check_route_manager_past_third_state_8076fe40() -> u32 {
    let manager = platform::read_u32(crate::platform::rel(0x8083_27E0)) as usize;
    let manager_obj = Obj808327E0::at(manager);
    if manager == 0 {
        return 0;
    }
    if manager_obj.unk_8() < 3 {
        return 0;
    }
    1
}

/// Tail-calls `0x801006E0` with two globals and the actor position.
///
/// # Original
/// - Ghidra: `FUN_8076fef0` at `0x8076FEF0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076fef0_FUN_8076fef0.c`
///
/// # Arguments
/// * `this` - actor forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x801006E0(*(0x8042A18C), *(0x80816D54), this, 0x80430000)`.
///
/// # Safety
/// Both globals and `this` must be valid for the callee.
///
/// # Confidence
/// high - the two dependent global loads and the untouched `r6` literal are
/// literal; the fourth argument really is the `lis` constant `0x80430000`.
pub unsafe fn query_actor_node_position_8076fef0(this: usize) -> u32 {
    abi_call4!(
        DA_WM_MAP_GET_NODE_POS,
        platform::read_u32(0x8042_A18C),
        platform::read_u32(crate::platform::rel(0x8081_6D54)),
        this as u32,
        0x8043_0000
    )
}

/// Builds the `shipRoute`/`shipStop` controller on first use.
///
/// # Original
/// - Ghidra: `FUN_8076fc60` at `0x8076FC60` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076fc60_FUN_8076fc60.c`
///
/// # Arguments
/// * `this` - owner of the `+0x470` stop count.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the two controller objects, seeds `0x808327E0`/`0x808327E4` and
/// calls `0x8076FDA0`.
///
/// # Safety
/// The `0x8042A18C` world and the two allocators must be live.
///
/// # Confidence
/// high - the `0x18`/`0x38` allocation sizes, the `0.5`/`0.1`/`0.2`/`6`/`80`
/// seeds and the `0x1E` field are literal.
pub unsafe fn build_ship_route_controller_8076fc60(this: usize) {
    let koopa_ship = DaWmKoopaShip::at(this);
    if platform::read_u32(crate::platform::rel(0x8083_27E0)) != 0 {
        return;
    }
    let world = platform::read_u32(0x8042_A18C) as usize;
    let routes = abi_call2!(0x8010_0430, world as u32, platform::read_u32(crate::platform::rel(0x8081_6D44usize))) as i32;
    let stops = abi_call2!(0x8010_0430, world as u32, platform::read_u32(crate::platform::rel(0x8081_6D54usize))) as i32;
    koopa_ship.set_unk_470((routes.wrapping_sub(stops).wrapping_add(1)) as u32);

    let mut config = crate::platform::GuestLocal::at_frame(8, [0u32; 9]);
    let object = abi_call1!(0x802B_9210, 0x18) as usize;
    if object != 0 {
        config[0] = call_f32_u32x3(
            0x8010_5FD0,
            platform::read_f32(crate::platform::rel(0x8081_6C4C)),
            object as u32,
            routes as u32,
            u32::from(platform::read_u8(crate::platform::rel(0x8081_6C44))),
        );
    }
    config[1] = platform::read_u32(crate::platform::rel(0x8081_6C34));
    config[2] = platform::read_u32(crate::platform::rel(0x8081_6C38));
    config[3] = platform::read_u32(crate::platform::rel(0x8081_6C3C));
    config[4] = 0x1E;
    config[5] = platform::read_u32(crate::platform::rel(0x8081_6C48));
    config[6] = platform::read_u32(0x8037_7DC8);
    config[7] = platform::read_u32(0x8037_7DCC);
    config[8] = platform::read_u32(0x8037_7DD0);
    platform::write_u32(crate::platform::rel(0x8083_27E0), config[0]);

    let second = abi_call1!(0x802B_9210, 0x38) as usize;
    let value = if second != 0 {
        platform::call1(0x8010_3AC0, second as u32)
    } else {
        0
    };
    platform::write_u32(crate::platform::rel(0x8083_27E4), value);
    abi_call2!(0x8010_3D40, value, config.as_ptr() as u32);
    crate::platform::in_frame(crate::platform::rel(0x8076_FDA0u32), || append_route_records_to_stops_8076fda0(this));
}

/// Rebuilds the `cobKoopaShip` child transform from the scene record's name.
///
/// When no record is registered the four words at `+0x480..+0x48C` fall back to
/// the main.dol template (`0x80377DC8..0x80377DD4`) and the `+0x490` latch stays
/// cleared. Otherwise the record's NUL-terminated name at `record + *(record+8)`
/// is stripped of its `"cobKoopaShip"` prefix, the numeric suffix is parsed, the
/// result becomes the `+0x48C` word, `0x801006E0` writes the position into
/// `+0x480`, the three `0x80816C8C`/`90`/`94` nudges are added and `+0x490` is
/// raised.
///
/// # Original
/// - Ghidra: `FUN_8076ff80` at `0x8076FF80` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ff80_FUN_8076ff80.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `lwz r4,0x6ba0(r4)`
///   (so the name argument is the *pointer* stored at `0x80816BA0`, which points
///   at `"cobKoopaShip"`), `subf r29,r3,r29` for the tail length, the
///   `xoris r3,r3,0x8000` + `lis r0,0x4330` + `lfd 0xfffff318(r4)` unsigned
///   int-to-double conversion, and `addi r4,r4,27624` (`0x80816BE8`) with
///   `0xa4`/`0xa8`/`0xac` displacements.
/// - Caller: `0x8076EE24` in `0x8076EDxx`, which passes `r3` only.
///
/// # Arguments
/// * `this` - ship actor; position `+0x480..+0x48C`, latch `+0x490`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Scene lookup `0x80100530(*(0x8042A18C), "cobKoopaShip", 0)`, two
/// `0x802DC69C` length scans, `0x802B9250`/`0x802E19F8`/`0x802B9290`
/// alloc/copy/free of the suffix, `0x802E2108` numeric parse, and one
/// `0x801006E0` record write.
///
/// # Safety
/// `this` must be writable, the scene object live, and the record's `+8` word a
/// valid self-relative offset.
///
/// # Confidence
/// medium - `observed:` the record-name fetch is `record + *(record + 8)` and the
/// `+0x490` store order (`stb` before the `+0x488` `stfs`) is preserved; the
/// export's `CONCAT44` is the compiler's unsigned conversion, reproduced as
/// `f64::from_bits(0x4330_0000_0000_0000 | (value ^ 0x8000_0000))` minus the
/// double at `0x807CF318`. `// inferred:` the parsed number is a ship variant id.
pub unsafe fn rebuild_child_transform_from_name_8076ff80(this: usize) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let scene = platform::read_u32(0x8042_A18C);
    let name = platform::read_u32(crate::platform::rel(0x8081_6BA0));
    let found = abi_call3!(0x8010_0530, scene, name, 0);

    koopa_ship.set_unk_490(0);

    if found == 0 {
        koopa_ship.set_unk_480(platform::read_f32(0x8037_7DC8));
        koopa_ship.set_unk_484(platform::read_f32(0x8037_7DCC));
        koopa_ship.set_unk_488(platform::read_f32(0x8037_7DD0));
        koopa_ship.set_unk_48c(platform::read_f32(crate::platform::rel(0x807C_F2A4)));
        return;
    }

    let record = found as usize;
    let offset = Rec8076ff80Record::at(record).unk_8();
    let text = if offset == 0 {
        0usize
    } else {
        record.wrapping_add(offset as isize as usize)
    };

    let text_len = abi_call1!(0x802D_C69C, text) as i32;
    let prefix_len = abi_call1!(0x802D_C69C, name) as i32;
    let span = text_len.wrapping_sub(prefix_len);

    let buffer = abi_call1!(0x802B_9250, span as u32);
    let skip = abi_call1!(0x802D_C69C, name) as i32;
    abi_call3!(
        0x802E_19F8,
        buffer,
        (text as u32).wrapping_add(skip as u32),
        span as u32
    );

    let value = abi_call1!(0x802E_2108, buffer);
    // observed: the compiler's unsigned-int-to-double conversion, then the
    // subtract of the `0x43300000` magic double at 0x807CF318.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (value as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_F318));
    koopa_ship.set_unk_48c(converted as f32);

    abi_call3!(DA_WM_MAP_GET_NODE_POS, scene, text, this + 0x480);

    koopa_ship.set_unk_480(koopa_ship.unk_480() + platform::read_f32(crate::platform::rel(0x8081_6C8C)));
    koopa_ship.set_unk_484(koopa_ship.unk_484() + platform::read_f32(crate::platform::rel(0x8081_6C90)));
    let z = koopa_ship.unk_488() + platform::read_f32(crate::platform::rel(0x8081_6C94));
    koopa_ship.set_unk_490(1);
    koopa_ship.set_unk_488(z);

    abi_call1!(0x802B_9290, buffer);
}

/// Frame update of the `cobKoopaShip`-era ship actor, dispatched on the low
/// nibble of its type word.
///
/// `kind = *(u32*)(this + 4) & 0xF` selects one of three arms; kinds `3` and `4`
/// take the "moving" arm, `0`/`2` the "state change" arm, `1` the "rider" arm and
/// everything above `4` no arm at all. All arms first read the current input
/// value `0x801015E0(0x8042A1AC)` and the manager's `+0x164` byte.
///
/// # Original
/// - Ghidra: `FUN_8076eaa0` at `0x8076EAA0` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076eaa0_FUN_8076eaa0.c`
///
/// # Arguments
/// * `this` - the ship actor; class vtable `+0x60`, position Y `+0xB0`, frame
///   flag `+0x124`, rider count `+0x39C`, rider latch `+0x3A0`, vertical speed
///   `+0x4BC`, animation block `+0x1A0`, effect blocks `+0x3D8`/`+0x410`.
///
/// # Returns
/// Always `1`, the C result.
///
/// # Side effects
/// - kinds `0`/`2`: class virtual vtable `+0x60` slot `+0x60` with
///   `(this, value, manager[0x164])`, then [`run_ship_takeoff_state_machine_807702a0`].
/// - kind `1`: `0x8076F970(this, value, manager[0x164])`, `+0x39C += 1` when
///   `+0x3A0` is set, then `0x8076FB00(this, -1)`.
/// - kinds `3`/`4`: `0x8076F970(this, value, manager[0x164])` and
///   `+0xB0 += +0x4BC`.
/// Then, when `+0x124` is set, `0x80770C50(this)`; virtual slot `+0x14` of
/// `+0x410` and `+0x3D8`, slot `+0x1C` of `+0x1A0`, and `0x8076EE60(this)`.
///
/// # Safety
/// `this` must be a live ship actor with all five embedded interface objects
/// initialised and `0x8042A1AC` a live controller manager.
///
/// # Confidence
/// medium - every branch, offset and call target is literal; the four-arm
/// dispatch is shared with [`refresh_ship_published_state_80770c50`], and the role of the arms is
/// `// inferred:` from the `+0x39C`/`+0x3A0` rider pair and the Y integration.
pub unsafe fn update_ship_frame_by_kind_8076eaa0(this: usize) -> u32 {
    let koopa_ship = DaWmKoopaShip::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let manager = platform::read_u32(0x8042_A1AC);
    let kind = fbase.params() & 0xF;

    if kind < 3 || kind > 4 {
        if kind == 0 || kind == 2 {
            let value = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, manager);
            let vtable = platform::read_u32(this + DaWmKoopaShip::OFFSET_VPTR) as usize;
            abi_call3!(
                platform::read_u32(vtable + 0x60) as usize,
                this,
                value,
                Rec8076eaa0Manager::at(manager as usize).unk_164()
            );
            crate::platform::in_frame(crate::platform::rel(0x8077_02A0u32), || run_ship_takeoff_state_machine_807702a0(this));
        } else if kind == 1 {
            let value = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, manager);
            abi_call3!(
                crate::platform::rel(0x8076_F970),
                this,
                value,
                Rec8076eaa0Manager::at(manager as usize).unk_164()
            );
            if koopa_ship.unk_3a0() != 0 {
                koopa_ship.set_unk_39c(koopa_ship.unk_39c() + 1);
            }
            abi_call2!(crate::platform::rel(0x8076_FB00), this, 0xFFFF_FFFF);
        }
    } else {
        let value = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, manager);
        abi_call3!(
            crate::platform::rel(0x8076_F970),
            this,
            value,
            Rec8076eaa0Manager::at(manager as usize).unk_164()
        );
        body.pos().set_y(body.pos().y() + koopa_ship.unk_4bc());
    }

    if body.draw_enabled() {
        // observed: 0x80770C50 recovers its owner from the `r3` its own
        // `_savegpr_27` prologue saves, so the owner must arrive in `r3`.
        abi_call1!(crate::platform::rel(0x8077_0C50), this);
    }
    vmethod0(this + 0x410, 0x14);
    vmethod0(this + 0x3D8, 0x14);
    vmethod0(this + 0x1A0, 0x1C);
    abi_call1!(crate::platform::rel(0x8076_EE60), this);
    1
}

/// Builds the `cobKoopaShip` prop actor: layout, two route-part records and the
/// eight-word animation block, then registers the class resources.
///
/// The C export starts with the `0x802DCD68` register-save helper, which makes
/// Ghidra reuse the helper's `r3` as a zero-argument return value instead of the
/// incoming `this`. The raw words show `mr r24,r3` immediately after the call, so
/// this translation restores the `this` argument.
///
/// # Original
/// - Ghidra: `FUN_8076ecf0` at `0x8076ECF0` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ecf0_FUN_8076ecf0.c`
///
/// # Arguments
/// * `this` - the prop actor being constructed; layout object `+0x184`, model
///   adapter `+0x1A0`, two `0x38`-byte records at `+0x3D8`/`+0x410`, animation
///   block `+0x448`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the `0x184` object, opens `g3d/model.brres` from the stage
/// archive, binds the `cobKoopaShip` model and the two part names from the
/// table at `0x80816D30`, sets both part transforms to `1.0`, then hands the
/// class to `0x800F6710` with the name/BRRES/`_SV` strings.
///
/// # Safety
/// `this` must be a live, zeroed actor sized past `+0x448`; the archive and the
/// resource manager at `G_RES_MNG` must be initialised.
///
/// # Confidence
/// high - every call, displacement and string address was re-read from the raw
/// words; the only `// unknown:` items are the engine routines, which are called
/// by address. The two table entries are the C strings `cobKoopaShip`
/// (`0x80816B90`) and `cobKoopaShipFloat` (`0x80816D18`).
pub unsafe fn build_ship_prop_actor_8076ecf0(this: usize) {
    let koopa_ship = DaWmKoopaShip::at(this);
    // unknown: 0x8016A960 initialises an NW4R-style layout object; G_GAME_HEAP is
    // the main.dol arena handle and 0x20 the alignment.
    abi_call6!(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        koopa_ship.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
        0,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let holder = crate::platform::GuestLocal::at_frame(
        0x1C,
        abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            crate::platform::rel(STR_COBKOOPASHIP),
            crate::platform::rel(STR_G3D_MODEL_BRRES),
        ),
    );
    // observed: the C keeps the resource word in `local_24[0]` and passes that
    // slot's address; a single `u32` local reproduces it exactly.
    let model_word = abi_call2!(
        RES_FILE_GET_RES_MDL,
        holder.as_ptr() as u32,
        crate::platform::rel(STR_COBKOOPASHIP)
    );
    let model = crate::platform::GuestLocal::at_frame(0x10, model_word);
    abi_call6!(
        MDL_CREATE,
        koopa_ship.model_addr(),
        (model.as_ptr() as *const u32) as u32,
        koopa_ship.heap_allocator_addr(),
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, koopa_ship.model_addr());

    for i in 0..2usize {
        let part_word = abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            (holder.as_ptr() as *const u32) as u32,
            platform::read_u32(crate::platform::rel(TBL_80816D30) + i * 4),
        );
        let record = this + 0x3D8 + i * 0x38;
        let part = crate::platform::GuestLocal::at_frame(8, part_word);
        let model = crate::platform::GuestLocal::at_frame(0xC, model_word);
        abi_call5!(
            ANM_CHR_CREATE,
            record,
            (model.as_ptr() as *const u32) as u32,
            (part.as_ptr() as *const u32) as u32,
            koopa_ship.heap_allocator_addr(),
            0,
        );
        let part = crate::platform::GuestLocal::at_frame(0x18, part_word);
        abi_call4!(
            ANM_CHR_SET_ANM,
            record,
            koopa_ship.model_addr(),
            (part.as_ptr() as *const u32) as u32,
            0,
        );
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F2A8)), record as u32);
    }

    let model = crate::platform::GuestLocal::at_frame(0x14, model_word);
    abi_call5!(
        ANM_CHR_BLEND_CREATE,
        this + 0x448,
        (model.as_ptr() as *const u32) as u32,
        8,
        koopa_ship.heap_allocator_addr(),
        0,
    );
    crate::platform::in_frame(crate::platform::rel(0x8076_FC60u32), || build_ship_route_controller_8076fc60(this));
    crate::platform::in_frame(crate::platform::rel(0x8076_FF80u32), || rebuild_child_transform_from_name_8076ff80(this));
    abi_call1!(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT, koopa_ship.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_COBKOOPASHIP),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_COBKOOPASHIP_SV),
        1,
    );
}

/// Dispatches one input event to the `cobKoopaShip` actor's two handlers.
///
/// The press half of the event (`pressed != 0`) handles three ids: `0x1A`
/// clears `+0x3A0`, `0x3F` runs the first state machine, `0x94` arms the 20-frame
/// hold (with `1.8` at `+0x4BC`) unless the actor byte `+0x124` or the mode word
/// `0x8042A24D` suppresses it, and `0x95` clears the hold or re-arms 30 frames.
/// The second half runs regardless of `pressed` and always ends by setting
/// `+0x139` when the id is none of `0x3F`/`0x94`/`0x95`.
///
/// # Original
/// - Ghidra: `FUN_8076f970` at `0x8076F970` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076f970_FUN_8076f970.c`
///
/// # Arguments
/// * `this` - the ship actor; flag `+0x124`, map flag `+0x139`, hold `+0x498`,
///   hold scale `+0x4BC`, gate `+0x4C0`, hide byte `+0x3A0`.
/// * `event` - event id; `-1` is ignored entirely.
/// * `pressed` - non-zero for the press half.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the fields above and may call [`rearm_second_state_machine_80770680`]/[`run_second_state_machine_807706b0`] or the
/// `+0x60` class vtable slot `+0x68`.
///
/// # Safety
/// `this` must be a live actor whose `+0x60` vtable has a valid `+0x68` entry.
///
/// # Confidence
/// high - both ladders, the `1.8` float at `0x80816C00`, the `s16` hold values
/// `20` (`0x80816C04`) and `30` (`0x80816C0C`) and the `+0x60`/`+0x68` virtual
/// dispatch decode literally. The `lha` loads are reproduced as
/// `read_u16(..) as i16 as i32`.
pub unsafe fn handle_ship_cut_8076f970(this: usize, event: i32, pressed: i32) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if event == -1 {
        return;
    }

    if pressed != 0 {
        match event {
            0x1A => koopa_ship.set_unk_3a0(0),
            0x3F => rearm_second_state_machine_80770680(this),
            0x94 => {
                if !body.draw_enabled()
                    || platform::read_u8(0x8042_A24D) == 7
                {
                    koopa_ship.set_unk_498(0);
                } else {
                    koopa_ship.set_unk_4bc(platform::read_f32(crate::platform::rel(0x8081_6C00)));
                    koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C04)) as i16 as i32);
                }
            }
            0x95 => {
                koopa_ship.set_unk_498(0);
                if platform::read_u8(0x8042_A24D) != 7 {
                    koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C0C)) as i16 as i32);
                }
            }
            _ => {}
        }
    }

    match event {
        0x3F => crate::platform::in_frame(crate::platform::rel(0x8077_06B0u32), || run_second_state_machine_807706b0(this)),
        0x94 => {
            let hold = koopa_ship.unk_498();
            if hold < 1 {
                actor_method0(this, 0x68);
            } else {
                koopa_ship.set_unk_498(hold - 1);
            }
        }
        0x95 => {
            if koopa_ship.unk_4c0() != 0 {
                let hold = koopa_ship.unk_498();
                if hold < 1 {
                    actor_method0(this, 0x68);
                } else {
                    koopa_ship.set_unk_498(hold - 1);
                }
            }
        }
        _ => demo.set_unk_139(1),
    }
}

/// Tells `0x800F6920` the actor is finished, then closes `+0x1A0`.
///
/// # Original
/// - Ghidra: `FUN_8076ec00` at `0x8076EC00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ec00_FUN_8076ec00.c`
/// - Raw words: `li r4,1` + `bl 0x800F6920` first, then `lwz r12,0x1a0(r31)`,
///   `lwz r12,0x14(r12)`, `addi r3,r31,0x1a0`, `bcctr`, `li r3,1`.
///
/// # Arguments
/// * `this` - the ship actor; interface object at `+0x1A0`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x800F6920(this, 1)` and virtual slot `+0x14` of the `+0x1A0` object.
///
/// # Safety
/// `this` must be live and `+0x1A0` must hold a valid vtable pointer.
///
/// # Confidence
/// high - the two calls and their order are explicit; the body is the mirror of
/// [`draw_koopa_jr_8076d620`] with the interface offset `0x1A0` instead of `0x1A8`.
pub unsafe fn draw_koopa_ship_8076ec00(this: usize) -> u32 {
    abi_call2!(0x800F_6920, this, 1);
    vmethod0(this + 0x1A0, 0x14);
    1
}

/// Seeds the ship controller's route fields and copies the spawn position.
///
/// # Original
/// - Ghidra: `FUN_8076fe70` at `0x8076FE70` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076fe70_FUN_8076fe70.c`
/// - Raw words: `stw r0,0x474(r3)`, `lfs r0,0x4c(r6)` with `r6 = 0x80816BE8`
///   (so `0x80816C34` = `0.1`), `lfs r1,0xfffff2a4(r5)` (`0x807CF2A4` = `0.0`),
///   `addi r3,r1,8` + `lwz r4,0x27e0(r4)` (`0x808327E0`) + `bl 0x80106B40`, then
///   three `lfs`/`stfs` copies from the stack frame into `+0xAC..+0xB4`.
///
/// # Arguments
/// * `this` - the ship controller; `+0x474` initialized flag, `+0x3CC`/`+0x3D0`
///   seeds and the `+0xAC..+0xB4` position copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80106B40(&position, *(0x808327E0))`, which fills a three-float
/// vector, and writes five floats plus one word.
///
/// # Safety
/// `this` must be writable and the object at `0x808327E0` must be live (the
/// raw words have no null guard).
///
/// # Confidence
/// medium - `// observed:` the constants (`0.1`, `0.0`), the call arguments and
/// all six stores are literal; `// unknown:` the contract of `0x80106B40` (the
/// destination is a three-float vector, so it is treated as a position read).
pub unsafe fn seed_ship_route_fields_8076fe70(this: usize) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let body = DBaseActor::at(this);
    koopa_ship.set_unk_474(0);
    koopa_ship.set_unk_3cc(platform::read_f32(crate::platform::rel(0x8081_6C34)));
    let start = platform::read_f32(crate::platform::rel(0x807C_F2A4));
    koopa_ship.set_unk_3d0(start);

    // observed: f1 still holds the 0.0 just stored to +0x3D0, and 0x80106B40
    // reads it as the distance along the route.
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call_f32_u32x2(
        D_WM_SPLINE_CALC_CURRENT_POINT,
        start,
        position.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8083_27E0)),
    );
    body.pos().set_x(position[0]);
    body.pos().set_y(position[1]);
    body.pos().set_z(position[2]);
}

/// Resolves the current `shipRoute` entry and hands it to `0x801006C0`.
///
/// # Original
/// - Ghidra: `FUN_8076ff10` at `0x8076FF10` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ff10_FUN_8076ff10.c`
/// - Raw words: `lwz r4,0x27e0(r4)` (`0x808327E0`), `lwz r5,0x8(r4)`,
///   `lwz r31,0xffffa18c(r5)` (`0x8042A18C`), `lwz r4,0x6d44(r6)`
///   (`0x80816D44`, the relocated `"shipRoute"` pointer), `addi r5,r5,-1`,
///   `bl 0x801004B0`, then `bl 0x801006C0(r31, result, r30)`.
///
/// # Arguments
/// * `position` - third argument forwarded to `0x801006C0` unchanged; the
///   existing call sites pass a `vec3` pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x801004B0` route lookup (`world`, `"shipRoute"`, `count - 1`) and one
/// `0x801006C0` record write.
///
/// # Safety
/// `0x808327E0` must hold a live controller and the world at `0x8042A18C` must
/// be live; the record pointer is dereferenced without a null check.
///
/// # Confidence
/// medium - `// observed:` both dereferences, the `-1`, the `"shipRoute"`
/// pointer table slot and the argument order are literal; `// unknown:` the
/// semantics of the two `main.dol` callees beyond this call shape.
pub unsafe fn resolve_ship_route_entry_8076ff10(position: u32) {
    let controller = platform::read_u32(crate::platform::rel(0x8083_27E0));
    let world = platform::read_u32(0x8042_A18C);
    let count = RecResolveShipRouteEntryController::at(controller as usize).unk_8().wrapping_sub(1);
    let route = abi_call3!(
        0x8010_04B0,
        world,
        platform::read_u32(crate::platform::rel(0x8081_6D44)),
        count
    );
    abi_call3!(0x8010_06C0, world, route, position);
}

/// Constructs the ship actor's model, animation and effect sub-objects.
///
/// Runs the shared base constructor `0x800F5FD0`, installs vtable
/// `0x80816ED8` at `+0x60`, initialises the model `+0x184`, the animation
/// `+0x1A0` and the effect block `+0x1EC`, builds the `0x38`-byte array at
/// `+0x3D8`, then points `+0x448` at `0x803295D8` and finally at
/// `0x807FEF40` after initialising `+0x454`.
///
/// # Original
/// - Ghidra: `FUN_8076e6c0` at `0x8076E6C0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076e6c0_FUN_8076e6c0.c`
/// - Raw words: `addi r4,r4,28376` with `r4 = 0x8081` is `0x80816ED8`, stored
///   to `+0x60` before `bl 0x80069020`; the array builder receives
///   `r4 = 0x806F0060`, `r5 = 0x8064B270`, `r6 = 0x38`, `r7 = 2`;
///   `addi r3,r3,-27176` with `r3 = 0x8033` is `0x803295D8` and
///   `addi r4,r4,-4288` with `r4 = 0x8080` is `0x807FEF40`.
///
/// # Arguments
/// * `this` - writable object storage.
///
/// # Returns
/// `this`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0`, `0x800FDA50`,
/// `0x802DC9A0`, `0x8016A5E0` and writes the fields listed above.
///
/// # Safety
/// `this` must provide the full object size (> `0x454` bytes) and be aligned.
///
/// # Confidence
/// high - every vtable word, callback pair, size and field offset is literal.
/// `r4` still holds the just-stored vtable at the `0x80069020` call, matching
/// [`da_wm_anchor_ctor`], which also passes only the object address.
pub unsafe fn da_wm_koopa_ship_ctor(this: usize) -> usize {
    let koopa_ship = DaWmKoopaShip::at(this);
    // observed: 0x800F5FD0 is the shared actor base constructor; its `this` is
    // lost by Ghidra in every call site, so it is passed explicitly.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmKoopaShip::OFFSET_VPTR, crate::platform::rel(0x8081_6ED8));
    abi_call1!(D_HEAP_ALLOCATOR_CT, koopa_ship.heap_allocator_addr());
    abi_call1!(MDL_CT, koopa_ship.model_addr());
    abi_call1!(0x800F_DA50, this + 0x1EC);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x3D8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    koopa_ship.set_unk_448(0x8032_95D8);
    koopa_ship.set_unk_44c(0);
    koopa_ship.set_unk_450(0);
    abi_call1!(M_ALLOCATOR_CT, this + 0x454);
    koopa_ship.set_unk_448(crate::platform::rel(0x807F_EF40));
    this
}

/// Sets the animation frame index at `+0x102` and advances the playback
/// position when the index has not moved.
///
/// # Original
/// - Ghidra: `FUN_8076fb00` at `0x8076FB00` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076fb00_FUN_8076fb00.c`
/// - Raw words: `cmpi cr0,4,r4,-1`, then `lha r5,0x102` / `cmp` /
///   `lha r0,0x494` / `add` / `cmp` restrict the new index to
///   `current < frame <= current + step`; `lha r4,0x102` + `lha r0,0x108` +
///   `cmp` guards the `+0x494` advance; `sth r0,0x108` stores the result;
///   the two tail calls pass `r3 = this`.
///
/// # Arguments
/// * `this` - actor with the frame index `+0x102`, the previous index
///   `+0x108` and the step `+0x494`.
/// * `frame` - requested index, or `-1` to leave it untouched.
///
/// # Returns
/// `1` when `frame` was accepted, `0` otherwise.
///
/// # Side effects
/// Writes `+0x102`, `+0x108`; calls `0x8006CC00(this)` and
/// `0x8006CD40(this)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the `-1` sentinel, the two signed halfword comparisons, the step
/// advance and the `u16` stores are all literal.
pub unsafe fn turn_ship_and_move_8076fb00(this: usize, frame: i32) -> u32 {
    let koopa_ship = DaWmKoopaShip::at(this);
    let body = DBaseActor::at(this);
    let mut accepted = 0u32;
    if frame != -1 {
        let current = body.angle().y() as i32;
        let step = koopa_ship.unk_494() as i16 as i32;
        if current < frame && frame <= step + current {
            accepted = 1;
            body.angle().set_y((frame) as i16);
        }
    }
    let current = body.angle().y() as i32;
    if current == body.move_angle().y() as i32 {
        let step = koopa_ship.unk_494() as i16 as i32;
        body.angle().set_y(((current + step)) as i16);
    }
    let current = body.angle().y();
    body.move_angle().set_y((current) as i16);
    abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
    abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
    accepted
}

/// Starts a looping animation over `frames` frames and snaps the actor to the
/// position of its `+0x1E0` source.
///
/// # Original
/// - Ghidra: `FUN_8076fba0` at `0x8076FBA0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076fba0_FUN_8076fba0.c`
/// - Raw words: `lfs r1,0xfffff2a4` is `0x807CF2A4 = 0.0` (two stores) and
///   `lfs r0,0xfffff2a8` is `0x807CF2A8 = 1.0`, the up vector handed to
///   `0x800F6410`; `divw r5,r3,r31` with `r3 = 0x10000` is the step;
///   `lis r3,0x8081` + `addi r3,r3,27624` makes `r3 = 0x80816BE8`, so
///   `lfs r0,0xc(r3)` is `0x80816BF4 = 153.0` and `lfs r0,0x8(r3)` is
///   `0x80816BF0 = 166.0`; `fsubs f0,f1,f0` subtracts and `fadds f0,f1,f0`
///   adds them.
///
/// # Arguments
/// * `this` - actor with the speed `+0x10C`, the frame index `+0x102`/
///   `+0x108`, the step `+0x494`, the position `+0xAC..+0xB4` and the source
///   object `+0x1E0`.
/// * `frames` - frame count; the step is `0x10000 / frames`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F6410(this, up)`, `0x80770620(this, frames)`, then writes
/// `+0x10C`, `+0x108`, `+0x494` and the three position floats.
///
/// # Safety
/// `this` and `*(this + 0x1E0)` must be live; `frames` must not be `0` (the
/// image divides without a guard).
///
/// # Confidence
/// high - both float constants, the `0x10000` dividend and every offset are
/// literal; the `0.0/0.0/1.0` local is an explicit three-word vector.
pub unsafe fn start_spin_rise_at_source_8076fba0(this: usize, frames: i32) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let body = DBaseActor::at(this);
    // observed: the three-word local fed to 0x800F6410 is (0.0, 0.0, 1.0).
    let mut up = crate::platform::GuestLocal::new( [0.0f32; 3]);
    up[0] = platform::read_f32(crate::platform::rel(0x807C_F2A4));
    up[1] = platform::read_f32(crate::platform::rel(0x807C_F2A4));
    up[2] = platform::read_f32(crate::platform::rel(0x807C_F2A8));
    abi_call2!(0x800F_6410, this, up.as_mut_ptr() as u32);

    let rate = call_u32x2_f32(crate::platform::rel(0x8077_0620), this as u32, frames as u32);
    body.set_forward_speed(rate);
    body.move_angle().set_y(0);
    // `divw` by zero frames gives 0 for this positive dividend (no trap).
    koopa_ship.set_unk_494(0x1_0000i32.checked_div(frames).unwrap_or(0) as u16);

    let source = koopa_ship.unk_1e0() as usize;
    let source_obj = WmKoopaShipUnk1e0::at(source);
    let x = source_obj.unk_ac();
    body.pos().set_x(x);
    body.pos().set_y(source_obj.unk_b0());
    body.pos().set_z(source_obj.unk_b4());
    body.pos().set_x(x - platform::read_f32(crate::platform::rel(0x8081_6BF4)));
    body.pos().set_y(source_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x8081_6BF0)));
}

/// Appends every `shipRoute` record of the controller to its stop list.
///
/// When the controller at `0x808327E0` holds more than two entries, each
/// `shipRoute` record is looked up, converted through `0x801006C0` and added
/// with `0x80106280`; the list is then committed with `0x801062B0`.
///
/// # Original
/// - Ghidra: `FUN_8076fda0` at `0x8076FDA0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076fda0_FUN_8076fda0.c`
/// - Raw words: `bl 0x802dcd74`/`bl 0x802dcdc0` are the `_savegpr`/
///   `_restgpr` helpers and are not calls; `lwz r3,0x27e0(r30)` with
///   `r30 = 0x8083` is `0x808327E0`; `lwz r4,0xffffa18c(r4)` with
///   `r4 = 0x8043` is `0x8042A18C`; `lwz r4,0x6d44(r31)` with `r31 = 0x8081`
///   loads the relocated `"shipRoute"` pointer at `0x80816D44`;
///   `cmpi cr0,29,r29,3` + `bc 12,0` is the `count <= 2` early exit.
///
/// # Arguments
/// * `_this` - the caller's actor; the body never reads `r3`. The only
///   existing call site (`build_ship_route_controller_8076fc60`) passes its `this` in `r3`, so this
///   body keeps that exact one-argument signature.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `count` × (`0x801004B0`, `0x801006C0`, `0x80106280`), then `0x801062B0`.
///
/// # Safety
/// `0x808327E0` must hold a live controller and `0x8042A18C` a live scene.
///
/// # Confidence
/// medium - the count, the `2` threshold, the `"shipRoute"` pointer table
/// slot and the three call shapes are literal; the semantics of the list
/// callees are `// unknown:` beyond this call shape.
pub unsafe fn append_route_records_to_stops_8076fda0(_this: usize) {
    let world = platform::read_u32(0x8042_A18C);
    let controller = platform::read_u32(crate::platform::rel(0x8083_27E0)) as usize;
    let controller_obj = Obj808327E0::at(controller);
    let count = controller_obj.unk_8();
    if count > 2 {
        let record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
        for index in 0..count {
            let name = platform::read_u32(crate::platform::rel(0x8081_6D44));
            let route = abi_call3!(0x8010_04B0, world, name, index as u32);
            abi_call3!(
                0x8010_06C0,
                world,
                route,
                record.as_mut_ptr() as u32
            );
            abi_call3!(
                0x8010_6280,
                platform::read_u32(crate::platform::rel(0x8083_27E0)),
                index as u32,
                record.as_mut_ptr() as u32
            );
        }
        abi_call1!(
            0x8010_62B0,
            platform::read_u32(crate::platform::rel(0x8083_27E0))
        );
    }
}

/// Registered destructor for the actor that owns the `+0x4B4` sub-object.
///
/// # Original
/// - Ghidra: `FUN_8076e760` at `0x8076E760` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076e760_FUN_8076e760.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive to release the storage after teardown.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Installs vtable `0x80816ED8` at `+0x60`, releases `+0x4B4` through vtable
/// slot `+0x8`, tears down the `+0x448`, `+0x3D8`, `+0x1EC`, `+0x1A0`,
/// `+0x184`, `+0x158`, `+0x13C` sub-objects, and calls `0x80162920(this)`
/// when `free > 0`.
///
/// # Safety
/// `this` must be null or a live object; the sub-objects must be constructed.
///
/// # Confidence
/// high - the null guards, the vtable slot, all seven offsets and the signed
/// `free > 0` test are literal.
pub unsafe fn da_wm_koopa_ship_dtor(this: usize, free: i32) -> usize {
    let koopa_ship = DaWmKoopaShip::at(this);
    let demo = DWmDemoActor::at(this);
    if this != 0 {
        let sub = koopa_ship.unk_4b4() as usize;
        platform::write_u32(this + DaWmKoopaShip::OFFSET_VPTR, crate::platform::rel(0x8081_6ED8));
        if sub != 0 {
            let vtable = platform::read_u32(sub) as usize;
            let slot = platform::read_u32(vtable + 8) as usize;
            abi_call2!(slot, sub, 1);
        }
        if this.wrapping_add(0x448) != 0 {
            abi_call2!(BANM_DT, this + 0x448, 0);
        }
        abi_call4!(0x802D_CA98, this + 0x3D8, crate::platform::rel(0x8064_B270u32), 0x38, 2);
        abi_call2!(0x800F_DAC0, this + 0x1EC, 0xFFFF_FFFF);
        abi_call2!(MDL_DT, koopa_ship.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, koopa_ship.heap_allocator_addr(), 0xFFFF_FFFF);
        if this != 0 {
            abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
            abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
            abi_call2!(D_WM_ACTOR_DT, this, 0);
        }
        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}

/// Rebuilds the rider transform from the ship handle and offsets it by the
/// handle's `+0xC` height.
///
/// Copies `+0xAC..+0xB4` and the three signed halfword angles
/// `+0x100..+0x104`, adds or subtracts the handle height depending on the
/// `+0x4B8` direction byte, builds the matrix at `+0x7C`, applies the angles and
/// hands the matrix plus the `+0xDC` block to the model at `+0x1A0`.
///
/// # Original
/// - Ghidra: `FUN_8076EE60` at `0x8076_EE60` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ee60_FUN_8076ee60.c`
/// - Raw words: `lwz r3,0x4B4(r3)` then `bl 0x801037C0` and `stb r3,0x4C0(r31)`;
///   `lfs f0,0xC(r3)` (handle height); `41820018` = `beq` to the `fsubs` arm
///   when `+0x4B8 == 0`; `a8bf0100`/`a89f0102`/`a81f0104` are `lha` pairs whose
///   `sth` copies discard the sign extension; four `lfs` feed `bl 0x800F6810`
///   with `r3 = this`.
///
/// # Arguments
/// * `this` - `cobKoopaShip`-family actor: position `+0xAC..+0xB4`, angles
///   `+0x100..+0x104`, transform `+0x7C`, model `+0x1A0`, effect handle `+0x4B4`,
///   direction byte `+0x4B8` and the state byte `+0x4C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4C0` (the `0x801037C0` result), rebuilds `+0x7C` with
/// `0x801C0BD0`, applies the angles with `0x8016EF50`, copies `+0x7C`/`+0xDC`
/// into `+0x1A0` (`0x8016A170`/`0x8016A150`/`0x8016A1A0`) and runs
/// `0x800F6810` with `(0.0, 1.0, 1.0, 1.0)`.
///
/// # Safety
/// `this`, the handle at `+0x4B4` and the model at `+0x1A0` must be live.
///
/// # Confidence
/// high - every offset, the branch polarity and all four float arguments are
/// literal; the `0x4B4` word is an engine handle, so the exact meaning of its
/// `+0xC` field is `// inferred:` from the `fadds`/`fsubs` height use.
pub unsafe fn da_wm_koopa_ship_calc_model(this: usize) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let body = DBaseActor::at(this);
    let handle = koopa_ship.unk_4b4() as usize;
    let handle_obj = WmKoopaShipUnk4b4::at(handle);
    let active = abi_call1!(0x8010_37C0, handle);
    koopa_ship.set_unk_4c0(active as u8);

    let mut y = body.pos().y();
    let height = handle_obj.unk_c();
    if koopa_ship.unk_4b8() == 0 {
        y -= height;
    } else {
        y += height;
    }

    // observed: the three position words are the lost `f32` arguments of
    // 0x801C0BD0; Ghidra printed only the matrix pointer.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        y,
        body.pos().z(),
        body.matrix_addr(),
    );

    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = body.angle().x() as u16;
    angle_y[0] = body.angle().y() as u16;
    angle_z[0] = body.angle().z() as u16;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, koopa_ship.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, koopa_ship.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, koopa_ship.model_addr(), 0);

    call_f32x4_u32(
        D_WM_DEMO_ACTOR_CALC_SHADOW_800F6810,
        platform::read_f32(crate::platform::rel(0x807C_F2A4)),
        platform::read_f32(crate::platform::rel(0x807C_F2A8)),
        platform::read_f32(crate::platform::rel(0x8081_6BFC)),
        platform::read_f32(crate::platform::rel(0x807C_F2A8)),
        this as u32,
    );
}

/// Two-phase state table for the airship boarding record: `flag != 0` runs the
/// install half (spawns the ship, places the actor, picks the handler state),
/// then the per-frame half drives the exit trigger, the camera anchor and the
/// three-step walking sub-machine.
///
/// # Original
/// - Ghidra: `FUN_8076ef80` at `0x8076EF80` (2544 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ef80_FUN_8076ef80.c`,
///   re-read word by word from `work/rels/elf/d_basesNP.elf`
///   (`0x8076EF80..0x8076F96C`, `blr` at `0x8076F96C`).
///
/// # Arguments
/// * `this` - actor; `+0x1E0`/`+0x1E4`/`+0x1E8` spawned references, `+0x384`
///   target, `+0x398` walking sub-state, `+0x3BC` camera anchor, `+0x3C8`
///   camera-armed byte, `+0x139` leave byte, `+0x60` vtable.
/// * `state` - one of `0x28`, `0x29`, `0x2B`, `0x2E`, `0x2F`; `-1` returns.
/// * `flag` - non-zero runs the install half.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Lazily fills the two `0x80832800`/`0x80832880` offset tables, spawns the
/// ship actor, writes the state word, drives the camera block of `0x8042A284`,
/// and arms `0x808327E8`/`0x808327EC` when the walking sub-machine finishes.
///
/// # Safety
/// `this` must be a live actor; `0x8042A284`, `0x8042A480`, `0x808327E0` and the
/// scene cells at `0x80816BE8` must be live when reached.
///
/// # Confidence
/// high - all five states, both phases, every offset, every table entry and the
/// branch polarities were re-derived from the raw words; the helper calls use the
/// existing `fn_8076xxxx` bodies with the register that body actually reads.
pub unsafe fn run_boarding_state_table_8076ef80(this: usize, state: i32, flag: i32) {
    let koopa_ship = DaWmKoopaShip::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if state == -1 {
        return;
    }

    // unknown: 0x8042A284 is the per-frame dynamic-actor manager; +0x5F0..+0x624
    // is the camera-trigger record installed below.
    let manager = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(manager);

    if flag != 0 {
        // Two ten-triple offset tables, lazily filled behind the guard bytes at
        // +0x2C / +0xA8 of the 0x808327D0 block. Every element is copied from
        // its REL constant so no float is invented here.
        if platform::read_u8(crate::platform::rel(0x8083_27FC)) == 0 {
            const SOURCES: [usize; 30] = [
                0x807C_F2AC, 0x807C_F2A0, 0x807C_F2B0, // -500, 200, 400
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8, // -500, 100, 50
                0x807C_F2A4, 0x807C_F2A0, 0x807C_F2BC, // 0, 200, 1500
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
                0x807C_F2AC, 0x807C_F2B4, 0x807C_F2B8,
            ];
            for (index, source) in SOURCES.iter().enumerate() {
                platform::write_u32(crate::platform::rel(TBL_80832800) + index * 4, platform::read_u32(crate::platform::rel(*source)));
            }
            platform::write_u8(crate::platform::rel(0x8083_27FC), 1);
        }
        if platform::read_u8(crate::platform::rel(0x8083_2878)) == 0 {
            const SOURCES: [usize; 30] = [
                0x807C_F2C0, 0x807C_F2A0, 0x807C_F2C4, // -200, 200, 250
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC, // -180, 100, -50
                0x807C_F2D0, 0x807C_F2A0, 0x807C_F2D4, // -240, 200, -100
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
                0x807C_F2C8, 0x807C_F2B4, 0x807C_F2CC,
            ];
            for (index, source) in SOURCES.iter().enumerate() {
                platform::write_u32(crate::platform::rel(TBL_80832880) + index * 4, platform::read_u32(crate::platform::rel(*source)));
            }
            platform::write_u8(crate::platform::rel(0x8083_2878), 1);
        }

        if state == 0x28 {
            let ship = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x280, 0) as usize;
    let ship_obj = ActorProf280::at(ship);
            koopa_ship.set_unk_1e4(ship as u32);

            // The target is the ship's position plus one table entry; the
            // explicit triple at 0x80816C1C..0x80816C24 replaces the table when
            // the scene cell 0x80816C0E is set.
            let (offset_x, offset_y, offset_z) = if platform::read_u8(crate::platform::rel(0x8081_6C0E)) != 0 {
                (
                    platform::read_f32(crate::platform::rel(0x8081_6C1C)),
                    platform::read_f32(crate::platform::rel(0x8081_6C20)),
                    platform::read_f32(crate::platform::rel(0x8081_6C24)),
                )
            } else {
                let entry = crate::platform::rel(0x8083_2880) + platform::read_u8(0x8042_A24D) as usize * 12;
                (
                    platform::read_f32(entry),
                    RecRunBoardingStateTableEntry::at(entry).unk_4(),
                    RecRunBoardingStateTableEntry::at(entry).unk_8(),
                )
            };
            koopa_ship.set_unk_384(ship_obj.unk_ac() + offset_x);
            koopa_ship.set_unk_388(ship_obj.unk_b0() + offset_y);
            koopa_ship.set_unk_38c(ship_obj.unk_b4() + offset_z);

            if check_route_manager_past_third_state_8076fe40() == 0 {
                // The start and target use separate triples in both layouts.
                let start = if platform::read_u8(crate::platform::rel(0x8081_6C0E)) != 0 {
                    crate::platform::rel(0x8081_6C10usize)
                } else {
                    crate::platform::rel(TBL_80832800)
                        + platform::read_u8(0x8042_A24D) as usize * 12
                };
                let x = platform::read_f32(start);
                let z = platform::read_f32(start + 8);
                body.pos().set_x(x);
                body.pos().set_y(platform::read_f32(start + 4));
                body.pos().set_z(z);
                let dx = koopa_ship.unk_384() - x;
                let dz = koopa_ship.unk_38c() - z;
                // observed: 0x801611C0 reads only f1/f2; the third slot is 0.
                let angle = call_f32x2_u32(C_M_ATAN2S, dx, dz, 0) as u16;
                body.angle().set_y((angle) as i16);
                body.move_angle().set_y((angle) as i16);
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8076_FE70u32), || seed_ship_route_fields_8076fe70(this));
            }

            body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F2D8)));
            let zero = platform::read_f32(crate::platform::rel(0x807C_F2A4));
            body.set_gravity(zero);
            body.set_fall_speed_limit(zero);
            let view = read_placement_word_80789b10(platform::read_u8(0x8042_A24D) as i32);
            let object = dispatch_kind_handler_80789a80(view, 0, 0) as usize;
            Rec8076ef80Object::at(object).set_unk_124(0);
            koopa_ship.set_unk_3c8(0);
        } else if state == 0x29 {
            let selector = (call0_ret(0x800F_C040) == 0) as u32;
            koopa_ship.set_unk_3d4(selector);
            if (abi_call1!(0x8010_1630, platform::read_u32(0x8042_A1AC)) as i32) > 0 {
                set_field_4b0_80770830(this);
            }
        } else if state == 0x2B {
            let vehicle = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x272, 0) as usize;
            let vehicle_obj = ActorProf272::at(vehicle);
            koopa_ship.set_unk_1e0(vehicle as u32);
            if vehicle == 0 {
                // No vehicle: shift the target by one kilometre along x or z.
                if call0_ret(0x800F_C040) == 0 {
                    let z = koopa_ship.unk_38c() - platform::read_f32(crate::platform::rel(0x807C_F2E8));
                    koopa_ship.set_unk_38c(z);
                } else {
                    let x = koopa_ship.unk_384() + platform::read_f32(crate::platform::rel(0x807C_F2E8));
                    koopa_ship.set_unk_384(x);
                }
            } else {
                koopa_ship.set_unk_384(f32::from_bits(vehicle_obj.unk_ac()));
                koopa_ship.set_unk_38c(vehicle_obj.unk_b4());
                let y = vehicle_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x807C_F2DC));
                koopa_ship.set_unk_388(y);
                let upper = platform::read_f32(crate::platform::rel(0x807C_F2B4)) + body.pos().y();
                if y > upper {
                    body.speed().set_y(platform::read_f32(crate::platform::rel(0x807C_F2E0)));
                } else {
                    let lower = body.pos().y() - platform::read_f32(crate::platform::rel(0x807C_F2B4));
                    if y < lower {
                        body.speed().set_y(platform::read_f32(crate::platform::rel(0x807C_F2E4)));
                    }
                }
            }
            let angle = abi_call2!(C_LIB_TARGET_ANGLE_Y, body.pos().addr, this + 0x384);
            koopa_ship.set_unk_392(angle as u16);
            koopa_ship.set_unk_398(0);
        } else if state == 0x2E {
            let vehicle = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x272, 0) as usize;
            let vehicle_obj2 = ActorProf272::at(vehicle);
            koopa_ship.set_unk_1e0(vehicle as u32);
            crate::platform::in_frame(crate::platform::rel(0x8076_FBA0u32), || start_spin_rise_at_source_8076fba0(this, platform::read_u16(crate::platform::rel(0x8081_6C5C)) as i16 as i32));
            crate::platform::in_frame(crate::platform::rel(0x8076_FB00u32), || turn_ship_and_move_8076fb00(this, -1));
        } else if state == 0x2F {
            koopa_ship.set_unk_498(platform::read_u16(crate::platform::rel(0x8081_6C5E)) as i16 as i32);
            koopa_ship.set_unk_49c(0x78);
            koopa_ship.set_unk_478(1);
        }
    }

    match state {
        0x28 => demo.set_unk_139(1),
        0x29 => {
            let context = platform::read_u32(0x8042_A1AC);
            let count = abi_call1!(0x8010_1630, context) as i32;
            let matched = if count > 0 { crate::platform::in_frame(crate::platform::rel(0x8077_0840u32), || run_arrival_warp_machine_80770840(this)) } else { 0 };
            if (count > 0 && matched != 0) || abi_call1!(0x8010_1630, context) == 0 {
                if check_route_manager_past_third_state_8076fe40() == 0 {
                    platform::call1(D_BASE_ACTOR_CALC_SPEED, this as u32);
                    abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
                } else {
                    let mut buffer = crate::platform::GuestLocal::new( [0u32; 3]);
                    // observed: 0x8076FEF0 only forwards its r3 as the third
                    // argument of 0x801006E0; the buffer address is that r3.
                    query_actor_node_position_8076fef0(buffer.as_mut_ptr() as usize);
                    // observed: `addi r4,r1,32` (the buffer) for 0x807700F0.
                    if crate::platform::in_frame(crate::platform::rel(0x8077_00F0u32), || advance_reposition_step_807700f0(this, buffer.as_ptr() as usize)) != 0 {
                        let object = abi_call2!(
                            D_BASE_SEARCH_BASE_BY_PROF_NAME,
                            abi_call1!(D_WM_LIB_GET_WORLD_BOSS_PROF_ID, platform::read_u8(0x8042_A24D) as u32)
                                & 0xFFFF,
                            0
                        ) as usize;
                        Rec8076ef80Object::at(object).set_unk_ac(body.pos().x().to_bits());
                        Rec8076ef80Object::at(object).set_unk_b0(body.pos().y().to_bits());
                        Rec8076ef80Object::at(object).set_unk_b4(body.pos().z().to_bits());
                        demo.set_unk_139(1);
                    }
                }
            }

            if koopa_ship.unk_3c8() == 0 {
                let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
                abi_call2!(D_WM_LIB_PROJECT_SCREEN_POS, probe.as_mut_ptr() as u32, body.pos().addr);
                abi_call1!(0x800F_9D30, probe.as_mut_ptr() as u32);
                let axis = koopa_ship.unk_3d4();
                let mut armed = false;
                if axis == 0 {
                    armed = probe[0] > platform::read_f32(crate::platform::rel(0x807C_F2A4));
                } else if axis == 1 {
                    armed = probe[1] > platform::read_f32(crate::platform::rel(0x807C_F2A4));
                }
                if armed {
                    let first = koopa_ship.unk_1e4();
                    if first != 0 {
                        koopa_ship.set_unk_3bc(Rec8076ef80First::at(first as usize).unk_ac());
                        koopa_ship.set_unk_3c0(Rec8076ef80First::at(first as usize).unk_b0());
                        koopa_ship.set_unk_3c4(Rec8076ef80First::at(first as usize).unk_b4());
                    } else {
                        let second = koopa_ship.unk_1e8();
                        if second != 0 {
                            koopa_ship.set_unk_3bc(Rec8076ef80Second::at(second as usize).unk_ac());
                            koopa_ship.set_unk_3c0(Rec8076ef80Second::at(second as usize).unk_b0());
                            koopa_ship.set_unk_3c4(Rec8076ef80Second::at(second as usize).unk_b4());
                        }
                    }
                    wm_camera.set_unk_604((2) as i32);
                    wm_camera.set_unk_5f4(((this + 0x3BC) as u32) as i32);
                    wm_camera.set_unk_5f0((platform::read_u32(this)) as i32);
                    wm_camera.set_unk_624(0);
                    wm_camera.set_unk_608((0) as i32);
                    koopa_ship.set_unk_3c8(1);
                }
            }

            if check_route_manager_past_third_state_8076fe40() != 0 {
                return;
            }
            let dx = koopa_ship.unk_384() - body.pos().x();
            let dz = koopa_ship.unk_38c() - body.pos().z();
            // unknown: 0x802BE470 is the vector length used by query_actor_node_position_8076fef0.
            let distance = call_f32_u32x2_f32(MATH_FLOAT_SQRT, dx * dx + dz * dz, 0, 0);
            if distance < platform::read_f32(crate::platform::rel(0x807C_F2EC)) {
                let object = abi_call2!(
                    D_BASE_SEARCH_BASE_BY_PROF_NAME,
                    abi_call1!(D_WM_LIB_GET_WORLD_BOSS_PROF_ID, platform::read_u8(0x8042_A24D) as u32) & 0xFFFF,
                    0
                ) as usize;
                Rec8076ef80Object::at(object).set_unk_ac(body.pos().x().to_bits());
                Rec8076ef80Object::at(object).set_unk_b0(body.pos().y().to_bits());
                Rec8076ef80Object::at(object).set_unk_b4(body.pos().z().to_bits());
                demo.set_unk_139(1);
            }
        }
        0x2B => match koopa_ship.unk_398() {
            0 => {
                if check_route_manager_past_third_state_8076fe40() == 0 {
                    abi_call5!(
                        S_LIB_ADD_CALC_ANGLE,
                        this + 0x102,
                        koopa_ship.unk_392() as i16 as i32,
                        0x0F,
                        0x800,
                        0x80
                    );
                    body.move_angle().set_y((body.angle().y()) as i16);
                    if (body.angle().y() as u16) == koopa_ship.unk_392() {
                        koopa_ship.set_unk_398(1);
                    }
                } else {
                    koopa_ship.set_unk_398(1);
                }
            }
            1 => {
                if check_route_manager_past_third_state_8076fe40() == 0 {
                    platform::call1(D_BASE_ACTOR_CALC_SPEED, this as u32);
                    abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
                    let _ = call_f32x4_u32(
                        S_LIB_ADD_CALC,
                        platform::read_f32(crate::platform::rel(0x807C_F2F0)),
                        platform::read_f32(crate::platform::rel(0x807C_F2F4)),
                        platform::read_f32(crate::platform::rel(0x807C_F2F8)),
                        platform::read_f32(crate::platform::rel(0x807C_F2FC)),
                        (this + 0x10C) as u32,
                    );
                    let _ = call_f32x4_u32(
                        S_LIB_ADD_CALC,
                        platform::read_f32(crate::platform::rel(0x807C_F300)),
                        platform::read_f32(crate::platform::rel(0x807C_F2F4)),
                        platform::read_f32(crate::platform::rel(0x807C_F304)),
                        platform::read_f32(crate::platform::rel(0x807C_F308)),
                        (this + 0xEC) as u32,
                    );
                    let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
                    abi_call2!(D_WM_LIB_PROJECT_SCREEN_POS, probe.as_mut_ptr() as u32, body.pos().addr);
                    let counter = platform::read_u16(
                        platform::read_u32(0x8042_A480) as usize + 4,
                    );
                    let limit = platform::read_f32(crate::platform::rel(0x807C_F2A0))
                        // observed: `lhz` / the double 2^52 at 0x807C_F310 / `fsubs`:
                        // the unsigned counter as f32.
                        + counter as f32;
                    let passed = probe[0] > limit
                        || probe[1] < platform::read_f32(crate::platform::rel(0x807C_F2C0));
                    if passed {
                        wm_camera.set_unk_604((7) as i32);
                        wm_camera.set_unk_5f4(((this + 0x3A4) as u32) as i32);
                        wm_camera.set_unk_5f0((0) as i32);
                        wm_camera.set_unk_624(0);
                        wm_camera.set_unk_608((0) as i32);
                        koopa_ship.set_unk_398(2);
                    }
                } else {
                    let mut buffer = crate::platform::GuestLocal::new( [0u32; 3]);
                    // observed: 0x8076FF10 forwards its r3 to 0x801006C0.
                    crate::platform::in_frame(crate::platform::rel(0x8076_FF10u32), || resolve_ship_route_entry_8076ff10(buffer.as_mut_ptr() as u32));
                    // observed: `addi r4,r1,20` (the buffer) for 0x807700F0.
                    if crate::platform::in_frame(crate::platform::rel(0x8077_00F0u32), || advance_reposition_step_807700f0(this, buffer.as_ptr() as usize)) != 0 {
                        wm_camera.set_unk_604((7) as i32);
                        wm_camera.set_unk_5f4(((this + 0x3A4) as u32) as i32);
                        wm_camera.set_unk_5f0((0) as i32);
                        wm_camera.set_unk_624(0);
                        wm_camera.set_unk_608((0) as i32);
                        koopa_ship.set_unk_398(2);
                    }
                }
            }
            2 => {
                body.set_draw_enabled(false);
                // inferred: 0x8076E660(kind) is the spawn-by-type factory; kind 3
                // is the seven-player-mode ride, kind 1 the two-player one.
                let spawned = if platform::read_u8(0x8042_A24D) == 7 {
                    abi_call1!(crate::platform::rel(0x8076_E660), 3)
                } else {
                    abi_call1!(crate::platform::rel(0x8076_E660), 1)
                } as usize;
                if spawned != 0 {
                    RecRunBoardingStateTableSpawned::at(spawned).set_unk_124(1);
                    platform::write_u32(crate::platform::rel(0x8083_27EC), (spawned + 0xAC) as u32);
                    platform::write_u16(crate::platform::rel(0x8083_27E8), platform::read_u16(crate::platform::rel(0x8083_27E8)) & 0xFFFE);
                }
                demo.set_unk_139(1);
            }
            _ => {}
        },
        0x2F => {
            if koopa_ship.unk_478() == 0x0C {
                actor_method0(this, 0x68);
            }
        }
        _ => demo.set_unk_139(1),
    }
}


/// Refreshes the ship actor's published position and its two-bit state flag.
///
/// # Original
/// - Ghidra: `FUN_80770c50` at `0x80770c50` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770c50_FUN_80770c50.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` supplies the owner.
///
/// # Arguments
/// * `owner` - the ship actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three words at the pointer `0x808327EC` into
/// `0x808327F0..0x808327F8`, then, when the owner's `+0x124` byte is set,
/// selects the `0x17` state for kind `1` and the `0x25` state for kinds `3`/`4`
/// (through `0x807995A0`/`0x807995C0`), adds bit `1` of `0x808327E8` when
/// `test_player_near_carrier_80770d90` reports the actor in range, and always clears it first.
///
/// # Safety
/// The owner and `0x8042A1A0` must be live actors.
///
/// # Confidence
/// medium - the bit masks, kinds and state ids are literal; the meaning of the
/// `+0x18C` byte and of the two state queries is `// inferred:` from the pair
/// `0x17`/`0x25`.
pub unsafe fn refresh_ship_published_state_80770c50(owner: usize) {
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(player);

    let source = platform::read_u32(crate::platform::rel(0x8083_27EC)) as usize;
    let source_obj = Obj808327EC::at(source);
    if source != 0 {
        platform::write_u32(crate::platform::rel(0x8083_27F0), platform::read_u32(source));
        platform::write_u32(crate::platform::rel(0x8083_27F4), source_obj.unk_4());
        platform::write_u32(crate::platform::rel(0x8083_27F8), source_obj.unk_8());
    }

    let mut flags = platform::read_u16(crate::platform::rel(0x8083_27E8));
    if Rec80770c50Owner::at(owner).unk_124() != 0 {
        let mut in_range = false;
        let kind = Rec80770c50Owner::at(owner).unk_4() & 0xF;
        if kind < 3 || kind > 4 {
            if kind == 1 {
                let state = abi_call1!(crate::platform::rel(0x8079_95A0), player);
                if state == 0x17
                    || (wm_player.unk_18c() != 0
                        && abi_call1!(crate::platform::rel(0x8079_95C0), player) == 0x17)
                {
                    in_range = crate::platform::in_frame(crate::platform::rel(0x8077_0D90u32), || test_player_near_carrier_80770d90(owner)) != 0;
                }
            }
        } else {
            let state = abi_call1!(crate::platform::rel(0x8079_95A0), player);
            if state == 0x25
                || (wm_player.unk_18c() != 0
                    && abi_call1!(crate::platform::rel(0x8079_95C0), player) == 0x25)
            {
                in_range = crate::platform::in_frame(crate::platform::rel(0x8077_0D90u32), || test_player_near_carrier_80770d90(owner)) != 0;
            }
        }

        flags &= 0xFFFD;
        if in_range {
            flags |= 2;
        }
    }
    platform::write_u16(crate::platform::rel(0x8083_27E8), flags);
}

/// Tests whether the current actor is close to its rider's carrier.
///
/// # Original
/// - Ghidra: `FUN_80770d90` at `0x80770d90` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770d90_FUN_80770d90.c`
///
/// # Arguments
/// * `actor` - the current ship actor; kind word `+4` and position
///   `+0xAC..+0xB4`.
///
/// # Returns
/// `1` when `0x802BE470` reports a length below `0x807CF34C`, else `0`.
///
/// # Side effects
/// Reads the camera player at `0x8042A1A0`; for kind `1` it reads the carrier
/// spawned by `0x80162D50(0x272, 0)` instead of the actor's own position.
///
/// # Safety
/// The player and the carrier must be live; `0x801C1650` must leave a readable
/// vector at the first pointer.
///
/// # Confidence
/// medium - the guard, both position sources and the compare are literal;
/// `0x801C1650`/`0x802BE470` remain address-only calls.
pub unsafe fn test_player_near_carrier_80770d90(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(player);

    let mut other = crate::platform::GuestLocal::new( [0u32; 3]);
    other[0] = demo.unk_ac().to_bits();
    other[1] = platform::read_u32(crate::platform::rel(0x807C_F2A4));
    other[2] = demo.unk_b4().to_bits();

    let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
    if (fbase.params() & 0xF) == 1 {
        let carrier = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x272, 0) as usize;
    let carrier_obj = ActorProf272::at(carrier);
        if carrier == 0 {
            return 0;
        }
        probe[0] = carrier_obj.unk_ac();
        probe[2] = carrier_obj.unk_b4().to_bits();
    } else {
        probe[0] = body.pos().x().to_bits();
        probe[2] = body.pos().z().to_bits();
    }
    probe[1] = platform::read_u32(crate::platform::rel(0x807C_F2A4));

    // observed: `0x801C1650(sp+0x14 (the player's), sp+0x08)` returns the
    // squared distance in f1, and 0x802BE470 (a square root) takes it from f1.
    let squared = call_u32x2_f32(0x801C_1650, other.as_ptr() as u32, probe.as_mut_ptr() as u32);
    let distance = f32_of_f32(0x802B_E470, squared);
    (distance < platform::read_f32(crate::platform::rel(0x807C_F34C))) as u32
}

/// Publishes this actor as the current ship ride and arms the world-map effect.
///
/// # Original
/// - Ghidra: `FUN_80770be0` at `0x80770BE0` (112 bytes); its export ends in
///   `halt_baddata()`, which is Ghidra truncating the tail `b 0x80105440`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80770be0_FUN_80770be0.c`
/// - Raw words: `sth r0,0x18(r4)` with `r4 = 0x808327D0` (so `0x808327E8`),
///   `lwz r0,0x4(r3)` + `rlwinm. r0,r0,0,28,31`, `beq` / `cmpi 2` + `bne`
///   arming the halfword to `1`, `addi r9,r3,0xac` stored at `0x1c(r4)`
///   (`0x808327EC`), three `lfs`/`stfs` copies into `0x808327F0..0x808327F8`,
///   then `b 0x80105440` with `r3 = *(0x8042A27C)`, `r4 = 0x24`, `r5 = 0x808327E8`,
///   `r6 = 0x808327F0`, `r7 = 1`, `r8 = 1`.
///
/// # Arguments
/// * `this` - the ride actor; kind nibble at `+0x4`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing (the tail call's result is discarded by the caller).
///
/// # Side effects
/// Writes `0x8083_27E8` (u16), `0x8083_27EC` (pointer to the actor's position)
/// and `0x8083_27F0..0x8083_27F8` (three floats), then tail-calls
/// `0x80105440(sound, 0x24, 0x808327E8, 0x808327F0, 1, 1)`.
///
/// # Safety
/// `this` must be a live ride actor and the sound manager at `0x8042A27C` must
/// be initialised; the globals stay live for [`refresh_ship_published_state_80770c50`] to consume.
///
/// # Confidence
/// high - the `rlwinm.` + `beq`/`cmpi`/`bne` fold to "kind is 0 or 2", all three
/// store groups and the six tail-call registers are read from the raw words.
/// `// unknown:` the `0x24` effect id; `0x80105440` is the same six-argument
/// effect spawner used at `0x8077...` (`abi_call6!`).
pub unsafe fn start_ship_loop_sound_80770be0(this: usize) {
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    platform::write_u16(crate::platform::rel(0x8083_27E8), 0);
    let kind = fbase.params() & 0xF;
    if kind == 0 || kind == 2 {
        platform::write_u16(crate::platform::rel(0x8083_27E8), 1);
    }

    platform::write_u32(crate::platform::rel(0x8083_27EC), body.pos().addr);
    platform::write_f32(crate::platform::rel(0x8083_27F0), body.pos().x());
    platform::write_f32(crate::platform::rel(0x8083_27F4), body.pos().y());
    platform::write_f32(crate::platform::rel(0x8083_27F8), body.pos().z());

    abi_call6!(
        D_WM_SE_MANAGER_PLAY_SOUND_80105440,
        platform::read_u32(0x8042_A27C),
        0x24u32,
        crate::platform::rel(0x8083_27E8u32),
        crate::platform::rel(0x8083_27F0u32),
        1u32,
        1u32
    );
}


/// Scans the actor registry for the first entry of one 4-bit kind.
///
/// # Original
/// - Ghidra: `FUN_8076e660` at `0x8076E660` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076e660_FUN_8076e660.c`
/// - Raw words: `li r3,0x284` + `li r4,0` before the first call,
///   `mr r4,r3` after each `bl 0x80162D50`, `lwz r0,0x4(r3)`,
///   `rlwinm r0,r0,0,28,31` (the `& 0xF`), `cmp cr0,r31,r0` + `bc 4,2` looping
///   with `r4` holding the previous result, `mr r3,r4` at the exit.
///
/// # Arguments
/// * `kind` - the 4-bit kind to match against `(record + 4) & 0xF`.
///
/// # Returns
/// The matching record pointer, or `0` when the list is exhausted.
///
/// # Side effects
/// Walks the `0x284`-pool list through `0x8016_2D50(size, previous)`.
///
/// # Safety
/// The registry must be initialised; every returned record must be readable.
///
/// # Confidence
/// high - the pool id `0x284`, the `& 0xF` mask and the carry of the previous
/// record into `r4` are literal. The existing [`refresh_ship_published_state_80770c50`] doc already calls
/// this the spawn-by-type factory.
pub unsafe fn find_registry_actor_by_kind_8076e660(kind: u32) -> u32 {
    let mut previous = 0u32;
    loop {
        let found = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, previous);
        if found == 0 {
            return 0;
        }
        previous = found;
        if (Rec8076e660Found::at(found as usize).unk_4() & 0xF) == kind {
            return found;
        }
    }
}
