//! `daZoomPipe_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x384` bytes and constructs a two-body actor.
///
/// # Original
/// `FUN_807A67D0`, `0x807A67D0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a67d0_FUN_807a67d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x384` bytes from `0x801628C0` and calls [`fn_807a6800`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_807a67d0() {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x384) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_6800u32), || fn_807a6800(object));
    }
}

/// Constructs the two-body actor allocated by [`fn_807a67d0`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D2A0`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills three frame
/// blocks at `+0xF8`, `+0x1E0` and `+0x2C8`. Each block starts with the tag
/// `0x80350078` and copies the shared words `0x807D0580`, `0x807D0584` and
/// `0x807D0588`; the third block also copies `0x807D058C` into `+0x1CC` and
/// `+0x2B4`. The frame sub-objects at `+0x180` and `+0x268` are constructed
/// with `0x802BF3D0`.
///
/// # Original
/// `FUN_807A6800`, `0x807A6800`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a6800_FUN_807a6800.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and two `0x802BF3D0` constructors; writes
/// the frame blocks at `+0xF8`, `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`,
/// `+0x1E0`, `+0x244..+0x264`, `+0x2B0`, `+0x2B4`, `+0x2C8` and
/// `+0x32C..+0x374`.
///
/// # Safety
/// `actor` must point to at least `0x384` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807a6800(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_D2A0));
    abi_call1!(0x802D_0CC0, actor + 0x70);

    // observed: shared frame defaults at 0x807D0580..0x807D0588.
    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    platform::write_u32(actor + 0xF8, 0x8035_0078);
    platform::write_u32(actor + 0x15C, first);
    platform::write_u32(actor + 0x160, second);
    platform::write_u32(actor + 0x164, first);
    platform::write_u32(actor + 0x168, first);
    platform::write_u32(actor + 0x16C, first);
    platform::write_u32(actor + 0x170, first);
    platform::write_u32(actor + 0x174, first);
    platform::write_u32(actor + 0x178, third);
    platform::write_u32(actor + 0x17C, first);
    abi_call1!(0x802B_F3D0, actor + 0x180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    platform::write_u32(actor + 0x1E0, 0x8035_0078);
    platform::write_u32(actor + 0x244, first);
    platform::write_u32(actor + 0x248, second);
    platform::write_u32(actor + 0x24C, first);
    platform::write_u32(actor + 0x250, first);
    platform::write_u32(actor + 0x254, first);
    platform::write_u32(actor + 0x258, first);
    platform::write_u32(actor + 0x25C, first);
    platform::write_u32(actor + 0x260, third);
    platform::write_u32(actor + 0x264, first);
    abi_call1!(0x802B_F3D0, actor + 0x268);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_058C));
    platform::write_u32(actor + 0x2C8, 0x8035_0078);
    platform::write_u32(actor + 0x32C, first);
    platform::write_u32(actor + 0x330, second);
    platform::write_u32(actor + 0x334, first);
    platform::write_u32(actor + 0x338, first);
    platform::write_u32(actor + 0x33C, first);
    platform::write_u32(actor + 0x340, first);
    platform::write_u32(actor + 0x344, first);
    platform::write_u32(actor + 0x348, third);
    platform::write_u32(actor + 0x34C, first);
    platform::write_u32(actor + 0x354, first);
    platform::write_u32(actor + 0x358, first);
    platform::write_u32(actor + 0x35C, third);
    platform::write_u32(actor + 0x36C, first);
    platform::write_u32(actor + 0x370, third);
    platform::write_u32(actor + 0x374, first);
    platform::write_u32(actor + 0x1C8, third);
    platform::write_u32(actor + 0x1CC, fourth);
    platform::write_u32(actor + 0x2B0, third);
    platform::write_u32(actor + 0x2B4, fourth);
    actor
}

