//! daManta_c: the manjirou lift, a platform that carries players on two wheels.
//! Its per-state functions are executeState_Fly_Rise (da_manta_execute_state_fly_rise), executeState_Fly_Wait (da_manta_execute_state_fly_wait) and executeState_Fly_Fall (da_manta_execute_state_fly_fall), entered through da_manta_initialize_state_fly_rise.
//! Construction runs da_manta_c_class_init_806efef0 (vtables, model tables, wheel records); the placement callback da_manta_create_806f0140 then loads the BRRES through manta_load_manjirou_and_bind_parts_806f03e0.
//! Per frame, manta_tick_timers_and_latch_wheel_players_806f0db0 handles the player contact timers, manta_compute_node_offsets_and_spreads_806f0f20 projects the panes, and manta_compute_four_angle_x_deltas_from_history_806f1170 turns wheel travel into yaw deltas.
//! Start reading at da_manta_c_class_init_806efef0 and da_manta_create_806f0140.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl807CC0A8};
use crate::game::layouts::{PlayerSlotRec};
use crate::game::layouts::{DBase};
use crate::game::layouts::{DActor, DBaseActor, DaManta, WheelNode, WheelRecord};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{MDL_SET_ANM, PSMTX_TRANS, ANM_CHR_BLEND_ATTACH};
use crate::game::bases::*;
use crate::platform::rel;


/// Runs the lift's rise state: while rising it adds the per-frame velocity to the speed, steps the
/// physics and counts the frame budget down; when the budget runs out it clears the button and
/// switches to the hold state. In the hold state it steps the physics and posts the drop event when
/// the lift crosses floor height.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1340` at `0x806F1340` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1340_FUN_806f1340.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; state `+0x360`, position `+0xE8`,
///   velocity `+0x6F4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Accumulates the position, calls the physics steps `0x8006CD40`/`0x8006CDE0`,
/// zeroes 12 bytes at `+0x100` and may post the drop event.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// high - the two cases, the velocity adds, the timer and the closing compare
/// are literal; `0x807CC088` is `0.0f` in the image.
pub unsafe fn da_manta_execute_state_fly_rise(actor: usize) {
    let manta = DaManta::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    abi_call3!(0x8015_F4F0, body.angle().addr as usize, 0, 10);
    match act.action_state() as i32 {
        1 => {
            body.speed().set_x(body.speed().x() + manta.vel_x());
            body.speed().set_y(body.speed().y() + manta.vel_y());
            body.speed().set_z(body.speed().z() + manta.vel_z());
            abi_call1!(0x8006_CD40, actor);
            let timer = (manta.frame_budget() as i32) - 1;
            manta.set_frame_budget(timer as u32);
            if timer < 1 {
                manta.set_button(0);
                act.set_action_state(2);
            }
        }
        2 => {
            let before = body.speed().y() as f64;
            abi_call1!(0x8006_CDE0, actor);
            abi_call1!(0x8006_CD40, actor);
            // observed: 0x807CC088 is 0.0f - this is a height zero-crossing test.
            let floor = platform::read_f32(rel(0x807C_C088)) as f64;
            if floor < before && (body.speed().y() as f64) <= floor {
                vmethod1(manta.unk_394_addr() as usize, 0x18, rel(0x8082_E8F0));
            }
        }
        _ => {}
    }
}

/// Runs the lift's wait state: it steps the physics, clears the lift's position block and counts
/// the exit timer down, posting the exit event when the timer reaches zero.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1480` at `0x806F1480` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1480_FUN_806f1480.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; timer `+0x72C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD90`, `0x8006CD40`, zeroes 12 bytes at `+0x100`, decrements
/// `+0x72C` and posts event `0x8082E930` when it reaches zero.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// medium - all three calls and the timer are literal; Ghidra prints
/// `0x8006CD90` without arguments, but the instruction stream leaves the object
/// pointer in `r3`, so `actor` is passed through.
pub unsafe fn da_manta_execute_state_fly_wait(actor: usize) {
    let manta = DaManta::at(actor);
    let body = DBaseActor::at(actor);
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, body.angle().addr as usize, 0, 0xC);
    let timer = manta.exit_timer() - 1;
    manta.set_exit_timer(timer);
    if timer < 1 {
        vmethod1(manta.unk_394_addr() as usize, 0x18, rel(0x8082_E930));
    }
}

/// Runs the lift's fall state: it steps the physics and counts the blink timer down, and once the
/// timer is zero it fills the contact bytes with a value chosen by facing.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1560` at `0x806F1560` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1560_FUN_806f1560.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; variant byte `+0x348`, blink counter
///   `+0x964`, contact bytes `+0x952`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the physics, zeroes 12 bytes at `+0x100`, counts `+0x964` down and,
/// once it is zero, fills the eight contact bytes at `+0x952` with `0xD0` (or
/// `0x30` for the other variant).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the calls, the counter and the two fill values are literal; Ghidra
/// prints the fill byte as `2000`/`0xFFFFF830`, but the `addi` constants are
/// `+2000`/`-2000` and `memset` uses their low byte.
pub unsafe fn da_manta_execute_state_fly_fall(actor: usize) {
    let manta = DaManta::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, body.angle().addr as usize, 0x1500, 0xC);
    let blink = manta.blink_timer();
    if blink != 0 {
        manta.set_blink_timer(blink - 1);
    }
    if manta.blink_timer() == 0 {
        // observed: 0x8015F4F0 is memset; only the low byte of the value counts.
        let fill = if act.facing() != 0 {
            0xFFFF_F830u32
        } else {
            2000u32
        };
        abi_call3!(0x8015_F4F0, manta.unk_952_addr() as usize, fill, 8);
    }
}

