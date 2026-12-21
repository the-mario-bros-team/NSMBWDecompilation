//! Big-endian guest RAM adapters for GQR0 float paired-single XYZ operations.
//!
//! Each vector occupies three aligned words in RAM. Sources may overlap the
//! destination, including through RAM aliases. Unsupported addresses and
//! nonfinite inputs or results return `None` before any write so the caller can
//! fall back to guest execution. Callers verify the guest register, GQR, and
//! timing requirements before substituting a native operation.

use super::AccountedLeaf;
use guest_cpu::{fp, Cpu};
use guest_mem::Mem;

const VECTOR_HALF_OFFSET: u32 = 0x4f18;
const HALF_ANGLE_THRESHOLD_OFFSET: u32 = 0x4f10;

/// The E1 C helper and its three paired-vector callees.
pub(super) const HALF_ANGLE_CODE: [(u32, u32); 4] = [
    (0x801c_1570, 0x801c_1644),
    (0x801c_13f0, 0x801c_141c),
    (0x801c_1470, 0x801c_14bc),
    (0x801c_1510, 0x801c_152c),
];

/// Guest register layouts accepted by the vector dispatcher.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamVector {
    /// Adds the vectors in r3 and r4, writing to r5.
    Add,
    /// Subtracts the vector in r4 from r3, writing to r5.
    Subtract,
    /// Writes the cross product of the vectors in r3 and r4 to r5.
    Cross,
    /// Scales the vector in r3 by lane 0 of f1, writing to r4.
    ScaleFpr1Ps0,
    /// Normalizes the vector in r3, writing to r4.
    Normalize,
    /// Writes the SDK half angle of r3 and r4 to r5.
    HalfAngle,
}

impl RamVector {
    pub(crate) fn execute(
        self,
        mem: &mut Mem,
        [r2, r3, r4, r5]: [u32; 4],
        fpr1_ps0: f64,
    ) -> Option<()> {
        match self {
            Self::Add => add(mem, r3, r4, r5),
            Self::Subtract => subtract(mem, r3, r4, r5),
            Self::Cross => cross(mem, r3, r4, r5),
            Self::ScaleFpr1Ps0 => scale(mem, r3, fpr1_ps0, r4),
            Self::Normalize => {
                let unit = normalized_xyz(mem, r2, r3, VECTOR_HALF_OFFSET)?;
                write_xyz(mem, r4, unit)
            }
            Self::HalfAngle => half_angle(mem, r2, r3, r4, r5),
        }
    }

