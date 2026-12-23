//! `daEnBeansKuribo_c`: 29 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Turn step: sets the side-dependent speed and rewinds the animation.
///
/// # Original
/// - Ghidra: `FUN_80a0e190` at `0x80A0E190` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e190_FUN_80a0e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x348` side byte, `+0x584` animation
///   holder, `+0x5F0`/`+0x60C` counters, `+0x500` timer.
///
/// # Side effects
/// Writes `+0xE8` (positive or negated `0x80B34DC0`), rewinds `+0x584`, clears
/// `+0x5F0`, `+0x60C` and `+0x500`.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - the side test, the negation and the four stores are literal.
pub unsafe fn da_en_beans_kuribo_initialize_state_walk(actor: usize) {
    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(EN112_DAT_80B34DC0)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-read_f32(crate::platform::rel(EN112_DAT_80B34DC0)));
    }
    call2_f64(
        EN112_FN_801680E0,
        read_f32(crate::platform::rel(EN112_DAT_80B2AD58)) as f64,
        (actor + 0x584) as u32,
    );
    crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_5f0(0);
    crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_60c(0);
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0);
}

/// Walk step: counts three ground contacts before the long pause.
///
/// After the two base updates the `+0x1EC` ground query decides: on contact the
/// actor either re-arms the side query when `+0x60C` was set (and leaves when
/// the side changed), or advances `+0x5F0`; the third contact writes
/// `0x80B34DC8`, clears the counter and arms the `0x3C` timer at `+0x500`.
/// A second query through `0x8006FA40` can also leave the state. The body then
/// commits the holder and snaps the position.
///
/// # Original
/// - Ghidra: `FUN_80a0e220` at `0x80A0E220` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e220_FUN_80a0e220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x45D` blocks the counter.
///
/// # Side effects
/// Writes `+0xEC`, `+0x5F0`, `+0x500`, `+0x60C`; may switch state twice.
///
/// # Safety
/// `actor + 0x1EC` must be a live sub-object and the vtable valid.
///
/// # Confidence
/// medium - the flow is literal; the state and side roles are inferred.
pub unsafe fn da_en_beans_kuribo_execute_state_walk(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(EN112_FN_800955F0, actor as u32);

    if call1(EN112_FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(EN112_DAT_80B2AD18) as usize));
        if crate::game::layouts::DaEnBeansKuribo::at(actor as usize).unk_60c() != 0 {
            let side = call2(EN112_FN_80096240, actor as u32, (actor + 0xAC) as u32);
            crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_60c(0);
            if crate::game::layouts::DActor::at(actor as usize).facing() as u32 != side {
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EE58));
                return;
            }
        }
        if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 && platform::read_u8(actor + 0x45D) == 0 {
            let count = (crate::game::layouts::DaEnBeansKuribo::at(actor as usize).unk_5f0() as i32) + 1;
            crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_5f0((count) as u32);
            if count < 3 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(EN112_DAT_80B34DC4) as usize));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(EN112_DAT_80B34DC8) as usize));
                crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_5f0(0);
                crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x3C);
                crate::game::layouts::DaEnBeansKuribo::at(actor as usize).set_unk_60c(1);
            }
        }
    }

    if call2(EN112_FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EE58));
    }
    fn_80a0def0(actor);
    call3_f64(
        EN112_FN_80097170,
        read_f32(crate::platform::rel(EN112_DAT_80B2AD5C)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}

/// Idle/slide step built from the same pieces as the walk step.
///
/// # Original
/// - Ghidra: `FUN_80a0e3b0` at `0x80A0E3B0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e3b0_FUN_80a0e3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Runs both base updates, the [`fn_80a0e0f0`] ground query, the
/// `0x80097B30` band test, the holder commit and the position snap; may switch
/// to `0x80B6EE18`.
///
/// # Safety
/// The `+0x1EC` and `+0x544` sub-objects must be live.
///
/// # Confidence
/// medium - the calls are literal; the band test's two data words are not
/// identified by the export.
pub unsafe fn da_en_beans_kuribo_execute_state_turn(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(EN112_FN_800955F0, actor as u32);
    platform::in_frame(crate::platform::rel(0x80A0_E0F0u32), || fn_80a0e0f0(actor));
    if call3(
        FN_80097B30,
        actor as u32,
        EN112_DAT_8042C1A4 as u32,
        EN112_DAT_8042C1A8 as u32,
    ) != 0
    {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EE18));
    }
    fn_80a0def0(actor);
    call3_f64(
        EN112_FN_80097170,
        read_f32(crate::platform::rel(EN112_DAT_80B2AD5C)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}

/// Re-arms the pad block after comparing the owning player's height with a
/// probe position.
///
/// # Original
/// - Ghidra: `FUN_80a0e450` at `0x80A0E450` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e450_FUN_80a0e450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x614` is the signed player index, `+0x5E8` the
///   running minimum height difference, `+0x610` the pad word, `+0x5EC` and
///   `+0x5F4..+0x608` the timer/velocity block, `+0x148` the collision area.
///
/// # Side effects
/// Unregisters the collision area, stores the smaller of two absolute height
/// differences in `+0x5E8`, re-queries the pad, zeroes the eight tail fields
/// and calls `0x80A0E160`.
///
/// # Safety
/// `0x8005F900` must resolve for the stored player index and the returned
/// actor's class vtable must be live.
///
/// # Confidence
/// high - the two absolute differences, the smaller-of comparison, the pad
/// query and the eight unconditional stores are literal; the dead stack copies
/// of the position are not reproduced.
pub unsafe fn da_en_beans_kuribo_initialize_state_around(this: usize) {
    call1(W132_FN_8008C380, (this + 0x148) as u32);

    // observed: `lbz` + `extsb` of `+0x614`, then `0x8005F900(index)`.
    let index = (crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_614() as i8) as i32 as u32;
    let player = call1(W132_FN_8005F900, index) as usize;

    let player_y = read_f32(player + 0xB0);
    let mut best = (player_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y()).abs();
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(best);

    // observed: the `+0x3C0` slot of the player's class vtable (`+0x60`) is
    // called with `r3 = player`.
    let vtable = platform::read_u32(player + 0x60) as usize;
    let probe = call1(platform::read_u32(vtable + 0x3C0) as usize, player as u32) as usize;
    let near = ((read_f32(probe + 4) - read_f32(crate::platform::rel(W133_DAT_80B2AD10))) - player_y).abs();
    if best >= near {
        best = near;
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(best);
    }

    let pad = call3(
        W133_FN_80076D70,
        platform::read_u32(W133_PTR_80429DC0),
        platform::read_u32(this),
        index,
    );
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_610(pad as u16);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_615(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5ec(read_f32(crate::platform::rel(W133_DAT_80B2AD60)));
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_612(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5f4(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5f8(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5fc(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_600(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_604(0);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_608(0);

    call1(crate::platform::rel(W133_FN_80A0E160), this as u32);
}

// --- 124a. `daEnBeansKuribo_c` orbit/hop step -------------------------------

/// Runs the `daEnBeansKuribo_c` hop integrator and orbit placement.
///
/// The hop height `+0x5E8` is integrated by `+0x5EC` and ping-pongs between the
/// player-relative ceiling `|probe.y - 4.0 - player.y|` and the `0.0` floor; a
/// bounce flips `+0x615` and negates the velocity. The actor is then placed on
/// an eight-unit circle around the player using the `+0x612` orbit angle, both
/// `+0x102` and `+0x612` advancing by `0x400` per frame. A contact-mode word
/// derived from the player scratch word (`< 4` -> 1, `4..=8` -> 2, `> 8` -> 3)
/// feeds the pad claim, and a non-zero flag word drives the side byte, the
/// animation pose push and the release path.
///
/// # Original
/// - Ghidra: `FUN_80a0e580` at `0x80A0E580` (968 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e580_FUN_80a0e580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBeansKuribo_c` actor; `+0x000` is the owner handle,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x100/0x102/0x104` the `s16` angles,
///   `+0x348` the side byte, `+0x510` the animation holder, `+0x5E8` the hop
///   height, `+0x5EC` the hop velocity, `+0x5F4` the pad counter, `+0x610` the
///   pad id (`0xFFFF` = none), `+0x612` the orbit angle, `+0x614` the `s8`
///   player slot and `+0x615` the hop-direction flip.
///
/// # Side effects
/// Writes the position, the angles, `+0x348`, `+0x5E8`/`+0x5EC`, `+0x5F4`,
/// `+0x610`, `+0x612` and `+0x615`; plays cues `0x1FC` and `0x1FA`; may claim
/// and release a stage pad and push one animation pose.
///
/// # Safety
/// The player slot must be live (the body dereferences the player's vtable and
/// position without a null test), and the two manager globals plus the player
/// vtable slots `0x3C0`/`0x3D4` must be valid.
///
/// # Confidence
/// high - the hop ping-pong, the `0x400` orbit steps, the `8.0` radius, the
/// three-band contact word and every call argument are literal in the export;
/// the two `qr3` loads are the pinned u16 widening.
pub unsafe fn da_en_beans_kuribo_execute_state_around(this: usize) {
    let owner = platform::read_u32(this);
    let slot = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_614() as i8;
    let player = call1(FN_8005F900, slot as i32 as u32) as usize;
    let px = read_f32(player + 0xAC);
    let py = read_f32(player + 0xB0);
    let pz = read_f32(player + 0xB4);

    // 1. hop integrator + target height.
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5e8() + crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5ec());
    // observed: `lwz r12,0x60(r3)`: the actor's vtable at `+0x60`.
    let probe = w144_actor_vcall(player as u32, 0x3C0) as usize;
    let qy = read_f32(probe + 4) - read_f32(crate::platform::rel(W142_F32_80B2AD10));
    let dy = (qy - py).abs();
    let hop = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5e8();
    if hop >= dy {
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(dy);
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_615(crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_615() ^ 1);
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5ec(-crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5ec());
    } else if hop < read_f32(crate::platform::rel(W142_F32_80B2AD18)) {
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(read_f32(crate::platform::rel(W142_F32_80B2AD18)));
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_615(crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_615() ^ 1);
        crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5ec(-crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5ec());
    }

    // 2. orbit around the player.
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(0x400) as u16) as i16);
    let orbit = (crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_612() as i16).wrapping_add(0x400);
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_612(orbit as u16);
    let a = w142_qr3_u16(this + 0x612) * read_f32(crate::platform::rel(W142_F32_80B2AD64));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(px + read_f32(crate::platform::rel(W142_F32_80B2AD68)) * w141_cos16(a));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(py + crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5e8());
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(pz + read_f32(crate::platform::rel(W142_F32_80B2AD68)) * w141_sin16(a));

    // 3. contact mode, pad bookkeeping and the touch cue.
    let scratch = call1(W142_FN_80057CC0, player as u32);
    let mode = if scratch.wrapping_sub(4) < 5 {
        2
    } else if (scratch as i32) > 8 {
        3
    } else {
        1
    };
    let _ = call1(W142_FN_80057C40, player as u32);
    // observed: `0x8006A4B0` fills two floats at `r1+0x18` (and later at
    // `r1+0x10`), the original's own slots.
    let pos = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0f32; 2]);
    call2(FN_8006A4B0, pos.as_mut_ptr() as u32, (this + 0xAC) as u32);
    let _ = call5(
        FN_80198660,
        platform::read_u32(DAT_80429D5C),
        0x1FC,
        owner,
        pos.as_mut_ptr() as u32,
        0,
    );

    // 4. flag word.
    let mut flags = 0u32;
    if call2(FN_80056CF0, player as u32, 4) != 0 {
        flags = 3;
    }
    let world = call1(FN_8013AAA0, player as u32);
    if world != 0 && call2(FN_80056CF0, world, 0x2B) != 0 {
        flags = 1;
    }
    if call2(FN_80056CF0, player as u32, 0x1D) != 0 {
        flags = 1;
    }
    if call1(W110_FN_8005E780, (player + 0xEA4) as u32) != 0
        || platform::in_frame(crate::platform::rel(0x80A0_DF00u32), || fn_80a0df00(this, player)) != 0
    {
        let pad = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_610() as u32;
        if call5(
            W142_FN_80076DC0,
            platform::read_u32(W142_PTR_80429DC0),
            owner,
            scratch,
            pad,
            slot as i32 as u32,
        ) != 0
        {
            flags = 1;
        } else {
            let count = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5f4();
            crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5f4(count.wrapping_add(1));
            if (count.wrapping_add(1) as i32) >= mode {
                flags = 1;
            }
        }
    }

    if w144_actor_vcall(player as u32, 0x3D4) != 0 {
        flags = 2;
    }
    if flags == 0 {
        fn_80a0def0(this);
        return;
    }

    // 5. side byte, pose push and release.
    crate::game::layouts::DActor::at(this as usize).set_facing(if crate::game::layouts::DBaseActor::at(this as usize).pos().x() >= px { 0 } else { 1 });
    platform::in_frame(crate::platform::rel(0x80A0_DCC0u32), || fn_80a0dcc0(this, player));
    if flags == 2 {
        let anim = call2(
            EN84_FN_8009F710,
            (this + 0x510) as u32,
            call1(W103_FN_8009F630, player as u32),
        );
        let _ = call6_f64x2(
            FN_800E20A0,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            this as u32,
            anim,
            slot as i32 as u32,
        );
    }
    let pos = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 2]);
    call2(FN_8006A4B0, pos.as_mut_ptr() as u32, (this + 0xAC) as u32);
    let _ = call4(FN_80197F00, platform::read_u32(DAT_80429D5C), 0x1FA, pos.as_mut_ptr() as u32, 0);
    let pad = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_610();
    if pad != 0xFFFF {
        let _ = call2(W142_FN_80076FB0, platform::read_u32(W142_PTR_80429DC0), pad as u32);
    }
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_610(0xFFFF);
    fn_80a0def0(this);
}