/// Allocates `0x5E0` bytes and constructs the actor whose final vtable is
/// `0x8081D0D4`, with three callback tables and one model helper.
///
/// # Original
/// `FUN_807A6360`, `0x807A6360`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a6360_FUN_807a6360.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x802DC9A0` three times
/// and `0x8007F7A0`; writes `+0x60` twice, `+0x394`, `+0x3B0`, `+0x3B4`,
/// `+0x434`, `+0x48C` and `+0x4E4`.
///
/// # Safety
/// The allocator, base/NW4R constructors, callback-table builder and
/// `0x8007F7A0` initialiser must be ready.
///
/// # Confidence
/// high - allocation, both vtables and all three table geometries are
/// explicit; the class identity is `// unknown:`.
pub unsafe fn fn_807a6360() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5E0) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        // observed: the base vtable is replaced by the final one at the end.
        platform::write_u32(object + 0x60, 0x8030_7A70);
        abi_call1!(0x8006_9020, object + 0x394);
        platform::write_u32(object + 0x3B0, 0);
        // unknown: 0x802DC9A0 builds callback tables (stride 0x40 / 0x2C).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3B4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x434,
            crate::platform::rel(0x806C_9590u32),
            0x8016_6A70,
            0x2C,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x48C,
            crate::platform::rel(0x806F_3010u32),
            0x8016_76A0,
            0x2C,
            2
        );
        abi_call1!(0x8007_F7A0, object + 0x4E4);
        platform::write_u32(object + 0x60, crate::platform::rel(0x8081_D0D4));
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 73 - `0x807a` bucket
//
// Two clusters from the tail of the REL:
//
// 1. `0x807A6B20..0x807A7A20` - four helpers of the screen that owns the
//    global object pointers `0x80429E00` (camera view), `0x8042A008` (stage
//    origin) and `0x8042A1AC` (published instance). The bodies write projected
//    positions into `+0x354..+0x380`, bind three animation holders, install the
//    `0x8081D360` vtable and run the global-gated reset.
// 2. `0x807A8DB0..0x807A9970` - the `dOtasukeInfo_c` help screen whose state
//    table is [`fn_807a9bc0`] and whose in-place constructor is [`fn_807a8a90`].
//    The layout is `otasukeInfo/otasukeInfo.arc` with the `otasukeInfo_18.brlyt`
//    root, six message textboxes at `+0x248`, two yes/no panes at `+0x260`, a
//    pane handle at `+0x244` and the interface/state object at `+0x208`.
//
// `0x807A84B0` (1124) is rejected: its export starts with the paired-single
// block (`unaff_GQR0`, `ldexpf`, `CONCAT44`) that earlier waves also rejected
// for `0x80728CC0` and `0x80730360`. `0x807A9B60`/`0x807A9B90` (48 each) are
// the `0x802DCBFC` indirect-jump stubs, untranslated for the same reason as in
// waves 3, 71 and 72.
// ---------------------------------------------------------------------------

/// Writes the two projected position triples of the info screen.
///
/// The first triple `+0x354..+0x35C` is the camera-relative point: the camera
/// x (`0x80429E00 + 0x38`) plus the stage origin x (`0x8042A008 + 0x28`) plus
/// `scale * camera width` (`0x807D05A0 * +0x40`) on x, and the matching
/// y/z combination on y. The second triple `+0x378..+0x380` is the same point
/// with the vertical offset added.
///
/// # Original
/// - Ghidra: `FUN_807a6b20` at `0x807A6B20` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6b20_FUN_807a6b20.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the base constant `0x807D0580`
///   (single precision even though the C prints `double`).
/// * `object` - writable screen object; the six float slots start at `+0x354`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the floats `+0x354`, `+0x358`, `+0x35C`, `+0x360`, `+0x364`,
/// `+0x368`, `+0x378`, `+0x37C` and `+0x380`.
///
/// # Safety
/// The camera pointer `0x80429E00` and the stage pointer `0x8042A008` must be
/// live, and `object` must have at least `0x384` writable bytes.
///
/// # Confidence
/// medium - every load, product and store is literal; the roles of the two
/// globals and of `0x807D05A0`/`0x807D0580` are `// inferred:` from the
/// camera/world arithmetic used by [`fn_80728ed0`] and [`fn_807a8440`].
pub unsafe fn fn_807a6b20(offset: f32, object: usize) {
    // inferred: 0x80429E00 holds the camera view record (left edge +0x38,
    // width +0x40, near/far pair +0x3C/+0x44) and 0x8042A008 the stage origin
    // (+0x28/+0x2C).
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807D_05A0));
    let base = platform::read_f32(crate::platform::rel(0x807D_0580)) as f64;

    let x = platform::read_f32(camera + 0x38)
        + platform::read_f32(stage + 0x28)
        + scale * platform::read_f32(camera + 0x40);
    let y = platform::read_f32(stage + 0x2C)
        + (platform::read_f32(camera + 0x3C) - platform::read_f32(camera + 0x44))
        + scale * platform::read_f32(camera + 0x44);
    let lifted = (base + offset as f64) as f32;

    platform::write_f32(object + 0x368, base as f32);
    platform::write_f32(object + 0x364, y);
    platform::write_f32(object + 0x358, y);
    platform::write_f32(object + 0x360, x);
    platform::write_f32(object + 0x354, x);
    platform::write_f32(object + 0x35C, lifted);
    platform::write_f32(
        object + 0x378,
        platform::read_f32(camera + 0x38) + scale * platform::read_f32(camera + 0x40),
    );
    platform::write_f32(object + 0x380, lifted);
    platform::write_f32(
        object + 0x37C,
        platform::read_f32(camera + 0x3C) - scale * platform::read_f32(camera + 0x44),
    );
}

