//! Path/rail nodes and the course-select cursor helpers in the same band.
//!
//! **What lives here.** Four related clusters:
//!
//! * **Node-collection accessors** (`0x8000D190..0x8000D660`). Every one takes
//!   an owner object, reads a manager pointer from `[this+4]`, dynamically
//!   casts it to the type described by `0x802F8FF0`, then reads or writes a
//!   node through the collection API at `0x8023B800..0x8023B8C0`. They are
//!   [`d3d_set_mat_cull_mode`], [`d3d_reset_tev_color_all`], [`d3d_reset_tev_k_color_all`], [`d3d_get_tev_k_color`] and
//!   [`d3d_set_node_visibility`].
//! * **Rail / follower state** (`0x8000DE70..0x8000E840`). A follower object
//!   reserves `+0x30..+0xC36`: an anchor point, up to 255 12-byte polyline
//!   points, a speed and an encoded point count. [`hash_98_e6_b2_b6_36644_dac`] builds the
//!   polyline, [`d3d_rtex_line_create`] and [`d3d_rtex_move_pipe_create`] initialise followers, and
//!   [`d3d_rtex_move_pipe_acm_l_len_total`] sums a rail length.
//! * **Record writers** (`0x8000D0A0`, `0x8000EFC0`, `0x8000F0F0`).
//!   [`hash_450_d9645_d859_bd6_d`] clears a 0x20-byte route record; [`d3d_set_res_tev_color_all`] is the
//!   single-value twin of the node writer [`d3d_reset_tev_color_all`]; [`d3d_rtex_quad_many_twin_set_ofs`]
//!   stores a three-word vector at a fixed record stride.
//! * **Wave-11 band additions** (`0x8000D7E0..0x800126A0`). The follower
//!   transform seed, two actor-attach wrappers, the course-select cursor
//!   constructor/deleting-destructor family, and the per-slot cursor state
//!   writers. They live here because wave 11 assigned the whole
//!   `0x8000C000..0x80014000` band to this module; the path/rail cluster above
//!   is the file's original subject.
//!
//! **Original addresses.** `0x8000D0A0`, `0x8000D190`, `0x8000D260`,
//! `0x8000D3B0`, `0x8000D5B0`, `0x8000D660`, `0x8000D7E0`, `0x8000DE70`,
//! `0x8000DF60`, `0x8000E030`, `0x8000E840`, `0x8000EFC0`, `0x8000F0F0`,
//! `0x8000F370`, `0x8000F800`, `0x8000FC30`, `0x8000FE90`, `0x8000FED0`,
//! `0x8000FF10`, `0x8000FFB0`, `0x8000FFF0`, `0x80010030`, `0x80010070`,
//! `0x800100D0`, `0x800105C0`, `0x800108C0`, `0x80010F40`, `0x80011020`,
//! `0x80011120`, `0x80011180`, `0x800112C0`, `0x80011310`, `0x800113E0`,
//! `0x80011470`, `0x800114E0`, `0x800115C0`, `0x800126A0` - all inside the
//! `0x8000C000..0x80014000` band.
//!
//! **Why it exists.** Actors that follow a rail share this state machine. The
//! node API itself (`0x8023xxxx`) and the iterator API (`0x8025Cxxx`) are
//! owned by other layers, so the calls stay opaque; the argument order and the
//! iteration are exact. The cursor cluster is the course-select counterpart of
//! the same "per-slot object plus state byte" pattern and has no other
//! destination module in this band.
//!
//! **Dependencies.** `crate::platform`; [`crate::render::geometry::vec2_differs_from`]
//! for the duplicate-point test; and the opaque callees documented beside their
//! constants (`0x80168400` collection lookup, `0x8023xxxx` node payloads,
//! `0x8025Cxxx` iterators, `0x80164FD0` actor base, `0x8016A2A0`/`0x8016A0F0`
//! model flags, `0x802C7C70`/`0x802C7B70` scene sub-objects, `0x800C9490`
//! cursor show/hide, `0x800C9A60` cursor animation).
//!
//! **Start here.** [`hash_98_e6_b2_b6_36644_dac`] - the polyline builder shows the full
//! follower layout in one function. For the wave-11 additions, start at
//! [`d_course_select_guide_ctor`], which builds every cursor slot that the later state
//! writers address by constant offset.
//!
//! **Glossary.** A "node" is an element of the game's route/collection
//! container; its concrete type is not recovered. `+0x3C` is a relative offset
//! from an element to its node payload (0 = absent). See `docs/GLOSSARY.md`.