// ===========================================================================
// 2. State tables
//
// Every function below runs once during module/actor initialisation and leaves
// its records in the global list at 0x80B6E500. Ghidra emits a call to
// 0x802DCDxx at the start and end of each table; those are the *prologue and
// epilogue save blocks* of the function itself (the C bodies only spill
// r22..r31), not real calls, so they are omitted here.
// ===========================================================================

/// Registers the four `daEnBeansKuribo_c` (bean Goomba) states.
///
/// States, in link order: `Walk`, `Turn`, `Aroun` (turn-around/around),
/// `DieFa` (death/fall). The last state is the only one with an extra
/// callback, produced by `0x80A0EF30`.
///
/// # Original
/// - Ghidra: `FUN_80a0eb10` at `0x80A0EB10` (852 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0eb10_FUN_80a0eb10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and four link nodes; pushes each onto the
/// global state list.
///
/// # Safety
/// Writable BSS and data; the state parameter blocks must be readable.
///
/// # Confidence
/// high - all four names appear verbatim in the state strings.
pub unsafe fn register_beans_kuribo_states() {
    register_state(
        crate::platform::rel(0x80B6_EE08),
        crate::platform::rel(0x80B6_EE18),
        crate::platform::rel(0x80B3_5130),
        crate::platform::rel(0x80B3_51EC),
        crate::platform::rel(0x80B3_50A0),
        crate::platform::rel(0x80A0_EE70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_EE48),
        crate::platform::rel(0x80B6_EE58),
        crate::platform::rel(0x80B3_5150),
        crate::platform::rel(0x80B3_51EC),
        crate::platform::rel(0x80B3_50C4),
        crate::platform::rel(0x80A0_EE70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_EE88),
        crate::platform::rel(0x80B6_EE98),
        crate::platform::rel(0x80B3_5170),
        crate::platform::rel(0x80B3_51EC),
        crate::platform::rel(0x80B3_50E8),
        crate::platform::rel(0x80A0_EE70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_EEC8),
        crate::platform::rel(0x80B6_EED4),
        crate::platform::rel(0x80B3_5194),
        crate::platform::rel(0x80B3_51B8),
        crate::platform::rel(0x80B3_510C),
        crate::platform::rel(0x80A0_EED0),
        Some(call0_ret_u32(crate::platform::rel(0x80A0_EF30))),
    );
}

