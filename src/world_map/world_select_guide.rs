//! `dWorldSelectGuide_c`: 48 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the small screen whose class vtable is `0x80821490`.
///
/// Runs the actor base constructor, installs class vtable `0x80821490`, builds
/// the layout at `+0x70`, and clears the byte at `+0x228`. There is no
/// interface group and no interface wrapper in this body.
///
/// # Original
/// `FUN_807BDD90`, `0x807BDD90`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/807bdd90_FUN_807bdd90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420` and `0x800C8950`; writes `+0x60`, `+0x70` and `+0x228`.
///
/// # Safety
/// `actor` must point to at least `0x229` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - the body is explicit; the class identity is `// unknown:`.
pub unsafe fn fn_807bdd90(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8082_1490));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u8(actor + 0x228, 0);
    actor
}


/// Snapshots the actor's start position and arms the interpolation state.
///
/// # Original
/// - Ghidra: `FUN_807bf560` at `0x807bf560` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf560_FUN_807bf560.c`
///
/// # Arguments
/// * `actor` - object built by the `0x807BF...` family; position at
///   `+0x4BC..+0x4C4`, saved copy at `+0x610..+0x618`, extra word `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the float constant at `0x807D0A6C` into `+0x60C` and `+0x620`, the
/// position `+0x4BC..+0x4C4` into `+0x610..+0x618`, `+0x5EC` into `+0x61C`,
/// and sets the state word `+0x608` to `1`.
///
/// # Safety
/// `actor` must point to at least `0x624` writable bytes.
///
/// # Confidence
/// high - all seven stores and the constant address are literal; the constant
/// is copied as a raw word because the C does not convert it.
pub unsafe fn fn_807bf560(actor: usize) {
    let constant = platform::read_u32(crate::platform::rel(0x807D_0A6C));
    platform::write_u32(actor + 0x60C, constant);
    platform::write_u32(actor + 0x620, constant);
    platform::write_u32(actor + 0x610, platform::read_u32(actor + 0x4BC));
    platform::write_u32(actor + 0x614, platform::read_u32(actor + 0x4C0));
    platform::write_u32(actor + 0x618, platform::read_u32(actor + 0x4C4));
    platform::write_u32(actor + 0x61C, platform::read_u32(actor + 0x5EC));
    platform::write_u32(actor + 0x608, 1);
}

/// Runs the lazy initialiser once, then the per-frame body.
///
/// The word at `+0x608` is the "initialised" state: while it is zero,
/// `0x807BF560` runs with `this` (the export loses the argument but the
/// register is untouched). `0x807BF5A0` then always runs with `this`.
///
/// # Original
/// - Ghidra: `FUN_807bfbe0` at `0x807BFBE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfbe0_FUN_807bfbe0.c`
///
/// # Arguments
/// * `this` - actor: state word `+0x608`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one initialiser and always one update call.
///
/// # Safety
/// `this` must be a live actor accepted by both callees.
///
/// # Confidence
/// medium - both calls and the gate are literal; the initialiser's argument is
/// recovered from `r3`, which Ghidra prints as absent.
pub unsafe fn fn_807bfbe0(this: usize) {
    if platform::read_i32(this + 0x608) == 0 {
        abi_call1!(crate::platform::rel(0x807B_F560), this);
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Rebuilds the 0x807BE screen: rotates the source transform block, binds two
/// layout owners plus a third clip owner, republishes both transform blocks,
/// emits the two rectangles and the colour block, and drives both animation
/// owners.
///
/// The `+0x4C8..+0x4E8` block is copied to `+0x1E8..+0x208` rotated by three
/// floats (`+0x1E8..+0x1FC` receive `+0x4D4..+0x4E8`, `+0x200..+0x208` receive
/// `+0x4C8..+0x4D0`); `+0x628..+0x63C` is copied straight to `+0x2F8..+0x30C`.
/// In the "wide" arm (`0x800B54B0` returns 0) both animation owners receive
/// `0x802D1210(obj, 1, 0.0, 0.5*(E - n4), A, n4)` with `n4 = 4*(n>>2)` and
/// `n = (int)(A * D/C)`; in the "narrow" arm the raw counts are published.
///
/// # Original
/// - Ghidra: `FUN_807bef60` at `0x807BEF60` (1,096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bef60_FUN_807bef60.c`
///
/// # Arguments
/// * `this` - the screen object: layout owner A `+0x184`, animation A `+0x20C`
///   and its clip list `+0x244`, owner B `+0x294` with clip `+0x354`,
///   animation B `+0x31C`, rects `+0x3A4`/`+0x48C`, third owner `+0x404`,
///   registry id `+0x4A8`, colour block `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both transform copies, both count pairs (`+0x214`/`+0x218`,
/// `+0x324`/`+0x328`), both dirty flags (`+0x240`, `+0x350`), the colour block
/// `+0x468..+0x488`, and calls `0x802BE880`, `0x802C6C70`, `0x802D1210`,
/// `0x802BF420`, `0x802BFFF0`, `0x802C0150`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; the four owners at `+0x184`,
/// `+0x294`, `+0x3A4` and `+0x404` are dispatched through `ptr_at`.
///
/// # Confidence
/// medium - every offset, copy and constant is literal. The wave-143 prose
/// listed four layout owners and left their pane roles open; this body
/// transcribes the calls without assigning a role to `0x802D1210`'s argument
/// tail, which is why the row is `medium` rather than `high`.
pub unsafe fn fn_807bef60(this: usize) {
    // observed: +0x4C8..+0x4E8 -> +0x1E8..+0x208, rotated by three floats.
    for index in 0..9usize {
        let source = this + 0x4C8 + ((index + 3) % 9) * 4;
        let word = platform::read_u32(source);
        platform::write_u32(this + 0x1E8 + index * 4, word);
    }
    for index in 0..6usize {
        let word = platform::read_u32(this + 0x628 + index * 4);
        platform::write_u32(this + 0x2F8 + index * 4, word);
    }
    for index in 0..3usize {
        let word = platform::read_u32(this + 0x4C8 + index * 4);
        platform::write_u32(this + 0x310 + index * 4, word);
    }

    let mut handle = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, platform::read_u32(this + 0x4A8))]);
    let vtable = platform::read_u32(this + 0x184) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x184);
    abi_call2!(0x802B_E880, this + 0x184, handle.as_mut_ptr());

    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let settings = call0_ret(0x800B_54B0) as u8;
    if settings == 0 {
        // "wide" arm: shrink both animations to a multiple of four texels.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = platform::read_u16(frame + 6) as f32;
        let n = (a * (d / c)) as i32;
        let n4 = (n >> 2) as f32 * platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
        let f = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * (e - n4); // 0.5
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x20C) as u32,
            1u32,
        );
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x31C) as u32,
            1u32,
        );
    } else {
        // "narrow" arm: publish the raw rectangle counts.
        let flags = platform::read_u16(this + 0x240);
        platform::write_u16(this + 0x240, flags | 1);
        let flags = platform::read_u16(this + 0x350);
        platform::write_u16(this + 0x350, flags | 1);
        platform::write_f32(this + 0x214, c);
        platform::write_f32(this + 0x218, d);
        platform::write_f32(this + 0x324, c);
        platform::write_f32(this + 0x328, d);
    }

    // observed: animation owner A is ticked at 16.0 and its clip list run.
    let rate = platform::read_f32(crate::platform::rel(0x8082_1548)); // 16.0
    call_f32_u32(0x802C_6C70, rate, (this + 0x20C) as u32);
    let clip_vtable = platform::read_u32(this + 0x244) as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x20C,
        handle.as_mut_ptr()
    );

    handle[0] = abi_call1!(0x8016_4B20, 3u32);
    let vtable = platform::read_u32(this + 0x294) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x294);
    abi_call2!(0x802B_E880, this + 0x294, handle.as_mut_ptr());
    call_f32_u32(0x802C_6C70, rate, (this + 0x31C) as u32);
    let clip_vtable = platform::read_u32(this + 0x354) as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x31C,
        handle.as_mut_ptr()
    );

    let mut rect_handle = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, 1u32)]);
    let holder = platform::read_u32(0x8042_A480) as usize;
    let frame = platform::read_u32(holder) as usize;
    let e = platform::read_u16(frame + 6) as f32;
    let f = platform::read_u16(frame + 4) as f32;
    let scaled = if call0_ret(0x800B_54B0) as u8 == 0 {
        f
    } else {
        call_f32_i32(0x802D_CC4C, f * platform::read_f32(0x8042_8750)) as u32 as f32
    };
    call_f32x4_u32(0x802B_F420, e, zero, zero, scaled, (this + 0x3A4) as u32);
    call_f32x4_u32(0x802B_FFF0, zero, zero, f, e, (this + 0x48C) as u32);

    // observed: colour block: 0, 0, 6000, 0, 0, 0, 0, 1, 0.
    platform::write_f32(this + 0x468, zero);
    platform::write_f32(this + 0x46C, zero);
    platform::write_f32(this + 0x470, platform::read_f32(crate::platform::rel(0x807D_0AF8))); // 6000.0
    platform::write_f32(this + 0x474, zero);
    platform::write_f32(this + 0x478, zero);
    platform::write_f32(this + 0x47C, zero);
    platform::write_f32(this + 0x480, zero);
    platform::write_f32(this + 0x484, platform::read_f32(crate::platform::rel(0x807D_0AC8))); // 1.0
    platform::write_f32(this + 0x488, zero);

    abi_call2!(0x802C_0150, this + 0x48C, rect_handle.as_ptr());
    let vtable = platform::read_u32(this + 0x3A4) as usize;
    abi_call2!(
        ptr_at(vtable + 0x28),
        this + 0x3A4,
        rect_handle.as_ptr()
    );
    let vtable = platform::read_u32(this + 0x404) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x404);
    abi_call2!(0x802B_E880, this + 0x404, rect_handle.as_ptr());
}

/// Rebuilds the world-map object's six-float bounds box and hands it to the
/// display object.
///
/// The box `+0x658..+0x66C` is seeded with the `±99999` sentinels, refreshed
/// from one position per area slot (`area->+0x33A0`), then from the area's own
/// two probe points when `0x807C13A0` is true, copied into the previous-frame
/// box `+0x670..+0x684` and handed to the display object's vtable slot `+0x28`
/// with the `150`/`300` clamps. A `±30`/`±40` clamp pass against `0x807C0C10`
/// follows, and the body ends by poking audio bank 6.
///
/// # Original
/// - Ghidra: `FUN_807bffa0` at `0x807BFFA0` (904 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bffa0_FUN_807bffa0.c`
///
/// # Arguments
/// * `this` - object; box `+0x658..+0x66C`, previous box `+0x670..+0x684`,
///   vectors `+0x688`/`+0x694`, cleared word `+0x6A0`, tail vector `+0x6A4`.
///
/// # Returns
/// `1`. The export's `void` is the `__savegprlr_26` artefact.
///
/// # Side effects
/// Writes the whole bounds block, the display object's state through its vtable,
/// the three `0x80377DC8..0x80377DD0` copies and audio bank 6.
///
/// # Safety
/// `this` must be live; the scene at `0x8042A18C` and the controller at
/// `0x8042A1A0` must be mapped and the display object must be live.
///
/// # Confidence
/// medium - the seed, the sweep, both probe paths and all ten clamps are literal;
/// `0x807C0B20`/`0x807C0330`/`0x807C13A0`/`0x807C1410`/`0x807C0C10` stay
/// address-only and are called with explicit registers.
pub unsafe fn fn_807bffa0(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let controller = platform::read_u32(0x8042_A1A0) as usize;
    let plus = platform::read_f32(crate::platform::rel(0x807D_0B30)); // 99999.0
    let minus = platform::read_f32(crate::platform::rel(0x807D_0B34)); // -99999.0
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C));

    // observed: sentinel seed of the box and of the two helper vectors.
    platform::write_f32(this + 0x658, plus);
    platform::write_f32(this + 0x65C, plus);
    platform::write_f32(this + 0x660, minus);
    platform::write_f32(this + 0x664, minus);
    platform::write_f32(this + 0x668, minus);
    platform::write_f32(this + 0x66C, plus);
    platform::write_f32(this + 0x688, plus);
    platform::write_f32(this + 0x68C, minus);
    platform::write_f32(this + 0x690, zero);
    platform::write_f32(this + 0x694, minus);
    platform::write_f32(this + 0x698, plus);
    platform::write_f32(this + 0x69C, zero);

    // observed: area record stride 0x16518, slot count at +0x33A0.
    let area = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518;
    let count = platform::read_i32(area + 0x33A0);
    for index in 0..count.max(0) as usize {
        if abi_call2!(crate::platform::rel(0x807C_0B20), this, index as u32) != 0 {
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                scene,
                index as u32
            );
            abi_call2!(crate::platform::rel(0x807C_0330), this, point.as_ptr() as u32);
        }
    }

    if abi_call1!(crate::platform::rel(0x807C_13A0), this) != 0 {
        // observed: the camera record uses the 0xBF8 stride, not 0x16518.
        let camera = scene + platform::read_i32(scene + 0x338C) as usize * 0xBF8 + 0x1A0;
        let mut origin = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x800F_1040, camera, origin.as_mut_ptr() as u32);
        abi_call2!(0x800F_1160, camera, probe.as_mut_ptr() as u32);
        abi_call2!(crate::platform::rel(0x807C_0330), this, probe.as_ptr() as u32);
        let display = platform::read_u32(controller + 0x29C) as usize;
        let kind = platform::read_u32(display + 8);
        if kind == 2 || kind == 4 {
            // observed: raw `lfs 84(r1)` / `lfs 72(r1)` - the second component
            // of each probe vector.
            platform::write_f32(this + 0x668, probe[1]);
            platform::write_f32(this + 0x65C, origin[1]);
        }
    }

    if abi_call1!(crate::platform::rel(0x807C_1410), this) != 0 {
        platform::write_f32(this + 0x668, zero);
        platform::write_f32(this + 0x65C, zero);
    }

    // observed: publish the live box into the previous-frame copy.
    platform::write_u32(this + 0x670, platform::read_u32(this + 0x658));
    platform::write_u32(this + 0x674, platform::read_u32(this + 0x65C));
    platform::write_u32(this + 0x678, platform::read_u32(this + 0x660));
    platform::write_u32(this + 0x67C, platform::read_u32(this + 0x664));
    platform::write_u32(this + 0x680, platform::read_u32(this + 0x668));
    platform::write_u32(this + 0x684, platform::read_u32(this + 0x66C));

    // observed: display object - its vtable pointer lives at `display + 4`.
    let display = platform::read_u32(controller + 0x29C) as usize;
    let vtable = platform::read_u32(display + 4) as usize;
    call_f32x2_u32x3(
        ptr_at(vtable + 0x28),
        150.0,
        300.0,
        display as u32,
        (this + 0x658) as u32,
        (this + 0x664) as u32,
    );

    platform::write_u32(this + 0x6A0, 0);
    platform::write_f32(this + 0x6A4, platform::read_f32(0x8037_7DC8));
    platform::write_f32(this + 0x6A8, platform::read_f32(0x8037_7DCC));
    platform::write_f32(this + 0x6AC, platform::read_f32(0x8037_7DD0));

    // observed: clamp pass. The last four tests are the `cror 2,0,2` /
    // `cror 2,1,2` NaN-safe idioms, i.e. `<=` and `>=` against the constants.
    let clamp = call_f32_1(crate::platform::rel(0x807C_0C10), this as u32);
    let thirty = platform::read_f32(crate::platform::rel(0x8082_15DC)); // 30.0
    let forty = platform::read_f32(crate::platform::rel(0x8082_15E0)); // 40.0
    if clamp < zero && platform::read_f32(this + 0x66C) > clamp {
        platform::write_f32(this + 0x66C, clamp - forty);
    }
    if clamp > zero && platform::read_f32(this + 0x660) < clamp {
        platform::write_f32(this + 0x660, clamp + forty);
    }
    if platform::read_f32(this + 0x658) > zero {
        platform::write_f32(this + 0x658, zero);
    }
    if platform::read_f32(this + 0x664) < zero {
        platform::write_f32(this + 0x664, zero);
    }
    if platform::read_f32(this + 0x65C) > zero {
        platform::write_f32(this + 0x65C, zero);
    }
    if platform::read_f32(this + 0x668) < zero {
        platform::write_f32(this + 0x668, zero);
    }
    if platform::read_f32(this + 0x664) <= thirty {
        platform::write_f32(this + 0x664, thirty);
    }
    if platform::read_f32(this + 0x658) >= -thirty {
        platform::write_f32(this + 0x658, -thirty);
    }
    if platform::read_f32(this + 0x66C) >= -forty {
        platform::write_f32(this + 0x66C, -forty);
    }
    if platform::read_f32(this + 0x660) <= forty {
        platform::write_f32(this + 0x660, forty);
    }

    abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 6u32);
    1
}

