//! `daEnBossWendy_c`: 5 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Binds the `damage` clip to the model and the damage-animation object and
/// resets the motion fields to enter the hurt state.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4d1c0`, address `0x80C4D1C0`, size 320 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4d1c0_FUN_80c4d1c0.c`.
///
/// # Arguments
/// * `actor` - actor with the name source at `+0x600`, the model at `+0x604`,
///   the main animation at `+0x644`, the damage animation at `+0x6AC` and the
///   class vtable at `+0x60`.
///
/// # Side effects
/// Binds the clip named at `0x80C6AB78` twice (main and damage object), sets
/// blend/rate from `0x80C58F78`/`0x80C58F74`, clears `+0x432`, zeros the
/// speeds, stores the side from `0x80096240` at `+0x348`, writes the heading
/// from the `0x8042C1A4` table to `+0x102`, sets `+0x794 = 1`, and calls the
/// `+0x598` slot.
///
/// # Safety
/// The model/animation objects and the class slots must be valid.
///
/// # Confidence
/// high - the clip name, dual bind sequence, table and offsets are literal.
pub unsafe fn fn_80c4d1c0(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C6_AB78));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + 0x644) as u32,
    );

    let damage = platform::call2(0x8023_A200, (actor + 0x600) as u32, crate::platform::rel(0x80C6_AB78));
    let mut damage_word = crate::platform::GuestLocal::new( [damage]);
    platform::write_u32(actor + 0x6A8, damage);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        damage_word.as_mut_ptr() as u32,
        0,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8F78));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8FF0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));

    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let heading = read_i16(0x8042_C1A4 + side as usize * 2);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading as u16) as i16);
    platform::write_u32(actor + 0x794, 1);
    vcall1(actor + 0x60, 0x598, actor as u32);
}

/// Enters the `demo_escapeA2` clip, clears the velocity and sets state 1.
///
/// The clip name `0x80C6AC0C` (`demo_escapeA2`) is fetched with `0x8023A0B0`,
/// bound with `0x801651F0`, and blended with the constants at `0x80C58F78`
/// (0.0) and `0x80C58F74` (1.0). The same name feeds the secondary animation at
/// `+0x6AC` through `0x8023A200`/`0x80166BD0`/`0x80166F10`. The three velocity
/// words `+0xE8/+0xEC/+0xF0` are cleared, class slot `+0x550` receives 1.0 and
/// the actor, controller slot `+0x30` receives clip `0x558` and the signed
/// halfword at `+0x5F0`, and the global at `0x80429D40 + 0x18` gets `+0x3D4 = 1`
/// when non-null. Class slot `+0x59C` runs last, then the vertical speed is set
/// to `0x80C58FF8` (-160.0) and the state counter `+0x360` to 1.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4d570`, address `0x80C4D570`, size 344 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4d570_FUN_80c4d570.c`.
///
/// # Arguments
/// * `actor` - boss actor with the animation, controller and velocity fields
///   named above.
///
/// # Side effects
/// Two clip binds, six animation/blend calls, two class-slot calls, one
/// controller call, one optional global write and six state writes.
///
/// # Safety
/// The model, animation and controller objects must be initialized and the
/// string at `0x80C6AC0C` must be a valid clip name.
///
/// # Confidence
/// high - every offset, constant and string address is literal.
pub unsafe fn fn_80c4d570(actor: usize) {
    let mut primary_clip = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_AC0C),
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        primary_clip.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + 0x644) as u32,
    );

    let mut secondary_clip = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_AC0C),
    )]);
    platform::write_u32(actor + 0x6A8, secondary_clip[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        secondary_clip.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );

    let zero_velocity = platform::read_u32(crate::platform::rel(0x80C5_8F78));
    platform::write_u32(actor + 0xE8, zero_velocity);
    platform::write_u32(actor + 0xEC, zero_velocity);
    platform::write_u32(actor + 0xF0, zero_velocity);

    let vtable = platform::read_u32(actor + 0x60) as usize;
    let impulse = platform::read_u32(vtable + 0x550) as usize;
    call_f64_1(
        impulse,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        actor as u32,
    );
    vcall4(
        actor + 0x544,
        0x30,
        (actor + 0x544) as u32,
        0x558,
        read_i16(actor + 0x5F0) as i32 as u32,
        0,
    );

    let manager = platform::read_u32(0x8042_9D40) as usize;
    let camera = platform::read_u32(manager + 0x18) as usize;
    if camera != 0 {
        platform::write_u32(camera + 0x3D4, 1);
    }

    let class_vtable = platform::read_u32(actor + 0x60) as usize;
    let class_fn = platform::read_u32(class_vtable + 0x59C) as usize;
    platform::call1(class_fn, actor as u32);
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(0x80C5_8FF8)));
    platform::write_u32(actor + 0x360, 1);
}

