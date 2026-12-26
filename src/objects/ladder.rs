//! `daLadder_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806c0b70Character, ActUnk806c0b70Cursor, ActUnk806c0b70Model, ActUnk806c0b70P, ActUnk806c0b70PlayerModel};
use crate::game::layouts::{ActUnk806c0c30};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaLadder, FBase};
use crate::game::layouts::{DaLadderEntry};
use crate::game::layouts::{DaLadderNode};


/// Allocates `0x528` bytes and constructs the `hashigo` actor whose vtable is
/// `0x807F7980`.
///
/// # Original
/// `FUN_806C0B70`, `0x806C0B70`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c0b70_FUN_806c0b70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0`,
/// `0x800D2390` and `0x802DC9A0`; writes `+0x60`, `+0x394..+0x398`,
/// `+0x39C`, `+0x3B8`, `+0x3BC`, `+0x3FC` and `+0x43C`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class name is
/// `// inferred:` from the adjacent `hashigo` loader.
pub unsafe fn class_init_806c0b70() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x528) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_7980));
        // observed: an interface half at +0x394 points back to the object.
        DaLadder::at(object).set_unk_394(crate::platform::rel(0x807F_7A58));
        DaLadder::at(object).set_unk_398(object as u32);
        abi_call1!(0x8006_9020, object + 0x39C);
        DaLadder::at(object).set_unk_3b8(0);
        abi_call1!(0x8016_9CD0, object + 0x3BC);
        DaLadder::at(object).set_unk_3fc(crate::platform::rel(0x807F_7A80));
        abi_call1!(0x800D_2390, object + DaLadder::OFFSET_UNK_3FC);
        DaLadder::at(object).set_unk_3fc(crate::platform::rel(0x807F_7A70));
        // unknown: 0x802DC9A0 builds a callback table (stride 8, 0x11 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x43C,
            crate::platform::rel(0x8064_D780u32),
            crate::platform::rel(0x8060_1D10u32),
            8,
            0x11
        );
    }
    object
}

/// Loads the `hashigo` BRRES and binds the pane selected by `variant`.
///
/// # Original
/// `FUN_806C0E10`, `0x806C0E10`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c0e10_FUN_806c0e10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x39C`.
/// * `variant` - index into the pane-name table at `0x807CAF5C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_hashigo_807f7978` from `s_g3d_hashigo_brres_807f7960` and writes
/// the model at `+0x3B8` and the binding at `+0x3BC`.
///
/// # Safety
/// `actor` must be a live actor and `variant` must index a valid entry of
/// the pane-name table.
///
/// # Confidence
/// high - both BRRES strings and the pane-table read are explicit.
pub unsafe fn load_ladder_model_806c0e10(actor: usize, variant: u32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x39C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_7978u32),
        crate::platform::rel(0x807F_7960u32)
    );
    DaLadder::at(actor).set_unk_3b8(resource);

    let pane = crate::game::layouts::Rel807CAF5CRecord::at(crate::platform::rel(0x807C_AF5C)).entry(variant as usize);
    let model = abi_call2!(0x8023_9E30, actor + DaLadder::OFFSET_UNK_3B8, pane);
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3BC,
        binding.as_mut_ptr() as u32,
        actor + 0x39C,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3BC);
    abi_call1!(0x8006_90E0, actor + 0x39C);
}