/// Updates the two-point trail/ribbon of a world-map object.
///
/// Lerps both trail endpoints toward a three-term position sum with the caller's
/// weight, snaps the endpoint back and releases the effect when it moved less
/// than `0.1` units, and allocates the preset-B trail effect (id `0x6D`)
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_807bec10` at `0x807BEC10` (848 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bec10_FUN_807bec10.c`
///
/// # Arguments
/// * `this` - trail owner; sources `+0x4B0..+0x4C4`, endpoints `+0x4D4..+0x4E8`,
///   previous endpoint `+0x4EC..+0x4F4`, state `+0x6A0`, offsets `+0x6A4`/`+0x730`,
///   effect handle `+0x740`.
/// * `weight` - pointer to the caller-supplied `f32` lag/snap weight.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the six endpoint floats, the three previous-endpoint copies, the effect
/// handle at `+0x740`, and allocates/releases through `0x80105440`/`0x801055D0`.
///
/// # Safety
/// `this` must be live through `+0x740`, `weight` must be readable, and
/// `0x8042A27C` must hold the world-map effect pool when the effect arms run.
///
/// # Confidence
/// medium - the arithmetic, the six stores and both branch conditions are
/// literal; `0x802BE470` is inferred to be the square-root wrapper (its export
/// is `(double)(float)thunk_FUN_802e8620()`, and the only value in `f1` is
/// `0x801C1650`'s squared distance), which makes the `0.1` test a distance test.
pub unsafe fn fn_807bec10(this: usize, weight: *const f32) {
    let t = platform::read_f32(weight as usize);
    let u = platform::read_f32(crate::platform::rel(0x807D_0AC8)) - t; // 1.0 - t

    // observed: remember the previous endpoint B before the lerp.
    platform::write_f32(this + 0x4EC, platform::read_f32(this + 0x4E0));
    platform::write_f32(this + 0x4F0, platform::read_f32(this + 0x4E4));
    platform::write_f32(this + 0x4F4, platform::read_f32(this + 0x4E8));

    // observed: 0x8082154C..0x80821554 are three zero floats in the REL `.data`.
    let zero = [
        platform::read_f32(crate::platform::rel(0x8082_154C)),
        platform::read_f32(crate::platform::rel(0x8082_1550)),
        platform::read_f32(crate::platform::rel(0x8082_1554)),
    ];
    let target_a = [
        platform::read_f32(this + 0x4B0)
            + zero[0]
            + platform::read_f32(this + 0x6A4)
            + platform::read_f32(this + 0x730),
        platform::read_f32(this + 0x4B4)
            + zero[1]
            + platform::read_f32(this + 0x6A8)
            + platform::read_f32(this + 0x734),
        platform::read_f32(this + 0x4B8)
            + zero[2]
            + platform::read_f32(this + 0x6AC)
            + platform::read_f32(this + 0x738),
    ];
    let target_b = [
        platform::read_f32(this + 0x4BC)
            + zero[0]
            + platform::read_f32(this + 0x6A4)
            + platform::read_f32(this + 0x730),
        platform::read_f32(this + 0x4C0)
            + zero[1]
            + platform::read_f32(this + 0x6A8)
            + platform::read_f32(this + 0x734),
        platform::read_f32(this + 0x4C4)
            + zero[2]
            + platform::read_f32(this + 0x6AC)
            + platform::read_f32(this + 0x738),
    ];

    // observed: single-precision lerp, `(old * u) + (target * t)`.
    platform::write_f32(
        this + 0x4D4,
        platform::read_f32(this + 0x4D4) * u + target_a[0] * t,
    );
    platform::write_f32(
        this + 0x4D8,
        platform::read_f32(this + 0x4D8) * u + target_a[1] * t,
    );
    platform::write_f32(
        this + 0x4DC,
        platform::read_f32(this + 0x4DC) * u + target_a[2] * t,
    );
    platform::write_f32(
        this + 0x4E0,
        platform::read_f32(this + 0x4E0) * u + target_b[0] * t,
    );
    platform::write_f32(
        this + 0x4E4,
        platform::read_f32(this + 0x4E4) * u + target_b[1] * t,
    );
    platform::write_f32(
        this + 0x4E8,
        platform::read_f32(this + 0x4E8) * u + target_b[2] * t,
    );

    // observed: squared distance (f64) in f1, then the float-rounded square
    // root wrapper; `fcmpu f1,f0` at 0x807BEE58 compares the double result.
    let distance_squared =
        call_u32x2_f64(0x801C_1650, (this + 0x4EC) as u32, (this + 0x4E0) as u32);
    let distance = call_f64_f64(0x802B_E470, distance_squared);

    let may_trail = platform::read_u32(this + 0x6A0) < 3; // 0x807C1470
    if distance < platform::read_f32(crate::platform::rel(0x807D_0AF0)) as f64 {
        // 0.1: snap back to the previous endpoint and release the effect.
        platform::write_f32(this + 0x4E0, platform::read_f32(this + 0x4EC));
        platform::write_f32(this + 0x4E4, platform::read_f32(this + 0x4F0));
        platform::write_f32(this + 0x4E8, platform::read_f32(this + 0x4F4));
        if may_trail && platform::read_i32(this + 0x740) >= 0 {
            abi_call2!(0x8010_55D0, platform::read_u32(0x8042_A27C), platform::read_u32(this + 0x740));
            platform::write_i32(this + 0x740, -1);
        }
    } else if may_trail && platform::read_i32(this + 0x740) < 0 {
        // observed: preset-B world-map effect pool, id 0x6D, anchored at +0x4B0.
        let handle = abi_call6!(
            0x8010_5440,
            platform::read_u32(0x8042_A27C),
            0x6Du32,
            0u32,
            this + 0x4B0,
            1u32,
            1u32
        );
        platform::write_i32(this + 0x740, handle as i32);
    }
}

/// Decrements a per-entry timer and advances one of four frame slots when it runs out.
///
/// Reads the frame index at `+0x22C`, clears the whole `+0x210..+0x21C` group's
/// `+0xBB` "selected" bit, and then re-sets one or three of them depending on the
/// decremented index and the `+0x22B` byte.
///
/// # Original
/// - Ghidra: `FUN_807be160` at `0x807BE160` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be160_FUN_807be160.c`
///
/// # Arguments
/// * `this` - owner; four child pointers at `+0x210`/`+0x214`/`+0x218`/`+0x21C`,
///   arm byte `+0x22A`, qualifier byte `+0x22B`, frame index `+0x22C`.
///
/// # Returns
/// Nothing; returns early when `+0x22A` is zero.
///
/// # Safety
/// `this` and the four child pointers must be live; each child must have a
/// writable byte at `+0xBB`.
///
/// # Confidence
/// high - the early-out, the four clears, the `index - 1 == 8` test and the three
/// conditional sets are literal. The stored bit is bit 0 of each child's `+0xBB`
/// (`rlwinm ...,0,24,30` clears it, `ori ...,1` sets it).
pub unsafe fn fn_807be160(this: usize) {
    if platform::read_u8(this + 0x22A) == 0 {
        return;
    }
    platform::write_u8(this + 0x22A, 0);

    let first = platform::read_u32(this + 0x210) as usize;
    let remaining = platform::read_u32(this + 0x22C).wrapping_sub(1);
    platform::write_u8(first + 0xBB, platform::read_u8(first + 0xBB) & 0xFE);

    for offset in [0x214usize, 0x218, 0x21C] {
        let child = platform::read_u32(this + offset) as usize;
        platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE);
    }

    if remaining as i32 == 8 {
        let child = platform::read_u32(this + 0x21C) as usize;
        platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE | 1);
        return;
    }

    let child = platform::read_u32(this + 0x210) as usize;
    platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE | 1);
    let child = platform::read_u32(this + 0x214) as usize;
    platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE | 1);
    if platform::read_u8(this + 0x22B) != 0 {
        let child = platform::read_u32(this + 0x218) as usize;
        platform::write_u8(child + 0xBB, platform::read_u8(child + 0xBB) & 0xFE | 1);
    }
}

