//! `daLiftWaterWheel_c`: 33 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806e20b0Occupied, ActUnk806e20b0Point, ActUnk806e3370Src};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DBase, DBaseActor};
use crate::game::layouts::{DaLiftWaterWheel};
use crate::game::layouts::{DaLiftWaterWheelBlock, DaLiftWaterWheelNode, DaLiftWaterWheelPlank};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaLiftWaterWheelPoint, DaLiftWaterWheelSrc};


/// Restores the `lift_suisha` spawn position, clears the tilt and re-binds the
/// model.
///
/// # Original
/// - Ghidra: `FUN_806E2FD0` at `0x806E2FD0` (172 bytes)
/// - Symbol: `daLiftWaterWheel_c::initializeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2fd0_FUN_806e2fd0.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; spawn position `+0x8A8..+0x8B0`,
///   animation handle `+0x7B0..+0x7BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the stored spawn position back to `+0xAC..+0xB4`, resets the plank
/// angle `+0x8C4` to `0xF000` and the tilt `+0x8C6` to `0`, and when the
/// `+0x8C8` variant byte is set repositions the animation through
/// `0x800C10F0`/`0x800C1580`. Then stops the planks ([`call_800dae80_on_lift_water_wheel_records_806e2ca0`]) and
/// installs the three words from `0x807FCBF8..0x807FCC00` at
/// `+0x7B0..+0x7B8`.
///
/// # Safety
/// `actor` must be live and the animation object at `+0x7BC` valid when
/// `+0x8C8` is set.
///
/// # Confidence
/// medium - all stores are literal; the `0x800C10F0` and `0x807FCBF8` roles
/// are `// inferred:` from the surrounding animation handle.
pub unsafe fn initialize_state_move_806e2fd0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(DaLiftWaterWheel::at(actor).spawn_x().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(DaLiftWaterWheel::at(actor).spawn_y().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(DaLiftWaterWheel::at(actor).spawn_z().to_bits()));
    DaLiftWaterWheel::at(actor).set_base_angle((0xF000 as u16) as i16);
    DaLiftWaterWheel::at(actor).set_tilt_delta(0);

    if DaLiftWaterWheel::at(actor).uses_geometry() {
        let position = crate::platform::GuestLocal::new( [
            DaLiftWaterWheel::at(actor).spawn_x().to_bits(),
            DaLiftWaterWheel::at(actor).spawn_y().to_bits(),
        ]);
        // unknown: 0x800C10F0 sets a frame/rate on the animation object from a
        // float and an eight-byte position pair.
        call_f32_u32x4(
            0x800C_10F0,
            platform::read_f32(crate::platform::rel(0x807C_BBD0)),
            (actor + 0x7BC) as u32,
            position.as_ptr() as u32,
            1,
            0,
        );
        abi_call1!(0x800C_1580, actor + 0x7BC);
    }

    crate::platform::in_frame(crate::platform::rel(0x806E_2CA0u32), || call_800dae80_on_lift_water_wheel_records_806e2ca0(actor));

    // unknown: the three words installed at +0x7B0..+0x7B8 form the animation
    // handle record; the export only names the source addresses.
    let first = platform::read_u32(crate::platform::rel(0x807F_CBF8));
    DaLiftWaterWheel::at(actor).set_unk_7b4(platform::read_u32(crate::platform::rel(0x807F_CBFC)));
    DaLiftWaterWheel::at(actor).set_unk_7b0(first);
    DaLiftWaterWheel::at(actor).set_unk_7b8(platform::read_u32(crate::platform::rel(0x807F_CC00)));
}

