//! Accounted matrix stores after PowerPC has produced the native builder's inputs.

use guest_cpu::{fp, Cpu, MSR_FP};
use guest_mem::Mem;

const E1_TANGENT: u32 = 0x802e_8590;
const E1_NORMALIZE: u32 = 0x801c_1470;
const E1_CROSS: u32 = 0x801c_1530;
const LOOK_AT_CALLS: [u32; 4] = [E1_NORMALIZE, E1_CROSS, E1_NORMALIZE, E1_CROSS];
const BLR: u32 = 0x4e80_0020;

#[derive(Clone, Copy)]
pub(super) enum MatrixKind {
    Perspective,
    LightPerspective,
    LookAt,
}

impl MatrixKind {
    fn body_bytes(self) -> usize {
        match self {
            Self::Perspective => 236,
            Self::LightPerspective => 248,
            Self::LookAt => 372,
        }
    }

    pub(super) fn matrix_bytes(self) -> usize {
        match self {
            Self::Perspective => 64,
            Self::LightPerspective | Self::LookAt => 48,
        }
    }
}

pub(super) struct MatrixTail {
    pub resume: u32,
    pub terminal: u32,
    destination: usize,
    inputs: MatrixInputs,
    kind: MatrixKind,
}

#[derive(Clone, Copy)]
enum MatrixInputs {
    Perspective([usize; 5]),
    LookAt {
        eye: usize,
        rows: [VectorLocation; 3],
    },
}

#[derive(Clone, Copy)]
enum VectorLocation {
    Stack(i16),
    SavedRegister(usize),
}

impl VectorLocation {
    fn address(self, cpu: &Cpu) -> u32 {
        match self {
            Self::Stack(offset) => cpu.gpr[1].wrapping_add_signed(i32::from(offset)),
            Self::SavedRegister(reg) => cpu.gpr[reg],
        }
    }
}

pub(super) struct PreparedMatrix {
    pub cpu: Cpu,
    pub destination: u32,
    pub words: [u32; 16],
}

impl MatrixTail {
    pub(super) fn discover(mem: &Mem, entry: u32, kind: MatrixKind) -> Option<Self> {
        let (code, _) = mem.ram(entry, kind.body_bytes())?.as_chunks::<4>();
        let word = |index| u32::from_be_bytes(code[index]);
        let end_index = code.len() - 1;
        if word(end_index) != BLR {
            return None;
        }
        let arguments = match kind {
            MatrixKind::Perspective => 3,
            MatrixKind::LightPerspective => 5,
            MatrixKind::LookAt => return Self::discover_look_at(entry, code),
        };
        let call_index = (0..end_index).find(|&i| matches!(word(i) >> 26, 16 | 18 | 19))?;
        let call_pc = entry.checked_add(call_index as u32 * 4)?;
        if relative_call_target(call_pc, word(call_index)) != Some(E1_TANGENT) {
            return None;
        }
        let store = (call_index + 1..end_index)
            .map(word)
            .find(|w| w >> 26 == 52)?;
        let destination = ((store >> 16) & 31) as usize;
        if !saved_pointer(&code[..call_index], destination, 3) {
            return None;
        }

        // Only callee-saved copies of the incoming projection inputs
        // survive the tangent call without assuming its scratch registers.
        let mut inputs = [0; 5];
        let saved = &mut inputs[..arguments];
        for w in (0..call_index).map(word) {
            if w & !((31 << 21) | (31 << 11)) == 0xfc00_0090 {
                let src = ((w >> 11) & 31) as usize;
                let dst = ((w >> 21) & 31) as usize;
                if (2..2 + saved.len()).contains(&src) && dst >= 14 {
                    let slot = &mut saved[src - 2];
                    if *slot != 0 && *slot != dst {
                        return None;
                    }
                    *slot = dst;
                }
            }
        }
        if saved
            .iter()
            .enumerate()
            .any(|(i, reg)| *reg == 0 || saved[..i].contains(reg))
        {
            return None;
        }
        Some(Self {
            resume: call_pc.checked_add(4)?,
            terminal: entry.checked_add(end_index as u32 * 4)?,
            destination,
            inputs: MatrixInputs::Perspective(inputs),
            kind,
        })
    }

