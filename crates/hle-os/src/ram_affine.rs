//! Big-endian guest RAM adapters for native affine operations.

use guest_cpu::{fp, interp, Cpu, GuestRuntime};
use guest_mem::Mem;
use gx::affine::{self, Matrix3x4};

use crate::AccountedLeaf;

// Pipelined float body used by libogc's ps_guVecMultiply.
const PAIRED_POINT_PIPELINE: [u32; 21] = [
    0xe004_0000,
    0xe043_0000,
    0xe024_8008,
    0x1082_0032,
    0xe063_0008,
    0x10a3_207a,
    0xe103_0010,
    0x10c5_2994,
    0xe123_0018,
    0x1148_0032,
    0xf0c5_8000,
    0x1169_507a,
    0xe043_0020,
    0x118b_5b14,
    0xe063_0028,
    0x1082_0032,
    0xf185_8004,
    0x10a3_207a,
    0x10c5_2994,
    0xf0c5_8008,
    0x4e80_0020,
];

// Paired-single apply schedules from libogc's matrix routines.
const SCALE_APPLY: [u32; 22] = [
    0xfc20_0818,
    0xe083_0000,
    0xfc40_1018,
    0xe0a3_0008,
    0xfc60_1818,
    0x1084_0058,
    0xe0c3_0010,
    0x10a5_0058,
    0xe0e3_0018,
    0x10c6_0098,
    0xe103_0020,
    0xf084_0000,
    0x10e7_0098,
    0xe043_0028,
    0xf0a4_0008,
    0x1108_00d8,
    0xf0c4_0010,
    0x1042_00d8,
    0xf0e4_0018,
    0xf104_0020,
    0xf044_0028,
    0x4e80_0020,
];
const TRANSLATION_APPLY: [u32; 19] = [
    0xe083_0000,
    0xfc20_0818,
    0xe0a3_0008,
    0xfc40_1018,
    0xe0e3_0018,
    0xfc60_1818,
    0xe103_0028,
    0x10a1_2956,
    0xe0c3_0010,
    0x10e2_39d6,
    0xe123_0020,
    0x1103_4216,
    0xf084_0000,
    0xf0a4_0008,
    0xf0c4_0010,
    0xf0e4_0018,
    0xf124_0020,
    0xf104_0028,
    0x4e80_0020,
];

/// Three-argument affine calls with the matrix, operand, and destination in
/// r3, r4, and r5. The destination is the only result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamAffine {
    Point,
    /// A float paired-single point transform with one multiply, one fused
    /// multiply-add and a horizontal sum per matrix row.
    PairedPoint,
    Direction,
    Compose,
}

impl RamAffine {
    pub(super) fn paired_return_offset(self) -> Option<u32> {
        (self == Self::PairedPoint).then_some((PAIRED_POINT_PIPELINE.len() as u32 - 1) * 4)
    }

    /// Matches and accounts the interleaved row loads and result stores of
    /// the float paired point transform, including physical RAM aliases.
    pub(super) fn run_paired_point_leaf(
        self,
        pc: u32,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
    ) -> AccountedLeaf {
        // This shortcut executes paired opcodes directly. A recording or
        // strict run must see the complete operation at the CPU boundary.
        if guest_cpu::direct::enabled() {
            return AccountedLeaf::Unsupported;
        }
        let Some(terminal) = self
            .paired_return_offset()
            .and_then(|offset| pc.checked_add(offset))
        else {
            return AccountedLeaf::Unsupported;
        };
        let code_bytes = (terminal - pc + 4) as usize;
        let Some(code) = mem.ram(pc, code_bytes) else {
            return AccountedLeaf::Unsupported;
        };
        let (code_words, _) = code.as_chunks::<4>();
        let words = std::array::from_fn(|i| u32::from_be_bytes(code_words[i]));
        let retired = words.len() as u64;
        if words != PAIRED_POINT_PIPELINE && !matches_paired_point_rows(&words) {
            return AccountedLeaf::Unsupported;
        }

        let [matrix, vector, dest] = [cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]];
        let (
            Some(matrix_words),
            Some(vector_words),
            Some(matrix_data),
            Some(vector_data),
            Some(destination),
        ) = (
            read_words::<12>(mem, matrix),
            read_words::<3>(mem, vector),
            mem.ram(matrix, MATRIX_BYTES),
            mem.ram(vector, 12),
            mem.ram(dest, 12),
        )
        else {
            return AccountedLeaf::Unsupported;
        };
        let dst = destination.as_ptr().addr();
        let matrix_start = matrix_data.as_ptr().addr();
        let vector_start = vector_data.as_ptr().addr();
        let code_start = code.as_ptr().addr();
        if dest & 3 != 0
            || !mem.is_untracked_ram_range(dest, 12)
            || (dst < code_start + code_bytes && code_start < dst + 12)
        {
            return AccountedLeaf::Unsupported;
        }
        if end.saturating_sub(cpu.cycles) <= retired {
            return AccountedLeaf::Poll;
        }

        let mut returned = cpu.clone();
        let mut out = [0.0; 3];
        let mut written = 0;
        for &instruction in &words[..words.len() - 1] {
            let reg = ((instruction >> 21) & 31) as usize;
            match instruction >> 26 {
                56 => {
                    let (start, source) = if (instruction >> 16) & 31 == 4 {
                        (vector_start, vector_words.as_slice())
                    } else {
                        (matrix_start, matrix_words.as_slice())
                    };
                    let offset = (instruction & 0xfff) as usize / 4;
                    let read = |index: usize| {
                        // Loads can observe earlier stores through a RAM mirror.
                        let prior = (start + index * 4)
                            .checked_sub(dst)
                            .and_then(|bytes| out[..written].get(bytes / 4));
                        f64::from(prior.copied().unwrap_or(source[index]))
                    };
                    let second = if instruction & 0x8000 != 0 {
                        1.0
                    } else {
                        read(offset + 1)
                    };
                    returned.fpr[reg] = [read(offset), second];
                }
                4 => {
                    if interp::paired(&mut returned, mem, instruction).is_err() {
                        return AccountedLeaf::Unsupported;
                    }
                }
                60 => {
                    out[written] =
                        f32::from_bits(fp::double_to_single(returned.fpr[reg][0].to_bits()));
                    written += 1;
                }
                _ => unreachable!("matched paired point instruction"),
            }
        }

        returned.pc = terminal;
        returned.cycles += retired - 1;
        if returned.step(mem).is_err() || write_words(mem, dest, &out).is_none() {
            return AccountedLeaf::Unsupported;
        }
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    /// Reads aligned row-major 3x4 matrices and XYZ vectors from guest RAM.
    /// Sources may overlap the destination. Declined calls leave RAM intact.
    ///
    /// The caller selects the arithmetic sequence and verifies the guest call's
    /// float storage format, register effects and timing requirements.
    pub fn execute(self, mem: &mut Mem, [matrix, operand, dest]: [u32; 3]) -> Option<()> {
        let matrix = read_matrix(mem, matrix)?;
        match self {
            Self::Point => {
                let result = affine::transform_point(&matrix, read_words(mem, operand)?);
                write_words(mem, dest, &result)
            }
            Self::PairedPoint => {
                let result = paired_point(&matrix, read_words(mem, operand)?);
                write_words(mem, dest, &result)
            }
            Self::Direction => {
                let result = affine::transform_vector(&matrix, read_words(mem, operand)?);
                write_words(mem, dest, &result)
            }
            Self::Compose => {
                let result = affine::compose(&matrix, &read_matrix(mem, operand)?);
                write_words(mem, dest, result.as_flattened())
            }
        }
    }

    /// Calls the supplied guest routine if the RAM operation declines.
    /// Handled calls leave guest cycle accounting to the caller.
    pub fn execute_or_call_guest(
        self,
        runtime: &mut dyn GuestRuntime,
        original: u32,
        args: [u32; 3],
    ) -> Result<(), String> {
        if self.execute(runtime.memory(), args).is_none() {
            runtime.call_registers(original, &args, &[])?;
        }
        Ok(())
    }
}

/// Paired-single matrix constructors and updates for float GQR0 storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamMatrix {
    /// Writes the identity matrix to r3.
    Identity,
    /// Copies the matrix in r3 to r4 without rounding its words.
    Copy,
    /// Builds a translation in r3 from the scalar lanes of f1, f2 and f3.
    Translation,
    /// Adds the translation in f1–f3 to the matrix from r3 and stores it at r4.
    TranslationApply,
    /// Builds a diagonal scale in r3 from the scalar lanes of f1, f2 and f3.
    Scale,
    /// Scales the rows of the matrix from r3 by f1–f3 and stores it at r4.
    ScaleApply,
    /// Composes the matrices in r3 and r4, writing to r5.
    Concat,
    /// Applies r3 to each of r6 matrices from r4, writing the array at r5.
    ConcatArray,
}

/// Scalar SDK constructors for camera and texture projection matrices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamProjection {
    Frustum,
    Ortho,
    LightFrustum,
    LightOrtho,
}

