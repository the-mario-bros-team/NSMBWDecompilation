//! `daObjRoy_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecResultOf8023b760ObjRoy};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DBaseActor, DaObjRoy};
use crate::game::bases::*;


/// Resets the actor position from the `+0x694` spawn table and re-seeds the
/// transform.
///
/// # Original
/// - Ghidra: `FUN_80719460` at `0x80719460` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719460_FUN_80719460.c`
///
/// # Arguments
/// * `this` - actor with the `+0x694` lane index and the `+0xAC..+0xB4`
///   position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the `-1`/`0`/`0` scale words and `+0xA08 = 1`, runs
/// `0x800D8960`, and plays `0x533` when the lane index is `0`.
///
/// # Safety
/// The `0x808083D4` spawn table and the `0x8042A008` context must be live.
///
/// # Confidence
/// high - the `-256`/`16`/`-1` constants, the `0x808083E8` scale and the
/// `0x533` sound id are literal.
pub unsafe fn da_obj_roy_initialize_state_appear(this: usize) {
    let index = DaObjRoy::at(this).unk_694() as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_CDFC));
    let x = platform::read_f32(crate::platform::rel(0x8082_FF10)) + scale * platform::read_f32(crate::platform::rel(0x8080_83D4) + index * 4);
    let y = platform::read_f32(crate::platform::rel(0x8082_FF14)) + scale * platform::read_f32(crate::platform::rel(0x8080_83E8));
    let z = platform::read_f32(crate::platform::rel(0x8082_FF18)) + platform::read_f32(crate::platform::rel(0x807C_CDF8));
    DBaseActor::at(this as usize).pos().set_x(x);
    DBaseActor::at(this as usize).pos().set_y(y);
    DBaseActor::at(this as usize).pos().set_z(z);
    let zero = platform::read_u32(crate::platform::rel(0x807C_CE00));
    DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x8080_8404))));
    DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    DaObjRoy::at(this).set_unk_a08(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_CE14))));
    abi_call4!(0x800D_8960, platform::read_u32(0x8042_A008), 0, 1, 0);

    // 0x80719528: `+0x694` is loaded again after the call.
    if DaObjRoy::at(this).unk_694() == 0 {
        let first = call_f32_0(0x800B_30E0);
        let second = call_f32_0(0x800B_30C0);
        let source = crate::platform::GuestLocal::new( [second.to_bits(), first.to_bits()]);
        let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
        // 0x80719548: the sound object is loaded before the conversion.
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A3F0,
            pair.as_mut_ptr() as u32,
            source.as_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x533,
            pair.as_ptr() as u32,
            0
        );
    }
    DaObjRoy::at(this).set_unk_698(0);
    DaObjRoy::at(this).set_unk_69c(0);
}