/// Allocates and initialises the `0x618`-byte actor whose class vtable is
/// `0x80B34E08`.
///
/// The shell is the usual one for this REL: `+0x524` transform object,
/// `+0x540` model handle left null, `+0x544` matrix holder and `+0x584`
/// animation holder. Two owner-interface words are then written at `+0x5BC`
/// (`0x803295D8`, later replaced by `0x80329548`), and a `+0x5C8` sub-object is
/// initialised before the trailing `+0x5E4` word is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a0d350` at `0x80A0D350` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d350_FUN_80a0d350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x618` bytes and writes the vtable and the offsets listed above.
///
/// # Safety
/// The allocator, the base constructor and all five holder initialisers must be
/// callable.
///
/// # Confidence
/// high - the allocation size, the class vtable and every store are literal.
pub unsafe fn da_en_beans_kuribo_c_class_init() -> usize {
    let object = call1(EN83_FN_801628C0, 0x618) as usize;
    if object != 0 {
        call1(EN83_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN83_VT_80B34E08));
        call1(EN83_FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(EN83_FN_80169CD0, (object + 0x544) as u32);
        call1(EN83_FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(EN83_VT_80B330E0));
        platform::write_u32(object + 0x5BC, EN83_WORD_803295D8);
        platform::write_u32(object + 0x5C0, 0);
        platform::write_u32(object + 0x5C4, 0);
        call1(EN83_FN_8016A5E0, (object + 0x5C8) as u32);
        platform::write_u32(object + 0x5BC, EN83_WORD_80329548);
        platform::write_u32(object + 0x5E4, 0);
    }
    object
}