/// Drives one frame of the `daLiftWaterWheel_c` water-wheel lift.
///
/// Gates on the two-word rider mask, advances the wheel angle by the clamped
/// signed delta, either integrates the actor's x from that delta or reads the
/// wheel x/y back from the `+0x7BC` geometry object, detects a collision and
/// restores the pre-move position, plays cue `0x2B4` on the first blocked frame
/// and `0x2B3` on every moving frame, and posts `0x8082E0B0` when no rider bit
/// matches.
///
/// # Original
/// - Ghidra: `FUN_806e3090` at `0x806E3090` (728 bytes)
/// - Symbol: `daLiftWaterWheel_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3090_FUN_806e3090.c`
///
/// # Arguments
/// * `this` - lift actor; rider mask `+0x358`/`+0x35C`, geometry `+0x7BC`,
///   previous delta `+0x8B4`, blocked latch `+0x8B8`, rider gate `+0x8BC`,
///   cooldown `+0x8C0`, angle `+0x8C4`, delta `+0x8C6`, geometry flag `+0x8C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes position, angle and delta, decrements the cooldown, and plays cues
/// `0x2B3`/`0x2B4`; may post `0x8082E0B0` and return early.
///
/// # Safety
/// `this` must be a live lift actor, `0x8042A078` must hold the two-word rider
/// mask and `0x80429D60` the audio manager.
///
/// # Confidence
/// high - the mask test, the `-256..256` clamp, the `0.5 * 8.0 / 2048.0` step,
/// the `16` cooldown and both cue ids are literal; the `0x800Cxxxx` geometry
/// helpers are named by address only.
pub unsafe fn execute_state_move_806e3090(this: usize) {
    if DaLiftWaterWheel::at(this).rider_gate() != 0 {
        let mask = platform::read_u32(0x8042_A078) as usize;
        // observed: the upper mask word is tested against `+0x35C` first.
        let hit = (FBase::at(mask).params() & DaLiftWaterWheel::at(this).unk_35c()) != 0
            || (FBase::at(mask).id() & platform::read_u32(this + DActor::OFFSET_UNK_358)) != 0;
        if !hit {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_E0B0));
            return;
        }
    }

    let saved = [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ];
    let angle0 = DaLiftWaterWheel::at(this).base_angle();
    let geo = platform::read_u8(this + DaLiftWaterWheel::OFFSET_USES_GEOMETRY);

    abi_call1!(crate::platform::rel(0x806E_2E40), this);

    let mut delta = DaLiftWaterWheel::at(this).tilt_delta();
    if delta < -256 {
        DaLiftWaterWheel::at(this).set_tilt_delta((0xFF00 as u16) as i16);
        delta = -256;
    } else if delta > 256 {
        DaLiftWaterWheel::at(this).set_tilt_delta(0x0100);
        delta = 256;
    }

    let angle = (DaLiftWaterWheel::at(this).base_angle()).wrapping_add(delta);
    DaLiftWaterWheel::at(this).set_base_angle((angle as u16) as i16);

    // observed: `fmuls f2,f2,f3` (0x807CBBD4 * -delta) first, then
    // `fmuls f1,f1,f2` (0x807CBBF4 * that), then `fdivs`.
    let step = platform::read_f32(crate::platform::rel(0x807C_BBF4))
        * (platform::read_f32(crate::platform::rel(0x807C_BBD4)) * (delta as i32).wrapping_neg() as f32)
        / platform::read_f32(crate::platform::rel(0x807C_BBF8));

    if geo != 0 {
        // observed: 0x800C1510 stores `f1` (the step, still live) at `+0x60`.
        let set_rate = crate::platform::guest_fn!(0x800C_1510usize, fn(u32, f32));
        set_rate((this + 0x7BC) as u32, step);
        abi_call1!(0x800C_1230, this + 0x7BC);
        // observed: the point is `r1 + 0x20`.
        let mut point = crate::platform::GuestLocal::at_frame(0x20, [0.0f32; 2]);
        abi_call2!(0x800C_12B0, point.as_mut_ptr(), this + 0x7BC);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(point[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(point[1]);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + step);
    }

    if DaLiftWaterWheel::at(this).cooldown() != 0 {
        DaLiftWaterWheel::at(this).set_cooldown(DaLiftWaterWheel::at(this).cooldown() - 1);
    }
    abi_call1!(crate::platform::rel(0x806E_26B0), this);
    let blocked = abi_call1!(crate::platform::rel(0x806E_2B10), this) != 0;

    if blocked {
        DaLiftWaterWheel::at(this).set_base_angle((angle0 as u16) as i16);
        DaLiftWaterWheel::at(this).set_tilt_delta(0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(saved[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(saved[1]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(saved[2]);
        abi_call1!(crate::platform::rel(0x806E_26B0), this);
        if geo != 0 {
            let back = crate::platform::GuestLocal::at_frame(0x18, [saved[0], saved[1]]);
            abi_call2!(0x800C_12D0, this + 0x7BC, back.as_ptr());
        }
        if DaLiftWaterWheel::at(this).cooldown() == 0
            && DaLiftWaterWheel::at(this).blocked_latch() == 0
            && DaLiftWaterWheel::at(this).previous_delta() != platform::read_f32(crate::platform::rel(0x807C_BBD0))
        {
            DaLiftWaterWheel::at(this).set_cooldown(16);
            // observed: `r1 + 0x10`, two floats written by 0x8006A4B0.
            let mut out = crate::platform::GuestLocal::at_frame(0x10, [0u8; 8]);
            abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2B4u32,
                out.as_mut_ptr(),
                0u32
            );
        }
        DaLiftWaterWheel::at(this).set_blocked_latch(1);
    } else {
        DaLiftWaterWheel::at(this).set_blocked_latch(0);
    }

    let delta = DaLiftWaterWheel::at(this).tilt_delta();
    DaLiftWaterWheel::at(this).set_previous_delta(delta as f32);
    if delta != 0 && DaLiftWaterWheel::at(this).blocked_latch() == 0 {
        // observed: `r1 + 8`.
        let mut out = crate::platform::GuestLocal::at_frame(8, [0u8; 8]);
        abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
        abi_call6!(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x2B3u32,
            FBase::at(this).id(),
            out.as_mut_ptr(),
            delta as i32 as u32,
            0u32
        );
    }

    abi_call1!(crate::platform::rel(0x806E_2BF0), this);
    abi_call1!(crate::platform::rel(0x806E_27A0), this);
}


/// Registers the two `daLiftWaterWheel_c` states.
///
/// The names start `StateID_NoDi...` and `StateID_Move...`; both share the
/// state vtable `0x807FCD88`, the destructor `0x806E37F0`, and the parameter
/// blocks at `0x807FCCF8` and `0x807FCD1C`.
///
/// # Original
/// `FUN_806E3630`, `0x806E3630`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e3630_FUN_806e3630.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links two state-name nodes; the save/restore thunk is omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor and parameter address is explicit.
pub unsafe fn register_lift_water_wheel_states_806e3630() {
    register_state_desc(
        crate::platform::rel(0x8082_E0B0),
        crate::platform::rel(0x807F_CD40),
        crate::platform::rel(0x807F_CD88),
        crate::platform::rel(0x807F_CCF8),
        crate::platform::rel(0x806E_37F0),
        crate::platform::rel(0x8082_E0A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E0F0),
        crate::platform::rel(0x807F_CD64),
        crate::platform::rel(0x807F_CD88),
        crate::platform::rel(0x807F_CD1C),
        crate::platform::rel(0x806E_37F0),
        crate::platform::rel(0x8082_E0E0),
    );
}

/// Destroys one registered `daLiftWaterWheel_c` state object.
///
/// # Original
/// `FUN_806E37F0`, `0x806E37F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e37f0_FUN_806e37f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_lift_water_wheel_state_806e37f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads one `lift_suisha` `ashiba` sub-block (accessor at the block base).
///
/// # Original
/// `FUN_806E3480`, `0x806E3480`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e3480_FUN_806e3480.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `block` - one `0xE0`-byte sub-block; accessor at `+0x00`, resource at
///   `+0x1C`, model at `+0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_suisha_807fcbcc` from `s_g3d_lift_suisha_brres_807fcbb4`,
/// binds the `s_lift_suisha_ashiba_807fcc04` pane at `+0x20` with priority
/// `0x20`, and releases the block accessor.
///
/// # Safety
/// `block` must point to a writable `0xE0`-byte block and the resource manager
/// must be initialised.
///
/// # Confidence
/// high - all three strings, the offsets and the bind call are explicit.
pub unsafe fn load_lift_water_wheel_block_806e3480(block: usize) {
    abi_call5!(
        0x8006_90C0,
        block,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_CBCCu32),
        crate::platform::rel(0x807F_CBB4u32)
    );
    DaLiftWaterWheelBlock::at(block).set_unk_1c(resource);

    let model = abi_call2!(0x8023_9E30, block + DaLiftWaterWheelBlock::OFFSET_UNK_1C, crate::platform::rel(0x807F_CC04u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        block + 0x20,
        model_slot.as_mut_ptr() as u32,
        block,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, block + 0x20);
    abi_call1!(0x8006_90E0, block);
}

// ---------------------------------------------------------------------------
// Wave 137: `0x806E` planner-bucket bodies (0x806E0720..0x806E9CF0)
// ---------------------------------------------------------------------------

/// Copies a three-float vector into the object at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_806e3380` at `0x806E3380` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3380_FUN_806e3380.c`
///
/// # Arguments
/// * `this` - destination object; the three floats land at `+0x60`.
/// * `src` - three consecutive `f32` values.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0x60`, `this+0x64` and `this+0x68`.
///
/// # Safety
/// `src..src+12` and `this+0x60..this+0x6C` must be readable/writable floats.
///
/// # Confidence
/// high - three `lfs`/`stfs` pairs; Ghidra prints the operands as `undefined4`,
/// but the raw words are float loads and stores.
pub unsafe fn copy_vec3_to_field_60_806e3380(this: usize, src: usize) {
    DaLiftWaterWheelPlank::at(this).set_unk_60(ActUnk806e3370Src::at(src).unk_0());
    platform::write_f32(this + DBase::OFFSET_OWNER_SET, DaLiftWaterWheelSrc::at(src).unk_4());
    DBase::at(this).set_kind_string(DaLiftWaterWheelSrc::at(src).unk_8().to_bits());
}

/// Tail-branches to [`load_lift_water_wheel_block_806e3480`].
///
/// # Original
/// - Ghidra: `FUN_806e3370` at `0x806E3370` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3370_thunk_FUN_806e3480.c`
///
/// # Arguments
/// * `block` - forwarded unchanged in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `block` must be live.
///
/// # Confidence
/// high - the body is the single tail branch `b 0x806E3480`.
pub unsafe fn forward_806e3370(block: usize) {
    load_lift_water_wheel_block_806e3480(block)
}

/// Resets one plank node transform from the node origin, with zero angles and a
/// unit scale.
///
/// # Original
/// - Ghidra: `FUN_806e33a0` at `0x806E33A0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e33a0_FUN_806e33a0.c`
///
/// # Arguments
/// * `this` - plank node; origin `+0x60..+0x68`, NW4R node `+0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a transform from `+0x60/+0x64/+0x68`, writes three zero rotation
/// halfwords, copies it and a `1.0` scale vector into the `+0x20` node through
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0`, then calls the node's `virtual
/// +0x14`.
///
/// # Safety
/// `this` must be live and `+0x20` a constructed NW4R node.
///
/// # Confidence
/// high - the origin fields, the zero angle array, the `0x807CBBF0 = 1.0` scale
/// word (Ghidra's `DAT_807cbbf0` locals), the setter order (`+0x16` to
/// `0x8016EDD0`, `+0x14` to `0x8016ECB0`, `+0x18` to `0x8016EEF0`) and the
/// `virtual +0x14` slot are literal.
pub unsafe fn update_lift_water_wheel_plank_model_806e33a0(this: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        DaLiftWaterWheelPlank::at(this).unk_60(),
        platform::read_f32(this + DBase::OFFSET_OWNER_SET),
        f32::from_bits(DBase::at(this).kind_string()),
        transform.as_mut_ptr() as u32,
    );

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    abi_call2!(
        0x8016_EDD0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(1) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_ECB0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(0) as *mut u16) as u32
    );
    abi_call2!(
        0x8016_EEF0,
        transform.as_mut_ptr() as u32,
        (angles.as_mut_ptr().add(2) as *mut u16) as u32
    );

    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_BBF0)),
        platform::read_f32(crate::platform::rel(0x807C_BBF0)),
        platform::read_f32(crate::platform::rel(0x807C_BBF0)),
    ]);
    abi_call2!(0x8016_A170, this + 0x20, transform.as_mut_ptr() as u32);
    abi_call2!(0x8016_A150, this + 0x20, scale.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, this + 0x20, 0);
    vmethod0(this + 0x20, 0x14);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e3910` at `0x806E3910` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3910_FUN_806e3910.c`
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
pub unsafe fn call_interface_slot_18_806e3910(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e3940` at `0x806E3940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3940_FUN_806e3940.c`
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
pub unsafe fn call_interface_slot_24_806e3940(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the main `lift_suisha` pane and then the four `ashiba` sub-blocks.
///
/// # Original
/// `FUN_806E2320`, `0x806E2320`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e2320_FUN_806e2320.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, four `0xE0`-byte sub-blocks from `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_suisha_807fcbcc` from `s_g3d_lift_suisha_brres_807fcbb4`,
/// binds the `_4line` pane at `+0x3F0`, releases the accessor and calls
/// [`build_lift_water_wheel_blocks_806e23e0`] to build the four `ashiba` sub-models.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the strings, pane, bind call and loop hand-off are explicit.
pub unsafe fn load_lift_water_wheel_resources_806e2320(actor: usize) {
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
        crate::platform::rel(0x807F_CBCCu32),
        crate::platform::rel(0x807F_CBB4u32)
    );
    DaLiftWaterWheel::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftWaterWheel::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x807F_CBD8u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
    crate::platform::in_frame(crate::platform::rel(0x806E_23E0u32), || build_lift_water_wheel_blocks_806e23e0(actor));
}

/// Builds the four `0xE0`-byte `ashiba` sub-blocks of the `lift_suisha`.
///
/// # Original
/// `FUN_806E23E0`, `0x806E23E0`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e23e0_FUN_806e23e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; the blocks start at `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`load_lift_water_wheel_block_806e3480`] for each block at `+0x430`, `+0x510`, `+0x5F0` and
/// `+0x6D0`, stopping before `+0x7B0`.
///
/// # Safety
/// The four blocks must be writable and the resource manager initialised.
///
/// # Confidence
/// high - the do/while bounds and `0xE0` stride are explicit.
pub unsafe fn build_lift_water_wheel_blocks_806e23e0(actor: usize) {
    let mut block = actor + 0x430;
    loop {
        crate::platform::in_frame(crate::platform::rel(0x806E_3480u32), || load_lift_water_wheel_block_806e3480(block));
        block += 0xE0;
        if block >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// `lift_suisha` rider-lift tail (0x806E20B0..0x806E2FD0)
//
// The class is the four-plank `lift_suisha` actor whose model loader is
// [`load_lift_water_wheel_resources_806e2320`]. Its planks live in an inline array of four `0xE0`-byte
// records from `+0x430` to `+0x7B0`; every helper below walks that same range.
// Per-plank layout observed in this cluster: `+0x00` accessor, `+0x1C`
// resource, `+0x20` model, `+0x6C` motion block, `+0x7C` collision node link,
// `+0xCC`/`+0xD0` current position, `+0xD4`/`+0xD8` previous position, `+0xDC`
// the 16-bit angle. The actor itself keeps the spawn position at
// `+0x8A8..+0x8B0`, the plank angle at `+0x8C4` and the tilt at `+0x8C6`.
// ---------------------------------------------------------------------------

/// Clears one `0xE0`-byte `lift_suisha` plank record.
///
/// # Original
/// - Ghidra: `FUN_806E20B0` at `0x806E20B0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e20b0_FUN_806e20b0.c`
///
/// # Arguments
/// * `plank` - one plank record; the accessor is the record base, the animation
///   block `+0x20`, the motion block `+0x6C`.
///
/// # Returns
/// The `plank` pointer, as the C returns `param_1`.
///
/// # Side effects
/// Zeroes `+0x1C` and initialises the accessor (`0x80069020`), the animation
/// block (`0x80169CD0`) and the motion block (`0x800DB130`).
///
/// # Safety
/// `plank` must point to a writable `0xE0`-byte record.
///
/// # Confidence
/// medium - every offset and callee is literal; the export prints
/// `func_0x80069020()` without the argument, and the pointer is restored from
/// the identical call shape used by the other constructors in this module.
pub unsafe fn construct_lift_water_wheel_plank_806e20b0(plank: usize) -> usize {
    // observed: `func_0x80069020();` loses its `this`; every other call to that
    // address in this file passes the object pointer.
    abi_call1!(0x8006_9020, plank);
    DaLiftWaterWheelPlank::at(plank).set_unk_1c(0);
    abi_call1!(0x8016_9CD0, plank + 0x20);
    abi_call1!(0x800D_B130, plank + 0x6C);
    plank
}

/// Destroys one `lift_suisha` plank record and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806E2100` at `0x806E2100` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2100_FUN_806e2100.c`
///
/// # Arguments
/// * `plank` - plank record to release, or `0`.
/// * `mode` - `> 0` also frees the storage through `0x802B9280`.
///
/// # Returns
/// The `plank` pointer.
///
/// # Side effects
/// Releases the motion block (`0x800DAE00`), the animation block
/// (`0x80169D20`) and the accessor (`0x80069060`), then frees when requested.
///
/// # Safety
/// `plank` must be a record produced by [`construct_lift_water_wheel_plank_806e20b0`] and must not be used
/// afterwards when `mode > 0`.
///
/// # Confidence
/// high - the guards, all three releases and the conditional free are literal.
pub unsafe fn destroy_lift_water_wheel_plank_806e2100(plank: usize, mode: i32) -> usize {
    if plank != 0 {
        if (plank as u32).wrapping_add(0x6C) != 0 {
            abi_call2!(0x800D_AE00, plank + 0x6C, 0);
        }
        // observed: the C repeats the `param_1 != 0` test before these two
        // calls; it cannot fail second time, so the test is folded.
        abi_call2!(0x8016_9D20, plank + 0x20, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, plank, 0xFFFF_FFFF);
        if mode > 0 {
            abi_call1!(0x802B_9280, plank);
        }
    }
    plank
}

/// Starts the `lift_suisha` actor: loads the model, seeds the plank angles and
/// selects the first state.
///
/// # Original
/// - Ghidra: `FUN_806E2180` at `0x806E2180` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2180_FUN_806e2180.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; state interface `+0x394`, spawn
///   position `+0x8A8..+0x8B0`, plank angle `+0x8C4`, tilt `+0x8C6`.
///
/// # Returns
/// `1`, the C's `return 1`.
///
/// # Side effects
/// Runs the model loader [`load_lift_water_wheel_resources_806e2320`], stores the spawn height from
/// `0x80068CE0(0x80429D48)`, calls the plank setup [`setup_lift_water_wheel_planks_806e2460`], the
/// paired-single angle pass `0x806E26B0`, the previous-position copy
/// [`snapshot_lift_water_wheel_planks_806e27a0`] and the offset apply [`apply_lift_water_wheel_offsets_806e2560`], copies two `+0x04`
/// bitfields to `+0x8C8`/`+0x8BC`, dispatches state event `0x8082E0F0`
/// (`0x8082E0B0` when bit `0x1C` is set) on `+0x394` and seeds
/// `+0x320`/`+0x324` from `0x807CBBD0`.
///
/// # Safety
/// `actor` must be live, the NW4R resource manager initialised and the
/// interface at `+0x394` valid.
///
/// # Confidence
/// medium - every store is literal; `0x80068CE0`'s meaning and the two
/// `0x807CBBD0` words are `// unknown:`, and `0x806E26B0` has no readable body.
pub unsafe fn start_lift_water_wheel_806e2180(actor: usize) -> u32 {
    // observed: the export prints `FUN_806e2320()` without the actor, but the
    // callee's own export uses `param_1` as the actor.
    crate::platform::in_frame(crate::platform::rel(0x806E_2320u32), || load_lift_water_wheel_resources_806e2320(actor));

    // observed 0x806E2198: r3 = the object pointer loaded from 0x80429D48;
    // 0x80068CE0 returns a double in f1, rounded by `frsp` for the height.
    let query = crate::platform::guest_fn!(0x8006_8CE0usize, fn(u32) -> f64);
    let height = query(platform::read_u32(0x8042_9D48)) as f32;
    DBaseActor::at(actor).pos().set_z(height);
    DaLiftWaterWheel::at(actor).set_spawn_x(DBaseActor::at(actor).pos().x());
    DaLiftWaterWheel::at(actor).set_spawn_y(DBaseActor::at(actor).pos().y());
    DaLiftWaterWheel::at(actor).set_spawn_z(height);
    DaLiftWaterWheel::at(actor).set_base_angle((0xF000 as u16) as i16);
    DaLiftWaterWheel::at(actor).set_tilt_delta(0);

    // observed: the export prints `FUN_806e2460(param_1)` and the callee takes
    // that word in `r3` (`mr r26,r3` after its prologue `bl`).
    crate::platform::in_frame(crate::platform::rel(0x806E_2460u32), || setup_lift_water_wheel_planks_806e2460(actor));
    // observed: the paired-single angle pass at 0x806E26B0 is not
    // reconstructable from this export; see the coverage doc.
    abi_call1!(crate::platform::rel(0x806E_26B0), actor);
    snapshot_lift_water_wheel_planks_806e27a0(actor);

    let flags = FBase::at(actor).params();
    let variant = (flags >> 0x1C) & 1;
    platform::write_u8(actor + DaLiftWaterWheel::OFFSET_USES_GEOMETRY, ((flags >> 0x14) & 1) as u8);
    DaLiftWaterWheel::at(actor).set_rider_gate(variant);
    if variant == 0 {
        vmethod1(actor + DaLiftWaterWheel::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_E0F0));
    } else {
        vmethod1(actor + DaLiftWaterWheel::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_E0B0));
    }

    crate::platform::in_frame(crate::platform::rel(0x806E_2560u32), || apply_lift_water_wheel_offsets_806e2560(actor));
    let idle = platform::read_u32(crate::platform::rel(0x807C_BBD0));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(idle));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(idle));
    1
}

