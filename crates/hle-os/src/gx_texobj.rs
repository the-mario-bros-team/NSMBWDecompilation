//! Accounted E1 GX texture-object field access and publication.

use super::{
    gx_matrix::forward_branch,
    gx_projection::{overlaps, read_word, state_slot},
    AccountedLeaf,
};
use guest_cpu::{fp, Cpu, MSR_FP};
use guest_mem::Mem;

const BLR: u32 = 0x4e80_0020;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextureObject {
    InitTlut,
    InitTlutRegion,
    InitTexCacheRegion,
    SetTexRegionCallback,
    SetTlutRegionCallback,
    SetWrap,
    SetTlut,
    SetFilter,
    SetLod,
    GetLodAll,
    SetUserData,
    GetUserData,
    GetAll,
    GetWidth,
    GetHeight,
    GetFormat,
    GetWrapS,
    GetWrapT,
    GetMipmap,
    GetTlut,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Field {
    address: u32,
    bytes: usize,
}

impl Field {
    fn word(address: u32) -> Self {
        Self { address, bytes: 4 }
    }

    fn ram(self, mem: &Mem) -> Option<&[u8]> {
        if self.address as usize & (self.bytes - 1) != 0 {
            return None;
        }
        mem.ram(self.address, self.bytes)
    }

    fn read(self, mem: &Mem) -> Option<u32> {
        let ram = self.ram(mem)?;
        let mut word = [0; 4];
        word[4 - self.bytes..].copy_from_slice(ram);
        Some(u32::from_be_bytes(word))
    }
}

struct Accesses {
    result: u32,
    loads: Vec<Field>,
    stores: Vec<(Field, u32)>,
}

impl Accesses {
    fn validate_stores(
        &self,
        mem: &Mem,
        code: &[u8],
        return_code: &[u8],
        read_modify_write: bool,
    ) -> Option<()> {
        for &(destination, _) in &self.stores {
            let bytes = destination.ram(mem)?;
            if overlaps(bytes, code)
                || overlaps(bytes, return_code)
                || !mem.is_untracked_ram_range(destination.address, destination.bytes)
            {
                return None;
            }
            for &source in &self.loads {
                let same_field = read_modify_write && source == destination;
                if !same_field && overlaps(source.ram(mem)?, bytes) {
                    return None;
                }
            }
        }
        Some(())
    }

    fn publish(self, mem: &mut Mem) {
        // Preserve the order of overlapping output stores.
        for (field, value) in self.stores {
            let dst = mem
                .ram_mut(field.address, field.bytes)
                .expect("verified texture-object store");
            dst.copy_from_slice(&value.to_be_bytes()[4 - field.bytes..]);
        }
    }
}

impl TextureObject {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::InitTlut => 36,
            Self::InitTlutRegion => 28,
            Self::InitTexCacheRegion => 164,
            Self::SetTexRegionCallback
            | Self::SetTlutRegionCallback
            | Self::SetWrap
            | Self::GetWidth
            | Self::GetHeight => 16,
            Self::SetFilter => 36,
            Self::SetLod => 256,
            Self::GetLodAll => 216,
            Self::GetAll => 80,
            Self::GetWrapS | Self::GetWrapT | Self::GetMipmap => 8,
            _ => 4,
        }
    }

    fn accesses(self, cpu: &Cpu, mem: &Mem) -> Option<Accesses> {
        let [object, r4, r5, r6, r7, r8, r9, r10]: [u32; 8] = cpu.gpr[3..11].try_into().ok()?;
        let offset = |offset| object.checked_add(offset);
        let mut loads = Vec::new();
        let mut stores = Vec::new();
        let mut load = |address, bytes| {
            let field = Field { address, bytes };
            let value = field.read(mem)?;
            loads.push(field);
            Some(value)
        };
        let mut store = |address, bytes, value| stores.push((Field { address, bytes }, value));
        let result = match self {
            Self::InitTlut => {
                store(offset(8)?, 2, r6 & 0xffff);
                store(object, 4, (r5 & 3) << 10);
                store(offset(4)?, 4, 0x6400_0000 | ((r4 >> 5) & 0x00ff_ffff));
                object
            }
            Self::InitTlutRegion => {
                let base = (r4.wrapping_sub(0x8_0000) >> 9) & 0x3ff;
                store(object, 4, 0x6500_0000 | ((r5 & 0x7ff) << 10) | base);
                object
            }
            Self::InitTexCacheRegion => {
                let cache_bits = |address: u32, size: u32| {
                    ((address >> 5) & 0x7fff) | (size << 15) | (size << 18)
                };
                let size = |value| if value < 3 { value + 3 } else { value };
                let even = size(r6) & 7;
                let odd = if r8 == 3 { 0 } else { size(r8) & 7 };
                store(object, 4, cache_bits(r5, even));
                store(offset(12)?, 1, r4 & 255);
                store(offset(13)?, 1, 1);
                store(offset(4)?, 4, cache_bits(r7, odd));
                object
            }
            Self::SetTexRegionCallback | Self::SetTlutRegionCallback => {
                let state = load(state_slot(cpu.gpr[2])?, 4)?;
                let slot = state.checked_add(if self == Self::SetTexRegionCallback {
                    0x518
                } else {
                    0x51c
                })?;
                let previous = load(slot, 4)?;
                store(slot, 4, object);
                previous
            }
            Self::SetWrap => {
                let old = load(object, 4)?;
                store(object, 4, (old & !15) | (r4 & 3) | ((r5 & 3) << 2));
                object
            }
            Self::SetTlut | Self::SetUserData => {
                let offset = if self == Self::SetTlut { 24 } else { 16 };
                store(object.checked_add(offset)?, 4, r4);
                object
            }
            Self::SetFilter => {
                if r4 >= 8 {
                    return None;
                }
                let old = load(object, 4)?;
                let filter = load(cpu.gpr[13].checked_sub(0x6088)?.checked_add(r4)?, 1)?;
                let mag = (r5.wrapping_sub(1).leading_zeros() >> 1) & 16;
                store(object, 4, (old & !16) | mag);
                store(object, 4, (old & !240) | mag | ((filter & 7) << 5));
                object
            }
            Self::GetAll => {
                let mode = load(object, 4)?;
                let size = load(offset(8)?, 4)?;
                let image = load(offset(12)?, 4)?;
                let format = load(offset(20)?, 4)?;
                let flags = load(offset(31)?, 1)?;
                store(r4, 4, (image & 0x00ff_ffff) << 5);
                store(r5, 2, (size & 1023) + 1);
                store(r6, 2, ((size >> 10) & 1023) + 1);
                store(r7, 4, format);
                store(r8, 4, mode & 3);
                store(r9, 4, (mode >> 2) & 3);
                store(r10, 1, flags & 1);
                object
            }
            Self::GetWidth => (load(offset(8)?, 4)? & 1023) + 1,
            Self::GetHeight => ((load(offset(8)?, 4)? >> 10) & 1023) + 1,
            Self::GetWrapS => load(object, 4)? & 3,
            Self::GetWrapT => (load(object, 4)? >> 2) & 3,
            Self::GetUserData => load(offset(16)?, 4)?,
            Self::GetFormat => load(offset(20)?, 4)?,
            Self::GetTlut => load(offset(24)?, 4)?,
            Self::GetMipmap => load(offset(31)?, 1)? & 1,
            Self::SetLod | Self::GetLodAll => return None,
        };
        Some(Accesses {
            result,
            loads,
            stores,
        })
    }

    pub(super) fn run(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let cycles = u64::from(self.return_offset() / 4 + 1);
        if end.saturating_sub(cpu.cycles) <= cycles {
            return AccountedLeaf::Poll;
        }
        let next = match self {
            Self::SetLod => set_lod_accesses(cpu, mem)
                .and_then(|plan| verify_lod(pc, cpu, mem, self.return_offset(), plan, true)),
            Self::GetLodAll => get_lod_accesses(cpu, mem)
                .and_then(|plan| verify_lod(pc, cpu, mem, self.return_offset(), plan, false)),
            _ => self.verify_and_publish(pc, cpu, mem),
        };
        let Some(next) = next else {
            return AccountedLeaf::Unsupported;
        };
        let retired = next.cycles - cpu.cycles;
        *cpu = next;
        AccountedLeaf::Retired(retired)
    }

    fn verify_and_publish(self, pc: u32, cpu: &Cpu, mem: &mut Mem) -> Option<Cpu> {
        if cpu.pc != pc {
            return None;
        }
        let terminal = pc.checked_add(self.return_offset())?;
        let code = mem.ram(pc, self.return_offset() as usize + 4)?;
        let return_code = mem.ram(cpu.lr & !3, 4)?;
        let plan = self.accesses(cpu, mem)?;
        plan.validate_stores(
            mem,
            code,
            return_code,
            matches!(
                self,
                Self::SetWrap
                    | Self::SetFilter
                    | Self::SetTexRegionCallback
                    | Self::SetTlutRegionCallback
            ),
        )?;
        let mut next = cpu.clone();
        let mut reads = 0u8;
        let mut stores = 0;
        while next.pc != terminal {
            if !(pc..terminal).contains(&next.pc) {
                return None;
            }
            let instruction = read_word(mem, next.pc)?;
            let opcode = instruction >> 26;
            let rt = ((instruction >> 21) & 31) as usize;
            let ra = ((instruction >> 16) & 31) as usize;
            let base = if ra == 0 { 0 } else { next.gpr[ra] };
            let displacement = instruction as i16 as i32 as u32;
            match opcode {
                32 | 34 | 31 if opcode != 31 || instruction & 0x7ff == 87 << 1 => {
                    let offset = if opcode == 31 {
                        next.gpr[((instruction >> 11) & 31) as usize]
                    } else {
                        displacement
                    };
                    let field = Field {
                        address: base.wrapping_add(offset),
                        bytes: if opcode == 32 { 4 } else { 1 },
                    };
                    let index = plan.loads.iter().position(|&load| load == field)?;
                    let bit = 1 << index;
                    if reads & bit != 0 || plan.stores[..stores].iter().any(|&(s, _)| s == field) {
                        return None;
                    }
                    reads |= bit;
                }
                36 | 38 | 44 => {
                    let (field, value) = *plan.stores.get(stores)?;
                    let bytes = match opcode {
                        36 => 4,
                        44 => 2,
                        _ => 1,
                    };
                    let mask = u32::MAX >> (8 * (4 - bytes));
                    if field.address != base.wrapping_add(displacement)
                        || field.bytes != bytes
                        || next.gpr[rt] & mask != value
                    {
                        return None;
                    }
                    stores += 1;
                    next.cycles += 1;
                    next.pc += 4;
                    continue;
                }
                10 | 11 if self == Self::InitTexCacheRegion => {}
                14 | 15 | 20 | 21 | 24 | 25 | 28 => {}
                16 | 18
                    if self == Self::InitTexCacheRegion
                        && forward_branch(instruction, next.pc, terminal) => {}
                31 if matches!((instruction >> 1) & 1023, 26 | 28 | 444) => {}
                _ => return None,
            }
            next.step(mem).ok()?;
        }
        if reads != ((1 << plan.loads.len()) - 1)
            || stores != plan.stores.len()
            || next.pc != terminal
            || read_word(mem, terminal)? != BLR
            || next.gpr[3] != plan.result
            || next.gpr[1..3] != cpu.gpr[1..3]
            || next.gpr[13..] != cpu.gpr[13..]
        {
            return None;
        }
        next.step(mem).ok()?;
        plan.publish(mem);
        Some(next)
    }
}