use crate::game::layouts::{PathVertex};
use crate::game::layouts::{RtexLine, Unk8000EFC0};
pub(crate) use crate::platform;
pub(crate) use crate::platform::{call1, call2, call3, call4, call5, call6};
pub(crate) use crate::render::geometry::vec2_differs_from;

// ---------------------------------------------------------------------------
// Cross-lane callees (opaque here).
//
// Each constant is the *entry* address of a function owned by another lane.
// They are declared so a reader can see which external effects a translation
// has without leaving this file.
// ---------------------------------------------------------------------------

/// Returns a collection handle for a context object (argument varies by call
/// site: see [`d3d_reset_tev_color_all`] and [`d3d_get_tev_k_color`]).
///
/// Ghidra: 80168400 FUN_80168400.c
pub(crate) const FN_80168400: usize = 0x8016_8400;

/// Number of elements in the collection described by a handle (takes
/// `&mut handle`).
///
/// Ghidra: 8023b8c0 FUN_8023b8c0.c
pub(crate) const FN_8023B8C0: usize = 0x8023_B8C0;

/// Element `i` of a collection (takes `&mut handle`, index).
///
/// Ghidra: 8023b860 FUN_8023b860.c
pub(crate) const FN_8023B860: usize = 0x8023_B860;

/// Looks an element up by key in a collection (takes `&mut handle`, key).
///
/// Ghidra: 8023b800 FUN_8023b800.c
pub(crate) const FN_8023B800: usize = 0x8023_B800;

/// Evaluates a path node into the caller's output word.
///
/// Ghidra: 8023d0a0 FUN_8023d0a0.c
pub(crate) const FN_8023D0A0: usize = 0x8023_D0A0;

/// Evaluates a node pointer into a 2-float result (`node, param, out`).
///
/// Ghidra: 8023d300 FUN_8023d300.c
pub(crate) const FN_8023D300: usize = 0x8023_D300;

/// Writes a 2-float result through a node pointer (`node, param, value`).
///
/// Ghidra: 8023d3c0 FUN_8023d3c0.c
pub(crate) const FN_8023D3C0: usize = 0x8023_D3C0;

/// Evaluates a node into four bytes (`node, param, byte_out`).
///
/// Ghidra: 8023d460 FUN_8023d460.c
pub(crate) const FN_8023D460: usize = 0x8023_D460;

/// Writes a 2-float result through a node pointer (variant of
/// [`FN_8023D3C0`] used by `0x8000D3B0`).
///
/// Ghidra: 8023d520 FUN_8023d520.c
pub(crate) const FN_8023D520: usize = 0x8023_D520;

/// Releases/finishes a node handle (`&mut handle`, 0).
///
/// Ghidra: 8023ca80 FUN_8023ca80.c
pub(crate) const FN_8023CA80: usize = 0x8023_CA80;

/// Builds a node iterator over an object at an index: `(scratch, obj, index)`.
///
/// Ghidra: 8025c660 FUN_8025c660.c
pub(crate) const FN_8025C660: usize = 0x8025_C660;

/// Returns the element at `index` from an iterator built by
/// [`FN_8025C660`], storing a handle into the caller's word.
///
/// Ghidra: 8025c4c0 FUN_8025c4c0.c
pub(crate) const FN_8025C4C0: usize = 0x8025_C4C0;

/// Returns the element at `index` from a node iterator (used with
/// [`FN_8023D3C0`]/[`FN_8023D520`]).
///
/// Ghidra: 8025c560 FUN_8025c560.c
pub(crate) const FN_8025C560: usize = 0x8025_C560;

/// Sets a signed selector on an iterator built by [`FN_8025C960`].
///
/// Ghidra: 8025c8e0 FUN_8025c8e0.c
pub(crate) const FN_8025C8E0: usize = 0x8025_C8E0;

/// Builds an iterator for another node flavour: `(scratch, obj, param)`.
///
/// Ghidra: 8025c960 FUN_8025c960.c
pub(crate) const FN_8025C960: usize = 0x8025_C960;

