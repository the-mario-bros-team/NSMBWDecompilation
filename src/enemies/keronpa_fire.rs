//! `daKeronpaFire_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Integrates the fire actor's velocity and grows or clamps its scale.
///
/// # Original
/// `FUN_806b2df0`, `0x806b2df0`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2df0_FUN_806b2df0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x510`-byte fire actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decays the speed through [`fn_806b29c0`], advances `+0xAC`/`+0xB0` by the
/// speed times `+0x3D0`/`+0x3D4`, grows the three scale floats at
/// `+0xDC..+0xE4` while `+0x50C` is set, and reports a collision through
/// [`fn_806b2930`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - all arithmetic, both clamps and the collision call are explicit;
/// the lost `this` of `0x806B29C0` is reconstructed from `r3`.
pub unsafe fn fn_806b2df0(actor: usize) {
    // observed: the C prints `FUN_806b29c0();`; `r3` still holds the actor.
    fn_806b29c0(actor);

    let speed = crate::game::layouts::DBaseActor::at(actor as usize).forward_speed();
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + speed * platform::read_f32(actor + 0x3D0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + speed * platform::read_f32(actor + 0x3D4));

    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    if platform::read_u8(actor + 0x50C) != 0 {
        let growth = platform::read_f32(actor + 0x3D8) + platform::read_f32(crate::platform::rel(0x807C_AA10));
        platform::write_f32(actor + 0x3D8, growth);
        let limit = platform::read_f32(crate::platform::rel(0x807C_A9F4));
        let mut scale = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + growth;
        if growth <= zero && scale <= limit {
            platform::write_u8(actor + 0x50C, 0);
            scale = limit;
        }
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(scale);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(scale);
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(scale);
    }

    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    if abi_call1!(0x8006_DB30, actor + 0x1EC) != 0 {
        fn_806b2930(actor, position.as_ptr() as usize);
    }
}

/// Advances the limp/recover timer and the bob derived from `+0x506`.
///
/// Clears the limp flag and starts the recovery countdown when `+0x508` is set,
/// drains `+0xDC` by `0.125` while `+0x50A` is set, steps the `+0x506` angle by
/// `0x800` (clamping a negative result to `1.0`), and finally writes
/// `1.0 + 0.5 * sin(angle)` into the three bob floats.
///
/// # Original
/// - Ghidra: `FUN_806b2bb0` at `0x806B2BB0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2bb0_FUN_806b2bb0.c`
///
/// # Arguments
/// * `this` - object with `+0x506` angle, `+0x508..+0x50B` flags, the
///   `+0xDC..+0xE4` bob floats, vtable `+0x60` and sub-object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the flag bytes, the angle halfword and the three bob floats; calls the
/// `+0x98` virtual of `this+0x60`, the sine helper `0x80237BD0`, and the `+0x18`
/// virtual of `this+0x394` with descriptor `0x8082C1D8`.
///
/// # Safety
/// `this` must be a live actor with both vtables present.
///
/// # Confidence
/// high - the `qr3` load is u16 (GQR3 = 0x00050005) and every branch, store and
/// call target is literal.
pub unsafe fn fn_806b2bb0(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    let step = platform::read_f32(crate::platform::rel(0x807C_A9FC));
    let one = platform::read_f32(crate::platform::rel(0x807C_A9F4));

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_508() != 0 {
        // observed: the virtual takes no explicit argument besides `this`.
        vmethod0(this, 0x98);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_508(0);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50a(1);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_50a() != 0 {
        let mut value = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + step;
        if value <= zero {
            crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50a(0);
            value = zero;
        }
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(value);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(value);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(value);
    }

    // observed: `lha 0x506`; a negative post-increment is clamped to 0 and 1.0.
    let mut angle = crate::game::layouts::DaKeronpaFire::at(this as usize).unk_506() as i16 as i32;
    if angle != 0 {
        angle += 0x800;
        if angle < 0 {
            angle = 0;
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
        }
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_506(angle as u16);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_509() != 0 {
        // observed: reload the flag, store 0x800 into the angle, then reuse it.
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_509(0);
        crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_506(0x800);
        angle = 0x800;
    }

    if angle as i16 != 0 {
        let sine = f32_of_f32(
            0x8023_7BD0,
            (angle as u16) as f32 * platform::read_f32(crate::platform::rel(0x807C_AA00)),
        );
        let bob = sine * platform::read_f32(crate::platform::rel(0x807C_AA04)) + one;
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(bob);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(bob);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(bob);
    }

    if crate::game::layouts::DaKeronpaFire::at(this as usize).unk_50b() != 0 {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_C1D8));
    }
}

/// Initialises the swinging base: clears the tri-float, seeds the sway factors
/// and dispatches the class vfunc.
///
/// # Original
/// - Ghidra: `FUN_806b2d10` at `0x806B2D10` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2d10_FUN_806b2d10.c`
///
/// # Arguments
/// * `this` - object with a class vtable at `+0x60`; `+0x504` phase,
///   `+0x3D0`/`+0x3D4` sin/cos outputs, `+0x120` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `0x9C` of `this+0x60`, then writes the three tri-floats,
/// `+0x3D8`, the `0x80` flag bit, both sway outputs, `+0x10C`, `+0x50C` and
/// `+0x36D`.
///
/// # Safety
/// `this` must be a live object with a valid class vtable.
///
/// # Confidence
/// medium - every constant, offset and the vfunc slot are literal; the vfunc
/// itself is a runtime dispatch.
pub unsafe fn fn_806b2d10(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A9F8));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(zero);
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d8(platform::read_f32(crate::platform::rel(0x807C_AA08)));

    // observed: plain class-vtable dispatch, no extra arguments.
    vmethod0(this, 0x9C);

    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(crate::game::layouts::DBaseActor::at(this as usize).flags_120() | 0x80);

    let phase = crate::game::layouts::DaKeronpaFire::at(this as usize).unk_504();
    let radians = phase as f32 * platform::read_f32(crate::platform::rel(0x807C_AA00));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d4(f32_of_f32(0x8023_7BD0, radians));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_3d0(f32_of_f32(0x8023_7C40, radians));

    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_AA0C)));
    crate::game::layouts::DaKeronpaFire::at(this as usize).set_unk_50c(1);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(4);
}