const LOD_CONSTANT_OFFSETS: [i32; 7] = [
    -0x4e88, -0x4e78, -0x4e74, -0x4e70, -0x4e6c, -0x4e68, -0x4e64,
];
const MAX_LOD_FRAME: usize = 128;

fn lod_words(
    cpu: &Cpu,
    [mode, lod]: [u32; 2],
    filter: u32,
    constants: [f64; 7],
) -> Option<[u32; 3]> {
    let [min, max, bias] = std::array::from_fn(|i| cpu.fpr[i + 1][0]);
    if ![min, max, bias]
        .into_iter()
        .chain(constants)
        .all(f64::is_finite)
    {
        return None;
    }
    let [lod_scale, bias_min, bias_limit, bias_max, bias_scale, lod_min, lod_max] = constants;
    let bias = if bias < bias_min {
        bias_min
    } else if bias >= bias_max {
        bias_limit
    } else {
        bias
    };
    let clamp = |value: f64| {
        if value < lod_min {
            lod_min
        } else if value > lod_max {
            lod_max
        } else {
            value
        }
    };
    let pack = |scale, value| (fp::to_int_bits(fp::round_single(scale * value), 1) as u32) & 255;
    let bias = pack(bias_scale, bias) << 9;
    let mag = u32::from(cpu.gpr[5] == 1) << 4;
    let first = (mode & 0xfffe_01ef) | mag | bias;
    let final_mode = (mode & 0xffc0_000f)
        | mag
        | bias
        | ((filter & 7) << 5)
        | (u32::from(cpu.gpr[7] == 0) << 8)
        | ((cpu.gpr[8] & 3) << 19)
        | ((cpu.gpr[6] & 1) << 21);
    let final_lod =
        (lod & 0xffff_0000) | (pack(lod_scale, clamp(max)) << 8) | pack(lod_scale, clamp(min));
    Some([first, final_mode, final_lod])
}