impl RamProjection {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::Frustum => 0x98,
            Self::Ortho => 0x94,
            Self::LightFrustum => 0xa0,
            Self::LightOrtho => 0x84,
        }
    }

    pub(super) fn execute(
        self,
        mem: &mut Mem,
        entry: u32,
        r2: u32,
        dest: u32,
        fprs: &[[f64; 2]; 32],
    ) -> Option<()> {
        match self {
            Self::Frustum | Self::Ortho => {
                self.execute_camera(mem, r2, dest, std::array::from_fn(|i| fprs[i + 1][0]))
            }
            Self::LightFrustum | Self::LightOrtho => self.execute_light(
                mem,
                entry,
                r2,
                dest,
                std::array::from_fn(|i| fprs[i + 1][0]),
            ),
        }
    }

    fn execute_camera(self, mem: &mut Mem, r2: u32, dest: u32, planes: [f64; 6]) -> Option<()> {
        let constants = r2.checked_sub(0x4f30)?;
        let expected = [1.0f32, 2.0, 0.0, -1.0].map(f32::to_bits);
        if read_words::<4>(mem, constants)?.map(f32::to_bits) != expected {
            return None;
        }
        let source = mem.ram(constants, 16)?.as_ptr().addr();
        let output = mem.ram(dest, 64)?.as_ptr().addr();
        if source < output + 64 && output < source + 16 {
            return None;
        }

        let single = fp::round_single;
        let rounded = planes.map(single);
        if rounded.map(f64::to_bits) != planes.map(f64::to_bits)
            || rounded.iter().any(|plane| !plane.is_finite())
        {
            return None;
        }
        let [top, bottom, left, right, near, far] = rounded;
        let spans = [right - left, top - bottom, far - near].map(single);
        if spans.iter().any(|span| *span == 0.0 || !span.is_finite()) {
            return None;
        }
        let [x, y, z] = spans.map(|span| single(1.0 / span));
        let horizontal = single(right + left);
        let vertical = single(top + bottom);
        let rows = match self {
            Self::Frustum => {
                let twice_near = single(2.0 * near);
                [
                    [single(twice_near * x), 0.0, single(x * horizontal), 0.0],
                    [0.0, single(twice_near * y), single(y * vertical), 0.0],
                    [0.0, 0.0, single(-near * z), single(z * -single(far * near))],
                    [0.0, 0.0, -1.0, 0.0],
                ]
            }
            Self::Ortho => [
                [single(2.0 * x), 0.0, 0.0, single(x * -horizontal)],
                [0.0, single(2.0 * y), 0.0, single(y * -vertical)],
                [0.0, 0.0, -z, single(-far * z)],
                [0.0, 0.0, 0.0, 1.0],
            ],
            Self::LightFrustum | Self::LightOrtho => return None,
        };
        let matrix = rows.map(|row| row.map(|value| value as f32));
        write_words(mem, dest, matrix.as_flattened())
    }

    fn execute_light(
        self,
        mem: &mut Mem,
        entry: u32,
        r2: u32,
        dest: u32,
        args: [f64; 9],
    ) -> Option<()> {
        let frustum = self == Self::LightFrustum;
        let constants = r2.checked_sub(0x4f50)?;
        let sda = mem.ram(constants, if frustum { 24 } else { 20 })?;
        let (words, _) = sda.as_chunks::<4>();
        if constants & 3 != 0
            || [(0, 1.0f32), (1, 0.0), (4, 2.0)]
                .into_iter()
                .any(|(index, value)| words[index] != value.to_be_bytes())
            || (frustum && words[5] != (-1.0f32).to_be_bytes())
        {
            return None;
        }
        let source = sda.as_ptr().addr();
        let output = mem.ram(dest, MATRIX_BYTES)?.as_ptr().addr();
        if source < output + MATRIX_BYTES && output < source + sda.len() {
            return None;
        }

        // Scalar multiply-add and multiply-subtract may be fused in the SDK
        // body. Accounted execution still compares the whole RAM image and
        // takes CPU state and timing from the original instruction stream.
        let opcode = if frustum { 0xec00_0038 } else { 0xec00_003a };
        let (code, _) = mem
            .ram(entry, self.return_offset() as usize)?
            .as_chunks::<4>();
        let fused = match code
            .iter()
            .filter(|&&word| u32::from_be_bytes(word) & 0xfc00_003e == opcode)
            .count()
        {
            0 => false,
            2 => true,
            _ => return None,
        };
        let single = fp::round_single;
        let used = if frustum { &args[..] } else { &args[..8] };
        if used
            .iter()
            .any(|&value| !value.is_finite() || single(value).to_bits() != value.to_bits())
        {
            return None;
        }
        let [top, bottom, left, right, parameters @ ..] = args;
        let spans = [right - left, top - bottom].map(single);
        if spans.iter().any(|span| *span == 0.0 || !span.is_finite()) {
            return None;
        }
        let [x, y] = spans.map(|span| single(1.0 / span));
        let horizontal = single(right + left);
        let vertical = single(top + bottom);
        let translate = |scale, plane, shift| {
            if fused {
                single(fp::fma(scale, plane, shift))
            } else {
                single(single(scale * plane) + shift)
            }
        };
        let rows = if frustum {
            let [near, scale_s, scale_t, offset_s, offset_t] = parameters;
            let twice_near = single(2.0 * near);
            [
                [
                    single(scale_s * single(twice_near * x)),
                    0.0,
                    translate(scale_s, single(x * horizontal), -offset_s),
                    0.0,
                ],
                [
                    0.0,
                    single(scale_t * single(twice_near * y)),
                    translate(scale_t, single(y * vertical), -offset_t),
                    0.0,
                ],
                [0.0, 0.0, -1.0, 0.0],
            ]
        } else {
            let [scale_s, scale_t, offset_s, offset_t, _] = parameters;
            [
                [
                    single(single(2.0 * x) * scale_s),
                    0.0,
                    0.0,
                    translate(scale_s, single(x * -horizontal), offset_s),
                ],
                [
                    0.0,
                    single(single(2.0 * y) * scale_t),
                    0.0,
                    translate(scale_t, single(y * -vertical), offset_t),
                ],
                [0.0, 0.0, 0.0, 1.0],
            ]
        };
        let matrix = rows.map(|row| row.map(|value| value as f32));
        write_words(mem, dest, matrix.as_flattened())
    }
}

const MATRIX_BYTES: usize = 48;
const IDENTITY: Matrix3x4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];

fn paired_mul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    std::array::from_fn(|i| fp::round_single(a[i] * fp::force25(b[i])))
}

