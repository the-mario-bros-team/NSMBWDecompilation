//! L2CAP uses the same host packet as the HCI transport and HID reports.
//! The wire prefix moves with BT_HDR.offset. Each call can resume after
//! a guest edit or a checkpoint restore, including through a RAM alias.
use super::{half, header, report, report_offset, slot, Header, Mem};

#[cfg(test)]
mod tests;

unsafe extern "C" {
    fn ogws_l2cu_build_header(
        h: &mut Header,
        wire: &mut [u8; 12],
        handle: u16,
        len: u16,
        code: u8,
        id: u8,
    );
    fn ogws_l2cu_connect_rsp(out: &mut [u8; 8], local: u16, remote: u16, result: u16, status: u16);
    fn ogws_l2cu_config_header(out: &mut [u8; 6], cid: u16, reply: u8, result: u16);
    fn ogws_l2cu_option(out: &mut [u8; 4], mtu: u8, value: u16);
    fn ogws_l2c_reserve(h: &mut Header, offset: u16);
    fn ogws_l2c_frame(h: &mut Header, out: &mut [u8; 6], cid: u16);
    fn ogws_l2c_handle(wire: &[u8; 2], connection: &mut u16, kind: &mut u8) -> u16;
    fn ogws_l2c_preamble(h: &mut Header, wire: &[u8; 2]) -> u16;
    fn ogws_l2c_channel(wire: &[u8; 4], length: &mut u16, cid: &mut u16);
    fn ogws_l2c_consume(h: &mut Header, len: u16);
    fn ogws_l2c_command(wire: &[u8; 4], code: &mut u8, id: &mut u8) -> u16;
}

// Both spans have already passed RAM checks. A cached and an uncached
// pointer to the same bytes must take the ordered store path.
pub(in crate::direct_sdk) fn overlaps(m: &Mem, a: u32, n: usize, b: u32, k: usize) -> bool {
    let view = m.view();
    let x = view.offset(a, n).unwrap();
    let y = view.offset(b, k).unwrap();
    x < y + k && y < x + n
}

/// Build a signaling header with Broadcom's wire writer. The caller
/// publishes these bytes through its normal E1 scalar stores.
///
/// # Original
/// E1 l2cu_build_header writes the offset, total and twelve wire bytes.
/// # Confidence
/// Compared with the direct packet path at length and handle boundaries.
pub fn signal_header(handle: u16, len: u16, code: u8, id: u8) -> (u16, u16, [u8; 12]) {
    let mut header = Header::default();
    let mut wire = [0; 12];
    // SAFETY: the header and fixed-size output are separate host values.
    unsafe { ogws_l2cu_build_header(&mut header, &mut wire, handle, len, code, id) };
    (header.offset, header.len, wire)
}

pub(in crate::direct_sdk) fn signal(
    m: &mut Mem,
    base: u32,
    handle: u16,
    len: u16,
    code: u8,
    id: u8,
) -> Option<()> {
    m.ram(base, 20)?;
    let h = header(m, base)?;
    slot(m.view().offset(base, 8), |s| {
        s.packet.header = h;
        let (offset, total, wire) = signal_header(handle, len, code, id);
        s.packet.header.offset = offset;
        s.packet.header.len = total;
        s.packet.stream[..12].copy_from_slice(&wire);
        s.used = 12;
        m.write_u16(base + 4, s.packet.header.offset).unwrap();
        m.write_u16(base + 2, s.packet.header.len).unwrap();
        for (i, &b) in s.packet.stream[..12].iter().enumerate() {
            m.write_u8(base + 8 + i as u32, b).unwrap();
        }
    });
    Some(())
}

pub(in crate::direct_sdk) fn connection(
    local: u16,
    remote: u16,
    result: u16,
    status: u16,
) -> [u8; 8] {
    let mut bytes = [0; 8];
    // SAFETY: four little-endian fields occupy exactly eight bytes.
    unsafe { ogws_l2cu_connect_rsp(&mut bytes, local, remote, result, status) };
    bytes
}

pub(in crate::direct_sdk) fn config(cid: u16, reply: bool, result: u16) -> [u8; 6] {
    let mut bytes = [0; 6];
    // SAFETY: requests use the first four bytes and replies use all six.
    unsafe { ogws_l2cu_config_header(&mut bytes, cid, reply.into(), result) };
    bytes
}

pub(in crate::direct_sdk) fn option(mtu: bool, value: u16) -> [u8; 4] {
    let mut bytes = [0; 4];
    // SAFETY: both options have a two-byte prefix and a halfword value.
    unsafe { ogws_l2cu_option(&mut bytes, mtu.into(), value) };
    bytes
}

// Reserve locally. The caller still has to validate the handle reads
// against the projected length, offset and first outgoing byte.
pub(in crate::direct_sdk) fn reserve(length: u16, offset: u16) -> (u16, u16) {
    let mut h = Header {
        len: length,
        ..Header::default()
    };
    // SAFETY: the header is an owned local, with no payload pointer.
    unsafe { ogws_l2c_reserve(&mut h, offset) };
    (h.len, h.offset)
}

pub(in crate::direct_sdk) fn frame(length: u16, cid: u16) -> ([u8; 6], u16) {
    let mut h = Header {
        len: length,
        ..Header::default()
    };
    let mut bytes = [0; 6];
    // SAFETY: only the length and three two-byte fields are written.
    unsafe { ogws_l2c_frame(&mut h, &mut bytes, cid) };
    (bytes, h.len)
}