/// Raises the `Wm_ro_pipeappear` pipe from `+0x698` frames while holding `+0xB0`.
///
/// Three states at `+0x69C`. State `0` pumps the part-`0x14` virtual, waits
/// until the per-`+0x694` frame budget at `0x80808408 + index*4` is reached, and
/// then spawns `Wm_ro_pipeappear` at `(position.x, 0x800B30E0() + 96.0, 5500.0)`.
/// State `1` pumps the part virtual, runs `0x800955F0`, and clamps the height
/// `+0xB0` up to `0x8082FF14 + 16.0 * f32[0x808083EC + index*4]` before raising
/// `+0x698`/state. State `2` runs the `0x806601B0` progress ramp from `90` down
/// to `0` into `+0xA08` and, once the ramp reports completion, releases
/// `0x8042A008`, zeroes `+0xA08` and posts `0x8082FFA8` through the
/// `+0x60`-vtable slot `0xD4`.
///
/// # Original
/// - Ghidra: `FUN_807195a0` at `0x807195A0` (512 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807195a0_FUN_807195a0.c`
///
/// # Arguments
/// * `this` - pipe object; state `+0x69C`, ramp source `+0x698`, index
///   `+0x694`, published height `+0xB0`, part virtual object `+0x584`,
///   effect object `+0x6A0`, interface vtable `+0x60`, ramp output `+0xA08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the effect, moves `+0xB0`, writes `+0x698`/`+0x69C`/`+0xA08`, and
/// posts the `0x8082FFA8` message.
///
/// # Safety
/// `this` must be live with valid vtable objects at `+0x584` and `+0x6A0`;
/// the `.bss` floats `0x8082FF14`/`0x8082FFA8` must be initialised by the
/// engine, and `0x8042A008` must hold a live object pointer.
///
/// # Confidence
/// high - the three states, the two tables and every call argument are literal
/// and re-read from the raw words. `0x80808408`=45/`+4`=16 (ints),
/// `0x808083EC`=-6.0/`+4`=-4.0 (floats), `0x8080842C`=96.0,
/// `0x8080843C`=90, `0x807CCDFC`=16.0, `0x807CCE00`=0.0, `0x807CCE20`=5500.0
/// and the name at `0x808083C0` is `"Wm_ro_pipeappear"`. `0x806601B0` returns
/// single precision (`lfs r1`/`fdivs`), so Ghidra's `double` is a prototype
/// artifact. The `unaff_GQR0`/`ldexpf` blocks are compiler noise (GQR0 = 0).
pub unsafe fn da_obj_roy_execute_state_appear(this: usize) {
    let state = DaObjRoy::at(this).unk_69c();
    let index = DaObjRoy::at(this).unk_694() as usize;
    if state == 0 {
        vmethod0(this + DaObjRoy::OFFSET_TEX_SRT_ANIM, 0x14);
        if platform::read_i32(crate::platform::rel(0x8080_8408) + index * 4) <= DaObjRoy::at(this).unk_698() {
            let height = call0_f32(0x800B_30E0) + platform::read_f32(crate::platform::rel(0x8080_842C));
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, this as u32);
            // observed: only word 0 of the `0x8006CED0` result is used; the
            // record is (x, height, 5500.0).
            let mut cue = crate::platform::GuestLocal::new( [
                position[0],
                height,
                platform::read_f32(crate::platform::rel(0x807C_CE20)), // observed: 5500.0
            ]);
            vmethod5(
                this + DaObjRoy::OFFSET_UNK_6A0,
                0xA0,
                crate::platform::rel(0x8080_83C0), // "Wm_ro_pipeappear"
                0,
                cue.as_mut_ptr() as u32,
                0,
                0,
            );
            DaObjRoy::at(this).set_unk_69c(1);
        }
    } else if state == 1 {
        vmethod0(this + DaObjRoy::OFFSET_TEX_SRT_ANIM, 0x14);
        abi_call1!(0x8009_55F0, this);
        let limit = platform::read_f32(crate::platform::rel(0x8082_FF14))
            + platform::read_f32(crate::platform::rel(0x807C_CDFC))
                * platform::read_f32(crate::platform::rel(0x8080_83EC) + index * 4);
        if DBaseActor::at(this as usize).pos().y() <= limit {
            DBaseActor::at(this as usize).pos().set_y(limit);
            vmethod0(this + DaObjRoy::OFFSET_UNK_6A0, 0x10);
            DaObjRoy::at(this).set_unk_698(0);
            DaObjRoy::at(this).set_unk_69c(2);
        }
    } else if state == 2 {
        vmethod0(this + DaObjRoy::OFFSET_TEX_SRT_ANIM, 0x14);
        // observed: the start/end words are the stack copy of 90 and the zero
        // word at 0x808083BC, so the ramp runs 90 -> 0.
        let mut start = crate::platform::GuestLocal::new( platform::read_i32(crate::platform::rel(0x8080_843C)));
        let ratio = call_u32x3_f32(
            crate::platform::rel(0x8066_01B0),
            (this + DaObjRoy::OFFSET_UNK_698) as u32,
            (start.as_mut_ptr() as *mut i32) as u32,
            crate::platform::rel(0x8080_83BC),
        );
        DaObjRoy::at(this).set_unk_a08(ratio);
        if *start <= DaObjRoy::at(this).unk_698() {
            abi_call1!(0x800D_8A80, platform::read_u32(0x8042_A008));
            DaObjRoy::at(this).set_unk_a08(platform::read_f32(crate::platform::rel(0x807C_CE00)));
            abi_call2!(
                actor_method(this, 0xD4),
                this,
                crate::platform::rel(0x8082_FFA8u32)
            );
        }
    }
}


