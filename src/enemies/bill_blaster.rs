//! `daEnKanon_c`: 21 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKanon_c` FumiStop entry: select the side speed and clear the timer.
///
/// The body calls `0x80A9FD50(actor, 0)`, writes the side speed
/// (`0.5`/`-0.5` from `0x80B2F240`) to `+0xE8`, and clears `+0x838`.
///
/// # Original
/// - Ghidra: `FUN_80aa04c0` at `0x80AA04C0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa04c0_FUN_80aa04c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Calls the clip helper and writes two fields.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the side table index and both stores are explicit.
pub unsafe fn fn_80aa04c0(actor: usize) {
    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 0);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F240) + side * 4)));
    platform::write_u32(actor + 0x838, platform::read_u32(crate::platform::rel(0x80B2_F2F4)));
}

/// `daEnKanon_c` Walk step: landing-frame effect and Walk/Turn transitions.
///
/// The body runs the base updates and `0x80A9FF20`, clears the airborne flag
/// `+0x86E` and restores the pre-jump X when it was set, then asks
/// `0x80097B30` about the ground halves at `0x80B2F234`/`0x80B2F238`; a
/// positive answer switches to `Walk` (`0x80B74648`). It finishes with the
/// `+0x54C` holder tick and [`fn_80aa00a0`].
///
/// # Original
/// - Ghidra: `FUN_80aa0700` at `0x80AA0700` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0700_FUN_80aa0700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x86E`/`+0xAC`, may switch state, ticks `+0x54C`, and may spawn a
/// landing effect.
///
/// # Safety
/// The holders, the ground tables and the class vtable must be valid.
///
/// # Confidence
/// high - the flag restore, the ground query and the state switch are explicit.
pub unsafe fn fn_80aa0700(actor: usize) {
    // observed: the export prints this base update with no argument; the actor
    // is still in r3, as in the neighbouring handlers.
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    let flags = call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if flags & 1 == 0 {
        if platform::read_u16(actor + 0x86E) != 0 {
            platform::write_u16(actor + 0x86E, 0);
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
            call1(FN_80072BC0, (actor + 0x1EC) as u32);
        }
    } else {
        platform::write_u16(actor + 0x86E, 1);
    }

    if call3(
        FN_80097B30,
        actor as u32,
        crate::platform::rel(0x80B2_F234),
        crate::platform::rel(0x80B2_F238),
    ) != 0
    {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4648),
        );
    }

    let holder_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80AA_00A0u32), || fn_80aa00a0(actor));
}

/// `daEnKanon_c` impact entry: zero the motion and start clip `3`.
///
/// The body writes `+0xE8 = +0xEC = 0.0`, sets `+0x879 = 1`, clears
/// `+0x874`, calls `0x80A9FD50(actor, 3)` and clears `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa07d0` at `0x80AA07D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa07d0_FUN_80aa07d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes four fields and calls the clip helper.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - all five stores and the clip index are explicit.
pub unsafe fn fn_80aa07d0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    platform::write_u8(actor + 0x879, 1);
    platform::write_u16(actor + 0x874, 0);
    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 3);
    platform::write_u16(actor + 0x85C, 0);
}

/// `daEnKanon_c` Damage step: return to the saved state when the clip ends.
///
/// The body zeroes `+0xE8`, ticks the `+0x54C` holder, runs the two base
/// updates and `0x80A9FF20`, and switches to the saved state word `+0x844`
/// once `0x80169020` reports the `+0x70C` clip finished. It always clears
/// `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa0840` at `0x80AA0840` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0840_FUN_80aa0840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xE8`/`+0x85C` and may switch to `+0x844`.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the saved-state load and the finished query are explicit.
pub unsafe fn fn_80aa0840(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));

    let holder_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if call1(FN_80169020, (actor + 0x70C) as u32) != 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            platform::read_u32(actor + 0x844),
        );
    }

    platform::write_u16(actor + 0x85C, 0);
}

