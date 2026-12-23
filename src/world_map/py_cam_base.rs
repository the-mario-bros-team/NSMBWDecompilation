//! `dWmPyCamBase_c`: the shared base of the player-following map cameras, 18
//! functions.
//!
//! Start at [`init_player_camera_base_80c55db0`] (its first function). The fields are typed by the
//! [`DWmPyCamBase`] view of guest memory
//! (`layouts/worldmap/dWmPyCamBase_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::RecRebuildPointYOffsetA;
use crate::game::layouts::RecRebuildPointYOffsetB;
use crate::game::layouts::RecRebuildPointYOffsetC;
use crate::game::layouts::RecProbeRouteTileTable;
use crate::game::layouts::RecRebuildPointYOffsetSource;
use crate::game::layouts::WmIntCell;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::Rec80c56e00Base;
use crate::game::layouts::WmByteCell;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DWmPyCamBase, DaWmPlayer, Rec80c56ec0Slot, SceneA18C};


/// Constructs an effect/interval object in caller-provided storage.
///
/// The body installs the vtable `0x80C6C820`, stores the owner argument at
/// `+0x08`, clears sixteen float words in groups of six/six/four, initializes
/// three embedded interval objects (`+0x7C`, `+0xD0`, `+0x154`), stores the
/// raw word `0x80C59330` (the float `9999.0`) at `+0x190`, registers two
/// eight-element `0xC`-stride arrays at `+0x1BC` and `+0x21C`, and finally
/// configures the `+0x154` and `+0xD0` intervals.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55db0`, address `0x80C55DB0`, size 380 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55db0_FUN_80c55db0.c`.
///
/// # Arguments
/// * `owner` - only the caller's identity is stored (at `+0x08`); the body
///   never dereferences it.
///
/// # Returns
/// `this`, the new object.
///
/// # Side effects
/// Calls the base initializer `0x80C508A0` three times, registers two arrays,
/// and initializes two intervals. The helper `0x80C04C70` is a single `blr`
/// (return-only) function in this image.
///
/// # Safety
/// `this` must point to writable storage covering every field written,
/// including the two eight-element arrays at `+0x1BC` and `+0x21C`.
///
/// # Confidence
/// medium - all stores are literal; the interval helper `0x80C508F0` is
/// untranslated, so its five-argument prototype is taken from the export.
pub unsafe fn init_player_camera_base_80c55db0(this: usize, owner: u32) -> usize {
    let cam = DWmPyCamBase::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C));
    cam.set_unk_4(crate::platform::rel(0x80C6_C820));
    cam.set_unk_8(owner);
    cam.set_unk_c(zero);
    cam.set_unk_10(zero);
    cam.set_unk_14(zero);
    cam.set_unk_24(zero);
    cam.set_unk_28(zero);
    cam.set_unk_2c(zero);
    cam.set_unk_70(0);
    cam.set_unk_74(0);
    cam.set_unk_78(0);
    clear_camera_move_state_80c508a0(this + 0x7C);

    cam.set_unk_b8(zero);
    cam.set_unk_bc(zero);
    cam.set_unk_c0(zero);
    cam.set_unk_c4(zero);
    cam.set_unk_c8(zero);
    cam.set_unk_cc(zero);
    clear_camera_move_state_80c508a0(this + 0xD0);

    cam.set_unk_118(zero);
    cam.set_unk_11c(zero);
    cam.set_unk_120(zero);
    cam.set_unk_124(zero);
    clear_camera_move_state_80c508a0(this + 0x154);

    // 0x80C59330 holds the IEEE-754 bits of 9999.0; the export stores the
    // word unchanged.
    cam.set_unk_190(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_9330))));

    platform::call5(
        CONSTRUCT_ARRAY,
        (this + 0x1BC) as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0xC,
        8,
    );
    platform::call5(
        CONSTRUCT_ARRAY,
        (this + 0x21C) as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0xC,
        8,
    );

    call_ffff_u(
        crate::platform::rel(0x80C5_08F0),
        platform::read_f32(crate::platform::rel(0x80C5_9334)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_9338)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_933C)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64,
        (this + 0x154) as u32,
    );
    call_ffff_u(
        crate::platform::rel(0x80C5_08F0),
        platform::read_f32(crate::platform::rel(0x80C5_9334)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_9340)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_933C)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64,
        cam.camera_move_2().addr(),
    );
    this
}