// Bind only the prefix the current block can observe, even for packets
// larger than the HCI command buffer. A synthetic cursor need not point
// to this buffer at all, so don't associate it with the host slot.
fn prefix<const N: usize, R>(
    m: &Mem,
    base: u32,
    at: u32,
    mut op: impl FnMut(&[u8; N]) -> R,
) -> Option<R> {
    let bytes: &[u8; N] = m.ram(at, N)?.try_into().ok()?;
    let Some(h) = header(m, base) else {
        return Some(op(bytes));
    };
    let expected = base.wrapping_add(8 + u32::from(h.offset));
    if m.view().offset(expected, N) != m.view().offset(at, N) {
        return Some(op(bytes));
    }
    Some(slot(m.view().offset(base, 8), |s| {
        if s.packet.header != h || s.used != N || &s.packet.stream[..N] != bytes {
            s.packet.header = h;
            s.packet.stream[..N].copy_from_slice(bytes);
            s.used = N;
        }
        op(s.packet.stream[..N].try_into().unwrap())
    }))
}

pub(in crate::direct_sdk) fn outgoing<const N: usize>(m: &Mem, base: u32) {
    if let Some(h) = header(m, base) {
        let at = base.wrapping_add(8 + u32::from(h.offset));
        if prefix::<N, _>(m, base, at, |_| ()).is_none() {
            report(m, base, h);
        }
    }
}

pub(in crate::direct_sdk) fn clear_layer(m: &mut Mem, base: u32) -> Option<()> {
    let field = base.wrapping_add(6);
    m.ram(field, 2)?;
    m.write_u16(field, 0).unwrap();
    if let Some(h) = header(m, base) {
        let at = base.wrapping_add(8 + u32::from(h.offset));
        slot(m.view().offset(base, 8), |s| {
            // A queue handoff changes the layer tag but can preserve the
            // frame. A recycled buffer with different bytes cannot.
            s.packet.header.layer = 0;
            if s.packet.header != h || m.ram(at, s.used) != Some(&s.packet.stream[..s.used]) {
                s.packet.header = h;
                s.used = 0;
            }
        });
    }
    Some(())
}

pub(in crate::direct_sdk) struct Acl {
    pub raw: u16,
    pub connection: u16,
    pub kind: u8,
}

pub(in crate::direct_sdk) fn inspect(m: &Mem, base: u32, at: u32) -> Option<Acl> {
    prefix(m, base, at, |bytes| {
        let (mut connection, mut kind) = (0, 0);
        // SAFETY: two wire bytes are readable and both outputs are distinct.
        let raw = unsafe { ogws_l2c_handle(bytes, &mut connection, &mut kind) };
        Acl {
            raw,
            connection,
            kind,
        }
    })
}

pub(in crate::direct_sdk) fn complete(m: &Mem, base: u32) -> Option<(i32, u16)> {
    let offset = half(m, base.wrapping_add(4))?;
    let remaining = i32::from(half(m, base.wrapping_add(2))?) - 8;
    let at = base.wrapping_add(8 + u32::from(offset));
    let length =
        prefix::<6, _>(m, base, at, |b| u16::from_le_bytes([b[4], b[5]])).or_else(|| {
            Some(u16::from_le_bytes(
                m.ram(at.wrapping_add(4), 2)?.try_into().ok()?,
            ))
        })?;
    Some((remaining, length))
}

pub(in crate::direct_sdk) fn unpack(m: &mut Mem, base: u32, at: u32) -> Option<(u16, u16, u16)> {
    let bytes = m.ram(at, 6)?;
    let mut h = header(m, base).unwrap_or_default();
    h.offset = half(m, base.wrapping_add(4))?;
    // SAFETY: the first two bytes have been checked. The caller may
    // supply a live cursor unrelated to the offset in the header.
    let total = unsafe { ogws_l2c_preamble(&mut h, bytes[..2].try_into().unwrap()) };
    m.write_u16(base.wrapping_add(4), h.offset).unwrap();
    report(m, base, h);
    // E1 observes both fields after the offset store, including aliases.
    let (length, cid) = prefix(m, base, at + 2, |wire| {
        let (mut length, mut cid) = (0, 0);
        // SAFETY: both fields fit in the checked four-byte prefix.
        unsafe { ogws_l2c_channel(wire, &mut length, &mut cid) };
        (length, cid)
    })
    .unwrap();
    Some((total, length, cid))
}

pub(in crate::direct_sdk) fn consume(m: &mut Mem, base: u32, total: u16) -> Option<u32> {
    let field = base.wrapping_add(2);
    m.ram(field, 4)?;
    let mut h = header(m, base).unwrap_or_default();
    let old = report_offset(m, base)?;
    h.offset = old;
    // SAFETY: C advances the header locally. No body access is required.
    unsafe { ogws_l2c_consume(&mut h, total) };
    report(m, base, h);
    m.write_u16(field, h.len).unwrap();
    m.write_u16(field + 2, h.offset).unwrap();
    Some(old.into())
}

pub(in crate::direct_sdk) fn command(m: &Mem, at: u32) -> Option<(u8, u8, u16)> {
    let wire = m.ram(at, 4)?.try_into().ok()?;
    let (mut code, mut id) = (0, 0);
    // SAFETY: E1 may supply an unaligned cursor. Only bytes are read.
    let len = unsafe { ogws_l2c_command(wire, &mut code, &mut id) };
    Some((code, id, len))
}