fn paired_madd(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> [f64; 2] {
    std::array::from_fn(|i| fp::round_single(fp::fma(a[i], fp::force25(b[i]), c[i])))
}

// Scratch slots use 0–9, followed by the one, two, zero and scale registers.
const QUATERNION_CODE: [u32; 41] = [
    0xc142_b0b0,
    0xe004_0000,
    0xe024_0008,
    0xed8a_5028,
    0xed6a_502a,
    0x1040_0032,
    0x10a0_04a0,
    0x1081_107a,
    0x1061_0072,
    0x11a4_2114,
    0x10e5_005a,
    0xed20_6830,
    0x1083_1116,
    0x11ad_5a7c,
    0x10c1_005a,
    0x11a9_0372,
    0x1042_1094,
    0xedad_02f2,
    0x1100_317a,
    0x10c0_3178,
    0xf183_800c,
    0x1042_537c,
    0x1084_537c,
    0xf183_802c,
    0x1108_0372,
    0x10c6_0372,
    0xf043_8028,
    0x10a0_385c,
    0x1028_2420,
    0x10e7_2afc,
    0x1004_34a0,
    0xf023_0010,
    0x10a5_0372,
    0x10e7_0372,
    0xf003_0000,
    0xf0a3_8008,
    0x1067_64a0,
    0x1127_2c60,
    0xf063_0018,
    0xf123_0020,
    0x4e80_0020,
];

pub(super) const QUATERNION_RETURN_OFFSET: u32 = (QUATERNION_CODE.len() as u32 - 1) * 4;

// SMNE01 interleaves the paired operations with independent loads and stores.
#[rustfmt::skip]
pub(super) const E1_QUAT: [u32; 41] = [
    0xe0840000, 0xe0a40008, 0x10c40132, 0xc022b0b0, 0x112424a0, 0xec010828, 0x1105317a,
    0x1145015a, 0xf003800c, 0xec41082a, 0x10684214, 0xf003802c, 0x10e50172, 0x1184527a,
    0xeda01830, 0x1063137c, 0x1169015a, 0x11445278, 0x106d00f2, 0x1124595c, 0x11073216,
    0xec6300b2, 0x116b48bc, 0x10c63194, 0x112900f2, 0x116b00f2, 0x110808fc, 0xf1238008,
    0x118c00f2, 0x114a00f2, 0x10eb04a0, 0x10ac4420, 0x108854a0, 0xf0e30018, 0x11ab4c60,
    0x10c608fc, 0xf0a30010, 0xf0c38028, 0xf0830000, 0xf1a30020, 0x4e800020,
];

#[rustfmt::skip]
pub(super) const E1_INV: [u32; 62] = [
    0xe0038000, 0xe0230004, 0xe0438010, 0x10c104a0, 0xe0630014, 0xe0838020, 0x10e314a0,
    0xe0a30024, 0x116301b2, 0x110524a0, 0x11a501f2, 0x116159f8, 0x11810232, 0x11a36a38,
    0x11430132, 0x118561b8, 0x10e00372, 0x11200172, 0x110100b2, 0x10e23b3a, 0x10c63028,
    0x11425178, 0x10e43afa, 0x11214938, 0x110040f8, 0x10073040, 0x4082000c, 0x38600000,
    0x4e800020, 0xec003830, 0x10c0002a, 0x10a70032, 0x1000317c, 0xc023000c, 0x11ad0018,
    0xc043001c, 0x118c0018, 0xc063002c, 0x116b0018, 0x10ad6420, 0x108d64e0, 0x10cd0072,
    0xf0a40000, 0xf0840010, 0x114a0018, 0x11290018, 0x10cc30ba, 0xf1448020, 0x11080018,
    0x10cb30fe, 0xf1248024, 0x10ea0072, 0x10ab3420, 0xf1048028, 0x10e938ba, 0x108b34e0,
    0xf0a40008, 0x10e838fe, 0xf0840018, 0xf0e4802c, 0x38600001, 0x4e800020,
];

fn quaternion_registers(code: &[u8]) -> Option<[usize; 14]> {
    if code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .eq(E1_QUAT)
    {
        // The same intermediates, allocated to f4..f13, f1, f2, f0 and f3.
        return Some([4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 1, 2, 0, 3]);
    }
    const FRD: u32 = 31 << 21;
    const FRA: u32 = 31 << 16;
    const FRB: u32 = 31 << 11;
    const FRC: u32 = 31 << 6;

    let mut registers = [32; 14];
    let mut used = 0u32;
    let (words, _) = code.as_chunks::<4>();
    for (word, expected) in words
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .zip(QUATERNION_CODE)
    {
        let operands = match expected >> 26 {
            4 => match (expected >> 1) & 31 {
                13 | 25 => FRD | FRA | FRC,
                10 | 11 | 14 | 28 | 29 | 30 => FRD | FRA | FRB | FRC,
                _ => FRD | FRA | FRB, // ps_merge
            },
            59 => match (expected >> 1) & 31 {
                24 => FRD | FRB, // fres
                25 => FRD | FRA | FRC,
                _ => FRD | FRA | FRB,
            },
            48 | 56 | 60 => FRD,
            19 => 0, // blr
            _ => return None,
        };
        if (word ^ expected) & !operands != 0 {
            return None;
        }
        for shift in [21, 16, 11, 6] {
            if operands & (31 << shift) == 0 {
                continue;
            }
            let logical = ((expected >> shift) & 31) as usize;
            let actual = ((word >> shift) & 31) as usize;
            let slot = registers.get_mut(logical)?;
            if *slot == 32 && used & (1 << actual) == 0 {
                *slot = actual;
                used |= 1 << actual;
            } else if *slot != actual {
                return None;
            }
        }
    }
    registers.iter().all(|&reg| reg < 32).then_some(registers)
}

/// Accounts the paired-single quaternion constructor with its loaded scratch layout.
pub(super) fn run_quaternion(pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
    let retired = QUATERNION_CODE.len() as u64;
    let Some(code) = mem.ram(pc, QUATERNION_CODE.len() * 4) else {
        return AccountedLeaf::Unsupported;
    };
    let Some(registers) = quaternion_registers(code) else {
        return AccountedLeaf::Unsupported;
    };
    if end.saturating_sub(cpu.cycles) <= retired {
        return AccountedLeaf::Poll;
    }
    let dest = cpu.gpr[3];
    let Some(destination) = mem.ram(dest, MATRIX_BYTES) else {
        return AccountedLeaf::Unsupported;
    };
    let dst = destination.as_ptr().addr();
    let code_start = code.as_ptr().addr();
    if dest & 3 != 0
        || !mem.is_untracked_ram_range(dest, MATRIX_BYTES)
        || (dst < code_start + code.len() && code_start < dst + MATRIX_BYTES)
    {
        return AccountedLeaf::Unsupported;
    }
    let Some([x, y, z, w]) = read_words::<4>(mem, cpu.gpr[4]).map(|v| v.map(f64::from)) else {
        return AccountedLeaf::Unsupported;
    };
    let Some([one]) = cpu.gpr[2]
        .checked_sub(0x4f50)
        .and_then(|address| read_words::<1>(mem, address))
    else {
        return AccountedLeaf::Unsupported;
    };
    let round = fp::round_single;
    let one = f64::from(one);
    let two = round(one + one);
    let zero = 0.0;
    let xy = [x, y];
    let zw = [z, w];
    let swapped_xy = [y, x];
    let squares = paired_mul(xy, xy);
    let zw_squares = paired_mul(zw, zw);
    let terms = paired_madd(zw, zw, squares);
    let norm = [round(terms[0] + terms[1]), round(terms[1])];
    if norm[0] == 0.0 || !norm[0].is_finite() {
        return AccountedLeaf::Unsupported;
    }
    let nmsub = |a, b, c: [f64; 2]| paired_madd(a, b, c.map(|x| -x)).map(|x| -x);
    let estimate = [fp::reciprocal_estimate(norm[0]); 2];
    let refined = paired_mul(estimate, nmsub(norm, estimate, [two; 2]));
    let scale = [round(refined[0] * fp::force25(two)); 2];
    if !scale[0].is_finite() {
        return AccountedLeaf::Unsupported;
    }

    let diagonal_z = nmsub(
        [round(squares[0] + squares[1]), round(squares[1])],
        scale,
        [one; 2],
    );
    let diagonal_yx = nmsub(
        [round(terms[0]), round(zw_squares[0] + squares[1])],
        scale,
        [one; 2],
    );
    let w_cross = paired_mul(swapped_xy, [w; 2]);
    let zw_ww = paired_mul(zw, [w; 2]);
    let xy_positive = paired_mul(paired_madd(xy, swapped_xy, zw_ww), scale);
    let xy_negative = paired_mul(paired_madd(xy, swapped_xy, zw_ww.map(|x| -x)), scale);
    let z_positive = paired_madd(xy, [z; 2], w_cross);
    let z_negative = paired_mul(nmsub(w_cross, [two; 2], z_positive), scale);
    let z_positive = paired_mul(z_positive, scale);
    let upper_left = [diagonal_yx[1], xy_negative[0]];
    let middle_left = [xy_positive[0], diagonal_yx[0]];
    let middle_right = [z_negative[1], zero];
    let lower_left = [z_negative[0], z_positive[1]];
    let matrix = [
        [upper_left[0], upper_left[1], z_positive[0], zero],
        [
            middle_left[0],
            middle_left[1],
            middle_right[0],
            middle_right[1],
        ],
        [lower_left[0], lower_left[1], diagonal_z[0], zero],
    ];
    let mut returned = cpu.clone();
    for (reg, value) in registers.into_iter().zip([
        upper_left,
        middle_left,
        diagonal_z,
        middle_right,
        diagonal_yx,
        z_positive,
        xy_negative,
        z_negative,
        xy_positive,
        lower_left,
        [one; 2],
        [two; 2],
        [zero; 2],
        scale,
    ]) {
        returned.fpr[reg] = value;
    }
    returned.pc = pc + QUATERNION_RETURN_OFFSET;
    returned.cycles += retired - 1;
    let output =
        matrix.map(|row| row.map(|value| f32::from_bits(fp::double_to_single(value.to_bits()))));
    if returned.step(mem).is_err() || write_raw_words(mem, dest, output.as_flattened()).is_none() {
        return AccountedLeaf::Unsupported;
    }
    *cpu = returned;
    AccountedLeaf::Retired(retired)
}

const INVERSE_CODE: [u32; 62] = [
    0xe003_8000,
    0xe023_0004,
    0xe043_8010,
    0x10c1_04a0,
    0xe063_0014,
    0xe083_8020,
    0x10e3_14a0,
    0xe0a3_0024,
    0x1163_01b2,
    0x11a5_01f2,
    0x1105_24a0,
    0x1161_59f8,
    0x1181_0232,
    0x11a3_6a38,
    0x1143_0132,
    0x1185_61b8,
    0x1120_0172,
    0x1101_00b2,
    0x10c6_3028,
    0x1142_5178,
    0x10e0_0372,
    0x1121_4938,
    0x10e2_3b3a,
    0x1100_40f8,
    0x10e4_3afa,
    0x1007_3040,
    0x4082_000c,
    0x3860_0000,
    0x4e80_0020,
    0xec00_3830,
    0x10c0_002a,
    0x10a0_0032,
    0x1007_317c,
    0xc023_000c,
    0x11ad_0018,
    0xc043_001c,
    0x118c_0018,
    0xc063_002c,
    0x116b_0018,
    0x10ad_6420,
    0x114a_0018,
    0x108d_64e0,
    0x1129_0018,
    0xf0a4_0000,
    0x10cd_0072,
    0xf084_0010,
    0x1108_0018,
    0x10cc_30ba,
    0xf144_8020,
    0x10cb_30fe,
    0xf124_8024,
    0x10ea_0072,
    0x10ab_3420,
    0xf104_8028,
    0x108b_34e0,
    0xf0a4_0008,
    0x10e9_38ba,
    0xf084_0018,
    0x10e8_38fe,
    0x3860_0001,
    0xf0e4_802c,
    0x4e80_0020,
];

const INVERSE_TRANSPOSE_CODE: [u32; 50] = [
    0xe003_8000,
    0xe023_0004,
    0xe043_8010,
    0x10c1_04a0,
    0xe063_0014,
    0xe083_8020,
    0x10e3_14a0,
    0xe0a3_0024,
    0x1163_01b2,
    0x1105_24a0,
    0x11a5_01f2,
    0x1161_59f8,
    0x1181_0232,
    0x11a3_6a38,
    0x1185_61b8,
    0x1143_0132,
    0x1120_0172,
    0x1101_00b2,
    0x1142_5178,
    0x1121_4938,
    0x1100_40f8,
    0x10e0_0372,
    0x1021_0828,
    0x10e2_3b3a,
    0x10e4_3afa,
    0x1007_0840,
    0x4082_000c,
    0x3860_0000,
    0x4e80_0020,
    0xec00_3830,
    0xf024_800c,
    0x10c0_002a,
    0x10a0_0032,
    0xf024_801c,
    0x1007_317c,
    0xf024_802c,
    0x11ad_0018,
    0x118c_0018,
    0x116b_0018,
    0xf1a4_0000,
    0xf184_0010,
    0x114a_0018,
    0x1129_0018,
    0xf164_0020,
    0xf144_8008,
    0x1108_0018,
    0x3860_0001,
    0xf124_8018,
    0xf104_8028,
    0x4e80_0020,
];

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum RamInverse {
    Affine,
    Transpose,
}

impl RamInverse {
    fn instructions(self) -> &'static [u32] {
        match self {
            Self::Affine => &INVERSE_CODE,
            Self::Transpose => &INVERSE_TRANSPOSE_CODE,
        }
    }

    pub(super) fn return_offset(self) -> u32 {
        (self.instructions().len() as u32 - 1) * 4
    }

    fn read_source(self, mem: &Mem, address: u32) -> Option<Matrix3x4> {
        if self == Self::Affine {
            return read_matrix(mem, address);
        }
        if address & 3 != 0 {
            return None;
        }
        // The transpose reads the last linear coefficient at byte 40.
        // No translation word participates in the calculation.
        let (words, _) = mem.ram(address, MATRIX_BYTES - 4)?.as_chunks::<4>();
        let matrix: Matrix3x4 = std::array::from_fn(|row| {
            let base = 4 * row;
            [
                f32::from_be_bytes(words[base]),
                f32::from_be_bytes(words[base + 1]),
                f32::from_be_bytes(words[base + 2]),
                0.0,
            ]
        });
        matrix
            .as_flattened()
            .iter()
            .all(|value| value.is_finite())
            .then_some(matrix)
    }
}

