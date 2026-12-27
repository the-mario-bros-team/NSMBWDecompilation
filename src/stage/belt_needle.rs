//! `daBeltNeedle_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaBeltNeedle, MVec2, SBeltNeedleRecordS};
use crate::game::bases::*;


/// Advances the path index and snaps the actor onto the path vertices.
///
/// Adds the per-layer delta `0x807C86E8[layer]` to `+0x3FC`, wraps it, copies
/// the vertex's two floats into `+0xAC`/`+0xB0`, then measures the tangent by
/// wrapping one step ahead and one step back (`0x807C86F0[+0x400]`) and feeding
/// the (dy, dx) pair to the `atan2` helper `0x801611C0`, whose halfword lands in
/// the facing angle `+0x104`.
///
/// # Original
/// - Ghidra: `FUN_8064e1d0` at `0x8064E1D0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064e1d0_FUN_8064e1d0.c`
///
/// # Arguments
/// * `this` - path actor; layer `+0x348`, index `+0x3FC`, side `+0x400`,
///   vertex array `+0x410`, span `+0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, the position lanes `+0xAC`/`+0xB0` and the angle `+0x104`.
///
/// # Safety
/// `this` must be live and the vertex array at `+0x410` must hold at least
/// `+0x40C` eight-byte vertices.
///
/// # Confidence
/// high - the two `0x807C86E8`/`0x807C86F0` tables, both [`belt_needle_wrap_index`] calls
/// and the `fsubs`/`0x801611C0` order are literal. The export drops the float
/// arguments; the raw `fsubs f1,f0,f3` / `fsubs f2,f2,f4` pass (dy, dx), and
/// the six stack floats it spills are never read.
pub unsafe fn da_belt_needle_execute_state_move_attach(this: usize) {
    let belt_needle = DaBeltNeedle::at(this);
    let base_actor = DBaseActor::at(this);
    let layer = DActor::at(this).facing() as usize;
    let index = belt_needle.unk_3fc() + crate::game::layouts::RecDaBeltNeedleExecuteStateMoveAttachBlock::at(crate::platform::rel(0x807C_86E8)).unk_0(layer);
    let index = belt_needle_wrap_index(this, index);
    belt_needle.set_unk_3fc(index);

    let array = belt_needle.unk_410() as usize;
    let current = array + index as usize * 8;
    base_actor.pos().set_x(MVec2::at(current).x());
    let step = crate::game::layouts::RecDaBeltNeedleExecuteStateMoveAttachBlock::at(crate::platform::rel(0x807C_86F0)).unk_0(belt_needle.unk_400() as usize);
    base_actor.pos().set_y(MVec2::at(current as usize).y());

    let next = belt_needle_wrap_index(this, index + step) as usize;
    let previous = belt_needle_wrap_index(this, index - step) as usize;
    let ahead = array + next * 8;
    let behind = array + previous * 8;
    let dy = MVec2::at(ahead as usize).y() - MVec2::at(behind as usize).y();
    let dx = MVec2::at(ahead).x() - MVec2::at(behind).x();
    crate::game::layouts::RecDaBeltNeedleExecuteStateMoveAttachThis::at(this as usize).set_angle( call_f32x2(0x8016_11C0, dy, dx) as u16);
}


/// Loads the `lift_zen` BRRES and binds its single model pane.
///
/// # Original
/// `FUN_8064D790`, `0x8064D790`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064d790_FUN_8064d790.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_zen_807e46b8` from `s_g3d_lift_zen_brres_807e46a4`, binds
/// `s_lift_togeU_807e46c4` at `+0x3F0`, and writes the model at `+0x3EC`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn belt_needle_load_lift_zen_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBeltNeedle::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_46B8u32),
        crate::platform::rel(0x807E_46A4u32)
    );
    DaBeltNeedle::at(actor).set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaBeltNeedle::OFFSET_UNK_3EC, crate::platform::rel(0x807E_46C4u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_A3A0,
        actor + DaBeltNeedle::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        actor + DaBeltNeedle::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaBeltNeedle::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaBeltNeedle::OFFSET_UNK_3D0);
}

