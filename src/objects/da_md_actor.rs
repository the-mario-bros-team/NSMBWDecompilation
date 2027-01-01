//! `daMdActor_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806f2e50Cursor, ActUnk806f2e50Entry, ActUnk806f2e50ModelSlot};
use crate::game::layouts::{ActUnk806f3010};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaMdActor};
use crate::game::layouts::{DaMdActorEntry, DaMdActorThis};


/// Allocates and constructs the `0xBEC0`-byte actor with vtable `0x80801210`.
///
/// The body is the usual factory pair: `0x801628C0(0xBEC0)` followed by the
/// inline constructor. The constructor runs the base initialiser
/// `0x800CD710`, installs the vtable at `+0x60`, builds the animation holder
/// `+0x138`, clears the word `+0x154` and the forty `0x40`-byte span
/// `+0x158..+0x1F4`, then fills five inline arrays through `0x802DC9A0`.
///
/// # Original
/// - Ghidra: `FUN_806f2e50` at `0x806F2E50` (436 bytes)
/// - Symbol: `daMdActor_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2e50_FUN_806f2e50.c`
///
/// # Arguments
/// None; the size `0xBEC0` is passed to the allocator.
///
/// # Returns
/// The new object, or `0` when the allocator fails. Ghidra's `int` return is
/// the object pointer in `r3`.
///
/// # Side effects
/// Allocates `0xBEC0` bytes, runs `0x800CD710`, `0x80069020` and five
/// `0x802DC9A0` array builders at `+0x1F4` (`0x40` x `0x28`),
/// `+0xBF4` (`0x38` x `0xF0`), `+0x4074`/`+0x69B4`/`+0x92F4`
/// (`0x2C` x `0xF0` each).
///
/// # Safety
/// The allocator, the base initialiser and all five element constructors must
/// be initialised; the returned pointer must be released by the class owner.
///
/// # Confidence
/// high - the size, vtable, every array base/size/count and both stored
/// constructor/destructor pairs were read out of the raw words; the
/// `+0x158..+0x1F4` span is a GCC word-clear loop (two overlapping `CTR`
/// passes) and is reproduced as the equivalent `u32` fill. Ghidra prints
/// `0x800CD710` without its argument, which the call site supplies in `r3`
/// (the fresh allocation).
pub unsafe fn class_init_806f2e50() -> usize {
    let this = abi_call1!(0x8016_28C0, 0xBEC0) as usize;
    if this == 0 {
        return this;
    }
    // observed: the base initialiser keeps its `this` argument in `r3`.
    crate::platform::in_frame(0x800C_D710, || construct_bases_np_800cd710(this));
    platform::write_u32(this + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_1210));
    // unknown: 0x80069020 initialises the +0x138 animation holder.
    abi_call1!(0x8006_9020, this + DActor::OFFSET_UNK_138);
    DaMdActor::at(this).set_unk_154(0);
    // observed: the two CTR loops clear this exact 0x9C-byte span.
    let mut cursor = this + 0x158;
    while cursor < this + 0x1F4 {
        ActUnk806f2e50Cursor::at(cursor).set_unk_0(0);
        cursor += 4;
    }
    abi_call5!(
        0x802D_C9A0,
        this + 0x1F4,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        0x28
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0xBF4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x4074,
        crate::platform::rel(0x806C_9590u32),
        0x8016_6A70,
        0x2C,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x69B4,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        0xF0
    );
    abi_call5!(
        0x802D_C9A0,
        this + 0x92F4,
        crate::platform::rel(0x806F_3080u32),
        0x8016_5E70,
        0x2C,
        0xF0
    );
    this
}


