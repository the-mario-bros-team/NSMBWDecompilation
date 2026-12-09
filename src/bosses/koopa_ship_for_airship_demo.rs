//! `daKoopaShipForAirshipDemo_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the actor whose class vtable is `0x807F711C`.
///
/// Extends the [`fn_806856e0`] layout with three helper blocks: a
/// `0x8016A740` object at `+0x414`, a `0x80169CD0` object at `+0x434`, a
/// `0x8007F7A0` object at `+0x480`, and two `0x800E8130` objects at `+0x5B0`
/// and `+0x614` preceded by `0x802DC9A0` callback tables.
///
/// # Original
/// `FUN_806BEB60`, `0x806BEB60`, 468 bytes,
/// `work/ghidra/rel-d_basesNP/export/806beb60_FUN_806beb60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064110`, `0x8015FC90` twice, `0x8016A740`, `0x80169CD0`,
/// `0x8007F7A0`, `0x800E8130` twice and `0x802DC9A0` twice; writes
/// `+0x60`, `+0x394..+0x3EC`, `+0x410..+0x430`, `+0x564..+0x5E4`.
///
/// # Safety
/// `actor` must point to a whole writable object and all listed constructors
/// must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_806beb60(actor: usize) {
    // observed: 0x802DCD60 supplies `this`; omitted.
    abi_call1!(0x8006_4110, actor);
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_DFE8));
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, 0x8030_EBB8);
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807E_E058));
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x3A0, crate::platform::rel(0x807E_E088));
    platform::write_u32(actor + 0x3A4, crate::platform::rel(0x807E_E0A0));
    platform::write_u32(actor + 0x3A8, actor as u32);
    platform::write_u32(actor + 0x3AC, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3B0,
        actor + 0x39C,
        actor + 0x3A0,
        0x8037_7A04
    );

    platform::write_u32(actor + 0x3D4, crate::platform::rel(0x807E_E058));
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807E_E028));
    platform::write_u32(actor + 0x3D8, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x3DC, crate::platform::rel(0x807E_E088));
    platform::write_u32(actor + 0x3E0, crate::platform::rel(0x807E_E0A0));
    platform::write_u32(actor + 0x3E4, actor as u32);
    platform::write_u32(actor + 0x3E8, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3EC,
        actor + 0x3D8,
        actor + 0x3DC,
        0x8037_7A04
    );

    platform::write_u32(actor + 0x3D4, crate::platform::rel(0x807E_E028));
    platform::write_u32(actor + 0x410, (actor + 0x398) as u32);
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_DFA8));
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_711C));
    abi_call1!(0x8016_A740, actor + 0x414);
    platform::write_u32(actor + 0x430, 0);
    abi_call1!(0x8016_9CD0, actor + 0x434);
    abi_call1!(0x8007_F7A0, actor + 0x480);

    platform::write_u32(actor + 0x570, 0x8035_0068);
    platform::write_u32(actor + 0x56C, (actor + 0x570) as u32);
    platform::write_u32(actor + 0x568, 0);
    platform::write_u32(actor + 0x574, (actor + 0x564) as u32);
    platform::write_u32(actor + 0x578, 0);
    platform::write_u32(actor + 0x57C, 0);
    platform::write_u32(actor + 0x564, crate::platform::rel(0x807E_DF98));
    // unknown: 0x802DC9A0 builds a callback table (stride 0x18, 2 entries).
    abi_call5!(
        0x802D_C9A0,
        actor + 0x580,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + 0x5B0);

    platform::write_u32(actor + 0x5D4, 0x8035_0068);
    platform::write_u32(actor + 0x5D0, (actor + 0x5D4) as u32);
    platform::write_u32(actor + 0x5CC, 0);
    platform::write_u32(actor + 0x5D8, (actor + 0x5C8) as u32);
    platform::write_u32(actor + 0x5DC, 0);
    platform::write_u32(actor + 0x5E0, 0);
    platform::write_u32(actor + 0x5C8, crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x5E4,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + 0x614);
    // observed: 0x802DCDAC is a compiler save/restore thunk; omitted.
}

