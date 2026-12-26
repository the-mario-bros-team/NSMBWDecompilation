//! `daLiftDownOnNormal_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806c94a0Part};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaLiftDownOnNormal, FBase};
use crate::game::layouts::{DaLiftDownOnNormalGroup, DaLiftDownOnNormalPart, DaLiftDownOnNormalThis};
use crate::game::layouts::{DaLiftDownOnNormalNode};


/// Allocates and constructs the `0x628`-byte lift actor.
///
/// # Original
/// `FUN_806C94A0`, `0x806C94A0`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c94a0_FUN_806c94a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806C94A0(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x628`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, installs vtable `0x807F9838`,
/// builds the heap allocator, clears the model handle, constructs two 3-entry
/// arrays (`0x40`-byte models and `0x2C`-byte animation entries), one more
/// model, an allocator at `+0x598` and a ride-roll controller at `+0x5C4`.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - the size, vtable, strides and entry counts are all explicit. The
/// class is `// inferred:` from the `lift_zen_yogan_down` loaders above.
pub unsafe fn class_init_806c94a0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x628) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        let lift = DaLiftDownOnNormal::at(object);
        platform::write_u32(object + DaLiftDownOnNormal::OFFSET_VPTR, crate::platform::rel(0x807F_9838));
        abi_call1!(0x8006_9020, lift.heap_allocator_addr());
        lift.set_model_handle(0);
        abi_call5!(0x802D_C9A0, lift.models_addr(), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        abi_call5!(0x802D_C9A0, lift.anim_entries_addr(), crate::platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 3);
        abi_call1!(0x8016_9CD0, lift.model_54c_addr());
        DaLiftDownOnNormal::at(object).set_unk_58c(0x8032_95D8);
        DaLiftDownOnNormal::at(object).set_unk_590(0);
        DaLiftDownOnNormal::at(object).set_unk_594(0);
        abi_call1!(0x8016_A5E0, object + 0x598);
        DaLiftDownOnNormal::at(object).set_unk_58c(0x8032_9548);
        DaLiftDownOnNormal::at(object).set_unk_5b4(0);
        abi_call1!(0x800D_B130, object + 0x5C4);
    }
    object
}

/// Constructs the `0x2C`-byte sub-object used by [`class_init_806c94a0`].
///
/// # Original
/// `FUN_806C9590`, `0x806C9590`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9590_FUN_806c9590.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `part` - storage for the sub-object (`0x2C` bytes).
///
/// # Returns
/// `part`, for chaining.
///
/// # Side effects
/// Writes the temporary vtable `0x803295D8`, clears the two words at `+4`/`+8`,
/// constructs `+0x0C`, clears `+0x28` and rewrites the vtable to `0x80329548`.
///
/// # Safety
/// `part` must point to at least `0x2C` writable bytes.
///
/// # Confidence
/// high - every store and the single constructor call are explicit.
pub unsafe fn construct_lift_down_on_part_806c9590(part: usize) -> usize {
    ActUnk806c94a0Part::at(part).set_unk_0(0x8032_95D8);
    DaLiftDownOnNormalPart::at(part).set_unk_4(0);
    DaLiftDownOnNormalPart::at(part).set_unk_8(0);
    abi_call1!(0x8016_A5E0, part + 0x0C);
    DaLiftDownOnNormalPart::at(part).set_unk_28(0);
    ActUnk806c94a0Part::at(part).set_unk_0(0x8032_9548);
    part
}

/// Selects the animation rate or scale from two named panes.
///
/// # Original
/// `FUN_806C9690`, `0x806C9690`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9690_FUN_806c9690.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor (state manager and model).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Asks the state manager for its state view (`virtual +0x28`), tests the view
/// for the panes at `0x8035404C` and `0x8035408C` (`virtual +0x14`), and writes
/// `1.0`, `2.0` or `0.0` through `0x800C0210`.
///
/// # Safety
/// `actor` must be live and both virtual slots valid.
///
/// # Confidence
/// high - the two compares and the three constants are explicit; the role of
/// `0x800C0210` is `// unknown:`.
pub unsafe fn select_lift_down_on_rate_806c9690(actor: usize) {
    let state_mgr = DActorState::at(actor).state_mgr_addr() as usize;
    let view = vmethod0(state_mgr, 0x28) as usize;
    let rate = if vmethod1(view, 0x14, 0x8035_404C) != 0 {
        1.0
    } else {
        let view = vmethod0(state_mgr, 0x28) as usize;
        if vmethod1(view, 0x14, 0x8035_408C) != 0 {
            2.0
        } else {
            0.0
        }
    };
    call_f32_u32(0x800C_0210, rate, (actor + DaLiftDownOnNormal::OFFSET_MODEL_HANDLE) as u32);
}

