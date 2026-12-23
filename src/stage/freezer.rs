//! `daFreezer_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DaFreezer, FBase};
use crate::game::bases::*;


/// Starts the 60-frame launch: one-shot sound, timer and scaled velocity.
///
/// # Original
/// - Ghidra: `FUN_8068AB60` at `0x8068ab60` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ab60_FUN_8068ab60.c`
///
/// # Arguments
/// * `actor` - the `0xDA8`-byte actor; base velocity `+0xDC..+0xE4`, result
///   `+0x544..+0x54C`, timer `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays sound `0x270`, stores the frame count `0x3C` at `+0x550`, writes the
/// velocity divided by 60 to `+0x544..+0x54C`, then calls the truncated state
/// helper at `0x8068AB10`.
///
/// # Safety
/// `actor` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// medium - the sound, the timer and the three stores are literal; the divisor
/// is the C's folded integer-to-double idiom, and `0x8068AB10` exists only as
/// `halt_baddata()` in the export.
pub unsafe fn da_freezer_initialize_state_melt(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let freezer = DaFreezer::at(actor);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x270,
        sample.as_ptr() as u32,
        0
    );

    // observed: the C folds the unsigned-int-to-double idiom into
    // `4503601774854204.0 - DAT_807c9a60`; the two constants are the bias
    // pairs 0x433000008000003C and 0x4330000080000000, so the result is 60.0.
    let frames = (f64::from_bits(0x4330_0000_8000_003C) - read_f64(crate::platform::rel(0x807C_9A60))) as f32;
    let step = platform::read_f32(crate::platform::rel(0x807C_9A44)) / frames;

    freezer.set_unk_550(0x3C);
    let velocity_x = base_actor.scale().x() * step;
    let velocity_y = base_actor.scale().y() * step;
    let velocity_z = base_actor.scale().z() * step;
    freezer.set_unk_544(velocity_x);
    freezer.set_unk_548(velocity_y);
    freezer.set_unk_54c(velocity_z);

    // partial: 0x8068AB10 is truncated to `halt_baddata()` by the export, so it
    // is called by address and its behaviour is not reproduced.
    platform::call1(crate::platform::rel(0x8068_AB10), actor as u32);
}


/// Loads the `block_ice` model and its one-key clip.
///
/// # Original
/// `FUN_8068A860`, `0x8068a860`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068a860_FUN_8068a860.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_block_ice_807eec68` from `s_g3d_block_ice_brres_807eec54`, stores
/// the container at `+0x3EC`, binds the model at `+0x3F0` with priority
/// `0x224`, creates the clip at `+0x430`, binds it at `+0x434`, and applies the
/// default frame through `0x80169F80`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - all strings, offsets and the frame application are explicit.
pub unsafe fn freezer_load_block_ice_model(actor: usize) {
    let freezer = DaFreezer::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaFreezer::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_EC68u32),
        crate::platform::rel(0x807E_EC54u32)
    );
    freezer.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaFreezer::OFFSET_UNK_3EC, crate::platform::rel(0x807E_EC68u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaFreezer::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaFreezer::OFFSET_UNK_3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaFreezer::OFFSET_UNK_3F0);

    let clip = abi_call2!(0x8023_A270, actor + DaFreezer::OFFSET_UNK_3EC, crate::platform::rel(0x807E_EC68u32));
    freezer.set_unk_430(clip);

    // observed: the C passes &local_24 (model) then &local_28 (clip).
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaFreezer::OFFSET_UNK_434,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaFreezer::OFFSET_UNK_3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [freezer.unk_430()]);
    abi_call5!(
        0x8016_7800,
        actor + DaFreezer::OFFSET_UNK_434,
        actor + DaFreezer::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );

    // observed: Ghidra prints `(double)DAT_807c9a44`; the load is single
    // precision.
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9A44)),
        (actor + DaFreezer::OFFSET_UNK_3F0) as u32,
        (actor + DaFreezer::OFFSET_UNK_434) as u32,
    );
    abi_call1!(0x8006_90E0, actor + DaFreezer::OFFSET_UNK_3D0);
}