/// `daEnKanon_c` hit/knockback entry: choose the `+0x877` speed row.
///
/// The body zeroes `+0xE8/+0xEC/+0xF0`; when `+0x876` is set it writes the
/// side speed from `0x80B2F370` (`+2.0`/`-2.0`) to `+0xE8`. It then calls
/// `0x80A9FD50(actor, 1)`, runs `0x8008C380` on `+0x148`, and clears `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa08d0` at `0x80AA08D0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa08d0_FUN_80aa08d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes four fields and calls the clip/effect helpers.
///
/// # Safety
/// The clip holder and the `+0x148` effect object must be valid.
///
/// # Confidence
/// high - the side table and all three zeroing stores are explicit.
pub unsafe fn fn_80aa08d0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));

    if platform::read_u8(actor + 0x876) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
        let row = platform::read_u8(actor + 0x877) as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F370) + row * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    }

    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 1);
    call1(FN_8008C380, (actor + 0x148) as u32);
    platform::write_u16(actor + 0x85C, 0);
}

/// `daEnKanon_c` Wait step: brake, wait for the clip, switch to Wait.
///
/// The body runs the base updates and `0x80A9FF20`; with `+0x876` set it
/// brakes `+0xE8` through `0x8015F470(0.0, 0.0625, &+0xE8)` and snaps it to
/// zero below `0.1`. It then tests the `+0x70C` clip against `7.0` (calls
/// `0x80AA0300`) and `13.0` (calls [`fn_80aa01d0`]), and finally switches to
/// `Wait` (`0x80B74748`) when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80aa0970` at `0x80AA0970` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0970_FUN_80aa0970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Brakes `+0xE8`, may spawn a landing effect, may switch state, and clears
/// `+0x85C`.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// high - both frame thresholds and every branch are explicit.
pub unsafe fn fn_80aa0970(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if platform::read_u8(actor + 0x876) != 0 {
        call3_f64_f64(FN_8015F470, 0.0, 0.0625, (actor + 0xE8) as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() < read_f32(crate::platform::rel(0x80B2_F368)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
        }
    }

    if call1_ret_f32(FN_80168080, (actor + 0x70C) as u32) == read_f32(crate::platform::rel(0x80B2_F37C)) {
        call1(crate::platform::rel(0x80AA_0300), actor as u32);
    }

    if call1_ret_f32(FN_80168080, (actor + 0x70C) as u32) == read_f32(crate::platform::rel(0x80B2_F2E4)) {
        platform::in_frame(crate::platform::rel(0x80AA_01D0u32), || fn_80aa01d0(actor));
    }

    if call1(FN_80169020, (actor + 0x70C) as u32) != 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4748),
        );
    }

    let holder_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
    platform::write_u16(actor + 0x85C, 0);
}

/// `daEnKanon_c` GetUp step: brake, countdown and GetUp switch.
///
/// The body runs the base updates and `0x80A9FF20`, brakes `+0xE8` when
/// `+0x876` is set, then either switches to `GetUp` (`0x80B74788`) when the
/// timer `+0x86A` is zero or decrements it.
///
/// # Original
/// - Ghidra: `FUN_80aa0ac0` at `0x80AA0AC0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0ac0_FUN_80aa0ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Brakes `+0xE8`, decrements `+0x86A` or switches state, ticks `+0x54C`.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the timer branch and the brake are explicit.
pub unsafe fn fn_80aa0ac0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if platform::read_u8(actor + 0x876) != 0 {
        call3_f64_f64(FN_8015F470, 0.0, 0.0625, (actor + 0xE8) as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() < read_f32(crate::platform::rel(0x80B2_F368)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
        }
    }

    if platform::read_u16(actor + 0x86A) == 0 {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4788),
        );
    } else {
        let remaining = platform::read_u16(actor + 0x86A).wrapping_sub(1);
        platform::write_u16(actor + 0x86A, remaining);
    }

    let holder_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
}