// ---------------------------------------------------------------------------
// Small screen utilities (0x8064E180..0x8064E7D0)
// ---------------------------------------------------------------------------

/// Wraps an index into the `+0x40C` span.
///
/// # Original
/// - Ghidra: `FUN_8064e180` at `0x8064E180` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e180_FUN_8064e180.c`
///
/// # Arguments
/// * `this` - object holding the span at `+0x40C`.
/// * `index` - index to wrap, possibly negative.
///
/// # Returns
/// `index` moved into `0..span` by one addition or one subtraction.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x40C` must be readable and the span non-zero.
///
/// # Confidence
/// high - both branches are literal; only an index below `-span` would need a
/// second wrap, and the export only ever applies one.
pub unsafe fn belt_needle_wrap_index(this: usize, index: i32) -> i32 {
    let span = DaBeltNeedle::at(this).unk_40c();
    if index < span {
        if index < 0 {
            index + span
        } else {
            index
        }
    } else {
        index - span
    }
}

/// Allocates and constructs the `0x418`-byte actor with the `0x807E46D0` class.
///
/// # Original
/// - Ghidra: `FUN_8064d5e0` at `0x8064D5E0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d5e0_FUN_8064d5e0.c`
///
/// # Arguments
/// None; the body is an allocation wrapper.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Installs the class vtable at `+0x60` (`0x807E46D0`), constructs the `+0x3D0`
/// sub-object through `0x80069020` and the `+0x3F0` one through `0x8016A2F0`,
/// and clears `+0x3EC`/`+0x410`.
///
/// # Safety
/// Must run on the target allocator (`0x801628C0`).
///
/// # Confidence
/// high - the allocation size, the vtable word, both constructors and the two
/// cleared words are explicit; the class identity stays `// unknown:`.
pub unsafe fn da_belt_needle_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x418u32) as usize;
    if object != 0 {
        // observed: the base initialiser takes the object in r3, which Ghidra
        // prints as absent.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x807E_46D0));
        abi_call1!(0x8006_9020, object + DaBeltNeedle::OFFSET_UNK_3D0);
        DaBeltNeedle::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_A2F0, object + DaBeltNeedle::OFFSET_UNK_3F0);
        DaBeltNeedle::at(object as usize).set_unk_410(0);
    }
    object
}

/// Recomputes the grid extents of a cursor record.
///
/// The record carries two float ranges (`+0x08..+0x10` and `+0x0C..+0x14`) and
/// a step selector at `+0x04`. Each extent is
/// `trunc(|high - low| / step) - 1` with the step read from the float table at
/// `0x807C8678`; the third word is twice the sum of the two counts.
///
/// # Original
/// - Ghidra: `FUN_8064de60` at `0x8064DE60` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064de60_FUN_8064de60.c`
///
/// # Arguments
/// * `this` - the owner whose `+0x404`/`+0x408`/`+0x40C` words receive the two
///   counts and their doubled sum.
/// * `record` - the cursor record; selector `+0x04`, x `+0x08`/`+0x10`,
///   y `+0x0C`/`+0x14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three words `+0x404..+0x40C`.
///
/// # Safety
/// `record + 4` must be a valid table selector into `0x807C8678`; `this + 0x404`
/// must be writable.
///
/// # Confidence
/// high - both `fabs`/divide/truncate sequences and the doubled sum are literal.
pub unsafe fn belt_needle_recompute_grid_extents(this: usize, record: usize) {
    let s_belt_needle_record_s = SBeltNeedleRecordS::at(record);
    let belt_needle = DaBeltNeedle::at(this);
    let index = crate::game::layouts::RecBeltNeedleRecomputeGridExtentsRecord::at(record as usize).index();
    // observed: `0x807C8678` is `{0.5f, 1.0f}`; the binary does no range check.
    let table = crate::platform::rel(0x807C_8678u32).wrapping_add((index as u32).wrapping_mul(4)) as usize;
    let step = platform::read_f32(table);

    let horizontal =
        (s_belt_needle_record_s.point_b_x() - s_belt_needle_record_s.point_a_x()).abs() / step;
    let vertical =
        (s_belt_needle_record_s.point_b_y() - s_belt_needle_record_s.point_a_y()).abs() / step;
    let columns = (crate::rel_fill::fctiwz(horizontal) as i32).wrapping_sub(1);
    let rows = (crate::rel_fill::fctiwz(vertical) as i32).wrapping_sub(1);

    belt_needle.set_unk_404(columns);
    belt_needle.set_unk_408(rows);
    belt_needle.set_unk_40c(columns.wrapping_add(rows).wrapping_mul(2));
}

