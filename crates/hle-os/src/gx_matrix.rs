//! Accounted SDK XF state uploads through the hardware gather pipe.

use super::{gx_projection, gx_viewport, AccountedLeaf};
use guest_cpu::{fp, Cpu};
use guest_mem::Mem;

const FIFO: u32 = 0xcc00_8000;
const XF_LOAD: u8 = 0x10;
const HEADER_BYTES: usize = 5;
const LIGHT_BYTES: usize = 64;
const MAX_PACKET_BYTES: usize = HEADER_BYTES + LIGHT_BYTES;
const BLR: u32 = 0x4e80_0020;
const STATE_POINTER_LOAD: u16 = 0x8000;
const VIEWPORT_HALF_LOAD: u16 = 0x100;
const VIEWPORT_BIAS_LOAD: u16 = 0x200;

/// E1 matrix, viewport, and light object XF uploads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatrixUpload {
    Position,
    Normal,
    Texture,
    Projection,
    Viewport,
    Light,
}

impl MatrixUpload {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::Position => 0x4c,
            Self::Normal => 0x54,
            Self::Texture => 0xb0,
            Self::Projection => 0x40,
            Self::Viewport => 0x8c,
            Self::Light => 0x7c,
        }
    }

    fn payload_bytes(self, format: u32) -> Option<usize> {
        match self {
            Self::Position => Some(48),
            Self::Normal => Some(36),
            Self::Texture => match format {
                0 => Some(48),
                1 => Some(32),
                _ => None,
            },
            Self::Projection => Some(gx_projection::RECORD_BYTES),
            Self::Viewport => Some(gx_viewport::PACKET_BYTES),
            Self::Light => Some(LIGHT_BYTES),
        }
    }

    fn header(self, index: u32, payload_bytes: usize) -> u32 {
        match self {
            Self::Position => 0x000b_0000 | index.wrapping_mul(4),
            Self::Normal => 0x0008_0000 | index.wrapping_mul(3).wrapping_add(0x400),
            Self::Projection => 0x0006_1020,
            Self::Viewport => 0x0005_101a,
            Self::Light => {
                let slot = (31u32.wrapping_sub(index.leading_zeros()) << 4) & 0x70;
                0x000f_0600 | slot
            }
            Self::Texture => {
                let address = if index < 0x40 {
                    index * 4
                } else {
                    (index - 0x40).wrapping_mul(4).wrapping_add(0x500)
                };
                (((payload_bytes as u32 / 4) - 1) << 16) | address
            }
        }
    }

    pub(super) fn run(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let Some(payload_bytes) = self.payload_bytes(cpu.gpr[5]) else {
            return AccountedLeaf::Unsupported;
        };
        let remaining = end.saturating_sub(cpu.cycles);
        let maximum = u64::from(self.return_offset() / 4 + 1);
        if self != Self::Texture && remaining <= maximum {
            return AccountedLeaf::Poll;
        }
        let marker = if self == Self::Light {
            let Some(address) = gx_projection::state_address(mem, cpu.gpr[2])
                .and_then(|state| state.checked_add(2))
            else {
                return AccountedLeaf::Unsupported;
            };
            Some(address)
        } else {
            None
        };
        let Some((returned, packet, paired_second_words)) =
            self.prepare(pc, cpu, mem, payload_bytes, marker)
        else {
            return AccountedLeaf::Unsupported;
        };
        let retired = returned.cycles - cpu.cycles;
        if retired >= remaining {
            return AccountedLeaf::Poll;
        }

        // Deliver the verified stores in PPC order. Both words of a paired
        // store enter the same gather page, and each 32-byte burst follows
        // the ordinary linked or display-list path in Hw.
        mem.mmio.write(FIFO, 1, u32::from(XF_LOAD));
        mem.mmio
            .write(FIFO, 4, self.header(cpu.gpr[4], payload_bytes));
        let words = packet[HEADER_BYTES..HEADER_BYTES + payload_bytes]
            .as_chunks::<4>()
            .0;
        for (index, &word) in words.iter().enumerate() {
            let second = paired_second_words & (1 << index) != 0;
            mem.mmio
                .write(FIFO + 4 * u32::from(second), 4, u32::from_be_bytes(word));
        }
        if let Some(address) = marker {
            mem.write_u16(address, 1)
                .expect("validated GX light marker");
        }
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    fn prepare(
        self,
        pc: u32,
        cpu: &Cpu,
        mem: &mut Mem,
        payload_bytes: usize,
        marker: Option<u32>,
    ) -> Option<(Cpu, [u8; MAX_PACKET_BYTES], u16)> {
        let terminal = pc.checked_add(self.return_offset())?;
        let code = mem.ram(pc, self.return_offset() as usize + 4)?;
        if code.last_chunk::<4>()? != &BLR.to_be_bytes() {
            return None;
        }
        let (source, state_slot) = match self {
            Self::Projection => (
                gx_projection::record_address(mem, cpu.gpr[2])?,
                Some(gx_projection::state_slot(cpu.gpr[2])?),
            ),
            Self::Viewport => (
                gx_viewport::record_address(mem, cpu.gpr[2])?,
                Some(gx_projection::state_slot(cpu.gpr[2])?),
            ),
            Self::Light if cpu.gpr[3] & 3 == 0 => {
                (cpu.gpr[3], Some(gx_projection::state_slot(cpu.gpr[2])?))
            }
            _ if cpu.gpr[3] & 3 == 0 => (cpu.gpr[3], None),
            _ => return None,
        };
        let viewport_constants = if self == Self::Viewport {
            Some(gx_viewport::constant_addresses(cpu.gpr[2])?)
        } else {
            None
        };
        let source_bytes = match self {
            Self::Normal => 44,
            Self::Viewport => gx_viewport::RECORD_BYTES,
            _ => payload_bytes,
        };
        let matrix = mem.ram(source, source_bytes)?;
        if let Some(address) = marker {
            let marker = mem.ram(address, 2)?;
            if [code, matrix, mem.ram(state_slot?, 4)?]
                .iter()
                .any(|bytes| gx_projection::overlaps(marker, bytes))
            {
                return None;
            }
        }
        let mut packet = [0; MAX_PACKET_BYTES];
        packet[0] = XF_LOAD;
        packet[1..HEADER_BYTES]
            .copy_from_slice(&self.header(cpu.gpr[4], payload_bytes).to_be_bytes());
        let packet_len = HEADER_BYTES + payload_bytes;
        let payload = &mut packet[HEADER_BYTES..packet_len];
        match self {
            Self::Normal => {
                for (row, output) in payload.as_chunks_mut::<12>().0.iter_mut().enumerate() {
                    output.copy_from_slice(&matrix[16 * row..16 * row + 12]);
                }
            }
            Self::Projection => {
                let (mode, coefficients) = matrix.split_at(4);
                let (packed_coefficients, packed_mode) = payload.split_at_mut(24);
                packed_coefficients.copy_from_slice(coefficients);
                packed_mode.copy_from_slice(mode);
            }
            Self::Viewport => payload.copy_from_slice(
                gx_viewport::xf_words(mem, matrix, viewport_constants?)?.as_flattened(),
            ),
            Self::Light => payload[12..].copy_from_slice(&matrix[12..]),
            Self::Position | Self::Texture => payload.copy_from_slice(matrix),
        }
        let expected = &packet[..packet_len];
        let e1_normal = self == Self::Normal && super::gx_e1::matches(code, super::gx_e1::NORMAL);
        let mut returned = cpu.clone();
        let mut loaded = 0;
        let mut emitted = 0;
        let mut paired_second_words = 0;
        let mut acknowledged = false;
        loop {
            let at = returned.pc;
            if !(pc..=terminal).contains(&at) {
                return None;
            }
            let word = mem.read_u32(at).ok()?;
            if word == BLR {
                if at != terminal && self != Self::Texture {
                    return None;
                }
                break;
            }
            let opcode = word >> 26;
            match opcode {
                36 | 38 | 52 | 60 => {
                    let previous = emitted;
                    self.check_store(&returned, word, expected, &mut emitted)?;
                    if opcode == 60 {
                        let second = (previous - HEADER_BYTES) / 4 + 1;
                        paired_second_words |= 1 << second;
                    }
                    // The final BLR supplies the recorded CIA and return PC.
                    returned.pc += 4;
                    returned.cycles += 1;
                    continue;
                }
                44 if marker.is_some() => {
                    let reg = ((word >> 21) & 31) as usize;
                    if acknowledged
                        || emitted != packet_len
                        || Some(address(&returned, word)?) != marker
                        || returned.gpr[reg] as u16 != 1
                    {
                        return None;
                    }
                    acknowledged = true;
                    // Leave the marker staged until the full body validates.
                    returned.pc += 4;
                    returned.cycles += 1;
                    continue;
                }
                32 | 48 | 56 => {
                    let address = address(&returned, word)?;
                    let mask = if opcode == 32 && Some(address) == state_slot {
                        STATE_POINTER_LOAD
                    } else if opcode == 48
                        && viewport_constants.is_some_and(|[half, _]| half == address)
                    {
                        VIEWPORT_HALF_LOAD
                    } else if opcode == 48
                        && viewport_constants.is_some_and(|[_, bias]| bias == address)
                    {
                        VIEWPORT_BIAS_LOAD
                    } else {
                        self.load_mask(opcode, address, source, payload_bytes)?
                    };
                    if loaded & mask != 0 {
                        return None;
                    }
                    loaded |= mask;
                }
                7 | 14 | 15 | 21 | 24 | 25 => {}
                8 if self == Self::Light => {}         // subfic
                10 | 11 if self == Self::Texture => {} // cmplwi, cmpwi
                16 | 18 if self == Self::Texture && forward_branch(word, at, terminal) => {}
                31 if word & 0x7fe == (266 << 1) || word & 0x7fe == (444 << 1) => {} // add, or
                31 if self == Self::Light && word & 0x7fe == (26 << 1) => {}         // cntlzw
                // SMNE01 computes 3 * index as (index << 2) - index.
                31 if e1_normal && word == 0x7c84_0050 => {}
                59 if self == Self::Viewport && matches!((word >> 1) & 31, 20 | 21 | 25) => {}
                63 if self == Self::Viewport && matches!((word >> 1) & 1023, 40 | 72) => {}
                _ => return None,
            }
            returned.step(mem).ok()?;
        }
        let expected_loads = match self {
            Self::Normal => 0x777,
            Self::Projection => STATE_POINTER_LOAD | 0x7f,
            Self::Viewport => STATE_POINTER_LOAD | VIEWPORT_HALF_LOAD | VIEWPORT_BIAS_LOAD | 0xff,
            Self::Light => STATE_POINTER_LOAD | 0x1fff,
            Self::Position | Self::Texture => (1 << (payload_bytes / 4)) - 1,
        };
        if emitted != packet_len || loaded != expected_loads || acknowledged != marker.is_some() {
            return None;
        }
        returned.step(mem).ok()?;
        Some((returned, packet, paired_second_words))
    }

    fn load_mask(
        self,
        opcode: u32,
        address: u32,
        source: u32,
        payload_bytes: usize,
    ) -> Option<u16> {
        let offset = address.checked_sub(source)?;
        match (self, opcode) {
            (Self::Position | Self::Texture, 56)
                if offset < payload_bytes as u32 && offset.is_multiple_of(8) =>
            {
                Some(3 << (offset / 4))
            }
            (Self::Normal, 56) if offset <= 32 && offset.is_multiple_of(16) => {
                Some(3 << (offset / 4))
            }
            (Self::Normal, 48) if offset <= 40 && offset % 16 == 8 => Some(1 << (offset / 4)),
            (Self::Projection, 56) if offset <= 20 && offset % 8 == 4 => Some(3 << (offset / 4)),
            (Self::Projection, 32) if offset == 0 => Some(1),
            (Self::Light, 32) if offset == 12 => Some(1),
            (Self::Light, 48) if (16..64).contains(&offset) && offset.is_multiple_of(4) => {
                Some(1 << ((offset - 12) / 4))
            }
            (Self::Light, 56) if (16..=56).contains(&offset) && offset.is_multiple_of(8) => {
                Some(3 << ((offset - 12) / 4))
            }
            (Self::Viewport, 48)
                if offset < gx_viewport::RECORD_BYTES as u32 && offset.is_multiple_of(4) =>
            {
                Some(1 << (offset / 4))
            }
            _ => None,
        }
    }

    fn check_store(self, cpu: &Cpu, word: u32, expected: &[u8], emitted: &mut usize) -> Option<()> {
        if address(cpu, word)? != FIFO {
            return None;
        }
        let reg = ((word >> 21) & 31) as usize;
        let payload = emitted.saturating_sub(HEADER_BYTES);
        let pair_start = match self {
            Self::Position | Self::Texture | Self::Projection => payload.is_multiple_of(8),
            Self::Normal => payload.is_multiple_of(12),
            Self::Viewport => false,
            Self::Light => payload >= 16 && payload.is_multiple_of(8),
        };
        match word >> 26 {
            38 if *emitted == 0 => match_bytes(expected, emitted, &[cpu.gpr[reg] as u8]),
            36 if *emitted == 1 => match_bytes(expected, emitted, &cpu.gpr[reg].to_be_bytes()),
            36 if self == Self::Projection && payload == 24 => {
                match_bytes(expected, emitted, &cpu.gpr[reg].to_be_bytes())
            }
            36 if self == Self::Light && *emitted >= HEADER_BYTES && payload < 16 => {
                match_bytes(expected, emitted, &cpu.gpr[reg].to_be_bytes())
            }
            52 if *emitted >= HEADER_BYTES
                && (self == Self::Viewport
                    || self == Self::Normal && payload % 12 == 8
                    || self == Self::Light && payload >= 16) =>
            {
                let bits = fp::double_to_single(cpu.fpr[reg][0].to_bits());
                match_bytes(expected, emitted, &bits.to_be_bytes())
            }
            60 if *emitted >= HEADER_BYTES && pair_start => {
                for lane in cpu.fpr[reg] {
                    let bits = fp::double_to_single(lane.to_bits());
                    match_bytes(expected, emitted, &bits.to_be_bytes())?;
                }
                Some(())
            }
            _ => None,
        }
    }
}