// --- `0x80A0EE70..0x80A0F220`: a single-producer copy of the shell. ---

/// Frees one object of the `0x938`-byte family and returns it.
///
/// # Original
/// - Ghidra: `FUN_80a0ee70` at `0x80A0EE70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ee70_FUN_80a0ee70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `mode`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - guard, both calls and the returned pointer are literal.
pub unsafe fn fn_80a0ee70(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Second copy of the freeing helper; only the address differs.
///
/// # Original
/// - Ghidra: `FUN_80a0eed0` at `0x80A0EED0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0eed0_FUN_80a0eed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Same two calls as [`fn_80a0ee70`].
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - byte-identical body to [`fn_80a0ee70`].
pub unsafe fn fn_80a0eed0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Returns the shared state-record word `0x80357BF4` for the third shell.
///
/// This shell has only one producer, unlike the `0x80A0CF90` pair. The record
/// is the same main.dol word returned by [`fn_80a0d050`] and
/// [`fn_80a059d0`]; its fields are `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a0ef30` at `0x80A0EF30` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ef30_FUN_80a0ef30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the returned constant is the whole body.
pub unsafe fn fn_80a0ef30() -> u32 {
    EN83_WORD_80357BF4
}

/// Five-link `+0x30` chain walker of the third shell.
///
/// Identical to [`fn_80a0d150`]: each link's vtable slot `+0x0C` is called with
/// the link as receiver, a non-zero answer returns the *current* object, and a
/// five-link miss recurses on the last link's `+0x30`.
///
/// # Original
/// - Ghidra: `FUN_80a0f020` at `0x80A0F020` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f020_FUN_80a0f020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The matching object, or the recursive result past five links.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every link and its vtable must be readable.
///
/// # Confidence
/// high - the unrolled window, the predicate slot and the recursion are
/// literal.
pub unsafe fn fn_80a0f020(mut object: usize) -> usize {
    // observed: five inlined predicate checks followed by one recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = child;
    }
    platform::in_frame(crate::platform::rel(0x80A0_F020u32), || fn_80a0f020(object))
}