fn set_lod_accesses(cpu: &Cpu, mem: &Mem) -> Option<Accesses> {
    if cpu.gpr[4] >= 8 {
        return None;
    }
    let object = cpu.gpr[3];
    let mode = Field::word(object);
    let lod = Field::word(object.checked_add(4)?);
    let object_bytes = mem.ram(object, 8)?;
    let constants = LOD_CONSTANT_OFFSETS.map(|disp| cpu.gpr[2].wrapping_add_signed(disp));
    let mut values = [0.0; LOD_CONSTANT_OFFSETS.len()];
    for (value, address) in values.iter_mut().zip(constants) {
        let bytes = Field::word(address).ram(mem)?;
        // SDA2 loads use live RAM. Only the object's own word loads
        // may observe staged writes in the verifier.
        if overlaps(bytes, object_bytes) {
            return None;
        }
        *value = f64::from_bits(fp::single_to_double(u32::from_be_bytes(
            bytes.try_into().ok()?,
        )));
    }
    let selector = Field {
        address: cpu.gpr[13].checked_sub(0x6088)?.checked_add(cpu.gpr[4])?,
        bytes: 1,
    };
    let [first, final_mode, final_lod] = lod_words(
        cpu,
        [mode.read(mem)?, lod.read(mem)?],
        selector.read(mem)?,
        values,
    )?;
    let mut loads = vec![mode, lod, selector];
    loads.extend(constants.map(Field::word));
    Some(Accesses {
        result: object,
        loads,
        stores: vec![(mode, first), (mode, final_mode), (lod, final_lod)],
    })
}