/// Tests whether a word is already present in a short array.
///
/// # Original
/// `FUN_806C9760`, `0x806C9760`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9760_FUN_806c9760.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `needle` - word to look for.
/// * `entries` - array base.
/// * `count` - number of words (the C rejects more than 15).
///
/// # Returns
/// `1` when `needle` is zero, `count > 15` or the word is found; `0` otherwise.
///
/// # Side effects
/// None; read-only scan.
///
/// # Safety
/// `entries` must point to at least `count` readable words.
///
/// # Confidence
/// high - the bound check and the scan are explicit; the C computes the loop
/// length as `(count * 4 + 3) >> 2`, which is just `count`.
pub unsafe fn contains_word_806c9760(needle: usize, entries: usize, count: u32) -> u32 {
    if count > 0xF {
        return 1;
    }
    if needle == 0 {
        return 1;
    }
    // cmplw skips the search when the end pointer wraps.
    if (entries as u32).wrapping_add(count * 4) <= entries as u32 {
        return 0;
    }
    let mut index = 0usize;
    while index < count as usize {
        if needle == platform::read_u32(entries + index * 4) as usize {
            return 1;
        }
        index += 1;
    }
    0
}

/// Frame callback that places the `lift_zen_yogan_down` model at the actor
/// position.
///
/// # Original
/// `FUN_806C9B70`, `0x806C9B70`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c9b70_FUN_806c9b70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor (model and matrix).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `// inferred:` reads the actor position with `0x8006CED0`, builds the matrix
/// at `+0x7C` with `0x801C0BD0` and applies it to the model with `0x800C01A0`.
///
/// # Safety
/// `actor` must be live and the model constructed.
///
/// # Confidence
/// high - the three calls and the constant return are explicit; the position
/// and matrix roles are inferred from their use.
pub unsafe fn place_lift_down_on_model_806c9b70(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        DBaseActor::at(actor).matrix_addr(),
    );
    abi_call2!(
        0x800C_01A0,
        actor + DaLiftDownOnNormal::OFFSET_MODEL_HANDLE,
        DBaseActor::at(actor).matrix_addr()
    );
    1
}

/// Accumulates one value per live list element.
///
/// Walks the intrusive list at `this+0x5D4` (`+0xC` next, payload at `+4`).
/// Elements whose state is `1` are probed with `0x8013AAA0` and skipped when
/// the probe answers non-zero; every other element feeds its accumulation to
/// `0x806C97D0(element, &stackBuffer, accumulator)`.
///
/// # Original
/// - Ghidra: `FUN_806c9940` at `0x806C9940` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9940_FUN_806c9940.c`
///
/// # Arguments
/// * `this` - the lift that owns the element list.
///
/// # Returns
/// The accumulator after the last element.
///
/// # Side effects
/// One `0x8013AAA0` probe per state-1 element and one `0x806C97D0` call per
/// accumulated element; the 76-byte stack buffer is local.
///
/// # Safety
/// `this` must be live and every list payload must be a valid element for
/// `0x806C97D0`.
///
/// # Confidence
/// medium - the walk, the state test and the argument order are literal; the
/// accumulator's meaning is inferred.
pub unsafe fn accumulate_lift_down_on_elements_806c9940(this: usize) -> u32 {
    let mut result = 0u32;
    let mut node = DaLiftDownOnNormal::at(this).element_list() as usize;
    // observed: one 76-byte stack record at `r1+8` for every element, so the
    // ids collected from earlier elements are still there for the next one.
    let mut buffer = crate::platform::GuestLocal::new([0u8; 76]);
    while node != 0 {
        let element = DaLiftDownOnNormalNode::at(node).unk_4() as usize;
        let state = DActor::at(element).kind();
        if state != 1 || abi_call1!(0x8013_AAA0, element) == 0 {
            result = abi_call3!(
                crate::platform::rel(0x806C_97D0),
                element,
                buffer.as_mut_ptr() as u32,
                result
            );
        }
        node = DaLiftDownOnNormalNode::at(node).unk_c() as usize;
    }
    result
}

