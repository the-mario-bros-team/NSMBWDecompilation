//! `dWmPyCamBase_c`: 18 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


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
pub unsafe fn fn_80c55db0(this: usize, owner: u32) -> usize {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C));
    platform::write_u32(this + 0x04, crate::platform::rel(0x80C6_C820));
    platform::write_u32(this + 0x08, owner);
    platform::write_f32(this + 0x0C, zero);
    platform::write_f32(this + 0x10, zero);
    platform::write_f32(this + 0x14, zero);
    platform::write_f32(this + 0x24, zero);
    platform::write_f32(this + 0x28, zero);
    platform::write_f32(this + 0x2C, zero);
    platform::write_u32(this + 0x70, 0);
    platform::write_u32(this + 0x74, 0);
    platform::write_u32(this + 0x78, 0);
    fn_80c508a0(this + 0x7C);

    platform::write_f32(this + 0xB8, zero);
    platform::write_f32(this + 0xBC, zero);
    platform::write_f32(this + 0xC0, zero);
    platform::write_f32(this + 0xC4, zero);
    platform::write_f32(this + 0xC8, zero);
    platform::write_f32(this + 0xCC, zero);
    fn_80c508a0(this + 0xD0);

    platform::write_f32(this + 0x118, zero);
    platform::write_f32(this + 0x11C, zero);
    platform::write_f32(this + 0x120, zero);
    platform::write_f32(this + 0x124, zero);
    fn_80c508a0(this + 0x154);

    // 0x80C59330 holds the IEEE-754 bits of 9999.0; the export stores the
    // word unchanged.
    platform::write_u32(this + 0x190, platform::read_u32(crate::platform::rel(0x80C5_9330)));

    platform::call5(
        0x802D_C9A0,
        (this + 0x1BC) as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0xC,
        8,
    );
    platform::call5(
        0x802D_C9A0,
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
        (this + 0xD0) as u32,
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
/// [`fn_80c00200`], stride `0x0C` and eight slots.
///
/// # Safety
/// `this` must be a live interval object or null.
///
/// # Confidence
/// high - the descriptor order and the two array bounds are literal.
pub unsafe fn fn_80c55f30(this: usize, free_it: i32) -> usize {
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
pub unsafe fn fn_80c56720(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_932C)); // 0.0
    let negative = platform::read_f32(crate::platform::rel(0x80C5_9350)); // -300.0
    let mut direction = crate::platform::GuestLocal::new( [0u32; 3]);

    if platform::read_u32(actor + 0x70) & 2 == 0 {
        direction[0] = (zero - platform::read_f32(actor + 0x160)).to_bits();
        platform::write_f32(actor + 0x154, zero);
        direction[1] = (zero - platform::read_f32(actor + 0x164)).to_bits();
        direction[2] = (zero - platform::read_f32(actor + 0x168)).to_bits();
        platform::write_f32(actor + 0x158, zero);
        platform::write_f32(actor + 0x15C, zero);
        platform::write_u8(actor + 0x17C, 1);
    } else {
        direction[2] = (negative - platform::read_f32(actor + 0x168)).to_bits();
        platform::write_f32(actor + 0x154, zero);
        direction[1] = (zero - platform::read_f32(actor + 0x164)).to_bits();
        direction[0] = (zero - platform::read_f32(actor + 0x160)).to_bits();
        platform::write_f32(actor + 0x158, zero);
        platform::write_f32(actor + 0x15C, negative);
        platform::write_u8(actor + 0x17C, 1);
    }

    let angle = call_f32_1(0x801C_14C0, direction.as_ptr() as u32);
    platform::write_f32(actor + 0x178, angle);

    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(actor + 0x154));
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        2,
        platform::read_u8(actor + 0x17C) as u32,
    );

    platform::write_f32(actor + 0x0C, platform::read_f32(actor + 0x0C) + platform::read_f32(actor + 0x160));
    platform::write_f32(actor + 0x10, platform::read_f32(actor + 0x10) + platform::read_f32(actor + 0x164));
    platform::write_f32(actor + 0x14, platform::read_f32(actor + 0x14) + platform::read_f32(actor + 0x168));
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
/// [`fn_80c509b0`] on `+0xD0`, then adds both velocity and drift to the
/// three position words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three sums and both calls are literal.
pub unsafe fn fn_80c56870(actor: usize) {
    platform::call3(
        crate::platform::rel(0x80C5_6240),
        actor as u32,
        4,
        platform::read_u8(actor + 0xF8) as u32,
    );
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || fn_80c509b0(actor + 0xD0));

    // observed: `+0xE8 + +0xC4` (and siblings) first, then added to the position.
    platform::write_f32(
        actor + 0x24,
        platform::read_f32(actor + 0x24) + (platform::read_f32(actor + 0xE8) + platform::read_f32(actor + 0xC4)),
    );
    platform::write_f32(
        actor + 0x28,
        platform::read_f32(actor + 0x28) + (platform::read_f32(actor + 0xEC) + platform::read_f32(actor + 0xC8)),
    );
    platform::write_f32(
        actor + 0x2C,
        platform::read_f32(actor + 0x2C) + (platform::read_f32(actor + 0xF0) + platform::read_f32(actor + 0xCC)),
    );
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
pub unsafe fn fn_80c560b0(actor: usize) {
    if (platform::read_u32(actor + 0x78) & 0x10) != 0
        && (platform::read_u32(actor + 0x70) & 0x40) == 0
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
pub unsafe fn fn_80c561e0(actor: usize, flag: u32, enable: i32) {
    if flag == 1 {
        platform::write_u32(actor + 0x150, 0);
        if (platform::read_u32(actor + 0x70) & 1) == 0 && enable == 1 {
            platform::write_u32(actor + 0x150, 1);
        }
    }

    if enable != 0 {
        platform::write_u32(actor + 0x70, platform::read_u32(actor + 0x70) | flag);
    } else {
        platform::write_u32(actor + 0x70, platform::read_u32(actor + 0x70) & !flag);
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
pub unsafe fn fn_80c562a0(actor: usize) {
    let flags = platform::read_u32(actor + 0x70);
    if (flags & 1) != 0 || (flags & 0x80) != 0 {
        if platform::read_i32(actor + 0x150) == 0 {
            let index = (flags & 0x80).leading_zeros() >> 5;
            vcall2(actor + 4, 0x48, actor as u32, index);
        } else {
            platform::write_i32(actor + 0x150, platform::read_i32(actor + 0x150) - 1);
        }
    }

    if (platform::read_u32(actor + 0x70) & 0x10) != 0 {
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
pub unsafe fn fn_80c56950(actor: usize) {
    if (platform::read_u32(actor + 0x78) & 0x20) != 0 {
        let blend = platform::read_f32(crate::platform::rel(0x80C5_9374)); // 0.2
        let keep = platform::read_f32(crate::platform::rel(0x80C5_933C)) - blend; // 1.0 - 0.2
        let old_x = platform::read_f32(actor + 0xC);
        let old_y = platform::read_f32(actor + 0x10);
        let old_z = platform::read_f32(actor + 0x14);

        platform::write_f32(
            actor + 0xC,
            platform::read_f32(actor + 0x30) * keep + old_x * blend,
        );
        platform::write_f32(
            actor + 0x10,
            platform::read_f32(actor + 0x34) * keep + old_y * blend,
        );
        platform::write_f32(
            actor + 0x14,
            platform::read_f32(actor + 0x38) * keep + old_z * blend,
        );
    }

    platform::write_u32(actor + 0x30, platform::read_u32(actor + 0xC));
    platform::write_u32(actor + 0x34, platform::read_u32(actor + 0x10));
    platform::write_u32(actor + 0x38, platform::read_u32(actor + 0x14));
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
pub unsafe fn fn_80c56b20(_unused: u32, mask: u32) -> u32 {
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
pub unsafe fn fn_80c56390(actor: usize) -> f64 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let stage = platform::read_u32(0x8042_A1AC) as usize;

    let mut first: [f32; 3];
    let mut second: [f32; 3];

    let query = platform::call1(crate::platform::rel(0x807A_7F80), stage as u32);
    if query == 0 || platform::call1(0x8010_15E0, stage as u32) == 0x44 {
        if platform::read_i32(manager + 0x22C) == platform::read_i32(manager + 0x230) {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64; // 0.0
        }
        if platform::read_i32(manager + 0x22C) < 0 || platform::read_i32(manager + 0x230) < 0 {
            return platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64;
        }

        let mut player = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            player.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            platform::read_u32(manager + 0x22C),
        );
        first = *player;

        let mut destination = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            0x8010_0200,
            destination.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            platform::read_u32(manager + 0x230),
        );
        second = *destination;
    } else {
        first = [
            platform::read_f32(manager + 0x264),
            platform::read_f32(manager + 0x268),
            platform::read_f32(manager + 0x26C),
        ];
        second = [
            platform::read_f32(manager + 0x1FC),
            platform::read_f32(manager + 0x200),
            platform::read_f32(manager + 0x204),
        ];
        if platform::read_f32(crate::platform::rel(0x80C5_9330)) != platform::read_f32(actor + 0x190) {
            second[1] = first[1] + platform::read_f32(actor + 0x190);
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
        platform::read_f32(manager + 0xAC),
        0.0,
        platform::read_f32(manager + 0xB4),
    ]);
    let mut d = crate::platform::GuestLocal::new( [
        platform::read_f32(manager + 0xB8),
        0.0,
        platform::read_f32(manager + 0xC0),
    ]);
    let squared_b = call_f32_2(0x801C_1650, c.as_mut_ptr() as u32, d.as_mut_ptr() as u32);
    let distance_b = sqrt(squared_b) as f64;

    if platform::read_f32(crate::platform::rel(0x80C5_932C)) as f64 == distance_a {
        distance_a = (platform::read_f32(manager + 0xB0)
            - platform::read_f32(manager + 0xBC)) as f64;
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
/// [`fn_80c536f0`] and [`fn_80c55220`].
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
pub unsafe fn fn_80c566f0(out: usize, source: usize, a: usize, b: usize, c: usize) {
    let c_y = platform::read_f32(c + 4);
    let b_y = platform::read_f32(b + 4);
    let a_y = platform::read_f32(a + 4);
    platform::write_u32(out, platform::read_u32(source + 0x24));
    platform::write_u32(out + 8, platform::read_u32(source + 0x2C));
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
pub unsafe fn fn_80c55a90(value: u32, object: usize) {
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
/// * `_unused` - first word forwarded to [`fn_80c56b20`]; never read there.
/// * `mask` - the controller bit passed to [`fn_80c56b20`].
///
/// # Returns
/// `0..7` for the first set bit, or `8` when no bit is set.
///
/// # Side effects
/// None beyond the [`fn_80c56b20`] call.
///
/// # Safety
/// None; pure arithmetic.
///
/// # Confidence
/// medium - the eight unrolled bit tests are literal; the second argument is
/// inferred because the export prints `fn_80c56b20()` without arguments while
/// its caller at `0x80C56EC0` passes `(iVar7, param_4)`.
pub unsafe fn fn_80c56b90(_unused: u32, mask: u32) -> u32 {
    let flags = fn_80c56b20(_unused, mask);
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
pub unsafe fn fn_80c56e00(base: usize) {
    let mut index = 0usize;
    while index < 8 {
        platform::write_i32(base + 0x194 + index * 4, -1);
        platform::write_u8(base + 0x1B4 + index, 0);
        platform::write_f32(
            base + 0x1BC + index * 0x0C,
            platform::read_f32(0x8037_7DC8),
        );
        platform::write_f32(
            base + 0x1C0 + index * 0x0C,
            platform::read_f32(0x8037_7DCC),
        );
        platform::write_f32(
            base + 0x1C4 + index * 0x0C,
            platform::read_f32(0x8037_7DD0),
        );
        platform::write_f32(
            base + 0x21C + index * 0x0C,
            platform::read_f32(0x8037_7DC8),
        );
        platform::write_f32(
            base + 0x220 + index * 0x0C,
            platform::read_f32(0x8037_7DCC),
        );
        platform::write_f32(
            base + 0x224 + index * 0x0C,
            platform::read_f32(0x8037_7DD0),
        );
        platform::write_u8(base + 0x27C + index, 0);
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
pub unsafe fn fn_80c56240(this: usize, flag: u32, enable: i32) {
    if enable != 0 {
        platform::write_u32(this + 0x74, platform::read_u32(this + 0x74) | flag);
    } else {
        platform::write_u32(this + 0x74, platform::read_u32(this + 0x74) & !flag);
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
pub unsafe fn fn_80c56270(this: usize, flag: u32, enable: i32) {
    if enable != 0 {
        platform::write_u32(this + 0x78, platform::read_u32(this + 0x78) | flag);
    } else {
        platform::write_u32(this + 0x78, platform::read_u32(this + 0x78) & !flag);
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
pub unsafe fn fn_80c56910(this: usize) {
    if (platform::read_u32(this + 0x70) & 4) != 0 {
        platform::write_u32(this + 0x0C, platform::read_u32(this + 0x18));
    }
    if (platform::read_u32(this + 0x70) & 8) != 0 {
        platform::write_u32(this + 0x14, platform::read_u32(this + 0x20));
        platform::write_u32(this + 0x10, platform::read_u32(this + 0x1C));
    }
}

/// Probes the route tile selected by an input mask and publishes the result.
///
/// The route table and actor are the incoming `r3` and `r4`. The mask is mapped
/// by [`fn_80c56b20`] and its set-bit
/// index by [`fn_80c56b90`]. The selected row is resolved through `0x801002C0`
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
pub unsafe fn fn_80c56ec0(
    actor: usize,
    table: usize,
    index: i32,
    mask: u32,
) -> u32 {
    let world = platform::read_u32(0x8042_A18C) as usize;

    fn_80c56b20(actor as u32, mask);
    let bit = platform::in_frame(crate::platform::rel(0x80C5_6B90u32), || fn_80c56b90(actor as u32, mask)) as usize;
    let slot = actor + bit * 4;

    let row = table + 0x0C;
    let row_base = platform::read_u32(row) as usize;
    let mut tile = platform::call2(
        0x8010_02C0,
        world as u32,
        (row_base + index as usize * 5) as u32,
    );

    if index == platform::read_i32(slot + 0x194) {
        platform::write_u8(actor + bit + 0x1B4, 0);
    }

    let flag_ptr = actor + bit + 0x1B4;
    if platform::read_u8(flag_ptr) == 0 {
        let world_base = world
            + platform::read_u32(world + 0x338C).wrapping_mul(0x16518) as usize
            + 0x3394;
        if platform::call3(0x800F_57A0, world_base as u32, tile, mask) != 0 {
            let mut next = index + 1;
            while next < platform::read_i32(table + 0x10) {
                let next_row = row_base + next as usize * 5;
                if platform::call1(0x800F_9970, next_row as u32) != 1 {
                    tile = platform::call2(0x8010_02C0, world as u32, next_row as u32);
                    let world_base = world
                        + platform::read_u32(world + 0x338C)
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
                        platform::write_i32(slot + 0x194, next);
                    }
                    break;
                }
                next += 1;
            }
        }
    }

    platform::read_u8(flag_ptr) as u32
}
