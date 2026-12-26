//! `daEnPukuPukuParent_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnPukuPukuParent, PukuTrailPoint};

/// f32 offset per fan sample index, used with |offset| (cheep_cheep_school_spawn_child_fan_rows_80aeadb0, cheep_cheep_school_spawn_child_offset_fan_rows_80aeaed0).
const FAN_OFFSET_TABLE: usize = 0x80B3_1158;
/// f32 0.5 (source comment in cheep_cheep_school_spawn_child_fan_rows_80aeadb0).
const HALF: usize = 0x80B3_119C;
/// f32 64.0 spacing of the vertical runs (cheep_cheep_school_spawn_child_fan_rows_80aeadb0, source comment).
const SPACING_64: usize = 0x80B3_11A0;
/// f32 32.0 step of the diagonal fans (cheep_cheep_school_spawn_child_rows_diagonal_up_80aeb0d0, cheep_cheep_school_spawn_child_rows_downward_80aeaff0, source comment).
const FAN_STEP: usize = 0x80B3_11A4;
/// f64 2^52 + 2^31 bias of the unsigned-to-double idiom (cheep_cheep_school_spawn_child_rows_downward_80aeaff0).
const U32_TO_F64_BIAS: usize = 0x80B3_11A8;
/// f32 0.0 gate compared against the probe output in cheep_cheep_school_is_near_player_offset_x_negative_80aeb3d0.
const ZERO_F32: usize = 0x80B3_11B0;
/// daEnPuku_c vtable installed by alloc_puku_actor.
const PUKU_VTABLE: usize = 0x80B6_10E0;
/// Module data at `0x80B3_1150`.
const TABLE_80B31150: usize = 0x80B3_1150;
/// Module data at `0x80B3_1158`.
const F32_80B31158: usize = 0x80B3_1158;
/// Module data at `0x80B3_119C`.
const F32_80B3119C: usize = 0x80B3_119C;
/// Module data at `0x80B3_11A4`.
const F32_80B311A4: usize = 0x80B3_11A4;


// --- 124c. `daEnPukuPukuParent_c::StateID_Move` ----------------------------