/// Resets the lift for a fresh launch: it zeroes the speed, sets the frame budget and the two
/// per-frame rates from a six-entry table indexed by facing and variant, clears the button and
/// gravity, sets the default yaw, fills the yaw history and enters the rise state.
///
/// # Original
/// - Ghidra: `FUN_806f1210` at `0x806F_1210` (276 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1210_FUN_806f1210.c`
///
/// # Arguments
/// * `this` - live tilt actor; variant byte `+0x348`, selection word `+0x73C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets the frame budget `+0x728`
/// to `0x10`, stores the two per-frame rates `+0x6F4`/`+0x6F8` (the selected
/// `0.6`/`-0.6` and `0.88`/`0.95` entries each divided by `16.0`), clears
/// `+0x744`, stores `-0.002` at `+0x114`, the render flag `0xED00` at `+0x100`,
/// calls [`manta_fill_angle_x_history_806f1110`] and finally writes `1` at `+0x360`.
///
/// # Safety
/// `this` must be live; `+0x348` must be `0`/`1` and `+0x73C` must be `0`/`1`
/// (the original indexes the six-float stack table unchecked).
///
/// # Confidence
/// high - the two `lfsx` table reads, the `fdivs` by `16.0` (the
/// `0x43300000`/`0x80000010` pair minus `0x807C_C0C0`), the six float stores
/// and the final `+0x360 = 1` are literal. The stack table is
/// `[0.6, -0.6, 0.88, 0.95, 1.02, 1.02]` (the export's `local_38[4]` plus the
/// two `local_28`/`local_24` slots).
pub unsafe fn da_manta_initialize_state_fly_rise(this: usize) {
    let manta = DaManta::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // The two lfsx instructions use separate frame bases.
    let horizontal = crate::platform::GuestLocal::at_frame(8, [0.6f32, -0.6]);
    let selection = act.facing() as u32;
    let x = platform::read_f32((horizontal.as_ptr() as u32).wrapping_add(selection << 2) as usize);
    let vertical = crate::platform::GuestLocal::at_frame(0x10, [0.88f32, 0.95, 1.02, 1.02]);
    let variant = manta.variant() as u32;
    let y = platform::read_f32((vertical.as_ptr() as u32).wrapping_add(variant << 2) as usize);
    let zero = platform::read_f32(rel(0x807C_C088));

    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    manta.set_frame_budget(0x10);
    manta.set_vel_x(x / 16.0);
    manta.set_vel_z(zero);
    manta.set_vel_y(y / 16.0);
    manta.set_button(0);
    body.set_accel(zero);
    body.set_gravity(-0.002);
    body.angle().set_x((0xED00 as u16) as i16);

    manta_fill_angle_x_history_806f1110(this);

    act.set_action_state(1);
}


/// Allocates and constructs the manjirou lift object: it installs the vtables, sets up the model
/// and animation tables and the two wheel records, and clears the player timers.
///
/// # Original
/// `FUN_806EFEF0`, `0x806EFEF0`, 356 bytes,
/// `work/ghidra/rel-d_basesNP/export/806efef0_FUN_806efef0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x968` bytes and initialises the tables at `+0x430`, `+0x610`
/// and `+0x700`, the animation blocks at `+0x4A0`/`+0x4C8` and the motion
/// object at `+0x4F4`.
///
/// # Safety
/// The heap, the shared base constructor `0x80066FC0` and the callback-table
/// builder `0x802DC9A0` must be ready.
///
/// # Confidence
/// high - allocation size, vtables and table geometries are explicit.
pub unsafe fn da_manta_c_class_init_806efef0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x968) as usize;
    let manta = DaManta::at(actor);
    let fbase = DBase::at(actor);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        fbase.set_unk_60(rel(0x807F_ED90));
        abi_call1!(0x8006_9020, manta.unk_3d0_addr() as usize);
        manta.set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, manta.unk_3f0_addr() as usize);
        // unknown: 0x802DC9A0 builds callback tables (stride / count).
        abi_call5!(
            0x802D_C9A0,
            manta.unk_430_addr() as usize,
            rel(0x806F_0060u32),
            rel(0x8064_B270u32),
            0x38,
            2
        );
        platform::write_u32(manta.unk_4a0_addr() as usize, 0x8032_95D8);
        manta.set_unk_4a4(0);
        manta.set_unk_4a8(0);
        abi_call1!(0x8016_A5E0, actor + 0x4AC);
        platform::write_u32(manta.unk_4a0_addr() as usize, rel(0x807F_EF40));
        platform::write_u32(manta.unk_4c8_addr() as usize, 0x8032_95D8);
        manta.set_unk_4cc(0);
        manta.set_unk_4d0(0);
        abi_call1!(0x8016_A5E0, actor + 0x4D4);
        platform::write_u32(manta.unk_4c8_addr() as usize, 0x8032_9578);
        manta.set_unk_4f0(0);
        abi_call1!(0x802D_7AA0, actor + 0x4F4);
        manta.set_unk_4f4(rel(0x807E_2740));
        manta.set_unk_608(rel(0x807F_EE70));
        manta.set_self_ref(actor as u32);
        abi_call5!(
            0x802D_C9A0,
            manta.wheels_addr() as usize,
            0x800D_B450,
            rel(0x8069_48F0u32),
            0x5C,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0x700,
            rel(0x8064_D780u32),
            rel(0x8060_1D10u32),
            8,
            3
        );
        manta.set_unk_957(0);
        manta.set_unk_958(0);
        manta.set_unk_959(0);
        manta.set_angle_delta_0(0);
        manta.set_angle_delta_1(0);
        manta.set_angle_delta_2(0);
        manta.set_angle_delta_3(0);
    }
    actor
}