/// Destructor wrapper for the two eight-slot `0x0C`-stride arrays.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55f30`, address `0x80C55F30`, size 132 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55f30_FUN_80c55f30.c`.
///
/// # Arguments
/// * `this` - object created by the wave-15 interval constructor; null is
///   returned unchanged.
/// * `free_it` - positive to release the object with `0x802B9280`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the array at `+0x21C` then the array at `+0x1BC`, both with
/// [`free_when_flagged_80c00200`], stride `0x0C` and eight slots.
///
/// # Safety
/// `this` must be a live interval object or null.
///
/// # Confidence
/// high - the descriptor order and the two array bounds are literal.
pub unsafe fn destroy_player_camera_arrays_80c55f30(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call4(
            0x802D_CA98,
            (this + 0x21C) as u32,
            crate::platform::rel(0x80C0_0200usize) as u32,
            0x0C,
            8,
        );
        platform::call4(
            0x802D_CA98,
            (this + 0x1BC) as u32,
            crate::platform::rel(0x80C0_0200usize) as u32,
            0x0C,
            8,
        );
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Builds the attack direction vector and integrates the actor position.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56720`, address `0x80C56720`, size 324 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56720_FUN_80c56720.c`.
///
/// # Arguments
/// * `actor` - object with the input word `+0x70`, the velocity
///   `+0x160/+0x164/+0x168` and the direction `+0x154..+0x17C`.
///
/// # Side effects
/// When bit `2` of `+0x70` is clear the direction is `(-x, -y, -z)`; when set
/// it is `(-x, -y, -300-z)` and `-300` is also written to `+0x15C`. The angle
/// of that vector is stored at `+0x178` with `0x801C14C0`, then
/// `0x80C509B0` and `0x80C56240` are called and the velocity is added to
/// `+0xC/+0x10/+0x14`.
///
/// # Safety
/// `0x801C14C0` must accept a three-float vector and the actor fields must be
/// initialized.
///
/// # Confidence
/// high - the branch condition, both vectors and the integration are exact.
/// The export also writes a second, unread local vector in each branch; those
/// dead stack stores are omitted.
pub unsafe fn build_direction_and_integrate_80c56720(actor: usize) {
    let cam = DWmPyCamBase::at(actor);
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C)); // 0.0
    let negative = platform::read_f32(crate::platform::rel(0x80C5_9350)); // -300.0
    let mut direction = crate::platform::GuestLocal::new( [0u32; 3]);

    if cam.unk_70() & 2 == 0 {
        direction[0] = (zero - cam.unk_160()).to_bits();
        cam.set_unk_154(zero);
        direction[1] = (zero - cam.unk_164()).to_bits();
        direction[2] = (zero - cam.unk_168()).to_bits();
        cam.set_unk_158(zero);
        cam.set_unk_15c(zero);
        cam.set_unk_17c(1);
    } else {
        direction[2] = (negative - cam.unk_168()).to_bits();
        cam.set_unk_154(zero);
        direction[1] = (zero - cam.unk_164()).to_bits();
        direction[0] = (zero - cam.unk_160()).to_bits();
        cam.set_unk_158(zero);
        cam.set_unk_15c(negative);
        cam.set_unk_17c(1);
    }

    let angle = call_f32_1(0x801C_14C0, direction.as_ptr() as u32);
    cam.set_unk_178(angle);

    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || compute_camera_velocity_80c509b0(actor + 0x154));
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        2,
        cam.unk_17c() as u32,
    );

    cam.set_unk_c(cam.unk_c() + cam.unk_160());
    cam.set_unk_10(cam.unk_10() + cam.unk_164());
    cam.set_unk_14(cam.unk_14() + cam.unk_168());
}

