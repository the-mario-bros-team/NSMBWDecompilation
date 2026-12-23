//! `dBg_ctr_c`: a moving collision body that actors can stand on or bump into.
//!
//! An actor that others can collide with (a lift, a block, a platform) owns
//! one `dBg_ctr_c` ("body" below). [`d_bg_ctr_set_rect`] (`set`) fills it from the
//! owner, [`d_bg_ctr_entry`] (`entry`) puts it in the global list, and
//! [`d_bg_ctr_calc`] (`calc`) recomputes its corners every frame and calls
//! [`bg_scene_follow_layers`] (`revisePos`) to move whatever rides on it.
//!
//! Start here: [`d_bg_ctr_calc`]. Fields are [`DBgCtr`]
//! (`layouts/stage/dBg_ctr_c.json`).
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); shared constants are still
//! there. The function names keep their old `bg_scene_*` / `fn_*` spellings
//! because the checker adapters call them by path; the official names are in
//! `docs/rust-plan/renames/stage.tsv`.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor, DBgCtr, MVec2, MVec3, SBgSetInfo};
use crate::game::stage::*;

/// Offset of `dBaseActor_c::mAngle.z`, the angle a body follows by default.
const ACTOR_ANGLE_Z: u32 = 0x104;
/// Offset of the next-rider link inside `dBc_c`.
/// Entries in each of the two rider-pointer arrays.
const RIDER_SLOTS: usize = 4;

/// Default `upperRevCheck` / `underRevCheck` / `sideRevCheck` callbacks.
const DEFAULT_UPPER_REV_CHECK: u32 = 0x8008_0DC0;
const DEFAULT_UNDER_REV_CHECK: u32 = 0x8008_0DE0;
const DEFAULT_SIDE_REV_CHECK: u32 = 0x8008_0E00;

/// `flags` bit: the body moves its riders when its offsets change.
const FLAG_CARRIES_RIDERS: u32 = 0x1;
/// `flags` bits that answer a revision check without asking the callback.
const FLAG_UPPER_REV_ALWAYS: u32 = 0x0008_0000;
const FLAG_UNDER_REV_ALWAYS: u32 = 0x0010_0000;
const FLAG_SIDE_REV_ALWAYS: u32 = 0x0020_0000;

/// `shape` value whose centre is the offsets added to the owner, unrotated.
const SHAPE_UNROTATED: i32 = 1;

/// Address of entry `index` of the pointer array at `offset` inside a body.
fn rider_slot(body: DBgCtr, offset: usize, index: usize) -> usize {
    body.addr as usize + offset + index * 4
}

/// Moves everything that rides on a body by the body's movement this frame,
/// then clears that movement (`dBg_ctr_c::revisePos`).
///
/// # Original
/// - `0x80080170` (288 bytes), Ghidra `FUN_80080170`
/// - observed: the `+0x6C`-linked list at `+0x0C` and the two four-entry arrays
///   at `+0x18` and `+0x28` are passed to `0x8007FFA0` with kind `0`, `1`, `2`;
///   the zero literal at `r2-0x71F8` is then stored at `+0xB0`/`+0xB4`.
///
/// # Arguments
/// - `scene`: the `dBg_ctr_c`.
///
/// # Side effects
/// Calls `0x8007FFA0` once per rider; writes the two movement floats.
///
/// # Safety
/// `scene` and its owner must be readable and every rider writable.
///
/// # Confidence
/// medium - the arithmetic is observed; `0x8007FFA0` has no official name.
pub unsafe fn bg_scene_follow_layers(scene: usize) {
    let body = DBgCtr::at(scene);
    let owner = DBaseActor::at(body.owner() as usize);
    // observed 0x80080190..0x800801CC: positions are `lfs` singles, not integers.
    let last = body.last_owner_pos();
    let last_x = last.x();
    let last_y = last.y();
    let last_z = last.z();
    let move_x = body.move_x();
    let move_y = body.move_y();
    let mut delta = crate::platform::GuestLocal::new([0f32; 3]);
    delta[0] = (owner.pos().x() - last_x) + move_x;
    delta[1] = (owner.pos().y() - last_y) + move_y;
    delta[2] = owner.pos().z() - last_z;

    let revise_rider = |rider: usize, kind: u32| {
        platform::call4(0x8007_FFA0, scene as u32, rider as u32, delta.as_ptr() as u32, kind);
    };
    let mut rider = body.first_rider() as usize;
    while rider != 0 {
        revise_rider(rider, 0);
        rider = DBgCtr::at(rider).next_rider() as usize;
    }
    for index in 0..RIDER_SLOTS {
        let rider = read_u32(rider_slot(body, DBgCtr::OFFSET_NET_PLAYERS, index)) as usize;
        if rider != 0 {
            revise_rider(rider, 1);
        }
    }
    for index in 0..RIDER_SLOTS {
        let rider = read_u32(rider_slot(body, DBgCtr::OFFSET_WALL_SLIDE_PLAYERS, index)) as usize;
        if rider != 0 {
            revise_rider(rider, 2);
        }
    }
    // observed: the source is the 0.0f small-data float read as a word.
    let zero = read_u32(F_ZERO_WAVE18);
    crate::game::layouts::RecBgSceneFollowLayersScene::at(scene as usize).set_move_x( zero);
    crate::game::layouts::RecBgSceneFollowLayersScene::at(scene as usize).set_move_y( zero);
}

