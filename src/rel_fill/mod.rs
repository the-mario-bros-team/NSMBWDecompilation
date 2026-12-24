//! REL functions the name table never listed.

pub mod profile_00;
pub mod bases_00;
pub mod bases_01;
pub mod bases_02;
pub mod bases_03;
pub mod bases_04;
pub mod bases_05;
pub mod bases_06;
pub mod bases_07;
pub mod bases_08;
pub mod bases_09;
pub mod bases_10;
pub mod bases_11;
pub mod bases_12;
pub mod bases_13;
pub mod enemies_00;
pub mod enemies_01;
pub mod enemies_02;
pub mod enemies_03;
pub mod enemies_04;
pub mod enemies_05;
pub mod enemies_06;
pub mod enemies_07;
pub mod en_boss_00;
pub mod en_boss_01;
pub mod en_boss_02;

/// `fctiwz`: toward zero, saturating, and the integer minimum for NaN.
pub(crate) fn fctiwz(value: f32) -> u32 {
    if value.is_nan() {
        0x8000_0000
    } else {
        value as i32 as u32
    }
}