    fn ordered_program(self) -> Option<&'static [u32]> {
        const ADD: [u32; 9] = [
            0xe023_0000, // psq_l f1,0(r3),0,0
            0xe044_0000, // psq_l f2,0(r4),0,0
            0x1061_102a, // ps_add f3,f1,f2
            0xf065_0000, // psq_st f3,0(r5),0,0
            0xe023_8008, // psq_l f1,8(r3),1,0
            0xe044_8008, // psq_l f2,8(r4),1,0
            0x1061_102a,
            0xf065_8008, // psq_st f3,8(r5),1,0
            0x4e80_0020, // blr
        ];
        const SUB: [u32; 9] = {
            let mut code = ADD;
            code[2] = 0x1061_1028; // ps_sub f3,f1,f2
            code[6] = code[2];
            code
        };
        const SCALE: [u32; 7] = [
            0xe043_0000, // psq_l f2,0(r3),0,0
            0x1062_0058, // ps_muls0 f3,f2,f1
            0xf064_0000, // psq_st f3,0(r4),0,0
            0xe043_8008, // psq_l f2,8(r3),1,0
            0x1062_0058,
            0xf064_8008, // psq_st f3,8(r4),1,0
            0x4e80_0020, // blr
        ];
        const CROSS: [u32; 15] = [
            0xe024_0000, // psq_l f1,0(r4),0,0
            0xc043_0008, // lfs f2,8(r3)
            0xe003_0000, // psq_l f0,0(r3),0,0
            0x10c1_0ca0, // ps_merge10 f6,f1,f1
            0xc064_0008, // lfs f3,8(r4)
            0x1081_00b2, // ps_mul f4,f1,f2
            0x10e1_0018, // ps_muls0 f7,f1,f0
            0x10a0_20f8, // ps_msub f5,f0,f3,f4
            0x1100_39b8, // ps_msub f8,f0,f6,f7
            0x1125_2ce0, // ps_merge11 f9,f5,f5
            0x1145_4460, // ps_merge01 f10,f5,f8
            0xf125_8000, // psq_st f9,0(r5),1,0
            0x1140_5050, // ps_neg f10,f10
            0xf145_0004, // psq_st f10,4(r5),0,0
            0x4e80_0020, // blr
        ];
        match self {
            Self::Add => Some(&ADD),
            Self::Subtract => Some(&SUB),
            Self::ScaleFpr1Ps0 => Some(&SCALE),
            Self::Cross => Some(&CROSS),
            _ => None,
        }
    }

    pub(super) fn ordered_return_offset(self) -> Option<u32> {
        Some(4 * (self.ordered_program()?.len() as u32 - 1))
    }

    /// Stage the exact register results and stores of a checked paired leaf.
    pub(super) fn run_ordered_leaf(
        self,
        pc: u32,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
    ) -> AccountedLeaf {
        if self == Self::Normalize {
            return run_refined_leaf(false, pc, cpu, mem, end);
        }
        let Some(program) = self.ordered_program() else {
            return AccountedLeaf::Unsupported;
        };
        let code_bytes = program.len() * 4;
        let Some(code) = mem.ram(pc, code_bytes) else {
            return AccountedLeaf::Unsupported;
        };
        if !code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .eq(program.iter().copied())
        {
            return AccountedLeaf::Unsupported;
        }
        let retired = program.len() as u64;
        if end.saturating_sub(cpu.cycles) <= retired {
            return AccountedLeaf::Poll;
        }

        let scaled = self == Self::ScaleFpr1Ps0;
        let dest = cpu.gpr[if scaled { 4 } else { 5 }];
        let Some(destination) = mem.ram(dest, 12) else {
            return AccountedLeaf::Unsupported;
        };
        let dest_start = destination.as_ptr().addr();
        let code_start = code.as_ptr().addr();
        if dest & 3 != 0
            || !mem.is_untracked_ram_range(dest, 12)
            || (dest_start < code_start + code_bytes && code_start < dest_start + 12)
        {
            return AccountedLeaf::Unsupported;
        }
        let Some((left, left_z_address)) = read_xyz_with_z_address(mem, cpu.gpr[3]) else {
            return AccountedLeaf::Unsupported;
        };
        let mut returned = cpu.clone();
        let output = if self == Self::Cross {
            let Some(right) = read_xyz(mem, cpu.gpr[4]) else {
                return AccountedLeaf::Unsupported;
            };
            stage_cross(&mut returned, left, right)
        } else {
            let Some(output) =
                self.stage_interleaved(&mut returned, mem, left, left_z_address, dest_start)
            else {
                return AccountedLeaf::Unsupported;
            };
            output
        };
        returned.pc = pc + (code_bytes - 4) as u32;
        returned.cycles += retired - 1;
        if returned.step(mem).is_err() || write_xyz(mem, dest, output).is_none() {
            return AccountedLeaf::Unsupported;
        }
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    /// The pair store precedes the Z loads for add, subtract and scale.
    fn stage_interleaved(
        self,
        returned: &mut Cpu,
        mem: &Mem,
        left: [f64; 3],
        left_z_address: usize,
        dest_start: usize,
    ) -> Option<[f64; 3]> {
        let scaled = self == Self::ScaleFpr1Ps0;
        let (right, right_z_address) = if scaled {
            ([fp::force25(returned.fpr[1][0]); 3], None)
        } else {
            let (right, address) = read_xyz_with_z_address(mem, returned.gpr[4])?;
            (right, Some(address))
        };

        let combine = |a, b| {
            fp::round_single(match self {
                Self::Add => a + b,
                Self::Subtract => a - b,
                Self::ScaleFpr1Ps0 => a * b,
                _ => unreachable!(),
            })
        };
        let pair = [combine(left[0], right[0]), combine(left[1], right[1])];
        let forwarded_z = |original, address: usize| match address.checked_sub(dest_start) {
            Some(0) => pair[0],
            Some(4) => pair[1],
            _ => original,
        };
        let left_z = forwarded_z(left[2], left_z_address);
        let right_z = right_z_address.map_or(right[2], |address| forwarded_z(right[2], address));
        let z = combine(left_z, right_z);
        if scaled {
            returned.fpr[2] = [left_z, 1.0];
        } else {
            returned.fpr[1] = [left_z, 1.0];
            returned.fpr[2] = [right_z, 1.0];
        }
        returned.fpr[3] = [z, combine(1.0, if scaled { right[2] } else { 1.0 })];
        Some([pair[0], pair[1], z])
    }
}