/// Solves the `daEnPukuPukuParent_c::StateID_Move` chain of segments.
///
/// The gate `+0x820` disables the whole body. Segment 0 is the body y and the
/// wave phase `+0x830` advances by `0x100` per frame. Three shapes share the
/// same per-segment write:
///
/// - state `0`/`1`: a travelling wave over the sixteen-entry amplitude table,
///   `y + amp - amp/4 + |amp/4| * sin`;
/// - state `2`/`4`: a hanging ramp, `y - 24 i - 8 i * sin`;
/// - state `3`: a standing ramp, `y + 24 i + 8 i * sin`.
///
/// # Original
/// - Ghidra: `FUN_80aeb450` at `0x80AEB450` (700 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb450_FUN_80aeb450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parent; `+0x7D0` the `f32` segment array (index 0 is the body
///   y, `1..=n` the chain), `+0x810` the state, `+0x818` the segment count,
///   `+0x820` the run gate and `+0x830` the `s16` wave phase.
///
/// # Side effects
/// Writes the segment array and `+0x7D0`/`+0x830`; calls `0x80237BD0`.
///
/// # Safety
/// `+0x818` must describe a valid segment count for the parent's `+0x7D0`
/// array; values above `15` read past the amplitude table in the original.
///
/// # Confidence
/// high - every branch and constant is literal. One specification detail was
/// corrected from the stream: modes 0/1 use `sin`, not `cos`.
pub unsafe fn da_en_puku_puku_parent_execute_state_move(this: usize) {
    let puku = DaEnPukuPukuParent::at(this);
    if puku.run_gate() == 0 {
        return;
    }
    let state = puku.state();
    let wave = puku.wave_phase().wrapping_add(0x100);
    puku.set_wave_phase((wave) as i16);
    puku.set_body_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y());

    let n = puku.segment_count();
    if n < 1 {
        return;
    }
    let theta = (wave as u16) as f32 * crate::game::layouts::AgTblTable80b31150::at(crate::platform::rel(TABLE_80B31150)).word_68_f32();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let amp_base = crate::platform::rel(TABLE_80B31150) + 0x0C;
    let half = crate::game::layouts::AgTblTable80b31150::at(crate::platform::rel(TABLE_80B31150)).word_64_f32();
    let zero = crate::game::layouts::AgTblTable80b31150::at(crate::platform::rel(TABLE_80B31150)).word_60_f32();

    if state < 2 {
        // 0, 1: travelling wave.
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let amp = read_f32(amp_base + 4 * (i - 1) as usize);
            let h = amp * half;
            let mut wave_term = h.abs() * s;
            if h < zero {
                wave_term = -wave_term;
            }
            write_f32(this + DaEnPukuPukuParent::OFFSET_BODY_Y + 4 * i as usize, wave_term + ((y + amp) - h));
            i += 1;
        }
    } else if state == 2 || state == 4 {
        // 2, 4: hang down.
        let step = crate::game::layouts::AgTblTable80b31150::at(crate::platform::rel(TABLE_80B31150)).word_6c_f32();
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let f = i as f32;
            let p = step * f;
            let q = p * half;
            write_f32(
                this + DaEnPukuPukuParent::OFFSET_BODY_Y + 4 * i as usize,
                -(q.abs() * s) + ((y + p) - q),
            );
            i += 1;
        }
    } else if state == 3 {
        // 3: stand up.
        let step = crate::game::layouts::AgTblTable80b31150::at(crate::platform::rel(TABLE_80B31150)).word_54_f32();
        let s = w141_sin16(theta);
        let mut i = 1i32;
        while i <= n {
            let f = i as f32;
            let p = step * f;
            let q = p * half;
            write_f32(
                this + DaEnPukuPukuParent::OFFSET_BODY_Y + 4 * i as usize,
                (q.abs() * s) + ((y + p) - q),
            );
            i += 1;
        }
    }
}


/// Allocates and constructs one `daEnPuku_c` actor (size `0x838`).
///
/// This class uses a different base constructor (`0x80066FC0`) and then
/// installs vtable `0x80B610E0` at `+0x060`.
///
/// # Original
/// - Ghidra: `FUN_80aea910` at `0x80AEA910` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aea910_FUN_80aea910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the class base constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size, constructor address and vtable are explicit.
pub unsafe fn alloc_puku_actor() -> usize {
    let base = call1(F_BASE_NW, 0x838) as usize;
    if base != 0 {
        call1(D_ACTOR_STATE_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(PUKU_VTABLE as u32));
    }
    base
}

/// Spawns one trail sample and stores its handle in the next free slot.
///
/// The spawn is `0x80064680(0x9F, actor, flags, point, 0, actor[+0x38F])`.
/// `flags` is `(index << 24) | 0x10000000`, switched to the `0x10001000`
/// variant when `+0x824` is set, and gains `0x20000000` when `+0x820` is set.
/// The returned handle word is copied into `+0x3D0 + 4*+0x828` and the slot
/// counter is bumped.
///
/// # Original
/// - Ghidra: `FUN_80aeab90` at `0x80AEAB90` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeab90_FUN_80aeab90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - trail owner.
/// * `point` - address of the three-float spawn position.
/// * `index` - sample index; only its low byte reaches the flags.
///
/// # Side effects
/// Spawns an effect, writes `+0x3D0 + 4*slot` and increments `+0x828`.
///
/// # Safety
/// `point` must address three readable floats; `+0x828` must stay below the
/// sixteen slots of the handle array.
///
/// # Confidence
/// high - the flag arithmetic, the six-argument call and both stores are literal.
pub unsafe fn cheep_cheep_school_construct_child_actor_80aeab90(actor: usize, point: usize, index: u32) {
    let act = DActor::at(actor);
    let puku = DaEnPukuPukuParent::at(actor);
    let mut flags = (index << 24) | 0x1000_0000;
    if puku.unk_824() != 0 {
        flags = (index << 24) | 0x1000_1000;
    }
    if puku.run_gate() != 0 {
        flags |= 0x2000_0000;
    }

    let effect = call6(
        D_ACTOR_CONSTRUCT_80064680,
        0x9F,
        actor as u32,
        flags,
        point as u32,
        0,
        act.layer() as u32,
    ) as usize;
    if effect != 0 {
        let slot = puku.slot_count() as usize;
        platform::write_u32(actor + slot * 4 + crate::game::layouts::DaEnPukuPukuParent::OFFSET_CHILD_IDS, platform::read_u32(effect));
        puku.set_slot_count((slot + 1) as i32);
    }
}