/// Accounts the two return paths of the paired-single SDK inverse routines.
pub(super) fn run_inverse(
    operation: RamInverse,
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    const COMPARE: u64 = 25;
    const SINGULAR_STEPS: u64 = 29;
    let expected = operation.instructions();
    let inverted_steps = expected.len() as u64 - 2;
    let transpose = operation == RamInverse::Transpose;
    let Some(code) = mem.ram(pc, expected.len() * 4) else {
        return AccountedLeaf::Unsupported;
    };
    let (words, _) = code.as_chunks::<4>();
    let e1 = !transpose && words.iter().copied().map(u32::from_be_bytes).eq(E1_INV);
    if !e1
        && !words
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .eq(expected.iter().copied())
    {
        return AccountedLeaf::Unsupported;
    }
    let code_start = code.as_ptr().addr();
    let code_end = code_start + code.len();
    if end.saturating_sub(cpu.cycles) <= SINGULAR_STEPS {
        return AccountedLeaf::Poll;
    }
    let Some(source) = operation.read_source(mem, cpu.gpr[3]) else {
        return AccountedLeaf::Unsupported;
    };
    let [[xx, xy, xz, tx], [yx, yy, yz, ty], [zx, zy, zz, tz]] =
        source.map(|row| row.map(f64::from));
    let axis0 = [xx, 1.0];
    let last0 = [xy, xz];
    let axis1 = [yx, 1.0];
    let last1 = [yy, yz];
    let axis2 = [zx, 1.0];
    let last2 = [zy, zz];
    let swapped0 = [xz, xx];
    let swapped1 = [yz, yx];
    let swapped2 = [zz, zx];
    let round = fp::round_single;
    let product = paired_mul;
    let sum = paired_madd;
    let difference = |a, b, c, d| sum(a, b, product(c, d).map(|x| -x));

    // The paired cofactors group rows 0 and 1 in f13, f12 and f11.
    // The row-2 cofactors are in lane 0 of f10, f9 and f8.
    let adj_x = difference(last1, swapped2, last2, swapped1);
    let adj_y = difference(last2, swapped0, last0, swapped2);
    let adj_z = difference(last0, swapped1, last1, swapped0);
    let adj_zx = difference(axis1, last2, last1, axis2);
    let adj_zy = difference(last0, axis2, axis0, last2);
    let adj_zz = difference(axis0, last1, last0, axis1);
    let determinant = sum(axis2, adj_z, sum(axis1, adj_y, product(axis0, adj_x)));
    if determinant.iter().any(|value| !value.is_finite()) {
        return AccountedLeaf::Unsupported;
    }
    let mut returned = cpu.clone();
    returned.fpr[..14].copy_from_slice(&[
        axis0,
        if transpose { [0.0; 2] } else { last0 },
        axis1,
        last1,
        axis2,
        last2,
        if transpose { swapped0 } else { [0.0; 2] },
        determinant,
        adj_zz,
        adj_zy,
        adj_zx,
        adj_z,
        adj_y,
        adj_x,
    ]);
    returned.pc = pc + COMPARE as u32 * 4;
    returned.cycles += COMPARE;
    // Preserve the original comparison side effects and branch decision.
    if returned.step(mem).is_err() || returned.step(mem).is_err() {
        return AccountedLeaf::Unsupported;
    }
    if returned.pc == pc + (SINGULAR_STEPS as u32 - 2) * 4 {
        if returned.step(mem).is_err() || returned.step(mem).is_err() {
            return AccountedLeaf::Unsupported;
        }
        *cpu = returned;
        return AccountedLeaf::Retired(SINGULAR_STEPS);
    }
    if end.saturating_sub(cpu.cycles) <= inverted_steps {
        return AccountedLeaf::Poll;
    }
    let target = cpu.gpr[4];
    let Some(destination) = mem.ram(target, MATRIX_BYTES) else {
        return AccountedLeaf::Unsupported;
    };
    let dst = destination.as_ptr().addr();
    if target & 3 != 0
        || !mem.is_untracked_ram_range(target, MATRIX_BYTES)
        || (dst < code_end && code_start < dst + MATRIX_BYTES)
    {
        return AccountedLeaf::Unsupported;
    }

    let estimate = fp::reciprocal_estimate(determinant[0]);
    let squared = product([estimate; 2], [estimate; 2]);
    let doubled = round(estimate + estimate);
    // The E1 refinement rounds det * estimate before the fused subtraction.
    let reciprocal = if e1 {
        let estimate = [estimate; 2];
        sum(estimate, product(determinant, estimate), [-doubled; 2])
    } else {
        sum(determinant, squared, [-doubled; 2])
    }
    .map(|x| -x);
    let scale = |pair| product(pair, [reciprocal[0]; 2]);
    let [col_x, col_y, col_z, row_zx, row_zy, row_zz] =
        [adj_x, adj_y, adj_z, adj_zx, adj_zy, adj_zz].map(scale);
    returned.fpr[0] = reciprocal;
    returned.fpr[8..14].copy_from_slice(&[row_zz, row_zy, row_zx, col_z, col_y, col_x]);
    let matrix = if transpose {
        returned.fpr[5] = squared;
        returned.fpr[6] = [doubled; 2];
        [
            [col_x[0], col_x[1], row_zx[0], 0.0],
            [col_y[0], col_y[1], row_zy[0], 0.0],
            [col_z[0], col_z[1], row_zz[0], 0.0],
        ]
    } else {
        let translate = |x, y, z| sum(z, [tz; 2], sum(y, [ty; 2], product(x, [tx; 2]))).map(|x| -x);
        let offset_xy = translate(col_x, col_y, col_z);
        let offset_z = translate(row_zx, row_zy, row_zz);
        returned.fpr[1..8].copy_from_slice(&[
            [tx; 2],
            [ty; 2],
            [tz; 2],
            [col_z[1], offset_xy[1]],
            [col_z[0], offset_xy[0]],
            offset_xy,
            offset_z,
        ]);
        [
            [col_x[0], col_y[0], col_z[0], offset_xy[0]],
            [col_x[1], col_y[1], col_z[1], offset_xy[1]],
            [row_zx[0], row_zy[0], row_zz[0], offset_z[0]],
        ]
    };
    returned.gpr[3] = 1;
    returned.pc = pc + operation.return_offset();
    returned.cycles = cpu.cycles + inverted_steps - 1;
    let output =
        matrix.map(|row| row.map(|value| f32::from_bits(fp::double_to_single(value.to_bits()))));
    if returned.step(mem).is_err() || write_raw_words(mem, target, output.as_flattened()).is_none()
    {
        return AccountedLeaf::Unsupported;
    }
    *cpu = returned;
    AccountedLeaf::Retired(inverted_steps)
}