/// `daEnKanon_c` death entry: release the effect and possibly retire.
///
/// The body clears `+0x848`/`+0x868`, releases `+0x148` when `+0x872 == 1`
/// (otherwise it sets bit `2` of `+0x17C`), and calls `0x80162510` with the
/// actor when [`fn_80aa0340`] answers non-zero.
///
/// # Original
/// - Ghidra: `FUN_80aa0bb0` at `0x80AA0BB0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0bb0_FUN_80aa0bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes three fields, may release an effect, and may retire the actor.
///
/// # Safety
/// The effect object and the retire helper must accept the actor.
///
/// # Confidence
/// medium - the export prints `0x80162510()` without an argument; the actor is
/// inferred from the surrounding death path.
pub unsafe fn fn_80aa0bb0(actor: usize) {
    platform::write_u32(actor + 0x848, 0);
    platform::write_u16(actor + 0x868, 0);

    if platform::read_u16(actor + 0x872) == 1 {
        call1(FN_8008C330, (actor + 0x148) as u32);
    } else {
        let flags = crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 4;
        crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(flags);
    }

    // observed 0x80AA0BFC/0x80AA0C04: `0x80162510` receives the value
    // `0x80AA0340` returned in r3 (a linked child via 0x801625B0), with no reload.
    let target = platform::in_frame(crate::platform::rel(0x80AA_0340u32), || fn_80aa0340(actor));
    if target != 0 {
        call1(FN_80162510, target);
    }
}

/// `daEnKanon_c` damage entry: seed the six motion words from `+0x87A`.
///
/// The body releases the `+0x148` effect, picks `+1.0`/`-1.0` from
/// `0x80B2F388` using the byte at `+0x87A` for `+0xE8`, then writes
/// `+0xEC = 3.0`, `+0xF0 = +0xF4 = +0xFC = 0.0`, `+0xF8 = -4.0` and
/// `+0x114 = -0.1875`.
///
/// # Original
/// - Ghidra: `FUN_80aa0f90` at `0x80AA0F90` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0f90_FUN_80aa0f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Releases one effect and writes seven `f32` fields.
///
/// # Safety
/// The `+0x148` effect object must be valid.
///
/// # Confidence
/// high - the two-entry table and all six constant stores are explicit.
pub unsafe fn fn_80aa0f90(actor: usize) {
    call1(FN_8008C380, (actor + 0x148) as u32);

    // observed: the two words are copied to `r1+8` and `lfsx` reads
    // `r1 + 8 + (+0x87A) * 4` with no bounds check.
    let direction = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(crate::platform::rel(0x80B2_F388)), // +1.0
        platform::read_u32(crate::platform::rel(0x80B2_F38C)), // -1.0
    ]);
    let index = platform::read_u8(actor + 0x87A) as u32;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(
        platform::read_f32((direction.as_ptr() as u32).wrapping_add(index << 2) as usize),
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F390))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F0))));
}

// --- 127b.12 `0x80AA0C20` learner approach/attack step ----------------------

