//! `daLiftWaterWheel_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Restores the `lift_suisha` spawn position, clears the tilt and re-binds the
/// model.
///
/// # Original
/// - Ghidra: `FUN_806E2FD0` at `0x806E2FD0` (172 bytes)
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
/// `0x800C10F0`/`0x800C1580`. Then stops the planks ([`fn_806e2ca0`]) and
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
pub unsafe fn fn_806e2fd0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x8A8)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x8AC)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x8B0)));
    platform::write_u16(actor + 0x8C4, 0xF000);
    platform::write_u16(actor + 0x8C6, 0);

    if platform::read_u8(actor + 0x8C8) != 0 {
        let position = crate::platform::GuestLocal::new( [
            platform::read_u32(actor + 0x8A8),
            platform::read_u32(actor + 0x8AC),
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

    crate::platform::in_frame(crate::platform::rel(0x806E_2CA0u32), || fn_806e2ca0(actor));

    // unknown: the three words installed at +0x7B0..+0x7B8 form the animation
    // handle record; the export only names the source addresses.
    let first = platform::read_u32(crate::platform::rel(0x807F_CBF8));
    platform::write_u32(actor + 0x7B4, platform::read_u32(crate::platform::rel(0x807F_CBFC)));
    platform::write_u32(actor + 0x7B0, first);
    platform::write_u32(actor + 0x7B8, platform::read_u32(crate::platform::rel(0x807F_CC00)));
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
pub unsafe fn fn_806e3090(this: usize) {
    if platform::read_u32(this + 0x8BC) != 0 {
        let mask = platform::read_u32(0x8042_A078) as usize;
        // observed: the upper mask word is tested against `+0x35C` first.
        let hit = (platform::read_u32(mask + 4) & platform::read_u32(this + 0x35C)) != 0
            || (platform::read_u32(mask) & platform::read_u32(this + 0x358)) != 0;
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
    let angle0 = platform::read_u16(this + 0x8C4) as i16;
    let geo = platform::read_u8(this + 0x8C8);

    abi_call1!(crate::platform::rel(0x806E_2E40), this);

    let mut delta = platform::read_u16(this + 0x8C6) as i16;
    if delta < -256 {
        platform::write_u16(this + 0x8C6, 0xFF00);
        delta = -256;
    } else if delta > 256 {
        platform::write_u16(this + 0x8C6, 0x0100);
        delta = 256;
    }

    let angle = (platform::read_u16(this + 0x8C4) as i16).wrapping_add(delta);
    platform::write_u16(this + 0x8C4, angle as u16);

    // observed: `fmuls f2,f2,f3` (0x807CBBD4 * -delta) first, then
    // `fmuls f1,f1,f2` (0x807CBBF4 * that), then `fdivs`.
    let step = platform::read_f32(crate::platform::rel(0x807C_BBF4))
        * (platform::read_f32(crate::platform::rel(0x807C_BBD4)) * -(delta as f32))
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

    if platform::read_u32(this + 0x8C0) != 0 {
        platform::write_u32(this + 0x8C0, platform::read_u32(this + 0x8C0) - 1);
    }
    abi_call1!(crate::platform::rel(0x806E_26B0), this);
    let blocked = abi_call1!(crate::platform::rel(0x806E_2B10), this) != 0;

    if blocked {
        platform::write_u16(this + 0x8C4, angle0 as u16);
        platform::write_u16(this + 0x8C6, 0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(saved[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(saved[1]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(saved[2]);
        abi_call1!(crate::platform::rel(0x806E_26B0), this);
        if geo != 0 {
            let back = crate::platform::GuestLocal::at_frame(0x18, [saved[0], saved[1]]);
            abi_call2!(0x800C_12D0, this + 0x7BC, back.as_ptr());
        }
        if platform::read_u32(this + 0x8C0) == 0
            && platform::read_u32(this + 0x8B8) == 0
            && platform::read_f32(this + 0x8B4) != platform::read_f32(crate::platform::rel(0x807C_BBD0))
        {
            platform::write_u32(this + 0x8C0, 16);
            // observed: `r1 + 0x10`, two floats written by 0x8006A4B0.
            let mut out = crate::platform::GuestLocal::at_frame(0x10, [0u8; 8]);
            abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2B4u32,
                out.as_mut_ptr(),
                0u32
            );
        }
        platform::write_u32(this + 0x8B8, 1);
    } else {
        platform::write_u32(this + 0x8B8, 0);
    }

    let delta = platform::read_u16(this + 0x8C6) as i16;
    platform::write_f32(this + 0x8B4, delta as f32);
    if delta != 0 && platform::read_u32(this + 0x8B8) == 0 {
        // observed: `r1 + 8`.
        let mut out = crate::platform::GuestLocal::at_frame(8, [0u8; 8]);
        abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + 0xAC);
        abi_call6!(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x2B3u32,
            platform::read_u32(this),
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
pub unsafe fn fn_806e3630() {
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
pub unsafe fn fn_806e37f0(state: usize, free: i32) -> usize {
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
pub unsafe fn fn_806e3480(block: usize) {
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
    platform::write_u32(block + 0x1C, resource);

    let model = abi_call2!(0x8023_9E30, block + 0x1C, crate::platform::rel(0x807F_CC04u32));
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
pub unsafe fn fn_806e3380(this: usize, src: usize) {
    platform::write_f32(this + 0x60, platform::read_f32(src));
    platform::write_f32(this + 0x64, platform::read_f32(src + 4));
    platform::write_f32(this + 0x68, platform::read_f32(src + 8));
}

/// Tail-branches to [`fn_806e3480`].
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
pub unsafe fn fn_806e3370(block: usize) {
    fn_806e3480(block)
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
pub unsafe fn fn_806e33a0(this: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0x60),
        platform::read_f32(this + 0x64),
        platform::read_f32(this + 0x68),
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
pub unsafe fn fn_806e3910(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_806e3940(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