fn stage_cross(cpu: &mut Cpu, [ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3]) -> [f64; 3] {
    let single = fp::round_single;
    let msub = |a: f64, c: f64, b: f64| single(fp::fma(a, c, -b));
    let f4 = [single(bx * az), single(by * az)];
    let f5 = [msub(ax, bz, f4[0]), msub(ay, bz, f4[1])];
    let f7 = [single(bx * ax), single(by * ax)];
    let f8 = [msub(ax, by, f7[0]), msub(ay, bx, f7[1])];
    let f9 = [f5[1]; 2];
    let f10 = [-f5[0], -f8[1]];
    cpu.fpr[..11].copy_from_slice(&[
        [ax, ay],
        [bx, by],
        [az; 2],
        [bz; 2],
        f4,
        f5,
        [by, bx],
        f7,
        f8,
        f9,
        f10,
    ]);
    [f9[0], f10[0], f10[1]]
}

/// Read-only vector operations returning a single-precision value in f1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamVectorScalar {
    Dot,
    SquareDistance,
    Magnitude,
}

pub(super) const REFINED_VECTOR_RETURN_OFFSET: u32 = 0x40;

impl RamVectorScalar {
    pub(crate) fn return_offset(self) -> u32 {
        match self {
            Self::Dot => 0x1c,
            Self::SquareDistance => 0x24,
            Self::Magnitude => REFINED_VECTOR_RETURN_OFFSET,
        }
    }

    pub(crate) fn execute(self, mem: &Mem, r2: u32, lhs: u32, rhs: u32) -> Option<f64> {
        let left = read_xyz(mem, lhs)?;
        let result = match self {
            Self::Dot | Self::SquareDistance => {
                let right = read_xyz(mem, rhs)?;
                let (a, b) = self.product_vectors(left, right);
                paired_dot(a, b)
            }
            Self::Magnitude => {
                let squared = squared_length(left);
                if squared == 0.0 {
                    // The SDK compares against half minus half, then skips the
                    // estimate and the load of the other coefficient.
                    refinement_constant(mem, r2, VECTOR_HALF_OFFSET, 0.5)?;
                    squared
                } else {
                    let [reciprocal, _, _] =
                        refine_reciprocal_length(mem, r2, squared, VECTOR_HALF_OFFSET)?;
                    fp::round_single(squared * fp::force25(reciprocal))
                }
            }
        };
        result.is_finite().then_some(result)
    }

    fn product_vectors(self, left: [f64; 3], right: [f64; 3]) -> ([f64; 3], [f64; 3]) {
        if self == Self::SquareDistance {
            let delta = std::array::from_fn(|i| fp::round_single(left[i] - right[i]));
            (delta, delta)
        } else {
            (left, right)
        }
    }
}

pub(super) fn normalized_xyz(
    mem: &Mem,
    r2: u32,
    address: u32,
    half_offset: u32,
) -> Option<[f64; 3]> {
    normalize_xyz(mem, r2, read_xyz(mem, address)?, half_offset)
}

fn normalize_xyz(mem: &Mem, r2: u32, vector: [f64; 3], half_offset: u32) -> Option<[f64; 3]> {
    let [reciprocal, _, _] =
        refine_reciprocal_length(mem, r2, squared_length(vector), half_offset)?;
    let multiplier = fp::force25(reciprocal);
    Some(vector.map(|value| fp::round_single(value * multiplier)))
}

fn paired_dot([x, y, z]: [f64; 3], [a, b, c]: [f64; 3]) -> f64 {
    // The Y and Z products round before the fused XY sum.
    let xy = fp::round_single(fp::fma(x, a, fp::round_single(y * b)));
    fp::round_single(xy + fp::round_single(z * c))
}

fn half_angle(mem: &mut Mem, r2: u32, a: u32, b: u32, out: u32) -> Option<()> {
    let threshold_at = r2.checked_sub(HALF_ANGLE_THRESHOLD_OFFSET)?;
    if threshold_at & 3 != 0 {
        return None;
    }
    let threshold = f32::from_be_bytes(mem.ram(threshold_at, 4)?.try_into().ok()?);
    if !threshold.is_finite() {
        return None;
    }
    let unit_a = normalize_xyz(mem, r2, read_xyz(mem, a)?.map(|x| -x), VECTOR_HALF_OFFSET)?;
    let unit_b = normalize_xyz(mem, r2, read_xyz(mem, b)?.map(|x| -x), VECTOR_HALF_OFFSET)?;
    let sum = std::array::from_fn(|i| fp::round_single(unit_a[i] + unit_b[i]));
    let dot = paired_dot(sum, sum);
    if !dot.is_finite() {
        return None;
    }
    let result = if dot > f64::from(threshold) {
        normalize_xyz(mem, r2, sum, VECTOR_HALF_OFFSET)?
    } else {
        sum
    };
    write_xyz(mem, out, result)
}