/// Runs the placement callback: it sizes the transform block, reads the spawn flags into the spawn
/// index and variant, and either places the lift (setting its transform, model and motion records
/// and posting the state change) or takes the already-placed branch.
///
/// # Original
/// `FUN_806F0140`, `0x806F0140`, 660 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f0140_FUN_806f0140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r30,r3` right after it is the actor, and the epilogue `bl` was
///   being passed `started`, which is simply the routine's `r3` return.
///
/// # Arguments
/// - `actor`: the `manjirou` object, incoming `r3`.
///
/// # Returns
/// `1` when the placement branch ran, `0` when the already-placed branch ran.
///
/// # Side effects
/// Writes the actor transform (`+0xAC..+0x114`, `+0x318..+0x348`), the motion
/// records at `+0x610`/`+0x66C`, and posts the state change at the end.
///
/// # Safety
/// `actor` must be a live object built by [`da_manta_c_class_init_806efef0`]; the player table at
/// `0x8042A1C8` and the actor pointer at `0x80429E98` must be initialised.
///
/// # Confidence
/// medium - the control flow and stores are explicit, but the meaning of the
/// `0x807CC0xx` constants is unknown.
pub unsafe fn da_manta_create_806f0140(actor: usize) -> u32 {
    let manta = DaManta::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let scale = platform::read_f32(rel(0x807C_C088));
    body.pos().set_z(f32::from_bits(platform::read_u32(rel(0x807C_C078))));
    call_f32x6_u32(
        0x800D_80B0,
        platform::read_f32(rel(0x807C_C07C)),
        platform::read_f32(rel(0x807C_C080)),
        platform::read_f32(rel(0x807C_C084)),
        scale,
        scale,
        platform::read_f32(rel(0x807C_C08C)),
        (actor + 0x6C8) as u32,
    );
    // observed: nine-argument render-state initialiser (0x40-byte records).
    call_u32x9(
        0x800D_F860,
        manta.unk_6e0_addr(),
        0x40,
        0x20,
        2,
        0x800,
        0,
        0,
        8,
        0x80,
    );
    let flags = platform::read_u32(actor + 4);
    let variant = platform::read_i32(rel(0x807C_C068) + ((flags >> 8) & 0xC) as usize);
    manta.set_spawn_index(flags & 0xF);
    manta.set_unk_734(variant as u32);
    if variant == -1 {
        manta.set_spawn_index(0);
    }
    manta.set_unk_734(1);

    let started;
    if (manta.spawn_index() as i32) < 1 || (flags & 0x8000_0000) != 0 {
        abi_call1!(rel(0x806F_03E0), actor);
        abi_call2!(0x8016_A000, manta.unk_3f0_addr() as usize, actor + 0x608);

        let secondary = platform::read_u32(rel(0x807C_C094));
        let extent = platform::read_f32(rel(0x807C_C090));
        let size = platform::read_f32(rel(0x807C_C088));
        let spawn = platform::read_u32(rel(0x807C_C004));
        // observed 0x806F026C: `lfs f6,0x10(r6)` -> 0x807CC000 (-0.002f), the
        // value stored at +0x114.
        let zero = platform::read_u32(rel(0x807C_C000));
        let plane = platform::read_u32(0x8042_BB0C);
        let plane_offset = platform::read_f32(rel(0x807C_C090)) + platform::read_f32(0x8042_BB08);
        let angle = platform::read_u16(rel(0x807C_C064) + ((flags >> 7) & 2) as usize);

        body.scale().set_x(f32::from_bits(spawn));
        // observed 0x806F0270..0x806F0278: stfs f5 (1.0, 0x807CC004)
        // lands in all three of +0xDC/+0xE0/+0xE4; -0.002 (0x807CC000) is the
        // +0x114 store.
        body.scale().set_y(f32::from_bits(spawn));
        body.scale().set_z(f32::from_bits(spawn));
        // observed: 800 decimal is the C's `+ 800`, i.e. `+0x320`.
        act.visible_offset().set_x(size);
        act.visible_offset().set_y(size);
        act.visible_size().set_x(extent);
        act.visible_size().set_y(extent);
        act.set_unk_338(f32::from_bits(plane));
        act.set_unk_33c(f32::from_bits(plane));
        act.set_unk_340(plane_offset);
        act.set_unk_344(plane_offset);
        act.set_facing(((flags >> 8) & 1) as u8);
        body.angle().set_y(angle as i16);
        body.speed_target().set_y(f32::from_bits(secondary));
        body.set_gravity(f32::from_bits(zero));

        // observed: `local_2c`/`local_24` are dead stack copies of the plane
        // values; they have no Rust-visible effect.
        let mut player = platform::read_u32(0x8042_9E98)
            + platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as u32 * 0x3B0;
        if (PlayerSlotRec::at(player as usize).unk_2c() as i32) == 0 {
            player = 0;
        }

        // observed: 0x8008E410 writes a two-float probe into this 16-byte
        // stack block; the C reads the words at offsets +4 and +12.
        let mut probe = GuestLocal::new([0u32; 4]);
        abi_call3!(
            0x8008_E410,
            player,
            act.unk_349(),
            probe.as_mut_ptr() as u32
        );
        let probe_a = f32::from_bits(probe[1]);
        let probe_b = f32::from_bits(probe[3]);
        body.pos().set_y((probe_a - probe_b) - platform::read_f32(rel(0x807C_C098)));
        manta.set_variant(((flags >> 4) & 3) as i32);

        let mut motion = manta.wheels_addr() as usize;
        loop {
            let unit = platform::read_f32(rel(0x807C_C088));
            call_f32x4_u32x2(0x800D_B530, unit, unit, unit, unit, motion as u32, actor as u32);
            WheelRecord::at(motion).set_phase_count(10);
            WheelRecord::at(motion).set_armed(1);
            WheelRecord::at(motion).set_limit(0x8000);
            abi_call1!(0x800D_AE80, motion);
            motion += 0x5C;
            if motion >= actor + 0x6C8 {
                break;
            }
        }

        if (manta.spawn_index() as i32) < 1 {
            vmethod1(manta.unk_394_addr() as usize, 0x18, rel(0x8082_E8B0));
        } else {
            vmethod1(manta.unk_394_addr() as usize, 0x18, rel(0x8082_E970));
        }
        abi_call1!(rel(0x806F_0C10), actor);
        started = 1u32;
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
        started = 0u32;
    }
    started
}