/// Creates the world-map ribbon screen: state, layout, transforms and two ortho
/// cameras.
///
/// Decodes the parameter word `+0x04` into `+0x4A8`/`+0x4AC`, runs the state
/// body `0x807BEAF0` and the layout builder, registers the screen in the global
/// slot table, seeds the two transform pairs from the `main.dol` `u16` table at
/// `0x803504E0`, initialises the ribbon record, builds orthographic cameras `5`
/// and `6` from the per-course table at `0x80821540`, and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807be750` at `0x807BE750` (580 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be750_FUN_807be750.c`
///
/// # Arguments
/// * `screen` - the screen object; parameters `+0x04`, state `+0x604`,
///   animations `+0x20C`/`+0x31C`, colour block `+0x468..+0x488`,
///   registry id `+0x4A8`, rects `+0x6F8`/`+0x71C`/`+0x720`/`+0x730`,
///   effect handle `+0x740`.
///
/// # Returns
/// `1` - create success.
///
/// # Safety
/// `*(u32*)0x8042AF08` must be a world index in `0..=3`,
/// `*(u8*)0x8042A24D` a course id in `0..=3`, and the two slot tables
/// (`0x80821540`, `0x808215F0`) must be readable.
///
/// # Confidence
/// medium - all 145 words decode and both `main.dol` tables plus all six floats
/// are read; medium because `0x807BEAF0`, `0x807C1220`/`0x807C1380` and
/// `0x80258BD0` stay address-only.
pub unsafe fn fn_807be750(screen: usize) -> u32 {
    let params = platform::read_u32(screen + 4);
    platform::write_u32(screen + 0x4A8, params & 0xF);
    platform::write_u32(screen + 0x4AC, (params >> 4) & 0xF);

    // observed: `0x807BEAF0` is the ten-way state dispatch; it takes `screen`
    // in `r3` even though Ghidra types the call as `void f(void)`.
    abi_call1!(crate::platform::rel(0x807B_EAF0), screen);
    crate::platform::in_frame(crate::platform::rel(0x807B_EF60u32), || fn_807bef60(screen));
    abi_call3!(
        0x8010_2660,
        platform::read_u32(0x8042_A234),
        platform::read_u32(screen + 0x4A8),
        screen
    );

    // 3. transforms. The same `u16` pair feeds both pairs.
    platform::write_u32(screen + 0x20C, 1);
    let world = platform::read_u32(0x8042_AF08) as usize;
    let row = 0x8035_04E0 + world * 12;
    let x = platform::read_u16(row) as f32;
    let z = platform::read_u16(row + 2) as f32;

    platform::write_u16(screen + 0x240, platform::read_u16(screen + 0x240) | 1);
    platform::write_f32(screen + 0x214, x);
    platform::write_f32(screen + 0x218, z);
    // observed: `0x807D0AC8` is 1.0f; `0x807D0ADC` is 20000.0f.
    platform::write_f32(screen + 0x224, platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    platform::write_f32(screen + 0x228, platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    platform::write_u32(screen + 0x31C, 1);
    platform::write_u16(screen + 0x350, platform::read_u16(screen + 0x350) | 1);
    platform::write_f32(screen + 0x324, x);
    platform::write_f32(screen + 0x328, z);
    platform::write_f32(screen + 0x334, platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    platform::write_f32(screen + 0x338, platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    // 4. ribbon/trail seed. `0x80377DC8..D0` is `main.dol` BSS (zero at file
    // level) and is read as the origin triple.
    platform::write_u32(screen + 0x71C, 0);
    platform::write_f32(screen + 0x730, platform::read_f32(0x8037_7DC8));
    platform::write_f32(screen + 0x734, platform::read_f32(0x8037_7DCC));
    platform::write_f32(screen + 0x738, platform::read_f32(0x8037_7DD0));
    platform::write_u32(screen + 0x720, 0);
    platform::write_f32(screen + 0x724, 0.0);
    platform::write_f32(screen + 0x728, 0.0);
    platform::write_u32(screen + 0x72C, 2);
    platform::write_f32(screen + 0x6F8, 0.0);
    platform::write_f32(screen + 0x6FC, 0.0);

    // 5. two orthographic cameras, ids 5 and 6, from the per-course rows.
    let course = platform::read_u8(0x8042_A24D) as usize;
    let camera_a = crate::platform::rel(0x8082_1540) + course * 0x40;
    let camera_b = crate::platform::rel(0x8082_15F0) + course * 0x40;
    for i in 0..2usize {
        let mut holder = crate::platform::GuestLocal::new( [abi_call1!(0x8016_4B20, (i + 5) as u32)]);
        // observed: `0x807D0AC0` is 0.5f, so the half-extent is half the table
        // value; element 0 is 300.0 and element 1 is 170.0.
        let half = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * platform::read_f32(camera_a + 0xA8 + i * 0x20);
        let ratio = platform::read_f32(camera_a + 0xAC + i * 0x20);
        call_f32x6_u32(
            0x8025_3C70,
            half,
            -half,
            -(half * ratio),
            half * ratio,
            platform::read_f32(crate::platform::rel(0x807D_0AC8)),
            platform::read_f32(crate::platform::rel(0x807D_0AE0)),
            holder.as_ptr() as u32,
        );
        abi_call2!(0x8025_3950, holder.as_ptr() as u32, camera_b + i * 0x20);

        // observed: words +0x1C/+0x20/+0x24 of this 44-byte record are never
        // written by this body; mode 2 reads only +0x10..+0x18 and +0x28.
        let mut record = crate::platform::GuestLocal::new( [0u32; 11]);
        record[4] = platform::read_u32(camera_a + 0xBC + i * 0x20);
        record[5] = platform::read_u32(camera_a + 0xC0 + i * 0x20);
        record[6] = platform::read_u32(camera_a + 0xC4 + i * 0x20);
        record[0] = 2;
        record[10] = platform::read_u32(crate::platform::rel(0x807D_0A6C));
        abi_call2!(
            0x8025_39C0,
            holder.as_ptr() as u32,
            record.as_ptr() as u32
        );
    }

    platform::write_u32(screen + 0x740, 0xFFFF_FFFF);
    1
}

/// Tests whether `+0x6A0` equals `3`.
///
/// # Original
/// - Ghidra: `FUN_807c1470` at `0x807C1470` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1470_FUN_807c1470.c`
///
/// # Arguments
/// * `this` - object with the state word at `+0x6A0`.
///
/// # Returns
/// `1` when the word is `3`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `addi -3`, `cntlzw` and `rlwinm 27,5,31` compute `value == 3`;
/// the export's `countLeadingZeros >> 5` agrees.
pub unsafe fn fn_807c1470(this: usize) -> u32 {
    if platform::read_u32(this + 0x6A0) == 3 {
        1
    } else {
        0
    }
}

/// Stores the `1.0f32` constant at `+0x720`, `+0x724` and `+0x72C`.
///
/// # Original
/// - Ghidra: `FUN_807c1200` at `0x807C1200` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1200_FUN_807c1200.c`
///
/// # Arguments
/// * `this` - object with the three fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores and one `stfs`, all from `0x807D0AC8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the constant is exactly `1.0f32`; the dead `li r0,0` is
/// overwritten by the `lfs` and is omitted.
pub unsafe fn fn_807c1200(this: usize) {
    let bits = platform::read_u32(crate::platform::rel(0x807D_0AC8));
    platform::write_u32(this + 0x720, bits);
    platform::write_f32(this + 0x724, f32::from_bits(bits));
    platform::write_u32(this + 0x72C, bits);
}

/// Tests whether `+0x724` is exactly `0.0f32`.
///
/// # Original
/// - Ghidra: `FUN_807c1380` at `0x807C1380` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1380_FUN_807c1380.c`
///
/// # Arguments
/// * `this` - object with the float at `+0x724`.
///
/// # Returns
/// `1` when the field is `0.0`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `fcmpu`, `mfcr` and the `rlwinm` bit extract implement equality
/// against the zero constant at `0x807D0A6C`; the export agrees.
pub unsafe fn fn_807c1380(this: usize) -> u32 {
    if platform::read_f32(this + 0x724) == 0.0 {
        1
    } else {
        0
    }
}

/// Copies `+0x230` into `+0x22C` and refreshes the pane.
///
/// # Original
/// - Ghidra: `FUN_807be130` at `0x807BE130` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be130_FUN_807be130.c`
///
/// # Arguments
/// * `this` - object with the two compare words and the pane at `+0x22C`.
///
/// # Returns
/// The callee's value, or `this` when the words already match.
///
/// # Side effects
/// On a change: writes `+0x22C` and tail-calls
/// `0x800B3BE0(this + 0x22C, *(this + 0x20C), 0)`.
///
/// # Safety
/// The pane must be live.
///
/// # Confidence
/// high - the compare, the conditional return, the store and the tail branch
/// are literal.
pub unsafe fn fn_807be130(this: usize) -> u32 {
    let next = platform::read_u32(this + 0x230);
    if platform::read_u32(this + 0x22C) == next {
        return this as u32;
    }
    platform::write_u32(this + 0x22C, next);
    abi_call3!(0x800B_3BE0, this + 0x22C, platform::read_u32(this + 0x20C), 0)
}

/// Advances the `cobKoopaShip` ride animation and clears it when it completes.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first calls
/// `0x807BF560`); every other state skips straight to the tail call
/// `0x807BF5A0`. While `+0x5F4` is set the routine either drives the parameter
/// block at `+0x60C` through `0x8015F140` (fast path, gated by the byte at
/// `0x80821568` being zero) or ramps `+0x620` by `1 / (int)0x8082156C` and runs
/// the `0x807BE3D0` ease curve into `+0x60C`.
///
/// # Original
/// - Ghidra: `FUN_807bfe20` at `0x807BFE20` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfe20_FUN_807bfe20.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active flag `+0x5F4`, timer
///   `+0x604`, parameter block `+0x60C`, matrix `+0x610`, history `+0x61C`,
///   accumulator `+0x620`, ready byte `+0x624`, speed `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x624`, updates the `+0x60C` animation, and may reset the
/// five completion fields.
///
/// # Safety
/// `this` must be a live actor and `0x8042A1A0` a live render object.
///
/// # Confidence
/// high - the state gate, the two tuning paths and the completion test
/// (`abs(this[+0x60C] - 1.0) <= 1.1920929e-7`) are literal. `0x807BE3D0` takes a
/// single `f64`; the caller's dead `0.2` (`f2` at `0x807BFEAC`) is not read by
/// the callee and is dropped here.
pub unsafe fn fn_807bfe20(this: usize) {
    let context = platform::read_u32(0x8042_A1A0);
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    if platform::read_i32(this + 0x5F4) != 0 {
        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            call_f32x4_u32(
                0x8015_F140,
                1.0,
                0.05,
                0.09,
                0.03,
                (this + 0x60C) as u32,
            );
        } else {
            // observed: fctiwz turns the float at 0x8082156C into an int.
            let frames = platform::read_f32(crate::platform::rel(0x8082_156C)) as i32;
            let value = platform::read_f32(this + 0x620) + 1.0f32 / frames as f32;
            platform::write_f32(this + 0x620, value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            platform::write_f32(this + 0x60C, eased);
        }

        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        fn_8079a310(sample.as_mut_ptr() as usize, context as usize);
        call_f32_u32x3(
            0x8016_10B0,
            platform::read_f32(this + 0x60C),
            (this + 0x610) as u32,
            sample.as_mut_ptr() as u32,
            (this + 0x4BC) as u32,
        );

        let base = platform::read_f32(this + 0x61C);
        platform::write_f32(
            this + 0x5EC,
            base + platform::read_f32(this + 0x60C) * (2400.0 - base),
        );

        if (platform::read_f32(this + 0x60C) - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x604, 0);
            platform::write_i32(this + 0x5F4, 0);
            platform::write_i32(this + 0x5F0, 0);
            platform::write_u8(this + 0x624, 0);
            platform::write_i32(this + 0x608, 0);
        }
    }

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Re-seeds the world-map object's floor probe and spin state.
///
/// # Original
/// - Ghidra: `FUN_807c0d30` at `0x807C_0D30` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0d30_FUN_807c0d30.c`
///
/// # Arguments
/// * `this` - world-map object; probe words `+0x660`/`+0x66C`, previous copy
///   `+0x4B0..+0x4B8`, current copy `+0x710..+0x718`, state `+0x6B8`,
///   `+0x6F8`, `+0x6FC`, `+0x700`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits audio bank event `0x6B` through `0x80105240`, writes the state words and
/// re-arms the object through `0x807C3A70`/`0x807C3B00`/`0x807C3AF0`.
///
/// # Safety
/// `this` must be live; `0x801C1650`, `0x802BE470` and `0x807C0C10` must be
/// callable.
///
/// # Confidence
/// medium - every offset, the `0x6B` event and the three `0x807D_0AC8`/
/// `0x807D_0B38` signs are literal; `0x807C0C10` returns in `f1` and is called
/// through `call_f32_1`. The `fcmpo` at `0x807C0E44` is a plain `fcmpu`, so the
/// factor is `+1.0` when the first `0x802BE470` result exceeds the second.
pub unsafe fn fn_807c0d30(this: usize) {
    let zero = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        0x6B,
        zero.as_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) != 0 {
        platform::write_f32(this + 0x6F8, -platform::read_f32(crate::platform::rel(0x8082_1594))); // 600.0
    }

    let left = platform::read_f32(this + 0x66C);
    let right = platform::read_f32(this + 0x660);
    platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
    platform::write_u8(this + 0x700, 0);

    if left == right {
        platform::write_u32(this + 0x710, platform::read_u32(this + 0x4B0));
        platform::write_u32(this + 0x714, platform::read_u32(this + 0x4B4));
        platform::write_u32(this + 0x718, platform::read_u32(this + 0x4B8));
        platform::write_f32(this + 0x6B8, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
        return;
    }

    platform::write_f32(this + 0x6B8, call_f32_1(crate::platform::rel(0x807C_0C10), this as u32));
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        // observed: each 0x801C1650 returns a squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4BC) as u32);
        let first = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x4B0) as u32, (this + 0x4BC) as u32);
        let second = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let distance = f32_of_f32(0x802B_E470, squared);
        let factor = if first > second {
            platform::read_f32(crate::platform::rel(0x807D_0AC8)) // 1.0
        } else {
            platform::read_f32(crate::platform::rel(0x807D_0B38)) // -1.0
        };
        platform::write_u8(this + 0x700, 1);
        platform::write_f32(this + 0x6F8, factor * distance);
    }

    abi_call1!(crate::platform::rel(0x807C_3A70), platform::read_u32(crate::platform::rel(0x8083_4470)));
    if abi_call1!(crate::platform::rel(0x807C_3B00), platform::read_u32(crate::platform::rel(0x8083_4470))) != 0 {
        abi_call1!(crate::platform::rel(0x807C_3AF0), platform::read_u32(crate::platform::rel(0x8083_4470)));
    }
}

/// Smooth rational bump used by the world-map path interpolation: returns
/// `t^2 / (t^2 + r^2 + q * 2 * r * t)` for the quadratic root `t` of
/// `2*p*q - 2*p - 2*q` and falls back to a two-sample average near the
/// degenerate denominator.
///
/// # Original
/// - Ghidra: `FUN_807be230` at `0x807BE230` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be230_FUN_807be230.c`
///
/// # Arguments
/// * `param_1` - the position value; its sign is folded out and returned
///   through the `+/-1.0` multiplier.
/// * `param_2` - the curvature `q`.
///
/// # Returns
/// `(f32)(sign * value)` widened back to `f64`, i.e. the raw `fmul f1,f0,f31`
/// followed by `frsp`.
///
/// # Safety
/// Pure arithmetic; re-enters only through its own address for the
/// near-degenerate branch.
///
/// # Side effects
/// None beyond the `sqrt` helper.
///
/// # Confidence
/// high - every constant is read from `0x807D0A6C..0x807D0AB8` with
/// [`read_f64`]/`read_f32`, every `fneg` (the `F63_8` prints whose low bit
/// pattern is `40`, not the `72` `fmr` encoding) was checked against the raw
/// words, and the branch directions are the `fcmpu`/`fcmpu+cror` results Ghidra
/// prints. The recursive calls are the single-precision `fsubs`/`fadds`
/// rounded values, kept as `as f32 as f64`.
pub unsafe fn fn_807be230(param_1: f64, param_2: f64) -> f64 {
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)) as f64; // 0.0f
    let one = read_f64(crate::platform::rel(0x807D_0A70)); // 1.0
    let neg_one = read_f64(crate::platform::rel(0x807D_0A78)); // -1.0
    let two = read_f64(crate::platform::rel(0x807D_0A80)); // 2.0
    let four = read_f64(crate::platform::rel(0x807D_0A88)); // 4.0
    let epsilon = read_f64(crate::platform::rel(0x807D_0A98)); // -1e-7
    let epsilon_pos = read_f64(crate::platform::rel(0x807D_0AA0)); // +1e-7
    let epsilon_sum = read_f64(crate::platform::rel(0x807D_0AA8)); // 1.0000000116860974e-7
    let step = platform::read_f32(crate::platform::rel(0x807D_0AB0)); // 1e-6f
    let half = read_f64(crate::platform::rel(0x807D_0AB8)); // 0.5
    let none = read_f64(crate::platform::rel(0x807D_0A90)); // 0.0

    let mut p = param_1;
    let q = param_2;
    let sign = if p < zero {
        p = -p;
        neg_one
    } else {
        one
    };

    let quadratic = (two * p * q - two * p) - two * q;
    let slope = -quadratic - one;
    let discriminant = quadratic * quadratic - four * slope * p;
    let root = if discriminant > epsilon {
        call_f64_f64(0x802E_8868, discriminant)
    } else {
        none
    };

    let twice = two * slope;
    let value = if twice > epsilon_pos || twice < epsilon {
        let t = (-quadratic - root) / twice;
        let remaining = one - t;
        let sum = t * t + (remaining * remaining + q * (two * remaining * t));
        if sum > epsilon_sum {
            t * t / sum
        } else {
            none
        }
    } else {
        let low = call_f64_f64(crate::platform::rel(0x807B_E230), ((p - step as f64) as f32) as f64);
        let high = call_f64_f64(crate::platform::rel(0x807B_E230), ((p + step as f64) as f32) as f64);
        half * ((low + high) as f32 as f64)
    };

    (value * sign) as f32 as f64
}

/// Constructs the object registered at `0x8042A284` (the player class).
///
/// Runs the shared base constructor, installs vtable `0x808218C8` and the
/// three `0x80350078`-tagged sub-blocks at `+0x184`, `+0x294` and `+0x404`
/// (each a ten-word `0.0`/`10.0`/`1.0` record behind a `0x802D0CC0` /
/// `0x802BFF30` initialiser), builds the 12x4 array at `+0x6C8`, installs the
/// `+0x4F8` collision table, clears the two flags at `+0x6C0`/`+0x6C4`, and
/// publishes the huge `-100000.0`/`100000.0` bound pair.
///
/// # Original
/// - Ghidra: `FUN_807be4c0` at `0x807BE4C0` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be4c0_FUN_807be4c0.c`
///
/// # Arguments
/// * `this` - storage for the new object; the caller owns the allocation.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x802D0CC0` twice, `0x802BF3D0`, `0x802BFF30`,
/// `0x802DC9A0` and writes `0x8042A284`, the global player pointer that
/// [`fn_80768680`] and [`fn_80768590`] later read as
/// `0x8042A284 + 0x4F8`.
///
/// # Safety
/// `this` must be a live, aligned object of at least `0x744` bytes.
///
/// # Confidence
/// high - all four shared blocks, every field offset and all six float
/// constants were re-read from the raw words; `0x80834440..0x80834448` are
/// three words of this REL's own bss (copied, not invented).
pub unsafe fn fn_807be4c0(this: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor and loses its
    // `this` in the export, exactly as in fn_8075a6c0.
    abi_call1!(0x800F_5FD0, this);

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let ten = platform::read_f32(crate::platform::rel(0x807D_0ACC)); // 10.0
    let one = platform::read_f32(crate::platform::rel(0x807D_0AC8)); // 1.0

    platform::write_u32(this + 0x60, crate::platform::rel(0x8082_18C8));
    platform::write_u32(this + 0x184, 0x8035_0078);
    platform::write_f32(this + 0x1E8, zero);
    platform::write_f32(this + 0x1EC, ten);
    platform::write_f32(this + 0x1F0, zero);
    platform::write_f32(this + 0x1F4, zero);
    platform::write_f32(this + 0x1F8, zero);
    platform::write_f32(this + 0x1FC, zero);
    platform::write_f32(this + 0x200, zero);
    platform::write_f32(this + 0x204, one);
    platform::write_f32(this + 0x208, zero);
    abi_call1!(0x802D_0CC0, this + 0x20C);

    platform::write_u32(this + 0x294, 0x8035_0078);
    platform::write_f32(this + 0x2F8, zero);
    platform::write_f32(this + 0x2FC, ten);
    platform::write_f32(this + 0x300, zero);
    platform::write_f32(this + 0x304, zero);
    platform::write_f32(this + 0x308, zero);
    platform::write_f32(this + 0x30C, zero);
    platform::write_f32(this + 0x310, zero);
    platform::write_f32(this + 0x314, one);
    platform::write_f32(this + 0x318, zero);
    abi_call1!(0x802D_0CC0, this + 0x31C);

    abi_call1!(0x802B_F3D0, this + 0x3A4);

    platform::write_u32(this + 0x404, 0x8035_0078);
    platform::write_f32(this + 0x468, zero);
    platform::write_f32(this + 0x46C, ten);
    platform::write_f32(this + 0x470, zero);
    platform::write_f32(this + 0x474, zero);
    platform::write_f32(this + 0x478, zero);
    platform::write_f32(this + 0x47C, zero);
    platform::write_f32(this + 0x480, zero);
    platform::write_f32(this + 0x484, one);
    platform::write_f32(this + 0x488, zero);
    abi_call1!(0x802B_FF30, this + 0x48C);

    platform::write_f32(this + 0x4B0, zero);
    platform::write_f32(this + 0x4B4, zero);
    platform::write_f32(this + 0x4B8, one);
    // observed: the three words copied into the +0x4C8 vector are the REL's own
    // bss words at 0x80834440..0x80834448 (zero until something writes them).
    platform::write_f32(this + 0x4C8, platform::read_f32(crate::platform::rel(0x8083_4440)));
    platform::write_f32(this + 0x4CC, platform::read_f32(crate::platform::rel(0x8083_4444)));
    platform::write_f32(this + 0x4D0, platform::read_f32(crate::platform::rel(0x8083_4448)));
    platform::write_u32(this + 0x4F8, crate::platform::rel(0x8082_1938));
    platform::write_f32(this + 0x5EC, platform::read_f32(crate::platform::rel(0x807D_0AD0))); // 2400.0

    // unknown: 0x802DC9A0 constructs a 12-element array of 4-byte elements;
    // the callbacks are 0x80601E60 and 0x80601CD0, as in fn_80641d20.
    abi_call5!(
        0x802D_C9A0,
        this + 0x6C8,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0xC,
        4
    );
    platform::write_u8(this + 0x6C0, 0);
    platform::write_u32(this + 0x6C4, 0);
    platform::write_u32(this + 0x740, 0xFFFF_FFFF);
    platform::write_f32(this + 0x3EC, platform::read_f32(crate::platform::rel(0x807D_0AD4))); // -100000.0
    platform::write_f32(this + 0x3F0, platform::read_f32(crate::platform::rel(0x807D_0AD8))); // 100000.0

    platform::write_u32(0x8042_A284, this as u32);
    this
}

