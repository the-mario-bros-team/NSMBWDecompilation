//! `daEnBossLemmy_c`: 6 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Rebinds the `chase` clip after a short `0x80C39410` setup, then chooses the
/// facing and enters the chase state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c396e0`, address `0x80C396E0`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c396e0_FUN_80c396e0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, the shared
///   `+0x80C39410` setup, facing byte `+0x348`, x bound `+0xE84` and timer
///   `+0x500`.
///
/// # Side effects
/// Captures the current clip value, binds `chase` (`0x80C663D0`), applies
/// blend `0x80C58604`, runs the still-untranslated setup `0x80C39410`,
/// restores the captured clip value through `0x80168FE0`, notifies the `+0x658`
/// sub-object with `0x8082CC44`, sets the facing from `+0xE84 < +0xAC`, zeroes
/// the three speeds from `0x80C5859C`, and copies the halfword at `0x80C662BC`
/// to `+0x500`.
///
/// # Safety
/// The animation and sub-object must be valid.
///
/// # Confidence
/// medium - all stores and branches are literal; the export prints the
/// `0x801680E0` rate call with no blend constant at this site.
pub unsafe fn fn_80c396e0(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_63D0), // observed: "chase"
    )]);
    let previous = call_f32_1(0x8016_8080, (actor + 0x644) as u32) as f64;
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8604)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    platform::call1(crate::platform::rel(0x80C3_9410), actor as u32);
    // unknown: the export prints this rate call with only the animation object.
    platform::call1(0x8016_80E0, (actor + 0x644) as u32);
    call_f64_1(0x8016_8FE0, previous, (actor + 0x644) as u32);

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CC44));
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_859C));
    let facing = platform::read_f32(actor + 0xE84) < crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing as u8);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    platform::write_u16(actor + 0x500, platform::read_u16(crate::platform::rel(0x80C6_62BC)));
}

/// State entry that binds the `wait` clip and enters state 1.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c39eb0`, address `0x80C39EB0`, size 200 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c39eb0_FUN_80c39eb0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, the `+0x658`
///   sub-object, timer `+0x500`, speed field `+0xF4` and state `+0x360`.
///
/// # Side effects
/// Binds `wait` (`0x80C66368`) with blend `0x80C5860C` and rate `0x80C585A0`,
/// notifies the sub-object with `0x8082CC04`, writes timer `10`, drops
/// `0x80C5859C` into `+0xF4` and advances to state 1.
///
/// # Safety
/// The animation and sub-object must be valid.
///
/// # Confidence
/// high - the clip string, notification and all three stores are literal.
pub unsafe fn fn_80c39eb0(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_6368), // observed: "wait"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_860C)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_85A0)) as f64,
        (actor + 0x644) as u32,
    );

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CC04));
    }

    platform::write_u16(actor + 0x500, 10);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_859C))));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// State entry with a conditional clip rebind that starts the `+0x520`
/// facing-scaled turn.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3ae00`, address `0x80C3AE00`, size 332 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3ae00_FUN_80c3ae00.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644`, facing byte `+0x348`, `+0x658` sub-object and the
///   `+0x520` direction-scale slot.
///
/// # Side effects
/// When the effect table and its first word are non-zero, captures the clip
/// value, rebinds the current clip with blend `0x80C5860C`, restores the value
/// and applies rate `0x80C585A0`. Always zeroes the three speeds from
/// `0x80C5859C`, derives the facing from `0x80096240`, writes `+0x794 = 1`,
/// stores `direction * slot(+0x520)` at `+0x102`, and notifies the `+0x658`
/// sub-object with `0x8082CE04`.
///
/// # Safety
/// The effect table, animation and sub-object must be valid.
///
/// # Confidence
/// medium - the conditional bind, the facing table and the multiplies are
/// literal; the export prints the clip lookup with no name argument.
pub unsafe fn fn_80c3ae00(actor: usize) {
    let table = platform::read_u32(actor + 0x760) as usize;
    if table != 0 && platform::read_u32(table) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        let previous = call_f32_1(0x8016_8080, (actor + 0x644) as u32) as f64;
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_860C)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(0x8016_8FE0, previous, (actor + 0x644) as u32);
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_85A0)) as f64,
            (actor + 0x644) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_859C));
    platform::write_u32(actor + 0xE8, speed);
    platform::write_u32(actor + 0xEC, speed);
    platform::write_u32(actor + 0xF0, speed);

    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    platform::write_u8(actor + 0x348, side);
    let scale = vcall1(actor + 0x60, 0x520, actor as u32) as i16;
    let direction = platform::read_u8(0x8042_C1A0 + side as usize) as i8;
    platform::write_u32(actor + 0x794, 1);
    platform::write_u16(
        actor + 0x102,
        (direction as i32 * scale as i32) as i16 as u16,
    );

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CE04));
    }
}