impl RamMatrix {
    fn apply_program(self) -> Option<&'static [u32]> {
        match self {
            Self::ScaleApply => Some(&SCALE_APPLY),
            Self::TranslationApply => Some(&TRANSLATION_APPLY),
            _ => None,
        }
    }

    pub(super) fn leaf_return_offset(self) -> Option<u32> {
        match self {
            Self::Identity => Some(0x28),
            Self::Copy | Self::Translation => Some(0x30),
            Self::Scale => Some(0x24),
            _ => self
                .apply_program()
                .map(|words| (words.len() as u32 - 1) * 4),
        }
    }

    /// Accounts the paired-single loads, stores and scratch registers of
    /// matching SDK copy, constructor and apply routines.
    pub(super) fn run_leaf(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let Some(offset) = self.leaf_return_offset() else {
            return AccountedLeaf::Unsupported;
        };
        let code_bytes = (offset + 4) as usize;
        let Some(code) = mem.ram(pc, code_bytes) else {
            return AccountedLeaf::Unsupported;
        };
        let (words, _) = code.as_chunks::<4>();
        let retired = words.len() as u64;
        let word = |index: usize| u32::from_be_bytes(words[index]);
        let register = |index| (word(index) >> 21) & 31;
        let target = if self.reads_matrix() {
            cpu.gpr[4]
        } else {
            cpu.gpr[3]
        };
        let Some(destination) = mem.ram(target, MATRIX_BYTES) else {
            return AccountedLeaf::Unsupported;
        };
        let dst = destination.as_ptr().addr();
        let code_start = code.as_ptr().addr();
        if target & 3 != 0
            || !mem.is_untracked_ram_range(target, MATRIX_BYTES)
            || (dst < code_start + code_bytes && code_start < dst + MATRIX_BYTES)
            || word(words.len() - 1) != 0x4e80_0020
        {
            return AccountedLeaf::Unsupported;
        }

        let mut returned = cpu.clone();
        let prepared = if let Some(program) = self.apply_program() {
            // Only apply schedules interpret arithmetic in stage_matrix_pairs.
            // Matrix copies use loads and stores alone.
            if guest_cpu::direct::enabled() {
                return AccountedLeaf::Unsupported;
            }
            if !words
                .iter()
                .copied()
                .map(u32::from_be_bytes)
                .eq(program.iter().copied())
            {
                return AccountedLeaf::Unsupported;
            }
            let instructions = program[..program.len() - 1].iter().copied();
            let Some(matrix) = stage_matrix_pairs(instructions, &mut returned, mem, dst) else {
                return AccountedLeaf::Unsupported;
            };
            matrix
        } else if matches!(self, Self::Translation | Self::Scale) {
            let Some(matrix) = self.match_constructor(words, &mut returned, mem) else {
                return AccountedLeaf::Unsupported;
            };
            matrix
        } else if self == Self::Copy {
            for pair in 0..MATRIX_BYTES / 8 {
                let f = register(2 * pair);
                let address_offset = 8 * pair as u32;
                if word(2 * pair) != 0xe003_0000 | (f << 21) | address_offset
                    || word(2 * pair + 1) != 0xf004_0000 | (f << 21) | address_offset
                {
                    return AccountedLeaf::Unsupported;
                }
            }
            let instructions: [u32; MATRIX_BYTES / 4] = std::array::from_fn(word);
            let Some(matrix) =
                stage_matrix_pairs(instructions.into_iter(), &mut returned, mem, dst)
            else {
                return AccountedLeaf::Unsupported;
            };
            matrix
        } else {
            let (zero_load, one_load) = match (word(0) & 0xffff, word(1) & 0xffff) {
                (0xb0b4, 0xb0b0) => (0, 1),
                (0xb0b0, 0xb0b4) => (1, 0),
                _ => return AccountedLeaf::Unsupported,
            };
            let zero = register(zero_load);
            let one = register(one_load);
            let zero_one = register(3);
            let one_zero = register(5);
            let registers = (1u32 << zero) | (1 << one) | (1 << zero_one) | (1 << one_zero);
            let store = |f: u32, displacement: u32| 0xf003_0000 | (f << 21) | displacement;
            if registers.count_ones() != 4
                || word(zero_load) != 0xc002_b0b4 | (zero << 21)
                || word(one_load) != 0xc002_b0b0 | (one << 21)
                || word(2) != store(zero, 8)
                || word(3) != 0x1000_0460 | (zero_one << 21) | (zero << 16) | (one << 11)
                || word(4) != store(zero, 24)
                || word(5) != 0x1000_04a0 | (one_zero << 21) | (one << 16) | (zero << 11)
                || word(6) != store(zero, 32)
                || word(7) != store(zero_one, 16)
                || word(8) != store(one_zero, 0)
                || word(9) != store(one_zero, 40)
                || cpu.gpr[2]
                    .checked_sub(0x4f50)
                    .and_then(|address| read_words::<2>(mem, address))
                    .map(|values| values.map(f32::to_bits))
                    != Some([1.0f32.to_bits(), 0])
            {
                return AccountedLeaf::Unsupported;
            }
            returned.fpr[zero as usize] = [0.0; 2];
            returned.fpr[one as usize] = [1.0; 2];
            returned.fpr[zero_one as usize] = [0.0, 1.0];
            returned.fpr[one_zero as usize] = [1.0, 0.0];
            IDENTITY
        };
        if end.saturating_sub(cpu.cycles) <= retired {
            return AccountedLeaf::Poll;
        }
        // The checked tail is a plain blr. Commit RAM and the prepared CPU
        // together once it retires successfully.
        returned.pc = pc + offset;
        returned.cycles += retired - 1;
        if returned.step(mem).is_err()
            || write_raw_words(mem, target, prepared.as_flattened()).is_none()
        {
            return AccountedLeaf::Unsupported;
        }
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    fn match_constructor(
        self,
        words: &[[u8; 4]],
        returned: &mut Cpu,
        mem: &Mem,
    ) -> Option<Matrix3x4> {
        let translation = self == Self::Translation;
        let sda = returned.gpr[2];
        let load = |word: [u8; 4], offset: i16| {
            let word = u32::from_be_bytes(word);
            let reg = (word >> 21) & 31;
            if word != 0xc002_0000 | (reg << 21) | u32::from(offset as u16)
                || (1..=3).contains(&reg)
            {
                return None;
            }
            let address = sda.checked_add_signed(i32::from(offset))?;
            if address & 3 != 0 {
                return None;
            }
            let bits = u32::from_be_bytes(mem.ram(address, 4)?.try_into().ok()?);
            Some((reg, f64::from_bits(fp::single_to_double(bits))))
        };
        let (zero_load, one_load) =
            if translation && u32::from_be_bytes(words[0]) & 0xffff == 0xb0b0 {
                (1, 0)
            } else {
                (0, 1)
            };
        let (zero_reg, zero) = load(words[zero_load], -0x4f4c)?;
        let store = |reg: u32, offset: u32| 0xd003_0000 | (reg << 21) | offset;
        let pair = |offset: u32| 0xf003_0000 | (zero_reg << 21) | offset;
        let matches = |stores: &[[u8; 4]], expected: &[u32]| {
            stores
                .iter()
                .copied()
                .map(u32::from_be_bytes)
                .eq(expected.iter().copied())
        };
        let one = if translation {
            let (one_reg, one) = load(words[one_load], -0x4f50)?;
            if one_reg == zero_reg
                || !matches(
                    &words[2..12],
                    &[
                        store(1, 12),
                        store(2, 28),
                        pair(4),
                        pair(32),
                        store(zero_reg, 16),
                        store(one_reg, 20),
                        store(zero_reg, 24),
                        store(one_reg, 40),
                        store(3, 44),
                        store(one_reg, 0),
                    ],
                )
            {
                return None;
            }
            returned.fpr[one_reg as usize] = [one; 2];
            one
        } else {
            if !matches(
                &words[1..9],
                &[
                    store(1, 0),
                    pair(4),
                    pair(12),
                    store(2, 20),
                    pair(24),
                    pair(32),
                    store(3, 40),
                    store(zero_reg, 44),
                ],
            ) {
                return None;
            }
            0.0
        };
        returned.fpr[zero_reg as usize] = [zero; 2];
        let xyz = [returned.fpr[1][0], returned.fpr[2][0], returned.fpr[3][0]];
        let to_word = |value: f64| f32::from_bits(fp::double_to_single(value.to_bits()));
        Some(self.construct(xyz.map(to_word), to_word(zero), to_word(one)))
    }

    fn construct(self, [x, y, z]: [f32; 3], zero: f32, one: f32) -> Matrix3x4 {
        if self == Self::Translation {
            [
                [one, zero, zero, x],
                [zero, one, zero, y],
                [zero, zero, one, z],
            ]
        } else {
            [
                [x, zero, zero, zero],
                [zero, y, zero, zero],
                [zero, zero, z, zero],
            ]
        }
    }

    pub(super) fn reads_matrix(self) -> bool {
        matches!(
            self,
            Self::Copy
                | Self::TranslationApply
                | Self::ScaleApply
                | Self::Concat
                | Self::ConcatArray
        )
    }

    pub(super) fn execute(
        self,
        mem: &mut Mem,
        [r3, r4, r5, r6]: [u32; 4],
        xyz: [f64; 3],
    ) -> Option<()> {
        if self == Self::ConcatArray && r6 == 0 {
            return Some(());
        }
        if r3 & 3 != 0 {
            return None;
        }
        if matches!(self, Self::Copy | Self::TranslationApply | Self::ScaleApply) {
            if r4 & 3 != 0 {
                return None;
            }
            let src = mem.ram(r3, MATRIX_BYTES)?.as_ptr().addr();
            let dst = mem.ram(r4, MATRIX_BYTES)?.as_ptr().addr();
            // The SDK can interleave paired loads and stores. Exact in-place
            // operations are supported, including through an address mirror.
            if (1..MATRIX_BYTES).contains(&src.abs_diff(dst)) {
                return None;
            }
        }

        match self {
            Self::Identity => write_words(mem, r3, IDENTITY.as_flattened()),
            Self::Copy => mem.move_ram(r4, r3, MATRIX_BYTES).then_some(()),
            Self::Translation | Self::Scale => {
                let factors =
                    xyz.map(|value| f32::from_bits(fp::double_to_single(value.to_bits())));
                let matrix = self.construct(factors, 0.0, 1.0);
                write_words(mem, r3, matrix.as_flattened())
            }
            Self::TranslationApply => {
                let mut matrix = read_matrix(mem, r3)?;
                for (row, delta) in matrix.iter_mut().zip(xyz.map(fp::round_single)) {
                    row[3] = (f64::from(row[3]) + delta) as f32;
                }
                write_words(mem, r4, matrix.as_flattened())
            }
            Self::ScaleApply => {
                let mut matrix = read_matrix(mem, r3)?;
                for (row, scalar) in matrix.iter_mut().zip(xyz.map(fp::round_single)) {
                    let scalar = fp::force25(scalar);
                    *row = row.map(|word| (f64::from(word) * scalar) as f32);
                }
                write_words(mem, r4, matrix.as_flattened())
            }
            Self::Concat => {
                let left = read_matrix(mem, r3)?;
                let right = read_matrix(mem, r4)?;
                write_words(mem, r5, paired_concat(&left, &right, false).as_flattened())
            }
            Self::ConcatArray => paired_concat_array(mem, r3, r4, r5, r6 as usize),
        }
    }
}

