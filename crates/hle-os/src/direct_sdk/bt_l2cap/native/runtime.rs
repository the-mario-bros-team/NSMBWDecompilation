//! E1 borrows the same L2CAP records as the Broadcom handlers. A loan
//! ends on a callback, a direct SDK operation or a change of memory.
//! Imports also follow successful writes so byte and word views agree.
use super::{index, with_native_state, Host, Mem, CHANNELS, LINKS, SERVICES};
pub use super::{links::Link, Channel, Service};
pub use crate::direct_sdk::bt_commands::packet::l2cap::signal_header;
use crate::direct_sdk::btm::{half, word};

#[cfg(test)]
mod tests;

/// Fields E1 keeps beside Broadcom's link state.
#[derive(Default, Clone, Copy)]
pub struct LinkDetails {
    pub unk_0: u32,
    pub tail: u32,
    pub conn_self: u32,
    pub window_flag: u8,
    pub queue: u32,
    pub recv_pending: u16,
    pub config_cb: u32,
    pub conn_timeout: u16,
    pub priority: u8,
}

/// Queue and option data outside the C channel record.
#[derive(Default, Clone, Copy)]
pub struct ChannelDetails {
    pub previous: u32,
    pub unk_28: u32,
    pub unk_37: u8,
    pub config_a: [u32; 6],
    pub config_b: [u32; 6],
    pub pending: u32,
    pub pending_count: u16,
}

#[derive(Default)]
pub(super) struct Views {
    pub(super) links: [Option<u64>; 4],
    pub(super) channels: [Option<u64>; 10],
    pub(super) services: [Option<u64>; 8],
    link_data: [LinkDetails; 4],
    channel_data: [ChannelDetails; 10],
    gap: [u32; 10],
    gap_epoch: Option<u64>,
}

fn import_link(b: &[u8]) -> (Link, LinkDetails) {
    let link = Link {
        active: b[0],
        state: word(b, 4),
        first: word(b, 8),
        handle: half(b, 40),
        role: b[48],
        id: b[49],
        flush: half(b, 50),
        quota: half(b, 52),
        remaining: half(b, 54),
        outstanding: half(b, 56),
        limit: half(b, 58),
        low: half(b, 60),
        high: half(b, 62),
        congested: b[65],
        received: word(b, 80),
    };
    let details = LinkDetails {
        unk_0: word(b, 0),
        tail: word(b, 12),
        conn_self: word(b, 32),
        window_flag: b[64],
        queue: word(b, 68),
        recv_pending: half(b, 76),
        config_cb: word(b, 84),
        conn_timeout: half(b, 88),
        priority: b[90],
    };
    (link, details)
}

fn import_channel(b: &[u8]) -> (Channel, ChannelDetails) {
    let channel = Channel {
        active: b[0],
        state: word(b, 4),
        next: word(b, 8),
        owner: word(b, 16),
        local_cid: half(b, 20),
        remote_cid: half(b, 22),
        service: word(b, 48),
        configured: b[52],
        local_id: b[53],
        remote_id: b[54],
        mtu: half(b, 56),
        peer_mtu: half(b, 58),
        flush: half(b, 60),
    };
    let details = ChannelDetails {
        previous: word(b, 12),
        unk_28: word(b, 40),
        unk_37: b[55],
        config_a: std::array::from_fn(|i| word(b, 64 + 4 * i)),
        config_b: std::array::from_fn(|i| word(b, 88 + 4 * i)),
        pending: word(b, 112),
        pending_count: half(b, 120),
    };
    (channel, details)
}

fn callbacks(b: &[u8]) -> [u32; 10] {
    std::array::from_fn(|i| word(b, 4 * i))
}

/// Sample a link or import a successful scalar store from the E1 mirror.
///
/// # Original
/// E1 allocates four links at 0x803d4c48 with stride 92.
/// # Confidence
/// Checked against the generated views and direct link transitions.
pub fn link<T>(
    m: &Mem,
    p: u32,
    epoch: u64,
    written: bool,
    read: impl FnOnce(&Link, &LinkDetails) -> T,
) -> Option<T> {
    let i = index(m, p, LINKS, 92, 4)?;
    with_native_state(|h: &mut Host| {
        let stamp = &mut h.views.links[i];
        let l = &mut h.links[i];
        let d = &mut h.views.link_data[i];
        if written || *stamp != Some(epoch) {
            (*l, *d) = import_link(m.ram(p, 92).unwrap());
            *stamp = Some(epoch.wrapping_add(u64::from(written)));
        }
        read(l, d)
    })
}

