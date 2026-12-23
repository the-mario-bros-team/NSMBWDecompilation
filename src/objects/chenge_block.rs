//! `daChengeBlock_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaChengeBlock};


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
pub unsafe fn class_init_80673da0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3C0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_AA24));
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
pub unsafe fn update_on_masked_words_change_806741e0(this: usize) {
    let masks = platform::read_u32(0x8042_A078) as usize;
    let first = platform::read_u32(this + DActor::OFFSET_UNK_358) & platform::read_u32(masks);
    let second = DaChengeBlock::at(this).unk_35c() & platform::read_u32(masks + 4);
    let changed = second != DaChengeBlock::at(this).unk_39c()
        || first != DaChengeBlock::at(this).unk_398();

    if DaChengeBlock::at(this).unk_3a8() == 0 {
        if changed {
            if second == 0 && first == 0 {
                abi_call3!(crate::platform::rel(0x8067_3F50), this, 1, 0);
                DaChengeBlock::at(this).set_unk_3b8(0);
            } else {
                abi_call3!(crate::platform::rel(0x8067_3F50), this, 0, 0);
                DaChengeBlock::at(this).set_unk_3b8(1);
            }
            DaChengeBlock::at(this).set_unk_39c(second);
            DaChengeBlock::at(this).set_unk_398(first);
            if DaChengeBlock::at(this).unk_3b0() != 0 {
                abi_call1!(0x8016_2510, this);
            }
        }
    } else if changed {
        if second == 0 && first == 0 {
            abi_call3!(crate::platform::rel(0x8067_3F50), this, 0, 0);
            DaChengeBlock::at(this).set_unk_3b8(0);
        } else {
            abi_call3!(crate::platform::rel(0x8067_3F50), this, 1, 0);
            DaChengeBlock::at(this).set_unk_3b8(1);
        }
        DaChengeBlock::at(this).set_unk_39c(second);
        DaChengeBlock::at(this).set_unk_398(first);
        if DaChengeBlock::at(this).unk_3b0() != 0 {
            abi_call1!(0x8016_2510, this);
        }
    }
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
pub unsafe fn emit_burst_grid_80673f50(this: usize, flag: usize, mode: i32) {
    // observed: `fctiwz` of the position, then `rlwinm ...,0,16,27` (mask the
    // low four bits) before the loop. The y term is the negated position.
    let x_base = (DBaseActor::at(this).pos().x() as i32) & !0xF;
    let mut y = (-(DBaseActor::at(this).pos().y()) as i32) & !0xF;
    let toggled = DaChengeBlock::at(this).unk_3b4() != 2;
    let mut row_toggle = if toggled { 1u32 } else { 0 };
    let mut cell_toggle = row_toggle;
    let burst = if flag != 0 {
        platform::read_u16(crate::platform::rel(0x807C_91E8) + DaChengeBlock::at(this).unk_3ac() as usize * 2)
    } else {
        0
    };
    let eight = platform::read_f32(crate::platform::rel(0x807C_91F4)); // 8.0
    let gfx = platform::read_u32(0x8042_9DD0);

    let mut row = 0u32;
    while (row & 0xFFFF) < DaChengeBlock::at(this).unk_3a4() {
        let mut col = 0u32;
        let mut x = x_base;
        while (col & 0xFFFF) < DaChengeBlock::at(this).unk_3a0() {
            if cell_toggle != 0 {
                draw_screen_line(gfx, x, y, burst as u32);
                if mode == 0 {
                    // observed: `-(u16)y` is materialised with `neg` +
                    // `xoris ...,0x8000`, so the conversion is signed.
                    let neg_y = 0u32.wrapping_sub((y as u16) as u32) as i32;
                    if flag == 0 {
                        if DaChengeBlock::at(this).unk_3ac() != 2 {
                            let vec = crate::platform::GuestLocal::new( [
                                eight + (x as u16) as f32,
                                (neg_y as f32) - eight,
                                DBaseActor::at(this).pos().z(),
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
                            DBaseActor::at(this).pos().z(),
                        ]);
                        if DaChengeBlock::at(this).unk_3ac() != 2 {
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
            if DaChengeBlock::at(this).unk_3b4() != 0 {
                cell_toggle ^= 1;
            }
            x += 0x10;
            col += 1;
        }
        if DaChengeBlock::at(this).unk_3b4() != 0 {
            row_toggle ^= 1;
            cell_toggle = row_toggle;
        }
        y += 0x10;
        row += 1;
    }
}
