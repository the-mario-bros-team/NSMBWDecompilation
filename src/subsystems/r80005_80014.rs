//! # Range `0x80005000..0x80014000` - promoted, plus Phase 1.5 staging
//!
//! This address-range lane (`sys/main.dol`, DOL = the Wii's flat executable
//! format) was **fully promoted**: every function it translated lives in a
//! semantic module. Phase 1.5 now appends untabled `main.dol` starts from
//! `work/phase15/v2/v00.tsv` as staging bodies (`# Original (untabled)`); those
//! never get a ledger row until their subsystem is understood.
//!
//! The range was an *address* partition, not a system. It mixed vertex-lane
//! storage, GX (the Wii GPU command FIFO) helpers, path-node accessors and two
//! node-array initialisers. Promotion split it by role:
//!
//! | Original function | Address | Now in |
//! |---|---|---|
//! | [`copy_12_floats`](crate::render::geometry::copy_12_floats) | `0x8000AE50` | `render/geometry.rs` |
//! | [`d3d_rtex_maga_deco_c_set_tex_obj`](crate::render::geometry::d3d_rtex_maga_deco_c_set_tex_obj) | `0x8000B320` | `render/geometry.rs` |
//! | [`store_four_lane_vertices`](crate::render::geometry::store_four_lane_vertices) | `0x8000D0D0` | `render/geometry.rs` |
//! | [`vec2_sub`](crate::render::geometry::vec2_sub) | `0x8000D870` | `render/geometry.rs` |
//! | [`vec2_differs_from`](crate::render::geometry::vec2_differs_from) | `0x8000D8A0` | `render/geometry.rs` |
//! | [`vec2_length`](crate::render::geometry::vec2_length) | `0x8000F900` | `render/geometry.rs` |
//! | [`d3d_set_mat_cull_mode`](crate::game::path::d3d_set_mat_cull_mode) | `0x8000D190` | `game/path.rs` |
//! | [`d3d_reset_tev_color_all`](crate::game::path::d3d_reset_tev_color_all) | `0x8000D260` | `game/path.rs` |
//! | [`d3d_reset_tev_k_color_all`](crate::game::path::d3d_reset_tev_k_color_all) | `0x8000D3B0` | `game/path.rs` |
//! | [`d3d_get_tev_k_color`](crate::game::path::d3d_get_tev_k_color) | `0x8000D5B0` | `game/path.rs` |
//! | [`d3d_set_node_visibility`](crate::game::path::d3d_set_node_visibility) | `0x8000D660` | `game/path.rs` |
//! | [`d3d_rtex_line_create`](crate::game::path::d3d_rtex_line_create) | `0x8000DE70` | `game/path.rs` |
//! | [`hash_98_e6_b2_b6_36644_dac`](crate::game::path::hash_98_e6_b2_b6_36644_dac) | `0x8000DF60` | `game/path.rs` |
//! | [`d3d_rtex_move_pipe_acm_l_len_total`](crate::game::path::d3d_rtex_move_pipe_acm_l_len_total) | `0x8000E030` | `game/path.rs` |
//! | [`d3d_rtex_move_pipe_create`](crate::game::path::d3d_rtex_move_pipe_create) | `0x8000E840` | `game/path.rs` |
//! | [`d3d_draw_quad`](crate::render::gx::d3d_draw_quad) | `0x8000EBF0` | `render/gx.rs` |
//! | [`d3d_draw_screen_base`](crate::render::gx::d3d_draw_screen_base) | `0x8000EEB0` | `render/gx.rs` |
//! | [`d3d_draw_screen_proj_map`](crate::render::gx::d3d_draw_screen_proj_map) | `0x8000EF20` | `render/gx.rs` |
//! | [`d_rail_scn_group_construct`](crate::game::actor::d_rail_scn_group_construct) | `0x8000F460` | `game/actor.rs` |
//! | [`d_rail_scn_group_construct_f4b0`](crate::game::actor::d_rail_scn_group_construct_f4b0) | `0x8000F4B0` | `game/actor.rs` |
//! | [`init_150_node_array`](crate::game::actor::init_150_node_array) | `0x80008440` | `game/actor.rs` |
//! | [`init_500_node_array`](crate::game::actor::init_500_node_array) | `0x800099D0` | `game/actor.rs` |
//!
//! No function of this lane was left unclassified. The evidence chain
//! (`# Original` address + `work/ghidra/main-gb/export/...` path) travels with
//! each function; the per-range ledger is `ledger/agents/r80005_80014.csv` and
//! the completion report is `docs/COVERAGE_r80005_80014.md`.
//!
//! ## Not translated from this range
//!
//! These were already documented as next targets, not promoted:
//!
//! * `0x80006870..0x80006C50` - constructor/destructor cluster (r13 globals,
//!   damaged bodies).
//! * `0x80007610`, `0x80007DE0` - GQR/paired-single effect setup (large, low
//!   Ghidra fidelity).
//! * `0x8000C5C0`, `0x8000CA50` - large state machines.
//! * `0x8000D0A0` - single-lane sibling of `store_four_lane_vertices`.
//! * `0x8000E910`, `0x8000EDD0` - quad fill and flush used by `render/gx.rs`.
//! * `0x8000F950`, `0x8000FBA0` - polyline generator and wrapper.
//! * `0x80011020..0x800126A0` - 2-player course-cursor accessors.
//! * `0x800129A0` - course-select guide state table (6204 bytes).
//!
//! See `docs/COVERAGE_r80005_80014.md` for sizes, rationale and ranking.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets with no `functions.tsv` row. They
//! are transcribed here, not promoted: their subsystem is not identified yet,
//! so they keep the `# Original (untabled)` evidence block and their
//! `fn_<address>` names. They have no ledger row and no generated adapter.

use crate::game::layouts::{Obj80009bd0G, Obj8000afa0This};
use crate::game::layouts::{Obj80007010ProjAddr, Obj80007010RectAddr, Obj80007010SAddr, Obj800086c0, Obj80008c50, Obj80008c50B, Obj80009400, Obj80009400B, Obj8000a3d0, Obj8000a3d0R17, Obj8000a3d0R18, Obj8000a3d0R20, Obj8000a3d0R21, Obj8000a3d0R3, Obj8000b530ColourPtr, Obj8000b530Pos, Obj8000ba70Pos, Obj8000c020Pos, Obj8000d930, Obj8000d930DiffIAddr, Obj8000d930MtxBAddr, Obj8000d930Ptr};
use crate::game::layouts::{D2dMulti, DCourseSelectGuide, EGGResTIMG, LytPane, Nw4rG3dResMat, Obj80007010, Obj800077a0This, Obj80007860This, Obj80007bc0This, Obj800086c0This, Obj80008a70This, Obj80008c50G, Obj80009220This, Obj80009400G, Obj8000a0c0This, Obj8000a3d0This, Obj8000ab50This, Obj8000b530, Obj8000ba70, Obj8000c020, Obj8000d930This, Obj8000f300, Obj8000f320This, Obj8000f3e0, Obj8000f410This, Obj80012560, Obj80012560Second, Obj80012560Third, Obj800125c0, Obj800125c0Current, Obj80012780, Obj800127f0, Obj80012810, Obj80012830};
use crate::platform::{self, read_u32, write_u32, read_u8, read_u16, read_f32, write_u8, write_u16, write_f32, call0, call1, call2, call3, call4, call5, call6, call7};