/// Destroys a resource owner, then releases it when the count is positive.
///
/// Same 22-instruction shape as [`b_gpolygon_destroy_owner`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8064e470` at `0x8064E470` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e470_FUN_8064e470.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn belt_needle_destroy_owner(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Builds the closed outline of the cursor grid into a freshly allocated array.
///
/// The grid extents written by [`belt_needle_recompute_grid_extents`] (`+0x404` columns, `+0x408`
/// rows, `+0x40C` their doubled sum) are used to emit that many two-float
/// corner points: the bottom edge left to right, the right edge top to bottom,
/// the top edge right to left and the left edge bottom to top, each stepped by
/// the `0x807C8678` table entry selected by the record's `+0x04` word.
///
/// # Original
/// - Ghidra: `FUN_8064def0` at `0x8064DEF0` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064def0_FUN_8064def0.c`
///
/// # Arguments
/// * `this` - owner of the three count words `+0x404..+0x40C` and the array
///   holder `+0x410`.
/// * `record` - cursor record; step selector `+0x04`, x `+0x08`/`+0x10`,
///   y `+0x0C`/`+0x14`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `count * 8 + 0x10` bytes with `0x802B9250`, initialises the array
/// through `0x802DC7E0` (stride `8`, constructor `0x8064D780`, destructor
/// `0x80601D10`), stores it at `+0x410` and fills all `count` points.
///
/// # Safety
/// `record + 4` must select a valid `0x807C8678` entry and the heap allocator
/// must be available.
///
/// # Confidence
/// high - the allocation size, both callbacks, the stride and the four edge
/// loops are literal; `0x807C86A8` is `0.0f` and `0x807C8678` is
/// `{0.5f, 1.0f}`, the same table [`belt_needle_recompute_grid_extents`] already reads.
pub unsafe fn belt_needle_build_grid_outline(this: usize, record: usize) {
    let s_belt_needle_record_s = SBeltNeedleRecordS::at(record);
    let belt_needle = DaBeltNeedle::at(this);
    let count = belt_needle.unk_40c();
    // unknown: 0x802B9250 is the shared heap allocator (size in r3).
    let storage = abi_call1!(0x802B_9250, (count * 8 + 0x10) as u32);
    // unknown: 0x802DC7E0 constructs an array in place and returns its start.
    let array = abi_call5!(
        0x802D_C7E0,
        storage,
        crate::platform::rel(0x8064_D780u32),
        crate::platform::rel(0x8060_1D10u32),
        8,
        count as u32
    );
    belt_needle.set_unk_410(array);

    let step = platform::read_f32(
        crate::platform::rel(0x807C_8678u32).wrapping_add((crate::game::layouts::RecBeltNeedleBuildGridOutlineRecord::at(record as usize).index() as u32).wrapping_mul(4)) as usize,
    );
    let zero = platform::read_f32(crate::platform::rel(0x807C_86A8)); // observed: 0.0f
    let columns = belt_needle.unk_404();
    let rows = belt_needle.unk_408();
    let mut cursor = array as usize;

    // observed: bottom edge, x rising, y fixed at the low edge.
    let mut offset = zero;
    for _ in 0..columns {
        MVec2::at(cursor).set_x(s_belt_needle_record_s.point_a_x() + offset);
        MVec2::at(cursor as usize).set_y(s_belt_needle_record_s.point_a_y());
        cursor += 8;
        offset += step;
    }

    // observed: right edge, x fixed at the high edge, y falling.
    offset = zero;
    for _ in 0..rows {
        MVec2::at(cursor).set_x(s_belt_needle_record_s.point_b_x());
        MVec2::at(cursor as usize).set_y(s_belt_needle_record_s.point_a_y() - offset);
        cursor += 8;
        offset += step;
    }

    // observed: top edge, x falling, y fixed at the high edge.
    offset = zero;
    for _ in 0..columns {
        MVec2::at(cursor).set_x(s_belt_needle_record_s.point_b_x() - offset);
        MVec2::at(cursor as usize).set_y(s_belt_needle_record_s.point_b_y());
        cursor += 8;
        offset += step;
    }

    // observed: left edge, x fixed at the low edge, y rising.
    offset = zero;
    for _ in 0..rows {
        MVec2::at(cursor).set_x(s_belt_needle_record_s.point_a_x());
        MVec2::at(cursor as usize).set_y(s_belt_needle_record_s.point_b_y() + offset);
        cursor += 8;
        offset += step;
    }
}

