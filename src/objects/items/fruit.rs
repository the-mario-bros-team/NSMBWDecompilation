//! `daEnFruit_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a5c660};
use crate::game::layouts::{PlUnk8042a4a8};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnFruit, FBase};
use crate::game::layouts::{DaEnFruitActor, DaEnFruitReference, Unk8042A008};
use crate::game::layouts::{DaEnFruitPosition};


/// Advances the four-step blink timer at `+0x674`/`+0x67C` and re-seeds the
/// holder rate.
///
/// When the global flag at `0x8042A008+0x38` is clear, the step is reset to 0
/// and the timer takes the first table word. Otherwise the byte step is
/// incremented and the timer takes `0x80B2D128[(step * 4) & 0xC]`. The 16-bit
/// random value from `0x8006A230` is then divided by 100.0 and written to the
/// holder, whose `+0x1C` method runs last.
///
/// # Original
/// - Ghidra: `FUN_80a5c4b0` at `0x80A5C4B0` (192 bytes)
/// - Symbol: `daEnFruit_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5c4b0_FUN_80a5c4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x720`-byte actor; timer at `+0x674`, step byte at `+0x67C`,
///   holder at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer, the step byte and the holder frame, then runs the
/// holder's `+0x1C` virtual method.
///
/// # Safety
/// The holder and the global object at `0x8042A008` must be valid.
///
/// # Confidence
/// high - the branch, table mask and both stores are explicit.
pub unsafe fn execute_state_wait_80a5c4b0(actor: usize) {
    let reference = platform::read_u32(DAT_8042A008) as usize;
    if Unk8042A008::at(reference).unk_38() == 0 {
        DaEnFruit::at(actor).set_unk_67c(0);
        DaEnFruit::at(actor).set_unk_674(platform::read_u32(crate::platform::rel(DAT_80B2D0C8)));
    } else {
        let step = DaEnFruit::at(actor).unk_67c() as i32 + 1;
        DaEnFruit::at(actor).set_unk_67c(step as u8);
        let index = ((step * 4) & 0xC) as usize;
        DaEnFruit::at(actor).set_unk_674(platform::read_u32(crate::platform::rel(DAT_80B2D128) + index));
    }

    let random = call0_ret_u32(FN_8006A230) & 0xFFFF;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | random as u64);
    let frame =
        ((biased - read_f64(crate::platform::rel(DAT_80B2D0F8))) as f32) / platform::read_f32(crate::platform::rel(DAT_80B2D0F0));
    call2_f64(FN_801680E0, frame as f64, (actor + 0x584) as u32);

    let holder_vtable = DaEnFruit::at(actor).unk_544() as usize;
    call1(
        FBase::at(holder_vtable).manager().connect_node().next() as usize,
        (actor + DaEnFruit::OFFSET_UNK_544) as u32,
    );
}