/// Loads the manjirou BRRES file and binds its model, the ridden and glass parts, and the animation
/// assembly to the lift.
///
/// # Original
/// `FUN_806F03E0`, `0x806F03E0`, 676 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f03e0_FUN_806f03e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clips `+0x430`/`+0x468`, assembly `+0x4A0`, glass `+0x4C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds the model, both `ridden` clips, the assembly and the
/// glass parts, and calls the rider sub-object's virtual slots `+0x34`/`+0x50`
/// with the model pointer.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every string, offset and call is explicit.
pub unsafe fn manta_load_manjirou_and_bind_parts_806f03e0(actor: usize) {
    let manta = DaManta::at(actor);
    abi_call5!(
        0x8006_90C0,
        manta.unk_3d0_addr() as usize,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        rel(0x807F_ED58u32),
        rel(0x807F_ED44u32)
    );
    manta.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, rel(0x807F_ED58u32));
    let mut model_binding = GuestLocal::new([model]);
    abi_call6!(
        0x8016_9D90,
        manta.unk_3f0_addr() as usize,
        model_binding.as_mut_ptr() as u32,
        manta.unk_3d0_addr() as usize,
        0x224,
        1,
        0
    );
    // observed: this loader finalises with 0x80064BD0, not 0x80064BF0.
    abi_call1!(0x8006_4BD0, manta.unk_3f0_addr() as usize);

    let ridden = abi_call2!(0x8023_A0B0, actor + 0x3EC, rel(0x807F_ED64u32));
    let mut ridden_model = GuestLocal::new([model]);
    let mut ridden_clip = GuestLocal::new([ridden]);
    abi_call5!(
        0x8016_50D0,
        manta.unk_430_addr() as usize,
        ridden_model.as_mut_ptr() as u32,
        ridden_clip.as_mut_ptr() as u32,
        manta.unk_3d0_addr() as usize,
        0
    );
    let mut ridden_slot = GuestLocal::new([ridden]);
    abi_call4!(
        0x8016_51F0,
        manta.unk_430_addr() as usize,
        manta.unk_3f0_addr() as usize,
        ridden_slot.as_mut_ptr() as u32,
        0
    );

    // observed: the array element at +0x434 is the animated sub-object.
    let rider = manta.unk_434() as usize;
    vmethod0(rider, 0x34);
    let rider_vtable = platform::read_u32(rider) as usize;
    let rider_set = platform::read_u32(rider_vtable + 0x50) as usize;
    let mut rider_model = GuestLocal::new([model]);
    platform::call4(
        rider_set,
        rider as u32,
        rider_model.as_mut_ptr() as u32,
        0,
        1,
    );

    let ridden_second = abi_call2!(0x8023_A0B0, actor + 0x3EC, rel(0x807F_ED6Cu32));
    let mut ridden2_model = GuestLocal::new([model]);
    let mut ridden2_clip = GuestLocal::new([ridden_second]);
    abi_call5!(
        0x8016_50D0,
        manta.unk_468_addr() as usize,
        ridden2_model.as_mut_ptr() as u32,
        ridden2_clip.as_mut_ptr() as u32,
        manta.unk_3d0_addr() as usize,
        0
    );
    let mut ridden2_slot = GuestLocal::new([ridden_second]);
    abi_call4!(
        0x8016_51F0,
        manta.unk_468_addr() as usize,
        manta.unk_3f0_addr() as usize,
        ridden2_slot.as_mut_ptr() as u32,
        1
    );
    let rider2 = manta.unk_46c() as usize;
    vmethod0(rider2, 0x34);

    let mut assembly_model = GuestLocal::new([model]);
    abi_call5!(
        0x8016_5520,
        manta.unk_4a0_addr() as usize,
        assembly_model.as_mut_ptr() as u32,
        2,
        manta.unk_3d0_addr() as usize,
        0
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(rel(0x807C_C09C)),
        manta.unk_4a0_addr(),
        0,
        manta.unk_430_addr(),
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(rel(0x807C_C09C)),
        manta.unk_4a0_addr(),
        1,
        manta.unk_468_addr(),
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(rel(0x807C_C084)),
        manta.unk_3f0_addr(),
        manta.unk_4a0_addr(),
    );

    let glass = abi_call2!(0x8023_A270, actor + 0x3EC, rel(0x807F_ED74u32));
    let mut glass_model = GuestLocal::new([model]);
    let mut glass_source = GuestLocal::new([glass]);
    abi_call6!(
        0x8016_7420,
        manta.unk_4c8_addr() as usize,
        glass_model.as_mut_ptr() as u32,
        glass_source.as_mut_ptr() as u32,
        manta.unk_3d0_addr() as usize,
        0,
        2
    );
    let mut glass_slot = GuestLocal::new([glass]);
    abi_call5!(
        0x8016_7800,
        manta.unk_4c8_addr() as usize,
        manta.unk_3f0_addr() as usize,
        glass_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(manta.unk_3f0_addr() as usize, 0x18, manta.unk_4c8_addr());

    let second_pane = abi_call2!(0x8023_A270, actor + 0x3EC, rel(0x807F_ED64u32));
    let mut second_slot = GuestLocal::new([second_pane]);
    abi_call5!(
        0x8016_7800,
        manta.unk_4c8_addr() as usize,
        manta.unk_3f0_addr() as usize,
        second_slot.as_mut_ptr() as u32,
        1,
        0
    );
    vmethod1(manta.unk_3f0_addr() as usize, 0x18, manta.unk_4c8_addr());

    abi_call1!(0x8006_90E0, manta.unk_3d0_addr() as usize);
}