/// Allocates `0xDA8` bytes and constructs an unnamed actor with eight
/// clip/transform helper blocks.
///
/// # Original
/// `FUN_8068A410`, `0x8068a410`, 628 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068a410_FUN_8068a410.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807EEC78` at `+0x60`, builds the two helper blocks at
/// `+0x434` and `+0x460`, creates eight helper blocks from `+0x55C` to
/// `+0xD74`, and fills the pointer/index table at `+0xD84`.
///
/// # Safety
/// The allocator, base constructor, `0x802D7AA0` helper and the main.dol
/// constant `DAT_807c9a44` must be available.
///
/// # Confidence
/// high - every offset, sub-vtable and table pointer is explicit; the class
/// name is `// unknown:`.
pub unsafe fn da_freezer_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xDA8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x807E_EC78));
        abi_call1!(0x8006_9020, object + DaFreezer::OFFSET_UNK_3D0);
        DaFreezer::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaFreezer::OFFSET_UNK_3F0);
        DaFreezer::at(object as usize).set_unk_430(0);
        DaFreezer::at(object as usize).set_unk_434(0x8032_95D8);
        DaFreezer::at(object as usize).set_unk_438(0);
        DaFreezer::at(object as usize).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, object + DaFreezer::OFFSET_UNK_440);
        DaFreezer::at(object as usize).set_unk_434(0x8032_9578);
        DaFreezer::at(object as usize).set_unk_45c(0);
        abi_call1!(0x8007_F7A0, object + DaFreezer::OFFSET_UNK_460);

        DaFreezer::at(object as usize).set_unk_55c(0);
        DaFreezer::at(object as usize).set_unk_564(crate::platform::rel(0x807E_EDD8));
        DaFreezer::at(object as usize).set_unk_568(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_56c(fill);
        DaFreezer::at(object as usize).set_unk_570(fill);
        DaFreezer::at(object as usize).set_unk_564(crate::platform::rel(0x807E_EDC8));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_574);
        DaFreezer::at(object as usize).set_unk_574(crate::platform::rel(0x807E_2740));
        DaFreezer::at(object as usize).set_unk_68c(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_690(fill);
        DaFreezer::at(object as usize).set_unk_694(fill);
        DaFreezer::at(object as usize).set_unk_688(crate::platform::rel(0x807E_EDB8));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_698);
        DaFreezer::at(object as usize).set_unk_698(0x8032_9958);

        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_7ac(0);
        DaFreezer::at(object as usize).set_unk_7b0(0);
        DaFreezer::at(object as usize).set_unk_7b4(0);
        DaFreezer::at(object as usize).set_unk_7b5(0);
        DaFreezer::at(object as usize).set_unk_7b8(0);
        DaFreezer::at(object as usize).set_unk_7bc(0);
        DaFreezer::at(object as usize).set_unk_7c4(fill);
        DaFreezer::at(object as usize).set_unk_7c8(fill);
        DaFreezer::at(object as usize).set_unk_7cc(fill);
        DaFreezer::at(object as usize).set_unk_7c0(crate::platform::rel(0x807E_EDA8));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_7D0);
        DaFreezer::at(object as usize).set_unk_7d0(crate::platform::rel(0x807E_2740));

        DaFreezer::at(object as usize).set_unk_8e8(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_8ec(fill);
        DaFreezer::at(object as usize).set_unk_8f0(fill);
        DaFreezer::at(object as usize).set_unk_8e4(crate::platform::rel(0x807E_ED98));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_8F4);
        DaFreezer::at(object as usize).set_unk_8f4(crate::platform::rel(0x807E_2740));
        DaFreezer::at(object as usize).set_unk_a0c(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_a10(fill);
        DaFreezer::at(object as usize).set_unk_a14(fill);
        DaFreezer::at(object as usize).set_unk_a08(crate::platform::rel(0x807E_ED88));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_A18);
        DaFreezer::at(object as usize).set_unk_a18(crate::platform::rel(0x807E_2740));
        DaFreezer::at(object as usize).set_unk_b30(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_b34(fill);
        DaFreezer::at(object as usize).set_unk_b38(fill);
        DaFreezer::at(object as usize).set_unk_b2c(crate::platform::rel(0x807E_ED78));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_B3C);
        DaFreezer::at(object as usize).set_unk_b3c(crate::platform::rel(0x807E_2740));

        DaFreezer::at(object as usize).set_unk_c54(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_c58(fill);
        DaFreezer::at(object as usize).set_unk_c5c(fill);
        DaFreezer::at(object as usize).set_unk_c50(crate::platform::rel(0x807E_ED68));
        abi_call1!(0x802D_7AA0, object + DaFreezer::OFFSET_UNK_C60);
        DaFreezer::at(object as usize).set_unk_c60(crate::platform::rel(0x807E_2740));

        DaFreezer::at(object as usize).set_unk_d78(platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        DaFreezer::at(object as usize).set_unk_d7c(fill);
        DaFreezer::at(object as usize).set_unk_d80(fill);
        DaFreezer::at(object as usize).set_unk_d74(crate::platform::rel(0x807E_ED58));

        DaFreezer::at(object as usize).set_unk_da4(object as u32);
        DaFreezer::at(object as usize).set_unk_d84((object + DaFreezer::OFFSET_UNK_564) as u32);
        DaFreezer::at(object as usize).set_unk_d88((object + DaFreezer::OFFSET_UNK_688) as u32);
        DaFreezer::at(object as usize).set_unk_d8c((object + DaFreezer::OFFSET_UNK_7C0) as u32);
        DaFreezer::at(object as usize).set_unk_d90((object + DaFreezer::OFFSET_UNK_8E4) as u32);
        DaFreezer::at(object as usize).set_unk_d94((object + DaFreezer::OFFSET_UNK_A08) as u32);
        DaFreezer::at(object as usize).set_unk_d98((object + DaFreezer::OFFSET_UNK_B2C) as u32);
        DaFreezer::at(object as usize).set_unk_d9c((object + DaFreezer::OFFSET_UNK_C50) as u32);
        DaFreezer::at(object as usize).set_unk_da0((object + DaFreezer::OFFSET_UNK_D74) as u32);
    }
    object
}