// Only relative, non-linking control flow that advances within the SDK body.
// The clone still executes the original branch and preserves its CR/CTR effects.
pub(super) fn forward_branch(word: u32, pc: u32, terminal: u32) -> bool {
    let displacement = if word >> 26 == 16 {
        i32::from(word as i16)
    } else {
        (word << 6) as i32 >> 6
    } & !3;
    word & 3 == 0
        && displacement > 0
        && pc
            .checked_add_signed(displacement)
            .is_some_and(|target| target <= terminal)
}

fn address(cpu: &Cpu, word: u32) -> Option<u32> {
    let base = ((word >> 16) & 31) as usize;
    let base = if base == 0 { 0 } else { cpu.gpr[base] };
    let displacement = match word >> 26 {
        56 | 60 if word & 0xf000 == 0 => (word << 20) as i32 >> 20,
        56 | 60 => return None, // Extra lane or quantization modes use guest execution.
        _ => i32::from(word as i16),
    };
    Some(base.wrapping_add_signed(displacement))
}

fn match_bytes(expected: &[u8], emitted: &mut usize, bytes: &[u8]) -> Option<()> {
    let end = *emitted + bytes.len();
    if expected.get(*emitted..end)? != bytes {
        return None;
    }
    *emitted = end;
    Some(())
}