/// Destroys the warning-window sub-object at `+0x24`, the object itself and its
/// allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800067E0`.
/// - Address: `0x800067E0`, extent `108` bytes, ending at `bclr 20,0` (the
///   shared epilogue at `0x80006848`).
/// - Table: slot `0` of `0x8034FBC0` (word at `0x8034FBC0`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the whole body; `addic. r3,r3,36`
///   guards `bl 0x80229030(r3+0x24, 0)`; `bl 0x802B63B0(this, 0)` follows;
///   `cmpi cr0,31,r31,0` then branches on `LT` before `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x24` sub-object is destroyed; may be null.
/// * `flags` - second argument (`r4`); a negative value suppresses the freeing
///   call.
///
/// # Returns
/// `this`, as the shipped `mr r3,r30` epilogue does.
///
/// # Safety
/// `this`, when non-null, must point at a live object with a live `+0x24`
/// sub-object and its allocation must match `0x802B9280`'s allocator.
///
/// # Confidence
/// medium - every branch, store and call target is literal; only the role of
/// `+0x24` and of the `r4` flag word is inferred.
pub unsafe fn release_object_800067e0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        if (this as u32).wrapping_add(0x24) != 0 {
            platform::call2(0x8022_9030, (this as u32).wrapping_add(0x24), 0);
        }
        platform::call2(0x802B_63B0, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Passes the low byte of `0x800B1410`'s result to `0x800B1310`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80006A70`.
/// - Address: `0x80006A70`, extent `44` bytes, ending at `bclr 20,0` at
///   `0x80006A98`.
/// - Table: slot `2` of `0x802FE418` (word at `0x802FE420`), role unknown.
/// - Observed: `mr r3,r4` discards the incoming `r3`; `bl 0x800B1410`,
///   `rlwinm r3,r3,0,24,31`, `bl 0x800B1310`, then the frame is restored.
///
/// # Arguments
/// * `_this` - incoming `r3`, overwritten before it is read.
/// * `value` - incoming `r4`, forwarded to `0x800B1410`.
///
/// # Returns
/// `0x800B1310`'s `r3`.
///
/// # Confidence
/// medium - the register moves, mask and both call targets are literal; the
/// meaning of the byte passed between the two callees is unknown.
pub unsafe fn get_font_by_res_font_name_80006a70(_this: u32, value: u32) -> u32 {
    let narrowed = platform::call1(0x800B_1410, value) & 0xFF;
    platform::call1(0x800B_1310, narrowed)
}

/// Refreshes an owner word after comparing it with `0x8016A5D0`'s result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F320`.
/// - Address: `0x8000F320`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x8000F364`.
/// - Table: slot `2` of `0x802FE490` (word at `0x802FE498`), role unknown.
/// - Observed: `bl 0x8016A5D0(this)`; `lwz r0,0x1C(this)`;
///   `cmpl cr0,r0,r3`; on inequality `stw 0,0x24(this)` and
///   `bl 0x8016A090(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x1C` owner word is checked; may be null, in which
///   case the call still runs (the original does not test it).
///
/// # Returns
/// Nothing; the shared epilogue returns the caller's `r3` untouched.
///
/// # Safety
/// `this` must be a live object; `0x8016A5D0` and `0x8016A090` use it directly.
///
/// # Confidence
/// medium - the compare, store and call targets are literal; the owner/refresh
/// relationship is inferred from the `+0x24`/`+0x1C` pair.
pub unsafe fn reset_on_change_8000f320(this: usize) {
    let obj8000f320_this = Obj8000f320This::at(this);
    let current = platform::call1(0x8016_A5D0, this as u32);
    if obj8000f320_this.unk_1c() != current {
        obj8000f320_this.set_unk_24(0);
        platform::call1(0x8016_A090, this as u32);
    }
}

/// Refreshes an owner word after comparing it with `0x8016A5D0`'s result.
///
/// Same shape as [`reset_on_change_8000f320`] and byte-identical in `main.dol`; the two
/// table runs install it as separate object callbacks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F410`.
/// - Address: `0x8000F410`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x8000F454`.
/// - Table: slot `2` of `0x802FE430` (word at `0x802FE438`), role unknown.
/// - Observed: `bl 0x8016A5D0(this)`; `lwz r0,0x1C(this)`;
///   `cmpl cr0,r0,r3`; on inequality `stw 0,0x24(this)` and
///   `bl 0x8016A090(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x1C` owner word is checked.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object for the two guest calls.
///
/// # Confidence
/// medium - the body is literal; the duplicate install points show it is a
/// separate callback, not the same address in two slots.
pub unsafe fn reset_on_change_8000f410(this: usize) {
    let obj8000f410_this = Obj8000f410This::at(this);
    let current = platform::call1(0x8016_A5D0, this as u32);
    if obj8000f410_this.unk_1c() != current {
        obj8000f410_this.set_unk_24(0);
        platform::call1(0x8016_A090, this as u32);
    }
}

/// Destroys the sub-object at `+0x8`, the object and its allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F730`.
/// - Address: `0x8000F730`, extent `116` bytes, ending at `bclr 20,0` at
///   `0x8000F7A0`.
/// - Table: slot `0` of `0x802FE430` (word at `0x802FE430`), role unknown.
/// - Observed: `bl 0x8016A630(this+8, -1)`; `cmpi cr0,30,r30,0` then
///   `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x8` sub-object is destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`, matching `mr r3,r30` in the epilogue.
///
/// # Safety
/// A non-null `this` must own a live `+0x8` sub-object and an allocation from
/// the allocator `0x802B9280` releases.
///
/// # Confidence
/// medium - the guard, the `-1` argument, the two calls and the sign test are
/// literal; the sub-object type is inferred.
pub unsafe fn release_resource_8000f730(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A630, this.wrapping_add(0x08) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8016_A030, this as u32, 0);
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Destroys the object through `0x80258780` and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F840`.
/// - Address: `0x8000F840`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x8000F878`.
/// - Table: slot `2` of `0x802FE450` (word at `0x802FE458`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0`; on non-zero `li r4,0` and
///   `bl 0x80258780(this, 0)`; epilogue `mr r3,r31`.
///
/// # Arguments
/// * `this` - object passed to `0x80258780`; may be null.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x80258780` expects.
///
/// # Confidence
/// medium - the single guard and call are literal; the callee's exact destructor
/// contract is not identified.
pub unsafe fn destroy_scn_group_8000f840(this: usize) -> u32 {
    if this != 0 {
        platform::call2(0x8025_8780, this as u32, 0);
    }
    this as u32
}

/// Destroys the sub-object at `+0x8`, the object and its allocation.
///
/// Byte-identical to [`release_resource_8000f730`]; the second table run installs the same
/// callback for a different object kind.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F880`.
/// - Address: `0x8000F880`, extent `116` bytes, ending at `bclr 20,0` at
///   `0x8000F8F0`.
/// - Table: slot `0` of `0x802FE490` (word at `0x802FE490`), role unknown.
/// - Observed: `bl 0x8016A630(this+8, -1)`; `cmpi cr0,30,r30,0` then
///   `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x8` sub-object is destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// Same as [`release_resource_8000f730`].
///
/// # Confidence
/// medium - the body is literal and matches the sibling install; the object
/// kind behind this run is unknown.
pub unsafe fn release_resource_8000f880(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A630, this.wrapping_add(0x08) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8016_A030, this as u32, 0);
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Admits an object through its `+0x0C` virtual method and stores it at
/// `this + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012780`.
/// - Address: `0x80012780`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x800127DC`.
/// - Table: slot `1` of `0x802FEAA0` (word at `0x802FEAA4`), role unknown.
/// - Observed: `lwz r12,0(r31)`/`lwz r12,0x0C(r12)`, `r3 = r31` and
///   `bcctr 20,0`; if the result is non-zero, `stw r31,0x0C(r30)` and
///   `addi r3,r30,4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container whose `+0x0C` word receives the object.
/// * `object` - candidate object; its vtable slot `+0x0C` decides.
///
/// # Returns
/// `this + 4` when the virtual call returned non-zero, otherwise `0`.
///
/// # Safety
/// `object` must carry a valid vtable at `+0`, and `this` must be writable at
/// `+0x0C`.
///
/// # Confidence
/// medium - the vtable slot, store and both returns are literal; the predicate's
/// meaning is inferred from the admission shape.
pub unsafe fn store_object_if_refused_80012780(this: usize, object: u32) -> u32 {
    let obj80012780 = Obj80012780::at(this);
    let vtable = read_u32(object as usize) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
    let admitted = platform::call1(target, object);
    if admitted == 0 {
        obj80012780.set_unk_c(object);
        this.wrapping_add(4) as u32
    } else {
        0
    }
}

/// Forwards `object` through the member-function descriptor at `this + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012910`.
/// - Address: `0x80012910`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8001293C`.
/// - Table: slot `10` of `0x802FF644` (word at `0x802FF66C`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`,
///   `bl 0x802DCBFC`, then the frame is restored.
///
/// # Arguments
/// * `interface` - object carrying the descriptor at `+0x24`.
/// * `object` - receiver passed in `r3` to the resolved method.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// The descriptor at `interface + 0x24` and the object's vtable chain must be
/// live.
///
/// # Confidence
/// high - the register shuffle is the canonical `0x802DCBFC` thunk shape and
/// the descriptor offset is literal.
pub unsafe fn forward_to_interface_call_80012910(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call(interface, object, 0x24)
}

// ===========================================================================
// Lane P20 (leaf slice `l00`) - 25 four-byte leaves in `0x8000F400..0x800124A0`
// ===========================================================================
//
// 25 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Every start was re-read from `work/dol/main.elf`: the
// preceding word is `blr` or zero and the following word is zero, so the
// extent is exactly four bytes. No argument was invented.

// ---------------------------------------------------------------------------
// 0x8000F400 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F400`.
/// - Address: `0x8000F400`, extent `4` bytes, the single word `blr` at
///   `0x8000F400`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `5` of `0x802FE430` (word at `0x802FE444`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_8000f400() {}

// ---------------------------------------------------------------------------
// 0x80010F60 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80010F60`.
/// - Address: `0x80010F60`, extent `4` bytes, the single word `blr` at
///   `0x80010F60`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEB68`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_world_course_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011110 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011110`.
/// - Address: `0x80011110`, extent `4` bytes, the single word `blr` at
///   `0x80011110`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEB98`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_world_course_disp() {}

// ---------------------------------------------------------------------------
// 0x80011230 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011230`.
/// - Address: `0x80011230`, extent `4` bytes, the single word `blr` at
///   `0x80011230`; the preceding word is zero and the following word is zero.
/// - Table: slot `14` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEBF8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_guide_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x800113D0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800113D0`.
/// - Address: `0x800113D0`, extent `4` bytes, the single word `blr` at
///   `0x800113D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC04`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_guide_on_stage_anime_end_check() {}

// ---------------------------------------------------------------------------
// 0x80011460 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011460`.
/// - Address: `0x80011460`, extent `4` bytes, the single word `blr` at
///   `0x80011460`; the preceding word is zero and the following word is zero.
/// - Table: slot `18` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC28`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_guide_disp() {}

// ---------------------------------------------------------------------------
// 0x800115A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800115A0`.
/// - Address: `0x800115A0`, extent `4` bytes, the single word `blr` at
///   `0x800115A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `21` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC4C`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_guide_exit_anime_end_check() {}

// ---------------------------------------------------------------------------
// 0x800115B0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800115B0`.
/// - Address: `0x800115B0`, extent `4` bytes, the single word `blr` at
///   `0x800115B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `26` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC88`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_up_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011630 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011630`.
/// - Address: `0x80011630`, extent `4` bytes, the single word `blr` at
///   `0x80011630`; the preceding word is zero and the following word is zero.
/// - Table: slot `24` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC70`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_up_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x800117A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800117A0`.
/// - Address: `0x800117A0`, extent `4` bytes, the single word `blr` at
///   `0x800117A0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `30` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FECB8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_up_disp() {}

// ---------------------------------------------------------------------------
// 0x800118A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800118A0`.
/// - Address: `0x800118A0`, extent `4` bytes, the single word `blr` at
///   `0x800118A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `38` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED18`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_down_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011920 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011920`.
/// - Address: `0x80011920`, extent `4` bytes, the single word `blr` at
///   `0x80011920`; the preceding word is zero and the following word is zero.
/// - Table: slot `36` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED00`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_down_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011A70 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011A70`.
/// - Address: `0x80011A70`, extent `4` bytes, the single word `blr` at
///   `0x80011A70`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `42` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED48`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_down_disp() {}

// ---------------------------------------------------------------------------
// 0x80011B70 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011B70`.
/// - Address: `0x80011B70`, extent `4` bytes, the single word `blr` at
///   `0x80011B70`; the preceding word is zero and the following word is zero.
/// - Table: slot `50` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEDA8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_left_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011BF0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011BF0`.
/// - Address: `0x80011BF0`, extent `4` bytes, the single word `blr` at
///   `0x80011BF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `48` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED90`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_left_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011D40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011D40`.
/// - Address: `0x80011D40`, extent `4` bytes, the single word `blr` at
///   `0x80011D40`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `54` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEDD8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_left_disp() {}

// ---------------------------------------------------------------------------
// 0x80011E40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011E40`.
/// - Address: `0x80011E40`, extent `4` bytes, the single word `blr` at
///   `0x80011E40`; the preceding word is zero and the following word is zero.
/// - Table: slot `62` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE38`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_right_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80011EC0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011EC0`.
/// - Address: `0x80011EC0`, extent `4` bytes, the single word `blr` at
///   `0x80011EC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `60` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE20`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_right_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x80012010 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012010`.
/// - Address: `0x80012010`, extent `4` bytes, the single word `blr` at
///   `0x80012010`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `66` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE68`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_right_disp() {}

// ---------------------------------------------------------------------------
// 0x80012110 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012110`.
/// - Address: `0x80012110`, extent `4` bytes, the single word `blr` at
///   `0x80012110`; the preceding word is zero and the following word is zero.
/// - Table: slot `74` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEEC8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_shadow_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x800121D0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800121D0`.
/// - Address: `0x800121D0`, extent `4` bytes, the single word `blr` at
///   `0x800121D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `75` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEED4`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_shadow_on_stage_anime_end_check() {}

// ---------------------------------------------------------------------------
// 0x800121E0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800121E0`.
/// - Address: `0x800121E0`, extent `4` bytes, the single word `blr` at
///   `0x800121E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `80` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF10`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_initialize_state_shadow_disp() {}

// ---------------------------------------------------------------------------
// 0x800122A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800122A0`.
/// - Address: `0x800122A0`, extent `4` bytes, the single word `blr` at
///   `0x800122A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `81` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF1C`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_shadow_exit_anime_end_check() {}

// ---------------------------------------------------------------------------
// 0x80012450 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012450`.
/// - Address: `0x80012450`, extent `4` bytes, the single word `blr` at
///   `0x80012450`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `87` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF64`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_scroll_guide_on_stage_anime_end_check() {}

// ---------------------------------------------------------------------------
// 0x800124A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800124A0`.
/// - Address: `0x800124A0`, extent `4` bytes, the single word `blr` at
///   `0x800124A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `90` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF88`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn course_select_guide_finalize_state_scroll_guide_disp() {}

// ---------------------------------------------------------------------------
// 0x8000F030 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Registers a looked-up model with four SDA lists and then writes one value
/// into every node of the model's node collection.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F030`.
/// - Address: `0x8000F030`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x8000F0E8`; the next word is zero and `0x8000F0F0` is the sibling
///   suffix builder.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `bl 0x80168400` with `r3 = this` stores its result at
///   `r1+0x0C`; four `bl 0x80164C50` calls pass `r13-0x7F58`, `-0x7F50`,
///   `-0x7F48`, `-0x7F40` plus `this` and `arg`; the loop calls
///   `0x8023B860(handle, i)`, follows the element's `+0x3C` relative offset
///   plus `0x20`, and calls `0x8023D120(node, 2)` while
///   `i < 0x8023B8C0(handle)`.
///
/// # Arguments
/// * `this` - model holder passed to `0x80168400` and to the four SDA calls.
/// * `arg` - second argument of the four `0x80164C50` registrations.
///
/// # Returns
/// Nothing; the epilogue returns the last callee's `r3`, which callers ignore.
///
/// # Confidence
/// medium - every call target, SDA offset and the `+0x3C`/`+0x20` arithmetic
/// is literal; the roles of the four SDA lists and of `0x8023D120`'s `2` are
/// inferred from the sibling `d3d_set_res_tev_color_all`.
pub unsafe fn init_res_mats_8000f030(this: u32, arg: u32) {
    let model = platform::call1(0x8016_8400, this);
    let mut handle = platform::GuestLocal::at_frame(0x0C, model);
    platform::call3(0x8016_4C50, 0x8042_7728, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7730, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7738, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7740, this, arg);
    let mut index = 0u32;
    loop {
        let count = platform::call1(0x8023_B8C0, handle.as_mut_ptr() as u32);
        if index >= count {
            break;
        }
        let element = platform::call2(0x8023_B860, handle.as_mut_ptr() as u32, index);
        // `addic. r0,r3,28`: the call is skipped when this is zero.
        let node = element.wrapping_add(0x1C);
        if node != 0 {
            let mut slot = platform::GuestLocal::at_frame(0x08, node);
            platform::call2(0x8023_D120, slot.as_mut_ptr() as u32, 2);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8000F1B0 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Three-character suffix builder: the same collection walk as
/// [`d3d_set_res_tev_color_all`](crate::framework::d3d::d3d_set_res_tev_color_all), but it writes through
/// `0x8023D520`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F1B0` (the two-character
///   sibling `0x8000F0F0` is tabled and already reconstructed).
/// - Address: `0x8000F1B0`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x8000F260`; zero words precede `0x8000F270`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `i = 0`; while `i < 0x8023B8C0(handle)` it calls
///   `0x8023B860(handle, i)`, resolves `+0x3C` relative plus `0x20`, loads
///   `*source` into `r1+0x08`, calls `0x8023D520(node, param, &word)` and
///   `0x8023CA80(node, 0)`.
///
/// # Arguments
/// * `handle` - node-collection handle (`r3`), re-read by the count call.
/// * `param` - selector forwarded to `0x8023D520` (`r4`).
/// * `source` - readable pointer whose word is copied into the argument block
///   on every iteration (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is instruction-for-instruction the tabled sibling
/// `0x8000F0F0` with only the writer (`0x8023D520` instead of `0x8023D3C0`)
/// changed, so the argument order follows the reconstructed sibling.
pub unsafe fn apply_res_mat_value_8000f1b0(handle: u32, param: u32, source: u32) {
    let mut index = 0u32;
    loop {
        let count = platform::call1(0x8023_B8C0, handle);
        if index >= count {
            break;
        }
        let element = platform::call2(0x8023_B860, handle, index);
        let element_view = Nw4rG3dResMat::at(element as usize);
        let rel = element_view.unk_3c();
        let node = if rel != 0 {
            element.wrapping_add(rel)
        } else {
            0
        }
        .wrapping_add(0x20);
        let mut slot = platform::GuestLocal::at_frame(0x0C, node);
        let mut point = platform::GuestLocal::at_frame(0x08, platform::read_u32(source as usize));
        platform::call3(
            0x8023_D520,
            slot.as_mut_ptr() as u32,
            param,
            point.as_mut_ptr() as u32,
        );
        platform::call2(0x8023_CA80, slot.as_mut_ptr() as u32, 0);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800125C0 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Rebinds a model when the requested id changes, stopping two collection
/// slots and restoring the manager's "enabled" bit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800125C0`.
/// - Address: `0x800125C0`, extent `212` bytes, ending at the `bclr 20,0` at
///   `0x80012694`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: returns immediately when `[this+0x40C] == id`; otherwise
///   `0x800F9840(id)` is stored at `+0x410`, `id` at `+0x40C`, then
///   `0x80010B50(this, arg)` and (unless `arg == 1`) `0x80010DD0(this)`.
///   The tail clears bit 0 of `[[this+0x3EC]+0xBB]` and calls
///   `0x8008F000(global+8, i, [this+0x408] & 0xFF, id & 0xFF)` for `i = 0,1`;
///   a non-zero result sets bit 0 and stops the loop.
///
/// # Arguments
/// * `this` - object owning the `+0x3EC`/`+0x408`/`+0x40C`/`+0x410` fields.
/// * `id` - requested model id (`r4`).
/// * `arg` - mode word (`r5`); `1` suppresses the second setup call.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, store, mask and call target is literal; the model and
/// manager roles are inferred from the field layout.
pub unsafe fn update_guide_course_800125c0(this: u32, id: u32, arg: u32) {
    let d_course_select_guide = DCourseSelectGuide::at(this as usize);
    if (d_course_select_guide.unk_40c() as u32) == id {
        return;
    }
    let handle = platform::call1(0x800F_9840, id);
    d_course_select_guide.set_unk_410(handle);
    d_course_select_guide.set_unk_40c((id as i32));
    platform::call2(0x8001_0B50, this, arg);
    if arg != 1 {
        platform::call1(0x8001_0DD0, this);
    }
    let manager = d_course_select_guide.unk_3ec();
    let manager_view = Obj800125c0::at(manager as usize);
    let pattern = (d_course_select_guide.unk_408() as u32) & 0xFF;
    let base = platform::read_u32(0x8042_9F7C).wrapping_add(8);
    manager_view.set_unk_bb(manager_view.unk_bb() & 0xFE);
    let mut i = 0u32;
    while i < 2 {
        if platform::call4(0x8008_F000, base, i, pattern, id & 0xFF) != 0 {
            let current = d_course_select_guide.unk_3ec();
            let current_view = Obj800125c0Current::at(current as usize);
            current_view.set_unk_bb((current_view.unk_bb() & 0xFE) | 1);
            break;
        }
        i += 1;
    }
}

/// Initialises a model holder with one point and one pose, without any array
/// clear.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800077A0`.
/// - Address: `0x800077A0`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x80007858`.
/// - Table: none - no data word points at `0x800077A0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `r4`/`r5`/`r6`/`r7` are kept in r29/r30/r31; `bl 0x80007510`
///   (the 4-byte thunk to `0x80164FD0`) is called with `(this, r7, 0)` and a
///   zero result returns `0`; `r4` is stored at `this+8`; the signed `r5`
///   selects `0x8016A2A0(this, r5, 0)`/`0x8016A0F0(this, 7, 1)` or
///   `0x8016A2A0(this, 0, r6)`/`0x8016A0F0(this, 6, 1)`; returns `1`.
///
/// # Arguments
/// * `this` - holder passed to `0x80164FD0` and to the two model-flag calls.
/// * `point` - word stored at `this+8`.
/// * `pose` - signed animation/pose index; negative means "no pose".
/// * `arg_a` - second word of the negative-pose branch (`r6`).
/// * `arg_b` - scene/model parameter forwarded to `0x80164FD0` (`r7`).
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Safety
/// `this` must be a live holder and `point` a readable word.
///
/// # Confidence
/// medium - every call target, branch and store is literal; the role names
/// come from the identical sibling bodies in `framework/d3d.rs`.
pub unsafe fn set_point_and_pose_800077a0(
    this: usize,
    point: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    let obj800077a0_this = Obj800077a0This::at(this);
    // observed 0x800077D4: `bl 0x80007510`, the thunk to 0x80164FD0.
    if platform::call3(0x8016_4FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }
    obj800077a0_this.set_unk_8(point as u32);
    if pose >= 0 {
        platform::call3(0x8016_A2A0, this as u32, pose as u32, 0);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    } else {
        platform::call3(0x8016_A2A0, this as u32, 0, arg_a);
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    }
    1
}

/// Initialises a 200-entry node array and three scene sub-objects.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80007BC0`.
/// - Address: `0x80007BC0`, extent `544` bytes, ending at the `bclr 20,0` at
///   `0x80007DDC`.
/// - Table: none - no data word points at `0x80007BC0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x80007510` (thunk to `0x80164FD0`) is called with
///   `(this, r9, 0)`; pointer arguments are dereferenced one word and passed
///   with `0x802C7C70` to `this+8`, `this+0x28` and `this+0x48`; the signed
///   `r7` picks the `0x8016A2A0`/`0x8016A0F0` pose pair; the loop runs 25
///   times, each pass clearing eight `Vec3`/`f32`/`f32`/`u8` entries, i.e.
///   200 entries at `+0x780` (12-byte), `+0x140` (4-byte), `+0x460`
///   (4-byte) and `+0x78` (1-byte); finally `+0x68` and `+0x6C` become
///   `1.0f` and the halfword at `+0x1270` becomes `0`; returns `1`.
///
/// # Arguments
/// * `this` - holder passed to `0x80164FD0` and the pose calls.
/// * `point_a`, `point_b`, `point_c` - pointers whose first word initialises
///   the three `0x802C7C70` sub-objects.
/// * `pose` - signed animation/pose index (`r7`); negative means "no pose".
/// * `arg_a` - second word of the negative-pose branch (`r8`).
/// * `arg_b` - forwarded to `0x80164FD0` (`r9`).
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Safety
/// `this` must be valid up to `+0x1272`; the three pointers must each be
/// readable for one word.
///
/// # Confidence
/// medium - the extent, loop count and array tiling (`0x78`/`0x140`/`0x460`/
/// `0x780` tile exactly to `0x10E0`) are literal; the pointer roles are
/// inferred from the sibling `init_150_node_array` body.
pub unsafe fn init_nodes_and_scene_sub_objects_80007bc0(
    this: usize,
    point_a: usize,
    point_b: usize,
    point_c: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    let obj80007bc0_this = Obj80007bc0This::at(this);
    // observed 0x80007BEC..0x80007BF4: `r4 = r9`, `r5 = 0`,
    // `bl 0x80007510` (thunk to 0x80164FD0).
    if platform::call3(0x8016_4FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }
    let mut word = crate::platform::GuestLocal::new([0u32; 1]);
    word[0] = platform::read_u32(point_a);
    platform::call6(
        0x802C_7C70,
        (this + 8) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_b);
    platform::call6(
        0x802C_7C70,
        (this + 0x28) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_c);
    platform::call6(
        0x802C_7C70,
        (this + 0x48) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    if pose < 0 {
        platform::call3(0x8016_A2A0, this as u32, 0, arg_a);
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    } else {
        platform::call3(0x8016_A2A0, this as u32, pose as u32, 0);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    let mut i = 0usize;
    while i < 200 {
        Obj80007bc0This::at(this).set_unk_780_by_c(i, 0.0);
        Obj80007bc0This::at(this).set_unk_784_by_c(i, 0.0);
        Obj80007bc0This::at(this).set_unk_788_by_c(i, 0.0);
        Obj80007bc0This::at(this).set_unk_140_by_4(i, 0.0);
        Obj80007bc0This::at(this).set_unk_460_by_4(i, 0.0);
        Obj80007bc0This::at(this).set_unk_78_by_1(i, 0);
        i += 1;
    }
    // observed 0x80007DB0..0x80007DC4: `lfs` of `1.0f` at 0x8042B0A4 into
    // +0x68/+0x6C and the zero halfword at +0x1270.
    obj80007bc0_this.set_unk_68(1.0);
    obj80007bc0_this.set_unk_6c(1.0);
    obj80007bc0_this.set_unk_1270(0);
    1
}

/// Initialises a 500-entry node array with two colour byte runs.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80008A70`.
/// - Address: `0x80008A70`, extent `476` bytes, ending at the `bclr 20,0` at
///   `0x80008C48`.
/// - Table: none - no data word points at `0x80008A70` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x80007510` (thunk to `0x80164FD0`) gets `(this, r9, 0)`;
///   `0x802C7C70` receives the dereferenced pointers at `this+0x0C`,
///   `this+0x2C` and `this+0x4C`; the signed `r7` selects the
///   `0x8016A2A0`/`0x8016A0F0` pose pair; a 500-pass loop clears two `Vec3`
///   arrays (`+0x3EEC`, `+0x565C`), two `f32` arrays (`+0x2F4C`, `+0x371C`),
///   two `u32` arrays (`+0x277C`, `+0x100C`), a `u16` pair (`+0x6DCC`,
///   `+0x71B4`) and an interleaved `f32` pair (`+0x6C`/`+0x70`), and writes
///   the four bytes of `0xFFFFFF00` (`r2-0x7FB8`, `0x8042B0C8`) to
///   `+0x17DC..+0x17DF` and `+0x1FAC..+0x1FAF`; the count `500` is stored at
///   `this+8`; returns `1`.
///
/// # Arguments
/// * `this` - holder passed to `0x80164FD0`.
/// * `point_a`, `point_b`, `point_c` - pointers dereferenced into the three
///   `0x802C7C70` sub-objects (`r4`, `r5`, `r6`).
/// * `pose` - signed animation/pose index (`r7`).
/// * `arg_a` - second word of the negative-pose branch (`r8`).
/// * `arg_b` - forwarded to `0x80164FD0` (`r9`).
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Safety
/// `this` must be valid up to `+0x71B6`; each pointer readable for one word.
///
/// # Confidence
/// medium - every store, loop bound and the colour word are literal; the
/// pointer roles are inferred from the `d3d` node-array siblings.
pub unsafe fn init_nodes_and_colour_arrays_80008a70(
    this: usize,
    point_a: usize,
    point_b: usize,
    point_c: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    let obj80008a70_this = Obj80008a70This::at(this);
    if platform::call3(0x8016_4FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }
    let mut word = crate::platform::GuestLocal::new([0u32; 1]);
    word[0] = platform::read_u32(point_a);
    platform::call6(
        0x802C_7C70,
        (this + 0x0C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_b);
    platform::call6(
        0x802C_7C70,
        (this + 0x2C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_c);
    platform::call6(
        0x802C_7C70,
        (this + 0x4C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    if pose < 0 {
        platform::call3(0x8016_A2A0, this as u32, 0, arg_a);
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    } else {
        platform::call3(0x8016_A2A0, this as u32, pose as u32, 0);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    // observed 0x80008B84: the colour word `0xFFFFFF00` is read from
    // `0x8042B0C8` (`r2-0x7FB8`).
    let colour = platform::read_u32(0x8042_B0C8);
    let bytes = colour.to_be_bytes();
    let zero = 0.0f32;
    let mut i = 0usize;
    while i < 500 {
        Obj80008a70This::at(this).set_unk_3eec_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_3ef0_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_3ef4_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_565c_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_5660_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_5664_by_c(i, zero);
        Obj80008a70This::at(this).set_unk_2f4c_by_4(i, zero);
        Obj80008a70This::at(this).set_unk_371c_by_4(i, zero);
        Obj80008a70This::at(this).set_unk_277c_by_4(i, 0);
        Obj80008a70This::at(this).set_unk_100c_by_4(i, 0);
        Obj80008a70This::at(this).set_unk_17dc_by_1(i * 4, bytes[0]);
        Obj80008a70This::at(this).set_unk_17dd_by_1(i * 4, bytes[1]);
        Obj80008a70This::at(this).set_unk_17de_by_1(i * 4, bytes[2]);
        Obj80008a70This::at(this).set_unk_17df_by_1(i * 4, bytes[3]);
        Obj80008a70This::at(this).set_unk_1fac_by_1(i * 4, bytes[0]);
        Obj80008a70This::at(this).set_unk_1fad_by_1(i * 4, bytes[1]);
        Obj80008a70This::at(this).set_unk_1fae_by_1(i * 4, bytes[2]);
        Obj80008a70This::at(this).set_unk_1faf_by_1(i * 4, bytes[3]);
        Obj80008a70This::at(this).set_unk_6dcc_by_2(i, 0);
        Obj80008a70This::at(this).set_unk_71b4_by_2(i, 0);
        Obj80008a70This::at(this).set_unk_6c_by_8(i, zero);
        Obj80008a70This::at(this).set_unk_70_by_8(i, zero);
        i += 1;
    }
    obj80008a70_this.set_unk_8(500);
    1
}

/// Initialises a 75-entry node array with two colour byte runs.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80009220`.
/// - Address: `0x80009220`, extent `476` bytes, ending at the `bclr 20,0` at
///   `0x800093F8`.
/// - Table: none - no data word points at `0x80009220` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: same descriptor/pose prologue as [`init_nodes_and_colour_arrays_80008a70`], then a
///   75-pass loop clearing two `Vec3` arrays (`+0x9CC`, `+0xD50`), two `f32`
///   arrays (`+0x774`, `+0x8A0`), two `u32` arrays (`+0x648`, `+0x2C4`), a
///   `u16` pair (`+0x10D4`, `+0x116A`) and an interleaved `f32` pair
///   (`+0x6C`/`+0x70`), with the four bytes of `0xFFFFFF00`
///   (`r2-0x7FB4`, `0x8042B0CC`) written to `+0x3F0..+0x3F3` and
///   `+0x51C..+0x51F`; the count `75` is stored at `this+8`; returns `1`.
///
/// # Arguments
/// * `this` - holder passed to `0x80164FD0`.
/// * `point_a`, `point_b`, `point_c` - pointers for the three `0x802C7C70`
///   sub-objects.
/// * `pose` - signed animation/pose index (`r7`).
/// * `arg_a` - second word of the negative-pose branch (`r8`).
/// * `arg_b` - forwarded to `0x80164FD0` (`r9`).
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Safety
/// `this` must be valid up to `+0x116C`; each pointer readable for one word.
///
/// # Confidence
/// medium - the loop bound and every offset are literal; the pointer roles
/// are inferred from [`init_nodes_and_colour_arrays_80008a70`].
pub unsafe fn init_nodes_and_colour_arrays_80009220(
    this: usize,
    point_a: usize,
    point_b: usize,
    point_c: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    let obj80009220_this = Obj80009220This::at(this);
    if platform::call3(0x8016_4FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }
    let mut word = crate::platform::GuestLocal::new([0u32; 1]);
    word[0] = platform::read_u32(point_a);
    platform::call6(
        0x802C_7C70,
        (this + 0x0C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_b);
    platform::call6(
        0x802C_7C70,
        (this + 0x2C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    word[0] = platform::read_u32(point_c);
    platform::call6(
        0x802C_7C70,
        (this + 0x4C) as u32,
        word.as_mut_ptr() as u32,
        0,
        0,
        1,
        1,
    );
    if pose < 0 {
        platform::call3(0x8016_A2A0, this as u32, 0, arg_a);
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    } else {
        platform::call3(0x8016_A2A0, this as u32, pose as u32, 0);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    let colour = platform::read_u32(0x8042_B0CC);
    let bytes = colour.to_be_bytes();
    let zero = 0.0f32;
    let mut i = 0usize;
    while i < 75 {
        Obj80009220This::at(this).set_unk_9cc_by_c(i, zero);
        Obj80009220This::at(this).set_unk_9d0_by_c(i, zero);
        Obj80009220This::at(this).set_unk_9d4_by_c(i, zero);
        Obj80009220This::at(this).set_unk_d50_by_c(i, zero);
        Obj80009220This::at(this).set_unk_d54_by_c(i, zero);
        Obj80009220This::at(this).set_unk_d58_by_c(i, zero);
        Obj80009220This::at(this).set_unk_774_by_4(i, zero);
        Obj80009220This::at(this).set_unk_8a0_by_4(i, zero);
        Obj80009220This::at(this).set_unk_648_by_4(i, 0);
        Obj80009220This::at(this).set_unk_2c4_by_4(i, 0);
        Obj80009220This::at(this).set_unk_3f0_by_4(i, bytes[0]);
        Obj80009220This::at(this).set_unk_3f1_by_4(i, bytes[1]);
        Obj80009220This::at(this).set_unk_3f2_by_4(i, bytes[2]);
        Obj80009220This::at(this).set_unk_3f3_by_4(i, bytes[3]);
        Obj80009220This::at(this).set_unk_51c_by_4(i, bytes[0]);
        Obj80009220This::at(this).set_unk_51d_by_4(i, bytes[1]);
        Obj80009220This::at(this).set_unk_51e_by_4(i, bytes[2]);
        Obj80009220This::at(this).set_unk_51f_by_4(i, bytes[3]);
        Obj80009220This::at(this).set_unk_10d4_by_2(i, 0);
        Obj80009220This::at(this).set_unk_116a_by_2(i, 0);
        Obj80009220This::at(this).set_unk_6c_by_8(i, zero);
        Obj80009220This::at(this).set_unk_70_by_8(i, zero);
        i += 1;
    }
    obj80009220_this.set_unk_8(75);
    1
}

/// Initialises a 100-entry node array and five scene sub-objects.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000A0C0`.
/// - Address: `0x8000A0C0`, extent `780` bytes, ending at the `bclr 20,0` at
///   `0x8000A3C8`.
/// - Table: none - no data word points at `0x8000A0C0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `r4` is reloaded from the caller's first stack word
///   (`0x48(r1)` with a `0x40` frame) and passed with `this` to `0x80007510`
///   (thunk to `0x80164FD0`); five pointers (`r4..r8`) are dereferenced into
///   `0x802C7C70` sub-objects at `this+8`, `+0x28`, `+0x48`, `+0x68` and
///   `+0x88`; signed `r9` picks the pose pair (`r10` is its negative-branch
///   word); a 12-pass loop plus a four-entry peeled tail clears 100 entries
///   (Vec3 at `+0xB9C`, `f32` at `+0x55C` and `+0x6EC`, `u32` at `+0x3CC`,
///   `u8` at `+0x1114`); finally byte `0xA8` is cleared; returns `1`.
///
/// # Arguments
/// * `this` - holder passed to `0x80164FD0`.
/// * `point_a`..`point_e` - the five `r4..r8` pointers.
/// * `pose` - signed animation/pose index (`r9`).
/// * `arg_a` - negative-pose word (`r10`).
/// * `arg_b` - the caller's first stack word (ninth argument).
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Safety
/// `this` must be valid up to `+0x1218`; each pointer readable for one word.
///
/// # Confidence
/// medium - the 12 + 4 unrolling, every offset and the stack argument slot
/// are literal; the pointer roles follow the `d3d` siblings.
pub unsafe fn init_five_scene_sub_objects_8000a0c0(
    this: usize,
    point_a: usize,
    point_b: usize,
    point_c: usize,
    point_d: usize,
    point_e: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    let obj8000a0c0_this = Obj8000a0c0This::at(this);
    // observed 0x8000A0D8..0x8000A0FC: `lwz r4,0x48(r1)`, `r5 = 0`,
    // `bl 0x80007510` (thunk to 0x80164FD0).
    if platform::call3(0x8016_4FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }
    let mut word = crate::platform::GuestLocal::new([0u32; 1]);
    let mut i = 0usize;
    while i < 5 {
        let point = match i {
            0 => point_a,
            1 => point_b,
            2 => point_c,
            3 => point_d,
            _ => point_e,
        };
        word[0] = platform::read_u32(point);
        platform::call6(
            0x802C_7C70,
            (this + 8 + i * 0x20) as u32,
            word.as_mut_ptr() as u32,
            0,
            0,
            1,
            1,
        );
        i += 1;
    }
    if pose < 0 {
        platform::call3(0x8016_A2A0, this as u32, 0, arg_a);
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    } else {
        platform::call3(0x8016_A2A0, this as u32, pose as u32, 0);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    let zero = 0.0f32;
    let mut i = 0usize;
    while i < 100 {
        Obj8000a0c0This::at(this).set_unk_b9c_by_c(i, zero);
        Obj8000a0c0This::at(this).set_unk_ba0_by_c(i, zero);
        Obj8000a0c0This::at(this).set_unk_ba4_by_c(i, zero);
        Obj8000a0c0This::at(this).set_unk_55c_by_4(i, zero);
        Obj8000a0c0This::at(this).set_unk_6ec_by_4(i, zero);
        Obj8000a0c0This::at(this).set_unk_3cc_by_4(i, 0);
        Obj8000a0c0This::at(this).set_unk_1114_by_1(i, 0);
        i += 1;
    }
    obj8000a0c0_this.set_unk_a8(0);
    1
}

/// Copies one byte record from a named sub-object into a four-byte output.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000D500`.
/// - Address: `0x8000D500`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x8000D5A8`.
/// - Table: none - no data word points at `0x8000D500` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x80168400(r4)` result goes to a stack word passed with `r5`
///   to `0x8023B800`; the returned `+0x3C` word is added to the pointer (or
///   zero when absent), advanced by `0x20`, and passed with `r6` and a second
///   stack word to `0x8023D300`; four bytes from the second word are stored
///   at `[r3..r3+4]`; returns `1`.
///
/// # Arguments
/// * `out` - destination of the four copied bytes (`r3`).
/// * `source` - argument to `0x80168400` (`r4`).
/// * `name` - second word passed to `0x8023B800` (`r5`).
/// * `key` - word passed to `0x8023D300` (`r6`).
///
/// # Returns
/// `1`.
///
/// # Safety
/// `out` must be writable for four bytes; the two guest helpers must accept
/// the supplied words.
///
/// # Confidence
/// medium - every offset and call is literal; the record/name roles are
/// inferred from the sibling 0x8000D5B0 body, which differs only in the
/// `0x8023D300`/`0x8023D460` target.
pub unsafe fn copy_record_bytes_8000d500(out: usize, source: u32, name: u32, key: u32) -> u32 {
    let mut handle = crate::platform::GuestLocal::new([0u32; 1]);
    let mut target = crate::platform::GuestLocal::new([0u32; 1]);
    let mut record = crate::platform::GuestLocal::new([0u32; 1]);
    handle[0] = platform::call1(0x8016_8400, source);
    let found = platform::call2(
        0x8023_B800,
        handle.as_mut_ptr() as u32,
        name,
    );
    let found_view = Nw4rG3dResMat::at(found as usize);
    let offset = found_view.unk_3c();
    let base = if offset == 0 {
        0
    } else {
        found.wrapping_add(offset)
    };
    target[0] = base.wrapping_add(0x20);
    platform::call3(
        0x8023_D300,
        target.as_mut_ptr() as u32,
        key,
        record.as_mut_ptr() as u32,
    );
    let bytes = record[0].to_be_bytes();
    platform::write_u8(out, bytes[0]);
    platform::write_u8(out + 1, bytes[1]);
    platform::write_u8(out + 2, bytes[2]);
    platform::write_u8(out + 3, bytes[3]);
    1
}

/// Programs a render-state block and submits four quads from `this+0x28`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000AB50`.
/// - Address: `0x8000AB50`, extent `760` bytes, ending at the `bclr 20,0` at
///   `0x8000AE44`.
/// - Table: none - no data word points at `0x8000AB50` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x801C74C0(this+8, 0)`; the 23-call GX state block below;
///   `0x801C8920(0.0f, 0.0f, 0.0f, 0.0f, 0, &word)`; the two words at
///   `this+0x58`/`this+0x5C` go through `0x801C8430`; the `0x802540B0` /
///   `0x801C07A0` / `0x8016A190` / `0x801C0540` / `0x801C9940` /
///   `0x801C9A60` matrix-and-model sequence; then `0x801C5570(128, 0, 4)`
///   and four textured quads from `this+0x28..+0x54` whose two attribute
///   bytes are `(0,0)`, `(1,0)`, `(1,1)` and `(0,1)`.
///
/// # Arguments
/// * `this` - render object; needs valid words up to `+0x5C`.
///
/// # Returns
/// Nothing. The original leaves `r3` pointing at the GX FIFO (`0xCC010000`)
/// because the last `lis r3,0xCC01` is never reloaded; callers ignore it.
///
/// # Safety
/// The GX pipeline must be initialised and `this+8` a live model sub-object.
///
/// # Confidence
/// medium - every call, literal and FIFO word is observed; the GX state names
/// and the visual meaning of the quads are not.
pub unsafe fn draw_four_textured_quads_8000ab50(this: usize) {
    let obj8000ab50_this = Obj8000ab50This::at(this);
    platform::call2(0x801C_74C0, (this + 8) as u32, 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 1);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    // observed 0x8000ACD8..0x8000AD44: stack word at r1+0x10 is zero; the
    // colour call's four floats are the 0.0f at 0x8042B0A0.
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 32]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(
        0x801C_8920usize,
        fn(f32, f32, f32, f32, u32, u32)
    );
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::write_u32(at(0x0C) as usize, obj8000ab50_this.unk_58());
    platform::call2(0x801C_8430, 1, at(0x0C));
    platform::write_u32(at(0x08) as usize, obj8000ab50_this.unk_5c());
    platform::call2(0x801C_8430, 2, at(0x08));
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, this as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    platform::call3(0x801C_5570, 128, 0, 4);
    // Four quads: (x, y, z, attr0, attr1).  The attribute bytes come from
    // r31 = 0 and r0 = 1, set at 0x8000ACDC and 0x8000ADB4.
    let quad = |offset: usize| {
        platform::write_f32(0xCC00_8000, Obj8000ab50This::at(this).unk_0_by_1(offset));
        platform::write_f32(0xCC00_8000, Obj8000ab50This::at(this).unk_4_by_1(offset));
        platform::write_f32(0xCC00_8000, Obj8000ab50This::at(this).unk_8_by_1(offset));
    };
    quad(0x28);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_u8(0xCC00_8000, 0);
    quad(0x34);
    platform::write_u8(0xCC00_8000, 1);
    platform::write_u8(0xCC00_8000, 0);
    quad(0x40);
    platform::write_u8(0xCC00_8000, 1);
    platform::write_u8(0xCC00_8000, 1);
    quad(0x4C);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_u8(0xCC00_8000, 1);
}


/// Programs a render-state block and submits one rectangle from the model
/// scale at `this+0x0C`/`this+0x10`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80007860`.
/// - Address: `0x80007860`, extent `860` bytes, ending at the `bclr 20,0` at
///   `0x80007BB8`.
/// - Table: none - no data word points at `0x80007860` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x802C22C0(*(this+8))`; the 23-call GX block; the colour call
///   `0x801C8920(0.0f, 0.0f, 0.0f, 0.0f, 0, &word)`; `this+0x14`/`this+0x18`
///   through `0x801C8430`; the matrix/model sequence; then the `u16` at
///   `*(this+8)+2` is widened by the `0x43300000`/`2^52` idiom and scaled by
///   the `0.5f` at `0x8042B098`, producing `f31 = 0.5*u16*(this+0x0C)` and
///   `f29 = 0.5*u16*(this+0x10)`; `0x801C5570(128, 0, 4)` and one textured
///   quad `(-f31, f29)`, `(f31, f29)`, `(f31, -f29)`, `(-f31, -f29)`.
///
/// # Arguments
/// * `this` - render object; needs valid words up to `+0x18`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The GX pipeline must be initialised and `this+8` a live model sub-object.
///
/// # Confidence
/// medium - every call, literal and FIFO word is observed; the GX state names
/// and the rectangle's visual meaning are not.
pub unsafe fn draw_sized_quad_80007860(this: usize) {
    let obj80007860_this = Obj80007860This::at(this);
    let model = obj80007860_this.unk_8();
    let model_view = EGGResTIMG::at(model as usize);
    platform::call2(0x802C_22C0, model, 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 32]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(
        0x801C_8920usize,
        fn(f32, f32, f32, f32, u32, u32)
    );
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::write_u32(at(0x0C) as usize, obj80007860_this.unk_14());
    platform::call2(0x801C_8430, 1, at(0x0C));
    platform::write_u32(at(0x08) as usize, obj80007860_this.unk_18());
    platform::call2(0x801C_8430, 2, at(0x08));
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::call2(0x801C_07A0, at(0x48), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, this as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    // observed 0x80007AE4/0x80007AEC: the u16s at model+2 and model+4 are
    // widened by the `2^52` bias at 0x8042B0A8 and scaled by the 0.5f at
    // 0x8042B098; +2 sizes x (`this+0x0C`), +4 sizes y (`this+0x10`).
    let width = model_view.unk_2() as f32;
    let height = platform::read_u16(model as usize + 4) as f32;
    let half_w = platform::fmuls(0.5, width as f64);
    let half_h = platform::fmuls(0.5, height as f64);
    let f31 = platform::fmuls(half_w as f64, obj80007860_this.unk_c() as f64);
    let f29 = platform::fmuls(half_h as f64, obj80007860_this.unk_10() as f64);
    let f30 = -f31;
    let f28 = -f29;
    platform::call3(0x801C_5570, 128, 0, 4);
    platform::write_f32(0xCC00_8000, f30);
    platform::write_f32(0xCC00_8000, f29);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_f32(0xCC00_8000, f31);
    platform::write_f32(0xCC00_8000, f29);
    platform::write_u8(0xCC00_8000, 1);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_f32(0xCC00_8000, f31);
    platform::write_f32(0xCC00_8000, f28);
    platform::write_u8(0xCC00_8000, 1);
    platform::write_u8(0xCC00_8000, 1);
    platform::write_f32(0xCC00_8000, f30);
    platform::write_f32(0xCC00_8000, f28);
    platform::write_u8(0xCC00_8000, 0);
    platform::write_u8(0xCC00_8000, 1);
}

/// Programs a render-state block and submits a 150-strip texture band.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800086C0`.
/// - Address: `0x800086C0`, extent `936` bytes, ending at the `bclr 20,0` at
///   `0x80008A64`.
/// - Table: none - no data word points at `0x800086C0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x801C74C0(this+8, 0)`; the 23-call GX block with
///   `0x801C8E70(0, 3, 0)`; the colour call; `this+0x30`/`this+0x34` through
///   `0x801C8430`; the matrix/model sequence; then 150 passes of
///   `f2 = (1.0f + 0.1f*(i&7)) * f32[this+0x580+i*12+8] *
///   f32[this+0xD0+i*4]`, with the eight combinations of
///   `f32[this+0x580+i*12+0/4] Â± f2` submitted as one textured quad.
///
/// # Arguments
/// * `this` - render object; needs valid words up to `+0x34` and arrays at
///   `+0xD0` and `+0x580`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The GX pipeline must be initialised and the two arrays readable for 150
/// entries.
///
/// # Confidence
/// medium - the loop bound, bias idiom, constants (`0.1f`, `1.0f`) and every
/// FIFO word are observed; the band's visual meaning is not.
pub unsafe fn draw_quads_800086c0(this: usize) {
    let obj800086c0_this = Obj800086c0This::at(this);
    platform::call2(0x801C_74C0, (this + 8) as u32, 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 0, 3, 0);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 32]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(
        0x801C_8920usize,
        fn(f32, f32, f32, f32, u32, u32)
    );
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::write_u32(at(0x0C) as usize, obj800086c0_this.unk_30());
    platform::call2(0x801C_8430, 1, at(0x0C));
    platform::write_u32(at(0x08) as usize, obj800086c0_this.unk_34());
    platform::call2(0x801C_8430, 2, at(0x08));
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::call2(0x801C_07A0, at(0x48), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, this as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    let mut i = 0usize;
    while i < 150 {
        // observed 0x8000896C: `xoris` + `2^52 + 2^31` at 0x8042B0C0 makes
        // `(i & 7)`; 0.1f at 0x8042B0B0 and 1.0f at 0x8042B0A4.
        let scale = platform::fadds(
            1.0,
            platform::fmuls(0.1_f32 as f64, (i & 7) as f64) as f64,
        );
        let tri = this + 0x580 + i * 12;
        let tri_view = Obj800086c0::at(tri);
        let f3 = tri_view.unk_8();
        let f2raw = Obj800086c0This::at(this).unk_d0_by_4(i);
        let f2 = platform::fmuls(
            platform::fmuls(scale as f64, f3 as f64) as f64,
            f2raw as f64,
        );
        let f1v = tri_view.unk_0();
        let f0v = tri_view.unk_4();
        let f28 = platform::fadds(f1v as f64, f2 as f64);
        let f27 = platform::fsubs(f1v as f64, f2 as f64);
        let f26 = platform::fadds(f0v as f64, f2 as f64);
        let f25 = platform::fsubs(f0v as f64, f2 as f64);
        platform::call3(0x801C_5570, 128, 0, 4);
        platform::write_f32(0xCC00_8000, f27);
        platform::write_f32(0xCC00_8000, f26);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_f32(0xCC00_8000, f28);
        platform::write_f32(0xCC00_8000, f26);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_f32(0xCC00_8000, f28);
        platform::write_f32(0xCC00_8000, f25);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_f32(0xCC00_8000, f27);
        platform::write_f32(0xCC00_8000, f25);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_u8(0xCC00_8000, 1);
        i += 1;
    }
}

/// Programs a render-state block and submits a 20-strip texture band.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000AFA0`.
/// - Address: `0x8000AFA0`, extent `884` bytes, ending at the `bclr 20,0` at
///   `0x8000B310`.
/// - Table: none - no data word points at `0x8000AFA0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x801C74C0(this+8, 0)`; the 23-call GX block with
///   `0x801C8E70(1, 3, 0)` and a following `0x801C9D60(1)`; the colour call;
///   the matrix/model sequence; then a 20-pass loop over
///   `f32[this+0x188+i*12]`/`f32[this+0x18C+i*12]` and
///   `f32[this+0x278+i*4]`, with `0x801C74C0(this+32*u8[this+0x2DC+i]+8, 0)`,
///   two `0x801C8430` words from `+0x2F0`/`+0x340`, and a textured quad of
///   the four `a Â± b` combinations.
///
/// # Arguments
/// * `this` - render object; needs valid words up to `+0x340`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The GX pipeline must be initialised and the arrays readable for 20
/// entries.
///
/// # Confidence
/// medium - the loop bound, offsets and every FIFO word are observed; the
/// band's visual meaning is not.
pub unsafe fn draw_twenty_quads_8000afa0(this: usize) {
    platform::call2(0x801C_74C0, (this + 8) as u32, 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    platform::call1(0x801C_9D60, 1);
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 32]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(
        0x801C_8920usize,
        fn(f32, f32, f32, f32, u32, u32)
    );
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::call2(0x801C_07A0, at(0x48), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, this as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    let mut i = 0usize;
    while i < 20 {
        let f2 = Obj8000afa0This::at(this).unk_188_by_c(i);
        let f1v = Obj8000afa0This::at(this).unk_278_by_4(i);
        let f0v = Obj8000afa0This::at(this).unk_18c_by_c(i);
        let slot = Obj8000afa0This::at(this).unk_2dc_by_1(i) as usize * 32;
        platform::call2(0x801C_74C0, (this + slot + 8) as u32, 0);
        let f31 = platform::fadds(f2 as f64, f1v as f64);
        let f30 = platform::fsubs(f2 as f64, f1v as f64);
        let f29 = platform::fadds(f0v as f64, f1v as f64);
        let f28 = platform::fsubs(f0v as f64, f1v as f64);
        platform::write_u32(
            at(0x0C) as usize,
            Obj8000afa0This::at(this).unk_2f0_by_4(i),
        );
        platform::call2(0x801C_8430, 1, at(0x0C));
        platform::write_u32(
            at(0x08) as usize,
            Obj8000afa0This::at(this).unk_340_by_4(i),
        );
        platform::call2(0x801C_8430, 2, at(0x08));
        platform::call3(0x801C_5570, 128, 0, 4);
        platform::write_f32(0xCC00_8000, f30);
        platform::write_f32(0xCC00_8000, f29);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_f32(0xCC00_8000, f31);
        platform::write_f32(0xCC00_8000, f29);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_f32(0xCC00_8000, f31);
        platform::write_f32(0xCC00_8000, f28);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_u8(0xCC00_8000, 1);
        platform::write_f32(0xCC00_8000, f30);
        platform::write_f32(0xCC00_8000, f28);
        platform::write_u8(0xCC00_8000, 0);
        platform::write_u8(0xCC00_8000, 1);
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// Destroys the sub-object at `+0x24`, the object and its allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80006930`.
/// - Address: `0x80006930`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x8000699C`.
/// - Table: slot `0` of `0x802FE418` (word at `0x802FE418`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the whole body (the same test is
///   repeated once); `addic. r3,r3,36` guards `bl 0x80229030(this+0x24, 0)`;
///   `bl 0x802B63B0(this, 0)` follows; `cmpi cr0,31,r31,0` then branches on
///   `LT` before `bl 0x802B9280(this)`; epilogue `mr r3,r30`.
///
/// # Arguments
/// * `this` - object whose `+0x24` sub-object is destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`, as the shipped `mr r3,r30` epilogue does.
///
/// # Safety
/// A non-null `this` must own a live `+0x24` sub-object and an allocation
/// from the allocator `0x802B9280` releases.
///
/// # Confidence
/// medium - every branch, store and call target is literal; the role of
/// `+0x24` and of the `r4` flag word is inferred. Same body shape as
/// `release_object_800067e0`.
pub unsafe fn release_object_80006930(this: usize, flags: i32) -> u32 {
    if this != 0 {
        if this != 0 {
            if (this as u32).wrapping_add(0x24) != 0 {
                platform::call2(0x8022_9030, (this as u32).wrapping_add(0x24), 0);
            }
            platform::call2(0x802B_63B0, this as u32, 0);
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}


// ---------------------------------------------------------------------------
// Phase 1.5 lane P70: unreferenced `.text` starts (no data word names them).
//
// Source slice: `work/phase15/v2/v00.tsv`.  Of its 28 prologue-shaped starts,
// 19 are the trailing `bclr 20,0` of the function before them (the scan sees a
// `blr` after a branch); only the nine real starts are transcribed here.  Every
// body carries `# Original (untabled)`, is placed by address and never gets a
// ledger row.
// ---------------------------------------------------------------------------

/// Calls the game's 256-step sine table (`0x80237BD0`) with one angle in
/// 256-units-per-turn fixed point.
unsafe fn p70_sin(angle: f32) -> f32 {
    let f = crate::platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    f(angle)
}

/// Calls the game's 256-step cosine table (`0x80237C40`) with one angle in
/// 256-units-per-turn fixed point.
unsafe fn p70_cos(angle: f32) -> f32 {
    let f = crate::platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32);
    f(angle)
}

/// Initialises the 500-entry two-layer scene band on the object at
/// `this` and draws it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80008C50`.
/// - Address: `0x80008C50`, extent `0x5C8` bytes (end `0x80009218`), ending at
///   the `bclr 20,0` at `0x80009214`.
/// - Table: none - no data word points at `0x80008C50` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x802DCD40` is `_savegpr_N`; `r15` = `this`;
///   `0x801C74C0(r15+0x0C/0x2C/0x4C, 0/1/2)`; the 23-call GX state block;
///   `0x801C8920(0,0,0,0,0,&zero)`; the matrix/model sequence; then a
///   `*(u32*)(g+8)`-pass loop over `Vec3(g+0x3EEC+i*12)` and
///   `Vec3(g+0x565C+i*12)`, the two attribute words at `g+0x17DC+i*4` /
///   `g+0x1FAC+i*4`, the flag byte at `g+0x17DF+i*4`, the two radii at
///   `g+0x6C+i*8`/`g+0x70+i*8` and the signed halfword angle at `g+0x71B4+i*2`,
///   emitting one four-corner quad per entry.
///
/// # Arguments
/// * `this` - the band object (`r3`).
///
/// # Returns
/// Nothing; the original leaves `r3 = 0`.
///
/// # Safety
/// `this` must be a live band object whose arrays hold
/// `*(g+8)` entries.
///
/// # Confidence
/// medium - every call, stride, offset and literal is observed; the visual
/// meaning of the band and the roles of the attribute words are inferred from
/// the sibling `init_nodes_and_colour_arrays_80008a70`/`init_nodes_and_colour_arrays_80009220` bodies.
pub unsafe fn draw_rotated_quads_80008c50(this: usize) {
    // `bl 0x802DCD40` only saves registers (`_savegpr_N`): r3 is still `this`.
    let g = this;
    let g_view = Obj80008c50G::at(g);
    platform::call2(0x801C_74C0, (g + 0x0C) as u32, 0);
    platform::call2(0x801C_74C0, (g + 0x2C) as u32, 1);
    platform::call2(0x801C_74C0, (g + 0x4C) as u32, 2);
    p70_gx_state_block(15);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 36]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x20) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x20));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x24) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x24), at(0x68));
    platform::call2(0x801C_07A0, at(0x68), at(0x68));
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::write_f32(at(0x84) as usize, 0.0);
    platform::write_f32(at(0x94) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x38));
    platform::call3(0x801C_0540, at(0x38), at(0x68), at(0x38));
    platform::call2(0x801C_9940, at(0x38), 0);
    platform::call1(0x801C_9A60, 0);
    // observed 0x800091A4: the count is reloaded and compared signed (`cmpw`)
    // on every pass.
    let mut i = 0usize;
    while (i as i32) < g_view.unk_8() as i32 {
        if Obj80008c50G::at(g).unk_17df_by_4(i) != 0 {
            match i % 3 {
                 0 => { platform::call4(0x801C_8790, 0, 0, 0, 4); }
                 1 => { platform::call4(0x801C_8790, 0, 0, 1, 4); }
                 _ => { platform::call4(0x801C_8790, 0, 0, 2, 4); }
            }
            let a = g + 0x3EEC + i * 12;
            let b = g + 0x565C + i * 12;
            let b_view = Obj80008c50B::at(b);
            let z = platform::fadds(
                Obj80008c50::at(a).unk_8() as f64,
                b_view.unk_8() as f64,
            );
            let y = platform::fadds(
                Obj80008c50::at(a).unk_4() as f64,
                b_view.unk_4() as f64,
            );
            let x = platform::fadds(
                Obj80008c50::at(a).unk_0() as f64,
                b_view.unk_0() as f64,
            );
            let radius = Obj80008c50G::at(g).unk_6c_by_8(i);
            // observed 0x80008FE0: the sum is stored before `0x801C8430`.
            platform::write_f32(at(0x28) as usize, x);
            platform::write_f32(at(0x2C) as usize, y);
            platform::write_f32(at(0x30) as usize, z);
            platform::write_u32(
                at(0x1C) as usize,
                Obj80008c50G::at(g).unk_17dc_by_4(i),
            );
            platform::call2(0x801C_8430, 1, at(0x1C));
            platform::write_u32(
                at(0x18) as usize,
                Obj80008c50G::at(g).unk_1fac_by_4(i),
            );
            platform::call2(0x801C_8430, 2, at(0x18));
            platform::call1(0x801C_9A60, 0);
            let raw = Obj80008c50G::at(g).unk_71b4_by_2(i);
            let angle = |a: u16| platform::fmuls(a as f64, 1.0 / 256.0);
            let s0 = platform::fmuls(radius as f64, p70_sin(angle(raw)) as f64);
            let c0 = platform::fmuls(radius as f64, p70_cos(angle(raw)) as f64);
            let s1 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0x4000))) as f64,
            );
            let c1 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0x4000))) as f64,
            );
            let s2 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0x8000))) as f64,
            );
            let c2 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0x8000))) as f64,
            );
            let s3 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0xC000))) as f64,
            );
            let c3 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0xC000))) as f64,
            );
            let p0 = (platform::fadds(x as f64, s0 as f64), platform::fadds(y as f64, c0 as f64));
            let p1 = (platform::fadds(x as f64, s1 as f64), platform::fadds(y as f64, c1 as f64));
            let p2 = (platform::fadds(x as f64, s2 as f64), platform::fadds(y as f64, c2 as f64));
            let p3 = (platform::fadds(x as f64, s3 as f64), platform::fadds(y as f64, c3 as f64));
            platform::call3(0x801C_5570, 128, 0, 4);
            for (px, py, u, v) in [
                (p0.0, p0.1, 0u8, 0u8),
                (p1.0, p1.1, 1, 0),
                (p2.0, p2.1, 1, 1),
                (p3.0, p3.1, 0, 1),
            ] {
                platform::write_f32(0xCC00_8000, px);
                platform::write_f32(0xCC00_8000, py);
                platform::write_u8(0xCC00_8000, u);
                platform::write_u8(0xCC00_8000, v);
            }
        }
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// Emits the 23-call GX state block shared by the scene bands, with the
/// `0x801C8DC0` third argument that differs between the 500- and 75-entry
/// variants.
unsafe fn p70_gx_state_block(blend: u32) {
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, blend);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call1(0x801C_9D60, 1);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
}

