//! `daKoopaFire_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Turns the object toward its linked target and rebuilds its facing vector.
///
/// The object word at `+0x6D8` is resolved with `0x80162D00`; when it is null
/// the whole body is skipped and only the virtual tail call runs. Otherwise the
/// target position is read with `0x8006CED0` and the two deltas
/// `(sample[1] - [+0xB0], sample[0] - [+0xAC])` are handed to the atan-style
/// helper `0x801611C0`, which returns a signed 16-bit angle.
///
/// The stored halfword `+0x104` is first biased by `+0x4000` and then stepped
/// toward that angle with `0x8015F4F0` (target in `r4`, step `0x64` in `r5`,
/// value in place at `r3`; it returns `1` when the target is reached). The
/// stepped halfword, read through GQR3 as an unsigned sample, is scaled by
/// `0x807CACCC` (`0.00390625`) and fed to the sine/cosine pair
/// `0x80237BD0`/`0x80237C40`; their results, times the per-character factor
/// selected by `(+4 & 0xF)` from the float table at `0x807F6678`, become the
/// `+0xEC`/`+0xE8` lanes. `+0xF0` is reset to `0x807CACB0` (zero), `+0x100`
/// and `+0x102` are cleared, and `+0x104` is stored back without the bias.
/// Finally virtual slot `0xF0` of the `+0x60` table is invoked with `this`.
///
/// # Original
/// - Ghidra: `FUN_806bbb90` at `0x806B_BB90` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bbb90_FUN_806bbb90.c`
///
/// # Arguments
/// * `this` - live object; vtable `+0x60`, target handle `+0x6D8`, position
///   lanes `+0xAC`/`+0xB0`, per-character index `+4`, output lanes
///   `+0xE8`/`+0xEC`/`+0xF0` and angle triple `+0x100`/`+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162D00`, `0x8006CED0`, `0x801611C0`, `0x8015F4F0`,
/// `0x80237BD0`, `0x80237C40` and virtual slot `0xF0`; writes `this + 0xE8`,
/// `+0xEC`, `+0xF0`, `+0x100`, `+0x102` and `+0x104`.
///
/// # Safety
/// `this` must be live, its `+0x60` table valid, and the `0x807F6678` table
/// readable for the nibble-selected entry (`0x807F6678 + 4 * (nibble)`).
///
/// # Confidence
/// high - every store, call and branch is literal in the raw words. The
/// `ldexpf`/`unaff_GQR0` blocks in the export are compiler-save noise and are
/// not modelled; both `psq_l` words are GQR3 (type 5) single-element reads, so
/// the dequantise is `value as u16 as f32`. `// observed:` the `extsh` at
/// `0x806B_BBFC` is `extsh r4,r3` (X-form: source in 6-10, destination in
/// 11-15, the same idiom as `0x806B_9994` and `0x8016_1364`), i.e. the
/// sign-extended `r3` angle is moved to `r4` for the step call. Which of
/// `0x80237BD0`/`0x80237C40` is sine is `// inferred:` from the sibling
/// translations [`fn_807669b0`] and [`fn_80766a70`].
pub unsafe fn fn_806bbb90(this: usize) {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x6D8));
    if target != 0 {
        // observed: 0x8006CED0 writes a three-float position; only the first
        // two lanes are read here.
        let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8006_CED0, sample.as_mut_ptr() as u32, target);

        // observed: f1 = sample[1] - [+0xB0], f2 = sample[0] - [+0xAC]; the
        // sibling 0x806B9800 feeds the same (y, x) order to 0x801611C0.
        let delta_y = sample[1] - crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let delta_x = sample[0] - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
        let aim = call_f32x2(0x8016_11C0, delta_y, delta_x) as u16 as i16;

        let mut angle = crate::platform::GuestLocal::new( (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(0x4000));
        // observed: 0x8015F4F0 reads `*(i16*)r3`, compares it with the target
        // in r4 and steps it by at most r5, writing the result in place.
        abi_call3!(
            0x8015_F4F0,
            ((angle.as_mut_ptr() as *mut u16)) as u32,
            aim as i32 as u32,
            0x64,
        );

        // observed: both psq_l reads (0x806BBC2C/0x806BBC50) load the same
        // stepped halfword; GQR3 type 5 makes it `value as u16 as f32`.
        let radians = platform::read_f32(crate::platform::rel(0x807C_ACCC)) * (*angle as f32);
        let cosine = f32_of_f32(0x8023_7C40, radians);
        let sine = f32_of_f32(0x8023_7BD0, radians);

        let scale = platform::read_f32(
            crate::platform::rel(0x807F_6678) + (platform::read_u32(this + 4) & 0xF) as usize * 4,
        );

        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(scale * sine);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(scale * cosine);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_ACB0)));
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_sub(0x4000)) as i16);
    }

    // observed: the tail call is `(**(this+0x60+0xF0))(this)`.
    actor_method0(this, 0xF0);
}
