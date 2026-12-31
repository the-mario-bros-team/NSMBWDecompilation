//! USB request records are snapshots of live register arguments. The
//! descriptor, cache operations and asynchronous call occupy distinct blocks.
use super::{call, compare, heap, trace, word, Callback, Cpu, Mem, COMPLETE, FLUSH};

const ALLOCATE: u32 = 0x8022_60b0;
const IOCTLV_ASYNC: u32 = 0x8022_58b0;

pub(super) fn prepare<const CACHE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..9, 26);
    c.gpr[3] = c.gpr[6];
    c.gpr[4] = c.gpr[5];
    call(c, CACHE, 36)
}

pub(super) fn short_length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[28];
    compare(c, len.cmp(&65535));
    Some(c.pc + if len > 65535 { 48 } else { 8 })
}

pub(super) fn request<const KIND: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(26..30, 3);
    c.gpr[7] = KIND;
    c.gpr[8] = c.gpr[30];
    c.gpr[9] = c.gpr[31];
    c.gpr[10] = 1;
    call(c, 0x801e_f390, 36)
}

pub(super) fn prepare_control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let arg = word(m, c.gpr[1].wrapping_add(0x48))?;
    c.gpr.copy_within(3..11, 23);
    c.gpr[31] = arg;
    c.gpr[3] = c.gpr[9];
    c.gpr[4] = c.gpr[8];
    call(c, FLUSH, 48)
}

pub(super) fn request_control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let args = c.gpr[1].wrapping_add(8);
    m.ram(args, 8)?;
    m.write_u32(args, c.gpr[31]).unwrap();
    m.write_u32(args + 4, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr.copy_within(23..31, 3);
    call(c, 0x801e_f8b0, 48)
}

pub(super) fn block_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = heap(c, m)?;
    c.gpr.copy_within(3..9, 20);
    c.gpr[26] = c.gpr[10];
    c.gpr[30] = c.gpr[9];
    c.gpr[31] = super::MESSAGES;
    c.gpr[3] = id;
    c.gpr[4] = 96;
    c.gpr[5] = 32;
    call(c, ALLOCATE, 56)
}

pub(super) fn control_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let arg = word(m, c.gpr[1].wrapping_add(0x58))?;
    let asynchronous = m.ram(c.gpr[1].wrapping_add(0x5f), 1)?[0];
    c.gpr[14] = asynchronous.into();
    c.gpr.copy_within(3..11, 15);
    c.gpr[23] = arg;
    c.gpr[31] = super::MESSAGES;
    super::zero::<9, 0x801e_f8fc, 0x801e_f904>(c, m)
}

pub(super) fn aligned(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[9] & 31;
    super::zero::<0, 0x801e_f920, 0x801e_f90c>(c, m)
}

// Each vector keeps its destination and transfer width together. The
// length of the final data buffer stays 32 bits even for a short setup.
#[derive(Clone, Copy)]
struct Vector {
    address: u32,
    length: u32,
}

impl Vector {
    fn new(address: u32, length: u32) -> Self {
        Self { address, length }
    }
}

struct Request<const N: usize> {
    table: u32,
    fields: [Vector; N],
    payload: Vector,
}

impl<const N: usize> Request<N> {
    fn validate(&self, m: &Mem) -> Option<()> {
        m.ram(self.table, (N + 1) * 8)?;
        for v in self.fields {
            m.ram(v.address, v.length as usize)?;
        }
        Some(())
    }

    // Validate all writes before calling this. Separate word stores preserve
    // watched-page notifications when a field overlaps the table.
    fn publish(&self, m: &mut Mem) {
        for (i, v) in self.fields.iter().chain([&self.payload]).enumerate() {
            let slot = self.table + i as u32 * 8;
            m.write_u32(slot, v.address).unwrap();
            m.write_u32(slot + 4, v.length).unwrap();
        }
    }
}

impl Request<2> {
    fn block(c: &Cpu) -> Self {
        Self {
            table: c.gpr[29],
            fields: [Vector::new(c.gpr[28], 1), Vector::new(c.gpr[27], 2)],
            payload: Vector::new(c.gpr[23], c.gpr[22]),
        }
    }
}

impl Request<6> {
    fn control(c: &Cpu) -> Self {
        Self {
            table: c.gpr[30],
            fields: [
                Vector::new(c.gpr[29], 1),
                Vector::new(c.gpr[28], 1),
                Vector::new(c.gpr[26], 2),
                Vector::new(c.gpr[25], 2),
                Vector::new(c.gpr[24], 2),
                Vector::new(c.gpr[27], 1),
            ],
            payload: Vector::new(c.gpr[21], c.gpr[20]),
        }
    }
}