/// Initialises the 75-entry two-layer scene band on `this` and draws it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80009400`.
/// - Address: `0x80009400`, extent `0x5D0` bytes (end `0x800099D0`), ending at
///   the `bclr 20,0` at `0x800099CC`.
/// - Table: none - no data word points at `0x80009400` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: the prologue's `bl 0x802DCD40` at `0x80009458` is
///   `_savegpr_14` (`addi r11,r1,0xE0` at `0x8000940C` sets its save area);
///   it preserves `r3`, so `mr r15,r3` at `0x8000945C` copies the incoming
///   `this`, not a return value. Then the same `0x801C74C0`/GX-state/
///   colour/model sequence as [`draw_rotated_quads_80008c50`], except the block's
///   `0x801C8DC0` third argument is `3`; the loop draws `Vec3(g+0x9CC+i*12)` and
///   `Vec3(g+0xD50+i*12)`, takes radii from `g+0x6C+i*8` plus `g+0x70+i*8`,
///   attribute words from `g+0x3F0+i*4`/`g+0x51C+i*4`, flag byte
///   `g+0x3F3+i*4` and the signed halfword angle from `g+0x116A+i*2`.
///
/// # Arguments
/// * `this` - band object (`r3`, preserved by `_savegpr_14`).
///
/// # Returns
/// Nothing; the original leaves `r3 = 0`.
///
/// # Safety
/// `this` must be a live band object whose arrays hold `*(g+8)` entries.
///
/// # Confidence
/// medium - every call, stride and offset is observed; the 75-entry bound comes
/// from the sibling `init_nodes_and_colour_arrays_80009220` and is read from `g+8` here.
pub unsafe fn draw_rotated_quads_80009400(this: usize) {
    // `0x802DCD40` is `_savegpr_14`, not a getter: it preserves `r3`.
    let g = this;
    let g_view = Obj80009400G::at(g);
    platform::call2(0x801C_74C0, (g + 0x0C) as u32, 0);
    platform::call2(0x801C_74C0, (g + 0x2C) as u32, 1);
    platform::call2(0x801C_74C0, (g + 0x4C) as u32, 2);
    p70_gx_state_block(3);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 36]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x20) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x20));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x24) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x24), at(0x68));
    platform::call2(0x801C_07A0, at(0x68), at(0x68));
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::write_f32(at(0x84) as usize, 0.0);
    platform::write_f32(at(0x94) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x38));
    platform::call3(0x801C_0540, at(0x38), at(0x68), at(0x38));
    platform::call2(0x801C_9940, at(0x38), 0);
    platform::call1(0x801C_9A60, 0);
    // observed 0x8000995C: the count is reloaded and compared signed (`cmpw`)
    // on every pass.
    let mut i = 0usize;
    while (i as i32) < g_view.unk_8() as i32 {
        if Obj80009400G::at(g).unk_3f3_by_4(i) != 0 {
            match i % 3 {
                 0 => { platform::call4(0x801C_8790, 0, 0, 0, 4); }
                 1 => { platform::call4(0x801C_8790, 0, 0, 1, 4); }
                 _ => { platform::call4(0x801C_8790, 0, 0, 2, 4); }
            }
            let a = g + 0x9CC + i * 12;
            let b = g + 0xD50 + i * 12;
            let b_view = Obj80009400B::at(b);
            let z = platform::fadds(
                Obj80009400::at(a).unk_8() as f64,
                b_view.unk_8() as f64,
            );
            let y = platform::fadds(
                Obj80009400::at(a).unk_4() as f64,
                b_view.unk_4() as f64,
            );
            let x = platform::fadds(
                Obj80009400::at(a).unk_0() as f64,
                b_view.unk_0() as f64,
            );
            let radius = platform::fadds(
                Obj80009400G::at(g).unk_6c_by_8(i) as f64,
                Obj80009400G::at(g).unk_70_by_8(i) as f64,
            );
            // observed 0x80009798: the sum is stored before `0x801C8430`.
            platform::write_f32(at(0x28) as usize, x);
            platform::write_f32(at(0x2C) as usize, y);
            platform::write_f32(at(0x30) as usize, z);
            platform::write_u32(
                at(0x1C) as usize,
                Obj80009400G::at(g).unk_3f0_by_4(i),
            );
            platform::call2(0x801C_8430, 1, at(0x1C));
            platform::write_u32(
                at(0x18) as usize,
                Obj80009400G::at(g).unk_51c_by_4(i),
            );
            platform::call2(0x801C_8430, 2, at(0x18));
            platform::call1(0x801C_9A60, 0);
            let raw = Obj80009400G::at(g).unk_116a_by_2(i);
            let angle = |a: u16| platform::fmuls(a as f64, 1.0 / 256.0);
            let s0 = platform::fmuls(radius as f64, p70_sin(angle(raw)) as f64);
            let c0 = platform::fmuls(radius as f64, p70_cos(angle(raw)) as f64);
            let s1 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0x4000))) as f64,
            );
            let c1 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0x4000))) as f64,
            );
            let s2 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0x8000))) as f64,
            );
            let c2 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0x8000))) as f64,
            );
            let s3 = platform::fmuls(
                radius as f64,
                p70_sin(angle(raw.wrapping_add(0xC000))) as f64,
            );
            let c3 = platform::fmuls(
                radius as f64,
                p70_cos(angle(raw.wrapping_add(0xC000))) as f64,
            );
            let p0 = (platform::fadds(x as f64, s0 as f64), platform::fadds(y as f64, c0 as f64));
            let p1 = (platform::fadds(x as f64, s1 as f64), platform::fadds(y as f64, c1 as f64));
            let p2 = (platform::fadds(x as f64, s2 as f64), platform::fadds(y as f64, c2 as f64));
            let p3 = (platform::fadds(x as f64, s3 as f64), platform::fadds(y as f64, c3 as f64));
            platform::call3(0x801C_5570, 128, 0, 4);
            for (px, py, u, v) in [
                (p0.0, p0.1, 0u8, 0u8),
                (p1.0, p1.1, 1, 0),
                (p2.0, p2.1, 1, 1),
                (p3.0, p3.1, 0, 1),
            ] {
                platform::write_f32(0xCC00_8000, px);
                platform::write_f32(0xCC00_8000, py);
                platform::write_u8(0xCC00_8000, u);
                platform::write_u8(0xCC00_8000, v);
            }
        }
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// Initialises and draws the 500-entry two-radius scene band on the object at
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80009BD0`.
/// - Address: `0x80009BD0`, extent `0x4E4` bytes (end `0x8000A0B4`), ending at
///   the `bclr 20,0` at `0x8000A0B0`.
/// - Table: none - no data word points at `0x80009BD0` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x802DCD40` is `_savegpr_N`; `r15` = `this`;
///   `0x801C74C0(g+8, 0)`; the same 23-call GX block as [`draw_rotated_quads_80008c50`]; the
///   colour/model sequence; then exactly 500 passes over
///   `g+0x273B+i*4` (flag byte) and `g+0x36D8+i*4` (nonzero gate), with the
///   centre `(f32[g+0x4678+i*12], f32[g+0x467C+i*12])`, radii
///   `f32[g+0xFC8+i*8]`/`f32[g+0xFCC+i*8]`, attribute words
///   `g+0x2738+i*4`/`g+0x2F08+i*4` and the fixed quarter-turn angles
///   `0, 0x4000, 0x8000, 0xC000`, one quad per pass.
///
/// # Arguments
/// * `this` - the band object (`r3`).
///
/// # Returns
/// Nothing; `0x801C9D60(0)` runs last.
///
/// # Safety
/// `this` must be a live band object whose arrays hold 500 entries.
///
/// # Confidence
/// medium - the bound, strides, constants and every FIFO word are observed; the
/// band's visual meaning is inferred.
pub unsafe fn draw_rotated_quads_80009bd0(this: usize) {
    // `bl 0x802DCD40` only saves registers (`_savegpr_N`): r3 is still `this`.
    let g = this;
    platform::call2(0x801C_74C0, (g + 8) as u32, 0);
    p70_gx_state_block(15);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 36]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x20) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x20));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x24) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x24), at(0x58));
    platform::call2(0x801C_07A0, at(0x58), at(0x58));
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::write_f32(at(0x84) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x28));
    platform::call3(0x801C_0540, at(0x28), at(0x58), at(0x28));
    platform::call2(0x801C_9940, at(0x28), 0);
    platform::call1(0x801C_9A60, 0);
    let mut i = 0usize;
    while i < 500 {
        if Obj80009bd0G::at(g).unk_273b_by_4(i) != 0
            && Obj80009bd0G::at(g).unk_36d8_by_4(i) != 0
        {
            let x = Obj80009bd0G::at(g).unk_4678_by_c(i);
            let y = Obj80009bd0G::at(g).unk_467c_by_c(i);
            let rx = Obj80009bd0G::at(g).unk_fc8_by_8(i);
            let ry = Obj80009bd0G::at(g).unk_fcc_by_8(i);
            platform::write_u32(
                at(0x1C) as usize,
                Obj80009bd0G::at(g).unk_2738_by_4(i),
            );
            platform::call2(0x801C_8430, 1, at(0x1C));
            platform::write_u32(
                at(0x18) as usize,
                Obj80009bd0G::at(g).unk_2f08_by_4(i),
            );
            platform::call2(0x801C_8430, 2, at(0x18));
            platform::call1(0x801C_9A60, 0);
            let angle = |a: u16| platform::fmuls(a as f64, 1.0 / 256.0);
            let s0 = platform::fmuls(rx as f64, p70_sin(angle(0)) as f64);
            let c0 = platform::fmuls(ry as f64, p70_cos(angle(0)) as f64);
            let s1 = platform::fmuls(rx as f64, p70_sin(angle(0x4000)) as f64);
            let c1 = platform::fmuls(ry as f64, p70_cos(angle(0x4000)) as f64);
            let s2 = platform::fmuls(rx as f64, p70_sin(angle(0x8000)) as f64);
            let c2 = platform::fmuls(ry as f64, p70_cos(angle(0x8000)) as f64);
            let s3 = platform::fmuls(rx as f64, p70_sin(angle(0xC000)) as f64);
            let c3 = platform::fmuls(ry as f64, p70_cos(angle(0xC000)) as f64);
            let p0 = (platform::fadds(x as f64, s0 as f64), platform::fadds(y as f64, c0 as f64));
            let p1 = (platform::fadds(x as f64, s1 as f64), platform::fadds(y as f64, c1 as f64));
            let p2 = (platform::fadds(x as f64, s2 as f64), platform::fadds(y as f64, c2 as f64));
            let p3 = (platform::fadds(x as f64, s3 as f64), platform::fadds(y as f64, c3 as f64));
            platform::call3(0x801C_5570, 128, 0, 4);
            for (px, py, u, v) in [
                (p0.0, p0.1, 0u8, 0u8),
                (p1.0, p1.1, 1, 0),
                (p2.0, p2.1, 1, 1),
                (p3.0, p3.1, 0, 1),
            ] {
                platform::write_f32(0xCC00_8000, px);
                platform::write_f32(0xCC00_8000, py);
                platform::write_u8(0xCC00_8000, u);
                platform::write_u8(0xCC00_8000, v);
            }
        }
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// One-time scene/model setup for the object at `this`: creates its animation
/// resources, sets the model callbacks and seeds the state bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80010290`.
/// - Address: `0x80010290`, extent `0x318` bytes (end `0x800105A8`), ending at
///   the `bclr 20,0` at `0x800105A4`.
/// - Table: none - no data word points at `0x80010290` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: returns `1` when `u8[this+0x435] != 0`; otherwise
///   `0x800C8CB0(this+8, 0x802FE9B0, 0)` gates the rest (return `0` on
///   failure); vtable slots `+0x14` and `+0x10` of `*(this+0x10)`; the
///   `0x800C8FB0`/`0x800C90F0`/`0x80007220`/`0x800C8D60`/`0x800C8EB0`/
///   `0x800C8F20`/`0x800C8E40` resource pairings; low-bit flag edits on the
///   three pointers at `this+0x380`, `+0x394`, `+0x3EC`; the timer words
///   `+0x404`, `+0x408`, `+0x40C`, `+0x410`, the four `-1` words at
///   `+0x414..+0x420`, the 24 state bytes `+0x435..+0x44E`, and the
///   `0x800C93D0` channel calls; copies the two-float vector from
///   `0x800B50F0` into `+0x44`/`+0x48` of the three objects at `+0x398`,
///   `+0x39C`, `+0x3A0`; returns `1`.
///
/// # Arguments
/// * `this` - scene/model holder; needs valid words up to `+0x44E`.
///
/// # Returns
/// `1` when already initialised or after a successful setup, `0` when the
/// `0x800C8CB0` lookup fails.
///
/// # Safety
/// `this+8` must be a live animation/model sub-object and `this+0x380`,
/// `+0x394`, `+0x3EC` valid object pointers.
///
/// # Confidence
/// medium - every call target, offset and literal byte is observed; the
/// virtual-call argument registers and the resource roles are inferred.
pub unsafe fn init_course_select_layout_80010290(this: usize) -> u32 {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    // `lis r30,0x8030; addi r30,r30,-7000` -> 0x802FE4A8.
    const BASE: usize = 0x802F_E4A8;
    if d_course_select_guide.unk_435() != 0 {
        return 1;
    }
    if platform::call3(0x800C_8CB0, (this + 8) as u32, (BASE + 0x508) as u32, 0) == 0 {
        return 0;
    }
    let vtable = d_course_select_guide.unk_10();
    let method = platform::read_u32(vtable as usize + crate::game::vslot::LYT_BASE_BUILD);
    platform::call3(
        method as usize,
        (this + 8) as u32,
        (BASE + 0x534) as u32,
        0,
    );
    platform::call3(0x800C_8FB0, (this + 8) as u32, (BASE + 0x160) as u32, 8);
    platform::call4(
        0x800C_90F0,
        (this + 8) as u32,
        (BASE + 0x1F4) as u32,
        0x802E_DCF0,
        0x17,
    );
    let resource = platform::call1(0x8000_7220, (this + 8) as u32);
    d_course_select_guide.set_root_pane(resource);
    platform::call4(
        0x800C_8D60,
        (this + 8) as u32,
        (BASE + 0x30C) as u32,
        (this + 0x384) as u32,
        0x0B,
    );
    platform::call4(
        0x800C_8EB0,
        (this + 8) as u32,
        (BASE + 0x3D0) as u32,
        (this + 0x3B0) as u32,
        9,
    );
    platform::call5(
        0x800C_8F20,
        (this + 8) as u32,
        (BASE + 0x424) as u32,
        0x802E_DD4C,
        4,
        3,
    );
    platform::call4(
        0x800C_8E40,
        (this + 8) as u32,
        (BASE + 0x4D8) as u32,
        (this + 0x3D4) as u32,
        0x0C,
    );
    d_course_select_guide.set_unk_14(2);
    for pointer in [0x380usize, 0x394] {
        let object = DCourseSelectGuide::at(this).unk_0_by_1(pointer);
        let flags = LytPane::at(object as usize).flags_bb();
        LytPane::at(object as usize).set_flags_bb((flags & 0xFE) | 1);
    }
    let object = d_course_select_guide.unk_3ec();
    let flags = LytPane::at(object as usize).flags_bb();
    LytPane::at(object as usize).set_flags_bb(flags & 0xFE);
    d_course_select_guide.set_unk_414(-1);
    d_course_select_guide.set_unk_418(-1);
    d_course_select_guide.set_unk_41c(-1);
    d_course_select_guide.set_unk_420(-1);
    platform::call1(0x8001_0800, this as u32);
    d_course_select_guide.set_unk_404((3u32 as i32));
    d_course_select_guide.set_unk_435(1);
    let no_args = crate::platform::guest_fn!(0x8001_05B0usize, fn() -> u32);
    let byte = no_args() & 0xFF;
    d_course_select_guide.set_unk_408((byte as i32));
    d_course_select_guide.set_unk_40c(-10);
    d_course_select_guide.set_unk_410(11);
    platform::call1(0x800C_9500, (this + 8) as u32);
    d_course_select_guide.set_unk_441(1);
    d_course_select_guide.set_unk_436(0);
    d_course_select_guide.set_unk_437(1);
    d_course_select_guide.set_unk_438(0);
    d_course_select_guide.set_unk_439(0);
    d_course_select_guide.set_unk_43a(0);
    d_course_select_guide.set_unk_43b(1);
    d_course_select_guide.set_unk_43c(0);
    d_course_select_guide.set_unk_43d(0);
    for offset in [
        0x43Fusize, 0x440, 0x442, 0x443, 0x444, 0x446, 0x447, 0x448, 0x449, 0x44A, 0x44B, 0x44C,
        0x44D, 0x44E,
    ] {
        DCourseSelectGuide::at(this).set_unk_0_by_1_u8(offset, 0);
    }
    d_course_select_guide.set_unk_424(0);
    d_course_select_guide.set_unk_428(0);
    d_course_select_guide.set_unk_42c((255u32 as i32));
    d_course_select_guide.set_unk_430((255u32 as i32));
    platform::call3(0x800C_93D0, (this + 8) as u32, 6, 0);
    platform::call3(0x800C_93D0, (this + 8) as u32, 7, 0);
    platform::call3(0x800C_93D0, (this + 8) as u32, 8, 0);
    platform::call1(0x800C_9560, (this + 8) as u32);
    let vtable2 = d_course_select_guide.unk_10();
    let method = platform::read_u32(vtable2 as usize + crate::game::vslot::LYT_BASE_COPY_TRANSLATED_MATRIX);
    platform::call1(method as usize, (this + 8) as u32);
    platform::call1(0x8001_0690, this as u32);
    platform::call3(0x800C_93D0, (this + 8) as u32, 0x15, 0);
    platform::call3(0x800C_93D0, (this + 8) as u32, 0, 0);
    platform::call3(0x800C_93D0, (this + 8) as u32, 1, 0);
    platform::call3(0x800C_93D0, (this + 8) as u32, 2, 0);
    platform::call1(0x800C_9560, (this + 8) as u32);
    let method = platform::read_u32(vtable as usize + crate::game::vslot::LYT_BASE_COPY_TRANSLATED_MATRIX);
    platform::call1(method as usize, (this + 8) as u32);
    let mut vector = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call1(0x800B_50F0, vector.as_mut_ptr() as u32);
    let fx = platform::read_f32(vector.as_ptr() as usize);
    let fy = platform::read_f32(vector.as_ptr() as usize + 4);
    for pointer in [0x398usize, 0x39C, 0x3A0] {
        let object = DCourseSelectGuide::at(this).unk_0_by_1(pointer) as usize;
        LytPane::at(object as usize).scale().set_x(fx);
        LytPane::at(object as usize).scale().set_y(fy);
    }
    platform::call1(0x8001_05C0, this as u32);
    1
}

/// Draws the four-layer, eleven-group texture band on the object at
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000B530`.
/// - Address: `0x8000B530`, extent `0x53C` bytes (end `0x8000BA6C`), ending at
///   the `bclr 20,0` at `0x8000BA68`.
/// - Table: none - no data word points at `0x8000B530` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x802DCD5C` is `_savegpr_N`, so the object is `this`; two
///   `0x801C74C0(g+8/g+0x28, 0/1)` stages; the 4-stage GX block with
///   channels 9/11/13/14 and two `0x801C47D0` viewports; the colour/model
///   sequence; then `*(u32*)(g+0xCE90)` passes over four `Vec3` arrays at
///   `g+0x48`, `+0x33D8`, `+0x6768`, `+0x9AF8`, grouped eleven to a tile
///   (`i % 11`, magic `0x2E8BA2E9`), with colour bytes at
///   `g+0xCE88..0xCE8F` and texture coordinates based at
///   `g+0xCE98`/`g+0xCE9A` plus `(i%11)*93`.
///
/// # Arguments
/// * `this` - the band object (`r3`).
///
/// # Returns
/// Nothing; `0x801C9D60(0)` runs last.
///
/// # Safety
/// `this` must be a live band object with `g+0xCE90` entries.
///
/// # Confidence
/// medium - the group count, strides, magic divisor, colour bytes and FIFO
/// words are observed; the texcoord roles and the tile geometry are inferred.
pub unsafe fn draw_counted_quads_8000b530(this: usize) {
    // `bl 0x802DCD5C` only saves registers (`_savegpr_N`): r3 is still `this`.
    let g = this;
    let g_view = Obj8000b530::at(g);
    platform::call2(0x801C_74C0, (g + 8) as u32, 0);
    platform::call2(0x801C_74C0, (g + 0x28) as u32, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 11, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call2(0x801C_37C0, 14, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 11, 1, 5, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 3, 10);
    platform::call5(0x801C_40B0, 0, 14, 1, 3, 10);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 1);
    platform::call7(0x801C_6AF0, 4, 0, 1, 1, 0, 0, 2);
    platform::call1(0x801C_4A20, 2);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call6(0x801C_47D0, 1, 1, 5, 60, 0, 125);
    platform::call1(0x801C_88F0, 2);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 15, 15, 15, 8);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 5, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call4(0x801C_8790, 1, 1, 1, 4);
    platform::call5(0x801C_82F0, 1, 15, 0, 8, 10);
    platform::call6(0x801C_8370, 1, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 1, 7, 0, 4, 7);
    platform::call6(0x801C_83D0, 1, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    platform::call1(0x801C_9D60, 1);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 28]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x08) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x08));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x0C) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x0C), at(0x40));
    platform::write_f32(at(0x4C) as usize, 0.0);
    platform::write_f32(at(0x5C) as usize, 0.0);
    platform::write_f32(at(0x6C) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x10));
    platform::call3(0x801C_0540, at(0x10), at(0x40), at(0x10));
    platform::call2(0x801C_9940, at(0x10), 0);
    platform::call1(0x801C_9A60, 0);
    let count = g_view.unk_ce90().max(0) as usize;
    if count == 0 {
        platform::call1(0x801C_9D60, 0);
        return;
    }
    let emit = |pos: usize, colour_ptr: usize, u1: i32, slot2: u16, u2: i32, v: u16| {
        platform::write_f32(0xCC00_8000, Obj8000b530Pos::at(pos).unk_0());
        platform::write_f32(0xCC00_8000, Obj8000b530Pos::at(pos).unk_4());
        platform::write_f32(0xCC00_8000, Obj8000b530Pos::at(pos).unk_8());
        platform::write_u8(0xCC00_8000, Obj8000b530ColourPtr::at(colour_ptr).unk_0());
        platform::write_u8(0xCC00_8000, Obj8000b530ColourPtr::at(colour_ptr).unk_1());
        platform::write_u8(0xCC00_8000, Obj8000b530ColourPtr::at(colour_ptr).unk_2());
        platform::write_u8(0xCC00_8000, Obj8000b530ColourPtr::at(colour_ptr).unk_3());
        platform::write_u16(0xCC00_8000, u1 as u16);
        platform::write_u16(0xCC00_8000, slot2);
        platform::write_u16(0xCC00_8000, u2 as u16);
        platform::write_u16(0xCC00_8000, v);
    };
    let tile_u = g_view.unk_ce98() as i16 as i32;
    let tile_v = g_view.unk_ce9a() as i16 as i32;
    let mut i = 0usize;
    while i < count {
        let group = (i % 11) as i32 * 93;
        let base = group + 92;
        platform::call3(0x801C_5570, 128, 0, 4);
        emit(g + 0x48 + i * 12, g + 0xCE88, tile_u + group, 0, tile_v + group, 0);
        emit(g + 0x33D8 + i * 12, g + 0xCE88, tile_u + base, 0, tile_v + base, 0);
        emit(g + 0x6768 + i * 12, g + 0xCE8C, tile_u + base, 1023, tile_v + base, 1023);
        emit(g + 0x9AF8 + i * 12, g + 0xCE8C, tile_u + group, 1023, tile_v + group, 1023);
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// Draws the six-group, 170-unit texture band on the object at `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000BA70`.
/// - Address: `0x8000BA70`, extent `0x5A4` bytes (end `0x8000C014`), ending at
///   the `bclr 20,0` at `0x8000C010`.
/// - Table: none - no data word points at `0x8000BA70` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x802DCD54` is `_savegpr_N`, so the object is `this`; two
///   `0x801C74C0(g+8/g+0x28, 0/1)` stages; the 4-channel GX block; the
///   colour/model sequence; then `*(u32*)(g+0xCE90)` passes over four `Vec3`
///   arrays at `g+0x48`, `+0x33D8`, `+0x6768`, `+0x9AF8`, six quads to a tile
///   (`i % 6`, magic `0x2AAAAAAB`, tile width 170), two texcoords per quad with
///   the `g+0xCE98` signed offset, and the last two quads' `y` reduced by the
///   `8.0f` at `r2-0x7FAC`.
///
/// # Arguments
/// * `this` - the band object (`r3`).
///
/// # Returns
/// Nothing; `0x801C9D60(0)` runs last.
///
/// # Safety
/// `this` must be a live band object with `g+0xCE90` entries.
///
/// # Confidence
/// medium - every call, stride, tile width and FIFO word is observed; the
/// layer roles and the two-texcoord layout are inferred.
pub unsafe fn draw_pair_quads_8000ba70(this: usize) {
    // `bl 0x802DCD54` only saves registers (`_savegpr_N`): r3 is still `this`.
    let g = this;
    let g_view = Obj8000ba70::at(g);
    platform::call2(0x801C_74C0, (g + 8) as u32, 0);
    platform::call2(0x801C_74C0, (g + 0x28) as u32, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 11, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call2(0x801C_37C0, 14, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 11, 1, 5, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 3, 10);
    platform::call5(0x801C_40B0, 0, 14, 1, 3, 10);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 1);
    platform::call7(0x801C_6AF0, 4, 0, 1, 1, 0, 0, 2);
    platform::call1(0x801C_4A20, 2);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call6(0x801C_47D0, 1, 1, 5, 60, 0, 125);
    platform::call1(0x801C_88F0, 2);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 15, 15, 15, 8);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 5);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call4(0x801C_8790, 1, 1, 1, 255);
    platform::call5(0x801C_82F0, 1, 4, 2, 8, 0);
    platform::call6(0x801C_8370, 1, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 1, 7, 7, 7, 0);
    platform::call6(0x801C_83D0, 1, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 1);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    platform::call1(0x801C_9D60, 1);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 28]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::write_u32(at(0x0C) as usize, g_view.unk_ce88());
    platform::call2(0x801C_8430, 1, at(0x0C));
    platform::write_u32(at(0x08) as usize, g_view.unk_ce8c());
    platform::call2(0x801C_8430, 2, at(0x08));
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    let count = g_view.unk_ce90().max(0) as usize;
    if count == 0 {
        platform::call1(0x801C_9D60, 0);
        return;
    }
    let emit = |pos: usize, y_shift: f32, rgba: [u8; 4], u1: i32, v1: i32, u2: i32, v2: i32| {
        platform::write_f32(0xCC00_8000, Obj8000ba70Pos::at(pos).unk_0());
        platform::write_f32(
            0xCC00_8000,
            platform::fsubs(Obj8000ba70Pos::at(pos).unk_4() as f64, y_shift as f64),
        );
        platform::write_f32(0xCC00_8000, Obj8000ba70Pos::at(pos).unk_8());
        for byte in rgba {
            platform::write_u8(0xCC00_8000, byte);
        }
        platform::write_u16(0xCC00_8000, u1 as u16);
        platform::write_u16(0xCC00_8000, v1 as u16);
        platform::write_u16(0xCC00_8000, u2 as u16);
        platform::write_u16(0xCC00_8000, v2 as u16);
    };
    let tile_v = g_view.unk_ce98() as i16 as i32;
    let colour_a = [0u8, 0, 0, 255];
    let mut i = 0usize;
    while i < count {
        let group = (i % 6) as i32 * 170;
        let next = group + 169;
        platform::call3(0x801C_5570, 152, 0, 6);
        emit(g + 0x48 + i * 12, 0.0, colour_a, group, 0, group, tile_v);
        emit(g + 0x33D8 + i * 12, 0.0, colour_a, next, 0, next, tile_v);
        emit(g + 0x9AF8 + i * 12, 0.0, [255, 255, 255, 255], group, 511, group, tile_v + 511);
        emit(g + 0x6768 + i * 12, 0.0, [255, 255, 255, 255], next, 511, next, tile_v + 511);
        emit(g + 0x9AF8 + i * 12, 8.0, [255, 255, 255, 0], group, 1023, group, tile_v + 1023);
        emit(g + 0x6768 + i * 12, 8.0, [255, 255, 255, 0], next, 1023, next, tile_v + 1023);
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

/// Draws the four-group, 256-unit texture band on the object at
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000C020`.
/// - Address: `0x8000C020`, extent `0x5A0` bytes (end `0x8000C5C0`), ending at
///   the `bclr 20,0` at `0x8000C5BC`.
/// - Table: none - no data word points at `0x8000C020` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x802DCD58` is `_savegpr_N`, so the object is `this`; two
///   `0x801C74C0(g+8/g+0x28, 0/1)` stages; the 4-channel GX block; the
///   colour/model sequence; then `*(u32*)(g+0xCE90)` passes over four `Vec3`
///   arrays at `g+0x48`, `+0x33D8`, `+0x6768`, `+0x9AF8`, six vertices to a
///   tile, grouped by `i & 3` (`group = (i&3)*256`, second u `group+255`),
///   with two texcoords per vertex based on `g+0xCE98` and the last two
///   vertices' `y` reduced by `8.0f`.
///
/// # Arguments
/// * `this` - the band object (`r3`).
///
/// # Returns
/// Nothing; `0x801C9D60(0)` runs last.
///
/// # Safety
/// `this` must be a live band object with `g+0xCE90` entries.
///
/// # Confidence
/// medium - every call, stride, group size and FIFO word is observed; the
/// texture-layer roles are inferred.
pub unsafe fn draw_pair_quads_8000c020(this: usize) {
    // `bl 0x802DCD58` only saves registers (`_savegpr_N`): r3 is still `this`.
    let g = this;
    let g_view = Obj8000c020::at(g);
    platform::call2(0x801C_74C0, (g + 8) as u32, 0);
    platform::call2(0x801C_74C0, (g + 0x28) as u32, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 11, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call2(0x801C_37C0, 14, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 11, 1, 5, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 3, 10);
    platform::call5(0x801C_40B0, 0, 14, 1, 3, 10);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 1);
    platform::call7(0x801C_6AF0, 4, 0, 1, 1, 0, 0, 2);
    platform::call1(0x801C_4A20, 2);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call6(0x801C_47D0, 1, 1, 5, 60, 0, 125);
    platform::call1(0x801C_88F0, 2);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 5, 1, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call4(0x801C_8790, 1, 1, 1, 4);
    platform::call5(0x801C_82F0, 1, 8, 15, 15, 0);
    platform::call6(0x801C_8370, 1, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 1, 7, 7, 7, 0);
    platform::call6(0x801C_83D0, 1, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 1);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
    platform::call1(0x801C_9D60, 1);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 28]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    platform::write_u32(at(0x10) as usize, 0);
    let colour = crate::platform::guest_fn!(0x801C_8920usize, fn(f32, f32, f32, f32, u32, u32));
    colour(0.0, 0.0, 0.0, 0.0, 0, at(0x10));
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::write_u32(at(0x0C) as usize, g_view.unk_ce88());
    platform::call2(0x801C_8430, 1, at(0x0C));
    platform::write_u32(at(0x08) as usize, g_view.unk_ce8c());
    platform::call2(0x801C_8430, 2, at(0x08));
    let no_args = crate::platform::guest_fn!(0x8016_4B30usize, fn() -> u32);
    platform::write_u32(at(0x14) as usize, no_args());
    platform::call2(0x8025_40B0, at(0x14), at(0x48));
    platform::write_f32(at(0x54) as usize, 0.0);
    platform::write_f32(at(0x64) as usize, 0.0);
    platform::write_f32(at(0x74) as usize, 0.0);
    platform::call2(0x8016_A190, g as u32, at(0x18));
    platform::call3(0x801C_0540, at(0x18), at(0x48), at(0x18));
    platform::call2(0x801C_9940, at(0x18), 0);
    platform::call1(0x801C_9A60, 0);
    let count = g_view.unk_ce90().max(0) as usize;
    if count == 0 {
        platform::call1(0x801C_9D60, 0);
        return;
    }
    let emit = |pos: usize, y_shift: f32, rgba: [u8; 4], u1: i32, v1: i32, u2: i32, v2: i32| {
        platform::write_f32(0xCC00_8000, Obj8000c020Pos::at(pos).unk_0());
        platform::write_f32(
            0xCC00_8000,
            platform::fsubs(Obj8000c020Pos::at(pos).unk_4() as f64, y_shift as f64),
        );
        platform::write_f32(0xCC00_8000, Obj8000c020Pos::at(pos).unk_8());
        for byte in rgba {
            platform::write_u8(0xCC00_8000, byte);
        }
        platform::write_u16(0xCC00_8000, u1 as u16);
        platform::write_u16(0xCC00_8000, v1 as u16);
        platform::write_u16(0xCC00_8000, u2 as u16);
        platform::write_u16(0xCC00_8000, v2 as u16);
    };
    let tile_v = g_view.unk_ce98() as i16 as i32;
    let mut i = 0usize;
    while i < count {
        let group = (i & 3) as i32 * 256;
        let next = group + 255;
        platform::call3(0x801C_5570, 152, 0, 6);
        emit(g + 0x48 + i * 12, 0.0, [255, 255, 255, 255], group, tile_v, group, 0);
        emit(g + 0x33D8 + i * 12, 0.0, [255, 255, 255, 255], next, tile_v, next, 0);
        emit(g + 0x9AF8 + i * 12, 0.0, [255, 255, 255, 255], group, tile_v + 511, group, 511);
        emit(g + 0x6768 + i * 12, 0.0, [255, 255, 255, 255], next, tile_v + 511, next, 511);
        emit(g + 0x9AF8 + i * 12, 8.0, [255, 255, 255, 0], group, tile_v + 1023, group, 1023);
        emit(g + 0x6768 + i * 12, 8.0, [255, 255, 255, 0], next, tile_v + 1023, next, 1023);
        i += 1;
    }
    platform::call1(0x801C_9D60, 0);
}