/// Emits a trail sample every `step` units along x and walks the point.
///
/// The loop runs `count + 1` times; each iteration spawns at the current point
/// through [`cheep_cheep_school_construct_child_actor_80aeab90`] (always with the same sample `index`), then shifts
/// the point by `-step` or `+step` depending on the mirror flag `+0x81C`.
///
/// # Original
/// - Ghidra: `FUN_80aeac20` at `0x80AEAC20` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeac20_FUN_80aeac20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `step` - spacing between samples, as an `f64`.
/// * `actor` - trail owner.
/// * `point` - address of the three-float start point.
/// * `count` - number of extra samples (`count + 1` spawns).
/// * `index` - forwarded to [`cheep_cheep_school_construct_child_actor_80aeab90`] unchanged.
///
/// # Side effects
/// Spawns `count + 1` effects and stores their handles.
///
/// # Safety
/// `point` must address three readable floats.
///
/// # Confidence
/// medium - the loop and the shift are literal; the export keeps `GQR0`
/// quantisation noise in the prologue and epilogue, which is decompiler
/// artefact only and is omitted.
pub unsafe fn cheep_cheep_school_spawn_children_in_line_80aeac20(step: f64, actor: usize, point: usize, count: u32, index: u32) {
    let pt = PukuTrailPoint::at(point);
    let puku = DaEnPukuPukuParent::at(actor);
    let mut sample = crate::platform::GuestLocal::at_frame(8, [
        read_f32(point),
        pt.y(),
        pt.z(),
    ]);
    let mut n = 0i32;
    while n < count.wrapping_add(1) as i32 {
        let sample_ptr = sample.as_mut_ptr() as usize;
        platform::in_frame(crate::platform::rel(0x80AE_AB90u32), || cheep_cheep_school_construct_child_actor_80aeab90(actor, sample_ptr, index));
        let shifted = (sample[0] as f64 - step) as f32;
        let sum = (sample[0] as f64 + step) as f32;
        sample[0] = if puku.mirror() == 0 {
            shifted
        } else {
            sum
        };
        n += 1;
    }
}

/// Emits a trail sample on every other step: the even-indexed variant of
/// [`cheep_cheep_school_spawn_children_in_line_80aeac20`].
///
/// The point still moves by `step` on every iteration; only the spawn is
/// skipped for odd indices.
///
/// # Original
/// - Ghidra: `FUN_80aeace0` at `0x80AEACE0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeace0_FUN_80aeace0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `step` - spacing between samples, as an `f64`.
/// * `actor` - trail owner.
/// * `point` - address of the three-float start point.
/// * `count` - number of extra samples.
/// * `index` - forwarded to [`cheep_cheep_school_construct_child_actor_80aeab90`] unchanged.
///
/// # Side effects
/// Spawns about half as many effects as [`cheep_cheep_school_spawn_children_in_line_80aeac20`].
///
/// # Safety
/// `point` must address three readable floats.
///
/// # Confidence
/// medium - the parity test and the shift are literal; the paired-single
/// prologue is decompiler artefact and is omitted.
pub unsafe fn cheep_cheep_school_spawn_children_along_x_every_other_step_80aeace0(step: f64, actor: usize, point: usize, count: u32, index: u32) {
    let pt = PukuTrailPoint::at(point);
    let puku = DaEnPukuPukuParent::at(actor);
    let mut sample = crate::platform::GuestLocal::at_frame(8, [
        read_f32(point),
        pt.y(),
        pt.z(),
    ]);
    let mut n = 0i32;
    while n < count.wrapping_add(1) as i32 {
        if (n & 1) == 0 {
            let sample_ptr = sample.as_mut_ptr() as usize;
            platform::in_frame(crate::platform::rel(0x80AE_AB90u32), || cheep_cheep_school_construct_child_actor_80aeab90(actor, sample_ptr, index));
        }
        let shifted = (sample[0] as f64 - step) as f32;
        let sum = (sample[0] as f64 + step) as f32;
        sample[0] = if puku.mirror() == 0 {
            shifted
        } else {
            sum
        };
        n += 1;
    }
}