fn squared_length([x, y, z]: [f64; 3]) -> f64 {
    let single = fp::round_single;
    // ps_mul rounds x*x and y*y before the fused Z product adds x*x.
    let xz = single(fp::fma(z, z, single(x * x)));
    single(xz + single(y * y))
}

fn refine_reciprocal_length(
    mem: &Mem,
    r2: u32,
    squared: f64,
    half_offset: u32,
) -> Option<[f64; 3]> {
    if squared <= 0.0 || !squared.is_finite() {
        return None;
    }
    refinement_constant(mem, r2, half_offset, 0.5)?;
    refinement_constant(mem, r2, half_offset.checked_sub(4)?, 3.0)?;
    let single = fp::round_single;
    let estimate = fp::rsqrt_estimate(squared);
    let estimate_squared = single(estimate * fp::force25(estimate));
    let half_estimate = single(estimate * 0.5);
    let correction = single(-fp::fma(estimate_squared, squared, -3.0));
    let reciprocal = single(correction * half_estimate);
    reciprocal
        .is_finite()
        .then_some([reciprocal, correction, half_estimate])
}

fn refinement_constant(mem: &Mem, r2: u32, offset: u32, value: f32) -> Option<()> {
    let address = r2.checked_sub(offset)?;
    (address & 3 == 0 && mem.ram(address, 4)? == value.to_be_bytes()).then_some(())
}

struct RefinedRegisters {
    half: usize,
    xy: usize,
    squares: usize,
    z: usize,
    sum: usize,
    norm: usize,
    three: usize,
    estimate: usize,
    correction: usize,
    half_estimate: usize,
    zero: usize,
}

/// Match the paired-single sequence with the scratch registers in the DOL.
fn match_refined_program(magnitude: bool, words: &[[u8; 4]]) -> Option<RefinedRegisters> {
    let fd = |i: usize| ((u32::from_be_bytes(words[i]) >> 21) & 31) as usize;
    let [half, xy, squares, z] = [fd(0), fd(1), fd(2), fd(3)];
    let [sum, norm, three, estimate, correction, half_estimate] = if magnitude {
        [fd(5), fd(6), fd(10), fd(9), fd(11), fd(12)]
    } else {
        [fd(4), fd(5), fd(6), fd(7), fd(8), fd(9)]
    };
    let zero = fd(4);
    let mut registers = 0u32;
    for reg in [
        half,
        xy,
        squares,
        z,
        sum,
        norm,
        three,
        estimate,
        correction,
        half_estimate,
    ]
    .into_iter()
    .chain(magnitude.then_some(zero))
    {
        if registers & (1 << reg) != 0 {
            return None;
        }
        registers |= 1 << reg;
    }
    if magnitude && norm != 1 {
        return None;
    }

    let fp_op = |opcode: u32, xo: u32, fd: usize, fa: usize, fb: usize, fc: usize| {
        opcode << 26
            | (fd as u32) << 21
            | (fa as u32) << 16
            | (fb as u32) << 11
            | (fc as u32) << 6
            | xo << 1
    };
    let lfs_half = 0xc002_b0e8 | (half as u32) << 21;
    let lfs_three = 0xc002_b0ec | (three as u32) << 21;
    let load_xy = 0xe003_0000 | (xy as u32) << 21;
    let square_xy = fp_op(4, 25, squares, xy, 0, xy);
    let add_z = fp_op(4, 29, sum, z, squares, z);
    let norm_sum = fp_op(4, 10, norm, sum, squares, z);
    let reciprocal = fp_op(63, 26, estimate, 0, norm, 0);
    let square_est = fp_op(59, 25, correction, estimate, 0, estimate);
    let half_est = fp_op(59, 25, half_estimate, estimate, 0, half);
    let correct = fp_op(59, 30, correction, correction, three, norm);
    let refine = fp_op(59, 25, estimate, correction, 0, half_estimate);
    let program = if magnitude {
        [
            lfs_half,
            load_xy,
            square_xy,
            0xc003_0008 | (z as u32) << 21,
            fp_op(59, 20, zero, half, half, 0),
            add_z,
            norm_sum,
            0xfc01_0000 | (zero as u32) << 11,
            0x4182_0020,
            reciprocal,
            lfs_three,
            square_est,
            half_est,
            correct,
            refine,
            fp_op(59, 25, norm, norm, 0, estimate),
            0x4e80_0020,
        ]
    } else {
        [
            lfs_half,
            load_xy,
            square_xy,
            0xe003_8008 | (z as u32) << 21,
            add_z,
            norm_sum,
            lfs_three,
            reciprocal,
            square_est,
            half_est,
            correct,
            refine,
            fp_op(4, 12, xy, xy, 0, estimate),
            0xf004_0000 | (xy as u32) << 21,
            fp_op(4, 12, z, z, 0, estimate),
            0xf004_8008 | (z as u32) << 21,
            0x4e80_0020,
        ]
    };
    words
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .eq(program)
        .then_some(RefinedRegisters {
            half,
            xy,
            squares,
            z,
            sum,
            norm,
            three,
            estimate,
            correction,
            half_estimate,
            zero,
        })
}