/// Applies the per-player stick to a cannon-style aim pair.
///
/// The `+0x1C` status word of the active pad rejects the frame with
/// `0x8019CC70([0x8042A4A8])` and result `1` when bit `0x800` or bit `0x200` is
/// set. Otherwise the horizontal step is `[0x808215B0]` (`11.0`), or `4.0` at
/// `0x807D0AF4` while `[0x8042A24D] == 6`, and the vertical step is `10.0` at
/// `0x808215AC`; `+0x6AC` moves on buttons `0x2`/`0x1` and `+0x6A4` on
/// `0x8`/`0x4`. When the two angle words `+0x66C` and `+0x660` differ, `+0x6A8`
/// is refreshed from `0x807C1130(this)`, and the `0x807C08B0(this, 0xF)`
/// classification byte is published to `[0x80834470] + 0x4FC`.
///
/// # Original
/// - Ghidra: `FUN_807c0600` at `0x807C_0600` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0600_FUN_807c0600.c`
///
/// # Arguments
/// * `this` - aim object; X `+0x6AC`, Y `+0x6A4`, angle `+0x6A8`, window
///   `+0x660`/`+0x66C`.
///
/// # Returns
/// `1` on the rejected frame, otherwise `0`.
///
/// # Side effects
/// Moves up to both aim axes, may run `0x8019CC70` and `0x807C1130`, and writes
/// one byte of the player record.
///
/// # Safety
/// `this` must be live and `[0x80429F50]` must hold the pad table with a live
/// `+4 + index*4` entry.
///
/// # Confidence
/// high - the four `rlwinm` bit tests, the two `0x800`/`0x200` reject masks, the
/// pad record chain (`[0x80429F50] + [0x8042A464]*4 + 4`), the `0x1C`/`0x14`
/// fields, the `0x807C1130` store and the `stb` to `+0x4FC` all decode
/// literally. `0x808215B0`, `0x808215AC` and `0x807D0AF4` were read out of the
/// image (`11.0`, `10.0`, `4.0`). `0x807C1130` is a void wrapper whose live `f1`
/// is the `0x807C1190` result, so it is called as an `f32` return.
pub unsafe fn fn_807c0600(this: usize) -> u32 {
    let pads = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let pad = platform::read_u32(pads + index * 4 + 4) as usize;

    let status = platform::read_u32(pad + 0x1C);
    if (status & 0x800) != 0 || (status & 0x200) != 0 {
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
        return 1;
    }

    let mut step = platform::read_f32(crate::platform::rel(0x8082_15B0)); // 11.0
    if platform::read_u8(0x8042_A24D) == 6 {
        step = platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
    }
    let buttons = platform::read_u32(pad + 0x14);

    if (buttons & 2) != 0 {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) - step);
    }
    if (buttons & 1) != 0 {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) + step);
    }
    let rise = platform::read_f32(crate::platform::rel(0x8082_15AC)); // 10.0
    if (buttons & 8) != 0 {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) - rise);
    }
    if (buttons & 4) != 0 {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) + rise);
    }

    if platform::read_f32(this + 0x660) != platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x6A8, call_f32_1(crate::platform::rel(0x807C_1130), this as u32));
    }

    let class = abi_call2!(crate::platform::rel(0x807C_08B0), this, 0xF);
    platform::write_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x4FC, class as u8);
    0
}

/// Advances the `cobKoopaShip` ride interpolation state machine.
///
/// State `0` snapshots the start pose through [`fn_807bf560`] and switches to
/// state `2` unless the saved speed `+0x5EC` is still the `2750.0` sentinel.
/// States `0` and `1` drive the parameter block at `+0x60C` with
/// `0x8015F140(1.0, 0.03, 0.07, 0.015, +0x60C)` and complete when
/// `|+0x60C - 1.0| <= FLT_EPSILON`. State `2` either runs
/// `0x8015F140(1.0, 0.05, 0.09, 0.03, +0x60C)` when the byte at `0x80821568`
/// is clear, or ramps `+0x620` by `1 / 30` and feeds the `0x807BE3D0` ease
/// curve into `+0x60C`; it then drives `0x801610B0`, republishes the speed
/// `+0x5EC = +0x61C + +0x60C * (2750.0 - +0x61C)` and runs the same completion
/// test. Every path ends in `0x807BF5A0`.
///
/// # Original
/// - Ghidra: `FUN_807bf930` at `0x807BF930` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf930_FUN_807bf930.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active word `+0x5F4`,
///   parameter block `+0x60C`, matrix `+0x610`, speed `+0x5EC`, history
///   `+0x61C`, accumulator `+0x620`, pose source `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5F4`, `+0x608`, `+0x60C` and `+0x620`, runs up to
/// three `0x8015F140`/`0x801610B0`/`0x807BE3D0` calls and the `0x807BF5A0`
/// tail.
///
/// # Safety
/// `this` must be a live actor with at least `0x624` bytes.
///
/// # Confidence
/// high - the state ladder, the `2750.0` (`0x8082155C`) sentinel, the two
/// tint tuples, the `30` (`0x8082156C`) ramp divisor and the
/// `|anim - 1.0| <= 0x807D0B10` completion folds are literal; the export
/// swaps the two `0x8015F140` argument tuples (`0x807BF9A4` and `0x807BFA78`)
/// and drops the `f2` operand of `0x80070BA0`-style calls, so the words were
/// used. The `0x807BE3D0` second argument (`0.2` at `0x807D0B20`) is loaded
/// but never read, as in the translated sibling [`fn_807bfe20`].
pub unsafe fn fn_807bf930(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
        if platform::read_f32(this + 0x5EC) != 2750.0 {
            platform::write_i32(this + 0x608, 2);
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }
    } else if state == 2 {
        if platform::read_i32(this + 0x5F4) == 0 {
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }

        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            call_f32x4_u32(0x8015_F140, 1.0, 0.05, 0.09, 0.03, (this + 0x60C) as u32);
        } else {
            // observed: fctiwz truncates the 30.0 at 0x8082156C to an int.
            let frames = platform::read_f32(crate::platform::rel(0x8082_156C)) as i32;
            let value = platform::read_f32(this + 0x620) + 1.0 / frames as f32;
            platform::write_f32(this + 0x620, value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            platform::write_f32(this + 0x60C, eased);
        }

        let anim = platform::read_f32(this + 0x60C);
        call_f32_u32x3(
            0x8016_10B0,
            anim,
            (this + 0x610) as u32,
            platform::read_u32(this + 0x5F4),
            (this + 0x4BC) as u32,
        );
        let base = platform::read_f32(this + 0x61C);
        platform::write_f32(this + 0x5EC, base + anim * (2750.0 - base));
        if (anim - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x5F4, 0);
        }
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    // State 0 with the untouched sentinel speed, and state 1.
    if platform::read_i32(this + 0x5F4) != 0 {
        call_f32x4_u32(0x8015_F140, 1.0, 0.03, 0.07, 0.015, (this + 0x60C) as u32);
        call_f32_u32x3(
            0x8016_10B0,
            platform::read_f32(this + 0x60C),
            (this + 0x610) as u32,
            platform::read_u32(this + 0x5F4),
            (this + 0x4BC) as u32,
        );
        if (platform::read_f32(this + 0x60C) - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_i32(this + 0x5F4, 0);
        }
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Runs one frame of the world-map aim object's eight-state machine.
///
/// The state word is `+0x6A0`. State `0` seeds the three floats at
/// `+0x6B0..+0x6B8` from `0x80377DC8..0x80377DD0` and arms the object through
/// [`fn_807c0d30`]. State `1` waits for `0x807C0EB0(this)`, state `2` waits
/// until the five bytes `+0x511..+0x515` of the singleton at `0x80834470` are
/// all clear (publishing `0xF` to its `+0x4FC` byte every frame), state `3`
/// clears `+0x604` and waits for `0x807C0600(this)`, then runs `0x807C0FD0(this)`.
/// State `4` waits for `0x807C10A0(this)`, derives the tolerance `+0x73C` from
/// the aim-vector length, resets the manager through `0x807C3A10`/`0x807C3A90`
/// and advances. State `5` waits for `0x807C07A0(this)` and loads the `20`-frame
/// delay `+0x720`; state `6` counts it down and advances when it reaches zero
/// and `+0x511` is clear; state `7` reports completion.
///
/// # Original
/// - Ghidra: `FUN_807c0400` at `0x807C_0400` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0400_FUN_807c0400.c`
///
/// # Arguments
/// * `this` - aim object (`+0x6A0` state, `+0x6A4..+0x6AC` aim vector,
///   `+0x604`, `+0x6FC`, `+0x720` delay, `+0x73C` tolerance).
///
/// # Returns
/// `1` in state `7`, otherwise `0`.
///
/// # Side effects
/// Writes the state and aim words, the manager byte `+0x4FC`, and calls
/// [`fn_807c0d30`], `0x807C0EB0`, [`fn_807c0600`], `0x807C0FD0`,
/// `0x807C10A0`, `0x801C14C0`, `0x807C07A0`, [`fn_807c3a10`] and
/// [`fn_807c3a90`].
///
/// # Safety
/// `this` must be live and `[0x80834470]` must point to the live manager.
///
/// # Confidence
/// high - the jump table at `0x808218A4` maps indices `0..7` onto
/// `0x807C043C`, `0x807C046C`, `0x807C0484`, `0x807C04D4`, `0x807C04FC`,
/// `0x807C0570`, `0x807C0590`, `0x807C05D0`, matching the eight arms; every
/// offset, constant and call target was read from the raw words. `0x807C0AC4`
/// is `2.0`, `0x807D0A6C` is `0.0`, and the flag byte `0x808215E4` is read at
/// runtime.
pub unsafe fn fn_807c0400(this: usize) -> u32 {
    let state = platform::read_u32(this + 0x6A0);
    match state {
        0 => {
            // observed: the three floats come from the main-DOL vector.
            platform::write_f32(this + 0x6B0, platform::read_f32(0x8037_7DC8));
            platform::write_f32(this + 0x6B4, platform::read_f32(0x8037_7DCC));
            platform::write_f32(this + 0x6B8, platform::read_f32(0x8037_7DD0));
            crate::platform::in_frame(crate::platform::rel(0x807C_0D30u32), || fn_807c0d30(this));
            platform::write_u32(this + 0x6A0, 1);
            0
        }
        1 => {
            if abi_call1!(crate::platform::rel(0x807C_0EB0), this) != 0 {
                platform::write_u32(this + 0x6A0, 2);
            }
            0
        }
        2 => {
            let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            // observed: a byte-wise OR of `+0x511..+0x515`.
            let busy = platform::read_u8(manager + 0x511)
                | platform::read_u8(manager + 0x512)
                | platform::read_u8(manager + 0x513)
                | platform::read_u8(manager + 0x514)
                | platform::read_u8(manager + 0x515);
            if busy == 0 {
                platform::write_u32(this + 0x6A0, 3);
            }
            platform::write_u8(manager + 0x4FC, 0xF);
            0
        }
        3 => {
            platform::write_u32(this + 0x604, 0);
            if crate::platform::in_frame(crate::platform::rel(0x807C_0600u32), || fn_807c0600(this)) != 0 {
                platform::write_u32(this + 0x6A0, 4);
                abi_call1!(crate::platform::rel(0x807C_0FD0), this);
            }
            0
        }
        4 => {
            if abi_call1!(crate::platform::rel(0x807C_10A0), this) != 0 {
                // observed: `0x801C14C0` returns the f32 length of the
                // three-float vector at `+0x6A4`.
                let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
                let mut ratio = (platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
                    * platform::read_f32(this + 0x6FC)
                    / length)
                    .abs();
                if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
                    ratio = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
                }
                platform::write_f32(this + 0x73C, ratio);
                let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                fn_807c3a10(manager);
                fn_807c3a90(manager);
                platform::write_u32(this + 0x6A0, 5);
            }
            0
        }
        5 => {
            if abi_call1!(crate::platform::rel(0x807C_07A0), this) != 0 {
                platform::write_u32(this + 0x720, 0x14);
                platform::write_u32(this + 0x6A0, 6);
            }
            0
        }
        6 => {
            if platform::read_i32(this + 0x720) > 0 {
                platform::write_i32(this + 0x720, platform::read_i32(this + 0x720) - 1);
            }
            if platform::read_i32(this + 0x720) == 0
                && platform::read_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x511) == 0
            {
                platform::write_u32(this + 0x6A0, 7);
            }
            0
        }
        7 => 1,
        _ => 0,
    }
}

/// Returns 1 when the boss/level probe fails or the world id is 3 or 5.
///
/// # Original
/// - Ghidra: `FUN_807c13a0` at `0x807C13A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c13a0_FUN_807c13a0.c`
///
/// # Arguments
/// * `this` - object forwarded unchanged to `0x807C0A80`.
///
/// # Returns
/// `1` when `0x807C0A80(this)` returns 0, or when the byte at `0x8042A24D`
/// equals the word at `0x807D0B40` (=3) or `0x807D0B44` (=5); otherwise `0`.
///
/// # Side effects
/// Calls `0x807C0A80(this)`, which scans the `0x16518`-stride scene records.
///
/// # Safety
/// `this` must be valid for `0x807C0A80`; the scene manager global at
/// `0x8042A18C` must hold a live object.
///
/// # Confidence
/// high - the `beq` guard, the `lbz`/`cmp` pairs and both table words are
/// literal; the caller `fn_807bffa0` confirms the single `r3` argument.
pub unsafe fn fn_807c13a0(this: usize) -> u32 {
    if abi_call1!(crate::platform::rel(0x807C_0A80), this) == 0 {
        return 1;
    }
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B40)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B44)) {
        return 1;
    }
    0
}

/// Returns 1 when the world id at `0x8042A24D` is 0, 2, 3 or 4.
///
/// # Original
/// - Ghidra: `FUN_807c1410` at `0x807C1410` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1410_FUN_807c1410.c`
///
/// # Arguments
/// * `_this` - unused; the caller (`fn_807bffa0`) passes the object in `r3` but
///   the body only reads the global world byte.
///
/// # Returns
/// `1` on a match against any of the four words at `0x807D0B48..0x807D0B54`
/// (0, 2, 3, 4), otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements; the global is always mapped.
///
/// # Confidence
/// high - four `lbz`/`cmp`/`bclr` early-outs and the `4c820020` `bclr` tail are
/// literal.
pub unsafe fn fn_807c1410(_this: usize) -> u32 {
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B48)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B4C)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B50)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B54)) {
        return 1;
    }
    0
}

/// Finishes the world-select pane switch when both pending flags are set.
///
/// # Original
/// - Ghidra: `FUN_807be070` at `0x807B_E070` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be070_FUN_807be070.c`
///
/// # Arguments
/// * `this` - world-select owner; pending bytes `+0x228`/`+0x229`, layout
///   sub-object `+0x70`, layout vtable word `+0x78`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Only when both `+0x228` and `+0x229` are non-zero: refreshes the pane index
/// through [`fn_807be130`], re-arms the four child panes through
/// [`fn_807be160`], resets the layout through `0x800C9560(this + 0x70)` and then
/// calls the layout vtable's `+0x10` slot with receiver `this + 0x70`.
///
/// # Safety
/// `this` and the `+0x70` layout must be live with a readable `+0x78` vtable.
///
/// # Confidence
/// high - both gate bytes, the three call targets, the `addi r3,r31,0x70` /
/// `lwz r12,0x78` / `lwz r12,0x10` chain and the `li r3,1` epilogue are literal;
/// the `+0x70`/`+0x78` receiver/vtable split matches [`fn_8061b450`].
pub unsafe fn fn_807be070(this: usize) -> u32 {
    if platform::read_u8(this + 0x228) != 0 && platform::read_u8(this + 0x229) != 0 {
        fn_807be130(this);
        fn_807be160(this);
        // unknown: 0x800C9560 resets/recalculates the NW4R layout at +0x70.
        abi_call1!(0x800C_9560, this + 0x70);
        // observed: the vtable pointer is read at +0x78 but the receiver is +0x70.
        let layout_vtable = ptr_at(this + 0x78);
        abi_call1!(ptr_at(layout_vtable + 0x10), this + 0x70);
    }
    1
}

