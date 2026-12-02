//! `daChengeBlock_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daCastleLemmyThrowBall_c` actor (`0x3C0` bytes).
///
/// Allocates the object, runs the base constructor `0x80064110` (Ghidra drops
/// its `this` argument), and installs class vtable `0x807EAA24` at `+0x60`.
///
/// # Original
/// `FUN_80673da0`, `0x80673DA0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80673da0_FUN_80673da0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates `0x3C0` bytes and writes the class vtable.
///
/// # Safety
/// The allocator `0x801628C0` and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `daCastleLemmyThrowBall_c` state table.
pub unsafe fn fn_80673da0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3C0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807E_AA24));
    }
    actor
}

/// Watches the two masked player-input words and updates the flag actor.
///
/// When either masked word differs from the latched `+0x398`/`+0x39C` pair, it
/// calls `0x80673F50` with the inverted selection and writes the `+0x3B8`
/// latch; the inversion depends on the `+0x3A8` mode. The `+0x3B0` callback is
/// notified on every change.
///
/// # Original
/// - Ghidra: `FUN_806741e0` at `0x806741e0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806741e0_FUN_806741e0.c`
///
/// # Arguments
/// * `this` - flag/actor with the latched input pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80673F50` and optionally `0x80162510`; writes the latch fields.
///
/// # Safety
/// `this` must be live and the input mask globals readable.
///
/// # Confidence
/// medium - the two branches are literal mirrors; the input-mask semantics and
/// the `0x80673F50` prototype are inferred.
pub unsafe fn fn_806741e0(this: usize) {
    let masks = platform::read_u32(0x8042_A078) as usize;
    let first = platform::read_u32(this + 0x358) & platform::read_u32(masks);
    let second = platform::read_u32(this + 0x35C) & platform::read_u32(masks + 4);
    let changed = second != platform::read_u32(this + 0x39C)
        || first != platform::read_u32(this + 0x398);

    if platform::read_i32(this + 0x3A8) == 0 {
        if changed {
            if second == 0 && first == 0 {
                abi_call3!(crate::platform::rel(0x8067_3F50), this, 1, 0);
                platform::write_u16(this + 0x3B8, 0);
            } else {
                abi_call3!(crate::platform::rel(0x8067_3F50), this, 0, 0);
                platform::write_u16(this + 0x3B8, 1);
            }
            platform::write_u32(this + 0x39C, second);
            platform::write_u32(this + 0x398, first);
            if platform::read_u32(this + 0x3B0) != 0 {
                abi_call1!(0x8016_2510, this);
            }
        }
    } else if changed {
        if second == 0 && first == 0 {
            abi_call3!(crate::platform::rel(0x8067_3F50), this, 0, 0);
            platform::write_u16(this + 0x3B8, 0);
        } else {
            abi_call3!(crate::platform::rel(0x8067_3F50), this, 1, 0);
            platform::write_u16(this + 0x3B8, 1);
        }
        platform::write_u32(this + 0x39C, second);
        platform::write_u32(this + 0x398, first);
        if platform::read_u32(this + 0x3B0) != 0 {
            abi_call1!(0x8016_2510, this);
        }
    }
}

/// Reports whether a player slot exists and its controller value is nonzero.
///
/// Returns `0` when `0x80095240` finds no player manager; otherwise it queries
/// `0x80064F50(actor, 2)` and returns `countLeadingZeros(result) >> 5`, i.e. `1`
/// for zero and `0` for any other value.
///
/// # Original
/// - Ghidra: `FUN_80674470` at `0x80674470` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674470_FUN_80674470.c`
///
/// # Arguments
/// * `actor` - value passed through to `0x80064F50` (the C declares it
///   `undefined4`).
///
/// # Returns
/// `1` when the query result is zero, `0` otherwise, or `0` without a manager.
///
/// # Side effects
/// Calls `0x80095240` and `0x80064F50`.
///
/// # Safety
/// The global manager must be live.
///
/// # Confidence
/// high - the branch and the `countLeadingZeros` expression are literal.
pub unsafe fn fn_80674470(actor: u32) -> u32 {
    if platform::call1(0x8009_5240, actor) == 0 {
        return 0;
    }
    let result = abi_call2!(0x8006_4F50, actor, 2);
    result.leading_zeros() >> 5
}