/// Ground probe: tests one `(x, y)` pair.
///
/// # Original
/// - Ghidra: `FUN_806E2430` at `0x806E2430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2430_FUN_806e2430.c`
///
/// # Arguments
/// * `_actor` - unused by the body (`undefined4 param_1` in the C).
/// * `point` - two consecutive `f32` values, `x` then `y`.
///
/// # Returns
/// `0x80070BA0(x, y, 0) & 1`, i.e. the low bit of the collision query.
///
/// # Side effects
/// None beyond whatever `0x80070BA0` records.
///
/// # Safety
/// `point` must address two readable `f32` values.
///
/// # Confidence
/// medium - the query and mask are literal; the callee's role is
/// `// inferred:` from the two-coordinate prototype.
pub unsafe fn check_unit_type_bit_0_at_point_806e2430(_actor: usize, point: usize) -> u32 {
    call_f32x2_u32(
        0x8007_0BA0,
        ActUnk806e20b0Point::at(point).unk_0(),
        DaLiftWaterWheelPoint::at(point).unk_4(),
        0,
    ) & 1
}

/// Sets up the four `lift_suisha` planks: collision box, previous position and
/// angle slot.
///
/// # Original
/// - Ghidra: `FUN_806E2460` at `0x806E2460` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2460_FUN_806e2460.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` and `addi r28,r3,0x430` right after it consume the
///   incoming actor, and the epilogue `bl` passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the `lift_suisha` actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each plank: stores the `0x80429D28` byte at `+0xB6`, installs the
/// collision box `+0x6C` through `0x800DB180`, copies the actor's live position (`pos()` x and y)
/// into `+0xCC..+0xD8` and clears the plank angle `+0xDC`.
///
/// # Safety
/// `actor` must be live and its four planks writable.
///
/// # Confidence
/// medium - all offsets and the five-float call are literal; the two float
/// constants at `0x807CBBD0`/`0x807CBBD4` and the `0x807CBBD8`/`0x807CBBDC`
/// pair have unknown values, which is harmless because they are copied
/// verbatim.
pub unsafe fn setup_lift_water_wheel_planks_806e2460(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_b6(platform::read_u8(0x8042_9D28));
        // unknown: 0x800DB180 installs a collision box from five floats and
        // five words; the export does not name the operation.
        call_f64x5_u32x5(
            0x800D_B180,
            platform::read_f32(crate::platform::rel(0x807C_BBD0)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BBD0)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BBD4)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BBD8)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BBDC)) as f64,
            (plank + 0x6C) as u32,
            actor as u32,
            0,
            1,
            0,
        );

        let y = DBaseActor::at(actor).pos().y().to_bits();
        let x = DBaseActor::at(actor).pos().x().to_bits();
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_cc(f32::from_bits(x));
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_d0(f32::from_bits(y));
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_d4(x);
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_d8(y);
        DaLiftWaterWheelPlank::at(plank as usize).set_unk_dc(0);

        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Resets the motion block of every `lift_suisha` plank.