fn paired_concat(left: &Matrix3x4, right: &Matrix3x4, array: bool) -> Matrix3x4 {
    let right = right.map(|row| row.map(f64::from));
    left.map(|row| {
        let [x, y, z, translation] = row.map(|value| fp::force25(f64::from(value)));
        let mut result: [f64; 4] = std::array::from_fn(|column| {
            let first = fp::round_single(right[0][column] * x);
            let second = fp::round_single(fp::fma(right[1][column], y, first));
            fp::round_single(fp::fma(right[2][column], z, second))
        });
        // The array routine multiplies [0, 1] by the last pair of the
        // left row. The single routine broadcasts its second lane.
        let column_two = if array { z } else { translation };
        result[2] = fp::round_single(fp::fma(0.0, column_two, result[2]));
        result[3] = fp::round_single(fp::fma(1.0, translation, result[3]));
        result.map(|value| value as f32)
    })
}

fn paired_concat_array(mem: &mut Mem, matrix: u32, src: u32, dst: u32, count: usize) -> Option<()> {
    if (src | dst) & 3 != 0 {
        return None;
    }
    let len = count.checked_mul(MATRIX_BYTES)?;
    let left_bytes = mem.ram(matrix, MATRIX_BYTES)?;
    let source = mem.ram(src, len)?;
    let dest = mem.ram(dst, len)?;
    let dest_start = dest.as_ptr().addr();
    let dest_end = dest_start + dest.len();
    for bytes in [left_bytes, source] {
        let start = bytes.as_ptr().addr();
        if start < dest_end && dest_start < start + bytes.len() {
            return None;
        }
    }

    let left = read_matrix(mem, matrix)?;
    let mut output = Vec::new();
    output.try_reserve_exact(count).ok()?;
    for index in 0..count {
        let address = src + (index * MATRIX_BYTES) as u32;
        let right = read_matrix(mem, address)?;
        output.push(paired_concat(&left, &right, true));
    }
    write_words(mem, dst, output.as_slice().as_flattened().as_flattened())
}

/// Executes a matched matrix copy or apply body with its paired stores staged.
fn stage_matrix_pairs(
    instructions: impl Iterator<Item = u32>,
    cpu: &mut Cpu,
    mem: &mut Mem,
    destination: usize,
) -> Option<Matrix3x4> {
    if cpu.gpr[3] & 3 != 0 {
        return None;
    }
    let source = mem.ram(cpu.gpr[3], MATRIX_BYTES)?;
    let start = source.as_ptr().addr();
    let (source, _) = source.as_chunks::<4>();
    let original: [u32; 12] = std::array::from_fn(|i| u32::from_be_bytes(source[i]));
    let mut output = [0; 12];
    let mut written = 0;
    for instruction in instructions {
        let register = ((instruction >> 21) & 31) as usize;
        match instruction >> 26 {
            56 => {
                let first = (instruction & 0xfff) as usize / 4;
                cpu.fpr[register] = std::array::from_fn(|lane| {
                    let index = first + lane;
                    // Only stores that precede this load are visible through
                    // a physical alias. Keep the original bits for other lanes.
                    let bits = (start + index * 4)
                        .checked_sub(destination)
                        .and_then(|bytes| output[..written].get(bytes / 4))
                        .copied()
                        .unwrap_or(original[index]);
                    f64::from_bits(fp::single_to_double(bits))
                });
            }
            4 => interp::paired(cpu, mem, instruction).ok()?,
            63 => interp::fp_double(cpu, instruction).ok()?,
            60 => {
                // All matched bodies write six pairs in destination order.
                let pair = cpu.fpr[register].map(|lane| fp::double_to_single(lane.to_bits()));
                output[written..written + 2].copy_from_slice(&pair);
                written += 2;
            }
            _ => return None,
        }
    }
    Some(std::array::from_fn(|row| {
        std::array::from_fn(|column| f32::from_bits(output[row * 4 + column]))
    }))
}

fn matches_paired_point_rows(words: &[u32; PAIRED_POINT_PIPELINE.len()]) -> bool {
    let fd = |i: usize| words[i] & (31 << 21);
    let xy = fd(0);
    let z = fd(1);
    xy != z
        && words[0] == 0xe004_0000 | xy
        && words[1] == 0xe004_8008 | z
        && words[20] == 0x4e80_0020
        && (0..3).all(|row| {
            let i = 2 + row * 6;
            let a = fd(i);
            let b = fd(i + 1);
            let acc = fd(i + 2);
            let result = fd(i + 4);
            let offset = row as u32 * 16;
            let ps = |dst: u32, a: u32, b: u32, c: u32, op: u32| {
                0x1000_0000 | dst | (a >> 5) | (b >> 10) | (c >> 15) | (op << 1)
            };
            a != b
                && [a, b, acc, result]
                    .into_iter()
                    .all(|reg| reg != xy && reg != z)
                && words[i] == 0xe003_0000 | a | offset
                && words[i + 1] == 0xe003_0008 | b | offset
                && words[i + 2] == ps(acc, a, 0, xy, 25)
                && words[i + 3] == ps(acc, b, acc, z, 29)
                && words[i + 4] == ps(result, acc, acc, acc, 10)
                && words[i + 5] == 0xf005_8000 | result | (row as u32 * 4)
        })
}

fn paired_point(matrix: &Matrix3x4, point: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = point.map(|value| fp::force25(f64::from(value)));
    matrix.map(|row| {
        let [a, b, c, translation] = row.map(f64::from);
        let low = fp::round_single(fp::fma(c, z, fp::round_single(a * x)));
        let high = fp::round_single(fp::fma(translation, 1.0, fp::round_single(b * y)));
        fp::round_single(low + high) as f32
    })
}

fn read_words<const N: usize>(mem: &Mem, address: u32) -> Option<[f32; N]> {
    if address & 3 != 0 {
        return None;
    }
    let (chunks, _) = mem.ram(address, N * 4)?.as_chunks::<4>();
    let words = std::array::from_fn(|i| f32::from_be_bytes(chunks[i]));
    words.iter().all(|word| word.is_finite()).then_some(words)
}

fn read_matrix(mem: &Mem, address: u32) -> Option<Matrix3x4> {
    let words: [f32; 12] = read_words(mem, address)?;
    let (rows, _) = words.as_chunks::<4>();
    let matrix: &Matrix3x4 = rows.try_into().ok()?;
    Some(*matrix)
}