/// Finds the quantised 16-unit endpoints of a surface span through two probes.
///
/// Starting from `source[0]` it steps by `-16.0` and probes
/// `0x80070BF0(x, source[1], byte[+0x38F])` until the answer's type
/// (`>> 16 & 0xFF`) is neither `4` nor `5`. It then writes
/// `out_a = [snap(16.0 + x), snap(source[1])]`, where `snap(v)` is
/// `16.0 * ((v * 0.0625) as i32 as f32)`. A second scan steps `source[0]` by
/// `+16.0` the same way and writes `out_b = [snap(x2), out_a[1] - 14.0]`.
///
/// # Original
/// - Ghidra: `FUN_8064dcc0` at `0x8064_DCC0` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064dcc0_FUN_8064dcc0.c`
///
/// # Arguments
/// * `this` - probe source; collision layer byte at `+0x38F`.
/// * `out_a` - two writable `f32` words (down-scan endpoint, snapped Y).
/// * `out_b` - two writable `f32` words (up-scan endpoint, Y minus `14.0`).
/// * `source` - two readable `f32` words (`x`, `y`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80070BF0` once per scanned cell and writes four floats.
///
/// # Safety
/// `this`, `source`, `out_a` and `out_b` must be valid; the probe must be
/// initialised.
///
/// # Confidence
/// medium - the two scans, the `0x43300000`/`xoris 0x8000` integer-to-double
/// idiom (constant `0x807C86E0 = 2^52 + 2^31`, so the result is the signed
/// truncation `v as i32 as f32`), the step `0x807C86D0 = 16.0`, the scale
/// `0x807C86D4 = 0.0625` and the offset `0x807C86D8 = 14.0` all decode
/// literally from `0x8064DCC0..0x8064DE54`. The `psq_l`/`ldexpf` guard noise in
/// the export is the GQR0 prologue.
pub unsafe fn belt_needle_find_surface_span_endpoints(this: usize, out_a: usize, out_b: usize, source: usize) {
    let m_vec2 = MVec2::at(source);
    let step = platform::read_f32(crate::platform::rel(0x807C_86D0)); // 16.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_86D4)); // 0.0625
    let offset = platform::read_f32(crate::platform::rel(0x807C_86D8)); // 14.0
    let y = MVec2::at(source).y();

    let mut x = m_vec2.x();
    loop {
        x -= step;
        let kind = (call_f32x2_u32(0x8007_0BF0, x, y, DActor::at(this).layer() as u32) >> 16) & 0xFF;
        if kind != 4 && kind != 5 {
            break;
        }
    }
    let snap = |value: f32| step * (crate::rel_fill::fctiwz(value * scale) as i32 as f32);
    let near_x = snap(step + x);
    let near_y = snap(y);

    let mut x2 = m_vec2.x();
    let y = m_vec2.y();
    MVec2::at(out_a).set_y(near_y);
    MVec2::at(out_a).set_x(near_x);
    loop {
        x2 += step;
        let kind = (call_f32x2_u32(0x8007_0BF0, x2, y, DActor::at(this).layer() as u32) >> 16) & 0xFF;
        if kind != 4 && kind != 5 {
            break;
        }
    }

    MVec2::at(out_b).set_x(snap(x2));
    MVec2::at(out_b).set_y(MVec2::at(out_a).y() - offset);
}