///
/// # Original
/// - Ghidra: `FUN_806E2510` at `0x806E2510` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2510_FUN_806e2510.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0(plank + 0x6C)` for each of the four planks.
///
/// # Safety
/// `actor` must be live and its planks writable.
///
/// # Confidence
/// high - the loop bounds and the single callee are explicit. The twin at
/// `0x806E2C50` has the identical body.
pub unsafe fn unlink_lift_water_wheel_records_806e2510(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        abi_call1!(0x800D_AED0, plank + 0x6C);
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Applies the stored `(x, y, z)` offset to every `lift_suisha` plank.
///
/// # Original
/// - Ghidra: `FUN_806E2560` at `0x806E2560` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2560_FUN_806e2560.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the stack triple `(plank + 0xCC, plank + 0xD0, actor + 0xB4)` and
/// passes it to `0x806E3380` once per plank.
///
/// # Safety
/// `actor` must be live; the callee reads three words from the stack triple.
///
/// # Confidence
/// high - the triple order and the loop are literal; the callee at
/// `0x806E3380` is still untranslated but only consumes the triple.
pub unsafe fn apply_lift_water_wheel_offsets_806e2560(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        let mut offset = crate::platform::GuestLocal::new( [
            DaLiftWaterWheelPlank::at(plank as usize).unk_cc().to_bits(),
            DaLiftWaterWheelPlank::at(plank as usize).unk_d0().to_bits(),
            DBaseActor::at(actor).pos().z().to_bits(),
        ]);
        abi_call2!(crate::platform::rel(0x806E_3380), plank, offset.as_mut_ptr());
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Advances each `lift_suisha` plank's motion block and re-applies its offset.
///
/// # Original
/// - Ghidra: `FUN_806E25D0` at `0x806E25D0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e25d0_FUN_806e25d0.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls motion virtual `+0x0C` on `plank + 0x6C`, then the same
/// `0x806E3380` offset apply as [`apply_lift_water_wheel_offsets_806e2560`].
///
/// # Safety
/// Each plank must hold a live motion object at `+0x6C` with a valid vtable.
///
/// # Confidence
/// high - the virtual slot, the triple and the loop bounds are literal.
pub unsafe fn advance_lift_water_wheel_planks_806e25d0(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        vmethod0(plank + 0x6C, 0x0C);
        let mut offset = crate::platform::GuestLocal::new( [
            DaLiftWaterWheelPlank::at(plank as usize).unk_cc().to_bits(),
            DaLiftWaterWheelPlank::at(plank as usize).unk_d0().to_bits(),
            DBaseActor::at(actor).pos().z().to_bits(),
        ]);
        abi_call2!(crate::platform::rel(0x806E_3380), plank, offset.as_mut_ptr());
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Destroys the sub-object of every `lift_suisha` plank.
///
/// # Original
/// - Ghidra: `FUN_806E2660` at `0x806E2660` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2660_FUN_806e2660.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806E33A0(plank)` for each of the four planks.
///
/// # Safety
/// `actor` must be live; the callee releases per-plank state.
///
/// # Confidence
/// high - the single callee and the loop bounds are explicit.
pub unsafe fn update_lift_water_wheel_plank_models_806e2660(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        abi_call1!(crate::platform::rel(0x806E_33A0), plank);
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Snapshots the current plank position into the previous-position words.
///
/// # Original
/// - Ghidra: `FUN_806E27A0` at `0x806E27A0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e27a0_FUN_806e27a0.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `plank + 0xD4` from `+0xCC` and `+0xD8` from `+0xD0` for each plank.
///
/// # Safety
/// `actor` must be live and its planks writable.
///
/// # Confidence
/// high - the two word copies and the loop bounds are literal.
pub unsafe fn snapshot_lift_water_wheel_planks_806e27a0(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        DaLiftWaterWheelPlank::at(plank).set_unk_d4(DaLiftWaterWheelPlank::at(plank as usize).unk_cc().to_bits());
        DaLiftWaterWheelPlank::at(plank).set_unk_d8(DaLiftWaterWheelPlank::at(plank as usize).unk_d0().to_bits());
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Quantises a 16-bit plank angle into one of four quarters.
///
/// # Original
/// - Ghidra: `FUN_806E27D0` at `0x806E27D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e27d0_FUN_806e27d0.c`
///
/// # Arguments
/// * `_actor` - unused by the body (`undefined4 param_1` in the C).
/// * `angle` - unsigned 16-bit angle widened to a word.
///
/// # Returns
/// `1` below `0x3556`, `0` below `0x4AAA`, `-1` below `0xB556`, and the sign of
/// the folded expression above that.
///
/// # Side effects
/// None.
///
/// # Safety
/// Pure arithmetic.
///
/// # Confidence
/// high - the three thresholds and the bit-exact tail are literal; the
/// truncation chain `byte`/`char` is reproduced with widening casts.
pub unsafe fn quantize_lift_water_wheel_angle_806e27d0(_actor: usize, angle: u32) -> i32 {
    if angle < 0x3556 {
        return 1;
    }
    if angle < 0x4AAA {
        return 0;
    }
    if angle < 0xB556 {
        return -1;
    }
    let mixed = (angle | 0xFFFF_3555).wrapping_sub(angle.wrapping_sub(0xCAAA) >> 1);
    ((mixed >> 31) as u8) as i8 as i32
}

/// Counts how many of the four plank-occupancy bytes are set.
///
/// # Original
/// - Ghidra: `FUN_806E2830` at `0x806E2830` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2830_FUN_806e2830.c`
///
/// # Arguments
/// * `_actor` - unused by the body (`undefined4 param_1` in the C).
/// * `occupied` - four consecutive flag bytes.
///
/// # Returns
/// The number of non-zero bytes in `0..4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `occupied` must address four readable bytes.
///
/// # Confidence
/// high - the four tests and the additive return are literal.
pub unsafe fn count_lift_water_wheel_occupied_806e2830(_actor: usize, occupied: usize) -> u8 {
    let mut count = (ActUnk806e20b0Occupied::at(occupied).unk_0() != 0) as u8;
    if ActUnk806e20b0Occupied::at(occupied).unk_1() != 0 {
        count += 1;
    }
    if ActUnk806e20b0Occupied::at(occupied).unk_2() != 0 {
        count += 1;
    }
    if ActUnk806e20b0Occupied::at(occupied).unk_3() == 0 {
        return count;
    }
    count + 1
}

/// Picks the angle of the single occupied plank that agrees with `side`.
///
/// # Original
/// - Ghidra: `FUN_806E2890` at `0x806E2890` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2890_FUN_806e2890.c`
///
/// # Arguments
/// * `_actor` - unused by the body (`undefined4 param_1` in the C).
/// * `occupied` - four occupancy bytes.
/// * `angles` - four 16-bit plank angles.
/// * `signs` - four signed selection bytes.
/// * `side` - the required sign; only entries whose `signs[i]` has the same
///   sign are eligible.
///
/// # Returns
/// The first eligible angle sign-extended, or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// All three arrays must be readable with four entries.
///
/// # Confidence
/// high - the sign tests and the return chain are literal; the C's two-pairs
/// pointer walk is the same as one index loop over four entries.
pub unsafe fn pick_lift_water_wheel_angle_806e2890(
    _actor: usize,
    occupied: usize,
    angles: usize,
    signs: usize,
    side: i8,
) -> i32 {
    let mut index = 0;
    while index < 4 {
        if platform::read_u8(occupied + index) != 0 && side != 0 {
            let sign = platform::read_u8(signs + index) as i8;
            if (side < 0 && sign < 0) || (side > 0 && sign > 0) {
                return platform::read_u16(angles + index * 2) as i16 as i32;
            }
        }
        index += 1;
    }
    0
}

/// Tests whether any plank is standing on ground at its angle-shifted position.
///
/// # Original
/// - Ghidra: `FUN_806E2B10` at `0x806E2B10` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2b10_FUN_806e2b10.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// `1` when a probe hits, `0` when all four planks miss.
///
/// # Side effects
/// Two [`check_unit_type_bit_0_at_point_806e2430`] probes per plank; nothing is stored.
///
/// # Safety
/// `actor` must be live and the collision world queryable.
///
/// # Confidence
/// medium - the probe pair and the loop are literal; the two constants at
/// `0x807CBBE4`/`0x807CBBE8` are read as floats with unknown values, and the
/// paired-single register saves in the export have no Rust equivalent.
pub unsafe fn test_lift_water_wheel_ground_806e2b10(actor: usize) -> u32 {
    let low = platform::read_f32(crate::platform::rel(0x807C_BBE8));
    let step = platform::read_f32(crate::platform::rel(0x807C_BBE4));
    let mut plank = actor + 0x430;
    loop {
        let mut probe = crate::platform::GuestLocal::new( [
            DaLiftWaterWheelPlank::at(plank as usize).unk_cc() - low,
            DaLiftWaterWheelPlank::at(plank as usize).unk_d0(),
        ]);
        if crate::platform::in_frame(crate::platform::rel(0x806E_2430u32), || check_unit_type_bit_0_at_point_806e2430(actor, probe.as_mut_ptr() as usize)) != 0 {
            return 1;
        }
        probe[0] += step;
        if crate::platform::in_frame(crate::platform::rel(0x806E_2430u32), || check_unit_type_bit_0_at_point_806e2430(actor, probe.as_mut_ptr() as usize)) != 0 {
            return 1;
        }
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            return 0;
        }
    }
}

/// Resets the motion block of every `lift_suisha` plank (twin of
/// [`unlink_lift_water_wheel_records_806e2510`]).
///
/// # Original
/// - Ghidra: `FUN_806E2C50` at `0x806E2C50` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2c50_FUN_806e2c50.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0(plank + 0x6C)` for each plank.
///
/// # Safety
/// `actor` must be live and its planks writable.
///
/// # Confidence
/// high - the body is byte-for-byte the same call loop as [`unlink_lift_water_wheel_records_806e2510`];
/// the two addresses are separate entries in `functions.tsv`.
pub unsafe fn unlink_lift_water_wheel_records_806e2c50(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        abi_call1!(0x800D_AED0, plank + 0x6C);
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Stops the motion block of every `lift_suisha` plank.
///
/// # Original
/// - Ghidra: `FUN_806E2CA0` at `0x806E2CA0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2ca0_FUN_806e2ca0.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80(plank + 0x6C)` for each plank.
///
/// # Safety
/// `actor` must be live and its planks writable.
///
/// # Confidence
/// high - the loop bounds and the callee differ from [`unlink_lift_water_wheel_records_806e2c50`] only by
/// address (`0x800DAE80` instead of `0x800DAED0`).
pub unsafe fn call_800dae80_on_lift_water_wheel_records_806e2ca0(actor: usize) {
    let mut plank = actor + 0x430;
    loop {
        abi_call1!(0x800D_AE80, plank + 0x6C);
        plank += 0xE0;
        if plank >= actor + DaLiftWaterWheel::OFFSET_UNK_7B0 {
            break;
        }
    }
}

/// Rebinds the `lift_suisha` model transform from the actor position and plank
/// angle.
///
/// # Original
/// - Ghidra: `FUN_806E2D00` at `0x806E2D00` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2d00_FUN_806e2d00.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; matrix `+0x7C`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Destroys the plank sub-objects ([`update_lift_water_wheel_plank_models_806e2660`]), builds the matrix at
/// `+0x7C` from `(x, y, z - 0x8042BB90 * 0x807CBBEC)`, applies the `+0x100`,
/// `+0x102` and `+0x8C4` angles, binds the matrix and the lazily initialised
/// scale record `0x8082E124`, and runs model virtual `+0x14`.
///
/// # Safety
/// `actor` must be live with an initialised model at `+0x3F0`.
///
/// # Confidence
/// medium - all stores and callees are literal; the export prints only the
/// matrix argument for `0x801C0BD0`, and the three position floats loaded
/// immediately before it are restored from the shared call shape used by
/// [`kazan_rock_rebuild_model_transform_806b1970`].
pub unsafe fn rebind_lift_water_wheel_model_806e2d00(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x806E_2660u32), || update_lift_water_wheel_plank_models_806e2660(actor));

    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let z = DBaseActor::at(actor).pos().z()
        - platform::read_f32(0x8042_BB90) * platform::read_f32(crate::platform::rel(0x807C_BBEC));
    // observed: the C prints `func_0x801c0bd0(param_1 + 0x7c)`; the three
    // position floats are stored to the stack immediately before the call.
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + DBaseActor::OFFSET_MATRIX) as u32);

    // observed: each angle setter receives a pointer to one halfword copy.
    let mut angle_x = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().x() as u16]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr());
    let mut angle_y = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().y() as u16]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr());
    let mut angle_z = crate::platform::GuestLocal::new( [DaLiftWaterWheel::at(actor).base_angle() as u16]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr());

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    if platform::read_u8(crate::platform::rel(0x8082_E120)) == 0 {
        let one = platform::read_u32(crate::platform::rel(0x807C_BBF0));
        platform::write_u32(crate::platform::rel(0x8082_E124), one);
        platform::write_u32(crate::platform::rel(0x8082_E128), one);
        platform::write_u32(crate::platform::rel(0x8082_E12C), one);
        platform::write_u8(crate::platform::rel(0x8082_E120), 1);
    }
    abi_call2!(0x8016_A150, actor + 0x3F0, crate::platform::rel(0x8082_E124u32));
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
    vmethod0(actor + 0x3F0, 0x14);
}