/// Sample a channel or import a successful scalar store, including the
/// two six-word option blocks and their byte overlays.
///
/// # Original
/// Ten 124-byte records follow the link table at 0x803d4db8.
/// # Confidence
/// Checked through both virtual aliases and direct SDK calls.
pub fn channel<T>(
    m: &Mem,
    p: u32,
    epoch: u64,
    written: bool,
    read: impl FnOnce(&Channel, &ChannelDetails) -> T,
) -> Option<T> {
    let i = index(m, p, CHANNELS, 124, 10)?;
    with_native_state(|h: &mut Host| {
        let stamp = &mut h.views.channels[i];
        let c = &mut h.channels[i];
        let d = &mut h.views.channel_data[i];
        if written || *stamp != Some(epoch) {
            (*c, *d) = import_channel(m.ram(p, 124).unwrap());
            *stamp = Some(epoch.wrapping_add(u64::from(written)));
        }
        read(c, d)
    })
}

/// Sample one registration, including its ten callback handles.
///
/// # Original
/// E1 scans eight 44-byte registrations starting at 0x803d5290.
/// # Confidence
/// Checked against direct registration and overlapping callback copies.
pub fn service<T>(
    m: &Mem,
    p: u32,
    epoch: u64,
    written: bool,
    read: impl FnOnce(&Service) -> T,
) -> Option<T> {
    let i = index(m, p, SERVICES, 44, 8)?;
    with_native_state(|h: &mut Host| {
        let stamp = &mut h.views.services[i];
        let s = &mut h.services[i];
        if written || *stamp != Some(epoch) {
            let b = m.ram(p, 44).unwrap();
            *s = Service {
                active: b[0],
                psm: half(b, 2),
                api: callbacks(&b[4..]),
            };
            *stamp = Some(epoch.wrapping_add(u64::from(written)));
        }
        read(s)
    })
}

/// Resolve a callback table embedded in a registration or owned by GAP.
/// Arbitrary caller buffers retain the individual E1 memory checks.
///
/// # Original
/// GAP initializes ten pointers at 0x803d43c4. L2CA_Register copies
/// them to the table at offset four of the selected service.
/// # Confidence
/// Tested with both aliases and partially overlapping sources.
pub fn application<T>(
    m: &Mem,
    p: u32,
    epoch: u64,
    written: bool,
    read: impl FnOnce(&[u32; 10]) -> T,
) -> Option<T> {
    if index(m, p, 0x803d_43c4, 40, 1).is_none() {
        return service(m, p.wrapping_sub(4), epoch, written, |s| read(&s.api));
    }
    with_native_state(|h: &mut Host| {
        let v = &mut h.views;
        if written || v.gap_epoch != Some(epoch) {
            v.gap = callbacks(m.ram(p, 40).unwrap());
            v.gap_epoch = Some(epoch.wrapping_add(u64::from(written)));
        }
        read(&v.gap)
    })
}

/// Check the protocol multiplexer with Broadcom's registration rule.
///
/// # Original
/// E1 L2CA_Register checks bits zero and eight.
/// # Confidence
/// Tested over every 16-bit multiplexer.
pub fn valid_psm(psm: u32) -> bool {
    super::valid(psm)
}

/// Get the active flag and multiplexer for an unused service slot.
///
/// # Original
/// E1 l2cu_allocate_rcb writes the flag before the multiplexer.
/// # Confidence
/// Uses the same C allocator as the direct SDK.
pub fn allocate(psm: u16) -> (u8, u16) {
    let mut s = Service::default();
    // SAFETY: the allocator only fills the two fields in the owned record.
    unsafe { super::ogws_l2c_allocate_rcb(&mut s, psm) };
    (s.active, s.psm)
}