/// Probes the four cardinal offsets around `+0xAC` and, on a `kind` 4/5 hit,
/// fills `out` and runs the floor scan through [`belt_needle_find_surface_span_endpoints`].
///
/// # Original
/// - Ghidra: `FUN_8064db70` at `0x8064DB70` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064db70_FUN_8064db70.c`
///
/// # Arguments
/// * `this` - probe actor; position `+0xAC`, collision-layer byte `+0x38F`.
/// * `out` - writable record: two `u32` words at `+0x0`/`+0x4`, then two
///   two-float endpoints at `+0x8` and `+0x10` for [`belt_needle_find_surface_span_endpoints`].
///
/// # Returns
/// The index (`0..4`) of the first direction whose terrain query reports kind
/// `4` or `5`, otherwise `-1`.
///
/// # Side effects
/// On first use seeds the global direction table at `0x8082_81C8` with
/// `(0,-12) (0,12) (-12,0) (12,0)` and sets `0x8082_81C0 = 1`. Each iteration
/// calls `0x80070BF0(x, y, layer)`; a hit copies two pool words into `out`,
/// writes the probe point and calls [`belt_needle_find_surface_span_endpoints`], which writes four floats.
///
/// # Safety
/// `this` must be live and `out` must have at least `0x18` writable bytes.
///
/// # Confidence
/// high - the lazy-init flag, the table values (`0x807C86A8 = 0.0`,
/// `0x807C86C8 = -12.0`, `0x807C86CC = 12.0`), the `(kind >> 16) & 0xFF` test
/// against `4`/`5`, and the `rlwinm` indices `(kind & 2) * 2` into
/// `0x807C86B8` and `(kind & 1) * 4` into `0x807C86C0` are literal, as is the
/// four-iteration bound. The `extsb.`-then-`bne` entry test is a byte-zero
/// check, not a signed test.
pub unsafe fn belt_needle_probe_cardinal_offsets(this: usize, out: usize) -> i32 {
    let base_actor = DBaseActor::at(this);
    if platform::read_u8(crate::platform::rel(0x8082_81C0)) == 0 {
        platform::write_f32(crate::platform::rel(0x8082_81C8), platform::read_f32(crate::platform::rel(0x807C_86A8)));
        platform::write_f32(crate::platform::rel(0x8082_81CC), platform::read_f32(crate::platform::rel(0x807C_86C8)));
        platform::write_f32(crate::platform::rel(0x8082_81D0), platform::read_f32(crate::platform::rel(0x807C_86A8)));
        platform::write_f32(crate::platform::rel(0x8082_81D4), platform::read_f32(crate::platform::rel(0x807C_86CC)));
        platform::write_f32(crate::platform::rel(0x8082_81D8), platform::read_f32(crate::platform::rel(0x807C_86C8)));
        platform::write_f32(crate::platform::rel(0x8082_81DC), platform::read_f32(crate::platform::rel(0x807C_86A8)));
        platform::write_f32(crate::platform::rel(0x8082_81E0), platform::read_f32(crate::platform::rel(0x807C_86CC)));
        platform::write_f32(crate::platform::rel(0x8082_81E4), platform::read_f32(crate::platform::rel(0x807C_86A8)));
        platform::write_u8(crate::platform::rel(0x8082_81C0), 1);
    }

    for i in 0..4 {
        let x = base_actor.pos().x() + crate::game::layouts::RecBeltNeedleProbeCardinalOffsetsBlock::at(crate::platform::rel(0x8082_81C8)).unk_0(i);
        let y = base_actor.pos().y() + crate::game::layouts::RecBeltNeedleProbeCardinalOffsetsBlock::at(crate::platform::rel(0x8082_81C8)).unk_4(i);
        let layer = DActor::at(this).layer() as u32;
        let kind = call_f32x2_u32(0x8007_0BF0, x, y, layer);
        let ty = (kind >> 16) & 0xFF;
        if ty == 4 || ty == 5 {
            SBeltNeedleRecordS::at(out).set_unk_0(crate::game::layouts::RecBeltNeedleProbeCardinalOffsetsBlock::at(crate::platform::rel(0x807C_86B8)).unk_0_x1(((kind & 2) * 2) as usize));
            SBeltNeedleRecordS::at(out).set_index(crate::game::layouts::RecBeltNeedleProbeCardinalOffsetsBlock::at(crate::platform::rel(0x807C_86C0)).unk_0_x1(((kind & 1) * 4) as usize));
            let source = crate::platform::GuestLocal::new( [x, y]);
            crate::platform::in_frame(crate::platform::rel(0x8064_DCC0u32), || belt_needle_find_surface_span_endpoints(this, out + SBeltNeedleRecordS::OFFSET_POINT_A_X, out + SBeltNeedleRecordS::OFFSET_POINT_B_X, source.as_ptr() as usize));
            return i as i32;
        }
    }

    -1
}

