//! `d3d`: 13 functions.
//!
//! Moved from `src/game/actor.rs`, `src/game/path.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::layouts::{RecInit150NodeArrayBytes38, RecInit150NodeArrayFloats328, RecInit150NodeArrayFloatsD0, RecInit150NodeArrayVectors, RecInit500NodeArrayBytes61d0, RecInit500NodeArrayColoursA, RecInit500NodeArrayColoursB, RecInit500NodeArrayFloats1f68, RecInit500NodeArrayFloats36d8, RecInit500NodeArrayFloats3ea8, RecInit500NodeArrayFloatsFc8, RecInit500NodeArrayHalves5de8, RecInit500NodeArrayVectors};
    use crate::game::actor::*;
    use crate::game::layouts::{TexQuadBubble, TexQuadSparks};


// ===========================================================================
// 1. Node-array initialisers
// ===========================================================================

/// Initialises a 150-entry node array: one `Vec3`, two `f32` lanes, one `u8`
/// lane per entry, all zeroed; then links the object into the scene.
///
/// The object layout recovered from the loop is contiguous:
///
/// | offset | contents |
/// |---|---|
/// | `+0x038` | `u8[150]` |
/// | `+0x0D0` | `f32[150]` |
/// | `+0x328` | `f32[150]` |
/// | `+0x580` | `Vec3[150]` (12 bytes each, so ends at `+0xC88`) |
///
/// The compiler unrolled the loop eight times and peeled six entries; the loop
/// below reproduces the same 150 updates.
///
/// # Original
/// - Ghidra: `FUN_80008440` at `0x80008440` (632 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80008440_FUN_80008440.c`
///
/// # Arguments
/// * `this` - object to initialise (see table above).
/// * `point` - pointer to one word copied into the model sub-object.
/// * `pose` - signed animation/pose index; negative means "no pose".
/// * `arg_a` - forwarded as the second word of the negative-pose branch.
/// * `arg_b` - scene/model parameter forwarded to `0x80164FD0`.
///
/// # Returns
/// `1` on success, `0` when the base initialiser `0x80164FD0` fails.
///
/// # Side effects
/// Calls `0x80164FD0`, `0x802C7C70`, `0x8016A2A0`, `0x8016A0F0`; performs
/// 150 × (3 + 1 + 1) = 750 `f32` stores plus 150 `u8` stores.
///
/// # Safety
/// `this` must be valid up to `+0xC88`. `point` readable for 4 bytes.
///
/// # Confidence
/// high for the loop and layout; medium for the role of `pose`/`arg_a`.
pub unsafe fn init_150_node_array(
    this: usize,
    point: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    // observed 0x80008474: `bl 0x80007510`, a 4-byte thunk to 0x80164FD0.
    let quads = TexQuadSparks::at(this);
    let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
    if call3(FN_80164FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }

    // observed 0x80008488..0x80008498: load *point, then
    // `0x802C7C70(this+8, &local, 0, 0, 1, 1)`.
    local[0] = platform::read_u32(point);
    call6(FN_802C7C70, quads.tex_obj_addr(), local.as_mut_ptr() as u32, 0, 0, 1, 1);

    // observed 0x800084E8: branch on the signed pose index.
    if pose < 0 {
        call3(FN_8016A2A0, this as u32, 0, arg_a);
        call3(FN_8016A0F0, this as u32, 6, 1);
    } else {
        call3(FN_8016A2A0, this as u32, pose as u32, 0);
        call3(FN_8016A0F0, this as u32, 7, 1);
    }

    // observed 0x80008478..0x800084B4: the zero word comes from 0x8042B0A0.
    let zero = read_f32(ZERO_F32_A);
    let vectors = quads.unk_580_addr() as usize;
    let floats_328 = quads.unk_328_addr() as usize;
    let floats_d0 = quads.unk_d0_addr() as usize;
    let bytes_38 = quads.unk_38_addr() as usize;
    let mut i = 0;
    while i < 150 {
        RecInit150NodeArrayVectors::at(vectors).set_unk_0_by_c(i, zero);
        RecInit150NodeArrayVectors::at(vectors).set_unk_4_by_c(i, zero);
        RecInit150NodeArrayVectors::at(vectors).set_unk_8_by_c(i, zero);
        RecInit150NodeArrayFloats328::at(floats_328).set_unk_0_by_4(i, zero);
        RecInit150NodeArrayFloatsD0::at(floats_d0).set_unk_0_by_4(i, zero);
        RecInit150NodeArrayBytes38::at(bytes_38).set_unk_0_by_1(i, 0);
        i += 1;
    }

    1
}