/// Recomputes the player's aim offset from the current display mode.
///
/// # Original
/// - Ghidra: `FUN_807c1130` at `0x807C_1130` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1130_FUN_807c1130.c`
///
/// # Arguments
/// * `this` - player; frame position `+0x6AC`.
///
/// # Returns
/// The [`fn_807c1190`] interpolation for `trunc(this + 0x6AC)` in `f1`, or `0.0`
/// (`0x807D0A6C`) when the display mode is not `1`, `2` or `4`.
///
/// # Side effects
/// None; reads the mode word at `[0x8042A1A0] + 0x29C + 8` and the `+0x6AC`
/// float only.
///
/// # Safety
/// `[0x8042A1A0]` and its `+0x29C` display object must be live; `this` must
/// expose the `0x65C..0x66C` floats used by [`fn_807c1190`].
///
/// # Confidence
/// high - the mode chain, the `blt`/`bng`/`bne` combination
/// (`1..=2` or `4`), the `lfs 0x6AC` + `fctiwz` + `lwz` low-word truncation and
/// the `bl 0x807C1190` are literal. The export types the function `void`; the
/// live `f1` after the `bl` is the callee result, which is why
/// [`fn_807c0600`] consumes it through `call_f32_1`.
pub unsafe fn fn_807c1130(this: usize) -> f32 {
    let display = ptr_at(ptr_at(0x8042_A1A0) + 0x29C);
    let kind = platform::read_u32(display + 8);
    if (1..=2).contains(&kind) || kind == 4 {
        // observed: `fctiwz` - round toward zero into the 32-bit GPR.
        let frame = platform::read_f32(this + 0x6AC) as i32;
        return fn_807c1190(this, frame as u32);
    }
    0.0 // observed: 0x807D0A6C
}

/// Interpolates one of the player's aim floats from a frame count.
///
/// # Original
/// - Ghidra: `FUN_807c1190` at `0x807C_1190` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1190_FUN_807c1190.c`
///
/// # Arguments
/// * `this` - player; window `+0x660`/`+0x66C`, output range `+0x65C`/`+0x668`.
/// * `frame` - frame counter, converted through the `xoris`/`0x4330` ladder.
///
/// # Returns
/// `0.0` when `+0x66C == +0x660`; otherwise
/// `+0x65C + ((frame - +0x660) / (+0x66C - +0x660)) * (+0x668 - +0x65C)` in `f1`.
///
/// # Side effects
/// None; leaf, no stores.
///
/// # Safety
/// `this` must expose the six floats.
///
/// # Confidence
/// high - the `lfs 0xA6C = 0.0` seed, the `fcmpu cr0,f1,f5` `beq` guard, the
/// `xoris 0x8000`/`0x4330`/`fsubs` signed-integer conversion and the
/// `fsubs`/`fdivs`/`fmuls`/`fadds` sequence in instruction order are literal.
/// The export types the result `double`; the arithmetic is single precision and
/// `f1` is the return register.
pub unsafe fn fn_807c1190(this: usize, frame: u32) -> f32 {
    let start = platform::read_f32(this + 0x660);
    let span = platform::read_f32(this + 0x66C) - start;
    if span == 0.0 {
        return 0.0; // observed: 0x807D0A6C
    }
    let low = platform::read_f32(this + 0x65C);
    // observed: `xoris`/`0x4330` ladder = `(i32)frame as f32`.
    let ratio = (frame as i32 as f32 - start) / span;
    low + ratio * (platform::read_f32(this + 0x668) - low)
}

/// Starts the frame-counter ramp-down of the per-frame aim speed.
///
/// # Original
/// - Ghidra: `FUN_807c1330` at `0x807C_1330` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1330_FUN_807c1330.c`
///
/// # Arguments
/// * `this` - player; speed `+0x724`, step `+0x728`, mode `+0x72C`.
///
/// # Returns
/// Nothing (`f1` holds the `60.0` conversion; no caller consumes it).
///
/// # Safety
/// `this` must expose the three words.
///
/// # Side effects
/// Writes mode `1` to `+0x72C` and `+0x724 / 60.0` to `+0x728`, so the
/// [`fn_807c1220`] mode-1 arm subtracts one sixtieth of the current speed per
/// frame and returns to `0.0` after about 60 frames.
///
/// # Confidence
/// high - the `li r0,1` store to `+0x72C`, the `lfs 0x724` / `lfd`+`fsubs` 60.0
/// conversion of the `lha` at `0x808215D8` (= `60`), the `fdivs` and the
/// `stfs 0x728` are literal, as is the `0x807C1220` mode-1 consumer.
pub unsafe fn fn_807c1330(this: usize) {
    platform::write_u32(this + 0x72C, 1);
    // observed: `lha 0x98(0x80821540)` = s16 60 at 0x808215D8.
    platform::write_f32(this + 0x728, platform::read_f32(this + 0x724) / 60.0);
}

/// Symmetric easing curve that mirrors `t` about `0.5` and blends through
/// [`fn_807be230`].
///
/// # Original
/// - Ghidra: `FUN_807be3d0` at `0x807BE3D0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be3d0_FUN_807be3d0.c`
///
/// # Arguments
/// * `t` - progress value in `0..=1` (`f1`, single precision).
/// * `q` - curvature forwarded untouched in `f2` to [`fn_807be230`]. It is a
///   genuine second parameter, which is why the Ghidra export only shows one:
///   neither branch writes `f2` before the `bl`, so it is the caller's value.
///
/// # Returns
/// `blend * (1.0 - s) + t * s` where `s` is the mirrored argument of the
/// easing kernel and `blend` is `0.5 * g(s)` below `0.5`, or
/// `0.5 + 0.5 * (1.0 - g(s))` at and above `0.5`.
///
/// # Side effects
/// None; both kernel calls are pure.
///
/// # Safety
/// Pure arithmetic. The `f2` hand-off means callers must supply `q` (the shipped
/// site `0x807BFECC` loads `[0x808215F8]`, which is `0.0`).
///
/// # Confidence
/// high - the branch is `fcmpo f1,0.5` followed by `bge`, the constants are the
/// three pool words `0x807D0AC0 = 0.5`, `0x807D0AC4 = 2.0`,
/// `0x807D0AC8 = 1.0`, and every `fmuls`/`fsubs`/`fadds` field was re-read as
/// single-precision. The trailing `fmr f30,f1` keeps the original `t` for the
/// `t * s` term.
pub unsafe fn fn_807be3d0(t: f32, q: f32) -> f32 {
    let half = platform::read_f32(crate::platform::rel(0x807D_0AC0)); // 0.5
    let two = platform::read_f32(crate::platform::rel(0x807D_0AC4)); // 2.0
    let one = platform::read_f32(crate::platform::rel(0x807D_0AC8)); // 1.0

    let (scaled, blend) = if half <= t {
        let scaled = two * (one - t);
        let eased = crate::platform::in_frame(crate::platform::rel(0x807B_E230u32), || fn_807be230(scaled as f64, q as f64)) as f32;
        (scaled, half + half * (one - eased))
    } else {
        let scaled = two * t;
        let eased = crate::platform::in_frame(crate::platform::rel(0x807B_E230u32), || fn_807be230(scaled as f64, q as f64)) as f32;
        (scaled, half * eased)
    };
    blend * (one - scaled) + t * scaled
}

/// Releases the `+0x6C8` array, the `+0x158`/`+0x13C` handles and the object
/// itself, optionally freeing the allocation.
///
/// # Original
/// - Ghidra: `FUN_807be6b0` at `0x807BE6B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be6b0_FUN_807be6b0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and returned unchanged.
/// * `flag` - when greater than `0`, the storage is released through
///   `0x80162920`. `ble` at `0x807BE728` skips the call for `flag <= 0`.
///
/// # Returns
/// `this`, so the caller can chain `delete`-style helpers.
///
/// # Side effects
/// Clears the global word `0x8042A284`, runs the array destructor
/// `0x802DCA98(this + 0x6C8, 0x80601CD0, 12, 4)` (twelve elements of four
/// bytes), invalidates both handles with `-1`
/// (`0x8016A340(this + 0x158, -1)`, `0x8016A780(this + 0x13C, -1)`), and calls
/// `0x800F2770(this, 0)`.
///
/// # Safety
/// `this` must be a live object of this class when non-zero; the `+0x6C8`
/// array must hold twelve constructed four-byte elements.
///
/// # Confidence
/// high - the only merge is the second `cmpwi r30,0`, which re-tests the same
/// register already proven non-zero at `0x807BE6B8`, so it is folded; the
/// destructor arguments `12`/`4` are the literal `li r5,12` / `li r6,4`.
pub unsafe fn fn_807be6b0(this: usize, flag: i32) -> usize {
    if this == 0 {
        return this;
    }
    platform::write_u32(0x8042_A284, 0);
    abi_call4!(0x802D_CA98, this + 0x6C8, crate::platform::rel(0x8060_1CD0u32), 12, 4);
    // observed: the second `cmpwi r30,0` at 0x807BE6F8 re-tests `this`, which the
    // entry guard already proved non-zero, so its body is unconditional here.
    abi_call2!(0x8016_A340, this + 0x158, 0xFFFF_FFFFu32);
    abi_call2!(0x8016_A780, this + 0x13C, 0xFFFF_FFFFu32);
    abi_call2!(0x800F_2770, this, 0);
    if flag > 0 {
        abi_call1!(0x8016_2920, this);
    }
    this
}

/// Formats the `+0x4A8` record plus the constant record `1` into `+0x4F8`.
///
/// # Original
/// - Ghidra: `FUN_807bea40` at `0x807BEA40` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bea40_FUN_807bea40.c`
///
/// # Arguments
/// * `this` - object owning the record word `+0x4A8` and the destination block
///   `+0x4F8`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Builds a two-word record from `0x80164B20([this+0x4A8])` and
/// `0x80164B20(1)`, optionally re-binds both words through `0x80253E20` when
/// `0x8024D5D0()`'s `+0x18` byte is non-zero, renders them into the local
/// 60-byte block with `0x802540B0`, and passes that block to
/// `0x800FE030(16.0, [0x8043A0F4], 1.0, 20000.0, this + 0x4F8, block)`.
///
/// # Safety
/// `this` must be live; `0x80164B20`, `0x80253E20`, `0x802540B0` and
/// `0x800FE030` must be the matching library routines.
///
/// # Confidence
/// high - the record is written at `r1+0xC` then `r1+0x8`, both `0x80253E20`
/// sites take `r4 = 0x801BDEE0()` and the matching half of the pair, and the
/// four `lfs` operands are `0x80821548 = 16.0`, `[0x8043A0F4]` (main.dol
/// global), `0x807D0AC8 = 1.0` and `0x807D0ADC = 20000.0`. The frame is
/// `0x50` bytes: pair at `r1+0x8`, 60-byte scratch at `r1+0x10`.
pub unsafe fn fn_807bea40(this: usize) -> u32 {
    // observed: `r1+0x8` / `r1+0xC` are the two record words and `r1+0x10` is the
    // 60-byte render buffer that `0x802540B0` fills; all three are contiguous.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 17]);
    let base = scratch.as_mut_ptr();

    scratch[1] = abi_call1!(0x8016_4B20, platform::read_u32(this + 0x4A8));
    scratch[0] = abi_call1!(0x8016_4B20, 1);

    let state = call0_ret(0x8024_D5D0) as usize;
    if platform::read_u8(state + 0x18) != 0 {
        abi_call2!(0x8025_3E20, base.add(1) as u32, call0_ret(0x801B_DEE0));
        abi_call2!(0x8025_3E20, base as u32, call0_ret(0x801B_DEE0));
    }
    abi_call2!(0x8025_40B0, base.add(1) as u32, base.add(2) as u32);

    call_f32x4_u32x2(
        0x800F_E030,
        platform::read_f32(crate::platform::rel(0x8082_1548)), // 16.0
        platform::read_f32(0x8042_A0F4), // main.dol global
        platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_0ADC)), // 20000.0
        (this + 0x4F8) as u32,
        base.add(2) as u32,
    );
    1
}

/// Re-samples the ride pose on a fresh state and always runs the tail update.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first snapshots the
/// start pose through [`fn_807bf560`]); every other state skips the body and
/// runs only the tail call `0x807BF5A0`. The body resolves the shared context
/// object from `0x8042A1A0` and samples its `+0x29C` record twice through
/// [`fn_8079a310`] and [`fn_8079a330`], publishing the first sample to
/// `+0x4BC..+0x4C4` and the second to `+0x634..+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_807bf6b0` at `0x807B_F6B0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf6b0_FUN_807bf6b0.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, position `+0x4BC..+0x4C4`,
///   second sample `+0x634..+0x63C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_807bf560`] on state `0`, writes the two three-word samples, and
/// always calls `0x807BF5A0(this)` (not yet translated; it is the family's
/// per-frame update).
///
/// # Safety
/// `this` must be a live actor with at least `0x640` writable bytes and
/// `0x8042A1A0` must hold a live context object whose `+0x29C` record is live.
///
/// # Confidence
/// high - the two-state gate, both sample calls (`&local, context` in `r3`/`r4`)
/// and the six word stores are literal; the shared tail is unconditional on the
/// `beq` at `0x807BF6E0`, exactly as `fn_807bfe20` models it.
pub unsafe fn fn_807bf6b0(this: usize) {
    let context = platform::read_u32(0x8042_A1A0);
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    let mut pose = crate::platform::GuestLocal::new( [0u32; 3]);
    fn_8079a310(pose.as_mut_ptr() as usize, context as usize);
    platform::write_u32(this + 0x4BC, pose[0]);
    platform::write_u32(this + 0x4C0, pose[1]);
    platform::write_u32(this + 0x4C4, pose[2]);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    fn_8079a330(sample.as_mut_ptr() as usize, context as usize);
    platform::write_u32(this + 0x634, sample[0]);
    platform::write_u32(this + 0x638, sample[1]);
    platform::write_u32(this + 0x63C, sample[2]);

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Integrates the two position triples by the pending step and clears the step.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first arms the ride
/// through [`fn_807bf560`]); every other state returns immediately. The body
/// adds the pending step `+0x5F8..+0x600` to both the `+0x4B0..+0x4B8` and the
/// `+0x4BC..+0x4C4` triples, then resets the step from the zero vector
/// `0x80377DC8..0x80377DD0`.
///
/// # Original
/// - Ghidra: `FUN_807bfb20` at `0x807B_FB20` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfb20_FUN_807bfb20.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, previous position
///   `+0x4B0..+0x4B8`, current position `+0x4BC..+0x4C4`, pending step
///   `+0x5F8..+0x600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_807bf560`] on state `0` and writes six floats plus the three-word
/// step.
///
/// # Safety
/// `this` must be a live actor with at least `0x604` writable bytes.
///
/// # Confidence
/// high - the six `fadds` pairs, the three reset loads from
/// `0x80377DC8..0x80377DD0` (the family's zero vector, a `main.dol` cell copied
/// as raw words because its value is not in the REL image) and the early
/// `bclr` for the other states are literal.
pub unsafe fn fn_807bfb20(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        return;
    }

    let dx = platform::read_f32(this + 0x5F8);
    let dy = platform::read_f32(this + 0x5FC);
    let dz = platform::read_f32(this + 0x600);

    platform::write_f32(this + 0x4B0, platform::read_f32(this + 0x4B0) + dx);
    platform::write_f32(this + 0x4B4, platform::read_f32(this + 0x4B4) + dy);
    platform::write_f32(this + 0x4B8, platform::read_f32(this + 0x4B8) + dz);
    platform::write_f32(this + 0x4BC, platform::read_f32(this + 0x4BC) + dx);
    platform::write_f32(this + 0x4C0, platform::read_f32(this + 0x4C0) + dy);
    platform::write_f32(this + 0x4C4, platform::read_f32(this + 0x4C4) + dz);

    platform::write_u32(this + 0x5F8, platform::read_u32(0x8037_7DC8));
    platform::write_u32(this + 0x5FC, platform::read_u32(0x8037_7DCC));
    platform::write_u32(this + 0x600, platform::read_u32(0x8037_7DD0));
}