/// Steps the `lift_suisha` tilt toward zero by four units.
///
/// # Original
/// - Ghidra: `FUN_806E2E10` at `0x806E2E10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2e10_FUN_806e2e10.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; tilt `+0x8C6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `+4` to a negative tilt (clamping at `0`) or `-4` to a positive one
/// (clamping at `0`) and stores the halfword back.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches and both clamps are literal.
pub unsafe fn step_lift_water_wheel_tilt_806e2e10(actor: usize) {
    let mut tilt = DaLiftWaterWheel::at(actor).tilt_delta() as i32;
    if tilt < 0 {
        tilt += 4;
        if tilt > 0 {
            tilt = 0;
        }
    } else {
        tilt -= 4;
        if tilt < 0 {
            tilt = 0;
        }
    }
    DaLiftWaterWheel::at(actor).set_tilt_delta((tilt as u16) as i16);
}

/// Picks the angle of the plank a `lift_suisha` rider should stand on.
///
/// Walks the four planks at `+0x430..+0x7B0` (stride `0xE0`). For every plank
/// the linked list at `plank + 0x7C` is scanned for an owner whose `+0x38C`
/// byte is `1` or `2`; the last such node wins and contributes the plank angle
/// `+0xDC`, an occupancy flag and [`quantize_lift_water_wheel_angle_806e27d0`]'s classification byte.
///
/// # Original
/// - Ghidra: `FUN_806e2950` at `0x806E2950` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2950_FUN_806e2950.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; planks `+0x430..+0x7B0`.
/// * `out` - writable `u16` receiving the chosen angle.
///
/// # Returns
/// `1` when exactly one plank is occupied (its angle is stored) or when the
/// occupied planks' signs sum to a non-zero value; the angle is then taken
/// from the first plank on that side through [`pick_lift_water_wheel_angle_806e2890`]; `0` otherwise.
///
/// # Side effects
/// Writes `*out` on success; otherwise the four-element stack arrays are
/// discarded.
///
/// # Safety
/// `actor` must be live, `out` writable, and every plank's `+0x7C` chain must
/// be a valid list of nodes with a readable `+4` owner.
///
/// # Confidence
/// high - the four-iteration plank walk, the `(kind - 1) <= 1` unsigned test,
/// the `lha`/`sth` `+0xDC` copy and the `lhax` index scaling were checked
/// against the raw words. The export's `func_0x802dcd5c`/`func_0x802dcda8`
/// pair is the `_savegpr`/`_restgpr` pair and is omitted.
pub unsafe fn pick_lift_water_wheel_rider_angle_806e2950(actor: usize, out: usize) -> u32 {
    let mut occupied = crate::platform::GuestLocal::new( [0u8; 4]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 4]);
    let mut signs = crate::platform::GuestLocal::new( [0u8; 4]);

    let mut slot = 0usize;
    while slot < 4 {
        let plank = actor + 0x430 + slot * 0xE0;
        let mut node = DaLiftWaterWheelPlank::at(plank as usize).unk_7c() as usize;
        while node != 0 {
            let owner = DaLiftWaterWheelNode::at(node).unk_4() as usize;
            let kind = DActor::at(owner).kind();
            if kind == 1 || kind == 2 {
                angles[slot] = DaLiftWaterWheelPlank::at(plank as usize).unk_dc();
                occupied[slot] = 1;
                signs[slot] = quantize_lift_water_wheel_angle_806e27d0(actor, angles[slot] as u32) as u8;
            }
            node = DaLiftWaterWheelNode::at(node).unk_c() as usize;
        }
        slot += 1;
    }

    let count = count_lift_water_wheel_occupied_806e2830(actor, occupied.as_ptr() as usize);
    if count == 1 {
        let mut index = 0usize;
        while index < 4 {
            if occupied[index] != 0 {
                platform::write_u16(out, angles[index]);
                return 1;
            }
            index += 1;
        }
    } else if count > 1 {
        let mut sum = 0i8;
        if occupied[0] != 0 {
            sum = signs[0] as i8;
        }
        let mut index = 1usize;
        while index < 4 {
            if occupied[index] != 0 {
                sum = sum.wrapping_add(signs[index] as i8);
            }
            index += 1;
        }
        if sum != 0 {
            let angle = pick_lift_water_wheel_angle_806e2890(
                actor,
                occupied.as_ptr() as usize,
                angles.as_ptr() as usize,
                signs.as_ptr() as usize,
                sum,
            );
            platform::write_u16(out, angle as u16);
            return 1;
        }
    }
    0
}