/// Recursively collects the unique ids of an actor subtree into a word array.
///
/// # Original
/// - Ghidra: `FUN_806c97d0` at `0x806C97D0` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c97d0_FUN_806c97d0.c`
///
/// # Arguments
/// * `this` - actor node; `+0x8` the type halfword, `+0x0` its id, `+0x38C`
///   the shape byte and `+0x2A78` a child handle.
/// * `entries` - output word array; the running fill index is `count`.
/// * `count` - first free slot in `entries`.
///
/// # Returns
/// The updated fill index.
///
/// # Side effects
/// Appends `this`'s id when [`contains_word_806c9760`] reports it absent, then recurses
/// either into the group list at `+0x460` (`type == 0x19B`) or `+0x4CC`
/// (`type == 0x1A1`) following `+0xC`/`+0x6C`, or into `0x80162D00(+0x2A78)`
/// when the shape byte at `+0x38C` is `1`, or into nothing when it is `3`.
///
/// # Safety
/// `this` must be null or a live node and `entries` must have room for every
/// visited id; the `+0x60` vtable and `0x80162D00` must be valid.
///
/// # Confidence
/// high - the `0x19B`/`0x1A1` type dispatch, the `+0x460`/`+0x4CC` group
/// offsets, the `+0xC`/`+0x6C` list links, the `0x38C == 1`/`== 3` arms, the
/// `+0x2A78` child handle and the `vtable+0x6C` name call all match the raw
/// words; the export's `func_0x802dcd74()`/`func_0x802dcdc0()` preamble and
/// epilogue are `_savegpr_27`/`_restgpr_27` and are not modelled, so the
/// arguments are taken from the entry registers.
pub unsafe fn collect_lift_actor_ids_806c97d0(this: usize, entries: usize, count: u32) -> u32 {
    if this == 0 {
        return count;
    }

    let mut count = count;
    let mut group = 0usize;
    match FBase::at(this).profile_name() {
        0x19B => group = this + 0x460,
        0x1A1 => group = this + 0x4CC,
        _ => {}
    }

    if group != 0 {
        let needle = FBase::at(this).id();
        if contains_word_806c9760(needle as usize, entries, count) == 0 {
            platform::write_u32(entries + count as usize * 4, needle);
            count += 1;

            let mut node = DaLiftDownOnNormalGroup::at(group as usize).unk_c() as usize;
            while node != 0 {
                count = crate::platform::in_frame(crate::platform::rel(0x806C_97D0u32), || collect_lift_actor_ids_806c97d0(DaLiftDownOnNormalNode::at(node).unk_4() as usize, entries, count));
                node = DaLiftDownOnNormalNode::at(node).unk_6c() as usize;
            }
        }
    } else if DActor::at(this).kind() == 1 {
        // observed: `lbz`/`extsb` then an unsigned `< 4` test on the name byte.
        let name = actor_method0(this, 0x6C) as usize;
        if platform::read_u8(name) < 4 {
            let needle = FBase::at(this).id();
            if contains_word_806c9760(needle as usize, entries, count) == 0 {
                platform::write_u32(entries + count as usize * 4, needle);
                count += 1;
                let child =
                    abi_call1!(0x8016_2D00, DaLiftDownOnNormalThis::at(this).unk_2a78()) as usize;
                count = crate::platform::in_frame(crate::platform::rel(0x806C_97D0u32), || collect_lift_actor_ids_806c97d0(child, entries, count));
            }
        }
    } else if DActor::at(this).kind() == 3 {
        let needle = FBase::at(this).id();
        if contains_word_806c9760(needle as usize, entries, count) == 0 {
            platform::write_u32(entries + count as usize * 4, needle);
            count += 1;
        }
    }

    count
}

/// Builds a model matrix from three floats under a mutex guard.
///
/// Opens a frame heap on the lift's heap allocator
/// (`dHeapAllocator_c::createFrmHeap`, `0x800690C0`), hands the three floats
/// and the model handle to `0x800C0010`, then trims the heap
/// (`adjustFrmHeap`, `0x800690E0`).
///
/// # Original
/// - Ghidra: `FUN_806c9600` at 0x806C9600 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9600_FUN_806c9600.c`
///
/// # Arguments
/// * `this` - the lift.
/// * `x`, `y`, `z` - the three floats passed through `f1`-`f3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates from the heap allocator; `0x800C0010` writes the model handle.
///
/// # Safety
/// `this` must be live and its heap allocator constructed.
///
/// # Confidence
/// medium - the call order, the two destination offsets and the `f1`-`f3`
/// pass-through are literal; what `0x800C0010` does with them is
/// `// unknown:`.
pub unsafe fn create_model_in_frm_heap_806c9600(this: usize, x: f32, y: f32, z: f32) {
    let lift = DaLiftDownOnNormal::at(this);
    abi_call5!(
        0x8006_90C0,
        lift.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    call_f32x3_u32x2(
        0x800C_0010,
        x,
        y,
        z,
        (this + DaLiftDownOnNormal::OFFSET_MODEL_HANDLE) as u32,
        lift.heap_allocator_addr(),
    );
    abi_call1!(0x8006_90E0, lift.heap_allocator_addr());
}