fn get_lod_accesses(cpu: &Cpu, mem: &Mem) -> Option<Accesses> {
    let [object, r4, r5, r6, r7, r8, r9, r10]: [u32; 8] = cpu.gpr[3..11].try_into().ok()?;
    let mode = Field::word(object);
    let lod = Field::word(object.checked_add(4)?);
    let ninth_argument = Field::word(cpu.gpr[1].checked_add(8)?);
    let unsigned_conversion = Field {
        address: cpu.gpr[2].wrapping_add_signed(-0x4e80),
        bytes: 8,
    };
    let signed_conversion = Field {
        address: cpu.gpr[2].wrapping_add_signed(-0x4e58),
        bytes: 8,
    };
    if unsigned_conversion.ram(mem)? != 0x4330_0000_0000_0000u64.to_be_bytes()
        || signed_conversion.ram(mem)? != 0x4330_0000_8000_0000u64.to_be_bytes()
    {
        return None;
    }
    let mode_word = mode.read(mem)?;
    let lod_word = lod.read(mem)?;
    let selector = Field {
        address: cpu.gpr[13]
            .checked_sub(0x6080)?
            .checked_add((mode_word >> 5) & 7)?,
        bytes: 1,
    };
    let lod_scale = Field::word(cpu.gpr[2].wrapping_add_signed(-0x4e60));
    let bias_scale = Field::word(cpu.gpr[2].wrapping_add_signed(-0x4e5c));
    let lod_factor = f64::from_bits(fp::single_to_double(lod_scale.read(mem)?));
    let bias_factor = f64::from_bits(fp::single_to_double(bias_scale.read(mem)?));
    if !lod_factor.is_finite() || !bias_factor.is_finite() {
        return None;
    }
    let quantized = |value, scale| fp::double_to_single(fp::round_single(value * scale).to_bits());
    let bias = f64::from((mode_word >> 9) as i8);
    let stores = vec![
        (Field::word(r4), selector.read(mem)?),
        (Field::word(r5), (mode_word >> 4) & 1),
        (
            Field::word(r6),
            quantized(f64::from(lod_word & 255), lod_factor),
        ),
        (
            Field::word(r7),
            quantized(f64::from((lod_word >> 8) & 255), lod_factor),
        ),
        (Field::word(r8), quantized(bias, bias_factor)),
        (
            Field {
                address: r9,
                bytes: 1,
            },
            (mode_word >> 21) & 1,
        ),
        (
            Field {
                address: r10,
                bytes: 1,
            },
            u32::from(mode_word & (1 << 8) == 0),
        ),
        (
            Field::word(ninth_argument.read(mem)?),
            (mode_word >> 19) & 3,
        ),
    ];
    Some(Accesses {
        result: object,
        loads: vec![
            mode,
            lod,
            ninth_argument,
            unsigned_conversion,
            signed_conversion,
            lod_scale,
            bias_scale,
            selector,
        ],
        stores,
    })
}