/// Tears down the interface, the transform slot and the first helper block.
///
/// # Original
/// - Ghidra: `FUN_8068A790` at `0x8068a790` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a790_FUN_8068a790.c`
///
/// # Arguments
/// * `actor` - the `0xDA8`-byte actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Calls the `+0x394` interface virtual `+0x10`, the two releases
/// `0x8007FDA0(+0x460)` and `0x800B8110(+0x55C)`, then rebuilds the matrix
/// through [`freezer_rebuild_model_matrix`].
///
/// # Safety
/// `actor` must be live and `+0x394` must hold a valid vtable.
///
/// # Confidence
/// high - the four calls and the return are literal; the callee names stay
/// `// unknown:`.
pub unsafe fn freezer_teardown_interface(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    abi_call1!(0x8007_FDA0, actor + DaFreezer::OFFSET_UNK_460);
    abi_call1!(0x800B_8110, actor + DaFreezer::OFFSET_UNK_55C);
    // Its callees run one original frame lower, as in the original.
    platform::in_frame(crate::platform::rel(0x8068_A980u32), || freezer_rebuild_model_matrix(actor));
    1
}

/// Rebuilds the actor's model matrix from its position and three angles.
///
/// # Original
/// - Ghidra: `FUN_8068A980` at `0x8068a980` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068a980_FUN_8068a980.c`
///
/// # Arguments
/// * `actor` - the `0xDA8`-byte actor; position `+0xAC..+0xB4`, Euler angles
///   `+0x100`/`+0x102`/`+0x104`, matrix `+0x7C`, model `+0x3F0`, transform
///   slot `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80064AF0` to the position (a rotation-by-angle step), writes the
/// result through `0x801C0BD0`, sets the three Euler components with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and binds the matrix to the model.
///
/// # Safety
/// `actor + 0x3F0` must be a live model.
///
/// # Confidence
/// medium - the load/store order is literal; the roles of `0x80064AF0` and the
/// three angle setters are `// inferred:` from the argument order, which mixes
/// the stack slots (the `+0x102` value goes to `0x8016EDD0`).
pub unsafe fn freezer_rebuild_model_matrix(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: the C copies the angles out one at a time into three separate
    // two-byte locals, in the order y, x, z.
    let mut around_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, around_y.as_mut_ptr() as u32);
    let mut around_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, around_x.as_mut_ptr() as u32);
    let mut around_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, around_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaFreezer::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaFreezer::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaFreezer::OFFSET_UNK_3F0, 0);
}