/// Rebuilds the field-pane table and every pane's four animation objects.
///
/// # Original
/// - Ghidra: `FUN_806F3350` at `0x806F3350` (2092 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f3350_FUN_806f3350.c`
///
/// # Arguments
/// * `this` - field owner: accessor `+0x138`, pane table pointer `+0xBEB8`,
///   pane count `+0xBEBC`, finished flag `+0xBEB5`, and the eight per-pane
///   object blocks starting at `+0x154`/`+0x1F4`/`0xBF4`/`0x4074`/`0x69B4`/
///   `0x92F4`/`0xBC34`/`0xBCD4`/`0xBD74`/`0xBE14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor with `0x800690C0`, selects one of three pane tables from
/// the manager level at `[0x8042A1B8]+0x198`, loads each pane's BRRES model
/// (`DEMO_field_op`/`DEMO_field_end`/`g3d/model.brres`), binds it through
/// `0x80239E30`/`0x80169D90`, and for six slots each builds the four animation
/// chains at stride `0x38` (A) and `0x2C` (B/C/D). Clears `+0xBEB5` and closes
/// the accessor.
///
/// # Safety
/// `this` must be a live field owner; the three pane tables must be readable and
/// each non-zero pane name must be a valid string.
///
/// # Confidence
/// high - the tri-state table selection, the six-slot field offsets and every
/// callee argument are literal; the four staging pairs are `{binding, object}`
/// in that register order for all four chains.
pub unsafe fn load_md_actor_field_models_806f3350(this: usize) {
    let one = platform::read_f32(crate::platform::rel(0x807C_C110)); // 1.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_C114)); // 0.0

    abi_call5!(
        0x8006_90C0,
        this + DActor::OFFSET_UNK_138,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // observed: the manager level at `[0x8042A1B8]+0x198` selects the table.
    let level = platform::read_i32(platform::read_u32(0x8042_A1B8) as usize + 0x198);
    let (table, count) = if level < 2 {
        (crate::platform::rel(0x807F_F870usize), 0x21u32)
    } else if level == 2 {
        (crate::platform::rel(0x8080_0718usize), 9)
    } else {
        (crate::platform::rel(0x8080_0C28usize), 0x0Du32)
    };
    DaMdActor::at(this).set_unk_beb8(table as u32);
    DaMdActor::at(this).set_unk_bebc((count) as i32);

    let mut pane = 0usize;
    // observed 0x806F3B48: the count is loaded again for every pane (`cmpw`).
    while (pane as i32) < DaMdActor::at(this).unk_bebc() {
        let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
        let name = ActUnk806f2e50Entry::at(entry as usize).unk_0() as usize;
        if name != 0 {
            // observed: `0x802DF098` compares the first 13 bytes with
            // "DEMO_field_op" (0x808011E0); the fallbacks use "DEMO_field_end"
            // (0x80801200, 14 bytes) and the raw name.
            let mut resource;
            if abi_call3!(0x802D_F098, name, crate::platform::rel(0x8080_11E0u32), 13) == 0 {
                resource = abi_call3!(
                    0x800D_F180,
                    platform::read_u32(0x8042_A038) + 4,
                    crate::platform::rel(0x8080_11E0u32),
                    crate::platform::rel(0x8080_11F0u32)
                );
            } else if abi_call3!(0x802D_F098, name, crate::platform::rel(0x8080_1200u32), 14) == 0 {
                resource = abi_call3!(
                    0x800D_F180,
                    platform::read_u32(0x8042_A038) + 4,
                    crate::platform::rel(0x8080_1200u32),
                    crate::platform::rel(0x8080_11F0u32)
                );
            } else {
                resource = abi_call3!(
                    0x800D_F180,
                    platform::read_u32(0x8042_A038) + 4,
                    name,
                    crate::platform::rel(0x8080_11F0u32)
                );
            }
            let model_slot = this + DaMdActor::OFFSET_UNK_154 + pane * 4;
            ActUnk806f2e50ModelSlot::at(model_slot).set_unk_0(resource);

            // observed 0x806F34D4/0x806F34D8: table and name are loaded again
            // after the calls.
            let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
            let name = ActUnk806f2e50Entry::at(entry as usize).unk_0() as usize;
            let pane_object = this + 0x1F4 + pane * 0x40;
            let binding = abi_call2!(0x8023_9E30, model_slot, name);
            let mut binding_pair = crate::platform::GuestLocal::new( [binding]);
            abi_call6!(
                0x8016_9D90,
                pane_object,
                binding_pair.as_mut_ptr() as u32,
                this + DActor::OFFSET_UNK_138,
                0x736F,
                1,
                0
            );

            let chain_a = this + 0xBF4 + pane * 0x150;
            let chain_b = this + 0x4074 + pane * 0x108;
            let chain_c = this + 0x69B4 + pane * 0x108;
            let chain_d = this + 0x92F4 + pane * 0x108;

            let mut slot = 0usize;
            while slot < 6 {
                // observed: the A group repeats +0x44 for slot 5; the other
                // three groups use the plain 0x10 stride.
                let offset_a = if slot < 5 { 4 + slot * 16 } else { 0x44 };
                let offset_b = 8 + slot * 16;
                let offset_c = 0x10 + slot * 16;
                let offset_d = 0x0C + slot * 16;

                // observed: `+0xBEB8` is loaded again before each of the four fields.
                let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
                let field_a = platform::read_u32(entry + offset_a);
                crate::game::layouts::DaMdActor::at(this).set_arr_bc34(pane, field_a);
                if field_a != 0 {
                    // observed: `r4` still holds the field value the branch
                    // tested; the export drops it from the printed arguments.
                    let object = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, this + DaMdActor::OFFSET_UNK_154 + pane * 4, field_a));
                    let mut pair = crate::platform::GuestLocal::new( [binding, *object]);
                    abi_call5!(
                        0x8016_50D0,
                        chain_a + slot * 0x38,
                        pair.as_mut_ptr() as u32,
                        (pair.as_ptr() as usize + 4) as u32,
                        this + DActor::OFFSET_UNK_138,
                        0
                    );
                    if slot == 0 {
                        abi_call4!(
                            0x8016_51F0,
                            chain_a,
                            pane_object,
                            ((object.as_ptr() as *const u32)) as u32,
                            1
                        );
                        call_f32_u32x2(0x8016_9F80, one, pane_object as u32, chain_a as u32);
                        call_f32_u32(0x8016_80E0, one, chain_a as u32);
                        call_f32_u32(0x8016_8FE0, zero, chain_a as u32);
                    }
                }

                let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
                let field_b = platform::read_u32(entry + offset_b);
                crate::game::layouts::DaMdActor::at(this).set_arr_bcd4(pane, field_b);
                if field_b != 0 {
                    let object = crate::platform::GuestLocal::new( abi_call2!(0x8023_A200, this + DaMdActor::OFFSET_UNK_154 + pane * 4, field_b));
                    let mut pair = crate::platform::GuestLocal::new( [binding, *object]);
                    abi_call6!(
                        0x8016_6830,
                        chain_b + slot * 0x2C,
                        pair.as_mut_ptr() as u32,
                        (pair.as_ptr() as usize + 4) as u32,
                        this + DActor::OFFSET_UNK_138,
                        0,
                        1
                    );
                    if slot == 0 {
                        abi_call5!(
                            0x8016_6BD0,
                            chain_b,
                            pane_object,
                            ((object.as_ptr() as *const u32)) as u32,
                            0,
                            0
                        );
                        call_f32_u32x2(0x8016_6F10, one, chain_b as u32, 0);
                        call_f32_u32x2(0x8016_6EF0, zero, chain_b as u32, 0);
                        vmethod1(pane_object, 0x18, chain_b as u32);
                    }
                }

                let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
                let field_c = platform::read_u32(entry + offset_c);
                crate::game::layouts::DaMdActor::at(this).set_arr_be14(pane, field_c);
                if field_c != 0 {
                    let object = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, this + DaMdActor::OFFSET_UNK_154 + pane * 4, field_c));
                    let mut pair = crate::platform::GuestLocal::new( [binding, *object]);
                    abi_call6!(
                        0x8016_7420,
                        chain_c + slot * 0x2C,
                        pair.as_mut_ptr() as u32,
                        (pair.as_ptr() as usize + 4) as u32,
                        this + DActor::OFFSET_UNK_138,
                        0,
                        1
                    );
                    if slot == 0 {
                        abi_call5!(
                            0x8016_7800,
                            chain_c,
                            pane_object,
                            ((object.as_ptr() as *const u32)) as u32,
                            0,
                            0
                        );
                        call_f32_u32x2(0x8016_7B40, one, chain_c as u32, 0);
                        call_f32_u32x2(0x8016_7B20, zero, chain_c as u32, 0);
                        vmethod1(pane_object, 0x18, chain_c as u32);
                    }
                }

                let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
                let field_d = platform::read_u32(entry + offset_d);
                crate::game::layouts::DaMdActor::at(this).set_arr_bd74(pane, field_d);
                if field_d != 0 {
                    let object = crate::platform::GuestLocal::new( abi_call2!(0x8023_A190, this + DaMdActor::OFFSET_UNK_154 + pane * 4, field_d));
                    let mut pair = crate::platform::GuestLocal::new( [binding, *object]);
                    abi_call6!(
                        0x8016_5C30,
                        chain_d + slot * 0x2C,
                        pair.as_mut_ptr() as u32,
                        (pair.as_ptr() as usize + 4) as u32,
                        this + DActor::OFFSET_UNK_138,
                        0,
                        1
                    );
                    if slot == 0 {
                        abi_call5!(
                            0x8016_5FD0,
                            chain_d,
                            pane_object,
                            ((object.as_ptr() as *const u32)) as u32,
                            0,
                            0
                        );
                        call_f32_u32x2(0x8016_6310, one, chain_d as u32, 0);
                        call_f32_u32x2(0x8016_62F0, zero, chain_d as u32, 0);
                        vmethod1(pane_object, 0x18, chain_d as u32);
                    }
                }

                slot += 1;
            }

            // observed: the export re-writes slot 0's four fields after the loop.
            let entry = DaMdActor::at(this).unk_beb8() as usize + pane * 100;
            crate::game::layouts::DaMdActor::at(this).set_arr_bc34(pane, ActUnk806f2e50Entry::at(entry as usize).unk_4());
            crate::game::layouts::DaMdActor::at(this).set_arr_bcd4(pane, ActUnk806f2e50Entry::at(entry as usize).unk_8());
            crate::game::layouts::DaMdActor::at(this).set_arr_be14(pane, ActUnk806f2e50Entry::at(entry as usize).unk_10());
            crate::game::layouts::DaMdActor::at(this).set_arr_bd74(pane, ActUnk806f2e50Entry::at(entry as usize).unk_c());
        }
        pane += 1;
    }

    DaMdActor::at(this).set_unk_beb5(0);
    abi_call1!(0x8006_90E0, this + DActor::OFFSET_UNK_138);
}