/// Allocates and constructs one `daEnFixationIcicle_c` actor (size `0x680`).
///
/// The constructor installs class vtable `0x80B474A0`, a model at `+0x524`,
/// an animation holder at `+0x544`, the `0x80B330E0` holder at `+0x584`, and
/// the `0x64`-byte animation container at `+0x5BC`. The container vtable is
/// first `0x80B47760` and finally `0x80B47720`; both stores are preserved
/// because a base constructor may observe the intermediate value.
///
/// # Original
/// - Ghidra: `FUN_80a5bb90` at `0x80A5BB90` (296 bytes)
/// - Symbol: `daEnFruit_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5bb90_FUN_80a5bb90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base/container constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; the global at
/// `0x8042A488` must hold a live object with `+0x5BC`.
///
/// # Confidence
/// high - the allocation size, vtables, offsets and list initialiser are
/// explicit; the class label comes from the adjacent state table.
pub unsafe fn alloc_fixation_icicle_actor() -> usize {
    let actor = call1(FN_801628C0, 0x680) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(DAT_80B474A0) as u32);
        call1(FN_80069020, (actor + 0x524) as u32);
        DaEnFruitActor::at(actor).set_unk_540(0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + DaEnFruitActor::OFFSET_UNK_584) as u32);
        DaEnFruitActor::at(actor).set_unk_584(crate::platform::rel(DAT_80B330E0) as u32);
        call3(
            FN_80197300,
            (actor + DaEnFruitActor::OFFSET_UNK_5BC) as u32,
            0,
            platform::read_u32(platform::read_u32(DAT_8042A488) as usize + 0x5BC),
        );
        DaEnFruitActor::at(actor).set_unk_5bc(crate::platform::rel(DAT_80B47760) as u32);
        DaEnFruitActor::at(actor).set_unk_620(platform::read_u32(crate::platform::rel(DAT_80B2D0C4)));
        DaEnFruitActor::at(actor).set_unk_624(0);
        DaEnFruitActor::at(actor).set_unk_628(platform::read_u32(crate::platform::rel(DAT_80B2D0C4)));
        DaEnFruitActor::at(actor).set_unk_62c(platform::read_u32(crate::platform::rel(DAT_80B2D0C8)));
        call5(
            FN_802DC9A0,
            (actor + 0x630) as u32,
            crate::platform::rel(0x80A5_BCC0),
            crate::platform::rel(0x80A5_BCE0),
            8,
            6,
        );
        call3(FN_80275570, (actor + DaEnFruitActor::OFFSET_UNK_5BC) as u32, 0, 4);
        DaEnFruitActor::at(actor).set_unk_610(6);
        DaEnFruitActor::at(actor).set_unk_614(1);
        DaEnFruitActor::at(actor).set_unk_5bc(crate::platform::rel(DAT_80B47720) as u32);
    }
    actor
}