/// Stage the paired arithmetic and its register results. Run the magnitude
/// comparison and branch and the common return on PPC.
fn run_refined_leaf(
    magnitude: bool,
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    let code_bytes = REFINED_VECTOR_RETURN_OFFSET as usize + 4;
    let Some(code) = mem.ram(pc, code_bytes) else {
        return AccountedLeaf::Unsupported;
    };
    let Some(RefinedRegisters {
        half,
        xy,
        squares,
        z,
        sum,
        norm,
        three,
        estimate,
        correction,
        half_estimate,
        zero,
    }) = match_refined_program(magnitude, code.as_chunks::<4>().0)
    else {
        return AccountedLeaf::Unsupported;
    };

    let Some([x, y, source_z]) = read_xyz(mem, cpu.gpr[3]) else {
        return AccountedLeaf::Unsupported;
    };
    let single = fp::round_single;
    let xy_squares = [single(x * x), single(y * y)];
    let z_pair = [source_z, if magnitude { source_z } else { 1.0 }];
    let sums = [
        single(fp::fma(z_pair[0], z_pair[0], xy_squares[0])),
        single(fp::fma(z_pair[1], z_pair[1], xy_squares[1])),
    ];
    let squared = single(sums[0] + xy_squares[1]);
    let zero_return = magnitude && squared == 0.0;
    let retired = if zero_return { 10 } else { 17 };
    if end.saturating_sub(cpu.cycles) <= retired {
        return AccountedLeaf::Poll;
    }
    let dest = cpu.gpr[4];
    if !magnitude {
        let Some(destination) = mem.ram(dest, 12) else {
            return AccountedLeaf::Unsupported;
        };
        let dst = destination.as_ptr().addr();
        let start = code.as_ptr().addr();
        if dest & 3 != 0
            || !mem.is_untracked_ram_range(dest, 12)
            || (dst < start + code_bytes && start < dst + 12)
        {
            return AccountedLeaf::Unsupported;
        }
    }
    let r2 = cpu.gpr[2];
    let mut returned = cpu.clone();
    returned.fpr[half] = [0.5; 2];
    returned.fpr[xy] = [x, y];
    returned.fpr[squares] = xy_squares;
    returned.fpr[z] = z_pair;
    returned.fpr[sum] = sums;
    returned.fpr[norm] = [squared, z_pair[1]];
    if magnitude {
        returned.fpr[zero] = [0.0; 2];
        returned.pc = pc + 0x1c;
        returned.cycles += 7;
        let next = pc
            + if zero_return {
                REFINED_VECTOR_RETURN_OFFSET
            } else {
                0x24
            };
        if returned.step(mem).is_err() || returned.step(mem).is_err() || returned.pc != next {
            return AccountedLeaf::Unsupported;
        }
    }
    let output = if zero_return {
        if refinement_constant(mem, r2, VECTOR_HALF_OFFSET, 0.5).is_none() {
            return AccountedLeaf::Unsupported;
        }
        None
    } else {
        let Some([scale, corrected, half_scale]) =
            refine_reciprocal_length(mem, r2, squared, VECTOR_HALF_OFFSET)
        else {
            return AccountedLeaf::Unsupported;
        };
        returned.fpr[three] = [3.0; 2];
        returned.fpr[estimate] = [scale; 2];
        returned.fpr[correction] = [corrected; 2];
        returned.fpr[half_estimate] = [half_scale; 2];
        if magnitude {
            returned.fpr[norm] = [single(squared * fp::force25(scale)); 2];
            None
        } else {
            returned.fpr[xy] = [x, y].map(|value| single(value * fp::force25(scale)));
            returned.fpr[z] = z_pair.map(|value| single(value * fp::force25(scale)));
            Some([returned.fpr[xy][0], returned.fpr[xy][1], returned.fpr[z][0]])
        }
    };
    returned.pc = pc + REFINED_VECTOR_RETURN_OFFSET;
    returned.cycles = cpu.cycles + retired - 1;
    if returned.step(mem).is_err() || output.is_some_and(|xyz| write_xyz(mem, dest, xyz).is_none())
    {
        return AccountedLeaf::Unsupported;
    }
    *cpu = returned;
    AccountedLeaf::Retired(retired)
}

