//! `daLineTrain_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the riders latched in the `+0x1393` mask.
///
/// # Original
/// - Ghidra: `FUN_806ed310` at `0x806ed310` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed310_FUN_806ed310.c`
///
/// # Arguments
/// * `manager` - object whose `+0x1393` byte holds up to four rider bits.
///
/// # Returns
/// The number of set bits among bits 0..3.
///
/// # Side effects
/// None.
///
/// # Safety
/// `manager` must be readable.
///
/// # Confidence
/// high - the four shifts, masks and sum are literal.
pub unsafe fn fn_806ed310(manager: usize) -> u8 {
    let mask = platform::read_u8(manager + 0x1393);
    (mask & 1) + (mask >> 1 & 1) + (mask >> 2 & 1) + (mask >> 3 & 1)
}

/// Re-applies the `+0x80` animation target to every cart.
///
/// # Original
/// - Ghidra: `FUN_806ed460` at `0x806ed460` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed460_FUN_806ed460.c`
///
/// # Arguments
/// * `manager` - line-train manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806ec420`] for every pointer in `+0x1024..+0x1388`.
///
/// # Safety
/// The cart array must be fully populated.
///
/// # Confidence
/// high - the do/while loop bounds and the call are literal.
pub unsafe fn fn_806ed460(manager: usize) {
    let end = platform::read_u32(manager + 0x1388) as usize;
    let mut cursor = manager + 0x1024;
    loop {
        fn_806ec420(platform::read_u32(cursor) as usize);
        cursor += 4;
        if cursor >= end {
            break;
        }
    }
}

/// Marks every cart for the leave-state transition.
///
/// # Original
/// - Ghidra: `FUN_806ed4b0` at `0x806ed4b0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed4b0_FUN_806ed4b0.c`
///
/// # Arguments
/// * `manager` - line-train manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x17D` on every cart.
///
/// # Safety
/// The cart array must be fully populated.
///
/// # Confidence
/// high - the loop bound and the single store are literal.
pub unsafe fn fn_806ed4b0(manager: usize) {
    let end = platform::read_u32(manager + 0x1388) as usize;
    let mut cursor = manager + 0x1024;
    loop {
        let cart = platform::read_u32(cursor) as usize;
        cursor += 4;
        platform::write_u8(cart + 0x17D, 1);
        if cursor >= end {
            break;
        }
    }
}

/// Sets the movement mode from the slope between two points.
///
/// # Original
/// - Ghidra: `FUN_806ed4e0` at `0x806ed4e0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ed4e0_FUN_806ed4e0.c`
///
/// # Arguments
/// * `this` - live mover.
/// * `from` - two-float start point.
/// * `to` - two-float end point.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the mode word at `+0x3C`, copies both points through `0x800DB590` and
/// runs the virtual `+0xC`.
///
/// # Safety
/// Both points must be readable; `this` must be live.
///
/// # Confidence
/// medium - the comparison chain is literal; the two mode constants are
/// `// inferred:` movement flags.
pub unsafe fn fn_806ed4e0(this: usize, from: usize, to: usize) {
    let dx = platform::read_f32(to) - platform::read_f32(from);
    let mode = if platform::read_f32(crate::platform::rel(0x807C_BF84)) <= dx
        || dx <= platform::read_f32(crate::platform::rel(0x807C_BF88))
    {
        let slope = (platform::read_f32(to + 4) - platform::read_f32(from + 4)) / dx;
        if platform::read_f32(crate::platform::rel(0x807C_BF7C)) < slope
            || slope < platform::read_f32(crate::platform::rel(0x807C_BF8C))
        {
            0x8_0008
        } else {
            0x8_0004
        }
    } else {
        0x8_0008
    };
    platform::write_u32(this + 0x3C, mode);

    let mut start = crate::platform::GuestLocal::new( [
        platform::read_u32(from),
        platform::read_u32(from + 4),
    ]);
    let mut end = crate::platform::GuestLocal::new( [platform::read_u32(to), platform::read_u32(to + 4)]);
    abi_call3!(
        0x800D_B590,
        this,
        start.as_mut_ptr() as u32,
        end.as_mut_ptr() as u32
    );
    let vtable = platform::read_u32(this) as usize;
    abi_call1!(platform::read_u32(vtable + 0xC) as usize, this);
}