/// Stores `handle` in the four-entry array at `offset` unless it is already
/// there; returns `0` only when the array is full of other values.
unsafe fn add_rider(body: DBgCtr, offset: usize, handle: u32) -> u32 {
    for index in 0..RIDER_SLOTS {
        if read_u32(rider_slot(body, offset, index)) == handle {
            return 1;
        }
    }
    for index in 0..RIDER_SLOTS {
        let slot = rider_slot(body, offset, index);
        if read_u32(slot) == 0 {
            write_u32(slot, handle);
            return 1;
        }
    }
    0
}

/// Registers a network player's `dBc_c` as standing on the body
/// (`dBg_ctr_c::setLinkNetPlayer`).
///
/// # Original
/// - `0x800803F0` (156 bytes), Ghidra `FUN_800803f0`
/// - observed: four unrolled equality tests at `+0x18..+0x24`, then a scan that
///   stores at the first zero slot.
///
/// # Arguments
/// - `scene`: the `dBg_ctr_c`.
/// - `handle`: the player's `dBc_c`.
///
/// # Returns
/// `1` when already present or stored, `0` when all four slots are taken.
///
/// # Safety
/// `scene..scene+0x28` must be readable and writable.
///
/// # Confidence
/// high - the two loops and every comparison are explicit.
pub unsafe fn bg_scene_layer_add_a(scene: usize, handle: u32) -> u32 {
    add_rider(DBgCtr::at(scene), DBgCtr::OFFSET_NET_PLAYERS, handle)
}

/// Registers a player's `dBc_c` as wall sliding on the body
/// (`dBg_ctr_c::setLinkWallSlidPlayer`).
///
/// # Original
/// - `0x80080530` (156 bytes), Ghidra `FUN_80080530`
/// - observed: identical to `0x800803F0` with the array at `+0x28`.
///
/// # Arguments
/// - `scene`: the `dBg_ctr_c`.
/// - `handle`: the player's `dBc_c`.
///
/// # Returns
/// `1` when already present or stored, `0` when all four slots are taken.
///
/// # Safety
/// `scene..scene+0x38` must be readable and writable.
///
/// # Confidence
/// high - a literal copy of the `+0x18` variant.
pub unsafe fn bg_scene_layer_add_b(scene: usize, handle: u32) -> u32 {
    add_rider(DBgCtr::at(scene), DBgCtr::OFFSET_WALL_SLIDE_PLAYERS, handle)
}

/// Forgets every rider and the last frame's state (`dBg_ctr_c::update`).
///
/// # Original
/// - `0x800805D0` (88 bytes), Ghidra `FUN_800805d0`
/// - observed: the eleven words `+0x0C..+0x34` are zeroed in this order,
///   `+0xD8 &= 1`, then `+0x3C` is cleared if set, otherwise `+0xC4`.
///
/// # Arguments
/// - `scene`: the `dBg_ctr_c`.
///
/// # Safety
/// `scene..scene+0xDC` must be readable and writable.
///
/// # Confidence
/// high - every store and the branch are visible.
pub unsafe fn bg_scene_layer_clear(scene: usize) {
    let body = DBgCtr::at(scene);
    body.set_first_rider(0);
    body.set_unk_10(0);
    body.set_unk_14(0);
    // observed: the two arrays are cleared interleaved, one pair per index.
    write_u32(rider_slot(body, DBgCtr::OFFSET_NET_PLAYERS, 0), 0);
    write_u32(rider_slot(body, DBgCtr::OFFSET_WALL_SLIDE_PLAYERS, 0), 0);
    for index in 1..RIDER_SLOTS {
        write_u32(rider_slot(body, DBgCtr::OFFSET_NET_PLAYERS, index), 0);
        write_u32(rider_slot(body, DBgCtr::OFFSET_WALL_SLIDE_PLAYERS, index), 0);
    }
    body.set_rev_state(body.rev_state() & 1);
    if body.calculated() != 0 {
        body.set_calculated(0);
        return;
    }
    body.set_rider_angle_delta(0);
}

/// Runs a revision check: `1` if `always_flag` is set, else the callback at
/// `offset` applied to the owner, else `0`.
unsafe fn rev_check(body: DBgCtr, always_flag: u32, offset: usize) -> u32 {
    if body.flags() & always_flag != 0 {
        return 1;
    }
    let callback = crate::game::layouts::RecRevCheckAddr::at(body.addr as usize).unk_0(offset) as usize;
    if callback == 0 {
        return 0;
    }
    platform::call1(callback, body.owner())
}