/// Accounts the exact GQR0 float SDK product leaves, including their paired
/// scratch registers. Run the original ps_sum0 and return for the final state.
pub(super) fn run_scalar(
    operation: RamVectorScalar,
    pc: u32,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
) -> AccountedLeaf {
    if operation == RamVectorScalar::Magnitude {
        return run_refined_leaf(true, pc, cpu, mem, end);
    }
    const DOT: [u32; 8] = [
        0xe043_0004, // psq_l f2,4(r3),0,0
        0xe064_0004, // psq_l f3,4(r4),0,0
        0x1042_00f2, // ps_mul f2,f2,f3
        0xe0a3_0000, // psq_l f5,0(r3),0,0
        0xe084_0000, // psq_l f4,0(r4),0,0
        0x1065_113a, // ps_madd f3,f5,f4,f2
        0x1023_1094, // ps_sum0 f1,f3,f2,f2
        0x4e80_0020, // blr
    ];
    const SQUARE_DISTANCE: [u32; 10] = [
        DOT[0],
        DOT[1],
        0x1042_1828, // ps_sub f2,f2,f3
        DOT[3],
        DOT[4],
        0x1042_00b2, // ps_mul f2,f2,f2
        0x1065_2028, // ps_sub f3,f5,f4
        0x1063_10fa, // ps_madd f3,f3,f3,f2
        DOT[6],
        DOT[7],
    ];
    let expected: &[u32] = match operation {
        RamVectorScalar::Dot => &DOT,
        RamVectorScalar::SquareDistance => &SQUARE_DISTANCE,
        RamVectorScalar::Magnitude => return AccountedLeaf::Unsupported,
    };
    let Some(code) = mem.ram(pc, expected.len() * 4) else {
        return AccountedLeaf::Unsupported;
    };
    let (words, _) = code.as_chunks::<4>();
    if !words
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .eq(expected.iter().copied())
    {
        return AccountedLeaf::Unsupported;
    }
    let retired = expected.len() as u64;
    if end.saturating_sub(cpu.cycles) <= retired {
        return AccountedLeaf::Poll;
    }
    let (Some(left), Some(right)) = (read_xyz(mem, cpu.gpr[3]), read_xyz(mem, cpu.gpr[4])) else {
        return AccountedLeaf::Unsupported;
    };
    let ([x, y, z], [a, b, c]) = operation.product_vectors(left, right);
    let single = fp::round_single;
    let products = [single(y * b), single(z * c)];
    let sums = [
        single(fp::fma(x, a, products[0])),
        single(fp::fma(y, b, products[1])),
    ];
    if !single(sums[0] + products[1]).is_finite() || !sums[1].is_finite() {
        return AccountedLeaf::Unsupported;
    }
    let mut returned = cpu.clone();
    returned.fpr[2..6].copy_from_slice(&[products, sums, [right[0], right[1]], [left[0], left[1]]]);
    returned.pc = pc + operation.return_offset() - 4;
    AccountedLeaf::finish(cpu, mem, returned, retired, 2)
}

/// Adds two XYZ vectors with the per-lane rounding of `ps_add`.
pub fn add(mem: &mut Mem, lhs: u32, rhs: u32, dest: u32) -> Option<()> {
    let [x, y, z] = read_xyz(mem, lhs)?;
    let [a, b, c] = read_xyz(mem, rhs)?;
    write_xyz(mem, dest, [x + a, y + b, z + c])
}

/// Subtracts the right-hand XYZ vector from the left with `ps_sub` rounding.
pub fn subtract(mem: &mut Mem, lhs: u32, rhs: u32, dest: u32) -> Option<()> {
    let [x, y, z] = read_xyz(mem, lhs)?;
    let [a, b, c] = read_xyz(mem, rhs)?;
    write_xyz(mem, dest, [x - a, y - b, z - c])
}