pub(super) fn block_vectors(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let req = Request::block(c);
    req.validate(m)?;
    let [tag, len] = req.fields;
    m.write_u8(tag.address, c.gpr[21] as u8).unwrap();
    m.write_u16(len.address, req.payload.length as u16).unwrap();
    req.publish(m);
    c.gpr[0] = 2;
    c.gpr[3] = tag.address;
    c.gpr[4] = 32;
    c.gpr[5] = 1;
    call(c, FLUSH, 52)
}

pub(super) fn control_vectors(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let req = Request::control(c);
    req.validate(m)?;
    let [kind, request, value, index, length, unused] = req.fields;
    m.write_u8(kind.address, c.gpr[16] as u8).unwrap();
    m.write_u8(request.address, c.gpr[17] as u8).unwrap();
    // The setup packet is little endian, while the vector table is big endian.
    for (field, data) in [
        (value, c.gpr[18]),
        (index, c.gpr[19]),
        (length, req.payload.length),
    ] {
        m.write_u16(field.address, (data as u16).swap_bytes())
            .unwrap();
    }
    m.write_u8(unused.address, 0).unwrap();
    req.publish(m);
    c.gpr[0] = 2;
    c.gpr[3] = kind.address;
    c.gpr[4] = 32;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    call(c, FLUSH, 104)
}

pub(super) fn flush<const R: usize, const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    c.gpr[4] = SIZE;
    call(c, FLUSH, 12)
}

pub(super) fn bind<const CONTROL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (record, target, argument, offset) = if CONTROL {
        (c.gpr[14], c.gpr[22], c.gpr[23], 0x4f0)
    } else {
        (c.gpr[26], c.gpr[25], c.gpr[30], 0x3f8)
    };
    let callback = Callback { target, argument };
    callback.publish(m, record)?;
    c.gpr[3] = c.gpr[31].wrapping_add(offset);
    c.gpr[4] = target;
    c.gpr[5] = argument;
    trace(c, 24)
}

// Only the completion record is written here. Neither the payload nor
// the buffers are dereferenced again when the asynchronous call starts.
fn submit<const N: usize>(
    c: &mut Cpu,
    m: &mut Mem,
    req: Request<N>,
    record: u32,
    fd: u32,
    kind: u32,
    bytes: u32,
) -> Option<u32> {
    m.ram(record, 0x46)?;
    let count = N as u32 + 1;
    m.write_u32(record + 0x34, count).unwrap();
    for (i, ptr) in req
        .fields
        .iter()
        .map(|v| v.address)
        .chain([req.table])
        .enumerate()
    {
        m.write_u32(record + 0x14 + 4 * i as u32, ptr).unwrap();
    }
    m.write_u32(record + 0x40, req.payload.address).unwrap();
    m.write_u16(record + 0x44, req.payload.length as u16)
        .unwrap();
    c.gpr[0] = count;
    c.gpr[3..10].copy_from_slice(&[fd, kind, N as u32, 1, req.table, COMPLETE, record]);
    call(c, IOCTLV_ASYNC, bytes)
}

pub(super) fn submit_block(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    submit(c, m, Request::block(c), c.gpr[26], c.gpr[20], c.gpr[24], 64)
}

pub(super) fn submit_control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    submit(c, m, Request::control(c), c.gpr[14], c.gpr[15], 0, 80)
}

pub(super) fn submitted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    compare(c, result.cmp(&0));
    Some(if result < 0 { 0x801e_f5e0 } else { 0x801e_f6cc })
}

pub(super) fn control_result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[15] as i32;
    compare(c, result.cmp(&0));
    Some(if result < 0 { 0x801e_fc98 } else { 0x801e_fe38 })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vectors_are_owned_after_input_registers_change() {
        let mut c = Cpu::new();
        c.gpr = std::array::from_fn(|i| 0x9000_0000 + i as u32);
        let ctrl = Request::control(&c);
        let block = Request::block(&c);
        c.gpr.fill(0);
        assert_eq!(
            ctrl.fields.map(|v| v.address & 255),
            [29, 28, 26, 25, 24, 27]
        );
        assert_eq!(ctrl.fields.map(|v| v.length), [1, 1, 2, 2, 2, 1]);
        assert_eq!(
            (ctrl.table, ctrl.payload.length),
            (0x9000_001e, 0x9000_0014)
        );
        assert_eq!(block.fields.map(|v| v.address & 255), [28, 27]);
        assert_eq!(block.fields.map(|v| v.length), [1, 2]);
        assert_eq!(
            (block.table, block.payload.address),
            (0x9000_001d, 0x9000_0017)
        );
    }
}
