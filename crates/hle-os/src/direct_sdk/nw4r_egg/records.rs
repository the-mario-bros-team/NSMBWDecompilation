//! Owned snapshots at the guest ABI boundary.
use super::{call, word, Cpu, Edits, Mem};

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
        self.invoke_at(c, 20)
    }

    pub(super) fn invoke_at(self, c: &mut Cpu, length: u32) -> Option<u32> {
        c.gpr[3] = self.receiver;
        c.gpr[12] = self.method;
        c.ctr = self.method;
        call(c, self.method & !3, c.pc + length)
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