/// Repeats the scene tag probe until it succeeds or the record's count runs out.
///
/// Resolves the active stage record `scene + scene[+0x338C] * 0x16518` from the
/// scene singleton `0x8042A18C` and calls `0x807C09B0` at most
/// `record[+0x33A0]` times, returning `1` at the first non-zero result and `0`
/// once the counter reaches the bound. `0x807C09B0` loads its own scene name and
/// the four-entry tag table at `0x8082152C`, and overwrites `r3`/`r4` before
/// using them (`lis r3,0x1` at `0x807C09C8`), so the two forwarded arguments are
/// dead at the call but are still passed to match the C.
///
/// # Original
/// - Ghidra: `FUN_807c0a80` at `0x807C_0A80` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0a80_FUN_807c0a80.c`
///
/// # Arguments
/// * `this` - forwarded unchanged to `0x807C09B0`.
///
/// # Returns
/// `1` as soon as `0x807C09B0` returns non-zero, otherwise `0`.
///
/// # Side effects
/// Up to `record[+0x33A0]` calls to `0x807C09B0`; no stores of its own.
///
/// # Safety
/// `0x8042A18C` must hold the live scene manager and its `+0x338C` index must
/// select a live record.
///
/// # Confidence
/// high - the `lis 0x1`/`addi 0x6518` stride product, the `+0x33A0` bound and
/// the unsigned `blt` back edge at `0x807C0AF0` are literal; the dead arguments
/// are proven from the callee's first six words.
pub unsafe fn fn_807c0a80(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let record = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518;
    let count = platform::read_i32(record + 0x33A0);

    let mut index = 0i32;
    while index < count {
        if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || fn_807c09b0(this as u32, index as u32)) != 0 {
            return 1;
        }
        index += 1;
    }
    0
}

/// Steps the aim parameter and reports when it has stopped changing.
///
/// Returns `1` immediately while the 3D-mode byte `0x808215E4` is clear.
/// Otherwise it advances `+0x6F8` with `0x8015F140(value, 0.4, 100.0, 0.5,
/// &+0x6FC)`; when the produced `+0x6FC` equals the old `+0x6F8` the routine
/// writes `0.0` into `+0x6F8` and returns `1`, else it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c10a0` at `0x807C_10A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c10a0_FUN_807c10a0.c`
///
/// # Arguments
/// * `this` - the world-map aim object; the parameter lives at `+0x6F8` and the
///   scratch result at `+0x6FC`.
///
/// # Returns
/// `1` when the 3D mode is off or the step produced no change, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` call that writes `+0x6FC`, and the `0.0` reset of `+0x6F8`.
///
/// # Safety
/// `this` must be live; `0x8015F140` must be callable.
///
/// # Confidence
/// high - the `lbz` gate, the `f1..f4` tuple `(+0x6F8, 0.4, 100.0, 0.5)` read
/// from `0x80821598..0x808215A0`, the `r3` output pointer `+0x6FC` and the
/// `fcmpu`/`bne` pair at `0x807C10F0` are literal; the reset word is
/// `0x807D0A6C` (= `0.0`), copied as a raw float load/store.
pub unsafe fn fn_807c10a0(this: usize) -> u32 {
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        return 1;
    }

    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(this + 0x6F8),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if platform::read_f32(this + 0x6FC) == platform::read_f32(this + 0x6F8) {
        platform::write_f32(this + 0x6F8, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Mounts the `worldSelectMapGuide` archive and binds its panes.
///
/// Opens the archive accessor through `0x800C8CB0`; when it succeeds, loads
/// `worldSelectMapGuide_01.brlyt` through layout slot `+0x14`, binds the
/// `inWindow` animation set, the `A00_guide` pane animation set, the
/// `T_worldNum_00` text pane, the four `P_pochi_00` panes, the two
/// `N_wCCGuide_00` panes and the `T_titleWorld_00` group. The pane handle is
/// stored at `+0x208`.
///
/// # Original
/// - Ghidra: `FUN_807bdf20` at `0x807B_DF20` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bdf20_FUN_807bdf20.c`
/// - Raw words: `lis 0x8082` / `addi 0x12E8` gives the string base
///   `0x808212E8`, so the six table arguments are `+0x158`, `+0x184`, `+0x58`,
///   `+0x70`, `+0x88`, `+0xC0`, `+0xE8` and `+0x140` into that block; the two
///   word arguments are `0x807D0A48` and `0x807D0A50`; the layout vtable is at
///   `+0x78` (slot `+0x14`), not at offset `0`.
///
/// # Arguments
/// * `this` - the world-select map-guide object; NW4R layout at `+0x70` with
///   its vtable word at `+0x78`, pane handle `+0x208`, text handles
///   `+0x20C`/`+0x210`/`+0x220`.
///
/// # Returns
/// `true` when the archive accessor was created, `false` otherwise.
///
/// # Side effects
/// Creates the accessor, loads the `.brlyt`, binds four animation/pane sets and
/// writes `+0x208`, `+0x20C`, `+0x210` and `+0x220`.
///
/// # Safety
/// `this` must be a live object whose layout at `+0x70` is constructible and
/// whose vtable word at `+0x78` is valid; the course archive must be mounted.
///
/// # Confidence
/// high - the guard, the `+0x78` vtable indirection, the six `abi_call`
/// argument tuples and the single `stw 0x208` are literal; the resource names
/// are taken from the export's symbol annotations.
pub unsafe fn fn_807bdf20(this: usize) -> bool {
    let loaded = abi_call3!(0x800C_8CB0, this + 0x70, crate::platform::rel(0x8082_1440u32), 0);
    if loaded != 0 {
        // observed: layout vtable word at +0x78, slot +0x14 loads the .brlyt.
        let layout_vtable = platform::read_u32(this + 0x78) as usize;
        let load_layout = platform::read_u32(layout_vtable + 0x14) as usize;
        abi_call3!(load_layout, this + 0x70, crate::platform::rel(0x8082_146Cu32), 0);
        // observed: worldSelectMapGuide_01_inWindow set (2 entries).
        abi_call3!(0x800C_8FB0, this + 0x70, crate::platform::rel(0x8082_1340u32), 2);
        // observed: A00_guide pane-animation table (2 entries).
        abi_call4!(0x800C_90F0, this + 0x70, crate::platform::rel(0x8082_1358u32), crate::platform::rel(0x807D_0A48u32), 2);
        let pane = abi_call1!(0x8000_7220, this + 0x70);
        platform::write_u32(this + 0x208, pane);
        // observed: T_worldNum_00 text pane (1 entry).
        abi_call4!(0x800C_8EB0, this + 0x70, crate::platform::rel(0x8082_1370u32), this + 0x20C, 1);
        // observed: P_pochi_00 panes (4 entries).
        abi_call4!(0x800C_8E40, this + 0x70, crate::platform::rel(0x8082_13A8u32), this + 0x210, 4);
        // observed: N_wCCGuide_00 panes (2 entries).
        abi_call4!(0x800C_8D60, this + 0x70, crate::platform::rel(0x8082_13D0u32), this + 0x220, 2);
        // observed: T_titleWorld_00 group (3, 6).
        abi_call5!(0x800C_8F20, this + 0x70, crate::platform::rel(0x8082_1428u32), crate::platform::rel(0x807D_0A50u32), 3, 6);
    }
    loaded != 0
}

/// Dispatches the world-map ride's per-state body, then updates the trail.
///
/// The state word `+0x604` selects one of ten bodies (states `3` and `4` are
/// swapped relative to their source order - the jump table at `0x8082187C`
/// maps `3` to `0x807BFB20` and `4` to `0x807BF930`; state `9` runs the state-0
/// body and then feeds weight `1.0` to the trail). Every path falls through to
/// [`fn_807c1220`], then the `+0x6C0` latch is armed once and the
/// [`fn_807c1380`] speed test chooses the `1.0` or `0.3` trail weight.
///
/// # Original
/// - Ghidra: `FUN_807beaf0` at `0x807B_EAF0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807beaf0_FUN_807beaf0.c`
/// - Raw words: the `cmpli 9` bound and the table load `lwzx` from
///   `0x8082187C` confirm the ten entries; `lwz r0,0x6C0` / `stb 1` and the
///   `0x807C1380` result gate the two trail weights (`0x80821878` = `1.0`,
///   `0x80821558` = `0.3`).
///
/// # Arguments
/// * `this` - the world-map ride object; state `+0x604`, latch `+0x6C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs one state body, [`fn_807c1220`], and up to three
/// [`fn_807bec10`] trail updates; writes the `+0x6C0` latch.
///
/// # Safety
/// `this` must be a live object of the `0x807BF...` family and the selected
/// state body must accept it.
///
/// # Confidence
/// high - the switch bound, the jump-table targets, the latch write and the
/// three trail weights are literal; `0x80821870`/`0x80821874` read `1.0`.
pub unsafe fn fn_807beaf0(this: usize) {
    match platform::read_i32(this + 0x604) {
        0 => crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || fn_807bf6b0(this)),
        1 => {
            abi_call1!(crate::platform::rel(0x807B_F760), this);
        }
        2 => {
            abi_call1!(crate::platform::rel(0x807B_F860), this);
        }
        // observed: jump table 0x80821888 -> 0x807BEB54 -> 0x807BFB20.
        3 => crate::platform::in_frame(crate::platform::rel(0x807B_FB20u32), || fn_807bfb20(this)),
        // observed: jump table 0x8082188C -> 0x807BEB4C -> 0x807BF930.
        4 => crate::platform::in_frame(crate::platform::rel(0x807B_F930u32), || fn_807bf930(this)),
        5 => crate::platform::in_frame(crate::platform::rel(0x807B_FBE0u32), || fn_807bfbe0(this)),
        6 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_FC20u32), || fn_807bfc20(this));
        }
        7 => crate::platform::in_frame(crate::platform::rel(0x807B_FD00u32), || fn_807bfd00(this)),
        8 => crate::platform::in_frame(crate::platform::rel(0x807B_FE20u32), || fn_807bfe20(this)),
        9 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || fn_807bf6b0(this));
            // observed: 0x80821870 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1870u32) as *const f32));
        }
        _ => {}
    }

    crate::platform::in_frame(crate::platform::rel(0x807C_1220u32), || fn_807c1220(this));

    if platform::read_u8(this + 0x6C0) == 0 {
        // observed: 0x80821874 holds 1.0.
        crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1874u32) as *const f32));
        platform::write_u8(this + 0x6C0, 1);
    }
    if platform::read_u8(this + 0x6C0) != 0 {
        if fn_807c1380(this) == 0 {
            // observed: 0x80821878 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1878u32) as *const f32));
        } else {
            // observed: 0x80821558 holds 0.3.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || fn_807bec10(this, crate::platform::rel(0x8082_1558u32) as *const f32));
        }
    }
}

/// Rebuilds both position triples from the aim reach and angle.
///
/// The reach is `+0x6FC + 2400.0`; the angle is
/// `0x807D0B08 (0.7111111) * 0x80821544 (28.0)`. The cosine term is added to
/// the z pair (`+0x4B8`, `+0x630`) and the sine term to the y pair (`+0x4B4`,
/// `+0x62C`); the x pair copies `+0x4BC`/`+0x634` with `0.0` added.
///
/// # Original
/// - Ghidra: `FUN_807bf5a0` at `0x807B_F5A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bf5a0_FUN_807bf5a0.c`
/// - Raw words: the export's `ldexpf`/`GQR` lines are the `psq_st`/`psq_l`
///   register saves (GQR0 scalar `f32`), not arithmetic. `lfs 0x1540(r5)` is
///   `2400.0`, `lfs 0x4(r4)` is `28.0`; `fmuls f2,f31,f1` (first call,
///   `0x80237C40`) lands in `0x4B8`/`0x630` and `fmuls f4,f31,f1` (second
///   call, `0x80237BD0`) lands in `0x4B4`/`0x62C`.
///
/// # Arguments
/// * `this` - object whose aim reach is `+0x6FC`; source triples
///   `+0x4BC..+0x4C4` and `+0x634..+0x63C`; outputs `+0x4B0..+0x4B8` and
///   `+0x628..+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six floats.
///
/// # Safety
/// `this` must expose all twelve floats and both trig helpers must be callable.
///
/// # Confidence
/// medium - every load, store and constant is literal; which of
/// `0x80237BD0`/`0x80237C40` is sine follows the `fn_807669b0` convention
/// (sine feeds the rotated axis), and the axis assignment here is read directly
/// from the store order.
pub unsafe fn fn_807bf5a0(this: usize) {
    let reach = platform::read_f32(this + 0x6FC) + platform::read_f32(crate::platform::rel(0x8082_1540)); // 2400.0
    let angle = platform::read_f32(crate::platform::rel(0x807D_0B08)) * platform::read_f32(crate::platform::rel(0x8082_1544)); // 28.0
    // inferred: 0x80237C40 is the cosine helper (it feeds the z pair).
    let cosine = f32_of_f32(0x8023_7C40, angle);
    // inferred: 0x80237BD0 is the sine helper (it feeds the y pair).
    let sine = f32_of_f32(0x8023_7BD0, angle);
    let dy = reach * sine;
    let dz = reach * cosine;
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0

    platform::write_f32(this + 0x4B0, platform::read_f32(this + 0x4BC) + zero);
    platform::write_f32(this + 0x4B4, platform::read_f32(this + 0x4C0) + dy);
    platform::write_f32(this + 0x4B8, platform::read_f32(this + 0x4C4) + dz);
    platform::write_f32(this + 0x628, platform::read_f32(this + 0x634) + zero);
    platform::write_f32(this + 0x62C, platform::read_f32(this + 0x638) + dy);
    platform::write_f32(this + 0x630, platform::read_f32(this + 0x63C) + dz);
}

