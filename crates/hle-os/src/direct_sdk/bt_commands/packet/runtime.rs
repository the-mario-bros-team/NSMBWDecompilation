//! Scalar accesses to the packet shared with HCI, HID and L2CAP.
//! A loan identifies one physical buffer and one platform memory epoch.
//! SDK dispatch, callback stores and recycled buffers end that loan.
use super::{header, ogws_btu_opcode, with_native_state, Header, Mem, Packet, Packets, CAPACITY};

#[cfg(test)]
mod tests;

/// Build the three HCI bytes with Broadcom's command writer. The caller
/// publishes each field in E1 order, before reading any aliased parameters.
///
/// # Original
/// E1 btsnd_hcic_* writes a 16-bit total and an 8-bit parameter length.
/// # Confidence
/// Compared with the SDK command path for every parameter length.
pub fn preamble(opcode: u16, length: u16) -> (u16, u16, [u8; 3]) {
    let mut p = Packet::default();
    p.command(opcode, length, &[]);
    (
        p.header.len,
        p.header.offset,
        p.stream[..3].try_into().unwrap(),
    )
}

/// Decode two separately sampled bytes with the SDK's command reader.
///
/// # Original
/// The BTU queue reads the low byte first, then the high byte.
/// # Confidence
/// Checked for all 16-bit opcodes.
pub fn opcode(bytes: [u8; 2]) -> u16 {
    let mut p = Packet::default();
    p.stream[..2].copy_from_slice(&bytes);
    // SAFETY: both command bytes are initialized and C retains no pointer.
    unsafe { ogws_btu_opcode(&p) }
}

impl Header {
    // Some E1 views address a single byte or both offset and layer at once.
    fn bytes(self) -> [u8; 8] {
        let mut bytes = [0; 8];
        bytes[..2].copy_from_slice(&self.event.to_be_bytes());
        bytes[2..4].copy_from_slice(&self.len.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.offset.to_be_bytes());
        bytes[6..].copy_from_slice(&self.layer.to_be_bytes());
        bytes
    }
}

/// Read one field or publish a store that already succeeded in guest RAM.
/// Bytes before the current payload, beyond the native command capacity or
/// in a truncated descriptor use the caller's ordinary scalar access.
///
/// # Original
/// E1 BT_HDR occupies eight bytes. The wire bytes start at 8 + offset.
/// # Confidence
/// Tests cover aliases, overlapping views, direct calls and short buffers.
pub fn field<const N: usize>(
    m: &Mem,
    base: u32,
    offset: u32,
    epoch: u64,
    store: Option<[u8; N]>,
) -> Option<[u8; N]> {
    const { assert!(matches!(N, 1 | 2 | 4)) }
    let start = offset as usize;
    let end = start.checked_add(N)?;
    if end > 8 + u16::MAX as usize + CAPACITY || (start < 8 && end > 8) {
        return None;
    }
    let key = m.view().offset(base, end.max(8))?;
    with_native_state(|pool: &mut Packets| {
        let current = pool.1.take() == Some((key, epoch));
        let s = pool.entry(key);
        if !current || (store.is_some() && start < 8) {
            let h = header(m, base)?;
            let wire = base.wrapping_add(8 + u32::from(h.offset));
            if h != s.packet.header || m.ram(wire, s.used) != Some(&s.packet.stream[..s.used]) {
                s.used = 0;
            }
            s.packet.header = h;
        }

        let bytes = if start < 8 {
            s.packet.header.bytes()[start..end].try_into().unwrap()
        } else {
            let wire = 8 + usize::from(s.packet.header.offset);
            let first = start.checked_sub(wire)?;
            let last = first + N;
            if last > CAPACITY {
                return None;
            }
            // Keep a contiguous prefix for C even when E1 fills fields
            // out of order. Never sample the not-yet-written tail.
            if last > s.used {
                let from = base.wrapping_add((wire + s.used) as u32);
                s.packet.stream[s.used..last].copy_from_slice(m.ram(from, last - s.used)?);
                s.used = last;
            }
            let bytes = &mut s.packet.stream[first..last];
            if let Some(value) = store {
                bytes.copy_from_slice(&value);
            }
            bytes[..].try_into().unwrap()
        };
        // The platform advances the epoch once after a successful store.
        pool.1 = Some((key, epoch.wrapping_add(u64::from(store.is_some()))));
        Some(bytes)
    })?
}