// ---------------------------------------------------------------------------
// 0x80010140 - array-of-eight sub-object teardown plus optional release
// ---------------------------------------------------------------------------

/// Tears down the eight `0x3C`-stride sub-objects at `this + 0x1A0` and
/// optionally releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80010140`.
/// - Address: `0x80010140`, extent `320` bytes, ending at the `bclr 20,0` at
///   `0x80010280`; eight zero words follow and the next start is `0x80010290`.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `cmpi cr0,3,r3,0` guards the body; `stw 0,-0x5A84(r13)`
///   (`0x80429BFC`) runs first; eight repetitions of `addic. r3,r3,OFF` with
///   `OFF` `0x344`, `0x308`, `0x2CC`, `0x290`, `0x254`, `0x218`, `0x1DC`,
///   `0x1A0`, a second identical null test, `addic. r3,r3,24` and
///   `bl 0x8015F9F0(sub+0x18, 0)`; then `bl 0x800C89A0(this+8, -1)` and, when
///   the `r4` flag is greater than zero, `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x1A0..+0x344` hold eight `0x3C`-byte members.
/// * `flags` - `r4`; a value greater than zero releases `this`.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must own live sub-objects at every offset, and its
/// allocation must belong to `0x802B9280`'s allocator.
///
/// # Confidence
/// medium - the eight offsets, the `+0x18` bias, the container call and the
/// sign test are literal; the member layout and callee contracts are inferred.
pub unsafe fn release_sub_slots_80010140(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::write_u32(0x8042_9BFC, 0);
        // `addic.` tests the 32-bit sums, so they wrap at 2^32.
        for offset in [0x344u32, 0x308, 0x2CC, 0x290, 0x254, 0x218, 0x1DC, 0x1A0] {
            let sub = (this as u32).wrapping_add(offset);
            if sub != 0 && sub.wrapping_add(24) != 0 {
                platform::call2(0x8015_F9F0, sub.wrapping_add(24), 0);
            }
        }
        platform::call2(0x800C_89A0, this.wrapping_add(8) as u32, u32::MAX);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

// ---------------------------------------------------------------------------
// Phase 1.5 P96: 0x80006EB0 (slice work/phase15/w2/w00.tsv)
// ---------------------------------------------------------------------------

/// Builds the `0x30`-byte transform at `+0x34..+0x64` and refreshes the
/// object's derived transform.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80006EB0`.
/// - Address: `0x80006EB0`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x80006F6C`; four zero words then the `0x80006F70` dispatcher.
/// - Table: slot `2` of `0x802FE3E0` (word at `0x802FE3E8`), a 4-slot run;
///   the same start is also slot `2` of `0x80317440` (word at `0x80317448`).
/// - Observed: `bl 0x80006F70(this)` dispatches the `this+0x10` virtual slot
///   `0x38` with `r4` = bit 31 of `+0xA4`; `addi r3,r1,0x18` +
///   `bl 0x801C04D0` (PSMTXIdentity) zeroes a `0x30`-byte matrix;
///   `lfs f1,[this+0x88]`, `lfs f2,[this+0x8C]`, `lfs f3,[0x8042B080]` (0.0f)
///   then `bl 0x801C0C10` adds the translation in place; the twelve words at
///   `r1+0x18..0x44` are copied to `this+0x34..0x60`; `bl 0x80006FA0(this)`
///   reads the `+0x10` transform and dispatches its slot `0x30`.
///
/// # Arguments
/// * `this` - object holding the `+0x88`/`+0x8C` pair, the `+0xA4` flag word
///   and the `+0x34..+0x64` transform.
///
/// # Returns
/// The `r3` left by the final `0x80006FA0` call; the function never restores
/// `r3` after that call.
///
/// # Safety
/// `this` must be a live object: the first call reads a vtable through
/// `+0x10`, and the final call dereferences `+0x10` and `+0x30` again.
///
/// # Confidence
/// medium - every call target, field, float load and the twelve-word copy are
/// literal; the roles of the `+0x88`/`+0x8C` pair and of the callees are
/// inferred from how the transform is used.
pub unsafe fn copy_translated_matrix_80006eb0(this: u32) -> u32 {
    let d2d_multi = D2dMulti::at(this as usize);
    platform::call1(0x8000_6F70, this);
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 12]);
    platform::call1(0x801C_04D0, matrix.as_mut_ptr() as u32);
    let translate = crate::platform::guest_fn!(0x801C_0C10, fn(f32, f32, f32, u32, u32) -> u32);
    translate(
        d2d_multi.unk_88(),
        d2d_multi.unk_8c(),
        platform::read_f32(0x8042_B080),
        matrix.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    let mut word = 0;
    while word < 12 {
        D2dMulti::at(this as usize).set_unk_34_by_4(word, platform::read_u32(matrix.as_ptr() as usize + word * 4));
        word += 1;
    }
    platform::call1(0x8000_6FA0, this)
}