/// Integrates velocity and drift into the actor position.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56870`, address `0x80C56870`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56870_FUN_80c56870.c`.
///
/// # Arguments
/// * `actor` - object with the position `+0x24/+0x28/+0x2C`, velocity
///   `+0xE8/+0xEC/+0xF0` and drift `+0xC4/+0xC8/+0xCC`.
///
/// # Side effects
/// Sets flag `4` through `0x80C56240` from byte `+0xF8`, calls
/// [`compute_camera_velocity_80c509b0`] on `+0xD0`, then adds both velocity and drift to the
/// three position words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three sums and both calls are literal.
pub unsafe fn integrate_velocity_and_drift_80c56870(actor: usize) {
    let cam = DWmPyCamBase::at(actor);
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        4,
        cam.camera_move_2().unk_28() as u32,
    );
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || compute_camera_velocity_80c509b0(actor + 0xD0));

    // observed: `+0xE8 + +0xC4` (and siblings) first, then added to the position.
    cam.set_unk_24(cam.unk_24() + (cam.camera_move_2().unk_18() + cam.unk_c4()));
    cam.set_unk_28(cam.unk_28() + (cam.camera_move_2().unk_1c() + cam.unk_c8()));
    cam.set_unk_2c(cam.unk_2c() + (cam.camera_move_2().unk_20() + cam.unk_cc()));
}

/// Runs the three callbacks selected by flag `0x10` of `+0x78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c560b0`, address `0x80C560B0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c560b0_FUN_80c560b0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x78`/`+0x70` and the vtable at `+4`.
///
/// # Side effects
/// When `+0x78` bit `0x10` is set and `+0x70` bit `0x40` is clear, calls vtable
/// slots `+0x64`, `+0x44` and `+0x68` (the first printed without arguments,
/// the other two with the actor).
///
/// # Safety
/// The vtable at `+4` must be valid.
///
/// # Confidence
/// medium - the guard and the three slots are literal; the no-argument slot
/// follows the receiver convention.
pub unsafe fn run_flagged_callbacks_80c560b0(actor: usize) {
    let cam = DWmPyCamBase::at(actor);
    if (cam.unk_78() & 0x10) != 0
        && (cam.unk_70() & 0x40) == 0
    {
        vcall1(actor + 4, 0x64, actor as u32);
        vcall1(actor + 4, 0x44, actor as u32);
        vcall1(actor + 4, 0x68, actor as u32);
    }
}

/// Sets or clears a flag bit and resets the `+0x150` gate.
///
/// `// observed:` the `+0x150` store is the second operand of a comma
/// expression, so it happens whenever `flag == 1`, even when the remaining
/// conditions fail.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c561e0`, address `0x80C561E0`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c561e0_FUN_80c561e0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x70` and the gate `+0x150`.
/// * `flag` - bit to set or clear.
/// * `enable` - non-zero sets the bit, zero clears it.
///
/// # Side effects
/// May clear `+0x150`, may set `+0x150 = 1`, and updates `+0x70`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the comma expression, the gate and the masked store are literal.
pub unsafe fn set_flag_bit_80c561e0(actor: usize, flag: u32, enable: i32) {
    let cam = DWmPyCamBase::at(actor);
    if flag == 1 {
        cam.set_unk_150((0) as i32);
        if (cam.unk_70() & 1) == 0 && enable == 1 {
            cam.set_unk_150((1) as i32);
        }
    }

    if enable != 0 {
        cam.set_unk_70(cam.unk_70() | flag);
    } else {
        cam.set_unk_70(cam.unk_70() & !flag);
    }
}