/// Refreshes the lift's model transform: it packs the position and the three angles, updates the
/// transform and model setters and then runs the pane projection.
///
/// # Original
/// `FUN_806F0C10`, `0x806F0C10`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f0c10_FUN_806f0c10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `manjirou` object; model `+0x3F0`, transform `+0x7C`,
///   position `+0xAC..+0xB4`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform and model matrices and calls the model setters
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`.
///
/// # Safety
/// `actor` must be live and the model at `+0x3F0` attached.
///
/// # Confidence
/// medium - all stores are explicit, but the tail call `0x806F0F20` decodes to
/// `halt_baddata` and is kept address-only.
pub unsafe fn manta_update_model_matrix_and_node_offsets_806f0c10(actor: usize) {
    let manta = DaManta::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y() + manta.pivot_y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );

    let mut pitch = GuestLocal::new([angles[1]]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, pitch.as_mut_ptr() as u32);
    let mut yaw = GuestLocal::new([angles[0]]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, yaw.as_mut_ptr() as u32);
    let mut roll = GuestLocal::new([angles[2]]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, roll.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, manta.unk_3f0_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, manta.unk_3f0_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, manta.unk_3f0_addr() as usize, 0);

    // unknown: 0x806F0F20 is `halt_baddata` in the export.
    abi_call1!(rel(0x806F_0F20), actor);
}

/// Resets both wheel records of the lift and returns 1.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f0bc0` at `0x806F0BC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0bc0_FUN_806f0bc0.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; its records start at `+0x610`.
///
/// # Returns
/// Always `1`; the C returns a literal.
///
/// # Side effects
/// Calls `0x800DAED0` on `+0x610` and `+0x66C` (unknown: animation-record
/// release/reset, the same helper the constructor [`da_manta_create_806f0140`] uses to arm
/// the records).
///
/// # Safety
/// `actor` must be live and both records attached.
///
/// # Confidence
/// medium - the loop, the stride and the return are literal; only the callee's
/// role is inferred from the surrounding animation records.
pub unsafe fn da_manta_do_delete(actor: usize) -> u32 {
    let manta = DaManta::at(actor);
    let mut record = manta.wheels_addr() as usize;
    let mut index = 0u32;
    loop {
        abi_call1!(0x800D_AED0, record);
        index += 1;
        record += 0x5C;
        if index >= 2 {
            break;
        }
    }
    1
}

/// Feeds the two wheel records their target and anchor points through the two-point solver and then
/// calls each record's update slot.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f0d00` at `0x806F0D00` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0d00_FUN_806f0d00.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; deltas `+0x700..+0x714`, records
///   `+0x610`/`+0x66C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DB590` twice and virtual slot `+0xC` of both records.
///
/// # Safety
/// `actor` must be live and both records must have a valid vtable.
///
/// # Confidence
/// medium - the stack layout (two 8-byte point pairs per call) is read from the
/// instruction stream; the solver's meaning is `// unknown:`.
pub unsafe fn manta_feed_point_pairs_to_wheel_records_806f0d00(actor: usize) {
    let manta = DaManta::at(actor);
    // observed: the C copies +0x710/+0x714 and +0x708/+0x70C into two adjacent
    // stack pairs, so the callee receives two 2-float points.
    let mut front_target = GuestLocal::new([
        manta.front_target_x(),
        manta.front_target_y(),
    ]);
    let mut front_anchor = GuestLocal::new([
        manta.mid_x(),
        manta.mid_y(),
    ]);
    abi_call3!(
        0x800D_B590,
        manta.wheels_addr() as usize,
        front_target.as_mut_ptr() as u32,
        front_anchor.as_mut_ptr() as u32
    );
    vmethod0(manta.wheels_addr() as usize, 0xC);

    let mut rear_target = GuestLocal::new([
        manta.mid_x(),
        manta.mid_y(),
    ]);
    let mut rear_anchor = GuestLocal::new([
        manta.rear_anchor_x(),
        manta.rear_anchor_y(),
    ]);
    abi_call3!(
        0x800D_B590,
        manta.unk_66c_addr() as usize,
        rear_target.as_mut_ptr() as u32,
        rear_anchor.as_mut_ptr() as u32
    );
    vmethod0(manta.unk_66c_addr() as usize, 0xC);
}