/// Destroys a registered object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80719b80` at `0x8071_9B80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719b80_FUN_80719b80.c`
///
/// # Arguments
/// * `object` - registered object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015_F800(object, 0)` and, when `free > 0`, `0x802B_9280(object)`.
///
/// # Safety
/// `object` must be null or a live object owned by the allocator.
///
/// # Confidence
/// high - the raw words at `0x80719B80` are identical to `0x80717960` apart
/// from the relocated `bl` displacements, so the same template applies.
pub unsafe fn destroy_registered_object_80719b80(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80719ca0` at `0x80719CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719ca0_FUN_80719ca0.c`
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
/// - Ghidra: `FUN_80719ca0` at `0x80719CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719ca0_FUN_80719ca0.c`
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
pub unsafe fn call_interface_slot_18_80719ca0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80719cd0` at `0x80719CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719cd0_FUN_80719cd0.c`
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
/// - Ghidra: `FUN_80719cd0` at `0x80719CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719cd0_FUN_80719cd0.c`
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
pub unsafe fn call_interface_slot_24_80719cd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/boss_roy_dokan.brres` and its magic pane.
///
/// # Original
/// `FUN_80718E80`, `0x80718E80`, 332 bytes,
/// `work/ghidra/rel-d_basesNP/export/80718e80_FUN_80718e80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Roy pipe object; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`, magic `+0x584`, `mt` byte `+0xA04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `boss_roy_dokan` at priority `0x324`, attaches its
/// magic pane at `0x807CCE14`, copies the `mt_boss_roy_dokan` byte and
/// releases the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - all four names and the binding order are explicit.
pub unsafe fn load_roy_model_80718e80(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjRoy::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8370u32),
        crate::platform::rel(0x8080_8354u32)
    );
    DaObjRoy::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjRoy::OFFSET_RES_FILE, crate::platform::rel(0x8080_8370u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjRoy::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjRoy::OFFSET_ALLOCATOR,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjRoy::OFFSET_MODEL);

    let magic = abi_call2!(0x8023_A270, actor + DaObjRoy::OFFSET_RES_FILE, crate::platform::rel(0x8080_8370u32));
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjRoy::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjRoy::OFFSET_ALLOCATOR,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [magic]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjRoy::OFFSET_TEX_SRT_ANIM,
        actor + DaObjRoy::OFFSET_MODEL,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjRoy::OFFSET_MODEL, 0x18, (actor + DaObjRoy::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CE14)),
        (actor + DaObjRoy::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );

    let mut pane_slot = crate::platform::GuestLocal::new( [model]);
    let entry = abi_call2!(0x8023_B760, pane_slot.as_mut_ptr() as u32, crate::platform::rel(0x8080_8380u32));
    DaObjRoy::at(actor).set_unk_a04(RecResultOf8023b760ObjRoy::at(entry as usize).unk_c() as u8);
    abi_call1!(0x8006_90E0, actor + DaObjRoy::OFFSET_ALLOCATOR);
}

/// Resets the `+0x5B0` member and reports success.
///
/// # Original
/// - Ghidra: `FUN_807193e0` at `0x807193E0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807193e0_FUN_807193e0.c`
///
/// # Arguments
/// * `this` - object with the `+0x5B0` member.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x5B0)`.
///
/// # Safety
/// The member must be live.
///
/// # Confidence
/// high - one call, `li r3,1` and the frame restore are literal.
pub unsafe fn forward_to_d_bg_ctr_release_807193e0(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + DaObjRoy::OFFSET_BG_COLLISION);
    1
}

