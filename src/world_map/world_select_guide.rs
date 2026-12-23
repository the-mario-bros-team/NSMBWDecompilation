//! `dWorldSelectGuide_c`: the button guide of the world select screen, 7
//! functions.
//!
//! Start at [`d_world_select_guide_ctor`] (its first function). The fields are typed by the
//! [`DWorldSelectGuide`] view of guest memory
//! (`layouts/worldmap/dWorldSelectGuide_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::FBase;
use crate::game::layouts::{DWorldSelectGuide, Rec807be160Child, WorldSelectGuideUnk210};
use super::engine::*;

/// `"worldSelectMapGuide/worldSelectMapGuide.arc"`
const STR_WORLDSELECTMAPGUIDE_WORLDSELECTMAPGUIDE_ARC: usize = 0x8082_1440;
/// `"worldSelectMapGuide_01.brlyt"`
const STR_WORLDSELECTMAPGUIDE_01_BRLYT: usize = 0x8082_146C;
/// `dWorldSelectGuide_c`'s vtable.
const VTABLE: u32 = 0x8082_1490;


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
pub unsafe fn d_world_select_guide_ctor(actor: usize) -> usize {
    let guide = DWorldSelectGuide::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DWorldSelectGuide::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(LYT_BASE_CT, guide.layout().addr());
    guide.set_unk_228(0);
    actor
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
pub unsafe fn update_guide_pane_visibility_807be160(this: usize) {
    let guide = DWorldSelectGuide::at(this);
    if guide.unk_22a() == 0 {
        return;
    }
    guide.set_unk_22a(0);

    let first = guide.unk_210() as usize;
    let first_obj = WorldSelectGuideUnk210::at(first);
    let remaining = guide.unk_22c().wrapping_sub(1);
    first_obj.set_unk_bb(first_obj.unk_bb() & 0xFE);

    for offset in [0x214usize, 0x218, 0x21C] {
        let child = WmWordCell::at(this + FBase::OFFSET_ID + offset).value() as usize;
        Rec807be160Child::at(child).set_unk_bb(Rec807be160Child::at(child).unk_bb() & 0xFE);
    }

    if remaining as i32 == 8 {
        let child = guide.unk_21c() as usize;
        Rec807be160Child::at(child).set_unk_bb(Rec807be160Child::at(child).unk_bb() & 0xFE | 1);
        return;
    }

    let child = guide.unk_210() as usize;
    Rec807be160Child::at(child).set_unk_bb(Rec807be160Child::at(child).unk_bb() & 0xFE | 1);
    let child = guide.unk_214() as usize;
    Rec807be160Child::at(child).set_unk_bb(Rec807be160Child::at(child).unk_bb() & 0xFE | 1);
    if guide.unk_22b() != 0 {
        let child = guide.unk_218() as usize;
        Rec807be160Child::at(child).set_unk_bb(Rec807be160Child::at(child).unk_bb() & 0xFE | 1);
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
pub unsafe fn copy_guide_value_and_refresh_807be130(this: usize) -> u32 {
    let guide = DWorldSelectGuide::at(this);
    let next = guide.unk_230();
    if guide.unk_22c() == next {
        return this as u32;
    }
    guide.set_unk_22c(next);
    abi_call3!(0x800B_3BE0, this + 0x22C, guide.unk_20c(), 0)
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
pub unsafe fn evaluate_rational_ease_807be230(param_1: f64, param_2: f64) -> f64 {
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
        // observed 0x807BE35C/0x807BE370: `fmr f2,f30` - the recursive calls
        // pass `q` (kept in f30 since entry) in f2.
        let recurse = crate::platform::guest_fn!(crate::platform::rel(0x807B_E230usize), fn(f64, f64) -> f64);
        let low = recurse(((p - step as f64) as f32) as f64, q);
        let high = recurse(((p + step as f64) as f32) as f64, q);
        half * ((low + high) as f32 as f64)
    };

    (value * sign) as f32 as f64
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
/// through [`copy_guide_value_and_refresh_807be130`], re-arms the four child panes through
/// [`update_guide_pane_visibility_807be160`], resets the layout through `0x800C9560(this + 0x70)` and then
/// calls the layout vtable's `+0x10` slot with receiver `this + 0x70`.
///
/// # Safety
/// `this` and the `+0x70` layout must be live with a readable `+0x78` vtable.
///
/// # Confidence
/// high - both gate bytes, the three call targets, the `addi r3,r31,0x70` /
/// `lwz r12,0x78` / `lwz r12,0x10` chain and the `li r3,1` epilogue are literal;
/// the `+0x70`/`+0x78` receiver/vtable split matches [`execute_game_over_screen_8061b450`].
pub unsafe fn finish_pane_switch_when_ready_807be070(this: usize) -> u32 {
    let guide = DWorldSelectGuide::at(this);
    if guide.unk_228() != 0 && guide.unk_229() != 0 {
        copy_guide_value_and_refresh_807be130(this);
        update_guide_pane_visibility_807be160(this);
        // unknown: 0x800C9560 resets/recalculates the NW4R layout at +0x70.
        abi_call1!(LYT_BASE_ANIME_PLAY, guide.layout().addr());
        // observed: the vtable pointer is read at +0x78 but the receiver is +0x70.
        let layout_vtable = ptr_at(this + 0x78);
        abi_call1!(ptr_at(layout_vtable + 0x10), guide.layout().addr());
    }
    1
}

/// Symmetric easing curve that mirrors `t` about `0.5` and blends through
/// [`evaluate_rational_ease_807be230`].
///
/// # Original
/// - Ghidra: `FUN_807be3d0` at `0x807BE3D0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be3d0_FUN_807be3d0.c`
///
/// # Arguments
/// * `t` - progress value in `0..=1` (`f1`, single precision).
/// * `q` - curvature forwarded untouched in `f2` to [`evaluate_rational_ease_807be230`]. It is a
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
pub unsafe fn evaluate_symmetric_ease_curve_807be3d0(t: f32, q: f32) -> f32 {
    let half = platform::read_f32(crate::platform::rel(0x807D_0AC0)); // 0.5
    let two = platform::read_f32(crate::platform::rel(0x807D_0AC4)); // 2.0
    let one = platform::read_f32(crate::platform::rel(0x807D_0AC8)); // 1.0

    let (scaled, blend) = if half <= t {
        let scaled = two * (one - t);
        let eased = crate::platform::in_frame(crate::platform::rel(0x807B_E230u32), || evaluate_rational_ease_807be230(scaled as f64, q as f64)) as f32;
        (scaled, half + half * (one - eased))
    } else {
        let scaled = two * t;
        let eased = crate::platform::in_frame(crate::platform::rel(0x807B_E230u32), || evaluate_rational_ease_807be230(scaled as f64, q as f64)) as f32;
        (scaled, half * eased)
    };
    blend * (one - scaled) + t * scaled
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
pub unsafe fn load_world_select_guide_layout_807bdf20(this: usize) -> bool {
    let guide = DWorldSelectGuide::at(this);
    let loaded = abi_call3!(LYT_BASE_READ_RESOURCE, guide.layout().addr(), crate::platform::rel(STR_WORLDSELECTMAPGUIDE_WORLDSELECTMAPGUIDE_ARC), 0);
    if loaded != 0 {
        // observed: layout vtable word at +0x78, slot +0x14 loads the .brlyt.
        let layout_vtable = guide.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, guide.layout().addr(), crate::platform::rel(STR_WORLDSELECTMAPGUIDE_01_BRLYT), 0);
        // observed: worldSelectMapGuide_01_inWindow set (2 entries).
        abi_call3!(LYT_BASE_ANIME_RES_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_1340u32), 2);
        // observed: A00_guide pane-animation table (2 entries).
        abi_call4!(LYT_BASE_GROUP_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_1358u32), crate::platform::rel(0x807D_0A48u32), 2);
        let pane = abi_call1!(MULTI_GET_ROOT_PANE, guide.layout().addr());
        guide.set_unk_208(pane);
        // observed: T_worldNum_00 text pane (1 entry).
        abi_call4!(LYT_BASE_T_PANE_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_1370u32), this + 0x20C, 1);
        // observed: P_pochi_00 panes (4 entries).
        abi_call4!(LYT_BASE_P_PANE_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_13A8u32), this + 0x210, 4);
        // observed: N_wCCGuide_00 panes (2 entries).
        abi_call4!(LYT_BASE_N_PANE_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_13D0u32), this + 0x220, 2);
        // observed: T_titleWorld_00 group (3, 6).
        abi_call5!(LYT_BASE_T_PANE_NAME_REGISTER, guide.layout().addr(), crate::platform::rel(0x8082_1428u32), crate::platform::rel(0x807D_0A50u32), 3, 6);
    }
    loaded != 0
}