/// Reinitialises the `KoopaShip` transform registers and two matrix blocks.
///
/// # Original
/// `FUN_806BF2C0`, `0x806BF2C0`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bf2c0_FUN_806bf2c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; first block at `+0x5B0`, second at
///   `+0x614`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the 16-bit angle at `+0x102`, runs the initialiser `0x800E81C0`
/// twice (two entries each at `+0x5B0` and `+0x614`), then overwrites the first
/// word of the second block with the constant at `0x807CAE4C`.
///
/// # Safety
/// `actor` must be live and `+0x5B0..+0x61C` writable.
///
/// # Confidence
/// high - both fill calls, their count and the trailing store are explicit.
/// `// unknown:` the element width of `0x800E81C0` is not recovered.
pub unsafe fn fn_806bf2c0(actor: usize) {
    let value = platform::read_f32(crate::platform::rel(0x807C_AE2C));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    call_f32_u32x2(0x800E_81C0, value, (actor + 0x5B0) as u32, 2);
    call_f32_u32x2(0x800E_81C0, value, (actor + 0x614) as u32, 2);
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(actor as usize).set_unk_614(platform::read_u32(crate::platform::rel(0x807C_AE4C)));
}

/// Advances the `KoopaShip` transform and applies its vertical offset.
///
/// # Original
/// `FUN_806BF340`, `0x806BF340`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bf340_FUN_806bf340.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; nested transform owner at `+0x434`,
///   matrix block at `+0x5B0`, offset source at `+0x564`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x1C` on the nested object at `+0x434`, updates the transform
/// block with `0x800E81E0`, then adds the `0x800E85A0` result to the constant
/// at `+0x478` and stores the sum at `+0xB0` (height).
///
/// # Safety
/// `actor` must be live, the object at `+0x434` must have a valid vtable, and
/// `0x800E85A0` must accept `(f32, +0x564)`.
///
/// # Confidence
/// high - every call target, field and arithmetic step is explicit.
pub unsafe fn fn_806bf340(actor: usize) {
    let nested = actor + 0x434;
    vmethod0(nested, 0x1C);
    abi_call1!(0x800E_81E0, actor + 0x5B0);
    let offset = call_f64_u32(
        0x800E_85A0,
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(actor as usize).unk_5b0() as f64,
        (actor + 0x564) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y((crate::game::layouts::DaKoopaShipForAirshipDemo::at(actor as usize).unk_478() as f64 + offset) as f32);
}

/// Drops the ring's resources, switches the effect block off and leaves the
/// state, always returning `1`.
///
/// The class vtable at `+0x60` is used three times: `+0xE4` (no printed
/// argument, so the actor is the only argument), `+0xE8` (actor) and `+0xD4`
/// (actor plus the descriptor `0x8082CA48`). The interface at `+0x394` then runs
/// its `+0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_806beeb0` at `0x806BEEB0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806beeb0_FUN_806beeb0.c`
///
/// # Arguments
/// * `actor` - owner; class vtable `+0x60`, state interface `+0x394`.
///
/// # Returns
/// The constant `1`, not any virtual's result.
///
/// # Side effects
/// Four virtual calls.
///
/// # Safety
/// Both vtables must be live and every slot must hold a valid code pointer.
///
/// # Confidence
/// medium - the slots, the descriptor and the constant are literal; the `+0xE4`
/// call is printed with no arguments, so passing the actor as its receiver is
/// inferred from the ABI.
pub unsafe fn fn_806beeb0(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    // inferred: a virtual call always receives its receiver in `r3`; the export
    // simply lacks the prototype and prints an empty argument list.
    abi_call1!(platform::read_u32(vtable + 0xE4) as usize, actor);
    abi_call1!(platform::read_u32(vtable + 0xE8) as usize, actor);
    abi_call2!(
        platform::read_u32(vtable + 0xD4) as usize,
        actor,
        crate::platform::rel(0x8082_CA48u32)
    );
    let interface = platform::read_u32(actor + 0x394) as usize;
    abi_call1!(
        platform::read_u32(interface + 0x1C) as usize,
        actor + 0x394
    );
    1
}

/// Rebuilds the ring's transform and three Euler angles from its fields.
///
/// `0x801C0BD0` builds the matrix at `+0x7C` from the position at `+0xAC`.
/// The angle order is fixed by the slots: `+0x104` goes through `0x8016EEF0`,
/// `+0x100` through `0x8016ECB0` and `+0x102` through `0x8016EDD0`. The
/// transform adapter at `+0x434` then copies the matrix and the scale block and
/// is enabled with `0`.
///
/// # Original
/// - Ghidra: `FUN_806bef30` at `0x806BEF30` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bef30_FUN_806bef30.c`
///
/// # Arguments
/// * `actor` - owner; position `+0xAC..+0xB4`, angles `+0x100..+0x104`, matrix
///   `+0x7C`, adapter `+0x434`, scale block `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One matrix build, three angle stores and three adapter calls.
///
/// # Safety
/// The matrix and the adapter must be valid NW4R objects.
///
/// # Confidence
/// medium - every call and offset is literal; the mapping of the three
/// halfwords to the three Euler slots is inferred from the identical sequence
/// in [`fn_80650d40`].
pub unsafe fn fn_806bef30(actor: usize) {
    // unknown: 0x801C0BD0 builds an NW4R transform from the position floats.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );

    // unknown: 0x8016EEF0 sets the z angle, 0x8016ECB0 the x angle and
    // 0x8016EDD0 the y angle.
    let mut angle = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    abi_call2!(0x8016_EEF0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);
    let mut angle = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    abi_call2!(0x8016_ECB0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);
    let mut angle = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    abi_call2!(0x8016_EDD0, actor + 0x7C, (angle.as_mut_ptr() as *mut u16) as u32);

    // unknown: 0x8016A170/0x8016A150 copy transforms and 0x8016A1A0 enables
    // the draw adapter.
    abi_call2!(0x8016_A170, actor + 0x434, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x434, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x434, 0);
}

/// Seeds the two `0x18`-stride callback arrays and the two sealed vectors of
/// the actor.
///
/// # Original
/// - Ghidra: `FUN_806bf1c0` at `0x806BF1C0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf1c0_FUN_806bf1c0.c`
///
/// # Arguments
/// * `this` - actor handed over by the `0x802DCD74` register-save thunk; the
///   export prints a `void` prototype and the object arrives in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four float seeds at `+0x594`, `+0x58C`, `+0x5AC`, `+0x5A4`, fills two
/// `0x18`-stride arrays through `0x802BE800` while bumping the counters at
/// `+0x57C` and `+0x5E0`, and seals the vectors at `+0x5B0` and `+0x614`
/// through `0x800E81A0`. The second group also stores two raw words at `+0x5F0`
/// and `+0x608`.
///
/// # Safety
/// `this` must be a live actor and `+0x570..+0x620` writable.
///
/// # Confidence
/// high - the same shape as [`fn_806bff00`]; every seed address
/// (`0x807CAE3C` = 0.0, `0x807CAE44` = 120.0, `0x807CAE48` = 4.0) and every
/// store width (`stfs` vs `stw`) was re-read from the raw words.
pub unsafe fn fn_806bf1c0(this: usize) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_594(platform::read_f32(crate::platform::rel(0x807C_AE3C))); // 0.0
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_5ac(platform::read_f32(crate::platform::rel(0x807C_AE44))); // 120.0
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_58c(platform::read_f32(crate::platform::rel(0x807C_AE3C))); // 0.0
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_5a4(platform::read_f32(crate::platform::rel(0x807C_AE48))); // 4.0

    // observed: the first argument is the fixed block base, the second walks
    // the 0x18-stride entries.
    let mut entry = this + 0x580;
    for _ in 0..2 {
        abi_call2!(0x802B_E800, this + 0x570, entry);
        entry += 0x18;
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_57c(crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_57c() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_594(),
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_5ac(),
        (this + 0x5B0) as u32,
    );

    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_5f8(platform::read_f32(crate::platform::rel(0x807C_AE3C))); // 0.0
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_610(platform::read_f32(crate::platform::rel(0x807C_AE44))); // 120.0
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_5f0(0x60);
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_608(0xFFFF_FFA0);

    let mut entry = this + 0x5E4;
    for _ in 0..2 {
        abi_call2!(0x802B_E800, this + 0x5D4, entry);
        entry += 0x18;
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_5e0(crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_5e0() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_5f8(),
        crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).unk_610(),
        (this + 0x614) as u32,
    );
}

/// Rebuilds the `0x480` range block from the actor position and re-enters.
///
/// The position triple `+0xAC..+0xB4` is copied to `+0x474..+0x47C`, the three
/// scale words `+0xDC..+0xE4` are set to `1.0`, and a ten-word stack block is
/// filled with `(1,1,1, -800, 0, 800, -256, 0, 0, 0)` where the four-word range
/// `(-800, 0, 800, -256)` is the block's tail at index 3. That range is handed
/// to `0x8007FB10` as the third argument and the whole block as the sixth, in
/// exactly the shape of the translated [`fn_80753780`] call that passes
/// `(dst, this, range, 3, this[0x38F], block)`.
///
/// # Original
/// - Ghidra: `FUN_806bf080` at `0x806B_F080` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf080_FUN_806bf080.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC..+0xB4`, scale `+0xDC..+0xE4`, range block
///   `+0x480`, nibble byte `+0x38F`.
///
/// # Returns
/// `1` (the raw tail is `li r3,1`).
///
/// # Side effects
/// Three position stores, three scale stores, one `0x8007FB10` registration,
/// one `0x8007F900` flush and one `0x806B_F1C0` call.
///
/// # Safety
/// `this` must be live with `+0xAC..+0x480` writable.
///
/// # Confidence
/// high - the two half-extents are `0x807CAE34 (16.0) * (0x807CAE30 (100.0) *
/// 0x807CAE38 (0.5)) = +-800.0`; `0x807CAE2C = 1.0`, `0x807CAE3C = 0.0`,
/// `0x807CAE40 = -256.0`. The three trailing words are `stw` of a zeroed `r0`,
/// which is byte-identical to the `0.0` floats written into the same block. The
/// meaning of the third and sixth arguments is `// unknown:`.
pub unsafe fn fn_806bf080(this: usize) -> u32 {
    let half_tan = platform::read_f32(crate::platform::rel(0x807C_AE30)) * platform::read_f32(crate::platform::rel(0x807C_AE38));
    let one = platform::read_f32(crate::platform::rel(0x807C_AE2C));
    let mut block = crate::platform::GuestLocal::new( [
        one,
        one,
        one,
        platform::read_f32(crate::platform::rel(0x807C_AE34)) * -half_tan,
        platform::read_f32(crate::platform::rel(0x807C_AE3C)),
        platform::read_f32(crate::platform::rel(0x807C_AE34)) * half_tan,
        platform::read_f32(crate::platform::rel(0x807C_AE40)),
        0.0,
        0.0,
        0.0,
    ]);

    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_474(crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_478(crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    crate::game::layouts::DaKoopaShipForAirshipDemo::at(this as usize).set_unk_47c(crate::game::layouts::DBaseActor::at(this as usize).pos().z());
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);

    abi_call6!(
        0x8007_FB10,
        this + 0x480,
        this,
        block.as_mut_ptr().add(3) as u32,
        3u32,
        crate::game::layouts::DActor::at(this as usize).layer(),
        block.as_mut_ptr() as u32
    );
    abi_call1!(0x8007_F900, this + 0x480);
    abi_call1!(crate::platform::rel(0x806B_F1C0), this);
    1
}


/// Allocates `0x630` bytes and runs the constructor at `0x806BEB60`.
///
/// # Original
/// - Ghidra: `FUN_806beb30` at `0x806BEB30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806beb30_FUN_806beb30.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x630)` and, when the result is non-null, calls
/// `0x806BEB60` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x806BEB60` must accept the
/// `0x630`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn fn_806beb30() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x630) as usize;
    if object != 0 {
        abi_call1!(crate::platform::rel(0x806B_EB60), object);
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// One of the seven byte-identical deleting-destructor wrappers in the
/// `0x806BF4B0`..`0x806CAA70` window (see also [`fn_806c6e40`],
/// [`fn_806c6f00`], [`fn_806c8200`], [`fn_806c8f00`], [`fn_806ca820`]).
///
/// # Original
/// - Ghidra: `FUN_806BF4B0` at `0x806BF4B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806bf4b0_FUN_806bf4b0.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - the two guards (`bc 12,2` on `this == 0`, `bc 4,1` on `free <= 0` at
/// `0x806BF4D0`/`0x806BF4E0`) and both call targets are literal.
pub unsafe fn fn_806bf4b0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806bf5d0` at `0x806BF5D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf5d0_FUN_806bf5d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806bf5d0` at `0x806BF5D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf5d0_FUN_806bf5d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806bf5d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806bf600` at `0x806BF600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf600_FUN_806bf600.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806bf600` at `0x806BF600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf600_FUN_806bf600.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806bf600(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
