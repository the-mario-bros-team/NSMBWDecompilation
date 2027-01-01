//! Owned snapshots at the guest ABI boundary.
use super::{call, word, Cpu, Mem};

pub(super) struct Dispatch {
    receiver: u32,
    method: u32,
}

impl Dispatch {
    pub(super) fn read(m: &Mem, receiver: u32, slot: u32) -> Option<Self> {
        let table = word(m, receiver)?;
        let method = word(m, table.wrapping_add(slot))?;
        Some(Self { receiver, method })
    }

    pub(super) fn invoke(self, c: &mut Cpu) -> Option<u32> {
        c.gpr[3] = self.receiver;
        c.gpr[12] = self.method;
        c.ctr = self.method;
        call(c, self.method & !3, c.pc + 20)
    }
}

// A record may have overlapping fields, even via two RAM mirrors.
// Retain the original scalar width and order for code-page and watch
// notifications. Dropping the edits on an inaccessible field is a no-op.
#[derive(Clone, Copy, Default)]
struct Field {
    address: u32,
    offset: Option<usize>,
    width: usize,
    value: u64,
}

pub(super) struct Edits<const N: usize> {
    fields: [Field; N],
    used: usize,
}

impl<const N: usize> Edits<N> {
    pub(super) fn new() -> Self {
        Self {
            fields: [Field::default(); N],
            used: 0,
        }
    }

    pub(super) fn stage(
        &mut self,
        m: &Mem,
        address: u32,
        width: usize,
        value: impl Into<u64>,
    ) -> Option<()> {
        let offset = Some(m.view().offset(address, width)?);
        self.fields[self.used] = Field {
            address,
            offset,
            width,
            value: value.into(),
        };
        self.used += 1;
        Some(())
    }

    // Only vertex emitters can enqueue port writes. Delay them until
    // all source fields are readable, just like writes to a RAM display list.
    pub(super) fn vertex(&mut self, m: &Mem, address: u32, width: usize, value: u32) -> Option<()> {
        if address != 0xcc00_8000 {
            return self.stage(m, address, width, value);
        }
        self.fields[self.used] = Field {
            address,
            offset: None,
            width,
            value: value.into(),
        };
        self.used += 1;
        Some(())
    }

    pub(super) fn read<const W: usize>(&self, m: &Mem, address: u32) -> Option<[u8; W]> {
        let mut bytes: [u8; W] = m.ram(address, W)?.try_into().ok()?;
        let offset = m.view().offset(address, W)?;
        for field in &self.fields[..self.used] {
            let Some(base) = field.offset else { continue };
            let start = offset.max(base);
            let end = (offset + W).min(base + field.width);
            if start < end {
                let i = 8 - field.width + (start - base);
                bytes[start - offset..end - offset]
                    .copy_from_slice(&field.value.to_be_bytes()[i..i + (end - start)]);
            }
        }
        Some(bytes)
    }

    pub(super) fn commit(self, m: &mut Mem) {
        for field in &self.fields[..self.used] {
            let addr = field.address;
            match field.width {
                1 => m.write_u8(addr, field.value as u8),
                2 => m.write_u16(addr, field.value as u16),
                4 => m.write_u32(addr, field.value as u32),
                8 => m.write_u64(addr, field.value),
                _ => unreachable!(),
            }
            .expect("preflighted field");
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Vertex {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) z: f64,
}
impl Vertex {
    pub(super) fn read(m: &Mem, addr: u32) -> Option<Self> {
        let read = |offset| word(m, addr.wrapping_add(offset)).map(super::single);
        Some(Self {
            x: read(0)?,
            y: read(4)?,
            z: read(8)?,
        })
    }
    pub(super) fn emit(self, m: &mut Mem) {
        for v in [self.x, self.y, self.z] {
            super::super::gx_transform::emit(m, 0xcc00_8000, v);
        }
    }
}

pub(super) struct MixLevel {
    pub(super) volume: u16,
    pub(super) delta: i16,
}
impl MixLevel {
    pub(super) fn stage<const N: usize>(
        self,
        fields: &mut Edits<N>,
        m: &Mem,
        addr: u32,
    ) -> Option<()> {
        fields.stage(m, addr, 2, self.volume)?;
        fields.stage(m, addr.wrapping_add(2), 2, self.delta as u16)
    }
}

// The stack stores the full scalar and a packed pair. The full scalar
// supersedes the first packed lane on restore, even if the two disagree.
pub(super) struct SavedFloat(pub(super) [f64; 2]);
impl SavedFloat {
    pub(super) fn stage<const N: usize>(
        self,
        fields: &mut Edits<N>,
        m: &Mem,
        addr: u32,
    ) -> Option<()> {
        fields.stage(m, addr, 8, self.0[0].to_bits())?;
        for (i, v) in self.0.into_iter().enumerate() {
            fields.stage(
                m,
                addr.wrapping_add(8 + i as u32 * 4),
                4,
                guest_cpu::fp::double_to_single(v.to_bits()),
            )?;
        }
        Some(())
    }
    pub(super) fn read<const N: usize>(fields: &Edits<N>, m: &Mem, addr: u32) -> Option<Self> {
        let packed = addr.wrapping_add(8);
        m.ram(packed, 4)?;
        let second = u32::from_be_bytes(fields.read(m, packed.wrapping_add(4))?);
        let first = f64::from_be_bytes(fields.read(m, addr)?);
        Some(Self([first, super::single(second)]))
    }
}