/// Fills the whole yaw history with the current yaw.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1110` at `0x806F1110` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1110_FUN_806f1110.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; yaw at `+0x100`, history `+0x752`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the same `u16` angle to `0x100` halfwords, `+0x752..+0x952`.
///
/// # Safety
/// `actor` must be live; the history region must be part of the object.
///
/// # Confidence
/// high - the load, the loop bound and the store are literal.
pub unsafe fn manta_fill_angle_x_history_806f1110(actor: usize) {
    let body = DBaseActor::at(actor);
    let angle = body.angle().x() as u16;
    let mut slot = (actor as u32).wrapping_add(0x752);
    let end = (actor as u32).wrapping_add(DaManta::OFFSET_UNK_952 as u32);
    loop {
        platform::write_u16(slot as usize, angle);
        slot = slot.wrapping_add(2);
        if slot >= end {
            break;
        }
    }
}

/// Pushes the current yaw into the yaw history ring and returns the new index.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1140` at `0x806F1140` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1140_FUN_806f1140.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; yaw `+0x100`, ring index `+0x954`.
///
/// # Returns
/// The new index, `0..=255`.
///
/// # Side effects
/// Writes `+0x954` and one history slot.
///
/// # Safety
/// `actor` must be live and the history region allocated.
///
/// # Confidence
/// high - the mask, the store and the returned value are literal.
pub unsafe fn manta_push_angle_x_history_return_index_806f1140(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let index = DaManta::at(actor).history_index().wrapping_add(1) & 0xFF;
    DaManta::at(actor).set_history_index(index);
    DaManta::at(actor).set_arr_752(index as usize, (body.angle().x() as u16));
    index as u32
}

/// Turns the four wheel travel distances into yaw deltas by looking back through the yaw history,
/// and stores the four deltas.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1170` at `0x806F1170` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1170_FUN_806f1170.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; distances `+0x718`, history `+0x752`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pushes one history entry (through [`manta_push_angle_x_history_return_index_806f1140`]) and writes four `i16`
/// deltas at `+0x74A..+0x750`.
///
/// # Safety
/// `actor` must be live and the history region allocated.
///
/// # Confidence
/// medium - the division, the ring index and the four stores are literal; the
/// float-to-int helper identity is inferred from its call shape.
pub unsafe fn manta_compute_four_angle_x_deltas_from_history_806f1170(actor: usize) {
    let body = DBaseActor::at(actor);
    let pushed = manta_push_angle_x_history_return_index_806f1140(actor) as i32;
    // observed: 0x807CBFF0 is 0.6f - the wheel circumference factor.
    let scale = platform::read_f32(rel(0x807C_BFF0));
    let mut distance = actor + 0x718;
    let mut delta = actor + 0x74A;
    // observed: the C seeds the running angle from the current yaw word.
    let mut previous = body.angle().x() as i32;
    while delta < actor + 0x752 {
        let travel = platform::read_f32(distance) / scale;
        // unknown: 0x802DCC4C is the compiler's float-to-int helper.
        let steps = call_f32_i32(0x802D_CC4C, travel);
        distance += 4;
        // observed: the C masks the doubled byte offset with 0x1FE, i.e. the
        // index is taken modulo 256.
        let slot = (pushed - steps) & 0xFF;
        let angle = platform::read_u16(actor + 0x752 + slot as usize * 2) as i16 as i32;
        platform::write_u16(delta, angle.wrapping_sub(previous) as u16);
        previous = angle;
        delta += 2;
    }
}