/// Writes the float GQR0 axis rotation matrix from the caller's sine/cosine.
pub(super) fn rotation_trig(
    mem: &mut Mem,
    r2: u32,
    dest: u32,
    axis: u32,
    trig: [f64; 2],
) -> Option<()> {
    let [one, zero] = read_words::<2>(mem, r2.checked_sub(0x4f50)?)?;
    if one.to_bits() != 1.0f32.to_bits() || zero.to_bits() != 0 {
        return None;
    }
    let [sine, cosine] = trig.map(|value| value as f32);
    let rows = match axis | 0x20 {
        0x78 => [
            [one, zero, zero, zero],
            [zero, cosine, -sine, zero],
            [zero, sine, cosine, zero],
        ],
        0x79 => [
            [cosine, zero, sine, zero],
            [zero, one, zero, zero],
            [-sine, zero, cosine, zero],
        ],
        0x7a => [
            [cosine, -sine, zero, zero],
            [sine, cosine, zero, zero],
            [zero, zero, one, zero],
        ],
        _ => return Some(()),
    };
    // The SDK caller supplies single-precision values in f1 and f2.
    if [sine, cosine].map(|value| f64::from(value).to_bits()) != trig.map(f64::to_bits) {
        return None;
    }
    write_words(mem, dest, rows.as_flattened())
}

/// Writes a float GQR0 rotation matrix about a guest XYZ axis.
pub(super) fn rotation_axis(
    mem: &mut Mem,
    r2: u32,
    dest: u32,
    axis: u32,
    trig: [f64; 2],
) -> Option<()> {
    let [x, y, z] = crate::ram_vector::normalized_xyz(mem, r2, axis, 0x4f48)?;
    let single = fp::round_single;
    let [sine, cosine] = trig.map(single);
    let t = single(1.0 - cosine);
    let [xt, yt, zt] = [x, y, z].map(|component| single(component * t));
    let [xs, ys] = [x, y].map(|component| single(component * sine));
    let xy = single(xt * y);
    let xz = single(xt * z);
    let yz = single(yt * z);
    // The two entries that use Z times sine use scalar fused instructions.
    let rows = [
        [
            single(single(xt * x) + cosine),
            single(-fp::fma(z, sine, -xy)),
            single(xz + ys),
            0.0,
        ],
        [
            single(fp::fma(z, sine, xy)),
            single(cosine + single(yt * y)),
            single(-xs + yz),
            0.0,
        ],
        [
            single(xz - ys),
            single(xs + yz),
            single(single(zt * z) + cosine),
            0.0,
        ],
    ];
    let matrix = rows.map(|row| row.map(|value| value as f32));
    write_words(mem, dest, matrix.as_flattened())
}

fn write_words(mem: &mut Mem, address: u32, words: &[f32]) -> Option<()> {
    if address & 3 != 0 || words.iter().any(|word| !word.is_finite()) {
        return None;
    }
    write_raw_words(mem, address, words)
}