/// Starts the hit reaction when the incoming event is a contact of kind 3.
///
/// # Original
/// - Ghidra: `FUN_8068AA60` at `0x8068aa60` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068aa60_FUN_8068aa60.c`
///
/// # Arguments
/// * `actor` - the `0xDA8`-byte actor; hit flag at `+0x554`.
/// * `event` - event record; its halfword kind is at `+0x08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For kinds `0x69..0x6B` and `0x13` dispatches the interface virtual `+0x18`
/// with descriptor `0x8082ABF0` and stores `1` at `+0x554`.
///
/// # Safety
/// `event + 8` must be readable and `actor + 0x394` must hold a valid vtable.
///
/// # Confidence
/// high - the range test, the explicit `0x13` case, the descriptor and the
/// store are all literal.
pub unsafe fn freezer_start_hit_reaction(actor: usize, event: usize) {
    let kind = FBase::at(event).profile_name();
    // observed: `*(ushort *)(param_2 + 8) - 0x69 < 3` is an unsigned range test.
    if kind.wrapping_sub(0x69) < 3 || kind == 0x13 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_ABF0));
        DaFreezer::at(actor).set_unk_554(1);
    }
}

/// Clears bit `0x2` at `+0x55C` and refreshes the field.
///
/// # Original
/// - Ghidra: `FUN_8068ab10` at `0x8068AB10` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ab10_FUN_8068ab10.c`
///
/// # Arguments
/// * `this` - object with the flag word at `+0x55C`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Clears bit `0x2` and tail-calls `0x800B8250(this + 0x55C, 4)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the `rlwinm` mask `31..29` is exactly `& 0xFFFFFFFD`, and the
/// `stwu`/`li r4,4`/`b` tail are literal.
pub unsafe fn freezer_clear_flag_bit2(this: usize) -> u32 {
    let freezer = DaFreezer::at(this);
    freezer.set_unk_55c(freezer.unk_55c() & 0xFFFF_FFFD);
    abi_call2!(0x800B_8250, this + DaFreezer::OFFSET_UNK_55C, 4)
}

/// Deleting destructor for a `0x8015F800`-based state object.
///
/// # Original
/// - Ghidra: `FUN_8068b260` at `0x8068_B260` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068b260_FUN_8068b260.c`
///
/// # Arguments
/// * `state` - state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - word-for-word identical to [`release_state_object_806876d0`] except for the two `bl`
/// displacements.
pub unsafe fn freezer_deleting_destructor(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8068b380` at `0x8068B380` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b380_FUN_8068b380.c`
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
/// - Ghidra: `FUN_8068b380` at `0x8068B380` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b380_FUN_8068b380.c`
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
pub unsafe fn call_interface_slot_18_8068b380(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8068b3b0` at `0x8068B3B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b3b0_FUN_8068b3b0.c`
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
/// - Ghidra: `FUN_8068b3b0` at `0x8068B3B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068b3b0_FUN_8068b3b0.c`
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
pub unsafe fn call_interface_slot_24_8068b3b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