/// Rebuilds the four `0xE0`-stride plank nodes at `+0x430` from the `+0x8C4`
/// base angle.
///
/// # Original
/// - Ghidra: `FUN_806e26b0` at `0x806E26B0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e26b0_FUN_806e26b0.c`
///
/// # Arguments
/// * `this` - lift actor; base angle `+0x8C4`, anchor `+0xAC`/`+0xB0`, plank
///   nodes from `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four nodes it stores `48.0 * cos` at `+0xCC` and `48.0 * sin`
/// at `+0xD0`, copies the un-translated pair to `+0xB8`/`+0xBC`, adds the actor
/// anchor to `+0xCC`/`+0xD0`, and records the sample angle at `+0xDC`. The
/// angle advances by `0x4000` per node.
///
/// # Safety
/// `this` must be live; the four nodes at `+0x430..+0x7B0` must be writable.
///
/// # Confidence
/// high - `0x807CBBE4 = 48.0`, `0x807CBBE0 = 0.00390625`, the `0x430`/`0x7B0`
/// bounds, the `0xE0` stride, the `0x4000` step and the field offsets are
/// literal. The GQR noise in the export is the usual `psq_l ...,1,3` halfword
/// decode: `value as u16 as f32`, and the register helpers `0x802DCD70`/
/// `0x802DCDBC` are omitted.
pub unsafe fn rebuild_lift_water_wheel_planks_806e26b0(this: usize) {
    let mut angle = DaLiftWaterWheel::at(this).base_angle() as u16;
    let mut node = this + 0x430;
    let end = this + DaLiftWaterWheel::OFFSET_UNK_7B0;
    while node < end {
        let radians = angle as f32 * 0.00390625;
        let cosine = f32_of_f32(0x8023_7C40, radians) * 48.0;
        DaLiftWaterWheelNode::at(node as usize).set_unk_cc(cosine);
        let sine = f32_of_f32(0x8023_7BD0, radians) * 48.0;
        DaLiftWaterWheelNode::at(node as usize).set_unk_d0(sine);
        DaLiftWaterWheelNode::at(node).set_unk_b8(DaLiftWaterWheelNode::at(node as usize).unk_cc());
        DaLiftWaterWheelNode::at(node as usize).set_unk_bc(sine);
        DaLiftWaterWheelNode::at(node).set_unk_cc(DaLiftWaterWheelNode::at(node as usize).unk_cc() + DBaseActor::at(this).pos().x());
        DaLiftWaterWheelNode::at(node as usize).set_unk_d0(sine + DBaseActor::at(this).pos().y());
        DaLiftWaterWheelNode::at(node as usize).set_unk_dc(angle);
        node += 0xE0;
        angle = angle.wrapping_add(0x4000);
    }
}