/// Initialises a 500-entry node array: clears six scalar lanes and one `Vec3`
/// lane, and paints two per-node colour words with `0xFFFFFF00`.
///
/// The object layout recovered from the loop is contiguous and very regular:
///
/// | offset | contents | ends at |
/// |---|---|---|
/// | `+0x0FC8` | `f32[500]` | `+0x17B8` |
/// | `+0x1F68` | `f32[500]` | `+0x2738` |
/// | `+0x2738` | `u32[500]` (colour `0xFFFFFF00`) | `+0x2F08` |
/// | `+0x2F08` | `u32[500]` (colour `0xFFFFFF00`) | `+0x36D8` |
/// | `+0x36D8` | `f32[500]` | `+0x3EA8` |
/// | `+0x3EA8` | `f32[500]` | `+0x4678` |
/// | `+0x4678` | `Vec3[500]` (12 bytes each) | `+0x5DE8` |
/// | `+0x5DE8` | `u16[500]` | `+0x61D0` |
/// | `+0x61D0` | `u8[500]` | `+0x63C4` |
///
/// The compiler unrolled two entries per iteration (`0xFA` = 250 iterations),
/// which is why the pseudocode writes two entries per pass; the loop below is
/// the same 500 updates.
///
/// # Original
/// - Ghidra: `FUN_800099D0` at `0x800099D0` (504 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800099d0_FUN_800099d0.c`
///
/// # Arguments
/// * `this` - object to initialise (table above).
/// * `point` - pointer to one word copied into the model sub-object.
/// * `pose` - signed animation/pose index; negative means "no pose".
/// * `arg_a` - forwarded as the second word of the negative-pose branch.
/// * `arg_b` - scene/model parameter forwarded to `0x80164FD0`.
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Side effects
/// Calls `0x80164FD0`, `0x802C7C70`, `0x8016A2A0`, `0x8016A0F0`; performs
/// 500 × (3 + 4 + 2) = 4,500 word stores, 500 `u16` stores and 500 `u8`
/// stores.
///
/// # Safety
/// `this` must be valid up to `+0x63C4`. `point` readable for 4 bytes.
///
/// # Confidence
/// high for the layout (the arrays tile each other exactly, which is a strong
/// self-check); medium for the role of the colour words.
pub unsafe fn init_500_node_array(
    this: usize,
    point: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    // observed 0x800099FC: `bl 0x80007510` (thunk to 0x80164FD0).
    let quads = TexQuadBubble::at(this);
    let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
    if call3(FN_80164FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }

    local[0] = platform::read_u32(point);
    call6(FN_802C7C70, quads.tex_obj_addr(), local.as_mut_ptr() as u32, 0, 0, 1, 1);

    if pose < 0 {
        call3(FN_8016A2A0, this as u32, 0, arg_a);
        call3(FN_8016A0F0, this as u32, 6, 1);
    } else {
        call3(FN_8016A2A0, this as u32, pose as u32, 0);
        call3(FN_8016A0F0, this as u32, 7, 1);
    }

    let zero = read_f32(ZERO_F32_A);
    let colour = platform::read_u32(NODE_COLOR_U32);
    let vectors = quads.unk_4678_addr() as usize;
    let floats_3ea8 = quads.unk_3ea8_addr() as usize;
    let floats_36d8 = quads.unk_36d8_addr() as usize;
    let floats_1f68 = quads.unk_1f68_addr() as usize;
    let floats_fc8 = quads.unk_fc8_addr() as usize;
    let colours_a = quads.color_a_addr() as usize;
    let colours_b = quads.color_b_addr() as usize;
    let halves_5de8 = quads.unk_5de8_addr() as usize;
    let bytes_61d0 = quads.unk_61d0_addr() as usize;
    let mut i = 0;
    while i < 500 {
        RecInit500NodeArrayVectors::at(vectors).set_unk_0_by_c(i, zero);
        RecInit500NodeArrayVectors::at(vectors).set_unk_4_by_c(i, zero);
        RecInit500NodeArrayVectors::at(vectors).set_unk_8_by_c(i, zero);
        RecInit500NodeArrayFloats3ea8::at(floats_3ea8).set_unk_0_by_4(i, zero);
        RecInit500NodeArrayFloats36d8::at(floats_36d8).set_unk_0_by_4(i, zero);
        RecInit500NodeArrayFloats1f68::at(floats_1f68).set_unk_0_by_4(i, zero);
        RecInit500NodeArrayFloatsFc8::at(floats_fc8).set_unk_0_by_8(i, zero);
        RecInit500NodeArrayFloatsFc8::at(floats_fc8).set_unk_4_by_8(i, zero);
        RecInit500NodeArrayColoursA::at(colours_a).set_unk_0_by_4(i, colour);
        RecInit500NodeArrayColoursB::at(colours_b).set_unk_0_by_4(i, colour);
        RecInit500NodeArrayHalves5de8::at(halves_5de8).set_unk_0_by_2(i, 0);
        RecInit500NodeArrayBytes61d0::at(bytes_61d0).set_unk_0_by_1(i, 0);
        i += 1;
    }

    1
}
}