/// Binds the three animation holders of the info screen from resource ids.
///
/// # Original
/// - Ghidra: `FUN_807a6e90` at `0x807A6E90` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6e90_FUN_807a6e90.c`
///
/// # Arguments
/// * `actor` - screen object; model holder `+0x350`, layout at `+0x70` with its
///   vtable word at `+0xA8`, animation blocks `+0x180` and `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x350` and for the literal ids `1` and
/// `2`; stores each result with `0x802BE880` into `+0xF8`, `+0x1E0` and
/// `+0x2C8`; and forwards the first two through the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x350` must hold a valid resource id, the layout at `+0x70` must be
/// constructed and its vtable must expose slot `+0x10`.
///
/// # Confidence
/// medium - every call, slot and store is literal; the role of `0x80164B20`
/// (resource id to animation handle) is `// inferred:` from the call shape.
pub unsafe fn fn_807a6e90(actor: usize) {
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, platform::read_u32(actor + 0x350)));
    abi_call2!(0x802B_E880, actor + 0xF8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout object starts at +0x70 but its vtable word is at
    // +0xA8, so the slot is read from there while `this` stays +0x70.
    let layout_vtable = platform::read_u32(actor + 0xA8) as usize;
    let set_animation = platform::read_u32(layout_vtable + 0x10) as usize;
    abi_call2!(set_animation, actor + 0x70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + 0x180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x1E0, (second.as_ptr() as *const u32) as u32);

    let third = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 2));
    vmethod1(actor + 0x268, 0x28, (third.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x2C8, (third.as_ptr() as *const u32) as u32);
}

/// Switches the actor to motion set `2` and loads its four-word motion record.
///
/// # Original
/// - Ghidra: `FUN_807a6430` at `0x807a6430` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6430_FUN_807a6430.c`
///
/// # Arguments
/// * `actor` - live actor; motion record `+0x318..+0x324`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x80063F80(actor, 2)` and stores `0.0f` at `+0x320`, `136.0f` at
/// `+0x324`, `32.0f` at `+0x318` and `272.0f` at `+0x31C`.
///
/// # Safety
/// `actor` must be a live actor with this motion block.
///
/// # Confidence
/// high - the four constants at `0x807D0560..0x807D056C` are `0.0f`,
/// `136.0f`, `32.0f` and `272.0f` in the REL bytes, and the stores are literal.
pub unsafe fn fn_807a6430(actor: usize) -> u32 {
    abi_call2!(0x8006_3F80, actor, 2);
    // observed: 0x807D0560 = 0.0f, 0x807D0564 = 136.0f, 0x807D0568 = 32.0f,
    // 0x807D056C = 272.0f.
    platform::write_u32(actor + 0x320, 0x0000_0000);
    platform::write_u32(actor + 0x324, 0x4308_0000);
    platform::write_u32(actor + 0x318, 0x4200_0000);
    platform::write_u32(actor + 0x31C, 0x4388_0000);
    1
}