/// Loads the `choropoo` model and binds its `choropoo_hole` pane.
///
/// Builds the wrapper at `+0x524`, loads `g3d/choropoo.brres` through
/// `0x800DF180`, creates the `choropoo` model, binds the `choropoo_hole` pane
/// into the `+0x544` animation object and finishes with `0x80064BD0` and
/// `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_806744f0` at `0x806744f0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806744f0_FUN_806744f0.c`
///
/// # Arguments
/// * `this` - live choropoo actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES archive, creates the model, binds the pane and destroys the
/// temporary archive handle.
///
/// # Safety
/// The NW4R archive/model helpers and the `+0x524` wrapper must be live.
///
/// # Confidence
/// high - both resource names and every call argument are literal.
pub unsafe fn fn_806744f0(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_AB18u32),
        crate::platform::rel(0x807E_AB04u32)
    );
    platform::write_u32(this + 0x540, archive);
    let mut model_name = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, this + 0x540, crate::platform::rel(0x807E_AB24u32))]);
    abi_call6!(
        0x8016_9D90,
        this + 0x544,
        model_name.as_mut_ptr() as usize,
        this + 0x524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, this + 0x544);
    abi_call1!(0x8006_90E0, this + 0x524);
}

/// Walks a 16-pixel grid and emits the Lemmy throw-ball burst points.
///
/// Starting from the actor's position (truncated to 16-pixel cells) the body
/// walks `+0x3A4` rows by `+0x3A0` columns. Every active cell draws one line;
/// when `mode` is zero it also spawns the `Wm_en_burst_ss` sprite at the cell,
/// with a different vertical anchor and an extra sound call for `flag == 0`.
///
/// # Original
/// - Ghidra: `FUN_80673f50` at `0x80673F50` (656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80673f50_FUN_80673f50.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC`/`+0xB0`/`+0xB4`, sprite id `+0x3AC`,
///   columns `+0x3A0`, rows `+0x3A4`, toggles `+0x3B4`.
/// * `flag` - when zero the first arm also posts the sound and skips the
///   `+0x3AC == 2` cell; when nonzero only the sprite call remains.
/// * `mode` - nonzero suppresses the sprite/sound block entirely.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80077860` per cell, `0x8016C890`/`0x8006A4B0`/`0x80198C30` in the
/// sprite arm, and reads the six-entry `u16` table at `0x807C91E8`.
///
/// # Safety
/// `this` must be a live actor and the graphics/sound singletons initialised.
///
/// # Confidence
/// high - the six paired-single words are only the `f29`/`f30`/`f31` spill, and
/// both toggles and both sign arms are literal.
pub unsafe fn fn_80673f50(this: usize, flag: usize, mode: i32) {
    // observed: `fctiwz` of the position, then `rlwinm ...,0,16,27` (mask the
    // low four bits) before the loop. The y term is the negated position.
    let x_base = (platform::read_f32(this + 0xAC) as i32) & !0xF;
    let mut y = (-(platform::read_f32(this + 0xB0)) as i32) & !0xF;
    let toggled = platform::read_u32(this + 0x3B4) != 2;
    let mut row_toggle = if toggled { 1u32 } else { 0 };
    let mut cell_toggle = row_toggle;
    let burst = if flag != 0 {
        platform::read_u16(crate::platform::rel(0x807C_91E8) + platform::read_u32(this + 0x3AC) as usize * 2)
    } else {
        0
    };
    let eight = platform::read_f32(crate::platform::rel(0x807C_91F4)); // 8.0
    let gfx = platform::read_u32(0x8042_9DD0);

    let mut row = 0u32;
    while (row & 0xFFFF) < platform::read_u32(this + 0x3A4) {
        let mut col = 0u32;
        let mut x = x_base;
        while (col & 0xFFFF) < platform::read_u32(this + 0x3A0) {
            if cell_toggle != 0 {
                draw_screen_line(gfx, x, y, burst as u32);
                if mode == 0 {
                    // observed: `-(u16)y` is materialised with `neg` +
                    // `xoris ...,0x8000`, so the conversion is signed.
                    let neg_y = 0u32.wrapping_sub((y as u16) as u32) as i32;
                    if flag == 0 {
                        if platform::read_u32(this + 0x3AC) != 2 {
                            let vec = crate::platform::GuestLocal::new( [
                                eight + (x as u16) as f32,
                                (neg_y as f32) - eight,
                                platform::read_f32(this + 0xB4),
                            ]);
                            abi_call5!(
                                0x8016_C890,
                                crate::platform::rel(0x807E_AA14u32),
                                0,
                                ((vec.as_ptr() as *const [f32; 3])) as u32,
                                0,
                                0
                            );
                            let mut packed = crate::platform::GuestLocal::new( [0u32; 2]);
                            abi_call2!(
                                0x8006_A4B0,
                                packed.as_mut_ptr() as usize,
                                ((vec.as_ptr() as *const [f32; 3])) as u32
                            );
                            abi_call4!(
                                0x8019_8C30,
                                platform::read_u32(0x8042_9D60),
                                628,
                                packed.as_ptr() as usize,
                                0
                            );
                        }
                    } else {
                        let vec = crate::platform::GuestLocal::new( [
                            eight + (x as u16) as f32,
                            eight + neg_y as f32,
                            platform::read_f32(this + 0xB4),
                        ]);
                        if platform::read_u32(this + 0x3AC) != 2 {
                            abi_call5!(
                                0x8016_C890,
                                crate::platform::rel(0x807E_AA14u32),
                                0,
                                ((vec.as_ptr() as *const [f32; 3])) as u32,
                                0,
                                0
                            );
                        }
                    }
                }
            }
            if platform::read_u32(this + 0x3B4) != 0 {
                cell_toggle ^= 1;
            }
            x += 0x10;
            col += 1;
        }
        if platform::read_u32(this + 0x3B4) != 0 {
            row_toggle ^= 1;
            cell_toggle = row_toggle;
        }
        y += 0x10;
        row += 1;
    }
}

