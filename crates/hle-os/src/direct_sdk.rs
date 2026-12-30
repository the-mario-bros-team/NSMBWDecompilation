//! Optional E1 native implementations of residual SDK blocks. Selection
//! runs once on private compiled tables. The CPU rechecks all live words
//! before binding a decoded slot and invalidates it when the code changes.

use guest_cpu::direct::Native;

mod copy;
mod delay;
mod ptmf;
mod voice;

/// Select by E1 PC, instruction count and fingerprint, including branches.
///
/// # Original
/// The E1 copy, delay, member dispatch and voice parameter routines.
/// # Confidence
/// Differential tests compare registers, branches and RAM with single steps.
pub fn select(pc: u32, words: &[u32]) -> Option<Native> {
    copy::select(pc, words)
        .or_else(|| delay::select(pc, words))
        .or_else(|| ptmf::select(pc, words))
        .or_else(|| voice::select(pc, words))
}

// FNV-1a of the full guest-order block, following nested_strcmp.
fn fingerprint(words: &[u32]) -> u64 {
    words
        .iter()
        .flat_map(|word| word.to_be_bytes())
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}