/// Fan emitter: spreads the samples vertically by the `0x80B31158` table.
///
/// For each of the `+0x818 + 1` samples the x leg moves by `|table[i]|` away
/// from the actor on the side selected by `+0x81C`, the y leg by `table[i]`
/// (halved when `+0x820` is clear) and the z leg is the actor's z. Each sample
/// is then expanded into a `64.0`-spaced vertical run by [`cheep_cheep_school_spawn_children_in_line_80aeac20`].
///
/// # Original
/// - Ghidra: `FUN_80aeadb0` at `0x80AEADB0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeadb0_FUN_80aeadb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - trail owner.
///
/// # Side effects
/// Spawns the fan of effects and stores their handles.
///
/// # Safety
/// `+0x818` must stay below the sixteen-slot handle array.
///
/// # Confidence
/// medium - the table walk and both scale factors are literal; the export keeps
/// paired-single noise in the prologue, and the `|table|` on the x leg is the
/// `ABS()` shown in the export.
pub unsafe fn cheep_cheep_school_spawn_child_fan_rows_80aeadb0(actor: usize) {
    let body = DBaseActor::at(actor);
    let puku = DaEnPukuPukuParent::at(actor);
    let half = read_f32(crate::platform::rel(HALF)); // 0.5
    let count = puku.segment_count();

    for i in 0..=count {
        let offset = crate::game::layouts::AgTblFanOffsetTable::at(crate::platform::rel(FAN_OFFSET_TABLE)).item_0_f32(i as usize);
        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        point[2] = body.pos().z();
        point[0] = if puku.mirror() == 0 {
            body.pos().x() - offset.abs()
        } else {
            body.pos().x() + offset.abs()
        };
        let spread = if puku.run_gate() == 0 {
            (offset as f64 * half as f64) as f32
        } else {
            offset
        };
        point[1] = body.pos().y() + spread;
        w122_call_f64_4u32(
            crate::platform::rel(0x80AE_AC20),
            read_f32(crate::platform::rel(SPACING_64)) as f64, // 64.0
            actor as u32,
            point.as_ptr() as u32,
            puku.start_id(),
            i as u32,
        );
    }
}

/// Diagonal fan emitter: moves each sample by `32.0 * i` on both `x` and `y`.
///
/// The x leg leaves the actor on the side selected by `+0x81C`; the y leg is
/// always raised. Each sample is expanded into a `32.0`-spaced run by
/// [`cheep_cheep_school_spawn_children_in_line_80aeac20`].
///
/// # Original
/// - Ghidra: `FUN_80aeb0d0` at `0x80AEB0D0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb0d0_FUN_80aeb0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - trail owner.
///
/// # Side effects
/// Spawns the diagonal fan and stores the handles.
///
/// # Safety
/// `+0x818` must stay below the sixteen-slot handle array.
///
/// # Confidence
/// medium - the two legs and the `32.0` step are literal; the export converts
/// the loop index through the `2^52` bias, which is the compiler's unsigned
/// int-to-double idiom and is reproduced as `i as f64`.
pub unsafe fn cheep_cheep_school_spawn_child_rows_diagonal_up_80aeb0d0(actor: usize) {
    let body = DBaseActor::at(actor);
    let puku = DaEnPukuPukuParent::at(actor);
    let step = read_f32(crate::platform::rel(FAN_STEP)); // 32.0
    let count = puku.segment_count();

    for i in 0..=count {
        let offset = (step as f64 * i as f64) as f32;
        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        point[0] = if puku.mirror() == 0 {
            body.pos().x() - offset
        } else {
            body.pos().x() + offset
        };
        point[1] = body.pos().y() + offset;
        point[2] = body.pos().z();
        w122_call_f64_4u32(
            crate::platform::rel(0x80AE_AC20),
            step as f64,
            actor as u32,
            point.as_ptr() as u32,
            puku.start_id(),
            i as u32,
        );
    }
}