/// Advances the `+0x150` countdown or dispatches the `0x80`/`1` flag pair.
///
/// When bit `1` or bit `0x80` of `+0x70` is set, a zero `+0x150` dispatches
/// `leading_zeros(flags & 0x80) >> 5` through vtable slot `+0x48`; otherwise
/// the counter is decremented. Bit `0x10` of `+0x70` always calls slot `+0x4C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c562a0`, address `0x80C562A0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c562a0_FUN_80c562a0.c`.
///
/// # Arguments
/// * `actor` - object with the flags `+0x70`, the counter `+0x150` and the
///   vtable at `+4`.
///
/// # Side effects
/// One or two virtual calls and one signed decrement.
///
/// # Safety
/// The vtable at `+4` must be valid.
///
/// # Confidence
/// high - the bit masks, the `countLeadingZeros` expression and both slots are
/// literal.
pub unsafe fn advance_countdown_or_dispatch_80c562a0(actor: usize) {
    let cam = DWmPyCamBase::at(actor);
    let flags = cam.unk_70();
    if (flags & 1) != 0 || (flags & 0x80) != 0 {
        if cam.unk_150() == 0 {
            let index = (flags & 0x80).leading_zeros() >> 5;
            vcall2(actor + 4, 0x48, actor as u32, index);
        } else {
            cam.set_unk_150(cam.unk_150() - 1);
        }
    }

    if (cam.unk_70() & 0x10) != 0 {
        vcall1(actor + 4, 0x4C, actor as u32);
    }
}

/// Blends the previous position into the current one when flag `0x20` of
/// `+0x78` is set.
///
/// Each component is `new * (1 - 0.2) + old * 0.2` using the constants at
/// `0x80C5933C` (`1.0`) and `0x80C59374` (`0.2`). The resulting position is
/// always copied into the previous-position triple at `+0x30`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56950`, address `0x80C56950`, size 180 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56950_FUN_80c56950.c`.
///
/// # Arguments
/// * `actor` - actor with the flag `+0x78`, the position `+0xC..+0x14` and the
///   previous position `+0x30..+0x38`.
///
/// # Side effects
/// Up to three `f32` blends and three word copies.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the blend weights and the three copies are literal.
pub unsafe fn blend_previous_position_80c56950(actor: usize) {
    let cam = DWmPyCamBase::at(actor);
    if (cam.unk_78() & 0x20) != 0 {
        let blend = platform::read_f32(crate::platform::rel(0x80C5_9374)); // 0.2
        let keep = platform::read_f32(crate::platform::rel(0x80C5_933C)) - blend; // 1.0 - 0.2
        let old_x = cam.unk_c();
        let old_y = cam.unk_10();
        let old_z = cam.unk_14();

        cam.set_unk_c(cam.unk_30() * keep + old_x * blend);
        cam.set_unk_10(cam.unk_34() * keep + old_y * blend);
        cam.set_unk_14(cam.unk_38() * keep + old_z * blend);
    }

    cam.set_unk_30(cam.unk_c());
    cam.set_unk_34(cam.unk_10());
    cam.set_unk_38(cam.unk_14());
}

/// Maps a single input bit to its flag mask.
///
/// The five inputs and their masks are `0x20000000 -> 0x40`,
/// `0x40000000 -> 0x20`, `0x80 -> 1`, `0x400000 -> 0x10` and
/// `0x80000000 -> 0x80`; everything else maps to `0x100`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56b20`, address `0x80C56B20`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56b20_FUN_80c56b20.c`.
///
/// # Arguments
/// * `_unused` - printed as `param_1` but never read.
/// * `mask` - the single input bit.
///
/// # Returns
/// The flag mask, or `0x100` for an unknown input.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; pure arithmetic.
///
/// # Confidence
/// high - the six comparisons and their results are literal.
pub unsafe fn map_node_flag_to_camera_bit_80c56b20(_unused: u32, mask: u32) -> u32 {
    if mask == 0x2000_0000 {
        return 0x40;
    }
    if mask == 0x4000_0000 {
        return 0x20;
    }
    if mask == 0x80 {
        return 1;
    }
    if mask != 0x0040_0000 {
        if mask != 0x8000_0000 {
            return 0x100;
        }
        return 0x80;
    }
    0x10
}