/// Computes a paired-single cross product, including the SDK's final negations.
pub fn cross(mem: &mut Mem, lhs: u32, rhs: u32, dest: u32) -> Option<()> {
    let [x, y, z] = read_xyz(mem, lhs)?;
    let [a, b, c] = read_xyz(mem, rhs)?;
    let msub = |a, b, c, d| fp::fma(a, b, -fp::round_single(c * d));
    write_xyz(
        mem,
        dest,
        [msub(y, c, b, z), -msub(x, c, a, z), -msub(y, a, b, x)],
    )
}

/// Scales XYZ like `ps_muls0` or `ps_muls1` using the caller's selected FPR lane.
pub fn scale(mem: &mut Mem, source: u32, scalar: f64, dest: u32) -> Option<()> {
    if !scalar.is_finite() {
        return None;
    }
    let multiplier = fp::force25(scalar);
    let result = read_xyz(mem, source)?.map(|value| value * multiplier);
    write_xyz(mem, dest, result)
}

pub(super) fn read_xyz(mem: &Mem, address: u32) -> Option<[f64; 3]> {
    read_xyz_with_z_address(mem, address).map(|(xyz, _)| xyz)
}

fn read_xyz_with_z_address(mem: &Mem, address: u32) -> Option<([f64; 3], usize)> {
    if address & 3 != 0 {
        return None;
    }
    let (words, _) = mem.ram(address, 12)?.as_chunks::<4>();
    let xyz =
        std::array::from_fn(|i| f64::from_bits(fp::single_to_double(u32::from_be_bytes(words[i]))));
    xyz.iter()
        .all(|value| value.is_finite())
        .then_some((xyz, words[2].as_ptr().addr()))
}