/// Actor/scene base initialiser (`this, param, 0`) returning 1 on success.
/// `0x80007510` is a 4-byte tail thunk to this address.
///
/// Ghidra: 80164fd0 FUN_80164fd0.c ; thunk at 80007510_thunk_FUN_80164fd0.c
pub(crate) const FN_80164FD0: usize = 0x8016_4FD0;

/// Applies two model/instance flags: `(this, a, b)`.
///
/// Ghidra: 8016a2a0 FUN_8016a2a0.c
pub(crate) const FN_8016A2A0: usize = 0x8016_A2A0;

/// Sets one model/instance flag: `(this, flag, value)`.
///
/// Ghidra: 8016a0f0 FUN_8016a0f0.c
pub(crate) const FN_8016A0F0: usize = 0x8016_A0F0;

/// Configures a sub-object built by [`FN_80164FD0`]:
/// `(sub, &vec2, a, b, c, d)`.
///
/// Ghidra: 802c7c70 FUN_802c7c70.c
pub(crate) const FN_802C7C70: usize = 0x802C_7C70;

/// Supplies a path/route to the follower sub-object at `+8`:
/// `(sub, path)`.
///
/// Ghidra: 802c7b70 FUN_802c7b70.c
pub(crate) const FN_802C7B70: usize = 0x802C_7B70;

/// Prepares the 0x20-byte sub-object at `obj+8`:
/// `(obj+8, source, 0x20)`.
///
/// Ghidra: 8016a690 FUN_8016a690.c
pub(crate) const FN_8016A690: usize = 0x8016_A690;

/// Constructs the shared course-select base embedded at `+8` of every cursor
/// object. Called once from [`d_course_select_guide_ctor`].
///
/// Ghidra: 800c8950 FUN_800c8950.c
pub(crate) const FN_800C8950: usize = 0x800C_8950;

/// Installs one cursor slot object:
/// `(slot+0x18, slot+4, slot+8, descriptor)`.
///
/// Ghidra: 8015fc90 FUN_8015fc90.c
pub(crate) const FN_8015FC90: usize = 0x8015_FC90;

/// CodeWarrior `operator delete`-shaped release; the pointer is in `r3`, and
/// the callee zeroes `r4` itself before tail-calling the allocator.
///
/// Ghidra: 802b9280 FUN_802b9280.c (20 bytes; `addi r4,r0,0; b 802b8f70`)
pub(crate) const FN_802B9280: usize = 0x802B_9280;

/// Partial destructor called as `(object, 0)` by the deleting destructors.
///
/// Ghidra: 8015f9f0 FUN_8015f9f0.c
pub(crate) const FN_8015F9F0: usize = 0x8015_F9F0;

/// Bool-returning course-select query; `0x800B54B0` is a 4-byte tail thunk to
/// this address and the callee ignores `r3`.
///
/// Ghidra: 801dd1d0 FUN_801dd1d0.c ; thunk at 800b54b0_FUN_800b54b0.c
pub(crate) const FN_801DD1D0: usize = 0x801D_D1D0;

/// Hides one cursor element: `(base+8, index)`.
///
/// Ghidra: 800c9490 FUN_800c9490.c
pub(crate) const FN_800C9490: usize = 0x800C_9490;

/// Tests one cursor element: `(base+8, index) -> non-zero when present`.
///
/// Ghidra: 800c9610 FUN_800c9610.c
pub(crate) const FN_800C9610: usize = 0x800C_9610;

/// Sets one cursor element's state: `(base+8, index, value)`.
///
/// Ghidra: 800c92f0 FUN_800c92f0.c
pub(crate) const FN_800C92F0: usize = 0x800C_92F0;

/// Shows one cursor element: `(base+8, index)`.
///
/// Ghidra: 800c9380 FUN_800c9380.c
pub(crate) const FN_800C9380: usize = 0x800C_9380;

/// Starts one cursor animation: `(pane, stamp, 4, action, 0)`.
///
/// Ghidra: 800c9a60 FUN_800c9a60.c
pub(crate) const FN_800C9A60: usize = 0x800C_9A60;