pub use from_path::*;

/// The functions that came from `src/game/path.rs`.
mod from_path {
    use crate::game::path::*;
    use crate::game::layouts::{RecD3dRtexQuadManyTwinSetOfs, RecD3dSetResTevColorAll};
    use crate::game::layouts::{Bmdl, Nw4rG3dResMat, RtexKinokoKuki, RtexLine, RtexMovePipe};


// ===========================================================================
// 1. Path-node accessors
//
// These five functions share one shape: take an owner object, recover a
// "manager" from `[this+4]`, dynamically cast it to the type described by
// 0x802F8FF0, then walk a node collection exported by 0x8023B8xx and write a
// point through 0x8023D3xx. The node API itself lives in another lane, so the
// calls stay opaque; the argument order and iteration are exact.
// ===========================================================================

/// Stores `value` on the first node of the collection attached to `this`.
///
/// # Original
/// - Ghidra: `FUN_8000D190` at `0x8000D190` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d190_FUN_8000d190.c`
///
/// # Arguments
/// * `this` - owner object; the manager pointer is `[this+4]`.
/// * `key` - passed to the node iterator (`0x8025C660`).
/// * `value` - word written by `0x8023D0A0` through the returned element.
///
/// # Returns
/// Nothing. All failure paths simply skip the write.
///
/// # Side effects
/// One virtual call (the cast), then `0x8025C660`, `0x8025C4C0`,
/// `0x8023D0A0`.
///
/// # Safety
/// `[this+4]` must be null or a valid object with a readable vtable; if the
/// cast succeeds, the node calls must accept it.
///
/// # Confidence
/// medium - control flow and argument order are exact; the node API's meaning
/// comes from its own pseudocode.
pub unsafe fn d3d_set_mat_cull_mode(this: usize, key: u32, value: u32) {
    let manager = Bmdl::at(this).scn_obj();

    // observed 0x8000D1B8..0x8000D1F0: cast manager, keep it only if the
    // virtual "is instance" slot returns non-zero.
    let mut cast_ok = false;
    if manager != 0 && is_instance_of(manager, TYPE_DESCRIPTOR_802F8FF0) != 0 {
        cast_ok = true;
    }
    let target = if cast_ok { manager } else { 0 };

    if target != 0 {
        let mut iterator = Scratch64::new();
        // observed 0x8000D20C..0x8000D234.
        call3(FN_8025C660, iterator.addr(), target, key);
        let mut element = crate::platform::GuestLocal::new( call2(FN_8025C4C0, iterator.addr(), 0));
        call2(FN_8023D0A0, (element.as_mut_ptr() as *mut u32) as u32, value);
    }
}

/// Evaluates every node of a collection and applies a point to it.
///
/// For each element the body:
/// 1. resolves the element's relative offset at `[element+0x3C]` (0 means
///    "null node"),
/// 2. asks `0x8023D300` for the node's 2-float point,
/// 3. builds an iterator element for `this` at the same index and asks
///    `0x8025C560` for a value,
/// 4. writes the point through `0x8023D3C0`,
/// 5. releases the handle with `0x8023CA80`.
///
/// # Original
/// - Ghidra: `FUN_8000D260` at `0x8000D260` (332 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d260_FUN_8000d260.c`
///
/// # Arguments
/// * `this` - owner object (manager at `[this+4]`).
/// * `param_2` - forwarded to `0x8023D300`/`0x8023D3C0`.
/// * `param_3` - forwarded to `0x8025C560`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes through the node API; calls `0x80168400`, `0x8023B8C0`,
/// `0x8023B860`, `0x8025C660`, `0x8025C560`, `0x8023D300`, `0x8023D3C0`,
/// `0x8023CA80`.
///
/// # Safety
/// `this` must be a valid owner; the collection and node functions must accept
/// `param_2`/`param_3` as passed.
///
/// # Confidence
/// medium - the loop and the two stack temporaries are exact; the node API is
/// opaque.
pub unsafe fn d3d_reset_tev_color_all(this: usize, param_2: u32, param_3: u32) {
    // observed 0x8000D288: `bl 0x80168400` with r3 still holding `this`.
    let mut collection = crate::platform::GuestLocal::new( call1(FN_80168400, this as u32));

    let manager = Bmdl::at(this).scn_obj();
    let mut cast_ok = false;
    if manager != 0 && is_instance_of(manager, TYPE_DESCRIPTOR_802F8FF0) != 0 {
        cast_ok = true;
    }
    let target = if cast_ok { manager } else { 0 };

    if target != 0 {
        let mut index: u32 = 0;
        loop {
            // observed 0x8000D37C..0x8000D388: re-read the count each pass and
            // stop when `index >= count` (`cmpw r30,r3; blt body`).
            let count = call1(FN_8023B8C0, (collection.as_mut_ptr() as *mut u32) as u32);
            if index >= count {
                break;
            }

            // observed 0x8000D2F8..0x8000D31C: resolve the element, follow its
            // `+0x3C` relative offset, then advance by the 0x20-byte header.
            let element = call2(FN_8023B860, (collection.as_mut_ptr() as *mut u32) as u32, index);
            let element_view = Nw4rG3dResMat::at(element as usize);
            let rel = element_view.unk_3c();
            let mut node = crate::platform::GuestLocal::new( if rel != 0 { element + rel } else { 0 });
            *node += 0x20;

            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call3(FN_8023D300, (node.as_mut_ptr() as *mut u32) as u32, param_2, point.as_mut_ptr() as u32);

            let mut iterator = Scratch64::new();
            call3(FN_8025C660, iterator.addr(), target, index);
            let mut value = crate::platform::GuestLocal::new( call2(FN_8025C560, iterator.addr(), param_3));

            // observed 0x8000D350..0x8000D368: the C reuses the local that
            // held the node pointer for the returned value; the two are
            // separate variables here.
            let mut resolved = crate::platform::GuestLocal::new( point[0]);
            call3(FN_8023D3C0, (value.as_mut_ptr() as *mut u32) as u32, param_2, (resolved.as_mut_ptr() as *mut u32) as u32);

            call2(FN_8023CA80, (value.as_mut_ptr() as *mut u32) as u32, 0);
            index += 1;
        }
    }
}

/// `0x8000D3B0` - same walk as [`d3d_reset_tev_color_all`], using the second node
/// evaluator pair (`0x8023D460` to read, `0x8023D520` to write).
///
/// The two functions differ only in those two callees; everything else
/// (collection handle, cast, index loop, scratch sizes) is byte-identical.
///
/// # Original
/// - Ghidra: `FUN_8000D3B0` at `0x8000D3B0` (332 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d3b0_FUN_8000d3b0.c`
///
/// # Arguments
/// * `this` - owner object (manager at `[this+4]`).
/// * `param_2` - forwarded to the node evaluators.
/// * `param_3` - forwarded to `0x8025C560`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same call set as [`d3d_reset_tev_color_all`] with `0x8023D460`/`0x8023D520` instead of
/// `0x8023D300`/`0x8023D3C0`.
///
/// # Safety
/// Same contract as [`d3d_reset_tev_color_all`].
///
/// # Confidence
/// medium - see [`d3d_reset_tev_color_all`].
pub unsafe fn d3d_reset_tev_k_color_all(this: usize, param_2: u32, param_3: u32) {
    let mut collection = crate::platform::GuestLocal::new( call1(FN_80168400, this as u32));

    let manager = Bmdl::at(this).scn_obj();
    let mut cast_ok = false;
    if manager != 0 && is_instance_of(manager, TYPE_DESCRIPTOR_802F8FF0) != 0 {
        cast_ok = true;
    }
    let target = if cast_ok { manager } else { 0 };

    if target != 0 {
        let mut index: u32 = 0;
        loop {
            let count = call1(FN_8023B8C0, (collection.as_mut_ptr() as *mut u32) as u32);
            if index >= count {
                break;
            }

            let element = call2(FN_8023B860, (collection.as_mut_ptr() as *mut u32) as u32, index);
            let element_view = Nw4rG3dResMat::at(element as usize);
            let rel = element_view.unk_3c();
            let mut node = crate::platform::GuestLocal::new( if rel != 0 { element + rel } else { 0 });
            *node += 0x20;

            let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
            call3(FN_8023D460, (node.as_mut_ptr() as *mut u32) as u32, param_2, point.as_mut_ptr() as u32);

            let mut iterator = Scratch64::new();
            call3(FN_8025C660, iterator.addr(), target, index);
            let mut value = crate::platform::GuestLocal::new( call2(FN_8025C560, iterator.addr(), param_3));

            let mut resolved = crate::platform::GuestLocal::new( point[0]);
            call3(FN_8023D520, (value.as_mut_ptr() as *mut u32) as u32, param_2, (resolved.as_mut_ptr() as *mut u32) as u32);

            call2(FN_8023CA80, (value.as_mut_ptr() as *mut u32) as u32, 0);
            index += 1;
        }
    }
}

/// Looks a node up by key and returns its first four bytes.
///
/// # Original
/// - Ghidra: `FUN_8000D5B0` at `0x8000D5B0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d5b0_FUN_8000d5b0.c`
///
/// # Arguments
/// * `out` - 4 bytes written (`// unknown:` interpreted as a colour/state
///   word - the callee returns four separate bytes).
/// * `context` - argument handed to `0x80168400` to build the collection
///   handle (the caller's scene/object).
/// * `key` - lookup key for `0x8023B800`.
/// * `param_4` - forwarded to `0x8023D460`.
///
/// # Returns
/// Always `1` (the original's `addi r3,r0,1`).
///
/// # Side effects
/// Four `stb`s to `out`; calls `0x80168400`, `0x8023B800`, `0x8023D460`.
///
/// # Safety
/// `out` writable for 4 bytes; `context`/`key` must be accepted by the node
/// API.
///
/// # Confidence
/// medium - the byte copy is exact; the meaning of the four bytes is unknown.
pub unsafe fn d3d_get_tev_k_color(out: usize, context: u32, key: u32, param_4: u32) -> u32 {
    let mut collection = crate::platform::GuestLocal::new( call1(FN_80168400, context));

    // observed 0x8000D5EC..0x8000D608: find by key, follow the relative
    // offset at +0x3C, then add the 0x20-byte header.
    let element = call2(FN_8023B800, (collection.as_mut_ptr() as *mut u32) as u32, key);
    let element_view = Nw4rG3dResMat::at(element as usize);
    let rel = element_view.unk_3c();
    let node = if rel != 0 { element + rel } else { 0 };
    let mut node = crate::platform::GuestLocal::new( node + 0x20);

    let mut bytes = crate::platform::GuestLocal::new( [0u8; 4]);
    call3(FN_8023D460, (node.as_mut_ptr() as *mut u32) as u32, param_4, bytes.as_mut_ptr() as u32);

    // observed 0x8000D61C..0x8000D63C: four independent byte stores.
    platform::write_u8(out, bytes[0]);
    platform::write_u8(out + 1, bytes[1]);
    platform::write_u8(out + 2, bytes[2]);
    platform::write_u8(out + 3, bytes[3]);

    1
}

/// Selects a node from `this`'s collection and sets a sign-derived selector.
///
/// The last expression in the original is
/// `(-param_3 | param_3) >> 31`, i.e. "1 when the signed value is negative,
/// 0 otherwise" (`neg r0,r29; or r0,r0,r29; rlwinm r4,r0,1,31,31`).
///
/// # Original
/// - Ghidra: `FUN_8000D660` at `0x8000D660` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d660_FUN_8000d660.c`
///
/// # Arguments
/// * `this` - owner object (manager at `[this+4]`).
/// * `param_2` - forwarded to `0x8025C960`.
/// * `param_3` - signed value; its sign becomes the selector `0` or `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8025C960`, `0x8025C8E0`; one virtual cast.
///
/// # Safety
/// Same contract as [`d3d_set_mat_cull_mode`].
///
/// # Confidence
/// medium - exact control flow; the selector's consumer is opaque.
pub unsafe fn d3d_set_node_visibility(this: usize, param_2: u32, param_3: i32) {
    let manager = Bmdl::at(this).scn_obj();
    let mut cast_ok = false;
    if manager != 0 && is_instance_of(manager, TYPE_DESCRIPTOR_802F8FF0) != 0 {
        cast_ok = true;
    }
    let target = if cast_ok { manager } else { 0 };

    if target != 0 {
        let mut iterator = Scratch64::new();
        call3(FN_8025C960, iterator.addr(), target, param_2);

        // observed 0x8000D6EC..0x8000D6FC: neg/or/sign-bit.
        let folded = (param_3 as u32).wrapping_neg() | param_3 as u32;
        let selector = folded >> 31;
        call2(FN_8025C8E0, iterator.addr(), selector);
    }
}

/// Initialises a follower object that walks the polyline in
/// [`hash_98_e6_b2_b6_36644_dac`] using speed stored at `+0xC30`.
///
/// # Original
/// - Ghidra: `FUN_8000DE70` at `0x8000DE70` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000de70_FUN_8000de70.c`
///
/// # Arguments
/// * `this` - follower object.
/// * `point` - pointer to one word copied into the model sub-object.
/// * `speed` - stored as `f32` at `+0xC30` (the original receives it in `f1`,
///   which Ghidra prints as `double param_1`).
/// * `pose` - signed pose index; negative means "no pose".
/// * `arg_a` - forwarded in the negative-pose branch.
/// * `arg_b` - scene/model parameter forwarded to `0x80164FD0`.
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Side effects
/// Stores speed and a zero `u16`; calls `0x80164FD0`, `0x802C7C70`,
/// `0x8016A2A0`, `0x8016A0F0`.
///
/// # Safety
/// `this` valid up to `+0xC36`; `point` readable for 4 bytes.
///
/// # Confidence
/// medium - register use was checked against the assembly; only the
/// meaning of the model flags is inferred.
pub unsafe fn d3d_rtex_line_create(
    this: usize,
    point: usize,
    speed: f32,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    // observed 0x8000DEA8/0x8000DEAC.
    let line = RtexLine::at(this);
    line.set_speed(speed);
    line.set_point_count_enc(0);

    // observed 0x8000DEB0: `bl 0x80007510` (thunk to 0x80164FD0).
    let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
    if call3(FN_80164FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }

    // observed 0x8000DEC4..0x8000DEE4: `0x802C7C70(this+8, &local, 1, 0, 1, 1)`.
    local[0] = platform::read_u32(point);
    call6(FN_802C7C70, line.tex_obj_addr(), local.as_mut_ptr() as u32, 1, 0, 1, 1);

    // observed 0x8000DEE8: `cmpwi r5,0; blt` - signed pose.
    if pose < 0 {
        call3(FN_8016A2A0, this as u32, 0, arg_a);
        call3(FN_8016A0F0, this as u32, 6, 1);
    } else {
        call3(FN_8016A2A0, this as u32, pose as u32, 0);
        call3(FN_8016A0F0, this as u32, 7, 1);
    }

    1
}

/// Initialises a follower object whose polyline is supplied by the scene
/// helper `0x802C7B70` instead of a point array.
///
/// # Original
/// - Ghidra: `FUN_8000E840` at `0x8000E840` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000e840_FUN_8000e840.c`
///
/// # Arguments
/// * `this` - follower object.
/// * `path` - argument forwarded to `0x802C7B70` as the path/route object.
/// * `pose` - signed pose index; negative means "no pose".
/// * `arg_a` - forwarded in the negative-pose branch.
/// * `arg_b` - scene/model parameter forwarded to `0x80164FD0`.
///
/// # Returns
/// `1` on success, `0` when `0x80164FD0` fails.
///
/// # Side effects
/// Clears the `u8` at `+0x38`; calls `0x80164FD0`, `0x802C7B70`,
/// `0x8016A2A0`, `0x8016A0F0`.
///
/// # Safety
/// `this` valid up to `+0xC36`; `path` accepted by `0x802C7B70`.
///
/// # Confidence
/// medium - mirror image of [`d3d_rtex_line_create`] with a different path source.
pub unsafe fn d3d_rtex_move_pipe_create(
    this: usize,
    path: u32,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) -> u32 {
    // observed 0x8000E878: `stb r0,0x38(r3)`.
    let pipe = RtexMovePipe::at(this);
    pipe.set_segment_count(0);

    if call3(FN_80164FD0, this as u32, arg_b, 0) == 0 {
        return 0;
    }

    // observed 0x8000E894..0x8000E898: `0x802C7B70(this+8, path)`.
    call2(FN_802C7B70, pipe.tex_obj_addr(), path);

    if pose < 0 {
        call3(FN_8016A2A0, this as u32, 0, arg_a);
        call3(FN_8016A0F0, this as u32, 6, 1);
    } else {
        call3(FN_8016A2A0, this as u32, pose as u32, 0);
        call3(FN_8016A0F0, this as u32, 7, 1);
    }

    1
}

/// Sums one `f32` field of an array of 8-byte entries, starting from 0.0.
///
/// Used by the rail code to total segment lengths: `count` is the byte at
/// `+0x38`, the array pointer is `+0x30`, and each entry's first float is
/// added (stride 8).
///
/// # Original
/// - Ghidra: `FUN_8000E030` at `0x8000E030` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000e030_FUN_8000e030.c`
///
/// # Arguments
/// * `this` - object with `count: u8` at `+0x38` and `array: *f32` at `+0x30`.
///
/// # Returns
/// The sum of `array[i].x` for `i in 0..count`, starting at `0.0f`.
///
/// # Side effects
/// None beyond reads.
///
/// # Safety
/// `[this+0x30]` must point at `count` readable entries of 8 bytes.
///
/// # Confidence
/// high for the loop; included as a layout helper for the rail record (it is
/// called from `0x8000F950`, which is a next target, not from the translated
/// set here).
pub unsafe fn d3d_rtex_move_pipe_acm_l_len_total(this: usize) -> f32 {
    let pipe = RtexMovePipe::at(this);
    let count = pipe.segment_count() as usize;
    let base = pipe.segments() as usize;
    let mut sum = read_f32(ZERO_F32_C); // observed: `lfs f1,-0x7F80(r2)` = 0.0f
    let end = base + count * 8;
    let mut p = base;
    // A do-while (0x8000E048..0x8000E058): the first segment is added even when
    // the count is 0.
    loop {
        sum += read_f32(p);
        p += 8;
        if p >= end {
            break;
        }
    }
    sum
}

/// Writes one word into every element of a node collection.
///
/// This is the same collection walk as [`d3d_reset_tev_k_color_all`], reduced to a single
/// value: for each element it resolves the node payload through the element's
/// `+0x3C` relative offset, adds the 0x20-byte node header, and calls the
/// node writer `0x8023D3C0` with the caller's second argument and word value.
///
/// # Original
/// - Ghidra: `FUN_8000F0F0` at `0x8000F0F0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000f0f0_FUN_8000f0f0.c`
///
/// # Arguments
/// * `handle_addr` - address of the caller's collection handle word. The node
///   API takes this address and reads the handle through it; each iteration
///   re-reads the count the same way.
/// * `param_2` - forwarded to `0x8023D3C0` (selector/parameter).
/// * `param_3` - readable pointer whose word is re-read on every iteration and
///   passed to the node writer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8023B8C0`, `0x8023B860`, `0x8023D3C0` and `0x8023CA80` once per
/// element; writes through the node API.
///
/// # Safety
/// `handle_addr` must point at a valid collection handle, `param_3` must be
/// readable for one word, and each element's `+0x3C` offset must resolve to a
/// valid node payload.
///
/// # Confidence
/// high - the loop and the four calls are explicit; the node API itself is
/// opaque.
pub unsafe fn d3d_set_res_tev_color_all(handle_addr: usize, param_2: u32, param_3: usize) {
    let mut index: u32 = 0;
    loop {
        // observed: `FUN_8023b8c0(param_1)` - the count is re-read on every
        // iteration through the caller's handle address.
        let count = call1(FN_8023B8C0, handle_addr as u32);
        if index >= count {
            break;
        }

        let element = call2(FN_8023B860, handle_addr as u32, index);
        let element_view = RecD3dSetResTevColorAll::at(element as usize);
        let rel = element_view.unk_3c();
        let mut node = crate::platform::GuestLocal::new( if rel != 0 {
            element.wrapping_add(rel)
        } else {
            0
        });
        *node = node.wrapping_add(0x20);

        // observed: `local_18 = *param_3` on every iteration, then
        // `0x8023D3C0(&node, param_2, &local_18)`.
        let mut point = crate::platform::GuestLocal::new( platform::read_u32(param_3));
        call3(
            FN_8023D3C0,
            (node.as_mut_ptr() as *mut u32) as u32,
            param_2,
            (point.as_mut_ptr() as *mut u32) as u32,
        );
        call2(FN_8023CA80, (node.as_mut_ptr() as *mut u32) as u32, 0);
        index += 1;
    }
}

/// Stores a three-word vector at a fixed stride inside a large record.
///
/// The destination is
/// `this + index_a * 0x3390 + index_b * 0xC + 0x48`. The `0x3390` stride and the
/// `0xC` element stride are observed constants; `// unknown:` which subsystem
/// owns the record (the values look like per-player/per-node vectors, but no
/// caller in the export proves it).
///
/// # Original
/// - Ghidra: `FUN_8000D0A0` at `0x8000D0A0` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d0a0_FUN_8000d0a0.c`
///
/// # Arguments
/// * `this` - base of the fixed-stride record.
/// * `value` - readable pointer to three words copied verbatim.
/// * `index_a` - record index (stride `0x3390`).
/// * `index_b` - vector index (stride `0xC`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three word stores; no calls.
///
/// # Safety
/// `value` must be readable for 12 bytes and the computed destination writable
/// for 12 bytes.
///
/// # Confidence
/// high for the arithmetic; low for the record's meaning.
pub unsafe fn d3d_rtex_quad_many_twin_set_ofs(this: usize, value: usize, index_a: i32, index_b: i32) {
    let value_view = RecD3dRtexQuadManyTwinSetOfs::at(value);
    let offset = index_a
        .wrapping_mul(0x3390)
        .wrapping_add(index_b.wrapping_mul(0xC)) as isize;
    let dst = (this as isize + offset + 0x48) as usize;
    platform::write_u32(dst, value_view.unk_0());
    platform::write_u32(dst + 4, value_view.unk_4());
    platform::write_u32(dst + 8, value_view.unk_8());
}

// ===========================================================================
// 4. Follower transform seed and actor-attach wrappers
//
// These three bodies sit between the path-node and rail clusters. `d7e0`
// seeds the follower's per-frame transform fields and then re-enters the
// rail initialiser; `f370`/`f800` are the actor-base wrappers that the same
// object family uses.
// ===========================================================================

/// Seeds two follower transform slots and starts the rail follower with the
/// default speed.
///
/// # Original
/// - Ghidra: `FUN_8000D7E0` at `0x8000D7E0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000d7e0_FUN_8000d7e0.c`
///
/// # Arguments
/// * `this` - follower object; `+0xD14` and `+0xD18` are written.
/// * `point` - readable pointer to the first 12-byte rail point. Only its
///   first word is copied into the local one-word buffer.
/// * `pose` - forwarded to [`d3d_rtex_line_create`] in `r5`.
/// * `arg_a` - forwarded to [`d3d_rtex_line_create`] in `r6`.
/// * `arg_b` - forwarded to [`d3d_rtex_line_create`] in `r7`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two zero words at `+0xD14`/`+0xD18`, then calls [`d3d_rtex_line_create`]
/// with speed `8.0f`. That callee stores the speed and clears the rail count.
///
/// # Safety
/// `this` must be valid up to `+0xD18`; `point` must be readable for four
/// bytes; the forwarded arguments must be acceptable to [`d3d_rtex_line_create`].
///
/// # Confidence
/// medium - the body and constants are exact. Ghidra shows only `(this,
/// point)`, because the original leaves `r5..r7` untouched for
/// [`d3d_rtex_line_create`]; they are exposed here as explicit parameters.
pub unsafe fn d3d_rtex_kinoko_kuki_create(
    this: usize,
    point: usize,
    pose: i32,
    arg_a: u32,
    arg_b: u32,
) {
    // observed 0x8000D7F0..0x8000D814: both fields receive the same zero word.
    let zero = platform::read_u32(U32_ZERO_8042B0E4);
    let stalk = RtexKinokoKuki::at(this);
    stalk.set_unk_d14(zero);
    stalk.set_unk_d18(zero);

    // observed 0x8000D81C..0x8000D830: copy one word, then `bl 0x8000DE70`
    // with f1 = 8.0f and r3/r4 as below.
    let mut local = crate::platform::GuestLocal::new( [platform::read_u32(point)]);
    crate::platform::in_frame(0x8000_DE70, || d3d_rtex_line_create(
        this,
        local.as_mut_ptr() as usize,
        read_f32(F32_SPEED_8042B0E8),
        pose,
        arg_a,
        arg_b,
    ));
}
}