// ===========================================================================
// Lane P101 (unreferenced `.text` slice `x2/x00`) - three empty leaves in
// `0x8000D098..0x80010B30`
// ===========================================================================
//
// Refreshed prologue-shaped starts that no data word names, re-read from
// `work/dol/main.elf`. Each body is exactly one `bclr 20,0` (`0x4E800020`);
// the preceding word is an unconditional tail branch, and the following words
// are zero or the next body's first instruction. No argument is invented.
// ---------------------------------------------------------------------------
// 0x8000D098 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000D098`.
/// - Address: `0x8000D098`, extent `4` bytes, the single word `blr` at
///   `0x8000D098`; the preceding word is `b 0x8000C020` and `0x8000D09C` is
///   zero before the next body at `0x8000D0A0`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_8000d098() {}

// ---------------------------------------------------------------------------
// 0x8000F3FC - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F3FC`.
/// - Address: `0x8000F3FC`, extent `4` bytes, the single word `blr` at
///   `0x8000F3FC`; the preceding word is `b 0x8000F570`, the next word
///   `0x8000F400` is another empty leaf and the next non-empty body starts at
///   `0x8000F410`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by an empty-leaf stub and zero padding.
pub unsafe fn noop_8000f3fc() {}

// ---------------------------------------------------------------------------
// 0x80010B30 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80010B30`.
/// - Address: `0x80010B30`, extent `4` bytes, the single word `blr` at
///   `0x80010B30`; the preceding word is `b 0x80006EA0`, three zero words
///   follow and the next body starts at `0x80010B40`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_80010b30() {}