fn write_xyz(mem: &mut Mem, address: u32, xyz: [f64; 3]) -> Option<()> {
    let rounded = xyz.map(fp::round_single);
    if address & 3 != 0 || rounded.iter().any(|value| !value.is_finite()) {
        return None;
    }
    let (words, _) = mem.ram_mut(address, 12)?.as_chunks_mut::<4>();
    for (word, value) in words.iter_mut().zip(rounded) {
        *word = fp::double_to_single(value.to_bits()).to_be_bytes();
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::{add, scale, subtract};
    use guest_cpu::{Cpu, MSR_FP};
    use guest_mem::{Mem, NullMmio, MEM1_SIZE};

    const LEFT: u32 = 0x8000_1000;
    const RIGHT: u32 = 0x8000_2000;
    const DEST: u32 = 0x8000_3000;
    const CODE: u32 = 0x8000_4000;
    const SENTINEL: u32 = 0x5a5a_5a5a;

    fn put(mem: &mut Mem, address: u32, words: [u32; 3]) {
        for (i, word) in words.into_iter().enumerate() {
            mem.write_u32(address + 4 * i as u32, word).unwrap();
        }
    }

    fn get(mem: &mut Mem, address: u32) -> [u32; 3] {
        std::array::from_fn(|i| mem.read_u32(address + 4 * i as u32).unwrap())
    }

    fn run_ppc(mem: &mut Mem, program: &[u32], scalar: [f64; 2]) -> [u32; 3] {
        for (i, &word) in program.iter().enumerate() {
            mem.write_u32(CODE + 4 * i as u32, word).unwrap();
        }
        mem.write_u32(DEST + 12, SENTINEL).unwrap();
        let mut cpu = Cpu::new();
        cpu.pc = CODE;
        cpu.msr = MSR_FP;
        cpu.gpr[3..6].copy_from_slice(&[LEFT, RIGHT, DEST]);
        cpu.fpr[2] = scalar;
        assert_eq!(cpu.gqr(0), 0);
        for _ in program {
            cpu.step(mem).unwrap();
        }
        assert_eq!(cpu.pc, CODE + 4 * program.len() as u32);
        assert_eq!(cpu.exceptions, 0);
        assert_eq!(mem.read_u32(DEST + 12).unwrap(), SENTINEL);
        get(mem, DEST)
    }

    #[test]
    fn add_and_subtract_match_paired_instructions_with_overlapping_buffers() {
        let left = [0x3f80_0000, 0x8000_0000, 1]; // 1, -0, smallest positive subnormal
        let right = [0x3380_0000, 0x8000_0000, 1]; // half an ULP above 1, -0, subnormal
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, RIGHT, right);
        for (op, run_native, expected) in [
            (
                0x1061_102a,
                add as fn(&mut Mem, u32, u32, u32) -> _,
                [0x3f80_0000, 0x8000_0000, 2],
            ),
            (0x1061_1028, subtract, [0x3f7f_ffff, 0, 0]),
        ] {
            put(&mut mem, LEFT, left);
            let reference = run_ppc(
                &mut mem,
                &[
                    0xe023_0000, // psq_l f1,0(r3),0,0
                    0xe044_0000, // psq_l f2,0(r4),0,0
                    op,          // ps_add/ps_sub f3,f1,f2
                    0xf065_0000, // psq_st f3,0(r5),0,0
                    0xe023_8008, // psq_l f1,8(r3),1,0
                    0xe044_8008, // psq_l f2,8(r4),1,0
                    op,
                    0xf065_8008, // psq_st f3,8(r5),1,0
                ],
                [0.0; 2],
            );
            assert_eq!(reference, expected);

            let overlap = 0xc000_1004; // The uncached alias of LEFT + 4.
            mem.write_u32(LEFT + 16, SENTINEL).unwrap();
            assert_eq!(run_native(&mut mem, LEFT, RIGHT, overlap), Some(()));
            assert_eq!(get(&mut mem, LEFT + 4), reference);
            assert_eq!(mem.read_u32(LEFT).unwrap(), left[0]);
            assert_eq!(mem.read_u32(LEFT + 16).unwrap(), SENTINEL);
            assert_eq!(get(&mut mem, RIGHT), right);
        }
    }

    #[test]
    fn scale_matches_both_packed_scalar_lanes_with_multiplier_rounding() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let source = [0x3f80_0001, 0x8000_0000, 0x8000_0001];
        let scalar = [f64::from_bits(0x3ff0_0000_0c00_0000), -2.0];
        for (op, lane, expected) in [
            (0x1061_0098, 0, [0x3f80_0002, 0x8000_0000, 0x8000_0001]),
            (0x1061_009a, 1, [0xc000_0001, 0, 2]),
        ] {
            put(&mut mem, LEFT, source);
            let reference = run_ppc(
                &mut mem,
                &[
                    0xe023_0000, // psq_l f1,0(r3),0,0
                    op,          // ps_muls0/ps_muls1 f3,f1,f2
                    0xf065_0000, // psq_st f3,0(r5),0,0
                    0xe023_8008, // psq_l f1,8(r3),1,0
                    op,
                    0xf065_8008, // psq_st f3,8(r5),1,0
                ],
                scalar,
            );
            assert_eq!(reference, expected);
            // Rounding just the product would keep the original X for lane 0.
            if lane == 0 {
                let unrounded = (f32::from_bits(source[0]) as f64 * scalar[0]) as f32;
                assert_eq!(unrounded.to_bits(), source[0]);
            }
            assert_eq!(scale(&mut mem, LEFT, scalar[lane], LEFT), Some(()));
            assert_eq!(get(&mut mem, LEFT), reference);
        }
    }

    #[test]
    fn declines_unaligned_mmio_cross_bank_and_nonfinite_vectors_without_writing() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let edge = 0x8000_0000 + MEM1_SIZE as u32 - 8;
        let mmio = 0xcc00_0000;
        let finite = [1.0, 2.0, f32::MAX].map(f32::to_bits);
        put(&mut mem, LEFT, finite);
        put(&mut mem, RIGHT, finite);
        put(&mut mem, DEST, [SENTINEL; 3]);
        mem.write_u32(edge, SENTINEL).unwrap();
        mem.write_u32(edge + 4, SENTINEL).unwrap();

        for [lhs, rhs, dest] in [
            [LEFT + 1, RIGHT, DEST],
            [LEFT, RIGHT, DEST + 1],
            [mmio, RIGHT, DEST],
            [LEFT, RIGHT, mmio],
            [LEFT, edge, DEST],
            [LEFT, RIGHT, edge],
            [LEFT, RIGHT, DEST], // Overflow only in Z.
        ] {
            assert_eq!(add(&mut mem, lhs, rhs, dest), None);
        }
        assert_eq!(scale(&mut mem, LEFT, 2.0, DEST), None);
        assert_eq!(scale(&mut mem, LEFT, f64::INFINITY, DEST), None);
        mem.write_u32(RIGHT + 8, f32::NAN.to_bits()).unwrap();
        assert_eq!(subtract(&mut mem, LEFT, RIGHT, DEST), None);

        assert_eq!(get(&mut mem, DEST), [SENTINEL; 3]);
        assert_eq!(mem.read_u32(edge).unwrap(), SENTINEL);
        assert_eq!(mem.read_u32(edge + 4).unwrap(), SENTINEL);
    }
}