/// Arms the approach latch and selects one of the four `+0x844` clips.
///
/// The body runs the three base steps and resolves a target with
/// `0x80AA0340`. A resolved target gives the vertical delta and a
/// `+0x394`-sub-object name probe; a positive probe (with `+0x854 == 0`) arms
/// the `+0x848`/`+0x17C` latch and, when `+0x872 == 0`, registers the
/// `+0x148` collision slot. The latch is also armed when the delta reaches
/// `16.0` or when the animation length is exactly `55.0` with no probe.
/// Otherwise `+0x870` turns on once, broadcasts SE `0x1D6`/`0x1D3` and starts
/// clip `2`. An animation length of `112.0` clears the target's `+0x124` and
/// `+0x848`. Finally the clip ladder tests the `+0x844` object against
/// `0x80B74688`, `0x80B746C8` and `0x80B74788` and picks `0x80B74648`,
/// `0x80B74688` or the object itself depending on the facing side. The
/// `+0x54C` holder's `+0x1C` slot runs last when the latch is still off.
///
/// # Original
/// - Ghidra: `FUN_80aa0c20` at `0x80AA0C20` (872 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0c20_FUN_80aa0c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x70C` the animation holder, `+0x844` the clip
///   object, `+0x848`/`+0x854`/`+0x870`/`+0x872` the latch words.
///
/// # Side effects
/// May register the `+0x148` collision slot, write `+0x848`, `+0x854`,
/// `+0x870`, `+0x17C`, the target's `+0x124`, emit one SE and switch the clip.
///
/// # Safety
/// The target record, both sub-objects and the `+0x844` object must be live.
///
/// # Confidence
/// medium - the complete flow and every token address are literal, but the
/// four `0x80B746xx` objects are BSS slots filled by the constructor, so their
/// clip names are external to this body.
pub unsafe fn fn_80aa0c20(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    platform::in_frame(crate::platform::rel(0x80A9_FF20u32), || fn_80a9ff20(this));
    let target = platform::in_frame(crate::platform::rel(0x80AA_0340u32), || fn_80aa0340(this)) as usize;

    let mut delta = read_f32(crate::platform::rel(W145_F32_80B2F2F4));
    let mut probed = false;
    if target != 0 {
        delta = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(target + 0xB0);
        let record = w141_vcall0((target + 0x394) as u32, 0x28) as usize;
        probed = w141_vcall1(record as u32, 0x14, crate::platform::rel(W145_TOKEN_80B74988)) != 0;
        if probed && platform::read_u32(this + 0x854) == 0 {
            if platform::read_u16(this + 0x872) == 0 {
                call1(W145_FN_8008C330, (this + 0x148) as u32);
                platform::write_u32(this + 0x848, 1);
                crate::game::layouts::DActor::at(this as usize).cc().set_unk_34(crate::game::layouts::DActor::at(this as usize).cc().unk_34() & 0xFFFF_FFFB);
            }
            platform::write_u32(this + 0x854, 1);
        }
    }

    let mut armed = delta >= read_f32(crate::platform::rel(W145_F32_80B2F354));
    if !armed && !probed {
        armed = call1_ret_f32(FN_80168080, (this + 0x70C) as u32)
            == read_f32(crate::platform::rel(W145_F32_80B2F380));
    }

    if !armed && platform::read_u16(this + 0x870) == 0 {
        platform::write_u16(this + 0x870, 1);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        let sound = platform::read_u32(DAT_80429D5C);
        let id = if platform::read_u16(this + 0x872) == 1 {
            0x1D6
        } else {
            0x1D3
        };
        call4(
            FN_80197F00,
            sound,
            id,
            position.as_mut_ptr() as u32,
            0,
        );
        platform::in_frame(crate::platform::rel(0x80A9_FD50u32), || fn_80a9fd50(this, 2));
    }

    if call1_ret_f32(FN_80168080, (this + 0x70C) as u32)
        >= read_f32(crate::platform::rel(W145_F32_80B2F384))
        && target != 0
    {
        platform::write_u8(target + 0x124, 0);
        platform::write_u32(this + 0x848, 0);
    }

    if platform::read_u16(this + 0x870) != 0
        && call1(FN_80169020, (this + 0x70C) as u32) != 0
    {
        let clip = platform::read_u32(this + 0x844) as usize;
        if w141_vcall1(clip as u32, 0x10, crate::platform::rel(W145_CLIP_80B74688)) != 0 {
            let _ = w144_actor_vcall1(this as u32, 0xD4, clip as u32);
        } else if w141_vcall1(clip as u32, 0x10, crate::platform::rel(W145_CLIP_80B746C8)) != 0 {
            let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
            let chosen = if side == crate::game::layouts::DActor::at(this as usize).facing() {
                crate::platform::rel(W145_CLIP_80B74648)
            } else {
                crate::platform::rel(W145_CLIP_80B74688)
            };
            let _ = w144_actor_vcall1(this as u32, 0xD4, chosen);
        } else {
            let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
            if side == crate::game::layouts::DActor::at(this as usize).facing() {
                if w141_vcall1(clip as u32, 0x10, crate::platform::rel(W145_CLIP_80B74788)) != 0 {
                    let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_CLIP_80B74648));
                } else {
                    let _ = w144_actor_vcall1(this as u32, 0xD4, clip as u32);
                }
            } else {
                let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_CLIP_80B74688));
            }
        }
    }

    if !armed && platform::read_u16(this + 0x870) != 0 {
        let holder = this + 0x54C;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    }
}

// --- 131b.9 `0x80AA0530` `daEnKanon_c` dash/overlap state step --------------

