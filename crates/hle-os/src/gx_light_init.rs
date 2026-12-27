//! Accounted E1 light-object initialization in guest RAM.

use super::{gx_matrix::forward_branch, gx_projection::overlaps, AccountedLeaf};
use guest_cpu::{fp, Cpu};
use guest_mem::Mem;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LightInit {
    Attenuation,
    AngularAttenuation,
    DistanceAttenuation,
    DistanceFalloff,
    Position,
    Direction,
    Color,
}

impl LightInit {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::Attenuation | Self::Direction => 0x18,
            Self::DistanceFalloff => 0xc0,
            Self::Color => 8,
            _ => 0xc,
        }
    }

    pub(super) fn run(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let cycles = u64::from(self.return_offset() / 4 + 1);
        if end.saturating_sub(cpu.cycles) <= cycles {
            return AccountedLeaf::Poll;
        }
        let Some(returned) = self.verify_and_store(pc, cpu, mem) else {
            return AccountedLeaf::Unsupported;
        };
        let retired = returned.cycles - cpu.cycles;
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    fn verify_and_store(self, pc: u32, cpu: &Cpu, mem: &mut Mem) -> Option<Cpu> {
        let (offset, count) = match self {
            Self::Attenuation => (0x10, 6),
            Self::AngularAttenuation => (0x10, 3),
            Self::DistanceAttenuation | Self::DistanceFalloff => (0x1c, 3),
            Self::Position => (0x28, 3),
            Self::Direction => (0x34, 3),
            Self::Color => (0xc, 1),
        };
        let color = self == Self::Color;
        if !color && cpu.msr & guest_cpu::MSR_FP == 0 {
            return None;
        }
        let terminal = pc.checked_add(self.return_offset())?;
        let output = cpu.gpr[3].checked_add(offset)?;
        let code = mem.ram(pc, self.return_offset() as usize + 4)?;
        let target = mem.ram(output, count * 4)?;
        if output & 3 != 0
            || code.last_chunk::<4>()? != &0x4e80_0020u32.to_be_bytes()
            || overlaps(code, target)
        {
            return None;
        }
        let mut words = [0; 6];
        let (source, constants) = if color {
            let address = cpu.gpr[4];
            if address & 3 != 0 {
                return None;
            }
            words[0] = u32::from_be_bytes(mem.ram(address, 4)?.try_into().ok()?);
            (Some(address), None)
        } else if self == Self::DistanceFalloff {
            let (falloff, addresses) = distance_falloff(cpu, mem, target)?;
            words[..count].copy_from_slice(&falloff);
            (None, Some(addresses))
        } else {
            let sign = u64::from(self == Self::Direction) << 63;
            for (word, value) in words[..count].iter_mut().zip(&cpu.fpr[1..]) {
                *word = fp::double_to_single(value[0].to_bits() ^ sign);
            }
            (None, None)
        };
        let expected = &words[..count];
        let e1_distance =
            self == Self::DistanceFalloff && super::gx_e1::matches(code, super::gx_e1::DISTANCE);
        let mut returned = cpu.clone();
        let mut written = 0;
        let mut loaded = false;
        while returned.pc != terminal {
            if !(pc..terminal).contains(&returned.pc) {
                return None;
            }
            let word = mem.read_u32(returned.pc).ok()?;
            let reg = ((word >> 21) & 31) as usize;
            let value = match word >> 26 {
                32 if !loaded && Some(effective_address(&returned, word)) == source => {
                    returned.step(mem).ok()?;
                    loaded = true;
                    continue;
                }
                36 if color && loaded => returned.gpr[reg],
                52 if !color => fp::double_to_single(returned.fpr[reg][0].to_bits()),
                63 if self == Self::Direction && (word >> 1) & 1023 == 40 => {
                    returned.step(mem).ok()?;
                    continue;
                }
                // The E1 validity tests combine CR0 bits with cror and
                // select the disabled case with li r4,0 on invalid inputs.
                14 | 19
                    if e1_distance && matches!(word, 0x3880_0000 | 0x4c40_1382 | 0x4c41_1382) =>
                {
                    returned.step(mem).ok()?;
                    continue;
                }
                _ if constants.is_some_and(|addresses| {
                    distance_instruction(&returned, word, terminal, addresses)
                }) =>
                {
                    returned.step(mem).ok()?;
                    continue;
                }
                _ => return None,
            };
            if value != *expected.get(written)?
                || effective_address(&returned, word) != output + 4 * written as u32
            {
                return None;
            }
            returned.pc += 4;
            returned.cycles += 1;
            written += 1;
        }
        if written != count || loaded != color {
            return None;
        }

        returned.step(mem).ok()?;
        let (target, _) = mem.ram_mut(output, count * 4)?.as_chunks_mut::<4>();
        for (bytes, word) in target.iter_mut().zip(expected) {
            bytes.copy_from_slice(&word.to_be_bytes());
        }
        Some(returned)
    }
}

fn distance_falloff(cpu: &Cpu, mem: &Mem, target: &[u8]) -> Option<([u32; 3], [u32; 3])> {
    let r2 = cpu.gpr[2];
    let addresses = [
        r2.checked_sub(0x4ec0)?,
        r2.checked_sub(0x4ea8)?,
        r2.checked_sub(0x4e94)?,
    ];
    let mut values = [0.0; 3];
    for (address, value) in addresses.into_iter().zip(&mut values) {
        let source = mem.ram(address, 4)?;
        if overlaps(source, target) {
            return None;
        }
        *value = f32::from_bits(u32::from_be_bytes(source.try_into().ok()?));
        if !value.is_finite() {
            return None;
        }
    }
    let [low, high, scale] = values;
    let inputs = [cpu.fpr[1][0], cpu.fpr[2][0]];
    let [distance, brightness] = inputs.map(|value| value as f32);
    if !distance.is_finite()
        || !brightness.is_finite()
        || inputs != [f64::from(distance), f64::from(brightness)]
    {
        return None;
    }
    let [linear, quadratic] = if distance < low || brightness <= low || high <= brightness {
        [low, low]
    } else {
        let span = high - brightness;
        let product = brightness * distance;
        match cpu.gpr[4] {
            1 => [span / product, low],
            2 => {
                let scaled = scale * span;
                [scaled / product, scaled / (distance * product)]
            }
            3 => [low, span / (distance * product)],
            _ => [low, low],
        }
    };
    if !linear.is_finite() || !quadratic.is_finite() {
        return None;
    }
    Some((
        [high.to_bits(), linear.to_bits(), quadratic.to_bits()],
        addresses,
    ))
}

fn distance_instruction(cpu: &Cpu, word: u32, terminal: u32, constants: [u32; 3]) -> bool {
    match word >> 26 {
        10 | 11 => true,
        16 | 18 => forward_branch(word, cpu.pc, terminal),
        48 => constants.contains(&effective_address(cpu, word)),
        59 => matches!((word >> 1) & 31, 18 | 20 | 25), // fdivs, fsubs, fmuls
        63 => matches!((word >> 1) & 1023, 0 | 32 | 72), // fcmpu, fcmpo, fmr
        _ => false,
    }
}

fn effective_address(cpu: &Cpu, word: u32) -> u32 {
    let base = ((word >> 16) & 31) as usize;
    let address = if base == 0 { 0 } else { cpu.gpr[base] };
    address.wrapping_add_signed(i32::from(word as i16))
}