/// Dispatches virtual slot `0x10` on the `0x394` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_806744c0` at `0x806744C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806744c0_FUN_806744c0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x394`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x394) + 0x10)(this + 0x394)`.
///
/// # Safety
/// `this + 0x394` must hold a live vtable with a valid `0x10` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_806744c0(this: usize) -> u32 {
    vmethod0(this + 0x394, 0x10);
    1
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_80674840` at `0x80674840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674840_FUN_80674840.c`
///
/// # Arguments
/// * `this` - object with the `0x8015_F800` base, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0` and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object with a `0x8015_F800`-compatible base.
///
/// # Confidence
/// high - the guard, the `li r4,0` and the `ble` free test are literal; the
/// body matches [`fn_8067acd0`] byte for byte and the many already-translated
/// `0x8015_F800` destructors.
pub unsafe fn fn_80674840(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80674960` at `0x80674960` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674960_FUN_80674960.c`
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
/// - Ghidra: `FUN_80674960` at `0x80674960` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674960_FUN_80674960.c`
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
pub unsafe fn fn_80674960(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80674990` at `0x80674990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674990_FUN_80674990.c`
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
/// - Ghidra: `FUN_80674990` at `0x80674990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674990_FUN_80674990.c`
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
pub unsafe fn fn_80674990(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