// ===========================================================================
// Phase 1.5 lane: 0x80007010, 0x8000A3D0, 0x8000D930
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x80007010 - orthographic projection setup and virtual draw dispatch
// ---------------------------------------------------------------------------

/// Draws the drawable at `this + 0x10` at once: sets up an orthographic
/// projection (scaled for widescreen when `0x800B54B0` returns `1`), optionally
/// sets a scissor rectangle from `+0x90..+0x9C`, then calls virtual slot `+0x34`
/// of the drawable. Nothing is queued.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80007010`.
/// - Address: `0x80007010`, extent `528` bytes, ending at `bclr 20,0`
///   (`0x8000721C`); preceded by a zero word at `0x8000700C` and followed by
///   `0x80007220`.
/// - Table: slot `1` of `0x802FE3E0` (word at `0x802FE3E4`) and slot `1` of
///   `0x80317440` (word at `0x80317444`), draw slot alongside `0x80006EB0`.
/// - Observed: `bl 0x802AD520(r1+0x28, this+0x10)` fetches four bounds;
///   `bl 0x802D0CC0(r1+0x38)` initialises a `0x88`-byte projection object;
///   `bl 0x800B54B0()` tests `(r3 & 0xFF) == 1`, reads halfwords at
///   `0x803504E0` and `0x803504EC` into floats via `0x8042B090` (`2^52`),
///   scales bounds `[0]` and `[2]` by `h / w` when widescreen, clears
///   `[r1+0x38]`, calls `bl 0x802C6AE0(r1+0x38, f1..f6)` with `0.0f` and
///   `500.0f` (`0x8042B080`/`0x8042B08C`), stores `(w/h, 1.0, 1.0)` at
///   `r1+0x60..0x68` when widescreen, and calls `bl 0x802D0F40(r1+0x38)`. If
///   `[this+0xA0]` is non-zero, saves scissor via `bl 0x801C9CD0`, converts
///   `+0x9C..+0x90` via `bl 0x802DCC4C`, calls `bl 0x801C9C60`, invokes
///   `[[this+0x10]+0x34](this+0x10, this+0x30)` via `bcctrl`, and restores the
///   saved scissor; otherwise invokes `[[this+0x10]+0x34]` directly.
///
/// # Arguments
/// * `this` - object holding the `+0x10` drawable sub-object, `+0x30` draw
///   info, `+0x90..+0x9C` float scissor bounds and `+0xA0` scissor enable flag.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object with a valid vtable pointer at `this + 0x10`
/// and readable fields through `+0xA0`.
///
/// # Confidence
/// medium - every load, store, float operation, branch and call target is
/// literal; the projection and scissor callee names are inferred from their
/// argument signatures.
pub unsafe fn set_ortho_projection_80007010(this: u32) {
    let obj80007010 = Obj80007010::at(this as usize);
    let mut rect = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0.0f32; 4]);
    platform::call2(0x802A_D520, rect.as_mut_ptr() as u32, this.wrapping_add(0x10));

    let f31 = platform::read_f32(0x8042_B080);
    let mut proj = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u32; 34]);
    let f30 = platform::read_f32(0x8042_B08C);
    platform::call1(0x802D_0CC0, proj.as_mut_ptr() as u32);

    let get_mode = crate::platform::guest_fn!(0x800B_54B0, fn() -> u32);
    let mode = get_mode();

    let w_u16 = platform::read_u16(0x8035_04E0);
    let h_u16 = platform::read_u16(0x8035_04EC);
    let is_wide = (mode & 0xFF) == 1;

    let bias_hi = platform::read_u32(0x8042_B090) as u64;
    let bias_lo = platform::read_u32(0x8042_B094) as u64;
    let bias = f64::from_bits((bias_hi << 32) | bias_lo);

    let f29 = platform::fsubs(f64::from_bits(0x4330_0000_0000_0000 | (h_u16 as u64)), bias);
    let f28 = platform::fsubs(f64::from_bits(0x4330_0000_0000_0000 | (w_u16 as u64)), bias);

    let rect_addr = rect.as_ptr() as usize;
    let rect_addr_view = Obj80007010RectAddr::at(rect_addr);
    let f3 = if is_wide {
        let t = platform::fmuls(f29 as f64, rect_addr_view.unk_0() as f64);
        (t as f64 / f28 as f64) as f32
    } else {
        rect_addr_view.unk_0()
    };
    let f4 = if is_wide {
        let t = platform::fmuls(f29 as f64, rect_addr_view.unk_8() as f64);
        (t as f64 / f28 as f64) as f32
    } else {
        rect_addr_view.unk_8()
    };

    let proj_addr = proj.as_mut_ptr() as usize;
    let proj_addr_view = Obj80007010ProjAddr::at(proj_addr);
    proj_addr_view.set_unk_0(0);
    let f1 = rect_addr_view.unk_4();
    let f2 = rect_addr_view.unk_c();
    let set_ortho = crate::platform::guest_fn!(
        0x802C_6AE0,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    set_ortho(proj_addr as u32, f1, f2, f3, f4, f31, f30);

    if is_wide {
        let sx = (f28 as f64 / f29 as f64) as f32;
        let one = platform::read_f32(0x8042_B088);
        proj_addr_view.set_unk_2c(one);
        proj_addr_view.set_unk_30(one);
        proj_addr_view.set_unk_28(sx);
    }

    platform::call1(0x802D_0F40, proj_addr as u32);

    if obj80007010.unk_a0() != 0 {
        let mut scissor = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 4]);
        let s_addr = scissor.as_mut_ptr() as usize;
        let s_addr_view = Obj80007010SAddr::at(s_addr);
        platform::call4(
            0x801C_9CD0,
            (s_addr + 0x0C) as u32,
            (s_addr + 0x08) as u32,
            (s_addr + 0x04) as u32,
            s_addr as u32,
        );
        let to_u32 = crate::platform::guest_fn!(0x802D_CC4C, fn(f32) -> u32);
        let r29 = to_u32(obj80007010.unk_9c());
        let r30 = to_u32(obj80007010.unk_98());
        let r31 = to_u32(obj80007010.unk_94());
        let r3 = to_u32(obj80007010.unk_90());
        platform::call4(0x801C_9C60, r3, r31, r30, r29);

        let vtable = obj80007010.unk_10();
        let slot = read_u32(vtable as usize + crate::game::vslot::NW4R_LYT_LAYOUT_FORWARD_TO_ROOT_VSLOT14);
        platform::call2(
            slot as usize,
            this.wrapping_add(0x10),
            this.wrapping_add(0x30),
        );

        platform::call4(
            0x801C_9C60,
            s_addr_view.unk_c(),
            s_addr_view.unk_8(),
            s_addr_view.unk_4(),
            s_addr_view.unk_0(),
        );
    } else {
        let vtable = obj80007010.unk_10();
        let slot = read_u32(vtable as usize + crate::game::vslot::NW4R_LYT_LAYOUT_FORWARD_TO_ROOT_VSLOT14);
        platform::call2(
            slot as usize,
            this.wrapping_add(0x10),
            this.wrapping_add(0x30),
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8000A3D0 - 100-entry GX quad particle/billboard renderer
// ---------------------------------------------------------------------------

/// Configures GX state, builds an inverse-camera-concatenated position matrix,
/// and draws up to 100 textured quads directly to the GX FIFO (`0xCC008000`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000A3D0`.
/// - Address: `0x8000A3D0`, extent `1692` bytes, ending at `bclr 20,0`
///   (`0x8000AA68`); preceded by zero at `0x8000A3CC` and followed by zero at
///   `0x8000AA6C`.
/// - Table: none - unreferenced `.text` start found by prologue scan.
/// - Observed: loads texture `this+8`, sets GX vertex/TEV/blend/Z/fog/cull/
///   dither/TEV-color state, fetches camera matrix via `0x80164B30` and
///   `0x802540B0`, inverts it (`0x801C07A0`), zeroes its translation column,
///   concatenates with `0x8016A190(this, mtx_a)` via `0x801C0540` and loads
///   position matrix `0`; then loops `i = 0..100`, indexing the global array
///   through `0x80429DD0` (`r13 - 0x58B0`, offset `+0x8F480` when `[this+0xA8]`
///   is `0`, `+0x8F930` otherwise), selecting texture `0..4` at `this+8+32*k`,
///   and emitting four `GX_QUADS` (`128`) vertices either as a sheared quad
///   (`[this+0xA8] != 2`) or a rotated quad using eight `0x80237BD0`/
///   `0x80237C40` trig calls (`[this+0xA8] == 2`, GQR3 `u16` angle * `1/256`).
///
/// # Arguments
/// * `this` - renderer object holding five `0x20`-byte `GXTexObj` headers at
///   `+0x08..+0xA8`, mode byte at `+0xA8`, per-entry half-extents at `+0xAC`,
///   shear/scale arrays at `+0x87C`/`+0xA0C`, positions at `+0xB9C`, halfword
///   angles at `+0x104C`, and active flags at `+0x1114`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live renderer object, `0x80429DD0` must hold a valid base
/// pointer when entries are active, and the GX pipeline / FIFO at `0xCC008000`
/// must be ready for direct vertex writes.
///
/// # Confidence
/// medium - every GX call, matrix op, loop bound, offset, GQR3 `u16` angle
/// conversion, and FIFO write is literal; the `r13 - 0x58B0` global layout and
/// callee names are inferred.
pub unsafe fn draw_trig_fan_8000a3d0(this: u32) {
    let obj8000a3d0_this = Obj8000a3d0This::at(this as usize);
    platform::call2(0x801C_74C0, this.wrapping_add(8), 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);

    let fog_z = platform::read_f32(0x8042_B0A0);
    let mut fog_color = crate::platform::GuestLocal::at_frame(0x20, 0u32);
    let set_fog = crate::platform::guest_fn!(0x801C_8920, fn(u32, u32, f32, f32, f32, f32));
    set_fog(0, fog_color.as_mut_ptr() as u32, fog_z, fog_z, fog_z, fog_z);

    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);

    let mut color1 = crate::platform::GuestLocal::at_frame(0x1C, 0xFFFF_FFFFu32);
    platform::call2(0x801C_8430, 1, color1.as_mut_ptr() as u32);
    let mut color2 = crate::platform::GuestLocal::at_frame(0x18, 0x0000_00FFu32);
    platform::call2(0x801C_8430, 2, color2.as_mut_ptr() as u32);

    let get_cam = crate::platform::guest_fn!(0x8016_4B30, fn() -> u32);
    let mut cam_ptr = crate::platform::GuestLocal::at_frame(0x24, get_cam());
    let mut mtx_b = crate::platform::GuestLocal::at_frame_unwritten(0x58, [0u32; 12]);
    let mtx_b_addr = mtx_b.as_mut_ptr() as usize;
    let mtx_b_addr_view = Obj8000a3d0::at(mtx_b_addr);
    platform::call2(0x8025_40B0, cam_ptr.as_mut_ptr() as u32, mtx_b_addr as u32);
    platform::call2(0x801C_07A0, mtx_b_addr as u32, mtx_b_addr as u32);

    let zero_f = platform::read_f32(0x8042_B0A0);
    mtx_b_addr_view.set_unk_c(zero_f);
    mtx_b_addr_view.set_unk_1c(zero_f);
    mtx_b_addr_view.set_unk_2c(zero_f);

    let mut mtx_a = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0u32; 12]);
    let mtx_a_addr = mtx_a.as_mut_ptr() as usize;
    platform::call2(0x8016_A190, this, mtx_a_addr as u32);
    platform::call3(
        0x801C_0540,
        mtx_a_addr as u32,
        mtx_b_addr as u32,
        mtx_a_addr as u32,
    );
    platform::call2(0x801C_9940, mtx_a_addr as u32, 0);
    platform::call1(0x801C_9A60, 0);

    let f30 = platform::read_f32(0x8042_B098);
    let f31 = platform::read_f32(0x8042_B0BC);
    let sin_fn = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let cos_fn = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);

    let mut r20 = this;
    let mut r18 = this;
    let mut r17 = this;
    let mut r21 = this.wrapping_add(2972);
    let mut r16: u32 = 0;
    let mut r19: u32 = 0;

    // Both inputs can be NaNs with opposite signs. Keep the first
    // operand's quieted payload in the words sent to the GX FIFO.
    let add_vertex = |a: f32, b: f32| {
        if a.is_nan() && b.is_nan() {
            f32::from_bits(a.to_bits() | 0x0040_0000)
        } else {
            platform::fadds(a as f64, b as f64)
        }
    };
    while r16 < 100 {
        let mode = obj8000a3d0_this.unk_a8();
        let f29 = Obj8000a3d0R20::at(r20 as usize).unk_ac();
        let (r3, f28) = if mode == 0 {
            let f0 = Obj8000a3d0R18::at(r18 as usize).unk_a0c();
            let base = read_u32(0x8042_9DD0);
            let f1 = f0.abs();
            let h = Obj8000a3d0R20::at(r20 as usize).unk_b0();
            let entry = base
                .wrapping_add(0x9_0000)
                .wrapping_add(r19)
                .wrapping_sub(2944);
            (entry, platform::fmuls(h as f64, f1 as f64))
        } else if mode != 2 {
            let base = read_u32(0x8042_9DD0);
            let h = Obj8000a3d0R20::at(r20 as usize).unk_b0();
            let entry = base
                .wrapping_add(0x9_0000)
                .wrapping_add(r19)
                .wrapping_sub(1744);
            (entry, h)
        } else {
            let base = read_u32(0x8042_9DD0);
            let entry = base
                .wrapping_add(0x9_0000)
                .wrapping_add(r19)
                .wrapping_sub(1744);
            (entry, f29)
        };

        if r3 != 0 {
            let tex_idx = Obj8000a3d0R3::at(r3 as usize).unk_8();
            if tex_idx != 0xFF && platform::read_u8(this.wrapping_add(r16) as usize + 0x1114) != 0 {
                match tex_idx {
                    0 => {
                        platform::call2(0x801C_74C0, this.wrapping_add(8), 0);
                    }
                    1 => {
                        platform::call2(0x801C_74C0, this.wrapping_add(40), 0);
                    }
                    2 => {
                        platform::call2(0x801C_74C0, this.wrapping_add(72), 0);
                    }
                    3 => {
                        platform::call2(0x801C_74C0, this.wrapping_add(104), 0);
                    }
                    4 => {
                        platform::call2(0x801C_74C0, this.wrapping_add(136), 0);
                    }
                    _ => {}
                }
                platform::call1(0x801C_9A60, 0);

                if obj8000a3d0_this.unk_a8() != 2 {
                    let f1 = Obj8000a3d0R18::at(r18 as usize).unk_87c();
                    let x = Obj8000a3d0R21::at(r21 as usize).unk_0();
                    let f2 = platform::fmuls(f30 as f64, f1 as f64).abs();
                    let y = Obj8000a3d0R21::at(r21 as usize).unk_4();
                    let f23 = platform::fsubs(x as f64, f29 as f64);
                    let f22 = add_vertex(x, f29);
                    let top_y = add_vertex(y, f28);
                    let f24 = add_vertex(f23, f1);
                    let f25 = add_vertex(f22, f1);
                    let f26 = platform::fsubs(top_y as f64, f2 as f64);

                    platform::call3(0x801C_5570, 128, 0, 4);
                    platform::write_f32(0xCC00_8000, f24);
                    platform::write_f32(0xCC00_8000, f26);
                    platform::write_u8(0xCC00_8000, 0);
                    platform::write_u8(0xCC00_8000, 0);

                    platform::write_f32(0xCC00_8000, f25);
                    platform::write_f32(0xCC00_8000, f26);
                    platform::write_u8(0xCC00_8000, 1);
                    platform::write_u8(0xCC00_8000, 0);

                    platform::write_f32(0xCC00_8000, f22);
                    platform::write_f32(0xCC00_8000, y);
                    platform::write_u8(0xCC00_8000, 1);
                    platform::write_u8(0xCC00_8000, 1);

                    platform::write_f32(0xCC00_8000, f23);
                    platform::write_f32(0xCC00_8000, y);
                    platform::write_u8(0xCC00_8000, 0);
                    platform::write_u8(0xCC00_8000, 1);
                } else {
                    // GQR3 = 0x00050005 (u16): sth + psq_l ...,1,3 converts as `u16 as f32`.
                    let a0 = Obj8000a3d0R17::at(r17 as usize).unk_104c();
                    let s0 = sin_fn(platform::fmuls(f31 as f64, (a0 as f32) as f64));
                    let a1 = Obj8000a3d0R17::at(r17 as usize).unk_104c();
                    let c0 = cos_fn(platform::fmuls(f31 as f64, (a1 as f32) as f64));

                    let a2 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(16384) as u16;
                    let s1 = sin_fn(platform::fmuls(f31 as f64, (a2 as f32) as f64));
                    let a3 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(16384) as u16;
                    let c1 = cos_fn(platform::fmuls(f31 as f64, (a3 as f32) as f64));

                    let a4 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(32768) as u16;
                    let s2 = sin_fn(platform::fmuls(f31 as f64, (a4 as f32) as f64));
                    let a5 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(32768) as u16;
                    let c2 = cos_fn(platform::fmuls(f31 as f64, (a5 as f32) as f64));

                    let a6 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(49152) as u16;
                    let s3 = sin_fn(platform::fmuls(f31 as f64, (a6 as f32) as f64));
                    let a7 = (Obj8000a3d0R17::at(r17 as usize).unk_104c() as i16 as i32)
                        .wrapping_add(49152) as u16;
                    let c3 = cos_fn(platform::fmuls(f31 as f64, (a7 as f32) as f64));

                    let dx0 = platform::fmuls(f29 as f64, s0 as f64);
                    let cx = Obj8000a3d0R21::at(r21 as usize).unk_0();
                    let dx1 = platform::fmuls(f29 as f64, s1 as f64);
                    let cy = Obj8000a3d0R21::at(r21 as usize).unk_4();
                    let dx3 = platform::fmuls(f29 as f64, s3 as f64);
                    let dy0 = platform::fmuls(f28 as f64, c0 as f64);
                    let dx2 = platform::fmuls(f29 as f64, s2 as f64);
                    let dy1 = platform::fmuls(f28 as f64, c1 as f64);
                    let dy2 = platform::fmuls(f28 as f64, c2 as f64);
                    let dy3 = platform::fmuls(f28 as f64, c3 as f64);

                    let vx0 = add_vertex(cx, dx0);
                    let vx1 = add_vertex(cx, dx1);
                    let vx3 = add_vertex(cx, dx3);
                    let vx2 = add_vertex(cx, dx2);
                    let vy0 = add_vertex(cy, dy0);
                    let vy2 = add_vertex(cy, dy2);
                    let vy1 = add_vertex(cy, dy1);
                    let vy3 = add_vertex(cy, dy3);

                    platform::call3(0x801C_5570, 128, 0, 4);
                    platform::write_f32(0xCC00_8000, vx0);
                    platform::write_f32(0xCC00_8000, vy0);
                    platform::write_u8(0xCC00_8000, 0);
                    platform::write_u8(0xCC00_8000, 0);

                    platform::write_f32(0xCC00_8000, vx1);
                    platform::write_f32(0xCC00_8000, vy1);
                    platform::write_u8(0xCC00_8000, 1);
                    platform::write_u8(0xCC00_8000, 0);

                    platform::write_f32(0xCC00_8000, vx2);
                    platform::write_f32(0xCC00_8000, vy2);
                    platform::write_u8(0xCC00_8000, 1);
                    platform::write_u8(0xCC00_8000, 1);

                    platform::write_f32(0xCC00_8000, vx3);
                    platform::write_f32(0xCC00_8000, vy3);
                    platform::write_u8(0xCC00_8000, 0);
                    platform::write_u8(0xCC00_8000, 1);
                }
            }
        }

        r16 = r16.wrapping_add(1);
        r20 = r20.wrapping_add(8);
        r19 = r19.wrapping_add(12);
        r18 = r18.wrapping_add(4);
        r17 = r17.wrapping_add(2);
        r21 = r21.wrapping_add(12);
    }
}