/// Returns the course-select frame stamp from `[0x80369CB4]`. The function
/// ignores `r3`, so the local helper [`call0_r`] is used.
///
/// Ghidra: 800cdc60 FUN_800cdc60.c
pub(crate) const FN_800CDC60: usize = 0x800C_DC60;

/// `r13-0x5200`: pointer to the course-select player/controller record. The
/// record's inner pointer at `[+0]` has a `u16` count at `+6`.
pub(crate) const G_CURSOR_PLAYERS: usize = 0x8042_A480;

/// `r13-0x5A84`: singleton cursor object written by [`d_course_select_guide_ctor`].
pub(crate) const G_CURSOR_OBJECT: usize = 0x8042_9BFC;

/// `r13-0x5730`: course manager; its `[+4][+8]` slot is the selected course
/// id compared by [`d_course_select_guide_controller_connect_check`].
pub(crate) const G_COURSE_MANAGER: usize = 0x8042_9F50;

/// `r13-0x5704`: course state object whose byte `+0x3D9` mirrors whether the
/// selected course id is non-zero.
pub(crate) const G_COURSE_STATE: usize = 0x8042_9F7C;

/// Vtable installed at `+0` of the cursor object by [`d_course_select_guide_ctor`].
pub(crate) const VTABLE_CURSOR: u32 = 0x802F_EA28;

/// Final first word of each embedded cursor slot object (`0x802FEA38`).
pub(crate) const VTABLE_CURSOR_ALT: u32 = 0x802F_EA38;

/// First word of each embedded cursor slot object (`0x802FEA68`).
pub(crate) const VTABLE_CURSOR_SLOT_A: u32 = 0x802F_EA68;

/// Second word of each embedded cursor slot object (`0x802FEAF8`).
pub(crate) const VTABLE_CURSOR_SLOT_B: u32 = 0x802F_EAF8;

/// Third word of each embedded cursor slot object (`0x802FEA98`).
pub(crate) const VTABLE_CURSOR_SLOT_C: u32 = 0x802F_EA98;

/// Fourth word of each embedded cursor slot object (`0x802FEAB0`).
pub(crate) const VTABLE_CURSOR_SLOT_D: u32 = 0x802F_EAB0;

/// Slot bases inside the cursor object, as built by [`d_course_select_guide_ctor`]. Eight
/// slots of 0x24 bytes each; the last ends at `+0x368`.
pub(crate) const CURSOR_SLOT_BASES: [usize; 8] = [
    0x1A0, 0x1DC, 0x218, 0x254, 0x290, 0x2CC, 0x308, 0x344,
];

/// Runtime-filled descriptors passed to the slot installer `0x8015FC90`, one
/// per slot in [`CURSOR_SLOT_BASES`] order.
///
/// `// unknown:` all eight are zero in the shipped image and are filled by the
/// course-select scene; the concrete object type is not recovered.
pub(crate) const CURSOR_SLOT_DESCRIPTORS: [u32; 8] = [
    0x8035_16B8,
    0x8035_17B8,
    0x8035_18B8,
    0x8035_19B8,
    0x8035_1AB8,
    0x8035_1BB8,
    0x8035_1CB8,
    0x8035_1DB8,
];

/// Runtime cursor state words passed to the slot virtual method at `+0x18`.
///
/// `// unknown:` zero in the shipped image; they select visible/hidden or
/// normal/alternate animation state and are named by address only.
pub(crate) const CURSOR_DESC_803516B8: u32 = 0x8035_16B8;
pub(crate) const CURSOR_DESC_803516F8: u32 = 0x8035_16F8;
pub(crate) const CURSOR_DESC_80351738: u32 = 0x8035_1738;
pub(crate) const CURSOR_DESC_80351778: u32 = 0x8035_1778;
pub(crate) const CURSOR_DESC_803517B8: u32 = 0x8035_17B8;
pub(crate) const CURSOR_DESC_803517F8: u32 = 0x8035_17F8;
pub(crate) const CURSOR_DESC_80351838: u32 = 0x8035_1838;
pub(crate) const CURSOR_DESC_80351878: u32 = 0x8035_1878;
pub(crate) const CURSOR_DESC_803518F8: u32 = 0x8035_18F8;

/// `r2-0x7F2C`: `0.0f`, the initial value of the four cursor transform
/// fields written by [`d_course_select_guide_scissor_mask_set`].
pub(crate) const F32_ZERO_8042B154: usize = 0x8042_B154;