/// Per-frame dash/overlap step of the `daEnKanon_c` actor.
///
/// The two shared integrators run first, then the [`fn_80a9ff20`] flag byte:
/// bit 0 starts the dash (`+0x86E = 1`, `+0x850 = 0`, `+0x86C = 0`, speed from
/// the `0x80B2F240` per-side table and the `+0x440` source saved to `+0x838`
/// behind `+0x86C`); the dash-end arm either resets the x position to `+0xB8`
/// and exits to `0x80B74688` or restores the saved speed; and bit 2 combined
/// with `|dx| >= 0.1` exits to `0x80B74688` as well. `+0x54C`'s `+0x1C` slot
/// and [`fn_80aa00a0`] close the frame.
///
/// # Original
/// - Ghidra: `FUN_80aa0530` at `0x80AA0530` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0530_FUN_80aa0530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Kanon actor; `+0xAC`/`+0x238` the dx terms, `+0xE8` dash
///   speed, `+0x838` saved speed, `+0x440` speed source, `+0x348` side byte,
///   `+0x86C`/`+0x86E` the two latches, `+0x1EC` physics block.
///
/// # Side effects
/// Rewrites `+0xE8`, `+0x838`, `+0x86C`, `+0x86E`, `+0x850` and possibly
/// `+0xAC`; may dispatch state `0x80B74688`.
///
/// # Safety
/// The `+0x54C` holder and its vtable must be valid.
///
/// # Confidence
/// high - the flag bits, the `0x80B2F240` table, the strict `>= 0.1` magnitude
/// test (the `cror` rewrite includes equality) and both exit sites are literal;
/// the `+0xE8` write precedes the `+0x440` test exactly as in the stream.
pub unsafe fn fn_80aa0530(this: usize) {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    // observed: read after the helpers, consumed only by the step-6 wall test.
    let dx = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - crate::game::layouts::DActor::at(this as usize).bc().unk_4c();
    let flags = platform::in_frame(crate::platform::rel(0x80A9_FF20u32), || fn_80a9ff20(this));

    if (flags & 1) != 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let speed = read_f32(crate::platform::rel(0x80B2_F240) + side * 4);
        platform::write_u16(this + 0x86E, 1);
        platform::write_u32(this + 0x850, 0);
        platform::write_u16(this + 0x86C, 0);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        if crate::game::layouts::DEn::at(this as usize).move_offset().x() != read_f32(crate::platform::rel(0x80B2_F2F4)) {
            platform::write_u16(this + 0x86C, 1);
            write_f32(this + 0x838, crate::game::layouts::DEn::at(this as usize).move_offset().x());
        }
    } else if platform::read_u16(this + 0x86E) != 0 {
        platform::write_u16(this + 0x86E, 0);
        if platform::read_u16(this + 0x86C) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
            call1(0x8007_2BC0, (this + 0x1EC) as u32);
            if platform::read_u32(this + 0x850) == 0 {
                let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    this as u32,
                    crate::platform::rel(0x80B7_4688),
                );
            }
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(this + 0x838)));
        }
        platform::write_u16(this + 0x86C, 0);
    }

    if (flags & 4) != 0 && read_f32(crate::platform::rel(0x80B2_F368)) <= dx.abs() {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(0x80B7_4688),
        );
    }

    let vtable = platform::read_u32(this + 0x54C) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x54C) as u32);
    platform::in_frame(crate::platform::rel(0x80AA_00A0u32), || fn_80aa00a0(this));
}

// --- 134c.1 `0x80AA1030` base per-frame step ---------------------------------

/// Runs the two base per-frame updates and the `1.0` notice/probe dispatcher.
///
/// # Original
/// - Ghidra: `FUN_80aa1030` at `0x80AA1030` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1030_FUN_80aa1030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor; `+0xAC` is its position.
///
/// # Side effects
/// Two base updates plus [`fn_80aa0080`] with scale `1.0`.
///
/// # Safety
/// The actor and its vtable must be live.
///
/// # Confidence
/// high - the three calls and the `1.0` constant are literal; the export prints
/// the first call without its `r3`, which is still the actor.
pub unsafe fn fn_80aa1030(actor: usize) {
    call1(W152_FN_8006CDE0, actor as u32);
    call1(W152_FN_800955F0, actor as u32);
    let _ = fn_80aa0080(actor, actor + 0xAC, read_f32(crate::platform::rel(W152_F32_80B2F2E0)));
}