// ---------------------------------------------------------------------------
// 0x8000D930 - GX triangle-strip ribbon renderer
// ---------------------------------------------------------------------------

/// Configures GX state and renders a 2D polyline ribbon as a `GX_TRIANGLESTRIP`
/// directly to the GX FIFO (`0xCC008000`), returning early when `+0xC34` is
/// zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000D930`.
/// - Address: `0x8000D930`, extent `1332` bytes, ending at `bclr 20,0`
///   (`0x8000DE60`); preceded by zero at `0x8000D92C` and followed by zero at
///   `0x8000DE64`.
/// - Table: none - unreferenced `.text` start found by prologue scan.
/// - Observed: returns immediately if `lhz [this+0xC34] == 0`; otherwise loads
///   texture `this+8`, sets GX vertex (`GX_POS_XY` f32, `GX_TEX_ST` u16 frac
///   `10`), TEV, blend, Z (`1, 3, 1`), fog, cull (`2`), dither, and TEV colors
///   from `[this+0x28]` and `[this+0x2C]`; fetches camera matrix via
///   `0x80164B30`/`0x802540B0`, zeroes its translation column, concatenates
///   with `0x8016A190(this, mtx_a)` and loads position matrix `0`; starts
///   `GXBegin(152, 0, [this+0xC34])`; emits the start pair from `this+0x30`
///   using `0x8000D870` (`vec2_sub`), `0x801611C0` (`atan2`), `+16384`, and
///   `0x80237C40`/`0x80237BD0` scaled by `[this+0xC30]`; loops `count - 4` in
///   steps of `2` emitting bisected-normal middle pairs; and emits the final
///   pair using the last segment angle `+16384`.
///
/// # Arguments
/// * `this` - ribbon object holding `GXTexObj` at `+0x08`, TEV colors at
///   `+0x28`/`+0x2C`, 12-byte nodes `(x: f32, y: f32, u: u16)` starting at
///   `+0x30`, half-width `f32` at `+0xC30`, and vertex count `u16` at `+0xC34`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live ribbon object with at least `count / 2` valid 12-byte
/// nodes starting at `this + 0x30` (with `count` even and `>= 4` when
/// non-zero), and the GX FIFO at `0xCC008000` must be ready for writes.
///
/// # Confidence
/// medium - every GX call, angle calculation, GQR3 `u16` conversion, loop
/// bound, and FIFO write is literal; callee names are inferred from their
/// signatures and sibling functions in this range.
pub unsafe fn draw_counted_strip_8000d930(this: u32) {
    let obj8000d930_this = Obj8000d930This::at(this as usize);
    if obj8000d930_this.unk_c34() == 0 {
        return;
    }

    platform::call2(0x801C_74C0, this.wrapping_add(8), 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 2, 10);
    platform::call0(0x8016_4F50);
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8110, 0);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call5(0x801C_82F0, 0, 4, 2, 8, 15);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 1, 4, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    platform::call3(0x801C_8E70, 1, 3, 1);
    platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);

    let fog_z = platform::read_f32(0x8042_B0F4);
    let mut fog_color = crate::platform::GuestLocal::at_frame(0x1C, 0u32);
    let set_fog = crate::platform::guest_fn!(0x801C_8920, fn(u32, u32, f32, f32, f32, f32));
    set_fog(0, fog_color.as_mut_ptr() as u32, fog_z, fog_z, fog_z, fog_z);

    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 2);
    platform::call1(0x801C_8F90, 1);

    let mut color1 = crate::platform::GuestLocal::at_frame(0x18, obj8000d930_this.unk_28());
    platform::call2(0x801C_8430, 1, color1.as_mut_ptr() as u32);
    let mut color2 = crate::platform::GuestLocal::at_frame(0x14, obj8000d930_this.unk_2c());
    platform::call2(0x801C_8430, 2, color2.as_mut_ptr() as u32);

    let get_cam = crate::platform::guest_fn!(0x8016_4B30, fn() -> u32);
    let mut cam_ptr = crate::platform::GuestLocal::at_frame(0x20, get_cam());
    let mut mtx_b = crate::platform::GuestLocal::at_frame_unwritten(0xB0, [0u32; 12]);
    let mtx_b_addr = mtx_b.as_mut_ptr() as usize;
    let mtx_b_addr_view = Obj8000d930MtxBAddr::at(mtx_b_addr);
    platform::call2(0x8025_40B0, cam_ptr.as_mut_ptr() as u32, mtx_b_addr as u32);

    let zero_f = platform::read_f32(0x8042_B0F4);
    mtx_b_addr_view.set_unk_c(zero_f);
    mtx_b_addr_view.set_unk_1c(zero_f);
    mtx_b_addr_view.set_unk_2c(zero_f);

    let mut mtx_a = crate::platform::GuestLocal::at_frame_unwritten(0x80, [0u32; 12]);
    let mtx_a_addr = mtx_a.as_mut_ptr() as usize;
    platform::call2(0x8016_A190, this, mtx_a_addr as u32);
    platform::call3(
        0x801C_0540,
        mtx_a_addr as u32,
        mtx_b_addr as u32,
        mtx_a_addr as u32,
    );
    platform::call2(0x801C_9940, mtx_a_addr as u32, 0);
    platform::call1(0x801C_9A60, 0);

    let count = obj8000d930_this.unk_c34() as u32;
    platform::call3(0x801C_5570, 152, 0, count);

    let atan2_fn = crate::platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
    let cos_fn = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sin_fn = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);

    let mut ptr = this.wrapping_add(0x30);
    let half_w = obj8000d930_this.unk_c30();

    // Start cap pair
    let mut diff0 = crate::platform::GuestLocal::at_frame_unwritten(0x78, [0.0f32; 2]);
    let diff0_addr = diff0.as_mut_ptr() as usize;
    let diff0_addr_view = Obj8000d930::at(diff0_addr);
    platform::call3(0x8000_D870, diff0_addr as u32, ptr, ptr.wrapping_add(12));
    let mut prev_ang = (atan2_fn(
        diff0_addr_view.unk_4(),
        diff0_addr_view.unk_0(),
    ) & 0xFFFF) as u16;
    let perp0 = (prev_ang as i16 as i32).wrapping_add(16384) as u16;
    let scale0 = platform::read_f32(0x8042_B0F8);
    let ox0 = platform::fmuls(
        cos_fn(platform::fmuls(scale0 as f64, (perp0 as f32) as f64)) as f64,
        half_w as f64,
    );
    let scale0_b = platform::read_f32(0x8042_B0F8);
    let oy0 = platform::fmuls(
        sin_fn(platform::fmuls(scale0_b as f64, (perp0 as f32) as f64)) as f64,
        half_w as f64,
    );

    let x0 = Obj8000d930Ptr::at(ptr as usize).unk_0();
    let y0 = Obj8000d930Ptr::at(ptr as usize).unk_4();
    platform::write_f32(0xCC00_8000, platform::fsubs(x0 as f64, ox0 as f64));
    platform::write_f32(0xCC00_8000, platform::fsubs(y0 as f64, oy0 as f64));
    platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
    platform::write_u16(0xCC00_8000, 1024);

    let x0_b = Obj8000d930Ptr::at(ptr as usize).unk_0();
    let y0_b = Obj8000d930Ptr::at(ptr as usize).unk_4();
    platform::write_f32(0xCC00_8000, platform::fadds(x0_b as f64, ox0 as f64));
    platform::write_f32(0xCC00_8000, platform::fadds(y0_b as f64, oy0 as f64));
    platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
    ptr = ptr.wrapping_add(12);
    platform::write_u16(0xCC00_8000, 0);

    // Interior bisected-normal pairs
    let mut rem = (obj8000d930_this.unk_c34() as i32).wrapping_sub(4);
    if rem != 0 {
        let scale_mid = platform::read_f32(0x8042_B0F8);
        let mut diff_i = crate::platform::GuestLocal::at_frame_unwritten(0x58, [0.0f32; 2]);
        let diff_i_addr = diff_i.as_mut_ptr() as usize;
        let diff_i_addr_view = Obj8000d930DiffIAddr::at(diff_i_addr);
        while rem != 0 {
            platform::call3(0x8000_D870, diff_i_addr as u32, ptr, ptr.wrapping_add(12));
            let next_ang = (atan2_fn(
                diff_i_addr_view.unk_4(),
                diff_i_addr_view.unk_0(),
            ) & 0xFFFF) as u16;
            let prev_s = prev_ang as i16 as i32;
            let delta = (next_ang as i16 as i32).wrapping_sub(prev_s);
            let half = (delta as i16 as i32) >> 1;
            let perp = half.wrapping_add(16384).wrapping_add(prev_s) as u16;

            let ox = platform::fmuls(
                cos_fn(platform::fmuls(scale_mid as f64, (perp as f32) as f64)) as f64,
                half_w as f64,
            );
            let oy = platform::fmuls(
                sin_fn(platform::fmuls(scale_mid as f64, (perp as f32) as f64)) as f64,
                half_w as f64,
            );

            prev_ang = next_ang;
            rem = rem.wrapping_sub(2);

            let xi = Obj8000d930Ptr::at(ptr as usize).unk_0();
            let yi = Obj8000d930Ptr::at(ptr as usize).unk_4();
            platform::write_f32(0xCC00_8000, platform::fsubs(xi as f64, ox as f64));
            platform::write_f32(0xCC00_8000, platform::fsubs(yi as f64, oy as f64));
            platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
            platform::write_u16(0xCC00_8000, 1024);

            let xi_b = Obj8000d930Ptr::at(ptr as usize).unk_0();
            let yi_b = Obj8000d930Ptr::at(ptr as usize).unk_4();
            platform::write_f32(0xCC00_8000, platform::fadds(xi_b as f64, ox as f64));
            platform::write_f32(0xCC00_8000, platform::fadds(yi_b as f64, oy as f64));
            platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
            ptr = ptr.wrapping_add(12);
            platform::write_u16(0xCC00_8000, 0);
        }
    }

    // End cap pair
    let perp_end = (prev_ang as i16 as i32).wrapping_add(16384) as u16;
    let scale_e0 = platform::read_f32(0x8042_B0F8);
    let ox_e = platform::fmuls(
        cos_fn(platform::fmuls(scale_e0 as f64, (perp_end as f32) as f64)) as f64,
        half_w as f64,
    );
    let scale_e1 = platform::read_f32(0x8042_B0F8);
    let oy_e = platform::fmuls(
        sin_fn(platform::fmuls(scale_e1 as f64, (perp_end as f32) as f64)) as f64,
        half_w as f64,
    );

    let xe = Obj8000d930Ptr::at(ptr as usize).unk_0();
    let ye = Obj8000d930Ptr::at(ptr as usize).unk_4();
    platform::write_f32(0xCC00_8000, platform::fsubs(xe as f64, ox_e as f64));
    platform::write_f32(0xCC00_8000, platform::fsubs(ye as f64, oy_e as f64));
    platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
    platform::write_u16(0xCC00_8000, 1024);

    let xe_b = Obj8000d930Ptr::at(ptr as usize).unk_0();
    let ye_b = Obj8000d930Ptr::at(ptr as usize).unk_4();
    platform::write_f32(0xCC00_8000, platform::fadds(xe_b as f64, ox_e as f64));
    platform::write_f32(0xCC00_8000, platform::fadds(ye_b as f64, oy_e as f64));
    platform::write_u16(0xCC00_8000, Obj8000d930Ptr::at(ptr as usize).unk_8());
    platform::write_u16(0xCC00_8000, 0);
}

/// Clears the actor's step word, resets two bytes and stamps bit 0 on three
/// child flag bytes.
///
/// `+0x404` becomes `3` and `+0x448` becomes `0`. For each of the three object
/// pointers at `+0x3A4`, `+0x3A8` and `+0x3AC` the flags byte at `+0xBB` is
/// masked to bits 1..6 (`rlwinm 0,24,30`), bit 0 is set (`ori 1`) and the byte
/// is stored back. Finally `+0x445` is cleared.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for 0x80012560.
/// - Evidence: `work/dol/main.elf` at `0x80012560..0x800125B4` (84 bytes).
///   The listed word `0x80012558` and the word at `0x8001255C` are zero
///   padding, so the body starts at `0x80012560`.
/// - observed: `li r0,3` / `stw r0,0x404(r3)`, `li r4,0` / `stb r4,0x448(r3)`
///   and `stb r4,0x445(r3)`, and three identical blocks
///   `lwz r5,0x3A4/0x3A8/0x3AC(r3)`, `lbz r0,0xBB(r5)`,
///   `rlwinm r0,r0,0,24,30`, `ori r0,r0,1`, `stb r0,0xBB(r5)`, then the single
///   `bclr 20,0` at `0x800125B0`.
/// - Callers: no `bl` in `main.dol` targets it; the address comes from the
///   padding in front of the slot recorded by
///   `docs/UNTABLED_POINTER_TABLES.md` row 75.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Writes `+0x404`, `+0x448`, `+0x445` and the `+0xBB` byte of the three child
/// objects behind the `+0x3A4` pointers.
///
/// # Safety
/// `this` must be live and `+0x3A4..+0x3AC` must hold readable objects.
///
/// # Confidence
/// high - every offset, the bit mask and the three identical flag updates are
/// literal.
pub unsafe fn course_select_guide_finalize_state_scroll_guide_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_404((3u32 as i32));
    let first = d_course_select_guide.unk_3a4() as usize;
    let first_view = Obj80012560::at(first);
    d_course_select_guide.set_unk_448(0);
    first_view.set_unk_bb((first_view.unk_bb() & 0xfe) | 1);
    let second = d_course_select_guide.unk_3a8() as usize;
    let second_view = Obj80012560Second::at(second);
    second_view.set_unk_bb((second_view.unk_bb() & 0xfe) | 1);
    let third = d_course_select_guide.unk_3ac() as usize;
    let third_view = Obj80012560Third::at(third);
    third_view.set_unk_bb((third_view.unk_bb() & 0xfe) | 1);
    d_course_select_guide.set_unk_445(0);
}

/// Tests the word at `tp` against three literal type tags.
///
/// # Original (untabled)
/// - Address: `0x8000f7b0`, extent 80 bytes, ending at `0x8000f7fc`; no `functions.tsv` row.
/// - Observed: `cmpl`/`bne` against `0x802f8fb8`, the same against `0x802f8f98`
///   (each returning `1`), then `subf`/`cntlzw`/`rlwinm r3,r0,27,5,31` against
///   `0x802f86f0`.
///
/// # Arguments
/// - `tp`: pointer to the candidate tag word.
///
/// # Returns
/// `1` when `*tp` equals one of the three tags, else `0`.
///
/// # Safety
/// `tp` must be readable.
///
/// # Confidence
/// high - every compared constant is literal.
pub unsafe fn is_vtable_one_of_three_8000f7b0(_this: usize, tp: usize) -> u32 {
    let tag = crate::platform::read_u32(tp);
    (tag == 0x802f_8fb8 || tag == 0x802f_8f98 || tag == 0x802f_86f0) as u32
}