/// Diagonal fan emitter, downward variant: `y` is lowered by `32.0 * i`.
///
/// Identical to [`cheep_cheep_school_spawn_child_rows_diagonal_up_80aeb0d0`] except that the y leg subtracts the offset.
///
/// # Original
/// - Ghidra: `FUN_80aeb200` at `0x80AEB200` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb200_FUN_80aeb200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - trail owner.
///
/// # Side effects
/// Spawns the diagonal fan and stores the handles.
///
/// # Safety
/// `+0x818` must stay below the sixteen-slot handle array.
///
/// # Confidence
/// medium - the two legs and the `32.0` step are literal; the paired-single
/// prologue is decompiler artefact and is omitted.
pub unsafe fn cheep_cheep_school_spawn_child_rows_diagonal_down_80aeb200(actor: usize) {
    let body = DBaseActor::at(actor);
    let puku = DaEnPukuPukuParent::at(actor);
    let step = read_f32(crate::platform::rel(FAN_STEP)); // 32.0
    let count = puku.segment_count();

    for i in 0..=count {
        let offset = (step as f64 * i as f64) as f32;
        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        point[0] = if puku.mirror() == 0 {
            body.pos().x() - offset
        } else {
            body.pos().x() + offset
        };
        point[1] = body.pos().y() - offset;
        point[2] = body.pos().z();
        w122_call_f64_4u32(
            crate::platform::rel(0x80AE_AC20),
            step as f64,
            actor as u32,
            point.as_ptr() as u32,
            puku.start_id(),
            i as u32,
        );
    }
}

/// Retires the trail: counts the samples whose effect object is gone and
/// destroys the owner once every slot is empty.
///
/// A slot counts as retired when its handle is non-zero and
/// `0x80162D00(handle)` reports no live object. When the retired count equals
/// the slot count `+0x828`, `0x80064D10(actor, 0)` runs (the shared
/// "kill owner" call).
///
/// # Original
/// - Ghidra: `FUN_80aeb330` at `0x80AEB330` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb330_FUN_80aeb330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - trail owner.
///
/// # Side effects
/// May destroy the owner; reads every handle in `+0x3D0..`.
///
/// # Safety
/// The owner and its handles must belong to the current frame.
///
/// # Confidence
/// high - the loop, the two calls and the count comparison are literal.
pub unsafe fn cheep_cheep_school_delete_self_when_all_children_gone_80aeb330(actor: usize) {
    let puku = DaEnPukuPukuParent::at(actor);
    let slots = puku.slot_count() as u32;
    let mut retired = 0u32;
    for i in 0..slots as usize {
        let handle = crate::game::layouts::DaEnPukuPukuParent::at(actor).child_ids_at(i);
        if handle != 0 && call1(F_MANAGER_SEARCH_BASE_BY_ID, handle) == 0 {
            retired += 1;
        }
    }
    if slots == retired {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 0);
    }
}