/// The SDK converts between integers and floats through its own stack frame.
/// Verify the path against staged scratch and output stores.
fn verify_lod(
    pc: u32,
    cpu: &Cpu,
    mem: &mut Mem,
    return_offset: u32,
    plan: Accesses,
    read_modify_write: bool,
) -> Option<Cpu> {
    if cpu.pc != pc || cpu.msr & MSR_FP == 0 {
        return None;
    }
    let terminal = pc.checked_add(return_offset)?;
    let code = mem.ram(pc, return_offset as usize + 4)?;
    let return_code = mem.ram(cpu.lr & !3, 4)?;
    plan.validate_stores(mem, code, return_code, read_modify_write)?;

    let frame_instruction = code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .find(|&word| word >> 16 == 0x9421)?; // stwu r1,offset(r1)
    let frame_bytes = usize::try_from(-i32::from(frame_instruction as i16)).ok()?;
    let frame_base = cpu.gpr[1].checked_sub(frame_bytes as u32)?;
    if !(16..=MAX_LOD_FRAME).contains(&frame_bytes)
        || (cpu.gpr[1] | frame_bytes as u32) & 7 != 0
        || !mem.is_untracked_ram_range(frame_base, frame_bytes)
    {
        return None;
    }
    let original_frame = mem.ram(frame_base, frame_bytes)?;
    if overlaps(original_frame, code) || overlaps(original_frame, return_code) {
        return None;
    }
    for &field in plan
        .loads
        .iter()
        .chain(plan.stores.iter().map(|(field, _)| field))
    {
        if overlaps(original_frame, field.ram(mem)?) {
            return None;
        }
    }
    let mut frame = [0; MAX_LOD_FRAME];
    let frame = &mut frame[..frame_bytes];
    frame.copy_from_slice(original_frame);

    let mut next = cpu.clone();
    let mut opened = false;
    let mut read_selector = false;
    let mut stores = 0;
    while next.pc != terminal {
        if !(pc..terminal).contains(&next.pc) {
            return None;
        }
        let instruction = read_word(mem, next.pc)?;
        let opcode = instruction >> 26;
        let rt = ((instruction >> 21) & 31) as usize;
        let ra = ((instruction >> 16) & 31) as usize;
        let rb = ((instruction >> 11) & 31) as usize;
        let base = if ra == 0 { 0 } else { next.gpr[ra] };
        let address = base.wrapping_add_signed(i32::from(instruction as i16));
        match opcode {
            37 if instruction == frame_instruction && !opened && next.gpr[1] == cpu.gpr[1] => {
                frame[..4].copy_from_slice(&cpu.gpr[1].to_be_bytes());
                next.gpr[1] = frame_base;
                opened = true;
            }
            54 if opened && ra == 1 && next.gpr[1] == frame_base && address & 7 == 0 => {
                let offset = address.checked_sub(frame_base)? as usize;
                frame
                    .get_mut(offset..offset + 8)?
                    .copy_from_slice(&next.fpr[rt][0].to_bits().to_be_bytes());
            }
            36 if opened && ra == 1 && next.gpr[1] == frame_base && address & 3 == 0 => {
                let offset = address.checked_sub(frame_base)? as usize;
                frame
                    .get_mut(offset..offset + 4)?
                    .copy_from_slice(&next.gpr[rt].to_be_bytes());
            }
            32 | 48 | 50 => {
                let bytes = if opcode == 50 { 8 } else { 4 };
                let field = Field { address, bytes };
                if plan.loads.contains(&field) {
                    let staged = plan.stores[..stores]
                        .iter()
                        .rfind(|(destination, _)| *destination == field);
                    if let (32, Some((_, value))) = (opcode, staged) {
                        next.gpr[rt] = *value;
                    } else {
                        next.step(mem).ok()?;
                        continue;
                    }
                } else if opened
                    && ra == 1
                    && next.gpr[1] == frame_base
                    && address as usize & (bytes - 1) == 0
                {
                    let offset = address.checked_sub(frame_base)? as usize;
                    let data = frame.get(offset..offset + bytes)?;
                    match opcode {
                        32 => next.gpr[rt] = u32::from_be_bytes(data.try_into().ok()?),
                        50 => {
                            next.fpr[rt][0] =
                                f64::from_bits(u64::from_be_bytes(data.try_into().ok()?))
                        }
                        _ => return None,
                    }
                } else {
                    return None;
                }
            }
            36 | 38 | 52 => {
                let (field, expected) = *plan.stores.get(stores)?;
                let (bytes, value) = match opcode {
                    36 => (4, next.gpr[rt]),
                    38 => (1, next.gpr[rt] & 255),
                    _ => (4, fp::double_to_single(next.fpr[rt][0].to_bits())),
                };
                if address != field.address || bytes != field.bytes || value != expected {
                    return None;
                }
                stores += 1;
            }
            31 if instruction & 0x7ff == 87 << 1 => {
                let selected = Field {
                    address: base.wrapping_add(next.gpr[rb]),
                    bytes: 1,
                };
                if !plan.loads.contains(&selected) {
                    return None;
                }
                next.step(mem).ok()?;
                read_selector = true;
                continue;
            }
            14 | 15 | 20 | 21 | 24 | 27 | 28 => {
                next.step(mem).ok()?;
                continue;
            }
            16 | 18 if forward_branch(instruction, next.pc, terminal) => {
                next.step(mem).ok()?;
                continue;
            }
            31 if matches!((instruction >> 1) & 1023, 26 | 28 | 444 | 954) => {
                next.step(mem).ok()?;
                continue;
            }
            59 if matches!((instruction >> 1) & 31, 20 | 25) => {
                next.step(mem).ok()?;
                continue;
            }
            63 if matches!((instruction >> 1) & 1023, 0 | 12 | 15 | 20 | 32 | 40 | 72) => {
                next.step(mem).ok()?;
                continue;
            }
            _ => return None,
        }
        next.cycles += 1;
        next.pc += 4;
    }

    if !opened
        || !read_selector
        || stores != plan.stores.len()
        || next.gpr[1..3] != cpu.gpr[1..3]
        || next.gpr[3] != plan.result
        || next.gpr[13..] != cpu.gpr[13..]
        || read_word(mem, terminal)? != BLR
    {
        return None;
    }
    next.step(mem).ok()?;
    mem.ram_mut(frame_base, frame_bytes)
        .expect("verified LOD stack frame")
        .copy_from_slice(frame);
    plan.publish(mem);
    Some(next)
}