/// Registers the nine `daEnKanon_c` (cannon) states.
///
/// States: `Walk`, `Turn`, `FumiStop`, `Damage`, `Wait`, `GetUp`, `SpinDie`,
/// `DieOther`, `DieFall`. This table is the cleanest evidence for a damage
/// state cluster: `Damage` is registered alongside `FumiStop` and the three
/// death variants. The last two states use a second vtable/callback pair and
/// an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80aa14e0` at `0x80AA14E0` (1,808 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa14e0_FUN_80aa14e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates nine `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - nine distinct `daEnKanon_c::StateID_*` strings, including `Damage`.
pub unsafe fn register_kanon_states() {
    register_state(
        crate::platform::rel(0x80B7_4638),
        crate::platform::rel(0x80B7_4648),
        crate::platform::rel(0x80B5_2D24),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2BE0),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4678),
        crate::platform::rel(0x80B7_4688),
        crate::platform::rel(0x80B5_2D40),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C04),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_46B8),
        crate::platform::rel(0x80B7_46C8),
        crate::platform::rel(0x80B5_2D5C),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C28),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_46F8),
        crate::platform::rel(0x80B7_4708),
        crate::platform::rel(0x80B5_2D7C),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C4C),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4738),
        crate::platform::rel(0x80B7_4748),
        crate::platform::rel(0x80B5_2D98),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C70),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4778),
        crate::platform::rel(0x80B7_4788),
        crate::platform::rel(0x80B5_2DB4),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C94),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_47B8),
        crate::platform::rel(0x80B7_47C8),
        crate::platform::rel(0x80B5_2DD0),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2CB8),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_47F8),
        crate::platform::rel(0x80B7_4804),
        crate::platform::rel(0x80B5_2DF0),
        crate::platform::rel(0x80B5_2E30),
        crate::platform::rel(0x80B5_2CDC),
        crate::platform::rel(0x80AA_1C50),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_1CC0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4838),
        crate::platform::rel(0x80B7_4844),
        crate::platform::rel(0x80B5_2E10),
        crate::platform::rel(0x80B5_2E30),
        crate::platform::rel(0x80B5_2D00),
        crate::platform::rel(0x80AA_1C50),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_1CB0))),
    );
}

// ===========================================================================
// 33. Wave 33: the `daEnKanon_c` tail and the `0xA58`-byte plant family head
//
// The first block closes the `daEnKanon_c` class (constructor
// [`alloc_kanon_actor`] at `0x80AA1FB0`, size `0x5E0`) from the two node-arm
// callbacks its state table installs (`0x80AA1BF0`/`0x80AA1C50`) through the
// `karon_head` model binder (`0x80AA2310`), the model transform
// (`0x80AA21E0`) and the aim/move steps `0x80AA28C0..0x80AA2CB0`. Those bodies
// read the `+0x500..+0x5E0` block that the constructor allocates.
//
// The second block is the head of the `0xA58`-byte plant family allocated by
// `0x80AA3310` and bound to `g3d/keronpa.brres` by `0x80AA3340`: its node-arm
// callback, two destructor forwarders, the allocator, the binder, the per-side
// clip binder and the two position-trail samplers at `0x80AA3780`/`0x80AA37B0`.
//
// Every handler here switches state through the class vtable slot `+0xD4`
// (helper [`switch_state`]) and ticks the `+0x544` holder through slot `+0x1C`,
// exactly like the adjacent wave-30 and wave-32 handlers.
// ===========================================================================

/// First `daEnKanon_c` state node-arm callback.
///
/// A null node is returned untouched. Otherwise the detach helper
/// `0x8015F800(node, 0)` runs, and a positive `count` also runs the arm helper
/// `0x802B9280(node)`.
///
/// # Original
/// - Ghidra: `FUN_80aa1bf0` at `0x80AA1BF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1bf0_FUN_80aa1bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the null guard, the two calls and the identity return are literal.
pub unsafe fn fn_80aa1bf0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(0x8015_F800, node as u32, 0);
        if count > 0 {
            call1(0x802B_9280, node as u32);
        }
    }
    node
}