/// Recomputes the two `+0x164`/`+0x168` rotation components from the 16-bit
/// angle at `+0x104`.
///
/// The halfword is reloaded twice, widened as an unsigned 16-bit sample and
/// scaled by `0.00390625` (1/256) before `cos` (`0x80237C40`) and `sin`
/// (`0x80237BD0`). With `A = 0.0` and `B = 8.0` the body stores
/// `A*cos - B*sin` to `+0x164` and `A*sin + B*cos` to `+0x168`.
///
/// # Original
/// - Ghidra: `FUN_8064da10` at `0x8064DA10` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064da10_FUN_8064da10.c`
///
/// # Arguments
/// * `this` - object whose angle halfword is `+0x104` and whose rotated
///   components are `+0x164`/`+0x168`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x164` and `+0x168`; calls the two trig helpers, no stores elsewhere.
///
/// # Safety
/// `this + 0x104` must be readable and `this + 0x164` writable.
///
/// # Confidence
/// high - the `lha`/`sth`/`psq_l ...,1,3` triple is the same `(u16)` reduction
/// already documented for `b_gpolygon_advance_sine_sample`, the scale `0x807C86B4 = 0.00390625`
/// and the `0x807C86A8 = 0.0` / `0x807C86AC = 8.0` pair are read out of the
/// image, and the `fmuls`/`fsubs`/`fadds` chain matches Ghidra's two stores.
/// All `ldexpf`/GQR0 noise in the export is compiler scaffolding and was
/// dropped (`GQR0 = 0`).
pub unsafe fn belt_needle_recompute_rotation_components(this: usize) {
    let belt_needle = DaBeltNeedle::at(this);
    // observed: `lha 0x104(r3)` + `sth` + `psq_l f1,0x0(rN),1,3` keeps only the
    // low halfword and dequantises it as an unsigned 16-bit sample (GQR3).
    let angle = (DBaseActor::at(this).angle().z() as u16);
    let phase = platform::read_f32(crate::platform::rel(0x807C_86B4)) * angle as f32; // 1/256
    let cosine = f32_of_f32(0x8023_7C40, phase);
    let sine = f32_of_f32(0x8023_7BD0, phase);
    let a = platform::read_f32(crate::platform::rel(0x807C_86A8)); // 0.0
    let b = platform::read_f32(crate::platform::rel(0x807C_86AC)); // 8.0
    belt_needle.set_unk_164(a * cosine - b * sine);
    belt_needle.set_unk_168(a * sine + b * cosine);
}