/// Starts the `jumpA` animation and derives the launch speeds.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b9f0`, address `0x80C4B9F0`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b9f0_FUN_80c4b9f0.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604`, animation `+0x6AC`, animation
///   table `+0x754`, side byte `+0x348` and speed fields `+0xE8/+0xEC`.
///
/// # Side effects
/// Looks up clip `jumpA` (`0x80C6ABB0`) with `0x8023A200`, binds it through
/// `0x80166BD0`, applies the `0.0`/`1.0` blend values with `0x80169F80` and
/// `0x80166F10`, calls `0x800AB9F0`, chooses one of the two speed pairs at
/// `+0x14`/`+0x24` of the `+0x754` table from the two controller flags, and
/// writes `+0xEC/+0xE8` scaled by the signed side table at `0x8042C1A0` and
/// class slot `+0x620`.
///
/// # Safety
/// `actor` must be live, the animation/model objects initialized, and the
/// `+0x754` table must hold at least two 2-float entries.
///
/// # Confidence
/// high - the clip name, the two flags, the table offsets and the side scale
/// are literal; only the gameplay meaning of the table is inferred.
pub unsafe fn fn_80c4b9f0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 2]);
    clip[0] = platform::call2(0x8023_A200, (actor + 0x600) as u32, crate::platform::rel(0x80C6_ABB0));
    platform::write_u32(actor + 0x6A8, clip[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        clip.as_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64, // 0.0
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64, // 1.0
        (actor + 0x6AC) as u32,
        0,
    );
    platform::call1(0x800A_B9F0, actor as u32);

    let probe = platform::read_u32(actor + 0x5F8) as usize;
    let has_flag = vcall0(probe, 0xC) != 0 || vcall0(probe, 0x10) != 0;
    let table = platform::read_u32(actor + 0x754) as usize;
    let entry = if has_flag { table + 0x14 } else { table + 0x24 };
    let horizontal = platform::read_f32(entry);
    let vertical = platform::read_f32(entry + 4);

    let speed = vcall_f32_arg1(actor + 0x60, 0x620, actor as u32) as f64;
    let side_index = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let side = platform::read_u8(0x8042_C1A0 + side_index) as i8;

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(vertical);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(horizontal * ((side as f32 as f64 * speed) as f32));
}

/// Binds the `jumpB` clip and marks the effect as active.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4bbf0`, address `0x80C4BBF0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4bbf0_FUN_80c4bbf0.c`.
///
/// # Arguments
/// * `actor` - actor with resource `+0x600`, model `+0x604` and effect
///   animation `+0x6AC`.
///
/// # Side effects
/// Stores the `jumpB` handle at `+0x6A8`, installs it on `+0x6AC` with the `1`
/// flag, sets the rate `0.0` and the weight `1.0`, then calls `0x800ABDB0`.
///
/// # Safety
/// The resource, model and effect animation must be live.
///
/// # Confidence
/// high - the clip name, constants and call order are literal.
pub unsafe fn fn_80c4bbf0(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A200, (actor + 0x600) as u32, crate::platform::rel(0x80C6_ABB8));
    platform::write_u32(actor + 0x6A8, handle[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        handle.as_ptr() as u32,
        0,
        1,
    );
    call_f64_2(0x8016_9F80, 0.0, (actor + 0x604) as u32, (actor + 0x6AC) as u32);
    call_f64_2(0x8016_6F10, 1.0, (actor + 0x6AC) as u32, 0);
    platform::call1(0x800A_BDB0, actor as u32);
}

/// Tail-branches to the `main.dol` helper `0x800AD4F0`.
///
/// The raw REL text is one instruction, `b 0x800AD4F0`, so every register is
/// inherited from the caller. Ghidra truncates the C export at
/// `halt_baddata()` because `0x800AD4F0` has no recovered body in the
/// `main.dol` inventory. The only in-module branch to this address is at
/// `0x80C16EA4`, inside a small unlisted helper that sets `r3` from its own
/// first argument and nothing else, so the thunk is modelled as a one-argument
/// call that forwards `this` unchanged.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ad4f0` at `0x80C4C160` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c4c160_thunk_EXT_FUN_800ad4f0.c`
///
/// # Arguments
/// * `this` - the first argument register; forwarded unchanged.
///
/// # Returns
/// Nothing modelled; the callee's `r3` reaches the original caller through the
/// branch.
///
/// # Side effects
/// Whatever `0x800AD4F0` does.
///
/// # Safety
/// The caller must leave the register state that `0x800AD4F0` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// full argument list are absent from the `main.dol` inventory.
pub unsafe fn fn_80c4c160(this: usize) {
    platform::call1(0x800A_D4F0, this as u32);
}
