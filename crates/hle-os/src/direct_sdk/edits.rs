//! Ordered guest record writes shared by AX and NW4R/EGG.
use super::Mem;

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