/// Switches the actor to motion set `3` and loads the mirrored motion record.
///
/// # Original
/// - Ghidra: `FUN_807a6640` at `0x807a6640` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6640_FUN_807a6640.c`
///
/// # Arguments
/// * `actor` - live actor; motion record `+0x318..+0x324`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x80063F80(actor, 3)` and stores `0.0f` at `+0x320`, `-136.0f` at
/// `+0x324`, `32.0f` at `+0x318` and `272.0f` at `+0x31C`.
///
/// # Safety
/// `actor` must be a live actor with this motion block.
///
/// # Confidence
/// high - the four constants at `0x807D0570..0x807D057C` are `0.0f`,
/// `-136.0f`, `32.0f` and `272.0f` in the REL bytes; only the horizontal
/// component differs from [`fn_807a6430`].
pub unsafe fn fn_807a6640(actor: usize) -> u32 {
    abi_call2!(0x8006_3F80, actor, 3);
    // observed: 0x807D0570 = 0.0f, 0x807D0574 = -136.0f, 0x807D0578 = 32.0f,
    // 0x807D057C = 272.0f.
    platform::write_u32(actor + 0x320, 0x0000_0000);
    platform::write_u32(actor + 0x324, 0xC308_0000);
    platform::write_u32(actor + 0x318, 0x4200_0000);
    platform::write_u32(actor + 0x31C, 0x4388_0000);
    1
}

/// Installs the class table at `0x8081D290` in an object's first word.
///
/// # Original
/// - Ghidra: `FUN_807a6780` at `0x807a6780` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6780_FUN_807a6780.c`
///
/// # Arguments
/// * `object` - writable object; its first word becomes a vtable/table pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x8081D290` at `+0x00`.
///
/// # Safety
/// `object` must be a writable, aligned word.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn fn_807a6780(object: usize) {
    platform::write_u32(object, crate::platform::rel(0x8081_D290));
}