/// Second `daEnKanon_c` state node-arm callback.
///
/// Byte-for-byte the same body as [`fn_80aa1bf0`]; [`register_kanon_states`]
/// installs it on the two death records (`DieOther` and `DieFall`).
///
/// # Original
/// - Ghidra: `FUN_80aa1c50` at `0x80AA1C50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1c50_FUN_80aa1c50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - identical to the first copy; the same two guards are literal.
pub unsafe fn fn_80aa1c50(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(0x8015_F800, node as u32, 0);
        if count > 0 {
            call1(0x802B_9280, node as u32);
        }
    }
    node
}

/// Extra callback word of the `daEnKanon_c` `DieFall` record.
///
/// [`register_kanon_states`] reads this value while building the ninth state,
/// so the returned address is the callback installed there.
///
/// # Original
/// - Ghidra: `FUN_80aa1cb0` at `0x80AA1CB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1cb0_FUN_80aa1cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` pointer `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only returns a constant.
///
/// # Confidence
/// high - the constant return is the whole body.
pub unsafe fn fn_80aa1cb0() -> u32 {
    0x8035_7BF4
}

/// Extra callback word of the `daEnKanon_c` `DieOther` record.
///
/// [`register_kanon_states`] reads this value while building the eighth state.
///
/// # Original
/// - Ghidra: `FUN_80aa1cc0` at `0x80AA1CC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1cc0_FUN_80aa1cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` pointer `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only returns a constant.
///
/// # Confidence
/// high - the constant return is the whole body.
pub unsafe fn fn_80aa1cc0() -> u32 {
    0x8035_7D74
}

/// Walks at most five `+0x30` chain links looking for a live child.
///
/// Each step asks the child at `+0x30` for its virtual `+0xC` predicate, with
/// the child itself as receiver. The first child that answers non-zero ends the
/// walk and its *parent* is returned. When all five links answer zero the walk
/// recurses once on the sixth link, so a longer chain is followed to its end.
///
/// # Original
/// - Ghidra: `FUN_80aa1db0` at `0x80AA1DB0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1db0_FUN_80aa1db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first chain node.
///
/// # Returns
/// The last node whose child answered zero, or the recursive result.
///
/// # Side effects
/// Calls one virtual predicate per link.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable, and the chain must end.
///
/// # Confidence
/// high - the five unrolled probes and the recursive tail are literal.
pub unsafe fn fn_80aa1db0(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0xC) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x80AA_1DB0u32), || fn_80aa1db0(platform::read_u32(current + 0x30) as usize))
}

/// Compares the object's virtual `+0x20` name with a supplied name, suffix only.
///
/// Both strings are split at their first `:` (`0x802E1C40`) and the tails are
/// compared with `0x802E1AB4`. When the supplied name has no colon the whole
/// string is used; the original still adds one to the object's null search
/// result, and that oddity is preserved.
///
/// # Original
/// - Ghidra: `FUN_80aa1e90` at `0x80AA1E90` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1e90_FUN_80aa1e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object with a `+0x20` name accessor in its vtable.
/// * `name` - full name, for example `daEnKanon_c::StateID_Wait`.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// None beyond the three string/helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the three helper identities are inferred from
/// the identical body at [`fn_80a05ba0`].
pub unsafe fn fn_80aa1e90(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, object as u32) as usize;

    let own_colon = call2(0x802E_1C40, own as u32, 0x3A) as usize;
    call2(0x802E_1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// `0x802DCBFC` state-destructor forwarder (`daEnKanon_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa1f50` at `0x80AA1F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1f50_FUN_80aa1f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The stub reads its this-adjust pointer from the hidden `r12` register, which
/// Modelled through `interface_call` like [`fn_80a6c810`].
///
/// # Confidence
/// medium - the three-argument call is literal, but the receiver shuffle the
/// stub performs through `r12` is outside the printed body.
pub unsafe fn fn_80aa1f50(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder (`daEnKanon_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa1f80` at `0x80AA1F80` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1f80_FUN_80aa1f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80aa1f50`].
///
/// # Confidence
/// medium - identical to [`fn_80aa1f50`]; the call is literal.
pub unsafe fn fn_80aa1f80(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
