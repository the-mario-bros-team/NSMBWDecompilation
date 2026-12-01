//! `daEnBeansKuribo_c`: 5 functions.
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
pub unsafe fn fn_80a0e190(actor: usize) {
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
    platform::write_u32(actor + 0x5F0, 0);
    platform::write_u32(actor + 0x60C, 0);
    platform::write_u16(actor + 0x500, 0);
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
pub unsafe fn fn_80a0e220(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(EN112_FN_800955F0, actor as u32);

    if call1(EN112_FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(crate::platform::rel(EN112_DAT_80B2AD18)));
        if platform::read_u32(actor + 0x60C) != 0 {
            let side = call2(EN112_FN_80096240, actor as u32, (actor + 0xAC) as u32);
            platform::write_u32(actor + 0x60C, 0);
            if crate::game::layouts::DActor::at(actor as usize).facing() as u32 != side {
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EE58));
                return;
            }
        }
        if platform::read_u16(actor + 0x500) == 0 && platform::read_u8(actor + 0x45D) == 0 {
            let count = platform::read_i32(actor + 0x5F0) + 1;
            platform::write_i32(actor + 0x5F0, count);
            if count < 3 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(crate::platform::rel(EN112_DAT_80B34DC4)));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(crate::platform::rel(EN112_DAT_80B34DC8)));
                platform::write_u32(actor + 0x5F0, 0);
                platform::write_u16(actor + 0x500, 0x3C);
                platform::write_u32(actor + 0x60C, 1);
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
pub unsafe fn fn_80a0e3b0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(EN112_FN_800955F0, actor as u32);
    fn_80a0e0f0(actor);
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
pub unsafe fn fn_80a0e450(this: usize) {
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
pub unsafe fn fn_80a0e580(this: usize) {
    let owner = platform::read_u32(this);
    let slot = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_614() as i8;
    let player = call1(FN_8005F900, slot as i32 as u32) as usize;
    let px = read_f32(player + 0xAC);
    let py = read_f32(player + 0xB0);
    let pz = read_f32(player + 0xB4);

    // 1. hop integrator + target height.
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_5e8(crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5e8() + crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_5ec());
    let probe = w141_vcall0(player as u32, 0x3C0) as usize;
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
    } else if scratch > 8 {
        3
    } else {
        1
    };
    let _ = call1(W142_FN_80057C40, player as u32);
    let mut pos = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(this as usize).pos().x(), crate::game::layouts::DBaseActor::at(this as usize).pos().y(), crate::game::layouts::DBaseActor::at(this as usize).pos().z()]);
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
        || fn_80a0df00(this, player) != 0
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
            if mode <= count.wrapping_add(1) {
                flags = 1;
            }
        }
    }

    if w141_vcall0(player as u32, 0x3D4) != 0 {
        flags = 2;
    }
    if flags == 0 {
        fn_80a0def0(this);
        return;
    }

    // 5. side byte, pose push and release.
    crate::game::layouts::DActor::at(this as usize).set_facing(if crate::game::layouts::DBaseActor::at(this as usize).pos().x() >= px { 0 } else { 1 });
    fn_80a0dcc0(this, player);
    if flags == 2 {
        let anim = call2(
            EN84_FN_8009F710,
            (this + 0x510) as u32,
            call0_ret_u32(W103_FN_8009F630),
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
    call2(FN_8006A4B0, pos.as_mut_ptr() as u32, (this + 0xAC) as u32);
    let _ = call4(FN_80197F00, platform::read_u32(DAT_80429D5C), 0x1FA, pos.as_mut_ptr() as u32, 0);
    let pad = crate::game::layouts::DaEnBeansKuribo::at(this as usize).unk_610();
    if pad != 0xFFFF {
        let _ = call2(W142_FN_80076FB0, platform::read_u32(W142_PTR_80429DC0), pad as u32);
    }
    crate::game::layouts::DaEnBeansKuribo::at(this as usize).set_unk_610(0xFFFF);
    fn_80a0def0(this);
}