/// Arms the ride state, measures the aim distance and releases on arrival.
///
/// State `0` of `+0x608` is promoted to `1`; any other state except `1` skips
/// straight to the position refresh. While `+0x5F4` is set, the anchor pair
/// `+0x610..+0x618` (or the three floats behind `+0x71C` when that pointer is
/// non-null) is measured against `+0x4BC` through `0x80160AE0`; when the result
/// is within `FLT_EPSILON` the ride releases: `+0x71C`, `+0x604`, `+0x5F4`,
/// `+0x5F0`, byte `+0x624` and `+0x608` are cleared. [`fn_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfd00` at `0x807B_FD00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bfd00_FUN_807bfd00.c`
/// - Raw words: the two `0x80160AE0` argument tuples are `(0.1, 12.0, 1.0)`
///   from `0x808215C0..0x808215C8` and `([pf], [pf+4], [pf+8])`; the compare is
///   `fabs` + `frsp` + `fcmpo` + `cror 2,0,2` + `bne`, i.e. `<=`, against
///   `0x807D0B10` (`1.1920929e-7`).
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor pointer
///   `+0x71C`, anchor `+0x610..+0x618`, position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites the output vector) plus
/// six clears, and always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; `0x80160AE0` must be callable and the anchor must be
/// readable whenever `+0x5F4` is set.
///
/// # Confidence
/// high - the two-state gate, both argument tuples, the `FLT_EPSILON` compare
/// and the six clears are literal.
pub unsafe fn fn_807bfd00(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        platform::write_u32(this + 0x608, 1);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    if platform::read_u32(this + 0x5F4) != 0 {
        let target = platform::read_u32(this + 0x71C) as usize;
        let mut anchor = crate::platform::GuestLocal::new( [
            platform::read_f32(this + 0x610),
            platform::read_f32(this + 0x614),
            platform::read_f32(this + 0x618),
        ]);
        let distance = if target == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15C0)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15C4)), // 12.0
                platform::read_f32(crate::platform::rel(0x8082_15C8)), // 1.0
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(target),
                platform::read_f32(target + 4),
                platform::read_f32(target + 8),
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        };

        if (distance.abs() as f32) <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x71C, 0);
            platform::write_u32(this + 0x604, 0);
            platform::write_u32(this + 0x5F4, 0);
            platform::write_u32(this + 0x5F0, 0);
            platform::write_u8(this + 0x624, 0);
            platform::write_u32(this + 0x608, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Decays the aim offset and reports when the aim has settled.
///
/// Every offset component (`+0x6A4`, `+0x6A8`, `+0x6AC`) and the interpolated
/// frame `+0x6FC` are scaled by `1.0 - 0.2`; the scaled vector is measured with
/// `0x801C14C0` and, when the length is below `2.0` and the remaining frame
/// delta `|+0x6F8 - +0x6FC|` is at most `+0x73C`, the offset is reset from the
/// `0x80377DC8..0x80377DD0` zero vector, `+0x6FC` is set to `0.0` and the body
/// returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807c07a0` at `0x807C_07A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c07a0_FUN_807c07a0.c`
/// - Raw words: `lfd 0x8(r31)` (`r31 = 0x807D0A68`) is the double `1.0` and
///   `lfs 0x68(r4)` (`r4 = 0x80821540`) is `0.2`; the single multiplies
///   (`fmuls`) decay the vector, the `fmul`/`frsp` pair decays `+0x6F8` into
///   `+0x6FC` in double then rounds. The two branch tests are `bge` on
///   `length < 2.0` (`lfs 0x5c(r31)` = `0x807D0AC4`) and `bne` on the
///   `cror 2,0,2` `<=` fold against `+0x73C`.
///
/// # Arguments
/// * `this` - world-map aim object; offset `+0x6A4..+0x6AC`, frame
///   `+0x6F8`/`+0x6FC`, tolerance `+0x73C`.
///
/// # Returns
/// `1` when the aim settled and the offset was reset, `0` otherwise.
///
/// # Side effects
/// Scales four floats, possibly resets the offset vector and `+0x6FC`.
///
/// # Safety
/// `this` must expose the seven floats and `0x801C14C0` must be callable.
///
/// # Confidence
/// high - the decay factor, the `2.0` length gate, the `<=` tolerance fold and
/// the zero-vector reset are literal.
pub unsafe fn fn_807c07a0(this: usize) -> u32 {
    let decay = 1.0f64 - platform::read_f32(crate::platform::rel(0x8082_15A8)) as f64; // 1.0 - 0.2
    let decay32 = decay as f32;

    platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6AC) * decay32);
    platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x6A8) * decay32);
    platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x6A4) * decay32);
    // observed: `fmul` (double) + `frsp`, not an `fmuls`.
    platform::write_f32(
        this + 0x6FC,
        (platform::read_f32(this + 0x6F8) as f64 * decay) as f32,
    );

    let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
    if length < platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
        && (platform::read_f32(this + 0x6F8) - platform::read_f32(this + 0x6FC)).abs()
            <= platform::read_f32(this + 0x73C)
    {
        platform::write_f32(this + 0x6A4, platform::read_f32(0x8037_7DC8));
        platform::write_f32(this + 0x6A8, platform::read_f32(0x8037_7DCC));
        platform::write_f32(this + 0x6AC, platform::read_f32(0x8037_7DD0));
        platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Solves the crossing of two aim lines and returns the remaining z gap.
///
/// Two slopes are formed from the previous/current position pairs:
/// `m1 = (+0x4C0 - +0x4B4) / (+0x4C4 - +0x4B8)` along the travel axis and
/// `m2 = (+0x668 - +0x65C) / (+0x66C - +0x660)` along the aim axis, with
/// intercept `c1 = +0x4C0 - m1 * +0x4C4`. The aim frame is sampled twice
/// through [`fn_807c1190`] (frame `0`), the previous x is copied to `+0x710`,
/// and the crossing `z` is stored in `+0x718` with `c1 + m1 * z` in `+0x714`.
/// The return value is `z - +0x4B8`, or `0.0` when `+0x66C == +0x660`.
///
/// # Original
/// - Ghidra: `FUN_807c0c10` at `0x807C_0C10` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0c10_FUN_807c0c10.c`
/// - Raw words: `fcmpu`/`bne` guards the degenerate span; `fdivs f31,f5,f3` is
///   `m1`, `fdivs f30,f2,f1` is `m2`, `fsubs f29,f6,f0` is `c1`; the two
///   `bl 0x807C1190` calls pass `r4 = 0` and only the second result is used;
///   `stfs 0x710` precedes `0x718`/`0x714`; the `ldexpf`/`GQR` lines are the
///   `psq_st`/`psq_l` float saves (GQR0 scalar).
///
/// # Arguments
/// * `this` - world-map object; travel pair `+0x4B0..+0x4C4`, aim pair
///   `+0x65C..+0x66C`, outputs `+0x710`/`+0x714`/`+0x718`.
///
/// # Returns
/// `z - +0x4B8` in `f1`, or `0.0` when `+0x66C == +0x660`.
///
/// # Side effects
/// Two [`fn_807c1190`] samples and three stores.
///
/// # Safety
/// `this` must expose the floats and `+0x66C != +0x660` must imply
/// `m1 != m2` for the final divide.
///
/// # Confidence
/// high - the two slopes, the intercept, the two calls with frame `0`, the
/// three stores and the single-precision arithmetic are literal; the export's
/// `double` is the missing-prototype artefact (`fn_807bffa0` reads the result
/// with `call_f32_1`).
pub unsafe fn fn_807c0c10(this: usize) -> f32 {
    let top = platform::read_f32(this + 0x66C);
    let bottom = platform::read_f32(this + 0x660);
    if top == bottom {
        return platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    }

    let travel_z = platform::read_f32(this + 0x4C4) - platform::read_f32(this + 0x4B8);
    let m1 = (platform::read_f32(this + 0x4C0) - platform::read_f32(this + 0x4B4)) / travel_z;
    let m2 = (platform::read_f32(this + 0x668) - platform::read_f32(this + 0x65C)) / (top - bottom);
    let c1 = platform::read_f32(this + 0x4C0) - m1 * platform::read_f32(this + 0x4C4);

    fn_807c1190(this, 0);
    let lift = fn_807c1190(this, 0);

    platform::write_f32(this + 0x710, platform::read_f32(this + 0x4B0));
    let z =
        ((platform::read_f32(this + 0x4B4) + lift) - m2 * platform::read_f32(this + 0x4B8) - c1)
            / (m1 - m2);
    platform::write_f32(this + 0x718, z);
    platform::write_f32(this + 0x714, c1 + m1 * z);

    z - platform::read_f32(this + 0x4B8)
}

/// Steps the aim frame and finishes the ride when it stops changing.
///
/// Runs `0x8015F140(+0x6F8, 0.4, 100.0, 0.5, &+0x6FC)`. When `+0x6FC` equals
/// `+0x6F8` it first pokes the world object through `0x807C3B10` (only when
/// `0x808215E4` is clear), then either completes the ride (byte `+0x700` set):
/// snap `+0x6AC` to `+0x6B8`, `+0x6A8 = fn_807c1190(this, trunc(+0x6B8))`,
/// `+0x6FC = 0.0`, `+0x604 = 9` and `[0x80834470]+0x4FC = 0x0F`, returning `1`;
/// or (byte clear) copy `+0x4B0` into `+0x710` through `0x801C1650`, add the
/// `0x802BE470` length to `+0x6F8`, set `+0x700` and re-arm the world object.
/// While `+0x700` is set the display byte `[0x80834470]+0x4FC` is set to `0x0F`
/// and the body returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c0eb0` at `0x807C_0EB0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0eb0_FUN_807c0eb0.c`
/// - Raw words: `lfs 0x58/0x5c/0x60(r31)` (`r31 = 0x80821540`) are
///   `0.4`/`100.0`/`0.5`; `fctiwz` + `stfd`/`lwz 0xc(r1)` build the signed
///   frame for `0x807C1190`; `li r5,9` stores the state; `li r0,15`
///   (`0x0F`) is the display byte; `lbz 0xa4(r31)` is `0x808215E4`.
///
/// # Arguments
/// * `this` - world-map object; aim frame `+0x6F8`/`+0x6FC`, snapped angle
///   `+0x6B8`/`+0x6AC`, output `+0x6A8`, positions `+0x4B0`/`+0x710`, mode
///   `+0x700`, state `+0x604`.
///
/// # Returns
/// `1` when the ride completed, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` step, one `0x807C3B10` arming at most twice, optionally one
/// `0x801C1650` copy and one `0x802BE470` length, and four field stores.
///
/// # Safety
/// `this` must be live, `0x80834470` must hold the world/display object, and
/// `0x8015F140`/`0x801C1650`/`0x802BE470`/`0x807C3B10` must be callable.
///
/// # Confidence
/// high - the tuple, the equality gate, the `fctiwz` truncation, the `9`/`0x0F`
/// stores and the two `+0x700` branches are literal; `0x802BE470` is
/// address-only (see [`fn_807bec10`]), the added value is its `f1` result.
pub unsafe fn fn_807c0eb0(this: usize) -> u32 {
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(this + 0x6F8),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if platform::read_f32(this + 0x6FC) == platform::read_f32(this + 0x6F8) {
        if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
            fn_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
        }

        if platform::read_u8(this + 0x700) != 0 {
            platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x6B8));
            // observed: `fctiwz` rounds toward zero into the integer frame.
            let frame = platform::read_f32(this + 0x6B8) as i32;
            platform::write_f32(this + 0x6A8, fn_807c1190(this, frame as u32));
            platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
            platform::write_u32(this + 0x604, 9);
            // observed: `li r0,15` stored into the display byte.
            platform::write_u8(ptr_at(crate::platform::rel(0x8083_4470)) + 0x4FC, 0x0F);
            return 1;
        }

        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let step = f32_of_f32(0x802B_E470, squared);
        platform::write_u8(this + 0x700, 1);
        platform::write_f32(this + 0x6F8, platform::read_f32(this + 0x6F8) + step);
        fn_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
    }

    if platform::read_u8(this + 0x700) != 0 {
        platform::write_u8(ptr_at(crate::platform::rel(0x8083_4470)) + 0x4FC, 0x0F);
    }
    0
}

/// Ramps the per-frame aim speed and derives the three random offsets.
///
/// Mode `2` of `+0x72C` returns immediately. Mode `0` bumps the counter
/// `+0x720`; once it exceeds `10` it adds `1.0` to `+0x724`, clamps it to `8.0`
/// and subtracts `10` from the counter. Every other mode (the `1` arm) decays
/// `+0x724` by `+0x728` while it is positive and clamps at `0.0`. The three
/// offsets `+0x730`/`+0x734`/`+0x738` are then `+0x724 * rand()`.
///
/// # Original
/// - Ghidra: `FUN_807c1220` at `0x807C_1220` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1220_FUN_807c1220.c`
/// - Raw words: `lha 0x8c(r4)` (`r4 = 0x80821540`) is the signed halfword `10`
///   at `0x808215CC`; `lfs 0x90` is `1.0` and `lfs 0x94` is `8.0`; the clamps
///   are `bng` on `+0x724 > 0.0` and `bge` on `speed < 0.0` (mode `1`) and
///   `bng` on `speed > 8.0` (mode `0`); `bl 0x800B2F00` supplies `f1` three
///   times and `0x807D0A6C` is the `0.0` seed.
///
/// # Arguments
/// * `this` - world-map object; mode `+0x72C`, counter `+0x720`, speed
///   `+0x724`, step `+0x728`, offsets `+0x730..+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the counter, speed and three offsets; three `0x800B2F00` calls.
///
/// # Safety
/// `this` must expose the six words and `0x800B2F00` must be callable.
///
/// # Confidence
/// high - the mode gates, the `10` halfword, the `1.0`/`8.0` clamps, the
/// counter subtraction and the three multiplies are literal; the counter is
/// compared with a signed `cmp` and the mode-1 arm is the fall-through case.
pub unsafe fn fn_807c1220(this: usize) {
    let mode = platform::read_i32(this + 0x72C);
    if mode == 2 {
        return;
    }

    if mode == 0 {
        let count = platform::read_i32(this + 0x720) + 1;
        platform::write_i32(this + 0x720, count);
        if count > 10 {
            // observed: signed halfword 10 at 0x808215CC.
            let mut speed = platform::read_f32(this + 0x724) + platform::read_f32(crate::platform::rel(0x8082_15D0)); // 1.0
            platform::write_f32(this + 0x724, speed);
            let cap = platform::read_f32(crate::platform::rel(0x8082_15D4)); // 8.0
            if speed > cap {
                speed = cap;
            }
            platform::write_f32(this + 0x724, speed);
            platform::write_i32(this + 0x720, count - 10);
        }
    } else if platform::read_f32(this + 0x724) > platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
        let mut speed = platform::read_f32(this + 0x724) - platform::read_f32(this + 0x728);
        platform::write_f32(this + 0x724, speed);
        if speed < platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
            speed = platform::read_f32(crate::platform::rel(0x807D_0A6C));
        }
        platform::write_f32(this + 0x724, speed);
    }

    platform::write_f32(
        this + 0x730,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
    platform::write_f32(
        this + 0x734,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
    platform::write_f32(
        this + 0x738,
        platform::read_f32(this + 0x724) * call0_f32(0x800B_2F00),
    );
}

/// Follows a tracked actor and publishes the smoothed ride position.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots the pose
/// through [`fn_807bf560`]); every other state skips to the tail. The actor
/// behind `+0x5F0` is resolved with `0x80162D00`; its position `+0xAC..+0xB4`
/// (plus the offset triple at `+0x5F4` when that pointer is non-null) is
/// written into `+0x4BC..+0x4C4`. With byte `+0x624` clear the write goes
/// through `0x80160AE0(0.1, 5.0, 1.0, &+0x4BC, &local)`, otherwise the three
/// floats are copied directly. [`fn_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf760` at `0x807B_F760` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf760_FUN_807bf760.c`
/// - Raw words: the state gate is `lwz 0x608` + `cmpi 0/1` + `beq` to the tail;
///   the constant base is `0x807D0A68`, so the three `lfs` are `+0x88`
///   (`0x807D0AF0`, `0.1`), `+0xA4` (`0x807D0B0C`, `5.0`) and `+0x60`
///   (`0x807D0AC8`, `1.0`); `addi r3,r30,0x4BC` / `addi r4,r1,8` fix the
///   destination/source pair; the else arm is three `stfs` to `+0x4BC`.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, offset `+0x5F4`,
///   position `+0x4BC..+0x4C4`, direct-copy flag `+0x624`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the target actor and writes `+0x4BC..+0x4C4`, then runs
/// [`fn_807bf5a0`].
///
/// # Safety
/// `this` must be live and `0x80162D00` must return a valid actor whose
/// `+0xAC..+0xB4` is readable whenever the body runs.
///
/// # Confidence
/// high - the state gate, the three tuning constants, the offset add and the
/// direct-copy arm are literal; the `0x80160AE0` destination/source order
/// matches the already-translated [`fn_807bfd00`].
pub unsafe fn fn_807bf760(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x5F0)) as usize;
    if target != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            platform::read_f32(target + 0xAC),
            platform::read_f32(target + 0xB0),
            platform::read_f32(target + 0xB4),
        ]);
        let offset = platform::read_u32(this + 0x5F4) as usize;
        if offset != 0 {
            position[0] += platform::read_f32(offset);
            position[1] += platform::read_f32(offset + 4);
            position[2] += platform::read_f32(offset + 8);
        }

        if platform::read_u8(this + 0x624) == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x807D_0AF0)), // 0.1
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
                (this + 0x4BC) as u32,
                position.as_mut_ptr() as u32,
            );
        } else {
            platform::write_f32(this + 0x4BC, position[0]);
            platform::write_f32(this + 0x4C0, position[1]);
            platform::write_f32(this + 0x4C4, position[2]);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Measures the pending ride target and releases it on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`fn_807bf560`]); every other state skips to the tail. While `+0x5F4` is