/// Frees one object of the `hashigo` interface family without a vtable reset.
///
/// # Original
/// - Ghidra: `FUN_806c0c30` at `0x806c0c30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0c30_FUN_806c0c30.c`
///
/// # Arguments
/// * `object` - object to release, or 0.
/// * `free` - free flag; only a positive value calls the allocator.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when the guard passes.
///
/// # Safety
/// `object` must be null or a heap block from the same allocator.
///
/// # Confidence
/// medium - the guard is literal, but the export prints `0x802B9280` with no
/// arguments; the object is still the first register, so the explicit
/// argument is an `// inferred:` reconstruction.
pub unsafe fn free_when_flagged_806c0c30(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: Ghidra drops the argument at the call site.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Destroys one interface sub-object of the `hashigo` family.
///
/// # Original
/// - Ghidra: `FUN_806c0c70` at `0x806c0c70` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0c70_FUN_806c0c70.c`
///
/// # Arguments
/// * `object` - interface sub-object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Installs vtable `0x807F7A80` at offset 0, calls `0x800D2400`, and calls
/// `0x802B9280` when `free > 0`.
///
/// # Safety
/// `object` must be null or a live interface sub-object.
///
/// # Confidence
/// medium - the vtable store and the free are literal; `0x800D2400` is printed
/// without arguments because of the missing prototype, and its identity as the
/// destructor paired with `0x800D2390` (the `+0x3FC` interface constructor in
/// [`class_init_806c0b70`]) is `// inferred:`.
pub unsafe fn destruct_and_free_when_flagged_806c0c70(object: usize, free: i32) -> usize {
    if object != 0 {
        ActUnk806c0c30::at(object).set_unk_0(crate::platform::rel(0x807F_7A80));
        // observed: the first register still holds the object at this call.
        abi_call1!(0x800D_2400, object);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Counts the records in the `+0x40C` child list.
///
/// # Original
/// - Ghidra: `FUN_806c0ed0` at `0x806c0ed0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0ed0_FUN_806c0ed0.c`
///
/// # Arguments
/// * `actor` - object whose `+0x40C` word heads a `+0x08`-linked list.
///
/// # Returns
/// The number of nodes in the list.
///
/// # Side effects
/// None.
///
/// # Safety
/// Every list node must be readable up to `+0x0C`.
///
/// # Confidence
/// high - the two literal offsets and the loop are explicit.
pub unsafe fn count_ladder_nodes_806c0ed0(actor: usize) -> u32 {
    let mut count = 0u32;
    let mut node = DaLadder::at(actor).unk_40c() as usize;
    while node != 0 {
        count += 1;
        node = DaLadderNode::at(node).unk_8() as usize;
    }
    count
}

/// Fills the `+0x4E4..+0x524` halfword window with one value.
///
/// # Original
/// - Ghidra: `FUN_806c1020` at `0x806c1020` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c1020_FUN_806c1020.c`
///
/// # Arguments
/// * `actor` - object holding the 64-byte window.
/// * `value` - halfword written to every slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 32 halfwords from `+0x4E4` up to, but excluding, `+0x524`.
///
/// # Safety
/// `actor + 0x4E4..0x524` must be writable.
///
/// # Confidence
/// high - the loop bounds and the store are literal.
pub unsafe fn fill_ladder_window_806c1020(actor: usize, value: u16) {
    let mut cursor = actor + 0x4E4;
    while cursor < actor + DaLadder::OFFSET_UNK_524 {
        ActUnk806c0b70Cursor::at(cursor as usize).set_unk_0(value);
        cursor += 2;
    }
}

/// Releases the object's member and then the object itself when `size > 0`.
///
/// Installs vtable `0x807F7A80`, calls the base teardown `0x800D2400`, and
/// calls `0x802B9280` when `size > 0`. The second null test in the shipped
/// stream is a duplicate of the first.
///
/// # Original
/// - Ghidra: `FUN_806c0cd0` at `0x806C0CD0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0cd0_FUN_806c0cd0.c`
///
/// # Arguments
/// * `this` - object pointer; null is allowed.
/// * `size` - deleting-destructor flag; only `> 0` frees.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// The vtable store, one teardown call and optionally one free.
///
/// # Safety
/// `this` must be null or a live instance of the class whose vtable is
/// `0x807F7A80`.
///
/// # Confidence
/// medium - the guards, the vtable and both call targets are literal; the
/// teardown callee's contract is not described by this REL.
pub unsafe fn destruct_and_free_when_flagged_806c0cd0(this: usize, size: i32) -> usize {
    if this != 0 {
        ActUnk806c0c30::at(this).set_unk_0(crate::platform::rel(0x807F_7A80));
        // unknown: 0x800D2400 is the base teardown; r3 still holds `this`.
        abi_call1!(0x800D_2400, this);
        if size > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Applies the "small character" model setup to every player in the chain.
///
/// Walks the `+0x40C` chain (`+0x08` is the next node, `+0x04` the actor), reads
/// each actor's character byte from its model interface (vtable slot `+0x6C`),
/// and for the four smallest ids asks `0x8005F900` for the player object and
/// drives two of its model methods: slot `+0x400` with `f1 = f2 = 0.0` and the
/// word arguments `1, 2, 0`, then slot `+0x434` with `(0x1E, 0)`.
///
/// # Original
/// - Ghidra: `FUN_806c12f0` at `0x806C12F0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c12f0_FUN_806c12f0.c`
///
/// # Arguments
/// * `this` - object whose `+0x40C` word starts the player-node chain.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls per qualifying player; the chain itself is only read.
///
/// # Safety
/// Every node on `+0x40C` must be live, each `+0x04` word must hold an actor
/// with a model at `+0x60`, and `0x8005F900` must accept ids `0..3`.
///
/// # Confidence
/// medium - the loop, the character-id test and both vtable slots are literal,
/// and `f1`/`f2` are both the `0.0` at `0x807CAF68`; the meaning of the
/// `0x400`/`0x434` slots and of the `0x1E` word is `// unknown:`.
pub unsafe fn call_ladder_player_hooks_806c12f0(this: usize) {
    let mut node = DaLadder::at(this).unk_40c() as usize;
    while node != 0 {
        let actor = DaLadderNode::at(node).unk_4() as usize;
        let model = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
        let character =
            abi_call1!(ActUnk806c0b70Model::at(model).unk_6c() as usize, actor) as usize;
        let id = ActUnk806c0b70Character::at(character as usize).unk_0() as i8;
        if (id as u32) < 4 {
            let player = abi_call1!(0x8005_F900, id as u32) as usize;
            if player != 0 {
                let player_model = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
                let value = platform::read_f32(crate::platform::rel(0x807C_AF68));
                call_f32x2_u32x4(
                    ActUnk806c0b70PlayerModel::at(player_model).unk_400() as usize,
                    value,
                    value,
                    player as u32,
                    1u32,
                    2u32,
                    0u32,
                );
                abi_call3!(
                    ActUnk806c0b70PlayerModel::at(player_model).unk_434() as usize,
                    player as u32,
                    0x1Eu32,
                    0u32
                );
            }
        }
        node = DaLadderNode::at(node).unk_8() as usize;
    }
}

/// Appends one sample to a 32-entry ring and rebuilds a triangular-weight window.
///
/// The object keeps the last 32 samples of a signal as `s16` at `+0x4E4` with the
/// write cursor at `+0x527`, and a window of `cnt` `s16` results at `+0x4C4`.
/// Each call stores the new sample at the cursor, then rebuilds every window slot
/// `i` as `ring[(cursor - 2*i) & 31] * (cnt^2 - (cnt - i)^2) / cnt^2` (a linear
/// ramp in which the newest sample weighs 0 and the oldest almost 1), and finally
/// slew-limits the rebuilt window in place to `+-3072` per entry. The limiter is a
/// bottom-tested loop, so it always rewrites the first slot, even when `cnt == 0`.
///
/// # Original
/// - Ghidra: `FUN_806c1040` at `0x806C1040` (676 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c1040_FUN_806c1040.c`
///
/// # Arguments
/// * `this` - filter owner; window `+0x4C4`, ring `+0x4E4`, length `+0x526`,
///   cursor `+0x527`.
/// * `value` - new `s16` sample, stored verbatim (low 16 bits of `r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cursor byte, one ring slot, every window slot and then the window
/// again through the slew limiter.
///
/// # Safety
/// `this + 0x4C4..0x523` must be a live filter block and `+0x526` a length that
/// keeps the window inside it.
///
/// # Confidence
/// high - the cursor mask, the signed `divw` weight formula, the `& 0x1F` ring
/// stride, the `+-0xC00` limiter and the post-tested loop are all literal.
pub unsafe fn append_ring_sample_806c1040(this: usize, value: i16) {
    let n = DaLadder::at(this).unk_527().wrapping_add(1) & 0x1F;
    DaLadder::at(this).set_unk_527(n);
    crate::game::layouts::DaLadder::at(this).set_arr_4e4(n as usize, value as u16);

    let cnt = DaLadder::at(this).unk_526();
    let den = cnt as i32 * cnt as i32;
    if cnt != 0 {
        let mut i: i32 = 0;
        while i < cnt as i32 {
            // observed: `r8` walks the ring by two and is masked with `& 0x1F`
            // after every step, so the index is `(n - 2*i) & 31`.
            let idx = ((n as i32) - 2 * i) & 0x1F;
            let d = cnt as i32 - i;
            let sample = platform::read_u16(this + DaLadder::OFFSET_UNK_4E4 + idx as usize * 2) as i16 as i32;
            let out = sample * (den - d * d) / den;
            platform::write_u16(this + DaLadder::OFFSET_UNK_4C4 + i as usize * 2, out as i16 as u16);
            i += 1;
        }
    }

    let mut p = this + DaLadder::OFFSET_UNK_4C4;
    let end = p + cnt as usize * 2;
    let mut prev: i32 = 0;
    loop {
        let cur = ActUnk806c0b70P::at(p).unk_0() as i16 as i32;
        let d = (cur - prev) as i16 as i32;
        let v = if d > 0xC00 {
            prev + 0xC00
        } else if d < -0xC00 {
            prev - 0xC00
        } else {
            cur
        };
        ActUnk806c0b70P::at(p).set_unk_0(v as i16 as u16);
        prev = v;
        p += 2;
        if p >= end {
            break;
        }
    }
}

/// Builds the model, the animation bindings and the collision adapter of a
/// variant actor.
///
/// # Original
/// - Ghidra: `FUN_806c13b0` at `0x806C13B0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c13b0_FUN_806c13b0.c`
///
/// # Arguments
/// * `this` - actor; the low two bits of `+0x04` select the variant, clamped
///   to `2`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`load_ladder_model_806c0e10`], `0x806C0F00`, [`fill_ladder_window_806c1020`], writes the float block
/// `+0x318..+0x324`, the variant byte at `+0x526`, calls `0x800D2610` with nine
/// arguments and binds `+0x3BC` to `+0x394` through `0x8016A000`.
///
/// # Safety
/// `this` must be a live actor with the render/collision sub-objects at
/// `+0x394`, `+0x3FC`, `+0x43C` and `+0x4C4` initialised.
///
/// # Confidence
/// high - the variant clamp, every float seed
/// (`0x807CAF74` = 512.0, `0x807CAF8C` = 256.0, `0x807CAF68` = 0.0,
/// `0x807CAF88` = -128.0), the `+0x526` byte table `0x807CAF80 = [8,12,16,0]`
/// and all nine argument registers of `0x800D2610` were re-read from the raw
/// words.
pub unsafe fn build_ladder_variant_806c13b0(this: usize) -> u32 {
    let mut variant = FBase::at(this).params() & 3;
    if variant > 2 {
        variant = 2;
    }

    crate::platform::in_frame(crate::platform::rel(0x806C_0E10u32), || load_ladder_model_806c0e10(this, variant));

    let one = platform::read_f32(crate::platform::rel(0x807C_AF84)); // 1.0
    DBaseActor::at(this).scale().set_x(one);
    DBaseActor::at(this).scale().set_y(one);
    DBaseActor::at(this).scale().set_z(one);

    abi_call1!(crate::platform::rel(0x806C_0F00), this);
    fill_ladder_window_806c1020(this, DBaseActor::at(this).angle().z() as u16);

    // observed: 0x807CAF80 holds [8, 12, 16, 0]; only the clamped variants
    // 0..2 are reachable.
    let panes = [8u8, 12, 16, 0];
    let pane = panes[variant as usize];

    DActor::at(this).visible_size().set_x(platform::read_f32(crate::platform::rel(0x807C_AF74))); // 512.0
    DActor::at(this).visible_size().set_y(platform::read_f32(crate::platform::rel(0x807C_AF8C))); // 256.0
    DActor::at(this).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_AF68))); // 0.0
    DActor::at(this).visible_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_AF88))); // -128.0
    DaLadder::at(this).set_unk_526(pane);

    // observed: r3..r10 hold the eight integer arguments and the ninth, a
    // constant zero, is the single stack argument at 0x8(r1).
    call_u32x9(
        0x800D_2610,
        (this + 0x3FC) as u32,
        this as u32,
        pane as u32,
        (this + 0x43C) as u32,
        crate::platform::rel(0x807C_AEC8), // "A"
        (this + 0x4C4) as u32,
        2,
        1,
        0,
    );

    abi_call2!(0x8016_A000, this + 0x3BC, this + 0x394);
    1
}

