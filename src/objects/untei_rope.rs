//! `daUnteiRope_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80745a80Point};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaUnteiRope, FBase};
use crate::game::layouts::{DaUnteiRopePoint};


/// Allocates `0x640` bytes and constructs the `untei_rope` actor whose
/// vtable is `0x80810AFC`.
///
/// # Original
/// `FUN_80745A80`, `0x80745A80`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/80745a80_FUN_80745a80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0` and
/// `0x802DC9A0` twice; writes `+0x60`, `+0x394`, `+0x3B0`, `+0x3B4`,
/// `+0x3F4` and `+0x474`.
///
/// # Safety
/// The allocator, base/NW4R constructors and callback-table builder must be
/// initialised.
///
/// # Confidence
/// high - allocation and every store are explicit; the class name is
/// `// inferred:` from the adjacent `untei_rope` loader.
pub unsafe fn class_init_80745a80() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x640) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_0AFC));
        abi_call1!(0x8006_9020, object + 0x394);
        DaUnteiRope::at(object).set_unk_3b0(0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
        // unknown: 0x802DC9A0 builds callback tables (stride 0x40 / 0xE4).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x474,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            2
        );
    }
    object
}

/// Loads the `untei_rope` BRRES and its two `tomegu` pane bindings.
///
/// # Original
/// `FUN_80745B30`, `0x80745B30`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80745b30_FUN_80745b30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_untei_rope_80810adc` from `s_g3d_untei_rope_brres_80810ac4`,
/// binds the main model at `+0x3B4`, then binds
/// `s_untei_rope_tomegu_80810ae8` at `+0x3F4` and `+0x434` (the loop stops
/// before `+0x474`).
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings and the two-step loop bound `+0x474` are explicit.
pub unsafe fn load_untei_rope_80745b30(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_0ADCu32),
        crate::platform::rel(0x8081_0AC4u32)
    );
    DaUnteiRope::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaUnteiRope::OFFSET_UNK_3B0, crate::platform::rel(0x8081_0ADCu32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);

    // observed: the C uses a do/while loop from +0x3F4 up to +0x474.
    let mut cursor = actor + 0x3F4;
    loop {
        let pane = abi_call2!(0x8023_9E30, actor + DaUnteiRope::OFFSET_UNK_3B0, crate::platform::rel(0x8081_0AE8u32));
        let mut pane_binding = crate::platform::GuestLocal::new( [pane]);
        abi_call6!(
            0x8016_9D90,
            cursor,
            pane_binding.as_mut_ptr() as u32,
            actor + 0x394,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, cursor);
        cursor += 0x40;
        if cursor >= actor + 0x474 {
            break;
        }
    }
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Resets every `0xE4`-byte sub-object of the rail-placement actor.
///
/// Walks `0x80746100 + 0x474` up to `+0x63C` in `0xE4` steps and calls
/// `0x8007F950` on each slot.
///
/// # Original
/// - Ghidra: `FUN_80746100` at `0x80746100` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746100_FUN_80746100.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; slots at `+0x474..+0x63C`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls `0x8007F950` once per slot; its role is `// unknown:`.
///
/// # Safety
/// `actor` must be live and every slot initialised.
///
/// # Confidence
/// medium - the range and stride are literal; the reset helper is identified
/// only by address.
pub unsafe fn reset_rope_subobjects_80746100(actor: usize) -> u32 {
    let mut slot = actor + 0x474;
    loop {
        abi_call1!(0x8007_F950, slot);
        slot += 0xE4;
        if slot >= actor + 0x63C {
            break;
        }
    }
    1
}