/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_807a6790` at `0x807a6790` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6790_FUN_807a6790.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when `object != 0` and `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object.
///
/// # Confidence
/// high - the guard and the release call are literal; the export loses the
/// callee argument, which r3 supplies.
pub unsafe fn fn_807a6790(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Detaches an object (`0x8006C490`) and then frees it when asked.
///
/// # Original
/// - Ghidra: `FUN_807a6f50` at `0x807a6f50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6f50_FUN_807a6f50.c`
///
/// # Arguments
/// * `object` - object to detach, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// When `object != 0`, calls `0x8006C490(object, 0)`; when `free > 0`, then
/// calls the allocator release `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the C's comma expression keeps the detach call outside the free
/// guard, and both calls are literal.
pub unsafe fn fn_807a6f50(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Writes the cut-scene sequence manager's two 3D layer screens and fade rects.
///
/// The per-frame layout writer for the `dCsSeqMng_c` pair of 3D screens at
/// `+0x180` and `+0x268`. It copies the nine-float source pose `+0x354` into
/// the published pose `+0x15C`, derives a camera-relative quad from
/// `[0x80429E00] + 0x40/+0x44` and the `0.5` half-extent, builds the NW4R
/// matrix at `+0x70` through the dSys stack, pushes the two layer transforms,
/// writes the five-word fade rect at `+0x244` and the cached layer vector at
/// `+0x32C`, and marks the object dirty (`+0xA4 |= 1`).
///
/// # Original
/// - Ghidra: `FUN_807a6be0` at `0x807A6BE0` (680 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6be0_FUN_807a6be0.c`
///
/// # Arguments
/// * `this` - the sequence manager; matrix `+0x70`, translation `+0x78`,
///   layer words `+0x98`, dirty flags `+0xA4`, camera y `+0xB4`, pose
///   `+0x15C`/`+0x354`, screens `+0x180`/`+0x268`, fade rects
///   `+0x244`/`+0x32C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the published pose, the layer translation, the fade rect, the
/// cached layer vector and the dirty halfword, updates three NW4R nodes and may
/// initialise the BSS layer cache `0x808333A0`.
///
/// # Safety
/// `this` must be a live sequence manager whose `+0xF8`/`+0x1E0`/`+0x2C8`
/// node vtables are valid and whose camera pointer at `0x80429E00` is live.
///
/// # Confidence
/// medium - every store, both `0x802BF420` calls and the four constants at
/// `0x807D0580` are literal, and the body contains no data-side `psq` at all
/// (only the `qr0` scalar spill of `f31..f28`). The two words `0x800E2580`
/// returns are kept as floats because `0x800E26F0` re-reads them, but their
/// dSys meaning is `// unknown:`.
pub unsafe fn fn_807a6be0(this: usize) {
    /// `dCsSeqMng_c` resource/literal block: `+0x00` 0.0, `+0x20` 0.5,
    /// `+0x24` 100.0, `+0x28` 512.0, `+0x2C` -640.0.
    const SEQ_BLOCK: usize = 0x807D_0580;
    /// BSS layer cache: `+0x00` flag, `+0x04..+0x0C` three floats.
    const LAYER_CACHE: usize = 0x8083_33A0;

    let camera = platform::read_u32(0x8042_9E00) as usize;

    // 1. Publish the nine-float source pose.
    for i in 0..9 {
        platform::write_f32(
            this + 0x15C + i * 4,
            platform::read_f32(this + 0x354 + i * 4),
        );
    }

    // 2. Update the first screen node (the `lwzu` hidden-`this` form).
    vmethod0(this + 0xF8, 0x14);

    // 3. Camera-relative quad: 0.5 * (cy, -cx) and its negations.
    let half = platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x20); // 0.5
    let cx = platform::read_f32(camera + 0x40);
    let cy = platform::read_f32(camera + 0x44);
    let f31 = half * cy;
    let f29 = half * -cx;
    let f30 = -f31;
    let f28 = -f29;
    call_f32x6_u32(
        0x802C_6AE0,
        f31,
        f30,
        f29,
        f28,
        platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x08),
        platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x0C),
        (this + 0x70) as u32,
    );

    // 4. dSys matrix stack: push, transform, pop. `0x800E2580` returns two
    // floats in `r3:r4`; the body keeps both and `0x800E26F0` writes three
    // more at `r1+0x18`.
    let pair = platform::call_u64(0x800E_2580);
    let pair_r3 = f32::from_bits((pair >> 32) as u32);
    let pair_r4 = f32::from_bits(pair as u32);
    let mut quad = crate::platform::GuestLocal::new( [0f32; 3]);
    call_f32x4_u32(
        0x800E_26F0,
        f31,
        f30,
        f29,
        f28,
        (quad.as_mut_ptr() as *mut [f32; 3]) as u32,
    );
    let camera_y = call0_f32(0x800E_27C0);

    // 5. Layer translation, dirty flag and the fade-rect constants.
    let zero = platform::read_f32(crate::platform::rel(SEQ_BLOCK)); // 0.0
    platform::write_f32(this + 0xB4, camera_y);
    platform::write_f32(this + 0x78, pair_r3);
    platform::write_f32(this + 0x7C, pair_r4);
    platform::write_f32(this + 0x98, quad[0]);
    platform::write_f32(this + 0x9C, quad[1]);
    platform::write_f32(this + 0xA0, quad[2]);
    platform::write_u16(this + 0xA4, platform::read_u16(this + 0xA4) | 1);
    let offset = platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x24); // 100.0
    let plane_z = platform::read_f32(this + 0x36C);
    let plane_y = platform::read_f32(this + 0x370);
    let plane_x = platform::read_f32(this + 0x374);
    for i in 0..5 {
        platform::write_f32(this + 0x244 + i * 4, zero);
    }
    platform::write_f32(this + 0x258, zero - offset); // -100.0
    platform::write_f32(this + 0x25C, plane_z);
    platform::write_f32(this + 0x260, plane_y);
    platform::write_f32(this + 0x264, plane_x);

    // 6. Update the matrix node and push screen A.
    vmethod0(this + 0x1E0, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + 0x180) as u32,
    );

    // 7. One-time global layer cache.
    if platform::read_u8(crate::platform::rel(LAYER_CACHE)) == 0 {
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 4, platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x28)); // 512.0
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 8, platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x2C)); // -640.0
        platform::write_f32(crate::platform::rel(LAYER_CACHE) + 0x0C, zero);
        platform::write_u8(crate::platform::rel(LAYER_CACHE), 1);
    }

    // 8. Cached layer vector, its z - 100 tail and screen B.
    let a = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 4);
    let b = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 8);
    let c = platform::read_f32(crate::platform::rel(LAYER_CACHE) + 0x0C);
    for i in 0..3 {
        platform::write_f32(this + 0x32C + i * 4, [a, b, c][i]);
    }
    platform::write_f32(this + 0x338, a);
    platform::write_f32(this + 0x33C, b);
    platform::write_f32(
        this + 0x340,
        c - platform::read_f32(crate::platform::rel(SEQ_BLOCK) + 0x24),
    );
    platform::write_f32(this + 0x344, platform::read_f32(this + 0x36C));
    platform::write_f32(this + 0x348, platform::read_f32(this + 0x370));
    platform::write_f32(this + 0x34C, platform::read_f32(this + 0x374));
    vmethod0(this + 0x2C8, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + 0x268) as u32,
    );
}
