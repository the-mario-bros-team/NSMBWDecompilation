//! The frame an original function opens, read from its prologue.

/// `mask(mb, me)` of `rlwinm`: ones from bit `mb` to `me` (big-endian bits).
fn rotate_mask(mb: u32, me: u32) -> u32 {
    let (hi, lo) = (u32::MAX >> mb, u32::MAX << (31 - me));
    if mb <= me { hi & lo } else { hi | lo }
}

/// Bytes the prologue in `words` subtracts from `r1`, 0 when unknown.
///
/// Reads `stwu r1,-N(r1)` directly. For `stwux r1,r1,rX` it folds the
/// straight-line integer setup before it (`li`/`lis`/`ori`/`addi`/`subfic`/
/// `neg`/`add`/`subf`/`mr`/`rlwinm`) and uses `-rX`; a size that depends on a
/// value only known at run time (an argument, memory, or `r1` itself) stays 0.
/// Stops at the first control transfer, as the stack-adjusting `stwu` search
/// always has.
pub fn frame_size(words: impl IntoIterator<Item = u32>) -> u32 {
    frame_size_from(words, None)
}

/// [`frame_size`] when `r1` at entry is known, so an aligning `stwux` whose
/// size is computed from `r1` (`rlwinm`/`andi.`/`and`/`andc`/`subf`...) folds
/// to its exact value. Anything else run-time dependent still returns 0.
pub fn frame_size_with_sp(words: impl IntoIterator<Item = u32>, entry_r1: u32) -> u32 {
    frame_size_from(words, Some(entry_r1))
}

