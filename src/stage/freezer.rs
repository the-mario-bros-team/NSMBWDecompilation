//! `daFreezer_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_8068ab60(actor: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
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

    platform::write_u32(actor + 0x550, 0x3C);
    let velocity_x = platform::read_f32(actor + 0xDC) * step;
    let velocity_y = platform::read_f32(actor + 0xE0) * step;
    let velocity_z = platform::read_f32(actor + 0xE4) * step;
    platform::write_f32(actor + 0x544, velocity_x);
    platform::write_f32(actor + 0x548, velocity_y);
    platform::write_f32(actor + 0x54C, velocity_z);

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
pub unsafe fn fn_8068a860(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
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
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807E_EC68u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807E_EC68u32));
    platform::write_u32(actor + 0x430, clip);

    // observed: the C passes &local_24 (model) then &local_28 (clip).
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x434,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x430)]);
    abi_call5!(
        0x8016_7800,
        actor + 0x434,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );

    // observed: Ghidra prints `(double)DAT_807c9a44`; the load is single
    // precision.
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9A44)),
        (actor + 0x3F0) as u32,
        (actor + 0x434) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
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
pub unsafe fn fn_8068a410() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xDA8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_EC78));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, object + 0x3F0);
        platform::write_u32(object + 0x430, 0);
        platform::write_u32(object + 0x434, 0x8032_95D8);
        platform::write_u32(object + 0x438, 0);
        platform::write_u32(object + 0x43C, 0);
        abi_call1!(0x8016_A5E0, object + 0x440);
        platform::write_u32(object + 0x434, 0x8032_9578);
        platform::write_u32(object + 0x45C, 0);
        abi_call1!(0x8007_F7A0, object + 0x460);

        platform::write_u32(object + 0x55C, 0);
        platform::write_u32(object + 0x564, crate::platform::rel(0x807E_EDD8));
        platform::write_u32(object + 0x568, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0x56C, fill);
        platform::write_u32(object + 0x570, fill);
        platform::write_u32(object + 0x564, crate::platform::rel(0x807E_EDC8));
        abi_call1!(0x802D_7AA0, object + 0x574);
        platform::write_u32(object + 0x574, crate::platform::rel(0x807E_2740));
        platform::write_u32(object + 0x68C, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0x690, fill);
        platform::write_u32(object + 0x694, fill);
        platform::write_u32(object + 0x688, crate::platform::rel(0x807E_EDB8));
        abi_call1!(0x802D_7AA0, object + 0x698);
        platform::write_u32(object + 0x698, 0x8032_9958);

        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0x7AC, 0);
        platform::write_u32(object + 0x7B0, 0);
        platform::write_u8(object + 0x7B4, 0);
        platform::write_u8(object + 0x7B5, 0);
        platform::write_u32(object + 0x7B8, 0);
        platform::write_u32(object + 0x7BC, 0);
        platform::write_u32(object + 0x7C4, fill);
        platform::write_u32(object + 0x7C8, fill);
        platform::write_u32(object + 0x7CC, fill);
        platform::write_u32(object + 0x7C0, crate::platform::rel(0x807E_EDA8));
        abi_call1!(0x802D_7AA0, object + 0x7D0);
        platform::write_u32(object + 0x7D0, crate::platform::rel(0x807E_2740));

        platform::write_u32(object + 0x8E8, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0x8EC, fill);
        platform::write_u32(object + 0x8F0, fill);
        platform::write_u32(object + 0x8E4, crate::platform::rel(0x807E_ED98));
        abi_call1!(0x802D_7AA0, object + 0x8F4);
        platform::write_u32(object + 0x8F4, crate::platform::rel(0x807E_2740));
        platform::write_u32(object + 0xA0C, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0xA10, fill);
        platform::write_u32(object + 0xA14, fill);
        platform::write_u32(object + 0xA08, crate::platform::rel(0x807E_ED88));
        abi_call1!(0x802D_7AA0, object + 0xA18);
        platform::write_u32(object + 0xA18, crate::platform::rel(0x807E_2740));
        platform::write_u32(object + 0xB30, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0xB34, fill);
        platform::write_u32(object + 0xB38, fill);
        platform::write_u32(object + 0xB2C, crate::platform::rel(0x807E_ED78));
        abi_call1!(0x802D_7AA0, object + 0xB3C);
        platform::write_u32(object + 0xB3C, crate::platform::rel(0x807E_2740));

        platform::write_u32(object + 0xC54, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0xC58, fill);
        platform::write_u32(object + 0xC5C, fill);
        platform::write_u32(object + 0xC50, crate::platform::rel(0x807E_ED68));
        abi_call1!(0x802D_7AA0, object + 0xC60);
        platform::write_u32(object + 0xC60, crate::platform::rel(0x807E_2740));

        platform::write_u32(object + 0xD78, platform::read_u32(crate::platform::rel(0x807C_9A44)));
        let fill = platform::read_u32(crate::platform::rel(0x807C_9A44));
        platform::write_u32(object + 0xD7C, fill);
        platform::write_u32(object + 0xD80, fill);
        platform::write_u32(object + 0xD74, crate::platform::rel(0x807E_ED58));

        platform::write_u32(object + 0xDA4, object as u32);
        platform::write_u32(object + 0xD84, (object + 0x564) as u32);
        platform::write_u32(object + 0xD88, (object + 0x688) as u32);
        platform::write_u32(object + 0xD8C, (object + 0x7C0) as u32);
        platform::write_u32(object + 0xD90, (object + 0x8E4) as u32);
        platform::write_u32(object + 0xD94, (object + 0xA08) as u32);
        platform::write_u32(object + 0xD98, (object + 0xB2C) as u32);
        platform::write_u32(object + 0xD9C, (object + 0xC50) as u32);
        platform::write_u32(object + 0xDA0, (object + 0xD74) as u32);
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
/// through [`fn_8068a980`].
///
/// # Safety
/// `actor` must be live and `+0x394` must hold a valid vtable.
///
/// # Confidence
/// high - the four calls and the return are literal; the callee names stay
/// `// unknown:`.
pub unsafe fn fn_8068a790(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    abi_call1!(0x8007_FDA0, actor + 0x460);
    abi_call1!(0x800B_8110, actor + 0x55C);
    // Its callees run one original frame lower, as in the original.
    platform::in_frame(crate::platform::rel(0x8068_A980u32), || fn_8068a980(actor));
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
pub unsafe fn fn_8068a980(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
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
        (actor + 0x7C) as u32,
    );

    // observed: the C copies the angles out one at a time into three separate
    // two-byte locals, in the order y, x, z.
    let mut around_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + 0x7C, around_y.as_mut_ptr() as u32);
    let mut around_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, around_x.as_mut_ptr() as u32);
    let mut around_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, around_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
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
pub unsafe fn fn_8068aa60(actor: usize, event: usize) {
    let kind = platform::read_u16(event + 8);
    // observed: `*(ushort *)(param_2 + 8) - 0x69 < 3` is an unsigned range test.
    if kind.wrapping_sub(0x69) < 3 || kind == 0x13 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_ABF0));
        platform::write_u32(actor + 0x554, 1);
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
pub unsafe fn fn_8068ab10(this: usize) -> u32 {
    platform::write_u32(
        this + 0x55C,
        platform::read_u32(this + 0x55C) & 0xFFFF_FFFD,
    );
    abi_call2!(0x800B_8250, this + 0x55C, 4)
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
/// high - word-for-word identical to [`fn_806876d0`] except for the two `bl`
/// displacements.
pub unsafe fn fn_8068b260(state: usize, free: i32) -> usize {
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
pub unsafe fn fn_8068b380(interface: usize, object: u32) -> u32 {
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
pub unsafe fn fn_8068b3b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