    fn discover_look_at(entry: u32, code: &[[u8; 4]]) -> Option<Self> {
        let end = code.len() - 1;
        let word = |i| u32::from_be_bytes(code[i]);
        let mut calls = [0; 4];
        let mut count = 0;
        for i in 0..end {
            let instruction = word(i);
            if matches!(instruction >> 26, 16 | 18 | 19) {
                let pc = entry.checked_add(4 * i as u32)?;
                if relative_call_target(pc, instruction)? != *LOOK_AT_CALLS.get(count)? {
                    return None;
                }
                calls[count] = i;
                count += 1;
            }
        }
        if count != calls.len() {
            return None;
        }
        let [first_call, _, before_cross, cross] = calls;
        let resume = cross + 1;
        let [dir, right, up] = cross_arguments(&code[before_cross + 1..cross])?;
        let destination = (resume..end)
            .map(word)
            .find(|word| word >> 26 == 52)
            .map(|word| ((word >> 16) & 31) as usize)?;
        if !saved_pointer(&code[..first_call], destination, 3) {
            return None;
        }
        let eye = (resume..end)
            .map(word)
            .filter(|word| word >> 26 == 48)
            .map(|word| ((word >> 16) & 31) as usize)
            .find(|&reg| reg != destination && saved_pointer(&code[..first_call], reg, 4))?;

        Some(Self {
            resume: entry.checked_add(resume as u32 * 4)?,
            terminal: entry.checked_add(end as u32 * 4)?,
            destination,
            inputs: MatrixInputs::LookAt {
                eye,
                rows: [right, up, dir],
            },
            kind: MatrixKind::LookAt,
        })
    }

    pub(super) fn prepare(&self, cpu: &Cpu, mem: &mut Mem, end: u64) -> Option<PreparedMatrix> {
        let steps = u64::from((self.terminal - self.resume) / 4 + 1);
        if cpu.pc != self.resume
            || cpu.lr != self.resume
            || cpu.msr & MSR_FP == 0
            || end.saturating_sub(cpu.cycles) <= steps
        {
            return None;
        }
        let destination = cpu.gpr[self.destination];
        let matrix_bytes = self.kind.matrix_bytes();
        if destination & 3 != 0 || !mem.is_untracked_ram_range(destination, matrix_bytes) {
            return None;
        }
        let output_start = mem.ram(destination, matrix_bytes)?.as_ptr().addr();
        let output_end = output_start + matrix_bytes;
        let disjoint = |bytes: &[u8]| {
            let start = bytes.as_ptr().addr();
            output_end <= start || start + bytes.len() <= output_start
        };
        if !disjoint(mem.ram(self.resume, steps as usize * 4)?) {
            return None;
        }
        let words = self.matrix_words(cpu, mem)?;
        let mut returned = cpu.clone();
        let mut written = 0u32;
        for pc in (self.resume..self.terminal).step_by(4) {
            let word = mem.read_u32(pc).ok()?;
            if returned.pc != pc {
                return None;
            }
            let reg = ((word >> 21) & 31) as usize;
            let base = ((word >> 16) & 31) as usize;
            let offset = i32::from(word as i16);
            if word >> 26 == 52 {
                if base != self.destination
                    || returned.gpr[base] != destination
                    || offset & 3 != 0
                    || !(0..matrix_bytes as i32).contains(&offset)
                {
                    return None;
                }
                let index = offset as usize / 4;
                let bit = 1 << index;
                if written & bit != 0
                    || fp::double_to_single(returned.fpr[reg][0].to_bits()) != words[index]
                {
                    return None;
                }
                written |= bit;
                // A validated stfs changes only RAM and its retirement state.
                // The following real instruction, including blr, sets CIA.
                returned.pc += 4;
                returned.cycles += 1;
                continue;
            }

            let read = match word >> 26 {
                32 if matches!(base, 1 | 2) => Some((offset, 4)),
                48 if self.float_load_base(base) => Some((offset, 4)),
                50 if base == 1 => Some((offset, 8)),
                56 if base == 1 && word & 0x7000 == 0 && (returned.gqr(0) >> 16) & 7 < 4 => Some((
                    (word << 20) as i32 >> 20,
                    if word & 0x8000 == 0 { 8 } else { 4 },
                )),
                14 if word & 0xffff_0000 == 0x3821_0000 => None, // addi r1,r1,frame
                24 if word == 0x6000_0000 => None,               // nop
                31 if word & !(31 << 21) == 0x7c08_03a6 => None, // mtlr
                59 | 63 if matches!((word >> 1) & 31, 18 | 20 | 21 | 25) => None,
                63 if matches!((word >> 1) & 1023, 12 | 40 | 72) => None, // frsp, fneg, fmr
                _ => return None,
            };
            if let Some((displacement, len)) = read {
                let address = returned.gpr[base].wrapping_add_signed(displacement);
                if !disjoint(mem.ram(address, len)?) {
                    return None;
                }
            }
            returned.step(mem).ok()?;
        }
        if written != (1 << (matrix_bytes / 4)) - 1 || returned.pc != self.terminal {
            return None;
        }
        returned.step(mem).ok()?;
        Some(PreparedMatrix {
            cpu: returned,
            destination,
            words,
        })
    }

    fn float_load_base(&self, base: usize) -> bool {
        if matches!(base, 1 | 2) {
            return true;
        }
        match self.inputs {
            MatrixInputs::LookAt { eye, rows } => {
                base == eye
                    || rows.iter().any(
                        |location| matches!(location, VectorLocation::SavedRegister(reg) if *reg == base),
                    )
            }
            MatrixInputs::Perspective(_) => false,
        }
    }