/// Initialises the path-following actor and loads its terrain record.
///
/// Establishes the unit scale lanes (`+0xDC/+0xE0/+0xE4`), the four-word path
/// frame at `+0x318`, the `80.0`/`256.0` bounds, then resolves the surface
/// record through [`belt_needle_probe_cardinal_offsets`] and derives the path geometry from it with
/// [`belt_needle_recompute_grid_extents`], [`belt_needle_build_grid_outline`] and [`belt_needle_surface_to_path_index`]. The record's third
/// word becomes the layer byte `+0x348`, its fourth word is written to both
/// `+0x400` and (as raw bits) the height `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_8064d650` at `0x8064D650` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d650_FUN_8064d650.c`
///
/// # Arguments
/// * `this` - live path actor; stores above, record runner `+0x148`, model
///   interface `+0x394`, position lanes `+0xAC..+0xB4`.
///
/// # Returns
/// `true` when [`belt_needle_probe_cardinal_offsets`] returned a non-negative surface index, `false`
/// after the teardown `0x80162510` otherwise.
///
/// # Side effects
/// Writes ten float lanes, the byte `+0x348` and the word `+0x400`, and calls
/// `0x8064D790`, `0x8064DB70`, `0x8064DE60`, `0x8064DEF0`, `0x8064E060`,
/// `0x8008C3E0`, `0x8008C330` and the `+0x394` slot `+0x18`.
///
/// # Safety
/// `this` must be a live path actor; `belt_needle_probe_cardinal_offsets` may hand back a surface
/// record of its own, which the three helpers then index.
///
/// # Confidence
/// high - the table at `0x807C8678` is `{0.5f, 1.0f}` and `0x807C86A4/86A8/86AC`
/// are `1.0`/`0.0`/`8.0`; `0x8042BB08`/`0x8042BB0C` are the main.dol floats
/// `80.0`/`256.0`. The `lfs 0x38(r31)` in the export is dead: the raw
/// `lwz r0,0xC(r1)` that follows clobbers it, so `+0xB4` receives the record
/// word, not a constant.
pub unsafe fn belt_needle_init_path_actor(this: usize) -> bool {
    let base_actor = DBaseActor::at(this);
    let actor = DActor::at(this);
    abi_call1!(crate::platform::rel(0x8064_D790), this);

    let one = platform::read_f32(crate::platform::rel(0x807C_86A4));
    let zero = platform::read_f32(crate::platform::rel(0x807C_86A8));
    let eight = platform::read_f32(crate::platform::rel(0x807C_86AC));
    base_actor.scale().set_x(one);
    base_actor.scale().set_y(one);
    base_actor.scale().set_z(one);
    actor.visible_size().set_x(zero);
    actor.visible_size().set_y(zero);
    actor.visible_offset().set_x(zero);
    actor.visible_offset().set_y(eight);
    actor.unk_328().set_x(platform::read_f32(0x8042_BB08)); // 80.0
    actor.unk_328().set_y(platform::read_f32(0x8042_BB0C)); // 256.0

    let mut record = crate::platform::GuestLocal::new( [0u32; 8]);
    let out = record.as_mut_ptr() as usize;
    let index = crate::platform::in_frame(crate::platform::rel(0x8064_DB70u32), || belt_needle_probe_cardinal_offsets(this, out));
    if index < 0 {
        abi_call1!(0x8016_2510, this);
        return false;
    }

    belt_needle_recompute_grid_extents(this, out);
    crate::platform::in_frame(crate::platform::rel(0x8064_DEF0u32), || belt_needle_build_grid_outline(this, out));
    belt_needle_surface_to_path_index(this, out, index);

    // observed: the `lwz r0,0x8(r1)`/`stb r0,0x348(r29)` pair keeps the least
    // significant byte of the record's first word.
    actor.set_facing(SBeltNeedleRecordS::at(out as usize).facing());
    let word = SBeltNeedleRecordS::at(out as usize).index();
    crate::game::layouts::RecBeltNeedleInitPathActorThis::at(this as usize).set_unk_400( word);
    base_actor.pos().set_z(f32::from_bits(word));

    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807C_8680u32));
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);

    let handler = ptr_at(ptr_at(this + DActorState::OFFSET_STATE_MGR) + 0x18);
    abi_call2!(handler, this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8082_8190u32));
    true
}