/// Releases a resource owner when it is non-null, freeing it too when the count is positive, and
/// returns the owner.
///
/// # Original
/// - Ghidra: `FUN_806f1b30` at `0x806F1B30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1b30_FUN_806f1b30.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the free call runs only when it is above zero.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live owner accepted by both callees.
///
/// # Confidence
/// high - the null test, the unconditional first call and the signed
/// `amount > 0` test are literal.
pub unsafe fn s_f_state_virtual_id_da_manta_destruct(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            // unknown: 0x802B9280 is the heap release entry used by this family.
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Runs the base constructor and installs the fixed vtable at the start of the object.
///
/// # Original
/// - Ghidra: `FUN_806f0060` at `0x806F0060` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0060_FUN_806f0060.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8016_8D10(this)` and stores `0x807E_3E98` at `+0x00`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn manta_construct_base_and_set_vtable_806f0060(this: usize) -> usize {
    abi_call1!(0x8016_8D10, this);
    crate::game::layouts::FBase::at(this as usize).set_id(rel(0x807E_3E98));
    this
}

/// Ticks the two per-player contact timers of the lift, walks both wheel lists and latches a player
/// standing on a wheel, and reports whether any timer is still running.
///
/// # Original
/// - Ghidra: `FUN_806f0db0` at `0x806F0DB0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0db0_FUN_806f0db0.c`
///
/// # Arguments
/// * `this` - live `manjirou` lift; timers `+0x95C..+0x964`, wheel records
///   `+0x610` and `+0x66C`.
/// * `flag_out` - writable word that is set to `1` when a player is newly
///   latched (never cleared here).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements both timer arrays, writes `8`/`4` into them, and calls
/// `0x80056CF0(player, 0x1C)` on a newly latched player. The shipped tail only
/// forwards "any byte of `+0x95C..+0x960` is non-zero" to `_restgpr_24`, so the
/// value has no caller-visible meaning.
///
/// # Safety
/// `this` must be a live lift whose two wheel lists contain live player actors
/// with a valid `+0x60` vtable, and `flag_out` must be writable.
///
/// # Confidence
/// high - both decrement loops, the two list walks, the `+0x38C != 1` gate, the
/// `< 4` index test, the `8`/`4` stores, the `0x1C` argument and the `stw` to
/// `r4` are literal in the raw words.
pub unsafe fn manta_tick_timers_and_latch_wheel_players_806f0db0(this: usize, flag_out: usize) -> u32 {
    let manta = DaManta::at(this);
    // observed: the two `do { if (*p) --*p; } while (p < end)` loops over the
    // four-byte arrays at +0x95C and +0x960.
    for offset in 0..4usize {
        let value = DaManta::at(this).arr_95c(offset);
        if value != 0 {
            DaManta::at(this).set_arr_95c(offset, value - 1);
        }
    }
    for offset in 0..4usize {
        let value = DaManta::at(this).arr_960(offset);
        if value != 0 {
            DaManta::at(this).set_arr_960(offset, value - 1);
        }
    }

    let mut record = manta.wheels_addr() as usize;
    while record < this + 0x6C8 {
        let mut node = WheelRecord::at(record).node_head() as usize;
        while node != 0 {
            let actor = WheelNode::at(node).player() as usize;
            let mut latched = 0usize;
            let mut index = 0usize;
            if DActor::at(actor).kind() == 1 {
                // the virtual returns a pointer to the player-index byte.
                let code = actor_method0(actor, 0x6C) as usize;
                index = platform::read_u8(code) as usize;
                if index < 4 {
                    DaManta::at(this).set_arr_95c(index, 8);
                    latched = actor;
                }
            }
            if latched != 0 && DaManta::at(this).arr_960(index) == 0 {
                if abi_call2!(0x8005_6CF0, latched, 0x1C) != 0 {
                    platform::write_u32(flag_out, 1);
                    DaManta::at(this).set_arr_960(index, 4);
                }
            }
            node = WheelNode::at(node).next() as usize;
        }
        record += 0x5C;
    }

    // observed: a last scan of the `+0x95C` bytes: `li r3,1` on the first
    // non-zero one, else `li r3,0`; the caller reads `r3`.
    for offset in 0..4usize {
        if DaManta::at(this).arr_95c(offset) != 0 {
            return 1;
        }
    }
    0
}

