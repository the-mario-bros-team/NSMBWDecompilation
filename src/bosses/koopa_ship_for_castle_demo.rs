//! `daKoopaShipForCastleDemo_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806c0970Current, RecResultOf8023b200KoopaShipForCastleDemo};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DBaseActor, DaKoopaShipForCastleDemo};
use crate::game::bases::*;


/// Constructs the `KoopaShip` model actor and its six callback tables.
///
/// # Original
/// `FUN_806BF680`, `0x806bf680`, 564 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bf680_FUN_806bf680.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the object whose address arrives in `r3`; the export prints a
///   `void` prototype because `0x802DCD64` is a register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, installs vtable `0x807F74A8` at
/// `+0x60`, builds the `+0x524` accessor, `+0x544` animation,
/// `+0x584` transform and six `0x802DC9A0` callback tables at
/// `+0x5D8`, `+0x63C`, `+0x6A0`, `+0x734`, `+0x7C8` and `+0x85C`, each
/// followed by an `0x800E8130` block.
///
/// # Safety
/// `actor` must point to the whole object (the body writes through `+0x8BC`)
/// and the main.dol constructors must be available.
///
/// # Confidence
/// high - every table, vtable and constructor call is explicit; the class name
/// is `// inferred:` from the `KoopaShip` BRRES loaded by [`load_koopa_ship_model_806bfb80`].
pub unsafe fn da_koopa_ship_for_castle_demo_da_koopa_ship_for_castle_demo_c(actor: usize) {
    // observed: 0x802DCD64 saves the callee-saved registers and leaves the
    // incoming object pointer in r3; the C uses that value as `iVar1`.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaKoopaShipForCastleDemo::OFFSET_VPTR, crate::platform::rel(0x807F_74A8));
    abi_call1!(0x8006_9020, actor + DaKoopaShipForCastleDemo::OFFSET_ALLOCATOR);
    DaKoopaShipForCastleDemo::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL);
    abi_call1!(0x8016_8D10, actor + DaKoopaShipForCastleDemo::OFFSET_CHR_ANIM);
    DaKoopaShipForCastleDemo::at(actor).set_chr_anim(crate::platform::rel(0x807E_3E98));

    DaKoopaShipForCastleDemo::at(actor).set_unk_5c8(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5c4((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_5C8) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5c0(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5cc((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_5BC) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5d0(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_a(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5bc(crate::platform::rel(0x807E_DF98));
    // unknown: 0x802DC9A0 builds a callback table (stride 0x18).
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_5D8,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_608);

    DaKoopaShipForCastleDemo::at(actor).set_unk_62c(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_628((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_62C) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_624(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_630((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_620) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_634(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_b(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_620(crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_63C,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        2
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_66C);

    DaKoopaShipForCastleDemo::at(actor).set_unk_694((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_684) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_690(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_68c((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_690) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_688(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_698(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_c(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_684(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_6A0,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_700);

    DaKoopaShipForCastleDemo::at(actor).set_unk_728((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_718) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_724(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_720((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_724) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_71c(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_72c(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_d(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_718(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_734,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_794);

    DaKoopaShipForCastleDemo::at(actor).set_unk_7bc((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_7AC) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7b8(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7b4((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_7B8) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7b0(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7c0(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_e(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7ac(crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_7C8,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_828);

    DaKoopaShipForCastleDemo::at(actor).set_unk_850((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_840) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_84c(0x8035_0068);
    DaKoopaShipForCastleDemo::at(actor).set_unk_848((actor + DaKoopaShipForCastleDemo::OFFSET_UNK_84C) as u32);
    DaKoopaShipForCastleDemo::at(actor).set_unk_844(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_854(0);
    DaKoopaShipForCastleDemo::at(actor).set_entry_count_f(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_840(crate::platform::rel(0x807E_63F4));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKoopaShipForCastleDemo::OFFSET_UNK_85C,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        4
    );
    abi_call1!(0x800E_8130, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_8BC);
    // observed: 0x802DCDB0 is a compiler register-restore thunk; omitted.
}


/// Loads the `KoopaShip` BRRES and binds its model and animation.
///
/// # Original
/// `FUN_806BFB80`, `0x806bfb80`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bfb80_FUN_806bfb80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, animation `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_g3d_KoopaShip_brres_807F746C` through the resource manager at
/// `0x8042A038`, resolves `s_KoopaShip_807F7480`, builds the model and
/// animation objects, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - all three resource strings and every constructor call are explicit.
pub unsafe fn load_koopa_ship_model_806bfb80(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaKoopaShipForCastleDemo::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_7480u32),
        crate::platform::rel(0x807F_746Cu32)
    );
    DaKoopaShipForCastleDemo::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaKoopaShipForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_7480u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaKoopaShipForCastleDemo::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaKoopaShipForCastleDemo::OFFSET_ALLOCATOR,
        299,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL);

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, actor + DaKoopaShipForCastleDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_7480u32)));
    let mut pair_model = crate::platform::GuestLocal::new( model);
    // observed: the C passes &local_24 (model) and &local_28 (clip) in that
    // order, so the model word comes first.
    abi_call5!(
        0x8016_50D0,
        actor + DaKoopaShipForCastleDemo::OFFSET_CHR_ANIM,
        (pair_model.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + DaKoopaShipForCastleDemo::OFFSET_ALLOCATOR,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaKoopaShipForCastleDemo::OFFSET_ALLOCATOR);
}

/// Builds the shared `KoopaShip` model matrix from the position and angles.
///
/// # Original
/// `FUN_806BFD50`, `0x806BFD50`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bfd50_FUN_806bfd50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   angles `+0x100`/`+0x102`/`+0x104`, model `+0x544`, root `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, then the three rotation words and two model
/// bindings; the final `0x8016A1A0` call clears the model's flag word.
///
/// # Safety
/// `actor` must be live and the model object at `+0x544` constructed.
///
/// # Confidence
/// high - the construction and the three angle stores are explicit.
pub unsafe fn build_koopa_ship_matrix_806bfd50(actor: usize) {
    let position = actor + DBaseActor::OFFSET_MATRIX;
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        position as u32,
    );

    let mut z_rotation = crate::platform::GuestLocal::new( DBaseActor::at(actor).angle().z() as u16);
    abi_call2!(
        0x8016_EEF0,
        position,
        (z_rotation.as_mut_ptr() as *mut u16) as u32
    );
    let mut x_rotation = crate::platform::GuestLocal::new( DBaseActor::at(actor).angle().x() as u16);
    abi_call2!(
        0x8016_ECB0,
        position,
        (x_rotation.as_mut_ptr() as *mut u16) as u32
    );
    let mut y_rotation = crate::platform::GuestLocal::new( DBaseActor::at(actor).angle().y() as u16);
    abi_call2!(
        0x8016_EDD0,
        position,
        (y_rotation.as_mut_ptr() as *mut u16) as u32
    );

    abi_call2!(0x8016_A170, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL, position);
    abi_call2!(0x8016_A150, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL, 0);
}

/// Copies the player's `Position_Peach` bone into the ship object.
///
/// # Original
/// `FUN_806BFDF0`, `0x806BFDF0`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bfdf0_FUN_806bfdf0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; model at `+0x544`, destination bone at
///   `+0x8E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the model matrix through [`build_koopa_ship_matrix_806bfd50`], looks
/// `s_Position_Peach_807f748c` up in the model's animation, and copies the
/// named bone into `+0x8E0`.
///
/// # Safety
/// `actor` must be live and its model must expose the animation interface.
///
/// # Confidence
/// high - the name string and the destination offset are explicit. The
/// receiver of `0x806BFD50` is dropped in the C; the instruction stream passes
/// `r31` (this actor) in `r3`.
pub unsafe fn copy_peach_bone_matrix_806bfdf0(actor: usize) {
    // observed: 0x806BFE04 passes r31 (the receiver) in r3; the C prints no
    // argument for this call.
    platform::in_frame(crate::platform::rel(0x806B_FD50u32), || build_koopa_ship_matrix_806bfd50(actor));

    let mut name = crate::platform::GuestLocal::new( [0u32; 5]);
    name[0] = abi_call1!(0x8016_8400, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL);
    let bone = abi_call2!(0x8023_B200, name.as_mut_ptr() as u32, crate::platform::rel(0x807F_748Cu32));
    let value = if bone == 0 {
        0
    } else {
        RecResultOf8023b200KoopaShipForCastleDemo::at(bone as usize).unk_c()
    };
    abi_call3!(0x8016_8180, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL, value, actor + DaKoopaShipForCastleDemo::OFFSET_BONE_MTX_A);
}

/// Initialises the two `2`-entry callback arrays of the jump actor.
///
/// # Original
/// `FUN_806BFF00`, `0x806BFF00`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bff00_FUN_806bff00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object whose pointer arrives through the `0x802DCD74`
///   register-save thunk; the export prints a `void` prototype.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle `0x900` at `+0x102`, seeds the six words at
/// `+0x5E4..+0x668` from `0x807CAE88..0x807CAE90`, and fills two `0x18`-stride
/// callback arrays at `+0x5D8` and `+0x63C` through `0x802BE800`, bumping the
/// counters at `+0x5D4` and `+0x638`. Each array is sealed by `0x800E81A0`.
///
/// # Safety
/// `actor` must be live and `+0x5D4..+0x670` writable.
///
/// # Confidence
/// high - both loops and every seed word are explicit; the class is
/// `// inferred:` from the offsets shared with the wave-24 jump actor.
pub unsafe fn init_ship_record_arrays_806bff00(actor: usize) {
    // observed: 0x802DCD74 saves the callee-saved registers and leaves the
    // incoming object pointer in r3.
    DBaseActor::at(actor).angle().set_y(0x900);
    DaKoopaShipForCastleDemo::at(actor).set_unk_5ec(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AE88))));
    DaKoopaShipForCastleDemo::at(actor).set_unk_604(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AE8C))));
    DaKoopaShipForCastleDemo::at(actor).set_unk_5e4(platform::read_u32(crate::platform::rel(0x807C_AE88)));
    DaKoopaShipForCastleDemo::at(actor).set_unk_5fc(platform::read_u32(crate::platform::rel(0x807C_AE90)));

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_5D8;
    for _ in 0..2 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_5C8, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_a(DaKoopaShipForCastleDemo::at(actor).entry_count_a() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_5ec(),
        DaKoopaShipForCastleDemo::at(actor).unk_604(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_608) as u32,
    );

    DaKoopaShipForCastleDemo::at(actor).set_unk_650(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AE88))));
    DaKoopaShipForCastleDemo::at(actor).set_unk_668(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AE8C))));
    DaKoopaShipForCastleDemo::at(actor).set_unk_648(0x60);
    DaKoopaShipForCastleDemo::at(actor).set_unk_660(0xFFFF_FFA0);

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_63C;
    for _ in 0..2 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_62C, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_b(DaKoopaShipForCastleDemo::at(actor).entry_count_b() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_650(),
        DaKoopaShipForCastleDemo::at(actor).unk_668(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_66C) as u32,
    );
    // observed: 0x802DCDC0 restores the registers saved by 0x802DCD74.
}

/// Builds the four 4-entry callback arrays of the `KoopaShip` actor.
///
/// # Original
/// `FUN_806C0010`, `0x806C0010`, 528 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c0010_FUN_806c0010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `KoopaShip` actor; the four arrays start at `+0x690`,
///   `+0x724`, `+0x7B8` and `+0x84C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds 29 words in `+0x6AC..+0x8B8` from `0x807CAE88..0x807CAEB0`, then for
/// each of the four arrays appends four `0x18`-stride entries through
/// `0x802BE800` (bumping `+0x69C`, `+0x730`, `+0x7C4`, `+0x858`) and seals it
/// with `0x800E81A0`.
///
/// # Safety
/// `actor` must be live and `+0x690..+0x8C0` writable.
///
/// # Confidence
/// high - the four identical loops, their counters and every seed word are
/// explicit.
pub unsafe fn init_ship_record_tables_806c0010(actor: usize) {
    let c88 = platform::read_u32(crate::platform::rel(0x807C_AE88));
    let c94 = platform::read_u32(crate::platform::rel(0x807C_AE94));
    let c98 = platform::read_u32(crate::platform::rel(0x807C_AE98));
    let c9c = platform::read_u32(crate::platform::rel(0x807C_AE9C));
    let ca0 = platform::read_u32(crate::platform::rel(0x807C_AEA0));
    let ca4 = platform::read_u32(crate::platform::rel(0x807C_AEA4));
    let ca8 = platform::read_u32(crate::platform::rel(0x807C_AEA8));
    let cac = platform::read_u32(crate::platform::rel(0x807C_AEAC));
    let cb0 = platform::read_u32(crate::platform::rel(0x807C_AEB0));

    DaKoopaShipForCastleDemo::at(actor).set_unk_6b4(f32::from_bits(c88));
    DaKoopaShipForCastleDemo::at(actor).set_unk_6ac(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_6cc(c94);
    DaKoopaShipForCastleDemo::at(actor).set_unk_6c4(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_6e4(c98);
    DaKoopaShipForCastleDemo::at(actor).set_unk_6dc(c9c);
    DaKoopaShipForCastleDemo::at(actor).set_unk_6fc(f32::from_bits(ca0));
    DaKoopaShipForCastleDemo::at(actor).set_unk_6f4(ca4);
    DaKoopaShipForCastleDemo::at(actor).set_unk_748(f32::from_bits(c88));
    DaKoopaShipForCastleDemo::at(actor).set_unk_740(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_760(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_758(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_778(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_770(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_790(f32::from_bits(c9c));
    DaKoopaShipForCastleDemo::at(actor).set_unk_788(c9c);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7dc(f32::from_bits(c88));
    DaKoopaShipForCastleDemo::at(actor).set_unk_7d4(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7f4(c88);
    DaKoopaShipForCastleDemo::at(actor).set_unk_7ec(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_80c(c94);
    DaKoopaShipForCastleDemo::at(actor).set_unk_804(0xFFFF_F6A0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_824(f32::from_bits(ca8));
    DaKoopaShipForCastleDemo::at(actor).set_unk_81c(0xFFFF_F380);
    DaKoopaShipForCastleDemo::at(actor).set_unk_870(f32::from_bits(c88));
    DaKoopaShipForCastleDemo::at(actor).set_unk_868(0x900);
    DaKoopaShipForCastleDemo::at(actor).set_unk_888(cac);
    DaKoopaShipForCastleDemo::at(actor).set_unk_880(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_8a0(cb0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_898(0);
    DaKoopaShipForCastleDemo::at(actor).set_unk_8b8(f32::from_bits(c9c));
    DaKoopaShipForCastleDemo::at(actor).set_unk_8b0(0x3000);

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_6A0;
    for _ in 0..4 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_690, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_c(DaKoopaShipForCastleDemo::at(actor).entry_count_c() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_6b4(),
        DaKoopaShipForCastleDemo::at(actor).unk_6fc(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_700) as u32,
    );

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_734;
    for _ in 0..4 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_724, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_d(DaKoopaShipForCastleDemo::at(actor).entry_count_d() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_748(),
        DaKoopaShipForCastleDemo::at(actor).unk_790(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_794) as u32,
    );

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_7C8;
    for _ in 0..4 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_7B8, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_e(DaKoopaShipForCastleDemo::at(actor).entry_count_e() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_7dc(),
        DaKoopaShipForCastleDemo::at(actor).unk_824(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_828) as u32,
    );

    let mut entry = actor + DaKoopaShipForCastleDemo::OFFSET_UNK_85C;
    for _ in 0..4 {
        abi_call2!(0x802B_E800, actor + DaKoopaShipForCastleDemo::OFFSET_UNK_84C, entry);
        entry += 0x18;
        DaKoopaShipForCastleDemo::at(actor).set_entry_count_f(DaKoopaShipForCastleDemo::at(actor).entry_count_f() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKoopaShipForCastleDemo::at(actor).unk_870(),
        DaKoopaShipForCastleDemo::at(actor).unk_8b8(),
        (actor + DaKoopaShipForCastleDemo::OFFSET_UNK_8BC) as u32,
    );
}

// ---------------------------------------------------------------------------
// `hashigo` interface helpers (0x806C07D0..0x806C1B80)
// ---------------------------------------------------------------------------

/// Destroys one registered state object of the `hashigo` interface family.
///
/// # Original
/// - Ghidra: `FUN_806c07d0` at `0x806c07d0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c07d0_FUN_806c07d0.c`
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - the standard registered-state destructor shape is literal.
pub unsafe fn destroy_state_object_806c07d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered state object of the neighbouring interface family.
///
/// # Original
/// - Ghidra: `FUN_806c0830` at `0x806c0830` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0830_FUN_806c0830.c`
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - identical to [`destroy_state_object_806c07d0`]; the two classes share the destructor
/// shape and differ only in their (unrecorded) vtables.
pub unsafe fn destroy_state_object_806c0830(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Walks the `+0x30` child chain until a child reports itself active.
///
/// The export unrolls five checks before recursing. Each check asks the
/// *child* object's virtual slot `+0x0C`; when it returns non-zero the walk
/// stops and the **parent** of that child is returned. Equivalent loop form:
/// descend while the child is inactive.
///
/// # Original
/// - Ghidra: `FUN_806c0970` at `0x806c0970` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0970_FUN_806c0970.c`
///
/// # Arguments
/// * `node` - first object of the `+0x30` child chain.
///
/// # Returns
/// The node whose child answered non-zero, or the last node in the chain.
///
/// # Side effects
/// One virtual call per node; no writes.
///
/// # Safety
/// Every `+0x30` link on the walked prefix must point to a live object whose
/// first word is a vtable with a valid slot `+0x0C`.
///
/// # Confidence
/// high - the link offset and the virtual slot are literal; the five-fold
/// unroll is a compiler artefact of the recursive tail.
pub unsafe fn find_chain_node_806c0970(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = Rec806c0970Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec806c0970Current::at(current).unk_30() as usize;
    }
}

/// Compares two object names after their first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806c0a50` at `0x806c0a50` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0a50_FUN_806c0a50.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - NUL-terminated name to compare.
///
/// # Returns
/// `true` when both suffixes match.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable. The
/// export compares `own_colon + 1` unconditionally, so the object's own name is
/// expected to contain a `:`.
///
/// # Confidence
/// medium - the helper identities (`0x802E1C40` scan, `0x802E1AB4` compare) are
/// inferred from the argument order, the rest of the body is literal.
pub unsafe fn compare_object_name_806c0a50(object: usize, name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name as usize };

    let own_name = abi_call1!(object_method(object, 0x20), object);
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail as u32) == 0
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806bf660` at `0x806BF660` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf660_FUN_806bf660.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806bf660() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806bf670` at `0x806BF670` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf670_FUN_806bf670.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806bf670() -> u32 {
    0x8037_7A04
}

/// Allocates `0x948` bytes and runs the constructor at `0x806BF680`.
///
/// # Original
/// - Ghidra: `FUN_806bf630` at `0x806BF630` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bf630_FUN_806bf630.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x948)` and, when the result is non-null, calls
/// `0x806BF680` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x806BF680` must accept the
/// `0x948`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da_koopa_ship_for_castle_demo_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x948) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x806B_F680), object) as usize
}

/// Copies the `Position_Jr` bone of the ship model into `+0x910`.
///
/// The `Position_Peach` sibling is the already-translated [`copy_peach_bone_matrix_806bfdf0`]; this
/// one is the single-bone variant for the Junior boss.
///
/// # Original
/// - Ghidra: `FUN_806BFE60` at `0x806BFE60` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806bfe60_FUN_806bfe60.c`
///
/// # Arguments
/// * `actor` - live `KoopaShip`-family actor; model at `+0x544`, destination
///   bone block at `+0x910`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the model matrix through [`build_koopa_ship_matrix_806bfd50`], looks
/// `s_Position_Jr_807f749c` up in the model (`0x80168400` + `0x8023B200`) and
/// copies the bone transform through `0x80168180` into `+0x910`.
///
/// # Safety
/// `actor` must be live and its model at `+0x544` constructed.
///
/// # Confidence
/// high - the name string `"Position_Jr"` at `0x807F749C`, the destination
/// `+0x910` and the null-bone branch are explicit; the shape is identical to
/// [`copy_peach_bone_matrix_806bfdf0`].
pub unsafe fn copy_jr_bone_matrix_806bfe60(actor: usize) {
    // observed: 0x806BFE74 passes r31 (the receiver) in r3; the C prints no
    // argument for this call, exactly as in copy_peach_bone_matrix_806bfdf0.
    platform::in_frame(crate::platform::rel(0x806B_FD50u32), || build_koopa_ship_matrix_806bfd50(actor));

    let mut name = crate::platform::GuestLocal::new( [0u32; 5]);
    name[0] = abi_call1!(0x8016_8400, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL);
    let bone = abi_call2!(0x8023_B200, name.as_mut_ptr() as u32, crate::platform::rel(0x807F_749Cu32));
    let value = if bone == 0 {
        0
    } else {
        RecResultOf8023b200KoopaShipForCastleDemo::at(bone as usize).unk_c()
    };
    abi_call3!(0x8016_8180, actor + DaKoopaShipForCastleDemo::OFFSET_MODEL, value, actor + DaKoopaShipForCastleDemo::OFFSET_BONE_MTX_B);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c0b10` at `0x806C0B10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0b10_FUN_806c0b10.c`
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
/// - Ghidra: `FUN_806c0b10` at `0x806C0B10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0b10_FUN_806c0b10.c`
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
pub unsafe fn call_interface_slot_18_806c0b10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c0b40` at `0x806C0B40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0b40_FUN_806c0b40.c`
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
/// - Ghidra: `FUN_806c0b40` at `0x806C0B40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0b40_FUN_806c0b40.c`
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
pub unsafe fn call_interface_slot_24_806c0b40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