/// `:`-suffix name predicate of the third shell.
///
/// Identical to [`da_en_buku_post_delete`], [`fn_80a0d230`] and [`fn_80a08340`].
///
/// # Original
/// - Ghidra: `FUN_80a0f100` at `0x80A0F100` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f100_FUN_80a0f100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through virtual slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// One virtual call and two string-helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated; the object's vtable must be readable.
///
/// # Confidence
/// medium - the flow is literal, but the two string helpers are identified by
/// their call shape rather than by name.
pub unsafe fn fn_80a0f100(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(EN83_FN_802E1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(EN83_FN_802E1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(EN83_FN_802E1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80a0f1c0` at `0x80A0F1C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f1c0_FUN_80a0f1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80a0f1c0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte argument-swapping forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a0f1f0` at `0x80A0F1F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f1f0_FUN_80a0f1f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80a0f1c0`]; only the address differs.
pub unsafe fn fn_80a0f1f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Rebuilds the actor matrix at `+0x7C` from its position and angle triple.
///
/// The position at `+0xAC` is first transformed by the three `+0x100`/`+0x102`/
/// `+0x104` angles (`0x80064AF0`), then handed to `0x801C0BD0` together with the
/// matrix. The same three angles are written back into the matrix through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, the matrix is copied into the
/// `+0x544` holder with the `+0x464` scale triple, and the holder is committed.
///
/// # Original
/// - Ghidra: `FUN_80a0d5b0` at `0x80A0D5B0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d5b0_FUN_80a0d5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x7C` matrix, `+0x544` holder, `+0x464`
///   the scale triple.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Rewrites `+0x7C` and the `+0x544` holder.
///
/// # Safety
/// The actor's matrix and holder must be constructed.
///
/// # Confidence
/// high - every call, argument and store is literal.
pub unsafe fn fn_80a0d5b0(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16;
    angles[1] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;
    angles[2] = crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16;
    call3(
        EN112_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        EN112_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + 0x7C) as u32,
    );

    let mut single = crate::platform::GuestLocal::new( [0u16; 1]);
    single[0] = angles[1];
    call2(
        EN112_FN_8016EDD0,
        (actor + 0x7C) as u32,
        single.as_mut_ptr() as u32,
    );
    single[0] = angles[0];
    call2(
        EN112_FN_8016ECB0,
        (actor + 0x7C) as u32,
        single.as_mut_ptr() as u32,
    );
    single[0] = angles[2];
    call2(
        EN112_FN_8016EEF0,
        (actor + 0x7C) as u32,
        single.as_mut_ptr() as u32,
    );

    call2(EN112_FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);

    let mut scale = crate::platform::GuestLocal::new( [0u32; 3]);
    scale[0] = crate::game::layouts::DEn::at(actor as usize).boyo_scale().x().to_bits();
    scale[1] = crate::game::layouts::DEn::at(actor as usize).boyo_scale().y().to_bits();
    scale[2] = crate::game::layouts::DEn::at(actor as usize).boyo_scale().z().to_bits();
    call2(
        EN112_FN_8016A150,
        (actor + 0x544) as u32,
        scale.as_mut_ptr() as u32,
    );
    call2(EN112_FN_8016A1A0, (actor + 0x544) as u32, 0);

    let holder = crate::game::layouts::DaEnBeansKuribo::at(actor as usize).unk_544() as usize;
    call1(platform::read_u32(holder + 0x14) as usize, (actor + 0x544) as u32);
    1
}

/// Emits sound event `0x1F9` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d8a0` at `0x80A0D8A0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d8a0_FUN_80a0d8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0xAC` is its position.
///
/// # Side effects
/// Packs the position and plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - the event id and the argument order are literal.
pub unsafe fn fn_80a0d8a0(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1F9,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Emits sound event `0x1FA` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a0d8f0` at `0x80A0D8F0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d8f0_FUN_80a0d8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - one event id, three literal arguments.
pub unsafe fn fn_80a0d8f0(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Second copy of the `0x1FA` sound wrapper.
///
/// # Original
/// - Ghidra: `FUN_80a0d940` at `0x80A0D940` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d940_FUN_80a0d940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`fn_80a0d8f0`].
pub unsafe fn fn_80a0d940(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Third copy of the `0x1FA` sound wrapper.
///
/// # Original
/// - Ghidra: `FUN_80a0d990` at `0x80A0D990` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d990_FUN_80a0d990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`fn_80a0d8f0`].
pub unsafe fn fn_80a0d990(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Fourth copy of the `0x1FA` sound wrapper.
///
/// # Original
/// - Ghidra: `FUN_80a0d9e0` at `0x80A0D9E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0d9e0_FUN_80a0d9e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
///
/// # Side effects
/// Plays one event through the sound manager.
///
/// # Safety
/// The sound manager word must be initialised.
///
/// # Confidence
/// high - byte-identical to [`fn_80a0d8f0`].
pub unsafe fn fn_80a0d9e0(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1FA,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Contact handler: forwards the hit record unless the owner reports a state.
///
/// The `+0x394` holder is asked for its record through `vtable +0x28`, and that
/// record is queried with `vtable +0x14` against `0x80B6EE98`. Only when the
/// query returns `0` (the export tests `-result | result >= 0`) does the body
/// forward `(actor, first, second)` to `0x800A0150`.
///
/// # Original
/// - Ghidra: `FUN_80a0da30` at `0x80A0DA30` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0da30_FUN_80a0da30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x394` is the state holder.
/// - `first`, `second` - the two words forwarded unchanged.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x800A0150` when the state query is negative.
///
/// # Safety
/// The `+0x394` holder and its vtable must be live.
///
/// # Confidence
/// medium - the double dispatch is literal; the meaning of `0x80B6EE98` is not
/// established by the export.
pub unsafe fn fn_80a0da30(actor: usize, first: u32, second: u32) -> u32 {
    let holder = actor + 0x394;
    let vtable = platform::read_u32(holder) as usize;
    let get_record = platform::read_u32(vtable + 0x28) as usize;
    let record = call1(get_record, (actor + 0x394) as u32) as usize;

    let record_vtable = platform::read_u32(record) as usize;
    let query = platform::read_u32(record_vtable + 0x14) as usize;
    if call2(query, record as u32, crate::platform::rel(EN112_DAT_80B6EE98) as u32) == 0 {
        call3(EN112_FN_800A0150, actor as u32, first, second);
    }
    1
}

/// Contact callback: plays the hit sound and transfers the attacker height.
///
/// # Original
/// - Ghidra: `FUN_80a0dac0` at `0x80A0DAC0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0dac0_FUN_80a0dac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor.
/// - `other` - unused by the body; kept for the callback signature.
/// - `record` - contact record; the word at `+0x04` is the attacker.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Plays sound event `0x1FB` at the actor position and calls [`fn_80a0db40`].
///
/// # Safety
/// `record` must be a live contact record.
///
/// # Confidence
/// high - the sound call and the record dereference are literal.
pub unsafe fn fn_80a0dac0(actor: usize, _other: u32, record: usize) -> u32 {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(EN112_FN_8006A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        EN112_FN_80197F00,
        platform::read_u32(EN112_SOUND_MANAGER),
        0x1FB,
        vector.as_mut_ptr() as u32,
        0,
    );
    fn_80a0db40(actor, platform::read_u32(record + 0x04) as usize);
    1
}

/// Picks the upward or downward speed against the attacker's height, then
/// switches state.
///
/// # Original
/// - Ghidra: `FUN_80a0db40` at `0x80A0DB40` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0db40_FUN_80a0db40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0xE8` is its vertical speed.
/// - `other` - attacker; only its `+0xAC` height is read.
///
/// # Side effects
/// Writes `+0xE8` and switches state.
///
/// # Safety
/// `other` must be a live actor.
///
/// # Confidence
/// low - the height comparison and the two stores are literal, but the export
/// cannot recover the jump table at `0x80A0DB80`; the tail below is its
/// best-effort reading (a state switch with record `0x80358044`).
pub unsafe fn fn_80a0db40(actor: usize, other: usize) {
    // observed: `fcmpo other.x, actor.x` / `bge`: a NaN takes the `0x80B2AD20` arm.
    if !(read_f32(other + 0xAC) < read_f32(actor + 0xAC)) {
        // observed: `lfs`/`stfs`: the float at the address, not the address.
        platform::write_u32(actor + 0xE8, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD20) as usize));
    } else {
        platform::write_u32(actor + 0xE8, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD1C) as usize));
    }
    // observed: the `bctr` at `0x80A0DB80` is the `+0x60` vtable's `+0xD4` tail call.
    switch_state(actor, EN112_DAT_80358044);
}

/// Copies the attacker's record and the spawn-word side into `+0x414`.
///
/// The `+0x348` side byte indexes a four-byte table at `0x8042C1B0`; the result
/// becomes the first word of the attack record at `+0x414`, followed by the six
/// words at `0x80B2AD3C`, the side byte itself at `+0x430` and the attacker's
/// player byte at `+0x431`. The `+0x432` flag is set and the collision block at
/// `+0x148` is reset.
///
/// # Original
/// - Ghidra: `FUN_80a0dcc0` at `0x80A0DCC0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0dcc0_FUN_80a0dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x348` side byte, `+0x414` record.
/// - `other` - attacker whose `vtable +0x6C` getter returns the player byte.
///
/// # Side effects
/// Writes ten words/bytes and resets `+0x148`.
///
/// # Safety
/// `other` must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - every store is literal; the table and record roles are inferred
/// from the attack-record shape shared with the surrounding classes.
pub unsafe fn fn_80a0dcc0(actor: usize, other: usize) {
    let side = platform::read_u8(actor + 0x348) as usize;
    let first = platform::read_u32(EN112_DAT_8042C1B0 + side * 4);

    let vtable = platform::read_u32(other + 0x60) as usize;
    let get_player = platform::read_u32(vtable + 0x6C) as usize;
    let player = platform::read_u8(call1(get_player, other as u32) as usize);

    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, first);
    // observed: the words are copied from the 0x80B2AD38 record (`lwzu`/`lwz`
    // into a stack copy, then `stfs`/`stw`), not the record's addresses.
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD3C) as usize));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD40) as usize));
    platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD44) as usize));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD48) as usize));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD4C) as usize));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD50) as usize));
    platform::write_u8(actor + 0x430, side as u8);
    platform::write_u8(actor + 0x431, player);
    call1(EN112_FN_8008C380, (actor + 0x148) as u32);
}