/// Turns a surface record into the actor's initial path index.
///
/// The grid step is the float at `0x807C8678 + record[1] * 4` (the `{0.5, 1.0}`
/// table). Each case divides the absolute distance of one position lane to the
/// matching record edge by that step and offsets it by the surface dimensions
/// `+0x404` (columns) and `+0x408` (rows): case `0` is the bare x term, case `2`
/// adds the columns, case `1` adds both, and case `3` adds `2 * columns + rows`.
///
/// # Original
/// - Ghidra: `FUN_8064e060` at `0x8064E060` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064e060_FUN_8064e060.c`
///
/// # Arguments
/// * `this` - path actor; position `+0xAC`/`+0xB0`, dimensions `+0x404`,
///   `+0x408`, output `+0x3FC`.
/// * `record` - surface record: word `+4` selects the step, `+8`/`+0xC`/`+0x10`/
///   `+0x14` are the four edges.
/// * `kind` - surface side selector, `0`, `1`, `2` or `3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the path index `+0x3FC`; any other selector leaves it untouched.
///
/// # Safety
/// `this` must be live and `record` readable through `+0x14`.
///
/// # Confidence
/// high - every branch, the `fabs`/`fdivs`/`fctiwz` ladder and the column/row
/// offsets are literal; the selector is compared against `0`, `2`, `1`, `3` in
/// that order.
pub unsafe fn belt_needle_surface_to_path_index(this: usize, record: usize, kind: i32) {
    let s_belt_needle_record_s = SBeltNeedleRecordS::at(record);
    let base_actor = DBaseActor::at(this);
    let belt_needle = DaBeltNeedle::at(this);
    let step = platform::read_f32(
        crate::platform::rel(0x807C_8678u32).wrapping_add(s_belt_needle_record_s.index().wrapping_mul(4)) as usize,
    );

    let (base, distance) = match kind {
        0 => (0, base_actor.pos().x() - s_belt_needle_record_s.point_a_x()),
        2 => (
            belt_needle.unk_404(),
            base_actor.pos().y() - s_belt_needle_record_s.point_a_y(),
        ),
        1 => (
            belt_needle.unk_404().wrapping_add(belt_needle.unk_408()),
            base_actor.pos().x() - s_belt_needle_record_s.point_b_x(),
        ),
        3 => (
            belt_needle
                .unk_404()
                .wrapping_mul(2)
                .wrapping_add(belt_needle.unk_408()),
            base_actor.pos().y() - s_belt_needle_record_s.point_b_y(),
        ),
        _ => return,
    };
    let steps = crate::rel_fill::fctiwz(distance.abs() / step) as i32;
    belt_needle.set_unk_3fc(base.wrapping_add(steps));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064e590` at `0x8064E590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e590_FUN_8064e590.c`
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
/// - Ghidra: `FUN_8064e590` at `0x8064E590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e590_FUN_8064e590.c`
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
pub unsafe fn call_interface_slot_18_8064e590(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064e5c0` at `0x8064E5C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e5c0_FUN_8064e5c0.c`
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
/// - Ghidra: `FUN_8064e5c0` at `0x8064E5C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e5c0_FUN_8064e5c0.c`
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
pub unsafe fn call_interface_slot_24_8064e5c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `MoveAttach`, entry: tail call of `0x8064E1D0`.
///
/// # Original
/// - Address: `0x8064E1B0` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_belt_needle_initialize_state_move_attach(this: usize) {
    da_belt_needle_execute_state_move_attach(this);
}
