//! Shared native E1 sound, layout and EGG handlers. The selector checks
//! whole blocks, including the final call, branch or fall-through.
//! Register results are published only once all guest accesses succeed.

use super::edits::Edits;
use super::gx_transform::{available, double, paired, single};
use super::nw4r_g3d::{fadds, fmuls, fsubs};
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{byte, compare, fingerprint, pop, result, word, Cpu, Mem, Native};
use guest_cpu::{fp, SPR_GQR0, XER_CA};

mod records;
use records::{Dispatch, MixLevel, SavedFloat, Vertex};
#[cfg(test)]
mod tests;

fn condition(c: &mut Cpu, order: std::cmp::Ordering) {
    let cr = c.cr;
    compare(c, order);
    c.cr = (cr & !0x0f00_0000) | ((c.cr >> 4) & 0x0f00_0000);
}

fn float_order(c: &mut Cpu, left: f64, right: f64) {
    let code = fp::compare(left, right);
    c.cr = (c.cr & 0x0fff_ffff) | (code << 28);
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
}

fn carry(c: &mut Cpu, set: bool) {
    c.xer = if set { c.xer | XER_CA } else { c.xer & !XER_CA };
}

fn quotient(n: u32, d: u32) -> u32 {
    let n = n as i32;
    n.checked_div(d as i32).unwrap_or(n >> 31) as u32
}

fn ratio(n: f64, d: f64) -> f64 {
    fp::round_single(if n.is_nan() {
        f64::from_bits(n.to_bits() | (1 << 51))
    } else {
        n / d
    })
}

fn resume<const SRC: usize, const DEST: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, DEST, c.pc + 8)
}

fn callback<const SRC: usize, const SLOT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dispatch = Dispatch::read(m, c.gpr[SRC], SLOT)?;
    dispatch.invoke(c)
}

mod archive;
mod channels;
mod cleanup;
mod command;
mod controller;
mod display;
mod draw;
mod heap;
mod layout;
mod lighting;
mod message;
mod mix;
mod players;
mod sequence;
mod shared;
mod storage;
mod stream;
mod system;
mod texture;
mod voice;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run) = lookup(pc, words.len()).or_else(|| cleanup::lookup(pc, words.len()))?;
    (fingerprint(words) == expected).then_some(run)
}

fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        (0x8026_3768..=0x8026_9ee0, n) => channels::table::lookup(pc, n)?,
        (0x8026_e2b0..=0x8026_f4c0 | 0x8027_1ce0 | 0x8027_1ce8 | 0x8027_33a8..=0x8027_3410, n) => {
            command::table::lookup(pc, n)?
        }
        (0x8026_a010..=0x8027_1ff4, n) => players::table::lookup(pc, n)?,
        (0x8027_2008..=0x8027_5d40, n) => sequence::table::lookup(pc, n)?,
        (0x8027_6660..=0x8027_ab74, n) => archive::table::lookup(pc, n)?,
        (0x8027_b290..=0x8027_c94c, n) => system::table::lookup(pc, n)?,
        (0x8027_d660..=0x8027_ffe0, n) => stream::table::lookup(pc, n)?,
        (0x8028_0004..=0x8028_28e8, n) => voice::table::lookup(pc, n)?,
        (0x8028_2920..=0x8028_91a8, n) => mix::table::lookup(pc, n)?,
        (0x8029_5780..=0x802a_f6e0, n) => layout::table::lookup(pc, n)?,
        (0x802b_1c80..=0x802b_8ff0, n) => storage::table::lookup(pc, n)?,
        (0x802b_9170..=0x802b_acd8, n) => heap::table::lookup(pc, n)?,
        (0x802b_b000..=0x802b_cfc0, n) => display::table::lookup(pc, n)?,
        (0x802b_d014..=0x802b_f050, n) => controller::table::lookup(pc, n)?,
        (0x802c_0240..=0x802c_17a0, n) => texture::table::lookup(pc, n)?,
        (0x802c_2700..=0x802c_7de0, n) => draw::table::lookup(pc, n)?,
        (0x802c_b930..=0x802c_d960, n) => lighting::table::lookup(pc, n)?,
        (0x802d_7860..=0x802d_7a80, n) => message::lookup(pc, n)?,
        _ => return None,
    })
}