/// Steers the `lift_suisha` plank tilt from the probe angle returned by
/// [`pick_lift_water_wheel_rider_angle_806e2950`].
///
/// # Original
/// - Ghidra: `FUN_806e2e40` at `0x806E_2E40` (272 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2e40_FUN_806e2e40.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; tilt halfword `+0x8C6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the rider probe; when it reports no plank ([`step_lift_water_wheel_tilt_806e2e10`] is still
/// called) the tilt is decayed. Otherwise the probe angle is shifted by
/// `+0x4000` and, depending on which quarter it lands in, the tilt is stepped
/// `+12`/`-12` or replaced by the reflection `-angle` clamped at `-/+0x48`.
///
/// # Safety
/// `actor` must be live; every plank in the `+0x430..+0x7B0` block must be
/// readable by [`pick_lift_water_wheel_rider_angle_806e2950`].
///
/// # Confidence
/// high - the four `(angle + offset) & 0xFFFF` windows, the `extsh`-based
/// quarter test and both reflection arms were checked against the raw words.
/// The export's `local_18[0]` stores are dead (nothing re-reads the probe
/// buffer), so only the first element is used. Ghidra adds `0x4048`/`0x3FB8`
/// to the buffer slot in the reflection test; the raw `addi` uses the plain
/// `+0x48`/`-0x48` on `iVar2`, which is what is reproduced here.
pub unsafe fn steer_lift_water_wheel_tilt_806e2e40(actor: usize) {
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(8, [0u16; 1]);
    if crate::platform::call2(
        crate::platform::rel(0x806E_2950usize),
        actor as u32,
        probe.as_mut_ptr() as u32,
    ) == 0
    {
        step_lift_water_wheel_tilt_806e2e10(actor);
        return;
    }

    let shifted = probe[0].wrapping_add(0x4000) as i16;
    let angle = shifted as i32;
    probe[0] = shifted as u16;

    if ((angle + 0x7DFF) as u32 & 0xFFFF) < 0x7BFF {
        let tilt = DaLiftWaterWheel::at(actor).tilt_delta() as i32;
        DaLiftWaterWheel::at(actor).set_tilt_delta(((tilt + 0xC) as u16) as i16);
        step_lift_water_wheel_tilt_806e2e10(actor);
    } else if ((angle - 0x201) as u32 & 0xFFFF) < 0x7BFF {
        let tilt = DaLiftWaterWheel::at(actor).tilt_delta() as i32;
        DaLiftWaterWheel::at(actor).set_tilt_delta(((tilt - 0xC) as u16) as i16);
        step_lift_water_wheel_tilt_806e2e10(actor);
    } else if ((angle - 0x7E00) as u32 & 0xFFFF) < 0x401 {
        step_lift_water_wheel_tilt_806e2e10(actor);
    } else {
        let tilt = DaLiftWaterWheel::at(actor).tilt_delta() as i32;
        if ((tilt + 0x48) as u32 & 0xFFFF) < 0x91 {
            let next = if angle < 0 {
                let test = angle + 0x48;
                if (test as i16) > 0 {
                    0x48 - test
                } else {
                    0x48
                }
            } else {
                let test = angle - 0x48;
                if (test as i16) < 0 {
                    -0x48 - test
                } else {
                    -0x48
                }
            };
            DaLiftWaterWheel::at(actor).set_tilt_delta((next as u16) as i16);
        }
    }
}

/// State `NoDisp`, entry: copies the three words at `0x807FCBEC` to `+0x7B0`
/// and resets the planks (tail call of `0x806E2C50`).
///
/// # Original
/// - Address: `0x806E2F50` (`d_basesNP`), 32 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_lift_water_wheel_initialize_state_no_disp(this: usize) {
    let table: usize = crate::platform::rel(0x807F_CBEC);
    let first = crate::platform::read_u32(table);
    let second = crate::platform::read_u32(table + 4);
    crate::platform::write_u32(this + 0x7B4, second);
    crate::platform::write_u32(this + 0x7B0, first);
    crate::platform::write_u32(this + 0x7B8, crate::platform::read_u32(table + 8));
    unlink_lift_water_wheel_records_806e2c50(this);
}