/// set, `0x80160AE0` is fed either the triple at `0x808215B4..0x808215BC`
/// (`0.1`, `10.0`, `1.0`) when `+0x71C` is null, or the three floats behind
/// `+0x71C`; it writes `+0x4BC..+0x4C4`. When the returned length, as `f32`,
/// is within `FLT_EPSILON` of zero, `+0x5F4` and `+0x71C` are cleared.
/// [`fn_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf860` at `0x807B_F860` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf860_FUN_807bf860.c`
/// - Raw words: `lis/addi 0x8082,0x1540` makes the constant triple `+0x74`,
///   `+0x78`, `+0x7C` (`0x808215B4/B8/BC`); `lfs r0,0xB10(0x807D)` is
///   `1.1920929e-7`; the compare is `fabs` + `frsp` + `fcmpo` + `cror 2,0,2`
///   + `rlwinm ... 3,31,31` + `beq`, i.e. `<=`; the two clears are `stw 0` to
///   `+0x5F4` and `+0x71C`. `r3 = this+0x4BC` and `r4 = [+0x5F4]` fix the
///   `0x80160AE0` destination/source pair, which Ghidra omits.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor `+0x71C`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites `+0x4BC..+0x4C4`), two
/// clears, and always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; the `+0x5F4` and `+0x71C` triples must be readable
/// whenever they are non-null.
///
/// # Confidence
/// high - the state gate, both constant sources, the `FLT_EPSILON` fold and the
/// two clears are literal; the source pointer is the still-live `r4`.
pub unsafe fn fn_807bf860(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    if platform::read_u32(this + 0x5F4) != 0 {
        let anchor = platform::read_u32(this + 0x71C) as usize;
        let distance = if anchor == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15B4)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15B8)), // 10.0
                platform::read_f32(crate::platform::rel(0x8082_15BC)), // 1.0
                (this + 0x4BC) as u32,
                platform::read_u32(this + 0x5F4),
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(anchor),
                platform::read_f32(anchor + 4),
                platform::read_f32(anchor + 8),
                (this + 0x4BC) as u32,
                platform::read_u32(this + 0x5F4),
            )
        };

        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x5F4, 0);
            platform::write_u32(this + 0x71C, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Eases the ride along the actor's `+0x10C` value and releases on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`fn_807bf560`]); every other state skips to the tail. The actor behind
/// `+0x5F0` is resolved with `0x80162D00`. While `+0x5F4` is set, its
/// `+0x10C` float is compared with `FLT_EPSILON`: above it the pair
/// `(value, 0.1 * value)` is used, otherwise `(5.0, 1.0)`. The pair is fed to
/// `0x80160AE0(0.05, pair.0, pair.1, &+0x4BC, [+0x5F4])`; when the returned
/// length is within `FLT_EPSILON`, `+0x5F4` is cleared. [`fn_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfc20` at `0x807B_FC20` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfc20_FUN_807bfc20.c`
/// - Raw words: the constant base is `0x807D0A68`, so `+0xA8` is
///   `0x807D0B10` (`1.1920929e-7`), `+0xA4` is `0x807D0B0C` (`5.0`), `+0x60`
///   is `0x807D0AC8` (`1.0`), `+0x88` is `0x807D0AF0` (`0.1`) and `+0xC4` is
///   `0x807D0B2C` (`0.05`); the two multiplies are
///   `fmuls f3,f0,f2` (0.1 * value) and the two `fcmpo`+`cror`+`mfcr` folds are
///   `<=` and `>`; `r4` still holds `[+0x5F4]` at the `bl`, giving the fifth
///   argument Ghidra drops.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, gate `+0x5F4`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` step (rewriting `+0x4BC..+0x4C4`), one clear, and
/// always one [`fn_807bf5a0`] call.
///
/// # Safety
/// `this` must be live, `0x80162D00` must resolve the target (it is
/// dereferenced without a null test), and `[+0x5F4]` must be a readable
/// `Vec3` while set.
///
/// # Confidence
/// high - the state gate, the epsilon branch, both tuning pairs, the `0.05`
/// rate and the release test are literal; the dropped fifth argument is
/// recovered from the live `r4`.
pub unsafe fn fn_807bfc20(this: usize) {
    let state = platform::read_i32(this + 0x608);
    if state == 0 {
        fn_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
        return;
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x5F0)) as usize;
    if platform::read_u32(this + 0x5F4) != 0 {
        let value = platform::read_f32(target + 0x10C);
        let (rate, step) = if platform::read_f32(crate::platform::rel(0x807D_0B10)) < value.abs() {
            (value, platform::read_f32(crate::platform::rel(0x807D_0AF0)) * value) // (value, 0.1 * value)
        } else {
            (
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
            )
        };

        let distance = call_f32x3_u32x2_f64(
            0x8016_0AE0,
            platform::read_f32(crate::platform::rel(0x807D_0B2C)), // 0.05
            rate,
            step,
            (this + 0x4BC) as u32,
            platform::read_u32(this + 0x5F4),
        );
        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            platform::write_u32(this + 0x5F4, 0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || fn_807bf5a0(this));
}

/// Grows the world-map aim window from one transformed probe point.
///
/// Copies the probe through `0x800F9CD0(&local, point)`, zeroes the local z
/// slot (`0x807D0A6C` is `0.0`), transforms both `point` and the local copy with
/// `0x80238540(ptr, 1, 0)` and then widens the axis-aligned window:
/// `+0x658`/`+0x664` track the min/max x, `+0x660`/`+0x66C` the min/max z, and
/// `+0x65C`/`+0x668` remember the y paired with the current max-z/min-z.
///
/// # Original
/// - Ghidra: `FUN_807c0330` at `0x807C_0330` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0330_FUN_807c0330.c`
/// - Raw words: `addi r3,r1,8` + `bl 0x800F9CD0` (the second argument is the
///   still-live `r4`, i.e. `point`, as in the already-translated caller at
///   `0x807C05xx`); `lfs r0,0xA6C(0x807D)` then `stfs` to `r1+0x10`; two
///   `bl 0x80238540(ptr, 1, 0)`; the four compare/branch pairs use
///   `bc 4,0`/`bc 4,1` and the `+0x658`/`+0x660`/`+0x664`/`+0x66C` fields with
///   the y copies to `+0x65C`/`+0x668`.
///
/// # Arguments
/// * `this` - aim object; window `+0x658..+0x66C`.
/// * `point` - a `Vec3` (12 bytes) transformed in place and folded into the
///   window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F9CD0` and twice `0x80238540`; writes up to six window floats.
///
/// # Safety
/// `point` must point at three writable floats and the `0x80238540` transform
/// must accept the `(ptr, 1, 0)` triple.
///
/// # Confidence
/// high - both call tuples, the zero store and all four window updates are
/// literal; the local copy is transformed but never read again, exactly as in
/// the raw words.
pub unsafe fn fn_807c0330(this: usize, point: usize) {
    let mut local = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x800F_9CD0, local.as_mut_ptr() as u32, point as u32);
    local[2] = platform::read_u32(crate::platform::rel(0x807D_0A6C)); // 0.0
    abi_call3!(0x8023_8540, point as u32, 1, 0);
    abi_call3!(0x8023_8540, local.as_mut_ptr() as u32, 1, 0);

    let x = platform::read_f32(point);
    let y = platform::read_f32(point + 4);
    let z = platform::read_f32(point + 8);

    if x < platform::read_f32(this + 0x658) {
        platform::write_f32(this + 0x658, x);
    }
    if platform::read_f32(this + 0x660) < z {
        platform::write_f32(this + 0x660, z);
        platform::write_f32(this + 0x65C, y);
    }
    if platform::read_f32(this + 0x664) < x {
        platform::write_f32(this + 0x664, x);
    }
    if z < platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x66C, z);
        platform::write_f32(this + 0x668, y);
    }
}

/// Clamps the aim offset to the tracked window and returns the class mask.
///
/// The cached offset (`+0x6A4` x, `+0x6AC` z, `+0x6A8` y) is clamped with the
/// cached value itself against the window `+0x658..+0x66C`, then the live
/// offset is compared for equality with all four window edges: `+0x6A4` clear
/// of max-x drops bit `0x08`, clear of min-x drops `0x04`; `+0x6AC` clear of
/// max-z drops `0x02`, clear of min-z drops `0x01`. When max-z differs from
/// min-z, the cached y is clamped against `+0x668`/`+0x65C`.
///
/// # Original
/// - Ghidra: `FUN_807c08b0` at `0x807C_08B0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c08b0_FUN_807c08b0.c`
/// - Raw words: the three initial `lfs` are cached in `f3`/`f2`/`f1` and
///   spilled to `r1+8`/`r1+0xC`/`r1+0x10`, and every clamp re-loads the spill
///   (`lfs r1,0x8(r1)` etc.), so all four bounds tests use the pre-clamp value;
///   the equality block re-loads `+0x6A4`/`+0x6AC` from the object. The mask
///   updates are `andi. 0xF7`, `andi. 0xFB`, `andi. 0xFD` and
///   `rlwinm r4,r4,0,24,30` (`&= 0xFE`); the z-window guard is
///   `fcmpo` + `bc 12,2` (skip when equal).
///
/// # Arguments
/// * `this` - aim object; offset `+0x6A4..+0x6AC`, window `+0x658..+0x66C`.
/// * `mask` - incoming class bits.
///
/// # Returns
/// `mask` with the bits of every offset axis that ended up on a window edge
/// cleared.
///
/// # Side effects
/// May write up to three offset floats.
///
/// # Safety
/// `this` must expose the two float blocks.
///
/// # Confidence
/// high - the spills prove the cached-value semantics, and all four mask
/// constants and both clamp pairs are literal.
pub unsafe fn fn_807c08b0(this: usize, mut mask: u32) -> u32 {
    let x = platform::read_f32(this + 0x6A4);
    let z = platform::read_f32(this + 0x6AC);
    let y = platform::read_f32(this + 0x6A8);

    if platform::read_f32(this + 0x664) < x {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x664));
    }
    if x < platform::read_f32(this + 0x658) {
        platform::write_f32(this + 0x6A4, platform::read_f32(this + 0x658));
    }
    if z < platform::read_f32(this + 0x66C) {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x66C));
    }
    if platform::read_f32(this + 0x660) < z {
        platform::write_f32(this + 0x6AC, platform::read_f32(this + 0x660));
    }

    if platform::read_f32(this + 0x6A4) == platform::read_f32(this + 0x664) {
        mask &= 0xF7;
    }
    if platform::read_f32(this + 0x6A4) == platform::read_f32(this + 0x658) {
        mask &= 0xFB;
    }
    if platform::read_f32(this + 0x6AC) == platform::read_f32(this + 0x660) {
        mask &= 0xFD;
    }
    if platform::read_f32(this + 0x6AC) == platform::read_f32(this + 0x66C) {
        mask &= 0xFE;
    }

    if platform::read_f32(this + 0x660) != platform::read_f32(this + 0x66C) {
        if platform::read_f32(this + 0x668) < y {
            platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x668));
        }
        if y < platform::read_f32(this + 0x65C) {
            platform::write_f32(this + 0x6A8, platform::read_f32(this + 0x65C));
        }
    }

    mask
}

/// Tests whether the current course object's 4-byte name is one of the three
/// "W4A0" / "W6A0" / "W8C0" table entries and its id resolves through the
/// per-player table.
///
/// Exact signature: `(u32, u32) -> u32`. The caller `fn_807c0a80` passes
/// `(r3 = its own first argument, r4 = loop index)`; `r3` is dead because
/// `lis r3,1` at `0x807C09C8` overwrites it before any read, while `r4` is
/// forwarded untouched as the second argument of `0x800F56B0`.
///
/// # Original
/// - Ghidra: `FUN_807c09b0` at `0x807C09B0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c09b0_FUN_807c09b0.c`
/// - Raw words: `lwz r0,0x1538(r31)` (`0x80821538` = count 3) bounds the
///   `lwz r27,0(r28)` / `addi r28,r28,4` walk over `0x8082152C`; `bl 0x802E1BD0`
///   with `r5=4` is the 4-byte compare; `bc 4,2` after `cmpi cr0,3` is the
///   "continue when non-zero" arm.
///
/// # Arguments
/// * `_unused` - dead first argument (the original `this` of `fn_807c0a80`).
/// * `id` - course-object id forwarded to `0x800F56B0`.
///
/// # Returns
/// `1` when a table entry matches and `0x800FAD10` answers `0`, else `0`.
///
/// # Side effects
/// Reads the scene at `0x8042A18C`, the name table at `0x8082152C`, its count at
/// `0x80821538` and the byte at `0x8042A24D`; calls `0x800F56B0`,
/// `0x802E1BD0`, `0x800F9530` and `0x800FAD10`.
///
/// # Safety
/// The scene and its per-course block must be initialised and
/// `0x8042A24D` must be readable.
///
/// # Confidence
/// high - the three fixed 8-byte names (`W4A0`, `W6A0`, `W8C0`), the count and
/// every branch are literal; only the meaning of the `0x800FAD10` lookup is
/// unnamed.
pub unsafe fn fn_807c09b0(_unused: u32, id: u32) -> u32 {
    // observed: `r3` is overwritten by `lis r3,1` before use, so the first
    // argument never reaches `0x800F56B0`; `r4` is still the incoming `id`.
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let index = platform::read_i32(scene + 0x338C) as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let name = abi_call2!(0x800F_56B0, course, id);

    // observed: the bound at `0x80821538` is re-read on every iteration
    // (`lwz r0,0x1538(r31)` sits at the loop condition).
    let mut slot = 0usize;
    while slot < platform::read_u32(crate::platform::rel(0x8082_1538)) as usize {
        let candidate = platform::read_u32(crate::platform::rel(0x8082_152C) + slot * 4);
        if abi_call3!(0x802E_1BD0, name, candidate, 4) == 0 {
            let token = abi_call1!(0x800F_9530, candidate);
            if abi_call2!(0x800F_AD10, platform::read_u8(0x8042_A24D), token) == 0 {
                return 1;
            }
        }
        slot += 1;
    }
    0
}

/// Decides whether the course object for `id` is a "W" course in one of the
/// three special states.
///
/// # Original
/// - Ghidra: `FUN_807c0b20` at `0x807C0B20` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0b20_FUN_807c0b20.c`
/// - Raw words: `bl 0x800F56B0` with `r3 = scene + idx*0x16518 + 0x3394` and
///   the incoming `r4` still live; `bl 0x807C09B0`; `addi r0,r3,-2` +
///   `cmpli cr0,0,r0,2` + `bc 4,1` is the unsigned `kind - 2 <= 2` window;
///   the two `bl 0x800F57A0` calls pass `0x400` then `0x800`.
///
/// # Arguments
/// * `unused` - forwarded unchanged to [`fn_807c09b0`]'s dead first slot.
/// * `id` - course-object id.
///
/// # Returns
/// `1` when [`fn_807c09b0`] rejects the object and the kind is `2..=4` or one
/// of the `0x400`/`0x800` anchor probes hits; `0` otherwise.
///
/// # Side effects
/// Same scene reads as [`fn_807c09b0`], plus `0x800F9970` and two
/// `0x800F57A0` probes.
///
/// # Safety
/// The scene and its per-course block must be initialised; `id` must name a
/// live course object.
///
/// # Confidence
/// high - the call order, both masks and the unsigned window test are literal.
pub unsafe fn fn_807c0b20(unused: u32, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let index = platform::read_i32(scene + 0x338C) as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let element = abi_call2!(0x800F_56B0, course, id);

    if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || fn_807c09b0(unused, id)) != 0 {
        return 0;
    }
    let kind = abi_call1!(0x800F_9970, element);
    if kind.wrapping_sub(2) < 3 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x400) != 0 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x800) != 0 {
        return 1;
    }
    0
}

/// Resets the `dCourseSelectManager_c` view state after a selection change.
///
/// # Original
/// - Ghidra: `FUN_807c0fd0` at `0x807C0FD0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0fd0_FUN_807c0fd0.c`
/// - Raw words: three `stfs` of `0x807D0A6C` (= `0.0`) to `r1+8/+0xc/+0x10`
///   feed `bl 0x80105240` with `r4 = 0x6C`; `lbz r0,0xA4(r3)` on the
///   `0x80821540` block is the `0x808215E4` test; `fc000050 fneg` negates the
///   `+0x54` (`0x80821594` = 600.0) copy; `cmpi cr0,4` + `bc 12,0` is the
///   `>= 0` guard around `0x801055D0`.
///
/// # Arguments
/// * `this` - `dCourseSelectManager_c`; the singleton at `0x80834470` is the
///   same object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pushes a zero vector to sound slot `0x6C` through `0x80105240`, writes
/// `+0x6F8`, `+0x6FC`, `+0x700` and `+0x604`, stops the `+0x740` handle via
/// `0x801055D0` and raises `+0x507`/`+0x50F` of the singleton with
/// [`fn_807c3b30`].
///
/// # Safety
/// `this` must be the live manager and `0x80834470` must point at it.
///
/// # Confidence
/// high - every store, both guards and both globals are literal.
pub unsafe fn fn_807c0fd0(this: usize) {
    let mut angles = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807D_0A6C)); 3]);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        0x6C,
        angles.as_mut_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        platform::write_f32(this + 0x6F8, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    } else {
        // observed: `+0x54` of the `0x80821540` block is 600.0.
        platform::write_f32(this + 0x6F8, -platform::read_f32(crate::platform::rel(0x8082_1594)));
    }

    if platform::read_i32(this + 0x740) >= 0 {
        abi_call2!(0x8010_55D0, platform::read_u32(0x8042_A27C), platform::read_u32(this + 0x740));
        platform::write_i32(this + 0x740, -1);
    }

    platform::write_f32(this + 0x6FC, platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    platform::write_u8(this + 0x700, 0);
    platform::write_u32(this + 0x604, 0);
    fn_807c3b30(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize);
}