/// List-element destructor for the `daEnFixationIcicle_c` container.
///
/// [`alloc_fixation_icicle_actor`] passes this function as the rollback
/// callback of `0x802DC9A0`. It clears the element through `0x8027A200` and,
/// for a positive mode, releases it through `0x802B9280`, then returns the
/// element unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a5bce0` at `0x80A5BCE0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5bce0_FUN_80a5bce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record; zero is returned unchanged.
/// * `mode` - positive values run the extra release helper.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// The object-clear callback and possibly `0x802B9280`.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// medium - the flow is explicit, but Ghidra omits the receiver of
/// `0x8027A200` and the callback role is inferred from the table position.
pub unsafe fn destroy_element_80a5bce0(state: usize, mode: i32) -> usize {
    if state != 0 {
        // inferred: the live object is in r3 even though Ghidra prints no
        // operand for 0x8027A200.
        call1(FN_8027A200, state as u32);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Binds the `fruit` model and its two animations.
///
/// The body resets the model holder at `+0x524`, loads the name/path pair
/// selected by the variant at `+0x678`, binds the body clip into `+0x544`,
/// binds the body/second clips into `+0x584`, attaches the second clip and
/// applies the 1.0 blend before running [`seed_fruit_frame_80a5c210`].
///
/// # Original
/// - Ghidra: `FUN_80a5c0c0` at `0x80A5C0C0` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5c0c0_FUN_80a5c0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the model block at `+0x524`; the variant at
///   `+0x678` only exists in the `0x720`-byte Gabon layout.
///
/// # Side effects
/// Loads one model, rewrites three holders and stores the model at `+0x540`.
///
/// # Safety
/// The holders must be unbound or valid and the variant must index the three
/// pointer tables.
///
/// # Confidence
/// high - every call, table index and store is explicit; the `fruit` label
/// comes from the model-name table, and the `0x720` owner is inferred from the
/// `+0x678` field offset.
pub unsafe fn bind_fruit_model_80a5c0c0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        platform::read_u32(crate::platform::rel(PTR_FRUIT_80B47440) + DaEnFruit::at(actor).unk_678() as usize * 4),
        platform::read_u32(crate::platform::rel(PTR_G3D_FRUIT_80B47470) + DaEnFruit::at(actor).unk_678() as usize * 4),
    );
    DaEnFruit::at(actor).set_unk_540(model);

    let body_clip = call2(
        FN_80239E30,
        (actor + DaEnFruit::OFFSET_UNK_540) as u32,
        platform::read_u32(
            crate::platform::rel(PTR_FRUIT_MODEL_80B47478) + DaEnFruit::at(actor).unk_678() as usize * 4,
        ),
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        FN_80169D90,
        (actor + DaEnFruit::OFFSET_UNK_544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnFruit::OFFSET_UNK_544) as u32);

    let second_clip = call2(
        FN_8023A0B0,
        (actor + DaEnFruit::OFFSET_UNK_540) as u32,
        platform::read_u32(
            crate::platform::rel(PTR_FRUIT_ANIM_80B47488) + DaEnFruit::at(actor).unk_678() as usize * 4,
        ),
    );
    let mut first_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_slot = crate::platform::GuestLocal::new( [second_clip]);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [second_clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + DaEnFruit::OFFSET_UNK_544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        platform::read_f32(crate::platform::rel(DAT_80B2D0C4)) as f64,
        (actor + DaEnFruit::OFFSET_UNK_544) as u32,
        (actor + 0x584) as u32,
    );
    crate::platform::in_frame(crate::platform::rel(0x80A5_C210u32), || seed_fruit_frame_80a5c210(actor));
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Seeds the animation frame from the global frame counter and a 16-bit
/// random value.
///
/// `0x802DCC4C` converts the period at `+0x5AC` to an unsigned integer.
/// `0x8042A200` (the game frame counter) is reduced modulo that period and
/// converted with the `2^52` bias idiom before being written through
/// `0x80168FE0`. A second pass divides a 16-bit value from `0x8006A230` by
/// 100.0 and writes it through `0x801680E0`.
///
/// # Original
/// - Ghidra: `FUN_80a5c210` at `0x80A5C210` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5c210_FUN_80a5c210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose animation holder is at `+0x584` and whose period is
///   the `f32` at `+0x5AC`.
///
/// # Side effects
/// Two animation-frame writes on the holder at `+0x584`.
///
/// # Safety
/// The holder must be valid; the period should be non-zero.
///
/// # Confidence
/// medium - the arithmetic and both calls are explicit, but the two integer
/// helpers are named only by address.
pub unsafe fn seed_fruit_frame_80a5c210(actor: usize) {
    let period = call1_f64_ret_u32(FN_802DCC4C, DaEnFruit::at(actor).unk_5ac() as f64);
    // observed: `divwu`/`mullw`/`subf` with no zero guard; `divwu` by zero
    // gives 0 (no trap), so a zero period leaves the counter itself.
    let counter = platform::read_u32(DAT_8042A200);
    let frame = counter.checked_rem(period).unwrap_or(counter);
    let biased = f64::from_bits((0x4330_0000u64 << 32) | frame as u64);
    let first = (biased - read_f64(crate::platform::rel(DAT_80B2D0F8))) as f32;
    call2_f64(FN_80168FE0, first as f64, (actor + 0x584) as u32);

    let random = call0_ret_u32(FN_8006A230) & 0xFFFF;
    let biased = f64::from_bits((0x4330_0000u64 << 32) | random as u64);
    let second =
        ((biased - read_f64(crate::platform::rel(DAT_80B2D0F8))) as f32) / platform::read_f32(crate::platform::rel(DAT_80B2D0F0));
    call2_f64(FN_801680E0, second as f64, (actor + 0x584) as u32);
}

/// Registration callback used by the `0x668`-byte `gabon_rock` object.
///
/// Identical to [`fire_snake_state_dtor_80a5ae30`]: clear the state, dispose on a positive mode,
/// and return the state pointer.
///
/// # Original
/// - Ghidra: `FUN_80a5d1b0` at `0x80A5D1B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d1b0_FUN_80a5d1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the dispose call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// medium - the body is explicit; the owning table is not present in the
/// export.
pub unsafe fn delete_gabon_state_80a5d1b0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5d2d0` at `0x80A5D2D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d2d0_FUN_80a5d2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80a5d2d0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5d300` at `0x80A5D300` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d300_FUN_80a5d300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80a5d300(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 131b.5 `0x80A5C660` multi-slot attack dispatch -------------------------

/// Applies the complement of the attack id mask to every live slot.
///
/// The incoming two-float pair is stored at `+0xA4`/`+0xA8`, the first live
/// slot of the `0x80275560` scan is required within four entries, and the
/// `+0x64` radius is submitted as a level record through `0x8019ECE0`. Every
/// non-null entry of the `+0x74` array (stride 8, count `+0x54`) then decodes
/// the `0x80196660` mask: bit 0 (or the two-mode game gate) runs the `+0x64`
/// lerp, bit 3 writes the damage delta from `+0x68`, and bit 1 runs the `+0x70`
/// speed store.
///
/// # Original
/// - Ghidra: `FUN_80a5c660` at `0x80A5C660` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5c660_FUN_80a5c660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the attacker; `+0x5C` handle, `+0x54` entry count, `+0x74` entry
///   array, `+0x64` radius, `+0x68` damage delta, `+0x70` speed.
/// - `position`: two `f32` words copied to `+0xA4`/`+0xA8`.
///
/// # Side effects
/// Stores the pair, submits one level record and up to three actions per live
/// entry (lerp, damage store, speed store).
///
/// # Safety
/// `position` must be 8 readable bytes and every non-null entry a live actor.
///
/// # Confidence
/// high - the mask bits, the mode gate over the two `main.dol` globals and the
/// three explicit `lfs` operands (`+0x64`, `+0x70`) are literal, so the export's
/// `extraout_f1` is not a missing argument.
pub unsafe fn set_sound_voice_params_80a5c660(this: usize, position: usize) {
    DaEnFruit::at(this).set_unk_a4(platform::read_u32(position));
    DaEnFruit::at(this).set_unk_a8(DaEnFruitPosition::at(position).unk_4());

    let mut slot = 0usize;
    while call2(0x8027_5560, this as u32, slot as u32) as i32 <= 0 {
        slot += 1;
        if slot > 3 {
            return;
        }
    }

    call4(
        0x8019_ECE0,
        FBase::at(this).heap(),
        (this + DBase::OFFSET_OWNER_SET) as u32,
        (this + DaEnFruit::OFFSET_UNK_A4) as u32,
        0,
    );

    for index in 0.. {
        if index >= ActUnk80a5c660::at(this).unk_54() as usize {
            break;
        }
        let voice = || DaEnFruit::at(this).arr_74(index);
        let reference = voice() as usize;
        if reference == 0 {
            continue;
        }
        let mask = !call2(
            0x8019_6660,
            platform::read_u32(0x8042_A488),
            DaEnFruitReference::at(reference).unk_9c(),
        );

        let mut hit = (mask & 1) != 0;
        if !hit {
            // inferred: `+0x14` is the game mode, `+0x10` its sub-mode.
            let mode = platform::read_u32(0x8042_A4A8) as usize;
            hit = (PlUnk8042a4a8::at(mode).unk_14()) as u32 == 3
                || ((PlUnk8042a4a8::at(mode).unk_14()) as u32 == 2
                    && (PlUnk8042a4a8::at(mode).unk_10()) as u32 == 3);
        }
        if hit {
            let reference = voice();
            if reference != 0 {
                call3_f64(0x8026_7420, read_f32(this + DBase::OFFSET_OWNER_SET) as f64, reference, 0);
            }
        }

        if (mask & 8) != 0 {
            let reference = voice();
            let id = if reference == 0 {
                u32::MAX
            } else {
                DaEnFruitReference::at(reference as usize).unk_9c()
            };
            let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 4]);
            call3(
                0x8027_5780,
                platform::read_u32(platform::read_u32(0x8042_A488) as usize + 0x100),
                id,
                record.as_mut_ptr() as u32,
            );
            // observed: the value is read back at `r1+0x14`, i.e. `out+0x0C`.
            let value = platform::read_i32(record.as_ptr() as usize + 0x0C);
            let delta = (DBase::at(this).kind_string()) as i32;
            let target = if delta < 0 { value.wrapping_add(delta) } else { value };
            let reference = voice();
            if reference != 0 {
                call2(0x8026_7390, reference, target as u32);
            }
        }

        if (mask & 2) != 0 {
            let reference = voice();
            if reference != 0 {
                call2_f64(0x8026_74C0, f32::from_bits(DBaseActor::at(this).actor_link_prev()) as f64, reference);
            }
        }
    }
}