/// Creates the `untei_rope` rope/lattice lift.
///
/// Resets the actor bands, runs the address-only BRRES/element loader
/// `0x80745B30` and the rope-curve builder `0x80745C40`, builds the two `0xE4`
/// scroll layers (a fixed `16x16` quad and a quad shifted by `16` per segment),
/// hands the segment count to `0x80745D10`, and positions the three `d3d`
/// elements at `+0x3B4`, `+0x3F4` and `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_80745dc0` at `0x80745DC0` (568 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745dc0_FUN_80745dc0.c`
///
/// # Arguments
/// * `actor` - the rope actor; flags `+0x004`, position `+0x0AC`, scale
///   `+0x0DC`, tilt `+0x318..+0x324`, matrix scratch `+0x7C`, elements
///   `+0x3B4`/`+0x3F4`/`+0x434`, layers `+0x474`/`+0x558`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Builds and links both scroll layers, configures the rope and writes the three
/// element transforms.
///
/// # Safety
/// `actor` must be a fresh actor; both layers must be writable records and all
/// three elements must have a live `+4` handle.
///
/// # Confidence
/// high - every constant, both rectangles, all three element transforms and the
/// layer linkage are literal; the three address-only siblings fix their own
/// argument shape at this call site.
pub unsafe fn create_untei_rope_80745dc0(actor: usize) -> u32 {
    // observed: 400.0f is `0x807CE37C`, 1.0f `0x807CE380`, 520.0f
    // `0x807CE384`, 0.0f `0x807CE388`, 1056.0f `0x807CE38C`, 16.0f
    // `0x807CE378`.
    let flags = FBase::at(actor).params();
    let segments = (flags & 0x3F) + 1;
    let n = segments as f32;

    DBaseActor::at(actor).pos().set_z(400.0);
    DBaseActor::at(actor).scale().set_x(1.0);
    DBaseActor::at(actor).scale().set_y(1.0);
    DBaseActor::at(actor).scale().set_z(1.0);
    DActor::at(actor).visible_offset().set_x(520.0);
    DActor::at(actor).visible_offset().set_y(0.0);
    DActor::at(actor).visible_size().set_x(1056.0);
    DActor::at(actor).visible_size().set_y(16.0);

    // unknown: 0x80745B30 opens `g3d/untei_rope.brres` into `+0x3B0` and binds
    // the three `untei_rope*` elements.
    abi_call1!(crate::platform::rel(0x8074_5B30), actor);

    // unknown: 0x80745C40 builds the rope curve through `+0x3B8` from the
    // three-word `{segments, 1, 1}` argument.
    let mut curve = crate::platform::GuestLocal::new( [n, 1.0, 1.0]);
    abi_call2!(crate::platform::rel(0x8074_5C40), actor, curve.as_mut_ptr() as u32);

    // observed: -8.0f is `0x807CE390`, 8.0f `0x807CE394`, 24.0f `0x807CE398`.
    call_f32x4_u32x8(
        0x8007_FA40,
        -8.0,
        8.0,
        8.0,
        -8.0,
        (actor + 0x474) as u32,
        actor as u32,
        0,
        0,
        0,
        3,
        0,
        0,
    );
    abi_call1!(0x8007_F900, actor + 0x474);

    let shift = 16.0 * n;
    call_f32x4_u32x8(
        0x8007_FA40,
        8.0 + shift,
        8.0,
        24.0 + shift,
        -8.0,
        (actor + 0x558) as u32,
        actor as u32,
        0,
        0,
        0,
        3,
        0,
        0,
    );
    abi_call1!(0x8007_F900, actor + 0x558);

    // unknown: 0x80745D10 walks `count` segments at a `16.0` step and emits the
    // rope's `0x80077860` quads.
    abi_call2!(crate::platform::rel(0x8074_5D10), actor, segments);

    // element 1: x + 8n + 8, scale (n, 1, 1).
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x() + 8.0 * n + 8.0,
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3B4, actor + DBaseActor::OFFSET_MATRIX);
    let mut scale1 = crate::platform::GuestLocal::new( [n, 1.0, 1.0]);
    abi_call2!(0x8016_A150, actor + 0x3B4, scale1.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, actor + 0x3B4, 0);

    // element 2: the actor position, scale `+0xDC`.
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F4, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F4, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F4, 0);

    // element 3: x + 16n + 16, scale `+0xDC`.
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x() + 16.0 * n + 16.0,
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x434, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x434, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x434, 0);

    1
}