/// Rebuilds the model transform from the position, rotation and a patched
/// frame byte.
///
/// This is the sibling of [`kazan_rock_rebuild_model_transform_806b1970`] and [`build_koopa_ship_matrix_806bfd50`]: the position at
/// `+0xAC..+0xB4` and the three `s16` angles at `+0x100..+0x104` go through
/// `0x80064AF0`, build the matrix at `+0x7C` with `0x801C0BD0`, set the three
/// rotation components, and publish the matrix to the model holder at `+0x544`.
/// It then patches the low byte of a word produced by `0x8000D5B0` with
/// `trunc(f32@+0xA08 * byte@0x80808438)` and hands that to `0x80168880`.
///
/// # Original
/// - Ghidra: `FUN_80719250` at `0x80719250` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719250_FUN_80719250.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, rotation `+0x100`, matrix `+0x7C`,
///   model holder `+0x544`, byte `+0xA04`, float `+0xA08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the model transforms at `+0x544`, and the
/// two-word value passed to `0x80168880`.
///
/// # Safety
/// `this` must be live and the model holder at `+0x544` constructed.
///
/// # Confidence
/// high - every call, offset and store is literal in
/// `0x80719250..0x80719388`. Two corrections against the export: (a) the tail
/// reads a *byte* at `0x80808438` (`lbz r5,0x64(r3)` with `r3 = 0x808083D4`), not
/// the `u32` the C prints, and the `0x4330`/`fsubs`/`2^52 (0x807CCE18)` magic
/// makes it an unsigned conversion, so the factor is `byte as f32`; (b) the
/// `fctiwz` result is written with `stfd`/`lwz 0x3c(r1)`, so only its low byte
/// replaces byte 3 of the `0x8000D5B0` word (`stb r0,0x1b(r1)`), which is then
/// copied to `r1+0x14` for `0x80168880`. The two-word buffer models the stack
/// region `r1+0x14..0x1C`.
pub unsafe fn rebuild_model_transform_80719250(this: usize) {
    let matrix = this + DBaseActor::OFFSET_MATRIX;
    let model = this + DaObjRoy::OFFSET_MODEL;

    // unknown: 0x8016A150 copies a transform into the model adapter.
    abi_call2!(0x8016_A150, model, this + DBaseActor::OFFSET_SCALE);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    // observed: `lha`/`sth` copies the three signed rotation halves verbatim.
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(this).angle().x() as u16),
        (DBaseActor::at(this).angle().y() as u16),
        (DBaseActor::at(this).angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 adjusts the position/rotation pair for one sample.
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
        matrix as u32,
    );

    // observed: each setter receives a pointer to one halfword copy, Y first.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, matrix, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, matrix, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, matrix, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, model, matrix);
    abi_call2!(0x8016_A1A0, model, 0);

    let index = DaObjRoy::at(this).unk_a04();
    // observed: `0x8000D5B0(&word, model, byte@+0xA04, 2)` writes the word at
    // `r1+0x18`; `&buffer[1]` is that slot, `buffer[0]` the copy at `r1+0x14`.
    let mut buffer = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call4!(
        0x8000_D5B0,
        (buffer.as_mut_ptr().add(1) as *mut u32) as u32,
        model,
        index,
        2
    );

    // observed: unsigned `u8 -> f32` through 0x807CCE18 (2^52), single multiply,
    // then `fctiwz`; only the low byte of the integer is kept.
    let scaled = DaObjRoy::at(this).unk_a08() * platform::read_u8(crate::platform::rel(0x8080_8438)) as f32;
    let low = (scaled as i32) as u8;
    buffer[0] = buffer[1] & 0xFFFF_FF00 | low as u32;

    // unknown: 0x80168880 applies a two-word frame/attribute value to the model.
    abi_call5!(0x8016_8880, model, index, 2, buffer.as_ptr() as u32, 0);
}