/// `r2-0x7F28`: `0.5f`, the scale applied to the player-count term.
pub(crate) const F32_HALF_8042B158: usize = 0x8042_B158;

/// `r2-0x7F24`: `330.0f`, the x-axis origin used by [`d_course_select_guide_scissor_mask_set`].
pub(crate) const F32_330_8042B15C: usize = 0x8042_B15C;

/// `r2-0x7F20`: `640.0f`, the y-axis extent used by [`d_course_select_guide_scissor_mask_set`].
pub(crate) const F32_640_8042B160: usize = 0x8042_B160;

/// `r2-0x7F9C`: zero word copied into the two follower transform slots by
/// [`d3d_rtex_kinoko_kuki_create`].
pub(crate) const U32_ZERO_8042B0E4: usize = 0x8042_B0E4;

/// `r2-0x7F98`: `8.0f`, the default follower speed passed to
/// [`d3d_rtex_line_create`] by [`d3d_rtex_kinoko_kuki_create`].
pub(crate) const F32_SPEED_8042B0E8: usize = 0x8042_B0E8;

/// `r2-0x7F10`: four player-presence bits, `{1, 2, 4, 8}`. Indexed by the
/// signed player number in [`d_course_select_guide_is_arrow_disp_request`].
pub(crate) const PLAYER_BIT_TABLE_8042B170: usize = 0x8042_B170;

/// `r2-0x7F80` - zero, the starting value of the rail-length sum.
pub(crate) const ZERO_F32_C: usize = 0x8042_B100;

/// Virtual "is this object of the type described by ..." test. The original
/// loads the vtable word at `[obj]`, takes slot `+0x08`, and calls it with
/// `(obj, &descriptor)`; the result is `!= 0` when the cast succeeds.
pub(crate) const VSLOT_IS_INSTANCE_OF: usize = 0x08;

/// Type descriptor word passed to [`VSLOT_IS_INSTANCE_OF`] by the path-node
/// accessors in this range. Ghidra: `&DAT_802f8ff0`.
pub(crate) const TYPE_DESCRIPTOR_802F8FF0: u32 = 0x802F_8FF0;

// ---------------------------------------------------------------------------
// Local helpers.
// ---------------------------------------------------------------------------

/// Reads a big-endian `f32` word without changing its bit pattern.
#[inline]
pub(crate) unsafe fn read_f32(addr: usize) -> f32 {
    f32::from_bits(platform::read_u32(addr))
}

/// Writes a big-endian `f32` word without changing its bit pattern.
#[inline]
pub(crate) unsafe fn write_f32(addr: usize, value: f32) {
    platform::write_u32(addr, value.to_bits());
}

/// A 64-byte, 8-byte-aligned scratch block. The original functions build
/// callee-owned iterators/temporaries on the stack (52-64 bytes); the layout
/// inside is private to those callees, so only the size and alignment matter.
///
/// The block is a [`platform::GuestLocal`], so with `guest-memory` the
/// callees get a guest address (a host one would point nowhere they can see).
pub(crate) struct Scratch64(crate::platform::GuestLocal<[u8; 64]>);

impl Scratch64 {
    /// Reserves the zeroed guest scratch buffer.
    #[inline]
    pub(crate) fn new() -> Self {
        Self(crate::platform::GuestLocal::new([0u8; 64]))
    }

    /// Address of the block, as passed in `r3`/`r4`.
    #[inline]
    pub(crate) fn addr(&mut self) -> u32 {
        self.0.as_mut_ptr() as u32
    }
}

/// Runs the "dynamic cast" idiom shared by the path-node accessors in this
/// range: load `[obj]` (vtable), load slot `+0x08`, call it with
/// `(obj, &type_descriptor)`, and return the raw result.
///
/// # Safety
/// `obj` must point at an object whose first word is a readable vtable with at
/// least three entries.
pub(crate) unsafe fn is_instance_of(obj: u32, type_descriptor: u32) -> u32 {
    let vtable = platform::read_u32(obj as usize);
    let slot = platform::read_u32(vtable as usize + VSLOT_IS_INSTANCE_OF);
    let mut descriptor = crate::platform::GuestLocal::new( type_descriptor);
    platform::call2(slot as usize, obj, (descriptor.as_mut_ptr() as *mut u32) as u32)
}