/// State entry that sets the horizontal speed and the `+0xF4` impulse from the
/// facing side and the current tier.
///
/// The tier comes from `(*(actor + 0x5F8))->vtable[+0x0C]` and `[+0x10]`: a
/// non-zero first tier uses `2.0`, a zero first tier uses `2.5` when the second
/// tier is zero and `2.0` otherwise. The signed direction byte at
/// `0x8042C1A0[+0x348]` is converted with the `0x43300000` idiom against the
/// bias at `0x80C585E0` and multiplied by the selected tier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c399b0`, address `0x80C399B0`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c399b0_FUN_80c399b0.c`.
///
/// # Arguments
/// * `actor` - actor with side byte `+0x348` and speed fields `+0xE8..+0xF4`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0xF4`, `+0x11C` and again `+0xEC`.
///
/// # Safety
/// The `+0x5F8` object must be live.
///
/// # Confidence
/// high - the tier branches, the direction byte and the bias address are
/// literal.
pub unsafe fn fn_80c399b0(actor: usize) {
    let tier_object = platform::read_u32(actor + 0x5F8) as usize;
    let first = vcall0(tier_object, 0x0C);
    let mut factor = platform::read_f32(crate::platform::rel(0x80C6_62B0));

    if first == 0 {
        let second = vcall0(tier_object, 0x10);
        factor = platform::read_f32(crate::platform::rel(0x80C6_62B8));
        if second != 0 {
            factor = platform::read_f32(crate::platform::rel(0x80C6_62B4));
        }
    }

    let zero = platform::read_f32(crate::platform::rel(0x80C5_859C));
    let side = platform::read_u8(0x8042_C1A0 + crate::game::layouts::DActor::at(actor as usize).facing() as usize) as i8;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    let impulse = int_to_double(
        side as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_85E0)),
    ) as f32;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(impulse * factor);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(platform::read_f32(crate::platform::rel(0x80C6_62C0)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
}

/// Tail-branches to the `main.dol` helper `0x800AE500`.
///
/// The raw text is one instruction, `b 0x800AE500`, so every register is
/// inherited from the caller. The `main.dol` inventory has no recovered body
/// for `0x800AE500`; the two other call sites in this module ([`fn_80c02b20`]
/// and [`fn_80c102a0`]) are exported as argument-less calls, so it is modelled
/// as a no-argument call.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ae500` at `0x80C3AF50` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3af50_thunk_EXT_FUN_800ae500.c`
///
/// # Arguments
/// None modelled; the target's argument registers are inherited.
///
/// # Returns
/// Nothing modelled; the target's `r3` is passed through to the original
/// caller unchanged by the branch.
///
/// # Side effects
/// Whatever `0x800AE500` does; `// inferred:` both known call sites are effect
/// teardown/reset code.
///
/// # Safety
/// The caller must leave the register state that `0x800AE500` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// argument list are absent from the `main.dol` inventory, so the call model
/// cannot be proven.
pub unsafe fn fn_80c3af50() {
    platform::call0(0x800A_E500);
}

/// Tail-branches to the `main.dol` helper `0x800AE510`.
///
/// The raw text is one instruction, `b 0x800AE510`, so every register is
/// inherited from the caller. `0x800AE510` has no recovered body in the
/// `main.dol` inventory, so it is modelled as a no-argument call.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ae510` at `0x80C3AF60` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3af60_thunk_EXT_FUN_800ae510.c`
///
/// # Arguments
/// None modelled; the target's argument registers are inherited.
///
/// # Returns
/// Nothing modelled; the target's `r3` is passed through to the original
/// caller unchanged by the branch.
///
/// # Side effects
/// Whatever `0x800AE510` does.
///
/// # Safety
/// The caller must leave the register state that `0x800AE510` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// argument list are absent from the `main.dol` inventory, so the call model
/// cannot be proven.
pub unsafe fn fn_80c3af60(this: u32) {
    // `b 0x800AE510`: a tail call with r3 unchanged.
    platform::call1(0x800A_E510, this);
}