/// May an actor be pushed back out of the body's top
/// (`dBg_ctr_c::upperRevCheck`)?
///
/// # Original
/// - `0x80080D00` (52 bytes), Ghidra `FUN_80080d00`
/// - observed: `if (flags & 0x80000) return 1; if (!fn_4c) return 0;
///   return fn_4c(owner);`
///
/// # Arguments
/// - `this`: the `dBg_ctr_c`.
///
/// # Returns
/// The callback result or `1`/`0` from the two guards.
///
/// # Safety
/// A non-null `+0x4C` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - the guard is explicit; the call is an unrecovered indirect jump.
pub unsafe fn bg_scene_layer_mode_a(this: usize) -> u32 {
    rev_check(DBgCtr::at(this), FLAG_UPPER_REV_ALWAYS, DBgCtr::OFFSET_UPPER_REV_CHECK)
}

/// The same check for the body's bottom (`dBg_ctr_c::underRevCheck`).
///
/// # Original
/// - `0x80080D40` (52 bytes), Ghidra `FUN_80080d40`
/// - observed: flag `0x100000`, callback `+0x50`.
///
/// # Arguments
/// - `this`: the `dBg_ctr_c`.
///
/// # Returns
/// The callback result or `1`/`0` from the two guards.
///
/// # Safety
/// A non-null `+0x50` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - same unrecovered indirect call as the sibling above.
pub unsafe fn bg_scene_layer_mode_b(this: usize) -> u32 {
    rev_check(DBgCtr::at(this), FLAG_UNDER_REV_ALWAYS, DBgCtr::OFFSET_UNDER_REV_CHECK)
}

/// The same check for the body's sides (`dBg_ctr_c::sideRevCheck`).
///
/// # Original
/// - `0x80080D80` (52 bytes), Ghidra `FUN_80080d80`
/// - observed: flag `0x200000`, callback `+0x54`.
///
/// # Arguments
/// - `this`: the `dBg_ctr_c`.
///
/// # Returns
/// The callback result or `1`/`0` from the two guards.
///
/// # Safety
/// A non-null `+0x54` entry must be callable with one integer argument.
///
/// # Confidence
/// medium - same unrecovered indirect call as the two siblings above.
pub unsafe fn bg_scene_layer_mode_c(this: usize) -> u32 {
    rev_check(DBgCtr::at(this), FLAG_SIDE_REV_ALWAYS, DBgCtr::OFFSET_SIDE_REV_CHECK)
}