/// Projects the five UI panes to screen space and stores the lift's camera-relative pane positions
/// and the four horizontal pane spreads.
///
/// # Original
/// - Ghidra: `FUN_806f0f20` at `0x806F0F20` (496 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0f20_FUN_806f0f20.c`
///
/// # Arguments
/// * `this` - layout owner; pane manager `+0x3F0`, lane byte `+0x348`, camera
///   origin `+0xAC/+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven floats: `+0x700`, `+0x704`, `+0x708`, `+0x70C`, `+0x710`,
/// `+0x714` and the four-entry array at `+0x718`.
///
/// # Safety
/// `this + 0x3F0` must be a live layout and panes `1..=5` must exist; the
/// 52-byte transform block passed to `0x8016F130`/`0x801C1160` must not exceed
/// the caller's frame.
///
/// # Confidence
/// medium - every offset, table entry and call is verified against the raw
/// words (`0x807CC0A8 = -8.0`, `+4 = 8.0`, `+8 = 12.0`, `+12 = 20.0`,
/// `0x807CC0B0 = 12.0`, `0x807CC0B4 = 20.0`, `0x807CC0B8 = 0.5`,
/// `0x807CC088 = 0.0`); the per-field roles (camera-relative X/Y, pane ids)
/// are `// inferred:` from the transform calls and are not named by the REL.
pub unsafe fn manta_compute_node_offsets_and_spreads_806f0f20(this: usize) {
    let manta = DaManta::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: 52-byte scratch block; the frame places the saved registers at
    // +0x94, so the API writes exactly 52 bytes.
    let mut buffer = GuestLocal::new([0u32; 13]);

    // observed: pane 5 (pane id 5) is the base position.
    abi_call3!(0x8016_8180, manta.unk_3f0_addr() as usize, 5, buffer.as_mut_ptr() as u32);
    let mut position = GuestLocal::new([0f32; 3]);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );

    let lane = act.facing() as usize;
    let base_x = position[0] + Tbl807CC0A8::at(rel(0x807C_C0A8)).arr_0(lane);
    let base_y = position[1] + platform::read_f32(rel(0x807C_C0B0));
    manta.set_front_target_x(base_x - body.pos().x());
    manta.set_front_target_y(base_y - body.pos().y());

    // observed: rotate the (0.0, 20.0, 0.0) offset by pane 1's transform, then
    // average it with the pane-5 position at 0.5 weight each.
    abi_call3!(0x8016_8180, manta.unk_3f0_addr() as usize, 1, buffer.as_mut_ptr() as u32);
    let offset = GuestLocal::new([
        platform::read_f32(rel(0x807C_C088)),
        platform::read_f32(rel(0x807C_C0B4)),
        platform::read_f32(rel(0x807C_C088)),
    ]);
    let mut rotated = GuestLocal::new([0f32; 3]);
    abi_call3!(
        0x801C_1160,
        buffer.as_mut_ptr() as u32,
        offset.as_ptr() as u32,
        rotated.as_mut_ptr() as u32
    );
    let half = platform::read_f32(rel(0x807C_C0B8));
    let mid_x = half * base_x + half * rotated[0];
    let mid_y = half * base_y + half * rotated[1];
    manta.set_mid_x(mid_x - body.pos().x());
    manta.set_mid_y(mid_y - body.pos().y());

    // observed: pane 1's own translation, with 12.0 added to Y.
    abi_call3!(0x8016_8180, manta.unk_3f0_addr() as usize, 1, buffer.as_mut_ptr() as u32);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );
    let edge_x = position[0];
    let edge_y = position[1] + platform::read_f32(rel(0x807C_C0B0));
    manta.set_rear_anchor_x(edge_x - body.pos().x());
    manta.set_rear_anchor_y(edge_y - body.pos().y());

    // observed: pane 1 is the reference X for the four pane-2..5 spreads.
    abi_call3!(0x8016_8180, manta.unk_3f0_addr() as usize, 1, buffer.as_mut_ptr() as u32);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );
    let reference_x = position[0];

    for index in 0..4u32 {
        abi_call3!(
            0x8016_8180,
            manta.unk_3f0_addr() as usize,
            index + 2,
            buffer.as_mut_ptr() as u32
        );
        abi_call2!(
            0x8016_F130,
            buffer.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        // observed: fcmpu + conditional fneg is `fabs`.
        let spread = (position[0] - reference_x).abs();
        DaManta::at(this).set_arr_718(index as usize, spread);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f1c50` at `0x806F1C50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c50_FUN_806f1c50.c`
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

/// Forwards both register arguments to the interface at offset 0x18 of the first argument.
///
/// # Original
/// - Ghidra: `FUN_806f1c50` at `0x806F1C50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c50_FUN_806f1c50.c`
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
pub unsafe fn s_f_state_id_da_manta_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f1c80` at `0x806F1C80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c80_FUN_806f1c80.c`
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

/// Forwards both register arguments to the interface at offset 0x24 of the first argument.
///
/// # Original
/// - Ghidra: `FUN_806f1c80` at `0x806F1C80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c80_FUN_806f1c80.c`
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
pub unsafe fn s_f_state_id_da_manta_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `FlyFall`, entry: sets `+0xF4` to the speed at `0x807CBFF0`, signed by
/// the byte `+0x348`, the step `+0x11C` to that speed over the constant at
/// `0x807CC0B4`, clears `+0x744` and sets the count `+0x964` to 64.
///
/// # Original
/// - Address: `0x806F14F0` (`d_basesNP`), 80 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_manta_initialize_state_fly_fall(this: usize) {
    let speed = crate::platform::read_f32(crate::platform::rel(0x807C_BFF0));
    let divisor = crate::platform::read_f32(crate::platform::rel(0x807C_C0B4));
    let speeds = [speed, -speed];
    let side = crate::platform::read_u8(this + 0x348) as usize;
    crate::platform::write_u16(this + 0x744, 0);
    crate::platform::write_f32(this + 0xF4, speeds[side]);
    crate::platform::write_f32(this + 0x11C, speed / divisor);
    crate::platform::write_u8(this + 0x964, 64);
}