/// Emits `count` ground markers spaced 16 units along the x axis.
///
/// Reads the y coordinate at `+0xB0`, starts at `+0xAC` plus the step
/// `0x807CE378` (16.0) and calls `0x80077860` once per step with the truncated
/// low halfwords of the running x and of `-y`, id `0x93`.
///
/// # Original
/// - Ghidra: `FUN_80745d10` at `0x80745D10` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745d10_FUN_80745d10.c`
///
/// # Arguments
/// * `this` - source actor; only `+0xAC` and `+0xB0` are read.
/// * `count` - number of markers (the loop's `param_2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80077860` `count` times with the global object at `0x80429DD0`.
///
/// # Safety
/// The global at `0x80429DD0` must be a live emitter for the whole loop.
///
/// # Confidence
/// high - the `fctiwz` truncations, the `& 0xffff` masks and the `fadds` step
/// are read directly from the words; the decompiler's `ldexpf`/GQR noise is
/// compiler bookkeeping and is not semantic. A non-positive `count` would spin
/// in the original `do/while`; it is modelled as an empty range here.
pub unsafe fn emit_ground_markers_80745d10(this: usize, count: i32) {
    let y = DBaseActor::at(this).pos().y();
    let step = platform::read_f32(crate::platform::rel(0x807C_E378));
    let mut x = step + DBaseActor::at(this).pos().x();
    let y_word = ((-y) as i32) as u32 & 0xFFFF;
    let emitter = platform::read_u32(0x8042_9DD0);

    for _ in 0..count {
        // observed: both halves of the marker id are fctiwz results masked to
        // 16 bits; the y half is computed once, before the loop.
        abi_call5!(
            0x8007_7860,
            emitter,
            ((x as i32) as u32) & 0xFFFF,
            y_word,
            0u32,
            0x93u32
        );
        x += step;
    }
}

/// Applies a point to the `+0x3B8` interface after filtering it by type.
///
/// Reads the interface at `+0x3B8`; if it is non-zero and its virtual slot
/// `+0x8` accepts the tag `0x802F8FF0`, the interface is kept, otherwise it is
/// replaced by null. A `0x8025C660` scratch handle then produces an offset with
/// `0x8025C470`, the point is turned into a matrix by `0x801C0C60` and handed
/// to `0x8023CFA0`.
///
/// # Original
/// - Ghidra: `FUN_80745c40` at `0x80745C40` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745c40_FUN_80745c40.c`
///
/// # Arguments
/// * `this` - actor whose `+0x3B8` word holds the render/query interface.
/// * `point` - three `f32` values (x, y, z) for the `0x801C0C60` matrix.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a `0x44`-byte scratch handle and a `48`-byte matrix and applies them
/// through the interface.
///
/// # Safety
/// `this + 0x3B8` must be null or a live interface; `point` must have three
/// readable floats.
///
/// # Confidence
/// high - the byte-identical translated neighbour is
/// [`rebuild_lift_huriko_attachment_806caad0`] (`0x8025C660`/`0x8025C470`/`0x801C0C60`/`0x8023CFA0` with
/// the `0x802F8FF0` tag); the only differences are the `+0x3B8` source and the
/// `point` argument list.
pub unsafe fn apply_rope_point_80745c40(this: usize, point: *const f32) {
    let mut type_word = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0);
    let mut object = DaUnteiRope::at(this).unk_3b8() as usize;
    let accepted =
        object != 0 && vmethod1(object, 0x08, (type_word.as_mut_ptr() as *mut u32) as u32) != 0;
    if !accepted {
        object = 0;
    }

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 17]); // observed: 0x44-byte stack handle
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]); // observed: 48-byte transform

    abi_call3!(0x8025_C660, scratch.as_mut_ptr() as u32, object, 0);
    let mut offset = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, scratch.as_mut_ptr() as u32, 0));
    call_f32x3_u32(
        0x801C_0C60,
        ActUnk80745a80Point::at(point as usize).unk_0(),
        DaUnteiRopePoint::at(point as usize).unk_4(),
        DaUnteiRopePoint::at(point as usize).unk_8(),
        matrix.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (offset.as_mut_ptr() as *mut u32) as u32,
        0,
        matrix.as_mut_ptr() as u32
    );
}