/// Computes a height ratio from the current and destination scene points.
///
/// The two scene points come from the manager fields `+0x264` and `+0x1FC`
/// when the stage query returns `0x44`, and from the player-pair tables
/// otherwise. The function measures both pair distances, then returns either
/// the player's height difference or the vertical component projected onto
/// that distance.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56390`, address `0x80C56390`, size 516 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56390_FUN_80c56390.c`.
///
/// # Arguments
/// * `actor` - object with the offset `+0x190`.
///
/// # Returns
/// The projected height ratio, or the player height delta when the first
/// distance is zero.
///
/// # Side effects
/// Four `f32` vector calls (`0x801C1650`) and two `0x802BE470` samples.
///
/// # Safety
/// The manager and scene pointers at `0x8042A1A0`/`0x8042A1AC` must be live.
///
/// # Confidence
/// medium - the branch tree and formula are literal; the vector helpers are
/// kept by address because their exact names are unknown.
pub unsafe fn compute_interpolated_height_80c56390(actor: usize) -> f64 {
    let cam = DWmPyCamBase::at(actor);
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let demo = DWmDemoActor::at(manager);
    let body = DBaseActor::at(manager);
    let stage = platform::read_u32(0x8042_A1AC) as usize;

    let mut first: [f32; 3];
    let mut second: [f32; 3];

    let query = platform::call1(crate::platform::rel(0x807A_7F80), stage as u32);
    if query == 0 || platform::call1(D_CS_SEQ_MNG_GET_CUT_NAME, stage as u32) == 0x44 {
        if (wm_player.unk_22c() as i32) == (wm_player.unk_230() as i32) {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64; // 0.0
        }
        if (wm_player.unk_22c() as i32) < 0 || (wm_player.unk_230() as i32) < 0 {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64;
        }

        let mut player = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            player.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            wm_player.unk_22c(),
        );
        first = *player;

        let mut destination = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            destination.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            wm_player.unk_230(),
        );
        second = *destination;
    } else {
        first = [
            wm_player.unk_264(),
            wm_player.unk_268(),
            wm_player.unk_26c(),
        ];
        second = [
            wm_player.unk_1fc(),
            wm_player.unk_200(),
            wm_player.unk_204(),
        ];
        if platform::read_f32(crate::platform::rel(0x80C5_9330)) != cam.unk_190() {
            second[1] = first[1] + cam.unk_190();
        }
    }

    let mut a = crate::platform::GuestLocal::new( [first[0], 0.0, first[2]]);
    let mut b = crate::platform::GuestLocal::new( [second[0], 0.0, second[2]]);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared_a = call_f32_2(0x801C_1650, a.as_mut_ptr() as u32, b.as_mut_ptr() as u32);
    let sqrt = crate::platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    let mut distance_a = sqrt(squared_a) as f64;

    let mut c = crate::platform::GuestLocal::new( [
        demo.unk_ac(),
        0.0,
        demo.unk_b4(),
    ]);
    let mut d = crate::platform::GuestLocal::new( [
        body.prev_pos().x(),
        0.0,
        body.prev_pos().z(),
    ]);
    let squared_b = call_f32_2(0x801C_1650, c.as_mut_ptr() as u32, d.as_mut_ptr() as u32);
    let distance_b = sqrt(squared_b) as f64;

    if platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64 == distance_a {
        distance_a = (demo.unk_b0()
            - demo.unk_bc()) as f64;
    } else {
        distance_a =
            ((distance_b as f32 * (second[1] - first[1])) / distance_a as f32) as f64;
    }

    distance_a
}

