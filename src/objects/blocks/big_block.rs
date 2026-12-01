//! `daEnBigBlock_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Emits the effect that belongs to the brick's current type.
///
/// The type byte `+0x814` indexes the effect-id table `0x80B2B178`; id `6`
/// means "no effect" and returns immediately. The position used for every
/// effect is `(+0xAC, +0xB0 + 0x80B2B1B8[type], +0xB4)`.
///
/// * type `9`: ask `0x800223C0(this, 0)`; while it reports "still breaking" the
///   function returns, and once it is done the type becomes `3`;
/// * type `0x0E`: call `0x80021910(this, 3)` and return;
/// * type `0x0A`: spawn five `0x191` effects, one per `0x10` stride, and
///   return;
/// * every other type: one `0x3C` effect whose mode word is
///   `(+0x818 << 5) | 0x80B2B178[type] | (+0x819 << 31) | 0x80000`.
///
/// # Original
/// - Ghidra: `FUN_80a16410` at `0x80A16410` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16410_FUN_80a16410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor whose type selects the effect.
///
/// # Side effects
/// Writes `+0x814` in the type-`9` path and spawns one or five effects.
///
/// # Safety
/// `this` must be a live actor; the effect manager behind `0x80064610` must be
/// initialised.
///
/// # Confidence
/// medium - the tables and the packed mode word are literal and their contents
/// were read from the REL image; what the `0x191`/`0x3C` effect ids draw is not
/// established by the export.
pub unsafe fn fn_80a16410(this: usize) {
    let brick = platform::read_u8(this + 0x814);
    if platform::read_u32(crate::platform::rel(W68_TABLE_80B2B178) + brick as usize * 4) == 6 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    position[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y()
        + read_f32(crate::platform::rel(W68_TABLE_80B2B1B8) + brick as usize * 4))
    .to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();

    if brick == 9 {
        if call2(W68_FN_800223C0, this as u32, 0) != 0 {
            return;
        }
        platform::write_u8(this + 0x814, 3);
    } else if brick == 0x0E {
        call2(W68_FN_80021910, this as u32, 3);
        return;
    } else if brick == 0x0A {
        let mut index = 0u32;
        let mut mode = 0u32;
        while index < 5 {
            call5(
                FN_80064610,
                0x191,
                mode | 0xC,
                position.as_mut_ptr() as u32,
                0,
                0,
            );
            index += 1;
            mode += 0x10;
        }
        return;
    }

    let effect_word = (platform::read_u8(this + 0x818) as u32) << 5
        | platform::read_u32(crate::platform::rel(W68_TABLE_80B2B178) + platform::read_u8(this + 0x814) as usize * 4)
        | (platform::read_u8(this + 0x819) as u32) << 31
        | 0x8_0000;
    call5(
        FN_80064610,
        0x3C,
        effect_word,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Per-frame handler of the brick: watches the "armed" word and the scene gate.
///
/// When the latched scene byte `+0x81A` is set and neither player mask
/// (`0x8042A078[1]` against `+0x35C`, `0x8042A078` against `+0x358`) matches,
/// the animation is stopped (`0x8007F950`) and the actor switches to
/// `0x80B6F318`. Otherwise, when the armed word `+0x810` is non-zero, the
/// break path [`fn_80a161b0`] runs.
///
/// # Original
/// - Ghidra: `FUN_80a16760` at `0x80A16760` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16760_FUN_80a16760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor.
///
/// # Side effects
/// May stop the animation at `+0x534`, switch state and run the break path.
///
/// # Safety
/// `this` must be a live actor and the two player mask words must be mapped.
///
/// # Confidence
/// high - both gates, the mask operands and the two calls are literal.
pub unsafe fn fn_80a16760(this: usize) {
    if platform::read_u8(this + 0x81A) != 0
        && (platform::read_u32(DAT_8042A07C) & platform::read_u32(this + 0x35C) == 0
            && platform::read_u32(DAT_8042A078) & platform::read_u32(this + 0x358) == 0)
    {
        call1(FN_8007F950, (this + 0x534) as u32);
        switch_state(this, crate::platform::rel(W68_STATE_80B6F318));
        return;
    }

    if platform::read_u32(this + 0x810) != 0 {
        fn_80a161b0(this);
    }
}

/// Arms and re-checks the brick when a player mask matches.
///
/// When either player mask word matches the actor's `+0x358`/`+0x35C` words the
/// actor sets `+0x810`, stops its animation, and repeats the `0x800B0FD0`
/// lookup on its spawn point: a miss switches to `0x80B6F2D8`, a hit retires the
/// actor through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a16820` at `0x80A16820` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16820_FUN_80a16820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor.
///
/// # Side effects
/// Writes `+0x810`, stops the animation at `+0x534`, then switches state or
/// retires the actor.
///
/// # Safety
/// `this` must be a live actor and the `main.dol` globals used by the lookup
/// must be mapped.
///
/// # Confidence
/// high - the masks, the two stores and the three calls are literal.
pub unsafe fn fn_80a16820(this: usize) {
    if platform::read_u32(DAT_8042A07C) & platform::read_u32(this + 0x35C) != 0
        || platform::read_u32(DAT_8042A078) & platform::read_u32(this + 0x358) != 0
    {
        platform::write_u32(this + 0x810, 1);
        call1(FN_8007F900, (this + 0x534) as u32);
        let hit = call4_f64x2(
            W68_FN_800B0FD0,
            read_f32(this + 0x804) as f64,
            read_f32(this + 0x808) as f64,
            DAT_80429F30 as u32,
            platform::read_u8(DAT_8042A1C8 + 0x120E) as u32,
        ) as u16 as i16;
        if hit == 0 {
            switch_state(this, crate::platform::rel(W68_STATE_80B6F2D8));
        } else {
            call1(FN_80162510, this as u32);
        }
    }
}
