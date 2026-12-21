//! `daWmSwitch_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// `cobHatenaSwitch` constructor: installs the three vtables and sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80782280` at `0x80782280` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782280_FUN_80782280.c`
///
/// # Arguments
/// - `actor`: freshly allocated `cobHatenaSwitch` object.
///
/// # Returns
/// `actor`, so an allocating wrapper can hand it back.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, then constructs the `+0x188`,
/// `+0x1A4`, `+0x1B0` and `+0x1F4` sub-objects and writes the vtables
/// `0x80818660`, `0x807E3E98`, `0x803295D8` and `0x80329578`.
///
/// # Safety
/// `actor` must be writable for at least `0x214` bytes.
///
/// # Confidence
/// high - every offset, vtable and call is literal; `0x800F5FD0` loses its
/// `this` in the export, as in the other constructors of this file.
pub unsafe fn fn_80782280(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8660));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    abi_call1!(0x8016_8D10, actor + 0x1B0);
    platform::write_u32(actor + 0x1EC, 0);
    platform::write_u32(actor + 0x1B0, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x1E8, 0x8032_95D8);
    platform::write_u32(actor + 0x1F0, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1F4);
    platform::write_u32(actor + 0x210, 0);
    platform::write_u32(actor + 0x1E8, 0x8032_9578);
    actor
}


/// Rebuilds the model matrix from the position and the three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_807828C0` at `0x807828C0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807828c0_FUN_807828c0.c`
///
/// # Arguments
/// - `actor`: `cobHatenaSwitch` object with position `+0xAC`, matrix `+0x7C`,
///   angles `+0x100` and draw adapter `+0x1A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix, sets the three angles, copies it into the adapter and
/// enables the adapter with `0x8016A1A0(adapter, 0)`.
///
/// # Safety
/// `actor` must be live and the `+0x1A4` adapter constructed.
///
/// # Confidence
/// medium - the angle writes and adapter calls are literal; `0x801C0BD0`
/// prints only its matrix argument, so the three position words it loads are
/// reconstructed as the lost `f32` arguments (same shape as `fn_80650d40`).
pub unsafe fn fn_807828c0(actor: usize) {
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x1A4, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A4, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A4, 0);
}

/// Handles the `0x5E` event by flushing the sound slot or arming `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_80782970` at `0x80782970` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782970_FUN_80782970.c`
///
/// # Arguments
/// * `this` - `cobHatenaSwitch` object; gate byte `+0x214`, vtable at `+0x60`.
/// * `id` - event id; `-1` is ignored.
/// * `flag` - when non-zero and `id == 0x5E`, the door flag is forwarded.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `id == 0x5E` calls `0x800EEFF0(slot, doorflag, 0)` when `+0x214` is
/// set, then dispatches vtable slot `+0x68` when `0x800EF230(slot)` is
/// non-zero; otherwise writes `1` to `+0x139`.
///
/// # Safety
/// `this` must be live and `[0x8042A18C]` must hold the live sound owner.
///
/// # Confidence
/// high - the `-1`/`0x5E` cases, the `0xBF8`/`0x1A0` slot arithmetic, the
/// vtable slot `+0x68` and the `+0x139` store are literal.
pub unsafe fn fn_80782970(this: usize, id: i32, flag: i32) {
    if id == -1 {
        return;
    }
    if flag != 0 && id == 0x5E && platform::read_u8(this + 0x214) != 0 {
        let manager = platform::read_u32(0x8042_A18C) as usize;
        let slot = manager + platform::read_i32(manager + 0x338C) as usize * 0xBF8 + 0x1A0;
        abi_call3!(0x800E_EFF0, slot, fn_807ba850() as u32, 0);
    }
    if id == 0x5E {
        let manager = platform::read_u32(0x8042_A18C) as usize;
        let slot = manager + platform::read_i32(manager + 0x338C) as usize * 0xBF8 + 0x1A0;
        if abi_call1!(0x800E_F230, slot) != 0 {
            let vtable = platform::read_u32(this + 0x60) as usize;
            let method = platform::read_u32(vtable + 0x68) as usize;
            abi_call1!(method, this);
        }
    } else {
        platform::write_u8(this + 0x139, 1);
    }
}