fn write_raw_words(mem: &mut Mem, address: u32, words: &[f32]) -> Option<()> {
    let (chunks, _) = mem.ram_mut(address, words.len() * 4)?.as_chunks_mut::<4>();
    for (chunk, word) in chunks.iter_mut().zip(words) {
        *chunk = word.to_be_bytes();
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::{RamAffine, RamMatrix};
    use guest_mem::{Mem, NullMmio};

    const MATRIX: u32 = 0x8000_1000;
    const VECTOR: u32 = 0x8000_2000;
    const DEST: u32 = 0x8000_3000;
    const TRANSFORM: [f32; 12] = [0.0, -1.0, 0.0, 3.0, 1.0, 0.0, 0.0, -4.0, 0.0, 0.0, 2.0, 5.0];

    fn put(mem: &mut Mem, address: u32, values: &[f32]) {
        for (i, value) in values.iter().enumerate() {
            mem.write_u32(address + 4 * i as u32, value.to_bits())
                .unwrap();
        }
    }

    fn get<const N: usize>(mem: &mut Mem, address: u32) -> [f32; N] {
        std::array::from_fn(|i| f32::from_bits(mem.read_u32(address + 4 * i as u32).unwrap()))
    }

    #[test]
    fn direct_sessions_decline_untracked_affine_interpretation() {
        use super::{AccountedLeaf, PAIRED_POINT_PIPELINE, SCALE_APPLY};
        use guest_cpu::{direct::Session, Cpu, MSR_FP};

        const CODE: u32 = 0x8000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, MATRIX, &TRANSFORM);
        put(&mut mem, VECTOR, &[1.0, 2.0, 3.0]);
        for program in [&PAIRED_POINT_PIPELINE[..], &SCALE_APPLY[..]] {
            for (i, &op) in program.iter().enumerate() {
                mem.write_u32(CODE + 4 * i as u32, op).unwrap();
            }
            for strict in [false, true] {
                let mut cpu = Cpu::new();
                cpu.pc = CODE;
                cpu.msr |= MSR_FP;
                cpu.gpr[3..6].copy_from_slice(&[MATRIX, VECTOR, DEST]);
                let session = Session::start(&[], true, strict).unwrap();
                let result = if program == PAIRED_POINT_PIPELINE {
                    RamAffine::PairedPoint.run_paired_point_leaf(CODE, &mut cpu, &mut mem, 100)
                } else {
                    RamMatrix::ScaleApply.run_leaf(CODE, &mut cpu, &mut mem, 100)
                };
                assert!(matches!(result, AccountedLeaf::Unsupported));
                assert_eq!(session.totals(), Default::default());
                assert_eq!(cpu.pc, CODE);
                assert_eq!(get::<3>(&mut mem, VECTOR), [1.0, 2.0, 3.0]);
                assert_eq!(get::<3>(&mut mem, DEST), [0.0; 3]);
            }
        }
    }

    #[test]
    fn paired_concat_preserves_fused_rounding_and_the_array_tail_sign() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let epsilon = f32::EPSILON;
        let left = [
            -1.0,
            1.0 + epsilon,
            0.0,
            0.0,
            -1.0,
            -1.0,
            -1.0,
            1.0,
            0.0,
            0.0,
            1.0,
            3.0,
        ];
        let right = [
            1.0,
            2.0,
            0.0,
            -1.0,
            1.0 - epsilon,
            3.0,
            0.0,
            2.0,
            4.0,
            5.0,
            0.0,
            3.0,
        ];
        put(&mut mem, MATRIX, &left);
        put(&mut mem, VECTOR, &right);
        put(&mut mem, VECTOR + 48, &left);
        let xyz = [0.0; 3];
        assert_eq!(
            RamMatrix::Concat.execute(&mut mem, [MATRIX, VECTOR, DEST, 0], xyz),
            Some(())
        );
        let single = get::<12>(&mut mem, DEST);
        assert_eq!(single[0], -epsilon * epsilon);
        assert_eq!(single[6].to_bits(), 0);
        assert_eq!(single[7], -3.0);

        assert_eq!(
            RamMatrix::ConcatArray.execute(&mut mem, [MATRIX, VECTOR, DEST, 2], xyz),
            Some(())
        );
        let array = get::<24>(&mut mem, DEST);
        assert_eq!(array[0], single[0]);
        assert_eq!(array[6].to_bits(), 0x8000_0000);
        assert_eq!(array[7], single[7]);
        assert_eq!(array[23], 6.0);
    }

    #[test]
    fn paired_concat_array_declines_aliases_or_invalid_late_elements_before_writing() {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, MATRIX, &TRANSFORM);
        put(&mut mem, VECTOR, &TRANSFORM);
        put(&mut mem, VECTOR + 48, &TRANSFORM);
        mem.write_u32(VECTOR + 48 + 44, f32::NAN.to_bits()).unwrap();
        mem.ram_mut(DEST, 96).unwrap().fill(0xa5);
        let xyz = [0.0; 3];
        for args in [
            [MATRIX, VECTOR, DEST, 2],
            [MATRIX, VECTOR, VECTOR | 0x4000_0000, 1],
            [MATRIX, VECTOR, MATRIX | 0x4000_0000, 1],
            [MATRIX, VECTOR, 0x817f_ffd0, 2],
            [MATRIX, VECTOR, DEST, u32::MAX],
        ] {
            assert_eq!(RamMatrix::ConcatArray.execute(&mut mem, args, xyz), None);
        }
        assert_eq!(get::<12>(&mut mem, MATRIX), TRANSFORM);
        assert_eq!(get::<12>(&mut mem, VECTOR), TRANSFORM);
        assert_eq!(mem.ram(DEST, 96).unwrap(), &[0xa5; 96]);
    }

    #[test]
    fn matrix_builders_store_fpr_scalars_with_paired_single_word_layout() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let xyz = [1.0 + 3.0 * 2f64.powi(-25), -0.0, f32::from_bits(1) as f64];
        let [one, neg_zero, tiny] = [1.0f32.to_bits(), (-0.0f32).to_bits(), 1];
        let guards = [0x31, 0x32];
        for (op, expected) in [
            (
                RamMatrix::Identity,
                [one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0],
            ),
            (
                RamMatrix::Translation,
                [one, 0, 0, one, 0, one, 0, neg_zero, 0, 0, one, tiny],
            ),
            (
                RamMatrix::Scale,
                [one, 0, 0, 0, 0, neg_zero, 0, 0, 0, 0, tiny, 0],
            ),
        ] {
            mem.write_u8(DEST - 1, guards[0]).unwrap();
            mem.write_u8(DEST + 48, guards[1]).unwrap();
            assert_eq!(op.execute(&mut mem, [DEST, 0, 0, 0], xyz), Some(()));
            assert_eq!(get::<12>(&mut mem, DEST).map(f32::to_bits), expected);
            assert_eq!(mem.read_u8(DEST - 1), Ok(guards[0]));
            assert_eq!(mem.read_u8(DEST + 48), Ok(guards[1]));
        }
    }

    #[test]
    fn matrix_copy_preserves_raw_words_and_declines_partial_ram_aliases() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let source: [u32; 12] = std::array::from_fn(|i| [0x7f80_1800, 0x8000_0000, 1][i % 3]);
        for (i, bits) in source.into_iter().enumerate() {
            mem.write_u32(MATRIX + 4 * i as u32, bits).unwrap();
        }
        assert_eq!(
            RamMatrix::Copy.execute(&mut mem, [MATRIX, DEST | 0x4000_0000, 0, 0], [0.0; 3]),
            Some(())
        );
        assert_eq!(get::<12>(&mut mem, DEST).map(f32::to_bits), source);
        assert_eq!(
            RamMatrix::Copy.execute(&mut mem, [MATRIX, MATRIX | 0x4000_0000, 0, 0], [0.0; 3]),
            Some(())
        );
        for op in [
            RamMatrix::Copy,
            RamMatrix::TranslationApply,
            RamMatrix::ScaleApply,
        ] {
            assert_eq!(
                op.execute(
                    &mut mem,
                    [MATRIX, (MATRIX + 4) | 0x4000_0000, 0, 0],
                    [1.0; 3]
                ),
                None
            );
            assert_eq!(get::<12>(&mut mem, MATRIX).map(f32::to_bits), source);
        }
    }

    #[test]
    fn matrix_apply_updates_the_final_column_or_scales_whole_rows_in_place() {
        let mut mem = Mem::new(Box::new(NullMmio));
        for (op, expected) in [
            (
                RamMatrix::TranslationApply,
                [0.0, -1.0, 0.0, 5.0, 1.0, 0.0, 0.0, -7.0, 0.0, 0.0, 2.0, 9.0],
            ),
            (
                RamMatrix::ScaleApply,
                [
                    0.0, -2.0, 0.0, 6.0, -3.0, -0.0, -0.0, 12.0, 0.0, 0.0, 8.0, 20.0,
                ],
            ),
        ] {
            put(&mut mem, MATRIX, &TRANSFORM);
            assert_eq!(
                op.execute(
                    &mut mem,
                    [MATRIX, MATRIX | 0x4000_0000, 0, 0],
                    [2.0, -3.0, 4.0]
                ),
                Some(())
            );
            assert_eq!(
                get::<12>(&mut mem, MATRIX).map(f32::to_bits),
                expected.map(f32::to_bits)
            );
        }
    }

    #[test]
    fn point_and_direction_preserve_big_endian_layout_and_support_aliased_vectors() {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, MATRIX, &TRANSFORM);
        put(&mut mem, VECTOR, &[2.0, -3.0, 4.0, 99.0]);
        assert_eq!(
            RamAffine::Point.execute(&mut mem, [MATRIX, VECTOR, VECTOR | 0x4000_0000]),
            Some(())
        );
        assert_eq!(get::<4>(&mut mem, VECTOR), [6.0, -2.0, 13.0, 99.0]);
        assert_eq!(mem.ram(VECTOR, 4).unwrap(), &6.0f32.to_be_bytes());

        put(&mut mem, VECTOR, &[2.0, -3.0, 4.0]);
        assert_eq!(
            RamAffine::Direction.execute(&mut mem, [MATRIX, VECTOR, VECTOR + 4]),
            Some(())
        );
        assert_eq!(get::<4>(&mut mem, VECTOR), [2.0, 3.0, 2.0, 8.0]);
    }

    #[test]
    fn composition_reads_both_matrices_before_overwriting_an_operand() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let outer = [2.0, 1.0, 0.0, 10.0, 0.0, 3.0, 0.0, -8.0, 0.0, 0.0, 1.0, 2.0];
        put(&mut mem, MATRIX, &outer);
        put(&mut mem, VECTOR, &TRANSFORM);
        assert_eq!(
            RamAffine::Compose.execute(&mut mem, [MATRIX, VECTOR, MATRIX]),
            Some(())
        );
        assert_eq!(
            get::<12>(&mut mem, MATRIX),
            [1.0, -2.0, 0.0, 12.0, 3.0, 0.0, 0.0, -20.0, 0.0, 0.0, 2.0, 7.0]
        );
        assert_eq!(get::<12>(&mut mem, VECTOR), TRANSFORM);
    }

    #[test]
    fn paired_point_matches_the_interpreter_including_fused_rounding() {
        use guest_cpu::{Cpu, MSR_FP};

        const CODE: u32 = 0x8000_4000;
        // A synthetic program using float GQR0 loads and stores.
        let ps = |dst: u32, a: u32, b: u32, c: u32, xo: u32| {
            (4 << 26) | (dst << 21) | (a << 16) | (b << 11) | (c << 6) | (xo << 1)
        };
        let mut words = vec![
            0xe024_0000, // psq_l f1,0(r4),0,0: x and y
            0xe064_8008, // psq_l f3,8(r4),1,0: z and one
        ];
        for row in 0..3u32 {
            words.extend([
                0xe003_0000 | (row * 16), // psq_l f0,row(r3),0,0: first two coefficients
                0xe043_0008 | (row * 16), // psq_l f2,row+8(r3),0,0: last two coefficients
                ps(4, 0, 0, 1, 25),       // ps_mul f4,f0,f1
                ps(4, 2, 4, 3, 29),       // ps_madd f4,f2,f3,f4
                ps(4, 4, 4, 4, 10),       // ps_sum0 f4,f4,f4,f4
                0xf085_8000 | (row * 4),  // psq_st f4,row(r5),1,0
            ]);
        }
        let above_one = f32::from_bits(0x3f80_0001);
        let below_one = f32::from_bits(0x3f7f_fffe);
        let matrix = [
            -1.0, 0.0, above_one, 0.0, 2.0, -3.0, 2.0, 5.0, -2.0, 3.0, 0.5, -9.0,
        ];
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, MATRIX, &matrix);
        put(&mut mem, VECTOR, &[1.0, 2.0, below_one]);
        for (i, &word) in words.iter().enumerate() {
            mem.write_u32(CODE + 4 * i as u32, word).unwrap();
        }
        let mut cpu = Cpu::new();
        cpu.pc = CODE;
        cpu.msr = MSR_FP;
        cpu.gpr[3..6].copy_from_slice(&[MATRIX, VECTOR, DEST]);
        for _ in &words {
            cpu.step(&mut mem).unwrap();
        }
        assert_eq!(cpu.exceptions, 0);
        let reference = get::<3>(&mut mem, DEST).map(f32::to_bits);
        assert_eq!(reference[0], (-2.0f32.powi(-46)).to_bits());

        assert_eq!(
            RamAffine::Point.execute(&mut mem, [MATRIX, VECTOR, DEST]),
            Some(())
        );
        assert_eq!(get::<3>(&mut mem, DEST)[0], 0.0);
        assert_eq!(
            RamAffine::PairedPoint.execute(&mut mem, [MATRIX, VECTOR, DEST]),
            Some(())
        );
        assert_eq!(get::<3>(&mut mem, DEST).map(f32::to_bits), reference);
    }

    #[test]
    fn invalid_or_nonfinite_values_decline_before_guest_memory_changes() {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, MATRIX, &TRANSFORM);
        put(&mut mem, VECTOR, &[2.0, -3.0, 4.0]);
        put(&mut mem, DEST, &[44.0; 3]);
        for [a, b, dst] in [
            [MATRIX, 0xcc00_0000, DEST],
            [MATRIX, 0x817f_fff8, DEST],
            [MATRIX + 1, VECTOR, DEST],
            [MATRIX, VECTOR, DEST + 1],
            [MATRIX, VECTOR, 0x817f_fff8],
        ] {
            assert_eq!(RamAffine::Point.execute(&mut mem, [a, b, dst]), None);
        }
        put(&mut mem, VECTOR, &[f32::INFINITY, 0.0, 0.0]);
        assert_eq!(
            RamAffine::Direction.execute(&mut mem, [MATRIX, VECTOR, DEST]),
            None
        );
        put(&mut mem, VECTOR, &[2.0, -3.0, f32::MAX]);
        assert_eq!(
            RamAffine::Point.execute(&mut mem, [MATRIX, VECTOR, DEST]),
            None
        );
        assert_eq!(get::<3>(&mut mem, DEST), [44.0; 3]);
        assert_eq!(mem.ram(0x817f_fff8, 8).unwrap(), &[0; 8]);
    }
}