/// Position-probe predicate: is the actor inside the probe's first band?
///
/// The probe `0x80064790` fills four floats from the actor position and
/// returns non-zero on success; the body then tests the first output against
/// the `0.0` constant `0x80B311B0`.
///
/// # Original
/// - Ghidra: `FUN_80aeb3d0` at `0x80AEB3D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb3d0_FUN_80aeb3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the centre at `+0xAC`/`+0xB0`.
///
/// # Returns
/// `true` when the probe succeeded and its first output is below `0.0`.
///
/// # Side effects
/// None; the probe writes only into the local buffer.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// low - the probe call and the comparison are literal, but the meaning of the
/// probe's first output (and therefore of the `0.0` gate) is not established by
/// the export.
pub unsafe fn cheep_cheep_school_is_near_player_offset_x_negative_80aeb3d0(actor: usize) -> bool {
    let body = DBaseActor::at(actor);
    // observed: `addi r3,r1,0x10` (the probe the callee fills) and
    // `addi r4,r1,8` (the point stored at `8..0xC(r1)`).
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 4]);
    let point = crate::platform::GuestLocal::at_frame(8, [body.pos().x(), body.pos().y()]);
    call2(
        D_ACTOR_SEARCH_NEAR_PLAYER_MAIN,
        probe.as_mut_ptr() as u32,
        point.as_ptr() as u32,
    ) != 0
        && probe[0] < read_f32(crate::platform::rel(ZERO_F32))
}

// ---------------------------------------------------------------------------
// 103b. The `0x730`-byte actor shell (`0x80AEB880..0x80AEBC30`)
// ---------------------------------------------------------------------------
//
// The constructor at [`da_en_rail_poly_child_c`] allocates `0x730` bytes and installs the
// class vtable `0x80B61270` at `+0x60`. It builds three embedded animation
// holders (`+0x528`/`+0x540`, the duplicate `+0x564`/`+0x57C` and the matrix at
// `+0x5A4`), a clip holder at `+0x5C4` and a colour/animation object at
// `+0x604`. The two `0x802DCBFC` entries are the state destroying-destructor
// trampolines, `0x8015F9F0` releases the `+0x18` sub-object and `0x802B9280`
// frees the block.

