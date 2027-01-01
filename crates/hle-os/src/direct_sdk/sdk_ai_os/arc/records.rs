//! Live U8 directory of the current ARC handle. Code outside ARC may
//! replace the table or edit entries between two calls, even via a mirror.
use super::*;
use guest_cpu::direct::with_native_state;

#[derive(Clone, Copy)]
pub(super) struct Handle {
    pub base: u32,
    pub table: u32,
    count: u32,
    pub names: u32,
    size: u32,
}

#[derive(Clone, Copy)]
struct Entry {
    name_and_kind: u32,
    parent_or_offset: u32,
    end_or_length: u32,
}

impl Entry {
    fn decode(bytes: &[u8]) -> Self {
        Self {
            name_and_kind: u32::from_be_bytes(bytes[..4].try_into().unwrap()),
            parent_or_offset: u32::from_be_bytes(bytes[4..8].try_into().unwrap()),
            end_or_length: u32::from_be_bytes(bytes[8..12].try_into().unwrap()),
        }
    }
}

#[derive(Default)]
struct Directory {
    start: usize,
    entries: Vec<Entry>,
}

impl Handle {
    pub(super) fn read(m: &Mem, address: u32) -> Option<Self> {
        m.ram(address, 28)?;
        Some(Self {
            base: word(m, address)?,
            table: word(m, address + 4)?,
            count: word(m, address + 12)?,
            names: word(m, address + 16)?,
            size: word(m, address + 20)?,
        })
    }

    // Keep one bounded table per session. Partial handles and oversized
    // archives can still use the checked scalar accesses.
    pub(super) fn bind(self, m: &Mem) {
        if self.count == 0 || self.count > 16_384 || self.count * 12 > self.size {
            return;
        }
        let len = self.count as usize * 12;
        let Some(start) = m.view().offset(self.table, len) else {
            return;
        };
        let Some(bytes) = m.ram(self.table, len) else {
            return;
        };
        with_native_state(|dir: &mut Directory| {
            if dir.start != start || dir.entries.len() != self.count as usize {
                dir.start = start;
                dir.entries = bytes.chunks_exact(12).map(Entry::decode).collect();
            }
        });
    }
}

// A snapshot can change RAM without triggering a watch. Reconcile just
// the field the caller is about to consume, including a reused table.
pub(super) fn field<const OFFSET: u32>(m: &Mem, address: u32) -> Option<u32> {
    let addr = address.wrapping_add(OFFSET);
    let bytes: [u8; 4] = m.ram(addr, 4)?.try_into().ok()?;
    with_native_state(|dir: &mut Directory| {
        let index = m.view().offset(address, 12)?.checked_sub(dir.start)?;
        if index % 12 != 0 {
            return None;
        }
        let entry = dir.entries.get_mut(index / 12)?;
        let value = match OFFSET {
            0 => &mut entry.name_and_kind,
            4 => &mut entry.parent_or_offset,
            8 => &mut entry.end_or_length,
            _ => unreachable!(),
        };
        if value.to_be_bytes() != bytes {
            *value = u32::from_be_bytes(bytes);
        }
        Some(*value)
    })
    .flatten()
    .or_else(|| Some(u32::from_be_bytes(bytes)))
}
