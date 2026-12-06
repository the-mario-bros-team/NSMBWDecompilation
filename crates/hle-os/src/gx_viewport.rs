//! E1 GX viewport staging and scalar XF packet construction.

use super::gx_projection::{read_word, state_address};
use guest_cpu::fp::{double_to_single, force25, round_single, single_to_double};
use guest_mem::Mem;

const VIEWPORT: u32 = 0x544;
const DIRTY: u32 = 0x5fc;
const VIEWPORT_DIRTY: u32 = 0x1000_0000;
const HALF: u32 = 0x4dd0;
const BIAS: u32 = 0x4dcc;
pub(super) const RECORD_BYTES: usize = 32;
pub(super) const PACKET_BYTES: usize = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewportState {
    Set,
    SetJitter,
}

impl ViewportState {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::Set => 0x28,
            Self::SetJitter => 0x38,
        }
    }

    pub(super) fn execute(
        self,
        mem: &mut Mem,
        r2: u32,
        field: u32,
        fprs: &[[f64; 2]; 32],
    ) -> Option<()> {
        let state = state_address(mem, r2)?;
        let address = state.checked_add(VIEWPORT)?;
        let dirty_address = state.checked_add(DIRTY)?;
        let dirty = read_word(mem, dirty_address)? | VIEWPORT_DIRTY;
        let mut values: [[u8; 4]; 6] =
            std::array::from_fn(|i| double_to_single(fprs[i + 1][0].to_bits()).to_be_bytes());
        if self == Self::SetJitter && field == 0 {
            let half = read_float(mem, r2.checked_sub(HALF)?)?;
            let y = round_single(fprs[2][0] - half);
            values[1] = double_to_single(y.to_bits()).to_be_bytes();
        }
        mem.ram_mut(address, PACKET_BYTES)?
            .copy_from_slice(values.as_flattened());
        mem.ram_mut(dirty_address, 4)?
            .copy_from_slice(&dirty.to_be_bytes());
        Some(())
    }
}

pub(super) fn record_address(mem: &Mem, r2: u32) -> Option<u32> {
    state_address(mem, r2)?.checked_add(VIEWPORT)
}

pub(super) fn constant_addresses(r2: u32) -> Option<[u32; 2]> {
    Some([r2.checked_sub(HALF)?, r2.checked_sub(BIAS)?])
}

pub(super) fn xf_words(mem: &Mem, record: &[u8], [half, bias]: [u32; 2]) -> Option<[[u8; 4]; 6]> {
    let half = read_float(mem, half)?;
    let bias = read_float(mem, bias)?;
    let [x, y, width, height, near, far, offset, depth] =
        <[[u8; 4]; 8]>::try_from(record.as_chunks::<4>().0)
            .ok()?
            .map(|word| float(u32::from_be_bytes(word)));
    let scale_x = round_single(width * force25(half));
    let half_height = round_single(height * force25(half));
    let far_depth = round_single(far * force25(depth));
    let near_depth = round_single(near * force25(depth));
    Some(
        [
            scale_x,
            -half_height,
            round_single(far_depth - near_depth),
            round_single(bias + round_single(x + scale_x)),
            round_single(bias + round_single(y + half_height)),
            round_single(far_depth + offset),
        ]
        .map(|value| double_to_single(value.to_bits()).to_be_bytes()),
    )
}

fn read_float(mem: &Mem, address: u32) -> Option<f64> {
    Some(float(read_word(mem, address)?))
}

fn float(bits: u32) -> f64 {
    f64::from_bits(single_to_double(bits))
}