/// Rebuilds the pipe object's transform and floor band for the current slot.
///
/// # Original
/// - Ghidra: `FUN_80718cf0` at `0x8071_8CF0` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80718cf0_FUN_80718cf0.c`
///
/// # Arguments
/// * `this` - Roy pipe object; flags `+0x4`, slot index `+0x694`, position
///   `+0xAC`, offsets `+0xD0..+0xE4`, band `+0x318..+0x324`, and the
///   `+0x5B0` range block.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs the model setup `0x80718E80`, writes the position and both offset
/// blocks, registers the range through `0x8007FA40`, creates it with
/// `0x8007F900`, and dispatches virtual `+0xD4` with `0x8082FF28`.
///
/// # Safety
/// `this` must be live, `0x80718E80` must have run, and the globals at
/// `0x8082FF10..0x8082FF18` must hold the spawn origin.
///
/// # Confidence
/// medium - the slot table `0x8080_83D4` (`[6, 10, 14, 18, 22]`), the
/// `0x807C_CDF8` block (`-256, 16, 0, 0.5, -32, 32, 64`) and every store are
/// literal; `0x8007FA40` is called through the same
/// `call_f64x4_u32x8` wrapper the surrounding wave uses.
pub unsafe fn rebuild_pipe_transform_80718cf0(this: usize) -> u32 {
    let index = platform::read_u32(this + 4) & 0xF;
    DaObjRoy::at(this).set_unk_694(index);
    crate::platform::in_frame(crate::platform::rel(0x8071_8E80u32), || load_roy_model_80718e80(this));
    let index = DaObjRoy::at(this).unk_694(); // 80718D28, read back after the call

    let axis = platform::read_f32(crate::platform::rel(0x8080_83D4) + index as usize * 4);
    let scale = platform::read_f32(crate::platform::rel(0x8080_8400)); // 10.0
    let basis = platform::read_f32(crate::platform::rel(0x807C_CDFC)); // 16.0
    let lift = platform::read_f32(crate::platform::rel(0x807C_CDF8)); // -256.0
    let quarter = platform::read_f32(crate::platform::rel(0x807C_CE04)); // 0.5
    let zero = platform::read_f32(crate::platform::rel(0x807C_CE00)); // 0.0

    DBaseActor::at(this).pos().set_x(platform::read_f32(crate::platform::rel(0x8082_FF10)) + basis * axis);
    DBaseActor::at(this).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FF14)) + basis * platform::read_f32(crate::platform::rel(0x8080_83E8)));
    DBaseActor::at(this).pos().set_z(lift + platform::read_f32(crate::platform::rel(0x8082_FF18)));
    DBaseActor::at(this).center_offset().set_x(zero);
    DBaseActor::at(this).center_offset().set_y(basis * (quarter * scale));
    DBaseActor::at(this).center_offset().set_z(zero);
    DBaseActor::at(this).scale().set_x(platform::read_f32(crate::platform::rel(0x8080_841C)));
    DBaseActor::at(this).scale().set_y(platform::read_f32(crate::platform::rel(0x8080_8420)));
    DBaseActor::at(this).scale().set_z(platform::read_f32(crate::platform::rel(0x8080_8424)));
    DBaseActor::at(this).angle().set_x(0);
    DBaseActor::at(this).angle().set_y(0);
    DBaseActor::at(this).angle().set_z(0);

    call_f64x4_u32x8(
        0x8007_FA40,
        platform::read_f32(crate::platform::rel(0x807C_CE08)) as f64, // -32.0
        (basis * scale) as f64,                 // 160.0
        platform::read_f32(crate::platform::rel(0x807C_CE0C)) as f64, // 32.0
        zero as f64,
        (this + DaObjRoy::OFFSET_BG_COLLISION) as u32,
        this as u32,
        0,
        0,
        0,
        3,
        DActor::at(this).layer() as u32,
        0,
    );
    abi_call1!(0x8007_F900, this + DaObjRoy::OFFSET_BG_COLLISION);

    DActor::at(this).visible_size().set_x(platform::read_f32(crate::platform::rel(0x807C_CE10))); // 64.0
    DActor::at(this).visible_size().set_y(basis * (quarter * scale)); // 80.0
    DActor::at(this).visible_offset().set_x(zero);
    DActor::at(this).visible_offset().set_y(basis * (quarter * -scale)); // -80.0
    DaObjRoy::at(this).set_unk_a08(zero);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_FF28));
    1
}