/// Rebuilds a point from a source block and the Y difference of two offsets.
///
/// The X/Z words are copied from `source + 0x24`/`+0x2C`. The Y is
/// `a.y + (c.y - b.y)`. This is the shared helper used by
/// [`build_position_from_offsets_80c536f0`] and [`build_interpolated_position_80c55220`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c566f0`, address `0x80C566F0`, size 44 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c566f0_FUN_80c566f0.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the `+0x24..+0x2C` position.
/// * `a`, `b`, `c` - pointers to the three input points.
///
/// # Side effects
/// Three word/float stores through `out`.
///
/// # Safety
/// `source + 0x30` and `a/b/c + 8` must be readable, `out + 12` writable.
///
/// # Confidence
/// high - the three copies and the Y arithmetic are literal.
pub unsafe fn rebuild_point_y_offset_80c566f0(out: usize, source: usize, a: usize, b: usize, c: usize) {
    let c_y = RecRebuildPointYOffsetC::at(c).unk_4();
    let b_y = RecRebuildPointYOffsetB::at(b).unk_4();
    let a_y = RecRebuildPointYOffsetA::at(a).unk_4();
    platform::write_u32(out, RecRebuildPointYOffsetSource::at(source).unk_24());
    platform::write_u32(out + 8, RecRebuildPointYOffsetSource::at(source).unk_2c());
    platform::write_f32(out + 4, a_y + (c_y - b_y));
}

/// Fills a sixteen-byte block through one virtual call and consumes it in a
/// second.
///
/// Slot `+0x5C` of the sub-object at `+0x04` receives the block; slot `+0x70`
/// then receives the caller's value, the object itself and the same block.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55a90`, address `0x80C55A90`, size 100 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55a90_FUN_80c55a90.c`.
///
/// # Arguments
/// * `value` - first argument of the second virtual call (`param_1`).
/// * `object` - object with the sub-object vtable at `+0x04`.
///
/// # Side effects
/// Two virtual calls; the block contents are produced by the first and read by
/// the second.
///
/// # Safety
/// The sub-object at `+0x04` must be live; the block must be large enough for
/// whatever slot `+0x5C` writes (sixteen bytes are reserved, as in the export).
///
/// # Confidence
/// medium - the two slots and the argument order are literal; the block size
/// comes from the export's 16-byte stack slot.
pub unsafe fn fill_and_consume_block_80c55a90(value: u32, object: usize) {
    // observed: the export reserves `undefined1 auStack_18[16]`.
    let mut block = crate::platform::GuestLocal::new( [0u32; 4]);
    vcall1(object + 4, 0x5C, block.as_mut_ptr() as u32);
    vcall3(
        object + 4,
        0x70,
        value,
        object as u32,
        block.as_ptr() as u32,
    );
}

/// Maps a controller mask to the index of its lowest set bit.
///
/// Bit 0 maps to `0`, bit 1 to `1`, and so on through bit 7 (`0x80`) which maps
/// to `7`. A mask with none of those bits set maps to `8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56b90`, address `0x80C56B90`, size 232 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56b90_FUN_80c56b90.c`.
///
/// # Arguments
/// * `_unused` - first word forwarded to [`map_node_flag_to_camera_bit_80c56b20`]; never read there.
/// * `mask` - the controller bit passed to [`map_node_flag_to_camera_bit_80c56b20`].
///
/// # Returns
/// `0..7` for the first set bit, or `8` when no bit is set.
///
/// # Side effects
/// None beyond the [`map_node_flag_to_camera_bit_80c56b20`] call.
///
/// # Safety
/// None; pure arithmetic.
///
/// # Confidence
/// medium - the eight unrolled bit tests are literal; the second argument is
/// inferred because the export prints `map_node_flag_to_camera_bit_80c56b20()` without arguments while
/// its caller at `0x80C56EC0` passes `(iVar7, param_4)`.
pub unsafe fn map_mask_to_bit_index_80c56b90(_unused: u32, mask: u32) -> u32 {
    let flags = map_node_flag_to_camera_bit_80c56b20(_unused, mask);
    let mut bit = 0u32;
    while bit < 8 {
        if flags & (1u32 << bit) != 0 {
            return bit;
        }
        bit += 1;
    }
    8
}