/// Builds the three model adapters of the `cobHatenaSwitch` actor.
///
/// Creates the resource accessor at `+0x188`, loads `g3d/model.brres` through
/// `0x800DF180`, binds `cobHatenaSwitch` into the model adapter at `+0x1A4`
/// (slot `0x18` of its vtable), builds the animation object at `+0x1E8`
/// (`0x224`-byte record) and the frame object at `+0x1B0`, then releases the
/// temporary accessor.
///
/// # Original
/// - Ghidra: `FUN_807826b0` at `0x807826B0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807826b0_FUN_807826b0.c`
///
/// # Arguments
/// * `this` - live `daHatenaSwitch_c`-family actor; the accessor is built at
///   `+0x188`, `+0x1A4` holds the model adapter, `+0x1E8` the animation and
///   `+0x1B0` the frame object, `+0x214` selects the start phase and `+0x1D8`
///   supplies a duration when that byte is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the accessor and both adapters through `0x800690C0`/`0x800DF180`/
/// `0x80239E30`/`0x8023A270`, writes `+0x1A4`, `+0x1E4`, and calls the vtable
/// slot at `0x18` of the `+0x1A4` adapter four times.
///
/// # Safety
/// `this` must be live, the main.dol resource manager at `0x8042A038` valid,
/// and the `cobHatenaSwitch`/`g3d/model.brres` strings mounted.
///
/// # Confidence
/// high - every offset, the `0x224` record size and the two string addresses
/// (`0x80818640` = `g3d/model.brres`, `0x80818650` = `cobHatenaSwitch`) are
/// literal; the vtable slot call is a plain `vmethod1` on the `+0x1A4` member.
pub unsafe fn fn_807826b0(this: usize) {
    // 0x800690C0 constructs the resource accessor; 0x80377C48 is a main.dol
    // allocator handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        this + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // observed: the loader takes the manager field at 0x8042A038 + 4 and the
    // (resource, archive) string pair.
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8650u32),
        crate::platform::rel(0x8081_8640u32)
    ));
    let mut model = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_9E30,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(0x8081_8650u32)
    ));
    abi_call6!(
        0x8016_A3A0,
        this + 0x1A4,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0x224,
        1,
        0
    );
    // observed: 0x80818638 is a pointer slot that also names `cobHatenaSwitch`.
    let mut animation = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_A270,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_8638))
    ));
    abi_call6!(
        0x8016_7420,
        this + 0x1E8,
        (model.as_mut_ptr() as *mut u32) as u32,
        (animation.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0,
        1
    );
    vmethod1(this + 0x1A4, 0x18, (this + 0x1E8) as u32);
    abi_call3!(0x8016_7B60, this + 0x1E8, 1, 0);
    if platform::read_u8(this + 0x214) == 0 {
        call_f32_u32x2(
            0x8016_7B20,
            platform::read_f32(crate::platform::rel(0x807C_F81C)),
            (this + 0x1E8) as u32,
            0,
        );
    } else {
        abi_call2!(0x8016_7B80, this + 0x1E8, 0);
        call_f32_u32x2(
            0x8016_7B20,
            platform::read_f32(crate::platform::rel(0x807C_F81C)),
            (this + 0x1E8) as u32,
            0,
        );
    }
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_F81C)),
        (this + 0x1E8) as u32,
        0,
    );
    vmethod1(this + 0x1A4, 0x18, (this + 0x1E8) as u32);

    let mut frame = crate::platform::GuestLocal::new( abi_call2!(
        0x8023_A0B0,
        (resource.as_mut_ptr() as *mut u32) as u32,
        platform::read_u32(crate::platform::rel(0x8081_8638))
    ));
    abi_call5!(
        0x8016_50D0,
        this + 0x1B0,
        (model.as_mut_ptr() as *mut u32) as u32,
        (frame.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0
    );
    platform::write_u8(this + 0x1E4, 1);
    if platform::read_u8(this + 0x214) == 0 {
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_F81C)),
            (this + 0x1B0) as u32,
        );
    } else {
        call_f32_u32(0x8016_8FE0, platform::read_f32(this + 0x1D8), (this + 0x1B0) as u32);
    }
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F81C)),
        (this + 0x1B0) as u32,
    );
    vmethod1(this + 0x1A4, 0x18, (this + 0x1B0) as u32);
    abi_call1!(0x800F_2A20, this + 0x1A4);
    abi_call1!(0x8006_90E0, this + 0x188);
}