/// Whether a rider in `flags` state may be revised by the body
/// (`dBg_ctr_c::checkRevisionState`).
///
/// # Original
/// - `0x80081030` (52 bytes), Ghidra `FUN_80081030`
/// - observed: `if (flags & 0xA0000000) return 0; if (flags & 0x40000000)
///   && (this->flags & 0x800) return 0; return 1;`
///
/// # Arguments
/// - `this`: the `dBg_ctr_c`.
/// - `flags`: the rider's state bits.
///
/// # Returns
/// `1` when revision is allowed, `0` otherwise.
///
/// # Safety
/// `this..this+0xD4` must be readable.
///
/// # Confidence
/// high - three tests and three constants.
pub unsafe fn bg_scene_scroll_allowed(this: usize, flags: u32) -> u32 {
    if (flags & 0xa000_0000) != 0 {
        return 0;
    }
    if (flags & 0x4000_0000) != 0 && (DBgCtr::at(this).flags() & 0x800) != 0 {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80080290: rotating a point with the body
// ---------------------------------------------------------------------------

/// Rotates a point about the body's centre by the angle the body turned this
/// frame (`dBg_ctr_c::addDokanMoveDiff`).
///
/// `0x80101AA0` then applies the stage's horizontal wrap to x only.
///
/// # Original
/// - `0x80080290` (348 bytes), Ghidra `FUN_80080290`
/// - observed: `if (this->rider_angle_delta == 0) return;`, the length from
///   `0x802BE470(dx*dx+dy*dy)`, the angle from `0x80237ED0(dy,dx)`, then two
///   cos (`0x80237C40`) and two sin (`0x80237BD0`) calls scaled by
///   `[r2-0x71F0]`.
///
/// # Arguments
/// - `this`: the `dBg_ctr_c`.
/// - `position`: in/out `[x, y]` float pair.
///
/// # Side effects
/// Rewrites both floats of `position`.
///
/// # Safety
/// The body and `position..position+8` must be accessible.
///
/// # Confidence
/// medium - the math is observed, but the calls include dead results and the
/// `s16` conversions come from paired-single GQR forms.
pub unsafe fn stage_circle_wrap(this: usize, position: usize) {
    let m_vec2 = MVec2::at(position);
    let body = DBgCtr::at(this);
    let turned = body.rider_angle_delta() as i16;
    if turned == 0 {
        return;
    }
    let center = body.center();
    let dy = m_vec2.y() - center.y();
    let dx = m_vec2.x() - center.x();
    let radius = call1_f64(0x802B_E470, (dx * dx + dy * dy) as f64);
    let angle = turned.wrapping_add(call2_f64_i16(0x8023_7ED0, dy as f64, dx as f64));
    // observed: `sth` then `psq_l ...,1,3`: GQR3 reads the halfword back
    // unsigned.
    let radians = (read_f32(W23_F_ANGLE_SCALE) as f64 * angle as u16 as f64) as f32 as f64;
    // observed: the original evaluates sin/cos twice; the first pair's results
    // are discarded but the calls remain in the body.
    call1_f64(0x8023_7C40, radians);
    call1_f64(0x8023_7BD0, radians);
    let cos = call1_f64(0x8023_7C40, radians);
    let x = center.x() + (radius * cos) as f32;
    let wrapped_x = call1_f64(CAMERA_X_WRAP, x as f64) as f32;
    m_vec2.set_x(wrapped_x);
    let sin = call1_f64(0x8023_7BD0, radians);
    m_vec2.set_y(center.y() + (radius * sin) as f32);
}

// ---------------------------------------------------------------------------
// 0x8007F7A0
// ---------------------------------------------------------------------------

/// Constructs a body: builds the four-corner array, then clears the links
/// (`dBg_ctr_c::dBg_ctr_c`).
///
/// # Original
/// - `0x8007F7A0` (100 bytes), Ghidra `FUN_8007f7a0`
/// - observed: the array builder `0x802DC9A0` on `+0x60` with four 8-byte
///   elements, then `0x8007F8A0`.
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c` memory.
///
/// # Returns
/// `layer`.
///
/// # Safety
/// `layer..layer+0xE4` must be writable.
///
/// # Confidence
/// high - two calls.
pub unsafe fn d_bg_ctr_construct(layer: usize) -> usize {
    platform::call5(
        W29_ARRAY_BUILD,
        (layer + DBgCtr::OFFSET_CORNER_0) as u32,
        W33_LAYER_ELEMENT_CTOR as u32,
        W33_LAYER_ELEMENT_DTOR as u32,
        8,
        4,
    );
    d_bg_ctr_init(layer);
    layer
}

// ---------------------------------------------------------------------------
// 0x8007F810
// ---------------------------------------------------------------------------

/// Destroys a body: leaves the global list, destroys the corner array, and
/// frees the block if `flag` is positive (`dBg_ctr_c::~dBg_ctr_c`).
///
/// # Original
/// - `0x8007F810` (128 bytes), Ghidra `FUN_8007f810`
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c` or null.
/// - `flag`: positive means delete.
///
/// # Returns
/// `layer`.
///
/// # Safety
/// `layer` must be null or a constructed body.
///
/// # Confidence
/// high - the guards and the three calls are literal.
pub unsafe fn d_bg_ctr_destruct(layer: usize, flag: i32) -> usize {
    if layer != 0 {
        d_bg_ctr_release(layer);
        platform::call4(
            DESTROY_ARRAY,
            (layer + DBgCtr::OFFSET_CORNER_0) as u32,
            W33_LAYER_ELEMENT_DTOR as u32,
            8,
            4,
        );
        if flag > 0 {
            platform::call1(DELETE_ONE, layer as u32);
        }
    }
    layer
}

// ---------------------------------------------------------------------------
// 0x8007F8A0
// ---------------------------------------------------------------------------

/// Clears a body's list links, riders, entry flag, serial and movement
/// (`dBg_ctr_c::init`).
///
/// # Original
/// - `0x8007F8A0` (88 bytes), Ghidra `FUN_8007f8a0`
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// `layer..layer+0xE4` must be writable.
///
/// # Confidence
/// high - stores only.
pub unsafe fn d_bg_ctr_init(layer: usize) {
    let body = DBgCtr::at(layer);
    body.set_next(0);
    body.set_prev(0);
    body.set_first_rider(0);
    body.set_unk_10(0);
    body.set_unk_14(0);
    for index in 0..RIDER_SLOTS {
        write_u32(rider_slot(body, DBgCtr::OFFSET_NET_PLAYERS, index), 0);
        write_u32(rider_slot(body, DBgCtr::OFFSET_WALL_SLIDE_PLAYERS, index), 0);
    }
    body.set_is_entered(0);
    body.set_owner_serial(0xffff_ffff);
    let zero = read_u32(W33_F_ZERO_WORD);
    crate::game::layouts::RecDBgCtrInitLayer::at(layer as usize).set_move_x( zero);
    crate::game::layouts::RecDBgCtrInitLayer::at(layer as usize).set_move_y( zero);
}

// ---------------------------------------------------------------------------
// 0x8007F900
// ---------------------------------------------------------------------------

/// Puts the body at the head of the global collision list once
/// (`dBg_ctr_c::entry`).
///
/// # Original
/// - `0x8007F900` (80 bytes), Ghidra `FUN_8007f900`
/// - observed: head at `r13-0x58A0`, tail at `r13-0x589C`; `+4` points to the
///   next (older) body and `+8` to the previous one.
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The list heads and every listed body must be valid.
///
/// # Confidence
/// high - plain doubly-linked insertion.
pub unsafe fn d_bg_ctr_entry(layer: usize) {
    let body = DBgCtr::at(layer);
    if body.is_entered() != 0 {
        return;
    }
    let old_head = read_u32(W33_G_SCROLL_HEAD) as usize;
    body.set_next(old_head as u32);
    write_u32(W33_G_SCROLL_HEAD, layer as u32);
    if old_head == 0 {
        body.set_prev(read_u32(W33_G_SCROLL_TAIL));
        write_u32(W33_G_SCROLL_TAIL, layer as u32);
    } else {
        let old = DBgCtr::at(old_head);
        body.set_prev(old.prev());
        old.set_prev(layer as u32);
    }
    body.set_is_entered(1);
}

// ---------------------------------------------------------------------------
// 0x8007F950
// ---------------------------------------------------------------------------

/// Takes the body out of the global list and clears it (`dBg_ctr_c::release`).
///
/// # Original
/// - `0x8007F950` (96 bytes), Ghidra `FUN_8007f950`
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The list heads and both neighbours must be valid.
///
/// # Confidence
/// high - plain doubly-linked removal.
pub unsafe fn d_bg_ctr_release(layer: usize) {
    let body = DBgCtr::at(layer);
    if body.is_entered() == 0 {
        return;
    }
    if body.next() == 0 {
        write_u32(W33_G_SCROLL_TAIL, body.prev());
    } else {
        let next = DBgCtr::at(body.next() as usize);
        next.set_prev(body.prev());
    }
    if body.prev() == 0 {
        write_u32(W33_G_SCROLL_HEAD, body.next());
    } else {
        let prev = DBgCtr::at(body.prev() as usize);
        prev.set_next(body.next());
    }
    d_bg_ctr_init(layer);
}

// ---------------------------------------------------------------------------
// 0x8007F9B0
// ---------------------------------------------------------------------------

/// Fills the fields every kind of body shares: owner, callbacks, default
/// revision checks and owner serial (`dBg_ctr_c::set_common`).
///
/// # Original
/// - `0x8007F9B0` (144 bytes), Ghidra `FUN_8007f9b0`
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
/// - `owner`: the `dActor_c` it belongs to.
/// - `a3`, `a4`, `a5`: the three contact callbacks.
/// - `mask`, `group`: the two bytes of `set` (meaning unknown).
///
/// # Side effects
/// Bumps the global owner serial when `owner` differs from the last one.
///
/// # Safety
/// `owner` and `layer` must be live objects.
///
/// # Confidence
/// medium - stores are literal; the callback and byte roles are unproven.
pub unsafe fn d_bg_ctr_set_common(
    layer: usize,
    owner: usize,
    a3: u32,
    a4: u32,
    a5: u32,
    mask: u8,
    group: u8,
) {
    let body = DBgCtr::at(layer);
    let zero = read_u32(W33_F_ZERO_WORD);
    body.set_owner(owner as u32);
    body.set_angle_ptr(owner as u32 + ACTOR_ANGLE_Z);
    body.set_prev_angle(DBaseActor::at(owner).angle().z() as u16);
    crate::game::layouts::RecDBgCtrSetCommonLayer::at(layer as usize).set_move_x( zero);
    crate::game::layouts::RecDBgCtrSetCommonLayer::at(layer as usize).set_move_y( zero);
    body.set_contact_callback_0(a3);
    body.set_contact_callback_1(a4);
    body.set_contact_callback_2(a5);
    body.set_unk_dd(mask);
    body.set_unk_de(group);
    body.set_upper_rev_check(DEFAULT_UPPER_REV_CHECK);
    body.set_under_rev_check(DEFAULT_UNDER_REV_CHECK);
    body.set_side_rev_check(DEFAULT_SIDE_REV_CHECK);
    if read_u32(W33_G_SCROLL_SOURCE) != owner as u32 {
        write_u32(W33_G_SCROLL_SOURCE, owner as u32);
        write_u32(
            W33_G_SCROLL_GENERATION,
            read_u32(W33_G_SCROLL_GENERATION).wrapping_add(1),
        );
    }
    body.set_owner_serial(read_u32(W33_G_SCROLL_GENERATION));
}

// ---------------------------------------------------------------------------
// 0x8007FCE0 .. 0x8007FD60: the four offsets
// ---------------------------------------------------------------------------

/// Sets the first x offset from the owner's centre; if riders are carried, the
/// change becomes this frame's x movement (`dBg_ctr_c::setOfsX1`).
///
/// # Original
/// - `0x8007FCE0` (44 bytes)
///
/// # Arguments
/// - `value`: offset from the owner's origin.
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The body and its owner must be valid.
///
/// # Confidence
/// high - literal float arithmetic.
pub unsafe fn d_bg_ctr_set_ofs_x1(value: f64, layer: usize) {
    let body = DBgCtr::at(layer);
    let owner = DBaseActor::at(body.owner() as usize);
    let previous = body.ofs_x1();
    let current = (value as f32) - owner.center_offset().x();
    body.set_ofs_x1(current);
    if body.flags() & FLAG_CARRIES_RIDERS == 0 {
        return;
    }
    body.set_move_x(current - previous);
}

/// The y twin of [`d_bg_ctr_set_ofs_x1`] (`dBg_ctr_c::setOfsY1`).
///
/// # Original
/// - `0x8007FD10` (44 bytes)
///
/// # Arguments
/// - `value`: offset from the owner's origin.
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The body and its owner must be valid.
///
/// # Confidence
/// high - literal float arithmetic.
pub unsafe fn d_bg_ctr_set_ofs_y1(value: f64, layer: usize) {
    let body = DBgCtr::at(layer);
    let owner = DBaseActor::at(body.owner() as usize);
    let previous = body.ofs_y1();
    let current = (value as f32) - owner.center_offset().y();
    body.set_ofs_y1(current);
    if body.flags() & FLAG_CARRIES_RIDERS == 0 {
        return;
    }
    body.set_move_y(current - previous);
}

/// Sets the second x offset from the owner's centre (`dBg_ctr_c::setOfsX2`).
///
/// # Original
/// - `0x8007FD40` (24 bytes)
///
/// # Arguments
/// - `value`: offset from the owner's origin.
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The body and its owner must be valid.
///
/// # Confidence
/// high - literal float arithmetic.
pub unsafe fn d_bg_ctr_set_ofs_x2(value: f64, layer: usize) {
    let body = DBgCtr::at(layer);
    let owner = DBaseActor::at(body.owner() as usize);
    body.set_ofs_x2((value as f32) - owner.center_offset().x());
}

/// Sets the second y offset from the owner's centre (`dBg_ctr_c::setOfsY2`).
///
/// # Original
/// - `0x8007FD60` (24 bytes)
///
/// # Arguments
/// - `value`: offset from the owner's origin.
/// - `layer`: the `dBg_ctr_c`.
///
/// # Safety
/// The body and its owner must be valid.
///
/// # Confidence
/// high - literal float arithmetic.
pub unsafe fn d_bg_ctr_set_ofs_y2(value: f64, layer: usize) {
    let body = DBgCtr::at(layer);
    let owner = DBaseActor::at(body.owner() as usize);
    body.set_ofs_y2((value as f32) - owner.center_offset().y());
}

// ---------------------------------------------------------------------------
// 0x8007FD80
// ---------------------------------------------------------------------------

/// Makes the body follow another angle halfword (`dBg_ctr_c::setAngleY3`).
///
/// # Original
/// - `0x8007FD80` (24 bytes)
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
/// - `tile`: address of the angle `s16` to follow.
///
/// # Safety
/// `tile` must stay readable while the body uses it.
///
/// # Confidence
/// high - one compare and two stores.
pub unsafe fn d_bg_ctr_set_angle_y3(layer: usize, tile: usize) {
    let body = DBgCtr::at(layer);
    if body.angle_ptr() as usize == tile {
        return;
    }
    body.set_angle_ptr(tile as u32);
    body.set_prev_angle(read_u16(tile));
}

// ---------------------------------------------------------------------------
// 0x8007FDA0
// ---------------------------------------------------------------------------

/// The per-frame update: recomputes the centre and corners from the owner and
/// the followed angle, then moves the riders (`dBg_ctr_c::calc`).
///
/// # Original
/// - `0x8007FDA0` (972 bytes), Ghidra `FUN_8007fda0`
/// - observed: the offsets are rotated by the angle (cos `0x80237C40`, sin
///   `0x80237BD0`, scale `[r2-0x71F0]`) unless `shape == 1`; then
///   `0x80080170` and the owner position copy.
///
/// # Arguments
/// - `layer`: the `dBg_ctr_c`.
///
/// # Side effects
/// Writes the centre, corners, middle, angle deltas and the last owner
/// position; moves the riders.
///
/// # Safety
/// The body, its owner and the followed angle must be valid.
///
/// # Confidence
/// medium - the rotation is observed; the role of `0x80101AA0`, whose result
/// is unused here, is unknown.
pub unsafe fn d_bg_ctr_calc(layer: usize) {
    let body = DBgCtr::at(layer);
    body.set_calculated(1);
    let mut owner_center = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(W33_CAMERA_SUM, owner_center.as_mut_ptr() as u32, body.owner());
    // observed: the original's 0x80101AA0 call has no printed destination; it
    // is still executed, so the call stays and its result is dropped.
    let _ = call1_f64(CAMERA_X_WRAP, owner_center[0] as f64);
    let cx = owner_center[0];
    let cy = owner_center[1];
    let center = body.center();
    center.set_x(cx);
    center.set_y(cy);
    let angle = read_u16(body.angle_ptr() as usize);
    let turned = angle.wrapping_sub(body.prev_angle());
    body.set_angle_delta(turned);
    body.set_rider_angle_delta(turned);
    let mid = body.mid();
    let prev_mid = body.prev_mid();
    write_u32(prev_mid.addr as usize, read_u32(mid.addr as usize));
    crate::game::layouts::RecDBgCtrCalcAddr::at(prev_mid.addr as usize).set_unk_4( crate::game::layouts::RecDBgCtrCalcAddr::at(mid.addr as usize).unk_4());
    if body.shape() == SHAPE_UNROTATED {
        let x = cx + body.ofs_x1();
        let y = cy + body.ofs_y1();
        center.set_x(x);
        center.set_y(y);
        mid.set_x(x);
        mid.set_y(y);
    } else {
        // observed 0x8007FE4C..0x8007FE7C: psq_l via GQR3 loads the angle as
        // an unsigned u16.
        let radians = read_f32(W33_F_TRIG_SCALE) * (angle as f32);
        let cos = call1_f64(W33_TRIG_A, radians as f64) as f32;
        let sin = call1_f64(W33_TRIG_B, radians as f64) as f32;
        let x1 = body.ofs_x1();
        let y1 = body.ofs_y1();
        let x2 = body.ofs_x2();
        let y2 = body.ofs_y2();
        let y1_cos = y1 * cos;
        let x1_sin = x1 * sin;
        let x1_cos = x1 * cos;
        let y1_sin = y1 * sin;
        let y2_cos = y2 * cos;
        let y2_sin = y2 * sin;
        let x2_sin = x2 * sin;
        let x2_cos = x2 * cos;
        let base_x = center.x();
        let base_y = center.y();
        let corner_0_y = base_y + (y1_cos + x1_sin);
        let corner_2_y = base_y + (y2_cos + x2_sin);
        let corner_2_x = base_x + (x2_cos - y2_sin);
        let corner_0_x = base_x + (x1_cos - y1_sin);
        let corner_0 = body.corner_0();
        corner_0.set_x(corner_0_x);
        corner_0.set_y(corner_0_y);
        let corner_1 = body.corner_1();
        corner_1.set_x(base_x + (x1_cos - y2_sin));
        corner_1.set_y(base_y + (y2_cos + x1_sin));
        let corner_2 = body.corner_2();
        corner_2.set_x(corner_2_x);
        corner_2.set_y(corner_2_y);
        let corner_3 = body.corner_3();
        corner_3.set_x(base_x + (x2_cos - y1_sin));
        corner_3.set_y(base_y + (y1_cos + x2_sin));
        let half = read_f32(W33_F_HALF);
        mid.set_x((corner_0_x + corner_2_x) * half);
        mid.set_y((corner_0_y + corner_2_y) * half);
    }
    platform::in_frame(0x8008_0170, || bg_scene_follow_layers(layer));
    let owner = body.owner() as usize;
    let last = body.last_owner_pos().addr as usize;
    let owner_pos = DBaseActor::at(owner).pos().addr as usize;
    crate::game::layouts::RecDBgCtrCalcLast::at(last as usize).set_x( crate::game::layouts::RecDBgCtrCalcOwnerPos::at(owner_pos as usize).x());
    crate::game::layouts::RecDBgCtrCalcLast::at(last as usize).set_y( crate::game::layouts::RecDBgCtrCalcOwnerPos::at(owner_pos as usize).y());
    crate::game::layouts::RecDBgCtrCalcLast::at(last as usize).set_z( crate::game::layouts::RecDBgCtrCalcOwnerPos::at(owner_pos as usize).z());
    body.set_prev_angle(angle);
}

// ---------------------------------------------------------------------------
// 0x8007FAD0
// ---------------------------------------------------------------------------

/// `set` with the two corner offsets given as `mVec2_c`s
/// (`dBg_ctr_c::set(dActor_c*, mVec2_c, mVec2_c, ...)`).
///
/// # Original
/// - `0x8007FAD0` (60 bytes)
///
/// # Arguments
/// - `p1`, `p2`: body and owner.
/// - `p3`, `p4`: addresses of the two corner offsets.
/// - `p5`..`p10`: the callbacks, the two bytes and the scale pointer.
///
/// # Safety
/// Both vectors must be readable.
///
/// # Confidence
/// high - loads four floats and tail-calls `set`.
#[allow(clippy::too_many_arguments)]
pub unsafe fn d_bg_ctr_set_vec2(
    p1: u32,
    p2: u32,
    p3: usize,
    p4: usize,
    p5: u32,
    p6: u32,
    p7: u32,
    p8: u32,
    p9: u8,
    p10: u32,
) {
    w91_call_4f64_8u32(
        W91_CALL_8007FA40,
        MVec2::at(p3).x() as f64,
        MVec2::at(p3).y() as f64,
        MVec2::at(p4).x() as f64,
        MVec2::at(p4).y() as f64,
        p1,
        p2,
        p5,
        p6,
        p7,
        p8,
        p9 as u32,
        p10,
    );
}

// ---------------------------------------------------------------------------
// 0x8007FB10
// ---------------------------------------------------------------------------

/// `set` from an `sBgSetInfo` record (two corners and three callbacks)
/// (`dBg_ctr_c::set(dActor_c*, const sBgSetInfo*, u8, u8, mVec3_c*)`).
///
/// # Original
/// - `0x8007FB10` (104 bytes)
///
/// # Arguments
/// - `p1`, `p2`: body and owner.
/// - `record`: `{ mVec2_c corner1, corner2; callback[3] }`.
/// - `p4`, `p5`, `p6`: the two bytes and the scale pointer.
///
/// # Safety
/// `record..record+0x1C` must be readable.
///
/// # Confidence
/// high - copies the record to the stack and tail-calls `set`.
pub unsafe fn d_bg_ctr_set_info(p1: u32, p2: u32, record: usize, p4: u32, p5: u32, p6: u32) {
    let s_bg_set_info = SBgSetInfo::at(record);
    let first = crate::platform::GuestLocal::new([s_bg_set_info.unk_0(), s_bg_set_info.unk_4()]);
    let second = crate::platform::GuestLocal::new([s_bg_set_info.unk_8(), s_bg_set_info.unk_c()]);
    d_bg_ctr_set_vec2(
        p1,
        p2,
        first.as_ptr() as usize,
        second.as_ptr() as usize,
        s_bg_set_info.unk_10(),
        s_bg_set_info.unk_14(),
        s_bg_set_info.unk_18(),
        p4,
        p5 as u8,
        p6,
    );
}

// ---------------------------------------------------------------------------
// 0x8007FBF0
// ---------------------------------------------------------------------------

/// Sets all four offsets, optionally multiplied by an x/y scale
/// (`dBg_ctr_c::setOfs`).
///
/// # Original
/// - `0x8007FBF0` (148 bytes)
///
/// # Arguments
/// - `x0`, `y0`, `x1`, `y1`: unscaled offsets.
/// - `layer`: the `dBg_ctr_c`.
/// - `scale`: address of an x/y pair, or null for 1.
///
/// # Safety
/// The body, its owner and a non-null `scale` must be valid.
///
/// # Confidence
/// high - four calls.
pub unsafe fn d_bg_ctr_set_ofs(x0: f32, y0: f32, x1: f32, y1: f32, layer: usize, scale: usize) {
    let mut scale_x = read_f32(W96_F_BLIT_SCALE);
    let mut scale_y = scale_x;
    if scale != 0 {
        scale_x = MVec2::at(scale).x();
        scale_y = MVec2::at(scale).y();
    }
    d_bg_ctr_set_ofs_x1((x0 * scale_x) as f64, layer);
    d_bg_ctr_set_ofs_y1((y0 * scale_y) as f64, layer);
    d_bg_ctr_set_ofs_x2((x1 * scale_x) as f64, layer);
    d_bg_ctr_set_ofs_y2((y1 * scale_y) as f64, layer);
}

// ---------------------------------------------------------------------------
// 0x8007FA40
// ---------------------------------------------------------------------------

/// Sets a body up as a rectangle owned by an actor and computes it once
/// (`dBg_ctr_c::set(dActor_c*, f, f, f, f, ...)`).
///
/// # Original
/// - `0x8007FA40` (144 bytes)
///
/// # Arguments
/// - `x0`, `y0`, `x1`, `y1`: the two corner offsets.
/// - `layer`, `owner`: the body and its actor.
/// - `callback0..2`, `mask`, `group`: as in [`d_bg_ctr_set_common`].
/// - `scale`: address of an x/y scale pair, or null.
///
/// # Safety
/// The body and owner must be valid.
///
/// # Confidence
/// high - three calls and one store.
#[allow(clippy::too_many_arguments)]
pub unsafe fn d_bg_ctr_set_rect(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    layer: u32,
    owner: u32,
    callback0: u32,
    callback1: u32,
    callback2: u32,
    mask: u32,
    group: u32,
    scale: u32,
) {
    d_bg_ctr_set_common(
        layer as usize,
        owner as usize,
        callback0,
        callback1,
        callback2,
        mask as u8,
        group as u8,
    );
    crate::platform::in_frame(0x8007_FBF0, || {
        d_bg_ctr_set_ofs(x0 as f32, y0 as f32, x1 as f32, y1 as f32, layer as usize, scale as usize)
    });
    DBgCtr::at(layer as usize).set_shape(0);
    crate::platform::in_frame(0x8007_FDA0, || d_bg_ctr_calc(layer as usize));
}