/// Initializes the eight timestamped slots of an effect block.
///
/// Each slot receives the `-1` sentinel at `+0x194 + 4 * index`, a zero byte at
/// `+0x1B4 + index`, the three-word vector at `+0x1BC + 12 * index` and again
/// at `+0x21C + 12 * index`, plus a zero byte at `+0x27C + index`. The two
/// vectors are copied from the three runtime words at `0x80377DC8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56e00`, address `0x80C56E00`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56e00_FUN_80c56e00.c`.
///
/// # Arguments
/// * `base` - effect block; the initialized fields start at `+0x194`.
///
/// # Side effects
/// Eight iterations of nine stores each.
///
/// # Safety
/// `base + 0x27C + 8` must be writable and the three source words readable.
///
/// # Confidence
/// medium - the offsets and the sentinel are literal; the three copied words
/// are runtime data with no recovered meaning (`// unknown:`).
pub unsafe fn init_tracked_node_slots_80c56e00(base: usize) {
    let mut index = 0usize;
    while index < 8 {
        WmIntCell::at(base + Rec80c56e00Base::OFFSET_UNK_194 + index * 4).set_value(-1);
        WmByteCell::at(base + Rec80c56e00Base::OFFSET_UNK_1B4 + index).set_value(0);
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_1BC + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DC8),
        );
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_1C0 + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DCC),
        );
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_1C4 + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DD0),
        );
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_21C + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DC8),
        );
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_220 + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DCC),
        );
        WmFloatCell::at(base + Rec80c56e00Base::OFFSET_UNK_224 + index * 0x0C).set_value(
            platform::read_f32(0x8037_7DD0),
        );
        WmByteCell::at(base + Rec80c56e00Base::OFFSET_UNK_27C + index).set_value(0);
        index += 1;
    }
}

/// Sets or clears one flag in the `+0x74` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56240`, address `0x80C56240`, size 40 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56240_FUN_80c56240.c`.
///
/// # Arguments
/// * `this` - object with the `+0x74` flag word.
/// * `flag` - bit mask.
/// * `enable` - nonzero sets, zero clears.
///
/// # Side effects
/// Reads and writes `+0x74`.
///
/// # Safety
/// `this + 0x74` must be readable and writable.
///
/// # Confidence
/// high - the mask algebra is literal.
pub unsafe fn set_flag_74_80c56240(this: usize, flag: u32, enable: i32) {
    let cam = DWmPyCamBase::at(this);
    if enable != 0 {
        cam.set_unk_74(cam.unk_74() | flag);
    } else {
        cam.set_unk_74(cam.unk_74() & !flag);
    }
}

/// Sets or clears one flag in the `+0x78` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56270`, address `0x80C56270`, size 40 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56270_FUN_80c56270.c`.
///
/// # Arguments
/// * `this` - object with the `+0x78` flag word.
/// * `flag` - bit mask.
/// * `enable` - nonzero sets, zero clears.
///
/// # Side effects
/// Reads and writes `+0x78`.
///
/// # Safety
/// `this + 0x78` must be readable and writable.
///
/// # Confidence
/// high - the mask algebra is literal.
pub unsafe fn set_flag_78_80c56270(this: usize, flag: u32, enable: i32) {
    let cam = DWmPyCamBase::at(this);
    if enable != 0 {
        cam.set_unk_78(cam.unk_78() | flag);
    } else {
        cam.set_unk_78(cam.unk_78() & !flag);
    }
}

/// Copies cached vectors into the live vectors when the `+0x70` flags ask.
///
/// Bit `4` copies `+0x18` to `+0x0C`; bit `8` copies `+0x20` to `+0x14` and
/// `+0x1C` to `+0x10`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56910`, address `0x80C56910`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56910_FUN_80c56910.c`.
///
/// # Arguments
/// * `this` - object with the flag word `+0x70` and the six vectors.
///
/// # Side effects
/// One or three word copies.
///
/// # Safety
/// All six fields must be readable and the destinations writable.
///
/// # Confidence
/// high - the two masks and the three copies are literal.
pub unsafe fn copy_cached_vectors_80c56910(this: usize) {
    let cam = DWmPyCamBase::at(this);
    if (cam.unk_70() & 4) != 0 {
        cam.set_unk_c(f32::from_bits(cam.unk_18()));
    }
    if (cam.unk_70() & 8) != 0 {
        cam.set_unk_14(f32::from_bits(cam.unk_20()));
        cam.set_unk_10(f32::from_bits(cam.unk_1c()));
    }
}