/// Starts the Move state when the rider mask is non-empty.
///
/// # Original
/// - Ghidra: `FUN_806edcd0` at `0x806edcd0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806edcd0_FUN_806edcd0.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806ed310`] and, when the count reaches `0x80429CA0`, calls the
/// `+0x394` interface virtual `+0x18` with the Move tag `0x8082E7A8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the comparison and tag are literal; the export drops the `this`
/// argument of `0x806ED310`, which is restored here from the caller.
pub unsafe fn fn_806edcd0(this: usize) {
    let riders = fn_806ed310(this) as u32;
    if platform::read_u32(0x8042_9CA0) <= riders {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_E7A8u32)
        );
    }
}

/// Switches this manager to Move when the actor it follows is already moving.
///
/// # Original
/// - Ghidra: `FUN_806edd80` at `0x806edd80` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806edd80_FUN_806edd80.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the actor at `+0x1380`, queries its `+0x394` interface for the Move
/// tag and calls this manager's `+0x394` virtual `+0x18` when that state is
/// positive.
///
/// # Safety
/// `this` and the looked-up actor must be live.
///
/// # Confidence
/// medium - the virtual chain is literal; the two dropped `this` arguments are
/// restored from the containing objects.
pub unsafe fn fn_806edd80(this: usize) {
    let owner = abi_call1!(0x8016_2D00, crate::game::layouts::DaLineTrain::at(this as usize).unk_1380()) as usize;
    if owner != 0 {
        let interface = platform::read_u32(owner + 0x394) as usize;
        let target =
            abi_call1!(platform::read_u32(interface + 0x28) as usize, owner + 0x394) as usize;
        let vtable = platform::read_u32(target) as usize;
        let state =
            abi_call2!(platform::read_u32(vtable + 0x14) as usize, target, crate::platform::rel(0x8082_E7A8u32));
        if (state as i32) > 0 {
            let own_interface = platform::read_u32(this + 0x394) as usize;
            abi_call2!(
                platform::read_u32(own_interface + 0x18) as usize,
                this + 0x394,
                crate::platform::rel(0x8082_E7A8u32)
            );
        }
    }
}

/// Converts the packed `+0x4` lane field into the `+0x1384` float and latches
/// `+0x138D`.
///
/// The `CONCAT44(0x43300000, ...)` sequence is the standard unsigned-int to
/// double conversion; the `0x807CBFA0` constant is the `2^52` bias.
///
/// # Original
/// - Ghidra: `FUN_806ede10` at `0x806ede10` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ede10_FUN_806ede10.c`
///
/// # Arguments
/// * `this` - live manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1384` and sets `+0x138D`.
///
/// # Safety
/// `this` must be readable and writable.
///
/// # Confidence
/// high - the bit splice, the scale and both stores are literal.
pub unsafe fn fn_806ede10(this: usize) {
    let raw = (platform::read_u32(this + 4) >> 8) & 0xF;
    let converted = f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_BFA0));
    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_138d(1);
    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1384(platform::read_f32(crate::platform::rel(0x807C_BF7C)) * converted as f32);
}