/// Calls a function with no declared arguments and keeps the word it returns
/// in `r3`. [`platform::call0`] intentionally discards the result; the
/// course-select helpers here need it.
///
/// # Safety
/// `addr` must point to a function with this ABI.
#[inline]
pub(crate) unsafe fn call0_r(addr: usize) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn() -> u32);
    f()
}

/// Calls virtual slot `slot` of `obj` with only the receiver in `r3`.
///
/// The original loads `[obj]`, then `[vtable+slot]`, then branches through
/// `ctr` while leaving `r3 = obj`; this helper models exactly that.
///
/// # Safety
/// `obj` must point at a readable vtable whose `slot` entry is a valid
/// function.
pub(crate) unsafe fn vslot_call0(obj: u32, slot: usize) -> u32 {
    let vtable = platform::read_u32(obj as usize);
    let entry = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    call1(entry as usize, obj)
}

/// Calls virtual slot `slot` of `obj` with `(obj, arg)` in `r3`/`r4`.
///
/// # Safety
/// `obj` must point at a readable vtable whose `slot` entry is a valid
/// function accepting `(obj, arg)`.
pub(crate) unsafe fn vslot_call2(obj: u32, slot: usize, arg: u32) -> u32 {
    let vtable = platform::read_u32(obj as usize);
    let entry = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    call2(entry as usize, obj, arg)
}

// ===========================================================================
// 2. Rail / follower initialisation
//
// The objects below reserve 0xC30..0xD30 bytes for the follower state and
// store a polyline of 12-byte points at +0x3C..+0xC30 (255 points max, the
// count at +0xC34 is "points * 2 + 2").
// ===========================================================================

/// Builds the follower polyline from a point array, dropping near-duplicates.
///
/// The object keeps:
/// * `+0x30/+0x34` - first point `x`/`y` (the "spawn" anchor),
/// * `+0x38` - first point's `u16` third field,
/// * `+0x3C..+0xC30` - up to 255 points of `{f32 x, f32 y, u16 z, u16 pad}`,
/// * `+0xC34` - encoded point count (`2 * points + 2`), 0 when no point was
///   appended.
///
/// The walk copies `first` into the anchor fields, then appends every following
/// point that [`vec2_differs_from`] considers distinct from the previous
/// accepted one (tolerance `0.1` at `0x8042B0F0`). Appending stops early when
/// the 255-point buffer is full.
///
/// # Original
/// - Ghidra: `FUN_8000DF60` at `0x8000DF60` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000df60_FUN_8000df60.c`
///
/// # Arguments
/// * `this` - follower object.
/// * `first` - first point of the source array.
/// * `end` - one-past-the-last point (exclusive bound, as in the original
///   `cmpw r30,r26; blt`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the anchor (3 words) and up to 255 * 12 bytes; calls
/// [`vec2_differs_from`].
///
/// # Safety
/// `first..end` must be a readable array of 12-byte points; `this` must be
/// valid up to `+0xC36`.
///
/// # Confidence
/// high - the assembly loop (`0x8000DF74..0x8000E024`) was checked
/// statement by statement; Ghidra's `undefined8` return from `0x802DCD6C` was
/// a prologue-save artefact, not a real call.
pub unsafe fn hash_98_e6_b2_b6_36644_dac(this: usize, first: usize, end: usize) {
    let first_view = PathVertex::at(first);
    let line = RtexLine::at(this);
    // observed 0x8000DF78: `sth r0,0xC34(r3)` - clear the encoded count.
    line.set_point_count_enc(0);

    // observed 0x8000DF84..0x8000DFAC: copy the anchor point.
    line.set_anchor_x(first_view.x());
    line.set_anchor_y(first_view.y());
    line.set_anchor_z(first_view.z());

    let mut out = line.points_addr() as usize;
    let buffer_end = out + 255 * 12;
    let mut count: i32 = 0;
    let mut accepted = first;
    let mut cursor = first + 12;

    while cursor < end {
        if call2(0x8000_D8A0, accepted as u32, cursor as u32) != 0 {
            write_f32(out, PathVertex::at(cursor).x());
            write_f32(out + 4, PathVertex::at(cursor).y());
            platform::write_u16(out + 8, PathVertex::at(cursor).z());
            accepted = cursor;
            count += 2;
            out += 12;
            // observed 0x8000DFE8..0x8000DFF0: stop when the buffer is full.
            if out == buffer_end {
                break;
            }
        }
        cursor += 12;
    }

    // observed 0x8000E000..0x8000E00C: `if (count != 0) *(+0xC34) = count+2`.
    if count != 0 {
        line.set_point_count_enc((count + 2) as u16);
    }
}