    fn matrix_words(&self, cpu: &Cpu, mem: &Mem) -> Option<[u32; 16]> {
        let matrix = match self.inputs {
            MatrixInputs::Perspective(inputs) => self.perspective_values(cpu, mem, inputs)?,
            MatrixInputs::LookAt { eye, rows } => look_at_values(cpu, mem, eye, rows)?,
        };
        matrix
            .iter()
            .all(|value| value.is_finite())
            .then(|| matrix.map(|value| fp::double_to_single(value.to_bits())))
    }

    fn perspective_values(&self, cpu: &Cpu, mem: &Mem, inputs: [usize; 5]) -> Option<[f64; 16]> {
        let [aspect, arg3, arg4, arg5, arg6] = inputs.map(|reg| cpu.fpr[reg][0]);
        let (base_offset, zero_offset, minus_one_offset) = match self.kind {
            MatrixKind::Perspective => (0x4f30, 8, 12),
            MatrixKind::LightPerspective => (0x4f50, 4, 20),
            MatrixKind::LookAt => return None,
        };
        let constants = cpu.gpr[2].checked_sub(base_offset)?;
        if constants & 3 != 0 {
            return None;
        }
        let read = |offset| {
            let bytes = mem
                .ram(constants.checked_add(offset)?, 4)?
                .try_into()
                .ok()?;
            Some(f64::from(f32::from_be_bytes(bytes)))
        };
        let [one, zero, minus_one] = [read(0)?, read(zero_offset)?, read(minus_one_offset)?];
        let round = fp::round_single;
        let cot = round(one / round(cpu.fpr[1][0]));
        let horizontal = round(cot / aspect);
        Some(match self.kind {
            MatrixKind::Perspective => {
                let (near, far) = (arg3, arg4);
                let inv_depth = round(one / round(far - near));
                let z_near = round(-near * fp::force25(inv_depth));
                let z_far = round(round(-near * fp::force25(far)) * fp::force25(inv_depth));
                [
                    horizontal, zero, zero, zero, zero, cot, zero, zero, zero, zero, z_near, z_far,
                    zero, zero, minus_one, zero,
                ]
            }
            MatrixKind::LightPerspective => {
                let (scale_s, scale_t, trans_s, trans_t) = (arg3, arg4, arg5, arg6);
                [
                    round(horizontal * fp::force25(scale_s)),
                    zero,
                    -trans_s,
                    zero,
                    zero,
                    round(cot * fp::force25(scale_t)),
                    -trans_t,
                    zero,
                    zero,
                    zero,
                    minus_one,
                    zero,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ]
            }
            MatrixKind::LookAt => return None,
        })
    }
}

fn relative_call_target(pc: u32, word: u32) -> Option<u32> {
    let displacement = ((word << 6) as i32 >> 6) & !3;
    (word >> 26 == 18 && word & 3 == 1).then_some(pc.wrapping_add_signed(displacement))
}

fn saved_pointer(code: &[[u8; 4]], dest: usize, arg: u32) -> bool {
    let save = 0x7c00_0378 | (arg << 21) | ((dest as u32) << 16) | (arg << 11); // mr
    dest >= 14 && code.contains(&save.to_be_bytes())
}

fn cross_arguments(code: &[[u8; 4]]) -> Option<[VectorLocation; 3]> {
    let mut arguments = [None; 3];
    for word in code.iter().copied().map(u32::from_be_bytes) {
        let src = ((word >> 21) & 31) as usize;
        let dest = ((word >> 16) & 31) as usize;
        let other = ((word >> 11) & 31) as usize;
        let (arg, location) = match word >> 26 {
            14 if dest == 1 && (word as i16) >= 0 && word & 3 == 0 => {
                (src, VectorLocation::Stack(word as i16)) // addi rD,r1,offset
            }
            31 if word & 0xfc00_07ff == 0x7c00_0378 && src == other => {
                let location = match src {
                    3..=5 => arguments[src - 3]?,
                    14..=31 => VectorLocation::SavedRegister(src),
                    _ => return None,
                };
                (dest, location)
            }
            24 if word == 0x6000_0000 => continue, // nop
            _ => return None,
        };
        let slot = arguments.get_mut(arg.checked_sub(3)?)?;
        *slot = Some(location);
    }
    let [Some(dir), Some(right), Some(up)] = arguments else {
        return None;
    };
    Some([dir, right, up])
}

fn look_at_values(
    cpu: &Cpu,
    mem: &Mem,
    eye: usize,
    axes: [VectorLocation; 3],
) -> Option<[f64; 16]> {
    let [ex, ey, ez] = crate::ram_vector::read_xyz(mem, cpu.gpr[eye])?;
    let mut matrix = [0.0; 16];
    let round = fp::round_single;
    for (row, axis) in matrix.as_chunks_mut::<4>().0.iter_mut().zip(axes) {
        let [x, y, z] = crate::ram_vector::read_xyz(mem, axis.address(cpu))?;
        let [px, py, pz] = [ex * x, ey * y, ez * z].map(round);
        let dot = round(round(px + py) + pz);
        *row = [x, y, z, -dot];
    }
    Some(matrix)
}