fn frame_size_from(words: impl IntoIterator<Item = u32>, entry_r1: Option<u32>) -> u32 {
    let mut gpr: [Option<u32>; 32] = [None; 32];
    gpr[1] = entry_r1;
    for w in words.into_iter().take(8) {
        if w & 0xffff_8000 == 0x9421_8000 {
            return u32::from((w as i16).unsigned_abs());
        }
        if matches!(w >> 26, 3 | 16..=19) || w & 0xfc00_07fe == 0x7c00_0008 {
            break; // twi, branches, sc, rfi, or tw
        }
        let (rd, ra, rb) = (((w >> 21) & 31) as usize, ((w >> 16) & 31) as usize, ((w >> 11) & 31) as usize);
        let imm = i32::from(w as i16) as u32;
        let (r_d, r_a, r_b) = (gpr[rd], gpr[ra], gpr[rb]);
        match w >> 26 {
            14 => gpr[rd] = if ra == 0 { Some(imm) } else { r_a.map(|a| a.wrapping_add(imm)) },
            15 => {
                let hi = (w & 0xffff) << 16;
                gpr[rd] = if ra == 0 { Some(hi) } else { r_a.map(|a| a.wrapping_add(hi)) };
            }
            8 => gpr[rd] = r_a.map(|a| imm.wrapping_sub(a)),
            28 => gpr[ra] = r_d.map(|s| s & (w & 0xffff)),
            29 => gpr[ra] = r_d.map(|s| s & (w << 16)),
            24 => gpr[ra] = r_d.map(|s| s | (w & 0xffff)),
            25 => gpr[ra] = r_d.map(|s| s | (w << 16)),
            21 => {
                let (sh, mb, me) = ((w >> 11) & 31, (w >> 6) & 31, (w >> 1) & 31);
                gpr[ra] = r_d.map(|s| s.rotate_left(sh) & rotate_mask(mb, me));
            }
            31 => match (w >> 1) & 0x3ff {
                183 if rd == 1 && ra == 1 => {
                    // stwux r1,r1,rb: r1 += rb, so the frame is -rb.
                    return match r_b.map(|b| b as i32) {
                        Some(b) if b < 0 => b.unsigned_abs(),
                        _ => 0,
                    };
                }
                266 => gpr[rd] = r_a.zip(r_b).map(|(a, b)| a.wrapping_add(b)),
                40 => gpr[rd] = r_a.zip(r_b).map(|(a, b)| b.wrapping_sub(a)),
                104 => gpr[rd] = r_a.map(u32::wrapping_neg),
                28 => gpr[ra] = r_d.zip(r_b).map(|(s, b)| s & b),
                60 => gpr[ra] = r_d.zip(r_b).map(|(s, b)| s & !b),
                444 => gpr[ra] = r_d.zip(r_b).map(|(s, b)| s | b),
                // Stores write memory only; everything else may write rd or ra.
                151 | 215 | 407 | 663 | 727 | 150 | 662 | 918 => {}
                _ => {
                    gpr[rd] = None;
                    gpr[ra] = None;
                }
            },
            // D-form stores leave registers alone (update forms change ra).
            36 | 38 | 44 | 47 | 52 | 54 => {}
            37 | 39 | 45 | 53 | 55 => gpr[ra] = None,
            _ => {
                gpr[rd] = None;
                gpr[ra] = None;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{frame_size, frame_size_with_sp};

    const STWU_N32: u32 = 0x9421_ffe0; // stwu r1,-32(r1)
    const STWUX_R12: u32 = 0x7c21_616e; // stwux r1,r1,r12
    const STWUX_R11: u32 = 0x7c21_596e; // stwux r1,r1,r11

    #[test]
    fn plain_stwu_and_stop_at_branch() {
        assert_eq!(frame_size([0x7c08_02a6, STWU_N32]), 32);
        assert_eq!(frame_size([0x4800_0005, STWU_N32]), 0);
        assert_eq!(frame_size([0x6000_0000; 8].into_iter().chain([STWU_N32])), 0);
    }

    #[test]
    fn stwux_with_constant_size() {
        // li r12,-0x40 ; stwux r1,r1,r12
        assert_eq!(frame_size([0x3980_ffc0, STWUX_R12]), 0x40);
        // lis r12,-1 ; ori r12,r12,0xf020 ; stwux  => -0xfe0
        assert_eq!(frame_size([0x3d80_ffff, 0x618c_f020, STWUX_R12]), 0x0fe0);
    }

    #[test]
    fn stwux_subfic_and_aligned_size() {
        // mr r12,r1 ; li r11,0 ; subfic r11,r11,-16352 ; stwux r1,r1,r11 => 0x3fe0
        assert_eq!(frame_size([0x7c2c_0b78, 0x3960_0000, 0x216b_c020, STWUX_R11]), 0x3fe0);
        // li r11,0x7f ; rlwinm r11,r11,0,0,26 (align 32) ; neg r11,r11 ; stwux => 0x60
        assert_eq!(frame_size([0x3960_007f, 0x556b_0034, 0x7d6b_00d0, STWUX_R11]), 0x60);
    }

    #[test]
    fn runtime_dependent_size_stays_zero() {
        // neg r12,r3 ; stwux  (size from an argument)
        assert_eq!(frame_size([0x7d83_00d0, STWUX_R12]), 0);
        // mr r12,r1 ; neg r12,r12 ; stwux (depends on r1)
        assert_eq!(frame_size([0x7c2c_0b78, 0x7d8c_00d0, STWUX_R12]), 0);
        // li r12,-64 ; lwz r12,0(r3) ; stwux (loaded value clobbers it)
        assert_eq!(frame_size([0x3980_ffc0, 0x8183_0000, STWUX_R12]), 0);
        // positive displacement is not a frame
        assert_eq!(frame_size([0x3980_0040, STWUX_R12]), 0);
        // a branch before the stwux stops the search
        assert_eq!(frame_size([0x3980_ffc0, 0x4800_0005, STWUX_R12]), 0);
    }

    #[test]
    fn stores_keep_the_scratch_value() {
        // li r12,-64 ; stw r12,8(r3) ; stwux
        assert_eq!(frame_size([0x3980_ffc0, 0x9183_0008, STWUX_R12]), 0x40);
    }

    #[test]
    fn stwux_size_from_entry_r1() {
        // rlwinm r11,r1,0,28,31 (r1&15) ; subfic r11,r11,-0x40 ; stwux r1,r1,r11
        let words = [0x542b_073e, 0x216b_ffc0, STWUX_R11];
        assert_eq!(frame_size(words), 0);
        assert_eq!(frame_size_with_sp(words, 0x8040_0000), 0x40);
        assert_eq!(frame_size_with_sp(words, 0x8040_0008), 0x48);
        assert_eq!(frame_size_with_sp(words, 0x8040_000f), 0x4f);
        // a size from an argument stays unknown even with r1 known
        assert_eq!(frame_size_with_sp([0x7d83_00d0, STWUX_R12], 0x8040_0008), 0);
    }

    #[test]
    fn stwux_of_0x800cec10() {
        // rlwinm r11,r1,0,27,31 ; mr r12,r1 ; subfic r11,r11,-16352 ; stwux r1,r1,r11
        let words = [0x542b_06fe, 0x7c2c_0b78, 0x216b_c020, STWUX_R11];
        assert_eq!(frame_size(words), 0);
        assert_eq!(frame_size_with_sp(words, 0x8043_fba0), 0x3fe0);
        assert_eq!(frame_size_with_sp(words, 0x8043_fba8), 0x3fe8);
        assert_eq!(frame_size_with_sp(words, 0x8043_fbbf), 0x3fe0 + 31);
    }
}