// ===========================================================================
// 3. Record writers and node-collection helper
//
// These three functions do not form one subsystem, but they are the remaining
// clean bodies of the path/route band. `d3d_set_res_tev_color_all` is byte-for-byte the same
// node-writer shape as `d3d_reset_tev_color_all` above, so it belongs with the path family
// even though its address falls in the neighbouring actor band.
// ===========================================================================

/// Initialises a 0x20-byte route/node record: two seed bytes, two seed
/// halfwords, then zeroes and a constant `0x20` terminator.
///
/// The recovered layout is exactly 32 bytes:
///
/// | offset | width | value |
/// |---|---|---|
/// | `+0x00` | byte | `b0` |
/// | `+0x01` | byte | `b1` |
/// | `+0x02` | halfword | `h2` |
/// | `+0x04` | halfword | `h4` |
/// | `+0x06` | halfword | `0` |
/// | `+0x08` | byte | `0` |
/// | `+0x09` | byte | `0` |
/// | `+0x0A` | halfword | `0` |
/// | `+0x0C` | word | `0` |
/// | `+0x10..+0x19` | ten bytes | `0` |
/// | `+0x1A` | halfword | `0` |
/// | `+0x1C` | word | `0x20` |
///
/// # Original
/// - Ghidra: `FUN_8000EFC0` at `0x8000EFC0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000efc0_FUN_8000efc0.c`
///
/// # Arguments
/// * `record` - writable 0x20-byte record.
/// * `b0`, `b1` - first two seed bytes (role `// unknown:`).
/// * `h2`, `h4` - seed halfwords (role `// unknown:`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// 17 stores covering all 32 bytes; no calls.
///
/// # Safety
/// `record` must be writable for 0x20 bytes.
///
/// # Confidence
/// high - the body is a straight-line sequence of stores; only the four seed
/// field roles are unknown.
pub unsafe fn hash_450_d9645_d859_bd6_d(record: usize, b0: u8, b1: u8, h2: u16, h4: u16) {
    let rec = Unk8000EFC0::at(record);
    rec.set_unk_00(b0);
    rec.set_unk_01(b1);
    rec.set_unk_02(h2);
    rec.set_unk_04(h4);
    rec.set_unk_06(0);
    rec.set_unk_08(0);
    rec.set_unk_09(0);
    rec.set_unk_0a(0);
    rec.set_unk_0c(0);
    // observed: ten individual byte stores at +0x10..+0x19.
    for i in 0..10 {
        platform::write_u8(rec.unk_10_addr() as usize + i, 0);
    }
    rec.set_unk_1a(0);
    rec.set_unk_1c(0x20);
}