/// Rebuilds the `+0x7C` transform and its `0x40`-strided `+0x1F4` child nodes
/// for every slot whose `0xBC34`/`0xBCD4`/`0xBD74`/`0xBE14` quad is present.
///
/// # Original
/// - Ghidra: `FUN_806f42f0` at `0x806F42F0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f42f0_FUN_806f42f0.c`
///
/// # Arguments
/// * `this` - owner of the `+0x7C` transform, the `+0x1F4` node array and the
///   `+0xBEBC` count (the body receives it in `r3` through the
///   `0x802DCD70` save helper).
///
/// # Returns
/// `1` (the `li r3,1` before the `0x802DCDBC` restore).
///
/// # Side effects
/// Emits the NW4R transform via `0x801C0BD0`/`0x8016EDD0`/`0x8016ECB0`/
/// `0x8016EEF0` and places each `+0x1F4 + i*0x40` node through
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0`, then calls its `+0x14` slot.
///
/// # Safety
/// `this` must be live and every `+0xBC34`-family entry must be either zero or
/// a valid object.
///
/// # Confidence
/// high - the `0.0`/`1.0` vectors, the `0x40` stride, the `4`-byte entry stride
/// and the four probe offsets are literal; the `0x802DCD70`/`0x802DCDBC`
/// register helpers are omitted as required.
pub unsafe fn rebuild_slot_transforms_806f42f0(this: usize) -> u32 {
    let count = DaMdActor::at(this).unk_bebc();
    let mut entry = this;
    let mut node = this + 0x1F4;
    let mut index = 0i32;
    while index < count {
        if DaMdActorEntry::at(entry as usize).unk_bc34() != 0
            || DaMdActorEntry::at(entry as usize).unk_bcd4() != 0
            || DaMdActorEntry::at(entry as usize).unk_bd74() != 0
            || DaMdActorEntry::at(entry as usize).unk_be14() != 0
        {
            let mut origin = [
                platform::read_f32(crate::platform::rel(0x807C_C114)),
                platform::read_f32(crate::platform::rel(0x807C_C114)),
                platform::read_f32(crate::platform::rel(0x807C_C114)),
            ];
            call_f32x3_u32(
                0x801C_0BD0,
                origin[0],
                origin[1],
                origin[2],
                (this + DBaseActor::OFFSET_MATRIX) as u32,
            );
            let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
            abi_call2!(
                0x8016_EDD0,
                this + DBaseActor::OFFSET_MATRIX,
                (angles.as_mut_ptr().add(0) as *mut u16) as u32
            );
            abi_call2!(
                0x8016_ECB0,
                this + DBaseActor::OFFSET_MATRIX,
                (angles.as_mut_ptr().add(1) as *mut u16) as u32
            );
            abi_call2!(
                0x8016_EEF0,
                this + DBaseActor::OFFSET_MATRIX,
                (angles.as_mut_ptr().add(2) as *mut u16) as u32
            );
            abi_call2!(0x8016_A170, node, this + DBaseActor::OFFSET_MATRIX);
            let mut scale = crate::platform::GuestLocal::new( [
                platform::read_f32(crate::platform::rel(0x807C_C110)),
                platform::read_f32(crate::platform::rel(0x807C_C110)),
                platform::read_f32(crate::platform::rel(0x807C_C110)),
            ]);
            abi_call2!(0x8016_A150, node, scale.as_mut_ptr() as u32);
            abi_call2!(0x8016_A1A0, node, 0);
            vmethod0(node, 0x14);
        }
        entry += 4;
        node += 0x40;
        index += 1;
    }
    1
}

/// Constructs a `0x2C`-byte object with the `0x80329578` vtable.
///
/// The base vtable `0x803295D8` is installed first, words `+0x04`/`+0x08` are
/// cleared, the embedded sub-object at `+0x0C` is constructed with
/// `0x8016A5E0`, `+0x28` is cleared, and the derived vtable `0x80329578`
/// replaces the base one.
///
/// # Original
/// - Ghidra: `FUN_806f3010` at `0x806F3010` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f3010_FUN_806f3010.c`
///
/// # Arguments
/// * `this` - storage for the new object (at least `0x2C` bytes).
///
/// # Returns
/// `this` unchanged, the `mr r3,r30` tail.
///
/// # Side effects
/// Writes the two vtable words, three zero words and calls `0x8016A5E0`.
///
/// # Safety
/// `this` must be writable and 4-byte aligned; `0x8016A5E0` needs its own
/// initialised sub-object state.
///
/// # Confidence
/// high - the same `0x803295D8` -> `0x8016A5E0` -> derived-vtable sequence is
/// already translated inline in `da_water_xinfinit_move_c_class_init` and `da_obj_iggy_wanwan_c_class_init`; only the
/// final vtable differs.
pub unsafe fn construct_md_actor_object_806f3010(this: usize) -> usize {
    ActUnk806f3010::at(this).set_unk_0(0x8032_95D8);
    DaMdActorThis::at(this).set_unk_4(0);
    DaMdActorThis::at(this).set_unk_8(0);
    // unknown: 0x8016A5E0 constructs the embedded sub-object at +0x0C.
    abi_call1!(0x8016_A5E0, this + 0x0C);
    DaMdActorThis::at(this).set_unk_28(0);
    ActUnk806f3010::at(this).set_unk_0(0x8032_9578);
    this
}

/// Constructs a `0x2C`-byte object with the `0x80329518` vtable.
///
/// Identical to [`construct_md_actor_object_806f3010`] except for the derived vtable word.
///
/// # Original
/// - Ghidra: `FUN_806f3080` at `0x806F3080` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f3080_FUN_806f3080.c`
///
/// # Arguments
/// * `this` - storage for the new object (at least `0x2C` bytes).
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Writes the two vtable words, three zero words and calls `0x8016A5E0`.
///
/// # Safety
/// `this` must be writable and 4-byte aligned.
///
/// # Confidence
/// high - byte-for-byte identical to [`construct_md_actor_object_806f3010`] apart from
/// `0x80329518` in place of `0x80329578`.
pub unsafe fn construct_md_actor_object_806f3080(this: usize) -> usize {
    ActUnk806f3010::at(this).set_unk_0(0x8032_95D8);
    DaMdActorThis::at(this).set_unk_4(0);
    DaMdActorThis::at(this).set_unk_8(0);
    abi_call1!(0x8016_A5E0, this + 0x0C);
    DaMdActorThis::at(this).set_unk_28(0);
    ActUnk806f3010::at(this).set_unk_0(0x8032_9518);
    this
}