/// Binds `g3d/kuriboMini.brres` and the `kuriboMini` node to the actor.
///
/// The binder initialises the `+0x524` model holder, loads the resource,
/// resolves the `kuriboMini` node into `+0x540`, builds the `+0x544` body
/// holder around that node, looks up the clip named at `0x80B34DFC` and binds it
/// to the `+0x584` animation holder, then applies the `0x80B2AD58` blend.
///
/// # Original
/// - Ghidra: `FUN_80a0ddd0` at `0x80A0DDD0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ddd0_FUN_80a0ddd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `0x618`-byte `kuriboMini` actor built by [`da_en_beans_kuribo_c_class_init`].
///
/// # Side effects
/// Allocates and writes the model, node and clip handles.
///
/// # Safety
/// The resource manager and the three holders must be usable.
///
/// # Confidence
/// high - the resource path, the node name and every holder offset are literal.
pub unsafe fn fn_80a0ddd0(actor: usize) {
    call5(
        EN83_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN83_DAT_80377C48 as usize),
        0,
        0x20,
    );

    let model = call3(
        EN83_FN_800DF180,
        platform::read_u32(EN83_DAT_8042A038) + 4,
        crate::platform::rel(EN112_NAME_KURIBOMINI) as u32,
        crate::platform::rel(EN112_PATH_KURIBOMINI) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    let resolved = call2(EN83_FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(EN112_NAME_KURIBOMINI) as u32);
    let mut node_arg = crate::platform::GuestLocal::new( [resolved]);
    call6(
        EN112_FN_80169D90,
        (actor + 0x544) as u32,
        node_arg.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN112_FN_80064BD0, (actor + 0x544) as u32);

    let clip = call2(
        EN112_FN_8023A0B0,
        (actor + 0x540) as u32,
        crate::platform::rel(EN112_NAME_80B34DFC) as u32,
    );
    let mut node_ptr = crate::platform::GuestLocal::new( [resolved]);
    let mut clip_ptr = crate::platform::GuestLocal::new( [clip]);
    call5(
        EN112_FN_801650D0,
        (actor + 0x584) as u32,
        node_ptr.as_mut_ptr() as u32,
        clip_ptr.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        EN112_FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        EN112_FN_80169F80,
        read_f32(crate::platform::rel(EN112_DAT_80B2AD58)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call1(EN83_FN_800690E0, (actor + 0x524) as u32);
}

/// Commits the `+0x544` holder through its `vtable +0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_80a0def0` at `0x80A0DEF0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0def0_FUN_80a0def0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x544` is the body holder.
///
/// # Side effects
/// Everything the holder's virtual commit does.
///
/// # Safety
/// `actor + 0x544` must be a live holder with a valid vtable.
///
/// # Confidence
/// medium - the export drops the object argument; the three frame steps pass
/// the actor in `r3` and the slot is the one the other holders use.
pub unsafe fn fn_80a0def0(actor: usize) {
    // inferred: Ghidra prints no argument, but `+0x544` is still live in r3.
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(platform::read_u32(holder + 0x1C) as usize, (actor + 0x544) as u32);
}

/// Six-button stomp counter of the `kuriboMini` actor.
///
/// The six controller predicates on `player + 0xEA4` build a bit mask (bits
/// `0x08`, `0x04`, `0x02`, `0x01`, `0x10`, `0x20`). A non-zero mask first arms
/// the `+0x608` timer with `0x80B34DCC` when `+0x600` is still clear, then
/// counts the `0x20` press into `+0x5FC` and any change of the mask into
/// `+0x604`. Both counters trip once they pass `0x80B2AD58 + 0x80B34DD4` /
/// `+0x80B34DD0`, which clears the whole block and returns `1`. When the timer
/// reaches `1` the block is cleared without a hit.
///
/// # Original
/// - Ghidra: `FUN_80a0df00` at `0x80A0DF00` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0df00_FUN_80a0df00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x5F8`/`+0x5FC`/`+0x600`/`+0x604`/`+0x608`
///   are the counter block.
/// - `player` - player object; its `+0xEA4` input block is queried.
///
/// # Returns
/// `1` when the counter trips, `0` otherwise.
///
/// # Side effects
/// Updates the five counter words and may clear them.
///
/// # Safety
/// `player + 0xEA4` must be a live input block.
///
/// # Confidence
/// medium - the six predicates and the arithmetic are literal; the individual
/// button meanings are not named by the export.
pub unsafe fn fn_80a0df00(actor: usize, player: usize) -> u32 {
    let mut timer = platform::read_i32(actor + 0x608);
    if timer != 0 {
        timer -= 1;
        platform::write_i32(actor + 0x608, timer);
    }

    let mut bits = 0u32;
    if call1(EN112_FN_8005E530, (player + 0xEA4) as u32) != 0 {
        bits = 8;
    }
    if call1(EN112_FN_8005E540, (player + 0xEA4) as u32) != 0 {
        bits |= 4;
    }
    if call1(EN112_FN_8005E550, (player + 0xEA4) as u32) != 0 {
        bits |= 2;
    }
    if call1(EN112_FN_8005E560, (player + 0xEA4) as u32) != 0 {
        bits |= 1;
    }
    if call1(EN112_FN_8005E590, (player + 0xEA4) as u32) != 0 {
        bits |= 0x10;
    }
    if call1(EN112_FN_8005E570, (player + 0xEA4) as u32) != 0 {
        bits |= 0x20;
    }

    if timer == 1 {
        platform::write_u32(actor + 0x5F8, 0);
        platform::write_u32(actor + 0x5FC, 0);
        platform::write_u32(actor + 0x604, 0);
        platform::write_u32(actor + 0x600, 0);
        platform::write_u32(actor + 0x608, 0);
        return 0;
    }
    if bits == 0 {
        return 0;
    }

    let mut fire = false;
    if platform::read_i32(actor + 0x600) == 0 {
        // observed 0x80A0E000: `lfs f0,0x1c(r30)` then `fctiwz` -- the word at the\n        // constant is a float VALUE (60.0), not an address.\n        platform::write_i32(actor + 0x608, read_f32(crate::platform::rel(EN112_DAT_80B34DCC)) as i32);
    }
    if (bits & 0x20) != 0 {
        platform::write_u32(actor + 0x5F8, bits);
        let count = platform::read_i32(actor + 0x5FC) + 1;
        platform::write_i32(actor + 0x5FC, count);
        if ((read_f32(crate::platform::rel(EN112_DAT_80B2AD58)) + read_f32(crate::platform::rel(EN112_DAT_80B34DD4))) as i32) <= count {
            fire = true;
        }
    }
    if (bits & platform::read_u32(actor + 0x600)) == 0 {
        platform::write_u32(actor + 0x600, bits);
        let count = platform::read_i32(actor + 0x604) + 1;
        platform::write_i32(actor + 0x604, count);
        if ((read_f32(crate::platform::rel(EN112_DAT_80B2AD58)) + read_f32(crate::platform::rel(EN112_DAT_80B34DD0))) as i32) <= count {
            fire = true;
        }
    }
    if fire {
        platform::write_u32(actor + 0x5FC, 0);
        platform::write_u32(actor + 0x5F8, 0);
        platform::write_u32(actor + 0x604, 0);
        platform::write_u32(actor + 0x600, 0);
        platform::write_u32(actor + 0x608, 0);
        return 1;
    }
    0
}

/// Ground query that arms the fall speed when the actor has landed.
///
/// # Original
/// - Ghidra: `FUN_80a0e0f0` at `0x80A0E0F0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e0f0_FUN_80a0e0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `kuriboMini` actor; `+0x1EC` is the ground sub-object.
///
/// # Returns
/// `1` when the ground query reported a contact, `0` otherwise.
///
/// # Side effects
/// On contact writes `0x80B2AD18` into `+0xEC`, then always releases the query
/// through `0x8006FA40`.
///
/// # Safety
/// `actor + 0x1EC` must be a live sub-object.
///
/// # Confidence
/// high - the two calls and the conditional store are literal.
pub unsafe fn fn_80a0e0f0(actor: usize) -> u32 {
    let hit = call1(EN112_FN_80072BC0, (actor + 0x1EC) as u32);
    if hit != 0 {
        // `lfs`/`stfs`: the float at `0x80B2AD18`, not its address.
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(EN112_DAT_80B2AD18) as usize));
    }
    call2(EN112_FN_8006FA40, (actor + 0x1EC) as u32, 0);
    if hit != 0 {
        1
    } else {
        0
    }
}

/// Effect-band thunk with a signed player byte (`+0x614`).
///
/// # Original
/// - Ghidra: `FUN_80a0e160` at `0x80A0E160` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0e160_FUN_80a0e160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x614` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8B00` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0x614)`, `r5 = 7`, `r6 = 2`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// high - the nine words are decoded from the ELF (the export is
/// `halt_baddata`); `li r5,7` is a literal row and `extsb` is the signed form
/// the ledgered callee re-narrows to `u8`.
pub unsafe fn fn_80a0e160(this: usize) {
    let player = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_614() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    let _ = call6(W139_FN_800D8B00, object, player, 7, 2, 0, 0);
}