/// Advances the two-phase tilt halfwords from the shared scale record.
///
/// Looks up list `0x79` and takes `+0x394` as the scale (0.0 when absent).
/// `+0x524` accumulates `8192 * scale` with a `1024` rounding bias, and
/// `+0x104` becomes `16384 * scale + (4096 * scale +/- 512) *
/// sin(trunc(step) * 1/256)`.
///
/// # Original
/// - Ghidra: `FUN_806c0f00` at `0x806c0f00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c0f00_FUN_806c0f00.c`
///
/// # Arguments
/// * `this` - actor; tilt accumulators `+0x524`, output `+0x104`.
///
/// # Returns
/// The scale in `f1` (`0.0` when the list entry is missing).
///
/// # Side effects
/// One `0x80162D50` lookup, one `0x80237BD0` call, two halfword writes.
///
/// # Safety
/// `this` must be live through `+0x524`.
///
/// # Confidence
/// high - the constants at `0x807CAEC0` were re-read (`0xA8` = 0.0, `0xAC` =
/// 8192.0, `0xB0` = 4096.0, `0xB4` = 512.0, `0xB8` = 0.00390625, `0xBC` =
/// 16384.0), the `fctiwz`/`extsh` bias is `+0x400` when the biased halfword is
/// non-negative and `-0x400` otherwise, and the `psq_l ...,1,3` reads the
/// stored halfword as `u16 as f32`. Ghidra labels the return `double` only
/// because of the save pair; `fmr f1,f31` at `0x806C0FCC` returns the scale.
pub unsafe fn advance_ladder_tilt_806c0f00(this: usize) -> f32 {
    let mut scale = platform::read_f32(crate::platform::rel(0x807C_AF68));
    let entry = abi_call2!(0x8016_2D50, 0x79, 0);
    if entry != 0 {
        scale = DaLadderEntry::at(entry as usize).unk_394();
    }

    let step = crate::rel_fill::fctiwz(platform::read_f32(crate::platform::rel(0x807C_AF6C)) * scale) as i32;
    let mut biased = step.wrapping_add(0x400);
    if (step as i16) < 0 {
        biased = step.wrapping_sub(0x400);
    }
    let phase = (DaLadder::at(this).unk_524() as i32).wrapping_add(biased as i16 as i32);
    DaLadder::at(this).set_unk_524((phase as u16) as i16);

    let mut swing = platform::read_f32(crate::platform::rel(0x807C_AF70)) * scale;
    let bias = platform::read_f32(crate::platform::rel(0x807C_AF74));
    if swing < platform::read_f32(crate::platform::rel(0x807C_AF68)) {
        swing -= bias;
    } else {
        swing += bias;
    }

    let sine = f32_of_f32(
        0x8023_7BD0,
        (phase as u16) as f32 * platform::read_f32(crate::platform::rel(0x807C_AF78)),
    );
    let value = platform::read_f32(crate::platform::rel(0x807C_AF7C)) * scale + swing * sine;
    DBaseActor::at(this).angle().set_z((value as i32 as u16) as i16);

    scale
}