/// Deleting destructor that first releases the sub-object at `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80010070` at `0x80010070` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010070_FUN_80010070.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` when both pointers are non-null, then
/// `0x802B9280(this)` when `release > 0`.
///
/// # Safety
/// `this+0x18` must be a valid object for `0x8015F9F0`; the owner must be
/// freeable when `release > 0`.
///
/// # Confidence
/// high - the `addic. r3,r3,24` guard and the two calls are exact.
pub unsafe fn s_state_mgr_destroy(this: usize, release: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            call2(FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if release > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Deleting destructor that first releases the sub-object at `+0x18`.
///
/// The original tests `this` twice (`0x800100F0` and `0x800100F4`); the second
/// test can never fail once the first passed, so it has no observable effect.
///
/// # Original
/// - Ghidra: `FUN_800100D0` at `0x800100D0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800100d0_FUN_800100d0.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` when both pointers are non-null, then
/// `0x802B9280(this)` when `release > 0`.
///
/// # Safety
/// Same contract as [`s_state_mgr_destroy`].
///
/// # Confidence
/// high - the duplicate guard is the only difference from [`s_state_mgr_destroy`].
pub unsafe fn s_f_state_mgr_destroy(this: usize, release: i32) -> usize {
    if this != 0 {
        if this != 0 {
            if this + 0x18 != 0 {
                call2(FN_8015F9F0, (this + 0x18) as u32, 0);
            }
        }
        if release > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

// ===========================================================================
// Wave 276 lane E (`_E276`) - gap batch 6, two deleting destructors
// ===========================================================================
//
// Two untabled gap bodies from the wave-266 candidate set, re-verified against
// `work/dol/main.elf` with the current documented extents. Selection:
// `work/wave276/e_pick.mjs`; ELF re-walk and disassembly: `e_verify.mjs` and
// `e_verify_stdout.txt`. Both are byte-identical to the already-translated
// deleting destructors in this module and sit directly before one of them.

// ---------------------------------------------------------------------------
// 0x8000FE50 - deleting destructor, copy before 0x8000FE90
// ---------------------------------------------------------------------------

/// Deleting destructor: frees the object when the signed flag is positive and
/// returns the pointer unchanged.
///
/// Byte-identical to [`s_state_id_chk_if_dtor`], which starts at `0x8000FE90` immediately
/// after this body. It is the third emitted copy of the same C++ deleting
/// destructor in this band.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8000FE50`.
/// - Extent: `0x8000FE50..0x8000FE90` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x8000FE8C`; one zero word precedes it at `0x8000FE4C` and
///   the next body (`s_state_id_chk_if_dtor`) starts at `0x8000FE90`.
/// - Reach: no `b` or `bl` targets it; the isolated word `0x802FEAD0` (first
///   word of a `{code, 0, 0}` descriptor) names it.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpi cr0,0,r3,0`;
///   `stw r0,0x14(r1)`; `stw r31,0x0C(r1)`; `mr r31,r3`;
///   `bc 12,2,+0x10` (beq to the return); `cmpi cr0,0,r4,0`;
///   `bc 4,1,+0x08` (branch when `release <= 0`); `bl 0x802B9280`;
///   `mr r3,r31`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: object pointer; may be null.
/// - `release`: signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// A non-null `this` with a positive `release` must be a heap object that
/// `0x802B9280` can free.
///
/// # Confidence
/// high - the two guards, the free and the return are exact and match
/// [`s_state_id_chk_if_dtor`] word for word.
pub unsafe fn free_when_flagged_8000fe50(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8000FF70 - deleting destructor, copy before 0x8000FFB0
// ---------------------------------------------------------------------------

/// Deleting destructor; another emitted copy of `0x8000FE90`.
///
/// Same contract as [`free_when_flagged_8000fe50`], placed directly before [`s_state_if_dtor`]
/// (which starts at `0x8000FFB0`). The descriptor table at `0x802FEB20` holds
/// `0x8000FF70` at its first word and `0x8000FFB0` at `+0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x8000FF70`.
/// - Extent: `0x8000FF70..0x8000FFB0` (64 bytes, 15 instructions), ending at
///   the `blr` at `0x8000FFAC`; two zero words precede it at
///   `0x8000FF68..0x8000FF70` and the next body starts at `0x8000FFB0`.
/// - Reach: no `b` or `bl` targets it; the isolated word `0x802FEB20` (first
///   word of a `{code, 0, 0}` descriptor) names it.
/// - Observed: the same sequence as [`free_when_flagged_8000fe50`], with `bl 0x802B9280`
///   guarded by `this != 0` (`bc 12,2`) and `release > 0` (`bc 4,1`).
///
/// # Arguments
/// - `this`: object pointer; may be null.
/// - `release`: signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// Same contract as [`free_when_flagged_8000fe50`].
///
/// # Confidence
/// high - byte-identical to [`free_when_flagged_8000fe50`].
pub unsafe fn free_when_flagged_8000ff70(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::actors::base::state::*;
#[allow(unused_imports)]
pub use crate::framework::d3d::*;
#[allow(unused_imports)]
pub use crate::framework::nw4r::*;
#[allow(unused_imports)]
pub use crate::scenes::scn_group_share_proc::*;
#[allow(unused_imports)]
pub use crate::world_map::course_select_guide::*;