/// `lis`/`addi` sequence returning the literal `0x802f8fb8`.
///
/// # Original (untabled)
/// - Address: `0x8000f830`, extent 12 bytes, ending at `0x8000f838`; no `functions.tsv` row.
/// - Observed: `lis r3,0x8030` / `addi r3,r3,-28744` / `blr`.
///
/// # Returns
/// `0x802f8fb8` in `r3`.
///
/// # Confidence
/// high - the address arithmetic is literal.
pub unsafe fn return_data_802f8fb8_8000f830() -> usize { 0x802f_8fb8 }

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80010b00`, extent 16 bytes, ending at `0x80010b0c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot10_80010b00(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80010fe0`, extent 16 bytes, ending at `0x80010fec`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot18_80010fe0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80012850`, extent 16 bytes, ending at `0x8001285c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot0c_80012850(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80012890`, extent 16 bytes, ending at `0x8001289c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x20`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot20_80012890(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Dispatches on a `0x9991xxxx` tag, forwarding to a two-argument entry point.
///
/// # Original (untabled)
/// - Address: `0x80006A50`, extent 24 bytes, ending at `b 0x802B6720` at `0x80006A64`.
/// - Observed: `addis r0,r4,0x9991`; `cmpli cr0,0,r0,0x6E74`; on match
///   `mr r3,r5` then `b 0x800B12D0`, else `b 0x802B6720`.
/// # Returns
/// the tail callee's `r3`.
/// # Confidence
/// medium - both targets and the tag compare are literal; the tag
///   means "different rel module" by shape only.
pub unsafe fn get_resource_or_font_data_80006a50(a: u32, b: u32, c: u32) -> u32 {
    if b.wrapping_add(0x9991_0000) == 0x6E74 {
        platform::call1(0x800B_12D0, c)
    } else {
        platform::call3(0x802B_6720, a, b, c)
    }
}

/// Compares the caller's vtable word against `0x802F86F0`.
///
/// # Original (untabled)
/// - Address: `0x8000D170`, extent 28 bytes, ending at `blr` at `0x8000D188`.
/// - Observed: `lis r3,0x8030` / `addi r3,r3,-30992`; `subf r0,r0,r3` on the
///   word at `r4`; `cntlzw`; `rlwinm ...,27,5,31`.
/// # Returns
/// `1` when `*r4 == 0x802F86F0`, else `0`.
/// # Confidence
/// high - literal address compare.
pub unsafe fn is_vtable_word_802f86f0_8000d170(_this: usize, arg: usize) -> u32 {
    let base = 0x802F_86F0u32;
    let z = base.wrapping_sub(read_u32(arg)).leading_zeros();
    (z.wrapping_shl(27) | (z >> 5)) & 0x07FF_FFFF
}

/// Virtual-slot trampoline: dispatches slot `+0x1C` of the object at `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8000F300`, extent 20 bytes, ending at `bcctr 20,0` at `0x8000F310`.
/// - Observed: `lwz r3,0x24(r3)`; `lwz r12,0x0(r3)`; `lwz r12,0x1C(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn dispatch_member24_vslot1c_8000f300(this: usize) -> u32 {
    let obj8000f300 = Obj8000f300::at(this);
    let obj = obj8000f300.unk_24() as usize;
    let vt = read_u32(obj) as usize;
    platform::call1(read_u32(vt + 0x1C) as usize, obj as u32)
}

/// Tail-calls `0x8000F570(obj, 6, 0, 0)` when the object at `+0x24` exists.
///
/// # Original (untabled)
/// - Address: `0x8000F3E0`, extent 28 bytes, ending at `b 0x8000F570` at `0x8000F3F8`.
/// - Observed: `lwz r3,0x24(r3)`; `cmpi cr0,3,r3,0`; `bclr 12,2` on null;
///   `li r4,6`; `li r5,0`; `li r6,0`; `b 0x8000F570`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal guard and constant arguments.
pub unsafe fn call_rail_scn_group_proc_on_member24_8000f3e0(this: usize) {
    let obj8000f3e0 = Obj8000f3e0::at(this);
    let obj = obj8000f3e0.unk_24();
    if obj != 0 {
        platform::call4(0x8000_F570, obj, 6, 0, 0);
    }
}

/// Ticks the counter at `+0x424` and fires the `+0x1A0` callback when it expires.
///
/// # Original (untabled)
/// - Address: `0x80010F70`, extent 108 bytes, ending at `bcctr 20,0` at `0x80010FD8`.
/// - Observed: `lbz`/`cmpi`/`bclr 4,2` guards on `+0x448`, `+0x442`, `+0x437`;
///   `lwz r4,0x424(r3)` with `cmpi cr0,4,r4,0` / `bc 4,1` decrementing it, else
///   it is zeroed and `lbz r0,0x436(r3)` may `bclr 12,2`; finally
///   `lwzu r12,0x1A0(r3)` and `lwz r12,0x18(r12)` + `bcctr` with `r4 = 0x803516F8`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - all guards, offsets and the slot-`0x18` dispatch are
///   literal; the callback argument is a vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_world_course_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_448() != 0 || d_course_select_guide.unk_442() != 0 || d_course_select_guide.unk_437() != 0 {
        return;
    }
    // `cmpwi`/`ble`: the counter is signed.
    let count = d_course_select_guide.unk_424();
    if count as i32 > 0 {
        d_course_select_guide.set_unk_424(count - 1);
        return;
    }
    d_course_select_guide.set_unk_424(0);
    if d_course_select_guide.unk_436() == 0 {
        return;
    }
    let sub = this + 0x1A0;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_16F8);
}

/// Empty stub.
///
/// # Original (untabled)
/// - Address: `0x80010FF0`, extent 4 bytes, ending at `blr` at `0x80010FF0`.
/// - Observed: `blr` only.
/// # Returns
/// nothing.
/// # Confidence
/// high - the body is one instruction.
pub unsafe fn course_select_guide_finalize_state_world_course_on_stage_wait() {}

/// Resets the `+0x436` flag and re-arms channel `2` with the `+0x439` value.
///
/// # Original (untabled)
/// - Address: `0x80011000`, extent 32 bytes, ending at `b 0x800C92F0` at `0x8001101C`.
/// - Observed: `li r4,1`; `stb r4,0x449(r3)`; `li r4,2`; `lbz r5,0x439(r3)`;
///   `stb r0,0x436(r3)`; `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal stores and constant arguments.
pub unsafe fn course_select_guide_initialize_state_world_course_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_449(1);
    let value = d_course_select_guide.unk_439() as u32;
    d_course_select_guide.set_unk_436(0);
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 2, value);
}

/// Clears the byte at `+0x449`.
///
/// # Original (untabled)
/// - Address: `0x800110B0`, extent 12 bytes, ending at `blr` at `0x800110B8`.
/// - Observed: `li r0,0`; `stb r0,0x449(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn course_select_guide_finalize_state_world_course_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_449(0);
}

/// Tail-calls channel `5` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x800110C0`, extent 12 bytes, ending at `b 0x800C9380` at `0x800110C8`.
/// - Observed: `li r4,5`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_world_course_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 5);
}

/// Clears the `+0x436` flag and fires the `+0x1A0` callback.
///
/// # Original (untabled)
/// - Address: `0x800110D0`, extent 56 bytes, ending at `bcctr 20,0` at `0x80011104`.
/// - Observed: `lbz`/`cmpi`/`bclr 4,2` guard on `+0x442`; `stb r4,0x436(r3)`;
///   `lbz r0,0x437(r3)` with `bclr 12,2`; `lwzu r12,0x1A0(r3)` slot `0x18`
///   with `r4 = 0x80351778`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal guards and dispatch; the argument is a
///   vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_world_course_disp(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_442() != 0 {
        return;
    }
    d_course_select_guide.set_unk_436(0);
    if d_course_select_guide.unk_437() == 0 {
        return;
    }
    let sub = this + 0x1A0;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1778);
}

/// Clears the byte at `+0x449`.
///
/// # Original (untabled)
/// - Address: `0x80011220`, extent 12 bytes, ending at `blr` at `0x80011228`.
/// - Observed: `li r0,0`; `stb r0,0x449(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x800110B0`.
pub unsafe fn course_select_guide_finalize_state_world_course_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_449(0);
}

/// Ticks the counter at `+0x428` and fires the `+0x1DC` callback when it expires.
///
/// # Original (untabled)
/// - Address: `0x80011240`, extent 108 bytes, ending at `bcctr 20,0` at `0x800112A8`.
/// - Observed: `lbz`/`cmpi`/`bclr 4,2` guards on `+0x448` and `+0x442`;
///   `lbz r0,0x43B(r3)` with `bc 12,2`; `lwz r4,0x428(r3)` decremented while
///   positive, else zeroed and `+0x43A` gates `lwzu r12,0x1DC(r3)` slot `0x18`
///   with `r4 = 0x803517F8`.
/// # Returns
/// the callback's `r3` on the dispatch path; `this` (the untouched `r3`) on
/// the early returns.
/// # Confidence
/// medium - all offsets and the dispatch are literal; the
///   callback argument is a vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_guide_on_stage_wait(this: usize) -> u32 {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_448() != 0 || d_course_select_guide.unk_442() != 0 {
        return this as u32;
    }
    if d_course_select_guide.unk_43b() != 0 {
        return this as u32;
    }
    // `cmpwi`/`ble`: the counter is signed.
    let count = d_course_select_guide.unk_428();
    if count as i32 > 0 {
        d_course_select_guide.set_unk_428(count - 1);
        return this as u32;
    }
    d_course_select_guide.set_unk_428(0);
    if d_course_select_guide.unk_43a() == 0 {
        return this as u32;
    }
    let sub = this + 0x1DC;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_17F8)
}

/// Tail-jumps `0x80010690` with the caller's registers intact.
///
/// # Original (untabled)
/// - Address: `0x800112B0`, extent 4 bytes, ending at `b 0x80010690` at `0x800112B0`.
/// - Observed: `b 0x80010690`.
/// # Returns
/// the callee's `r3`.
/// # Confidence
/// high - single unconditional branch.
pub unsafe fn course_select_guide_finalize_state_guide_on_stage_wait(this: usize) -> u32 {
    platform::call1(0x8001_0690, this as u32)
}

/// Clears the `+0x43A` flag and fires the `+0x1DC` callback.
///
/// # Original (untabled)
/// - Address: `0x80011420`, extent 56 bytes, ending at `bcctr 20,0` at `0x80011454`.
/// - Observed: `lbz`/`cmpi`/`bclr 4,2` guard on `+0x442`; `stb r4,0x43A(r3)`;
///   `lbz r0,0x43B(r3)` with `bclr 12,2`; `lwzu r12,0x1DC(r3)` slot `0x18`
///   with `r4 = 0x80351878`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal guards and dispatch.
pub unsafe fn course_select_guide_execute_state_guide_disp(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_442() != 0 {
        return;
    }
    d_course_select_guide.set_unk_43a(0);
    if d_course_select_guide.unk_43b() == 0 {
        return;
    }
    let sub = this + 0x1DC;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1878);
}

/// Sets the `+0x44A` flag and re-arms channel `11`.
///
/// # Original (untabled)
/// - Address: `0x80011640`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80011654`.
/// - Observed: `li r0,1`; `stb r0,0x44A(r3)`; `li r4,11`; `li r5,0`;
///   `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_up_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44a(1);
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 11, 0);
}

/// Clears the byte at `+0x44A`.
///
/// # Original (untabled)
/// - Address: `0x80011720`, extent 12 bytes, ending at `blr` at `0x80011728`.
/// - Observed: `li r0,0`; `stb r0,0x44A(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011890`.
pub unsafe fn course_select_guide_finalize_state_up_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44a(0);
}

/// Tail-calls channel `15` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80011730`, extent 12 bytes, ending at `b 0x800C9380` at `0x80011738`.
/// - Observed: `li r4,15`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_up_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 15);
}

/// Clears the byte at `+0x44A`.
///
/// # Original (untabled)
/// - Address: `0x80011890`, extent 12 bytes, ending at `blr` at `0x80011898`.
/// - Observed: `li r0,0`; `stb r0,0x44A(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011720`.
pub unsafe fn course_select_guide_finalize_state_up_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44a(0);
}

/// Sets the `+0x44B` flag and re-arms channel `12`.
///
/// # Original (untabled)
/// - Address: `0x80011930`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80011944`.
/// - Observed: `li r0,1`; `stb r0,0x44B(r3)`; `li r4,12`; `li r5,0`;
///   `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_down_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44b(1);
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 12, 0);
}

/// Clears the byte at `+0x44B`.
///
/// # Original (untabled)
/// - Address: `0x800119F0`, extent 12 bytes, ending at `blr` at `0x800119F8`.
/// - Observed: `li r0,0`; `stb r0,0x44B(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011B60`.
pub unsafe fn course_select_guide_finalize_state_down_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44b(0);
}

/// Tail-calls channel `16` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80011A00`, extent 12 bytes, ending at `b 0x800C9380` at `0x80011A08`.
/// - Observed: `li r4,16`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_down_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 16);
}

/// Clears the byte at `+0x44B`.
///
/// # Original (untabled)
/// - Address: `0x80011B60`, extent 12 bytes, ending at `blr` at `0x80011B68`.
/// - Observed: `li r0,0`; `stb r0,0x44B(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x800119F0`.
pub unsafe fn course_select_guide_finalize_state_down_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44b(0);
}

/// Sets the `+0x44C` flag and re-arms channel `10`.
///
/// # Original (untabled)
/// - Address: `0x80011C00`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80011C14`.
/// - Observed: `li r0,1`; `stb r0,0x44C(r3)`; `li r4,10`; `li r5,0`;
///   `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_left_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44c(1);
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 10, 0);
}

/// Clears the byte at `+0x44C`.
///
/// # Original (untabled)
/// - Address: `0x80011CC0`, extent 12 bytes, ending at `blr` at `0x80011CC8`.
/// - Observed: `li r0,0`; `stb r0,0x44C(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011E30`.
pub unsafe fn course_select_guide_finalize_state_left_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44c(0);
}

/// Tail-calls channel `14` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80011CD0`, extent 12 bytes, ending at `b 0x800C9380` at `0x80011CD8`.
/// - Observed: `li r4,14`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_left_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 14);
}

/// Clears the byte at `+0x44C`.
///
/// # Original (untabled)
/// - Address: `0x80011E30`, extent 12 bytes, ending at `blr` at `0x80011E38`.
/// - Observed: `li r0,0`; `stb r0,0x44C(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011CC0`.
pub unsafe fn course_select_guide_finalize_state_left_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44c(0);
}

/// Sets the `+0x44D` flag and re-arms channel `9`.
///
/// # Original (untabled)
/// - Address: `0x80011ED0`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80011EE4`.
/// - Observed: `li r0,1`; `stb r0,0x44D(r3)`; `li r4,9`; `li r5,0`;
///   `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_right_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44d(1);
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 9, 0);
}

/// Clears the byte at `+0x44D`.
///
/// # Original (untabled)
/// - Address: `0x80011F90`, extent 12 bytes, ending at `blr` at `0x80011F98`.
/// - Observed: `li r0,0`; `stb r0,0x44D(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80012100`.
pub unsafe fn course_select_guide_finalize_state_right_on_stage_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44d(0);
}

/// Tail-calls channel `13` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80011FA0`, extent 12 bytes, ending at `b 0x800C9380` at `0x80011FA8`.
/// - Observed: `li r4,13`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_right_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 13);
}

/// Clears the byte at `+0x44D`.
///
/// # Original (untabled)
/// - Address: `0x80012100`, extent 12 bytes, ending at `blr` at `0x80012108`.
/// - Observed: `li r0,0`; `stb r0,0x44D(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x80011F90`.
pub unsafe fn course_select_guide_finalize_state_right_exit_anime_end_check(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_44d(0);
}

/// Fires the `+0x308` callback when the `+0x443` flag is set.
///
/// # Original (untabled)
/// - Address: `0x80012120`, extent 36 bytes, ending at `bcctr 20,0` at `0x80012140`.
/// - Observed: `lbz r0,0x443(r3)`; `cmpi`; `bclr 12,2`; `lwzu r12,0x308(r3)`
///   slot `0x18` with `r4 = 0x80351CF8`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal; the slot argument is a vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_shadow_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_443() == 0 {
        return;
    }
    let sub = this + 0x308;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1CF8);
}

/// Clears the byte at `+0x443`.
///
/// # Original (untabled)
/// - Address: `0x80012150`, extent 12 bytes, ending at `blr` at `0x80012158`.
/// - Observed: `li r0,0`; `stb r0,0x443(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn course_select_guide_finalize_state_shadow_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_443(0);
}

/// Tail-calls channel `21` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80012160`, extent 16 bytes, ending at `b 0x800C92F0` at `0x8001216C`.
/// - Observed: `li r4,21`; `li r5,0`; `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_shadow_on_stage_anime_end_check(this: usize) {
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 21, 0);
}

/// Fires the `+0x308` callback when the `+0x444` flag is set.
///
/// # Original (untabled)
/// - Address: `0x800121F0`, extent 36 bytes, ending at `bcctr 20,0` at `0x80012210`.
/// - Observed: `lbz r0,0x444(r3)`; `cmpi`; `bclr 12,2`; `lwzu r12,0x308(r3)`
///   slot `0x18` with `r4 = 0x80351D78`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal; the slot argument is a vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_shadow_disp(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_444() == 0 {
        return;
    }
    let sub = this + 0x308;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1D78);
}

/// Clears the byte at `+0x444`.
///
/// # Original (untabled)
/// - Address: `0x80012220`, extent 12 bytes, ending at `blr` at `0x80012228`.
/// - Observed: `li r0,0`; `stb r0,0x444(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn course_select_guide_finalize_state_shadow_disp(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_444(0);
}

/// Tail-calls channel `22` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80012230`, extent 16 bytes, ending at `b 0x800C92F0` at `0x8001223C`.
/// - Observed: `li r4,22`; `li r5,0`; `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_shadow_exit_anime_end_check(this: usize) {
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 22, 0);
}

/// Clears the byte at `+0x448`.
///
/// # Original (untabled)
/// - Address: `0x800122B0`, extent 12 bytes, ending at `blr` at `0x800122B8`.
/// - Observed: `li r0,0`; `stb r0,0x448(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn course_select_guide_initialize_state_scroll_guide_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_448(0);
}

/// Drops four state flags, or fires the `+0x344` callback while they are clear.
///
/// # Original (untabled)
/// - Address: `0x800122C0`, extent 80 bytes, ending at `bcctr 20,0` at `0x80012310`.
/// - Observed: `lbz r0,0x447(r3)` and `+0x43C` with `bc 4,2` into a four-`stb`
///   clear of `+0x447`/`+0x448`/`+0x43C`/`+0x445`; otherwise `lbz r0,0x446(r3)`
///   with `bclr 12,2`, then `lwzu r12,0x344(r3)` slot `0x18` with
///   `r4 = 0x80351DF8`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal; the callback argument is a vtable descriptor
///   table and the flag meanings are inferred.
pub unsafe fn course_select_guide_execute_state_scroll_guide_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_447() != 0 || d_course_select_guide.unk_43c() != 0 {
        d_course_select_guide.set_unk_447(0);
        d_course_select_guide.set_unk_448(0);
        d_course_select_guide.set_unk_43c(0);
        d_course_select_guide.set_unk_445(0);
        return;
    }
    if d_course_select_guide.unk_446() == 0 {
        return;
    }
    let sub = this + 0x344;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1DF8);
}

/// Clears the byte at `+0x446`.
///
/// # Original (untabled)
/// - Address: `0x80012320`, extent 12 bytes, ending at `blr` at `0x80012328`.
/// - Observed: `li r0,0`; `stb r0,0x446(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn course_select_guide_finalize_state_scroll_guide_on_stage_wait(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    d_course_select_guide.set_unk_446(0);
}

/// Tail-calls channel `3` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80012460`, extent 12 bytes, ending at `b 0x800C9380` at `0x80012468`.
/// - Observed: `li r4,3`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn course_select_guide_initialize_state_scroll_guide_disp(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 3);
}

/// Fires the `+0x344` callback when the `+0x447` flag is set.
///
/// # Original (untabled)
/// - Address: `0x80012470`, extent 36 bytes, ending at `bcctr 20,0` at `0x80012490`.
/// - Observed: `lbz r0,0x447(r3)`; `cmpi`; `bclr 12,2`; `lwzu r12,0x344(r3)`
///   slot `0x18` with `r4 = 0x80351E78`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal; the slot argument is a vtable descriptor table.
pub unsafe fn course_select_guide_execute_state_scroll_guide_disp(this: usize) {
    let d_course_select_guide = DCourseSelectGuide::at(this);
    if d_course_select_guide.unk_447() == 0 {
        return;
    }
    let sub = this + 0x344;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1E78);
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x80012770`, extent 8 bytes, ending at `blr` at `0x80012774`.
/// - Observed: `li r3,1`; `blr`.
/// # Returns
/// `1`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_1_80012770() -> u32 {
    1
}

/// Stores zero through the out-pointer.
///
/// # Original (untabled)
/// - Address: `0x800127E0`, extent 12 bytes, ending at `blr` at `0x800127E8`.
/// - Observed: `li r0,0`; `stw r0,0x0(r4)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn clear_word_800127e0(_this: usize, out: usize) {
    write_u32(out, 0);
}

/// Virtual-slot trampoline: dispatches slot `+0x28` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x800127F0`, extent 28 bytes, ending at `bcctr 20,0` at `0x80012808`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x28(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn forward_member08_vslot28_with_arg04_800127f0(this: usize) -> u32 {
    let obj800127f0 = Obj800127f0::at(this);
    let arg = obj800127f0.unk_4();
    let obj = obj800127f0.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_ID_INITIALIZE_STATE) as usize, obj as u32, arg)
}

/// Virtual-slot trampoline: dispatches slot `+0x2C` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x80012810`, extent 28 bytes, ending at `bcctr 20,0` at `0x80012828`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x2C(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn forward_member08_vslot2c_with_arg04_80012810(this: usize) -> u32 {
    let obj80012810 = Obj80012810::at(this);
    let arg = obj80012810.unk_4();
    let obj = obj80012810.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_ID_EXECUTE_STATE) as usize, obj as u32, arg)
}

/// Virtual-slot trampoline: dispatches slot `+0x30` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x80012830`, extent 28 bytes, ending at `bcctr 20,0` at `0x80012848`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x30(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn forward_member08_vslot30_with_arg04_80012830(this: usize) -> u32 {
    let obj80012830 = Obj80012830::at(this);
    let arg = obj80012830.unk_4();
    let obj = obj80012830.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_ID_FINALIZE_STATE) as usize, obj as u32, arg)
}

/// Returns the constant `2`, a class/kind id read from a table slot.
///
/// # Original (untabled)
/// - Address: `0x8000f720`, extent `8` bytes, ending at `bclr 20,0` at `0x8000f724`; data word at `0x802fe434` (22 copies in all, including `0x802ff67c` in the `0x802FF670` vtable).
/// - Observed: `li r3,2` / `bclr 20,0`.
///
/// # Returns
/// `2` in `r3`; no argument register is read.
///
/// # Confidence
/// high - both words are literal and the preceding word is zero.
pub unsafe fn return_2_8000f720() -> u32 {
    2
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80012860`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001286c`; data word at `0x802fea4c` (twin `0x802fea7c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot14_80012860(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80012870`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001287c`; data word at `0x802fea54` (twin `0x802fea84`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot1c_80012870(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800128b0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800128bc`; data word at `0x802fea5c` (twin `0x802fea8c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot24_800128b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800128d0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800128dc`; data word at `0x802fea60` (twin `0x802fea90`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot28_800128d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800128f0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800128fc`; data word at `0x802fea64` (twin `0x802fea94`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot2c_800128f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}