/// Nudges the `+0x1384` scalar toward the `+0x1024` sub-object's curve sample,
/// clamps it to `[0.5, 8.0]`, and emits sound event `0x232`.
///
/// # Original
/// - Ghidra: `FUN_806ede70` at `0x806EDE70` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ede70_FUN_806ede70.c`
///
/// # Arguments
/// * `this` - live actor; sub-object pointer `+0x1024`, tracked scalar `+0x1384`
///   (stored as one `f32`), owner word `+0x0` and position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the `+0x1024` sub-object's `+0xEC` vtable (`+0x28`) and queries the
/// resulting object for tag `0x80358E50` on slot `+0x10`. If that binding is
/// absent it samples `0x800C1530(obj+0x80)` as an unsigned halfword, feeds
/// `sample * 0.00390625` through `0x80237BD0`, adds `curve * -0.03125` to the
/// scalar, and clamps it to `[0.5, 8.0]`. It then stores the scalar back and
/// emits event `0x232` with `(i16)(256.0 * scalar)`.
///
/// # Safety
/// `this` and its `+0x1024` sub-object must be live; the sound manager at
/// `0x8042_9D5C` must be initialised.
///
/// # Confidence
/// high - the `+0x28`/`+0x10` vtable slots, the `0x80358E50` tag and event
/// `0x232` are literal; the pool values `0x807CBF44 = 0.00390625`,
/// `0x807CBF74 = 0.03125` (negated), `0x807CBF7C = 0.5`, `0x807CBF70 = 8.0`
/// (the `bge`/`ble` clamp window) and `0x807CBFA8 = 256.0` all decode from the
/// raw words. The `psq_l f1,...,1,3` sample is GQR3 unsigned 16-bit. The
/// numeric role of `0x80237BD0` is `// unknown:`; it is modelled as a literal
/// `f32 -> f32` call, matching the `fmuls` on its `f1` result.
pub unsafe fn fn_806ede70(this: usize) {
    let mut scalar = crate::game::layouts::DaLineTrain::at(this as usize).unk_1384();
    let obj = crate::game::layouts::DaLineTrain::at(this as usize).unk_1024() as usize;
    let vtable = platform::read_u32(obj + 0xEC) as usize;
    let target = platform::call1(
        platform::read_u32(vtable + 0x28) as usize,
        (obj + 0xEC) as u32,
    ) as usize;
    let target_vtable = platform::read_u32(target) as usize;
    let binding = platform::call2(
        platform::read_u32(target_vtable + 0x10) as usize,
        target as u32,
        0x8035_8E50,
    );

    if binding == 0 {
        // observed: 0x800C1530 returns a short; the low halfword is the sample.
        let sample = platform::call1(0x800C_1530, (obj + 0x80) as u32) as u16;
        let curve = call_f32_f32(
            0x8023_7BD0,
            (sample as f32) * platform::read_f32(crate::platform::rel(0x807C_BF44)),
        );
        scalar += curve * -platform::read_f32(crate::platform::rel(0x807C_BF74));

        let lower = platform::read_f32(crate::platform::rel(0x807C_BF7C));
        let upper = platform::read_f32(crate::platform::rel(0x807C_BF70));
        if scalar < lower {
            scalar = lower;
        } else if scalar > upper {
            scalar = upper;
        }
    }

    crate::game::layouts::DaLineTrain::at(this as usize).set_unk_1384(scalar);

    let value = (platform::read_f32(crate::platform::rel(0x807C_BFA8)) * scalar) as i32;
    let manager = platform::read_u32(0x8042_9D5C);
    let owner = platform::read_u32(this);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call6!(
        0x8019_8870,
        manager,
        0x232,
        owner,
        position.as_mut_ptr() as u32,
        (value as i16) as i32 as u32,
        0
    );
}

/// Nudges a ring of actors apart until the two nearest motion samples are more
/// than 32 units apart.
///
/// # Original
/// - Ghidra: `FUN_806ed340` at `0x806E_D340` (288 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806ed340_FUN_806ed340.c`
///
/// # Arguments
/// * `this` - holder of the actor-pointer ring `+0x1024..+0x1388`, the
///   per-step speed `+0x1384` and the exclusive end pointer `+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Snap-steps the first actor once, then for every pointer in
/// `(this+0x1028)..end` copies the actor's two-float sample at `+0x80` through
/// `0x800C_12B0` and calls [`fn_806ec380`] up to 16 times until the squared
/// distance from the previous actor's sample exceeds `0x807C_BF80` (1024.0).
/// The previous sample is then replaced by the current one.
///
/// # Safety
/// Every pointer in the ring must address a live actor with a readable
/// two-float block at `+0x80`; `+0x1388` must be the one-past-end pointer of the
/// ring.
///
/// # Confidence
/// high - the pre-increment ring walk, the sixteen-iteration inner counter
/// (`cmpli 0x10`), the `fcmpo`+`cror` pair against `0x807C_BF80 = 1024.0` and
/// the `x`/`y`-only copy-back are literal; the `GQR0` guards Ghidra prints are
/// compiler noise. The `z` component is never loaded or compared.
pub unsafe fn fn_806ed340(this: usize) {
    let rate = crate::game::layouts::DaLineTrain::at(this as usize).unk_1384();
    let first = crate::game::layouts::DaLineTrain::at(this as usize).unk_1024() as usize;
    fn_806ec380(first, rate);

    let mut previous = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x800C_12B0,
        previous.as_mut_ptr() as u32,
        (first + 0x80) as u32
    );

    let end = crate::game::layouts::DaLineTrain::at(this as usize).unk_1388() as usize;
    let mut slot = this + 0x1028;
    while slot < end {
        let actor = platform::read_u32(slot) as usize;
        let mut current = crate::platform::GuestLocal::new( [0u32; 2]);
        let mut attempt = 0u32;
        loop {
            abi_call2!(
                0x800C_12B0,
                current.as_mut_ptr() as u32,
                (actor + 0x80) as u32
            );
            let dx = f32::from_bits(previous[0]) - f32::from_bits(current[0]);
            let dy = f32::from_bits(previous[1]) - f32::from_bits(current[1]);
            if dx * dx + dy * dy <= 1024.0 {
                break;
            }
            fn_806ec380(actor, rate);
            attempt += 1;
            if attempt >= 0x10 {
                break;
            }
        }
        previous = current;
        slot += 4;
    }
}