/// Probes the route tile selected by an input mask and publishes the result.
///
/// The route table and actor are the incoming `r3` and `r4`. The mask is mapped
/// by [`map_node_flag_to_camera_bit_80c56b20`] and its set-bit
/// index by [`map_mask_to_bit_index_80c56b90`]. The selected row is resolved through `0x801002C0`
/// and tested with `0x800F57A0`; on success the flag byte at
/// `actor + bit + 0x1B4` is set and the index stored at `actor + bit * 4 +
/// 0x194`. The loop skips rows for which `0x800F9970` returns `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c56ec0`, address `0x80C56EC0`, size 352 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c56ec0_FUN_80c56ec0.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The old `call_u64` split the
///   save stub's fake `r3:r4` return: `r3` is the route table (`mr r24,r3`) and
///   `r4` the actor (`mr r26,r4`). The tail `lbz r3,0x1B4(r31)` is the return.
///
/// # Arguments
/// * `table` - route table; the incoming `r3`.
/// * `actor` - route actor; the incoming `r4`.
/// * `index` - starting row index (`r5`).
/// * `mask` - input bit passed to the two mask helpers (`r6`).
///
/// # Returns
/// The selected slot's flag byte (`lbz r3,0x1B4(actor)`).
///
/// # Side effects
/// One row resolution, at most one collision test, and the flag-byte return.
///
/// # Safety
/// The route table and actor must be live; the row stride is five bytes.
///
/// # Confidence
/// medium - every offset and call is literal; the table/actor bindings are the
/// incoming `r3`/`r4`, and the `0x800F57A0` path recomputes its world base from
/// a reused local.
pub unsafe fn probe_route_node_80c56ec0(
    actor: usize,
    table: usize,
    index: i32,
    mask: u32,
) -> u32 {
    let world = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(world);

    map_node_flag_to_camera_bit_80c56b20(actor as u32, mask);
    let bit = platform::in_frame(crate::platform::rel(0x80C5_6B90u32), || map_mask_to_bit_index_80c56b90(actor as u32, mask)) as usize;
    let slot = actor + bit * 4;

    let row = table + 0x0C;
    let row_base = platform::read_u32(row) as usize;
    let mut tile = platform::call2(
        DA_WM_MAP_GET_INDEX,
        world as u32,
        (row_base + index as usize * 5) as u32,
    );

    if index == Rec80c56ec0Slot::at(slot).unk_194() {
        WmByteCell::at(actor + DWmPyCamBase::OFFSET_UNK_1B4 + bit).set_value(0);
    }

    let flag_ptr = actor + bit + 0x1B4;
    if platform::read_u8(flag_ptr) == 0 {
        let world_base = world
            + (world_scene.unk_338c() as u32).wrapping_mul(0x16518) as usize
            + 0x3394;
        if platform::call3(0x800F_57A0, world_base as u32, tile, mask) != 0 {
            let mut next = index + 1;
            while next < RecProbeRouteTileTable::at(table).unk_10() {
                let next_row = row_base + next as usize * 5;
                if platform::call1(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, next_row as u32) != 1 {
                    tile = platform::call2(DA_WM_MAP_GET_INDEX, world as u32, next_row as u32);
                    let world_base = world
                        + (world_scene.unk_338c() as u32)
                            .wrapping_mul(0x16518) as usize
                        + 0x3394;
                    if platform::call3(
                        0x800F_57A0,
                        world_base as u32,
                        tile,
                        mask,
                    ) != 0
                    {
                        platform::write_u8(flag_ptr, 1);
                        Rec80c56ec0Slot::at(slot).set_unk_194(next);
                    }
                    break;
                }
                next += 1;
            }
        }
    }

    platform::read_u8(flag_ptr) as u32
}