/// Deleting destructor of the `0x730`-byte actor: frees without the engine
/// release pass.
///
/// # Original
/// - Ghidra: `FUN_80aeb880` at `0x80AEB880` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb880_FUN_80aeb880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer; may be null.
/// * `free` - non-zero to release the memory.
///
/// # Returns
/// The `actor` pointer.
///
/// # Side effects
/// Calls the allocator free when `free > 0`.
///
/// # Safety
/// A non-null `actor` must be a live instance of this class.
///
/// # Confidence
/// high - the guard, the free call and the returned pointer are literal.
pub unsafe fn cheep_cheep_school_destroy_state_id_80aeb880(actor: usize, free: u32) -> usize {
    if actor != 0 {
        // observed: `li r4,0` / `bl 0x8015F800` runs for every non-null actor.
        call2(S_STATE_ID_DT, actor as u32, 0);
        if (free as i32) > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// State destroying-destructor trampoline of the `0x730`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80aeb9a0` at `0x80AEB9A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb9a0_FUN_80aeb9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`; also the first two of the three
///   arguments handed to `0x802DCBFC`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_puku_puku_parent_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second state destroying-destructor trampoline; byte-identical to
/// [`s_f_state_id_da_en_puku_puku_parent_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80aeb9d0` at `0x80AEB9D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeb9d0_FUN_80aeb9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_puku_puku_parent_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Emits `*(this + 0x818) + 1` vertical samples down the actor.
///
/// # Original
/// - Ghidra: `FUN_80aeaff0` at `0x80AEAFF0` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeaff0_FUN_80aeaff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0x818` is the sample count minus one, `+0x814` the
///   word forwarded to `0x80AEAC20`.
///
/// # Side effects
/// Per sample `i`, calls `0x80AEAC20(32.0, this, &pos, *(this+0x814), i)` where
/// `pos = (x, y - 32.0 * i, z)`.
///
/// # Safety
/// The actor must be live; the callee dereferences the position record.
///
/// # Confidence
/// high - the unsigned loop bound, the `2^52 + 2^31` conversion and the single
/// float argument are literal. **Corrected against the specification:**
/// `0x80AEAC20` receives `f1` only (`fmr f1,f31`); the `f2`/`f3` words the
/// specification lists are the `pos.y`/`pos.z` stores, not arguments.
pub unsafe fn cheep_cheep_school_spawn_child_rows_downward_80aeaff0(this: usize) {
    let body = DBaseActor::at(this);
    let puku = DaEnPukuPukuParent::at(this);
    let step = read_f32(crate::platform::rel(FAN_STEP));
    let bias = read_f64(crate::platform::rel(U32_TO_F64_BIAS));
    let count = (puku.segment_count() as u32).wrapping_add(1);

    let mut i: u32 = 0;
    while i < count {
        // observed: `lfd` of CONCAT44(0x43300000, i ^ 0x80000000) minus the
        // `2^52 + 2^31` word, then `fsubs`/`fmuls` in single precision.
        let d = (f64::from_bits(0x4330_0000_0000_0000 | (i ^ 0x8000_0000) as u64) - bias) as f32;
        let mut pos = crate::platform::GuestLocal::new( [
            body.pos().x(),
            body.pos().y() - step * d,
            body.pos().z(),
        ]);
        let _ = call5_f64(
            crate::platform::rel(W134_FN_80AEAC20),
            step as f64,
            this as u32,
            pos.as_mut_ptr() as u32,
            puku.start_id(),
            i,
        );
        i += 1;
    }
}

// --- 134b.8 `0x80AEAED0` offset fan emitter ----------------------------------

/// Emits one trail node per entry of the signed offset fan.
///
/// `+0x814` is the start id. Odd indices decrement it before use, so the walk
/// stops once it goes negative. Each node takes the fan offset
/// `0x80B31158[i]` (positive on the `+0x81C` side, `|offset|` away from the
/// actor), `+0xB0 + offset` (halved when `+0x820` is clear) and the actor's z.
/// [`cheep_cheep_school_spawn_children_along_x_every_other_step_80aeace0`] then expands each node with a `32.0` spacing.
///
/// # Original
/// - Ghidra: `FUN_80aeaed0` at `0x80AEAED0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeaed0_FUN_80aeaed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the trail owner; `+0x814` start id, `+0x81C` x direction flag,
///   `+0x820` y scale flag and `+0xAC`/`+0xB0`/`+0xB4` position.
///
/// # Side effects
/// Spawns `2 * (+0x814 + 1)` nodes and stores `i - 1` at `+0x818`.
///
/// # Safety
/// The fan table must cover the emitted indices and the handle array must have
/// room for the spawned nodes.
///
/// # Confidence
/// high - the loop, the table, both flags, the `0.5`/`32.0` scales and the
/// `+0x818` store are literal.
pub unsafe fn cheep_cheep_school_spawn_child_offset_fan_rows_80aeaed0(actor: usize) {
    let body = DBaseActor::at(actor);
    let puku = DaEnPukuPukuParent::at(actor);
    let mut id = puku.start_id() as i32;
    let mut index = 0u32;
    let mut table = 0usize;

    while id >= 0 {
        if (index & 1) != 0 {
            id -= 1;
        }
        let offset = crate::game::layouts::AgTblF3280b31158::at(crate::platform::rel(F32_80B31158)).item_0_f32((table) as usize);
        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        point[2] = body.pos().z();
        point[0] = if puku.mirror() == 0 {
            body.pos().x() - offset.abs()
        } else {
            body.pos().x() + offset.abs()
        };
        let spread = if puku.run_gate() == 0 {
            offset * read_f32(crate::platform::rel(F32_80B3119C))
        } else {
            offset
        };
        point[1] = body.pos().y() + spread;

        platform::in_frame(crate::platform::rel(0x80AE_ACE0u32), || cheep_cheep_school_spawn_children_along_x_every_other_step_80aeace0(
            read_f32(crate::platform::rel(F32_80B311A4)) as f64,
            actor,
            point.as_ptr() as usize,
            id as u32,
            index,
        ));
        table += 1;
        index += 1;
    }

    puku.set_segment_count((index.wrapping_sub(1)) as i32);
}
