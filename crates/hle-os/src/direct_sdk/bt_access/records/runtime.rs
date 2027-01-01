//! Runtime access to the BTM tables held by the direct SDK session.
//!
//! The platform supplies its memory epoch after acquiring the loan. Stores,
//! callbacks and different loans change that epoch. A direct SDK access
//! invalidates the slot separately, even if the platform did not see it.
//! Only the fields consumed by the host are imported. Strings, addresses
//! and opaque link data remain in the buffers passed to E1.
use super::{index, service, with_native_state, Database, Mem, STRIDE, TABLE};
pub use super::{service::Service, Peer};

/// Additional peer fields used by the runtime outside Broadcom's C record.
#[derive(Clone, Copy, Default)]
pub struct Details {
    pub class: [u8; 3],
    pub key_type: u8,
}

#[derive(Default)]
pub(super) struct Views {
    pub(super) peers: [Option<u64>; 16],
    pub(super) services: [Option<u64>; 24],
    details: [Details; 16],
}

pub(in crate::direct_sdk) fn word(b: &[u8], start: usize) -> u32 {
    u32::from_be_bytes(b[start..start + 4].try_into().unwrap())
}

pub(in crate::direct_sdk) fn half(b: &[u8], start: usize) -> u16 {
    u16::from_be_bytes(b[start..start + 2].try_into().unwrap())
}

fn import_peer(b: &[u8]) -> (Peer, Details) {
    let d = Peer {
        service: word(b, 0),
        callback: word(b, 4),
        context: word(b, 8),
        timestamp: word(b, 12),
        trusted: [word(b, 16), word(b, 20)],
        handle: half(b, 24),
        clock: half(b, 26),
        flags: b[0x76],
        features: b[0x77..0x7f].try_into().unwrap(),
        state: b[0x7f],
        origin: b[0x80],
        required: b[0x81],
        key_pending: b[0x82],
        unk_84: b[0x84],
        unk_85: b[0x85],
    };
    let info = Details {
        class: b[34..37].try_into().unwrap(),
        key_type: b[0x83],
    };
    (d, info)
}

fn import_service(b: &[u8]) -> Service {
    Service {
        protocol: word(b, 0),
        outgoing: word(b, 4),
        incoming: word(b, 8),
        port: half(b, 12),
        flags: b[14],
        id: b[15],
    }
}

// A successful platform store advances its epoch exactly once after this
// access. It has already updated the RAM mirror, including dirty tracking.
pub(in crate::direct_sdk) fn field<T: Copy>(
    slot: &mut T,
    value: Option<T>,
    stamp: &mut Option<u64>,
    epoch: u64,
) -> T {
    if let Some(new) = value {
        *slot = new;
        *stamp = Some(epoch.wrapping_add(1));
    } else {
        *stamp = Some(epoch);
    }
    *slot
}

/// Read a peer field or publish a successful scalar store. The projection
/// selects a host field and may not call back into the runtime.
///
/// # Original
/// E1 BTM's 16 records start at 0x803d3aa8 with stride 0x88.
/// # Confidence
/// Tests cover both aliases, slot reuse and transitions between SDK and runtime.
pub fn peer<T: Copy>(
    m: &Mem,
    p: u32,
    epoch: u64,
    value: Option<T>,
    project: impl for<'a> FnOnce(&'a mut Peer, &'a mut Details) -> &'a mut T,
) -> Option<T> {
    let i = index(m, p, TABLE, STRIDE, 16)?;
    with_native_state(|db: &mut Database| {
        let stamp = &mut db.runtime.peers[i];
        let d = &mut db.peers[i];
        let info = &mut db.runtime.details[i];
        if *stamp != Some(epoch) {
            (*d, *info) = import_peer(m.ram(p, STRIDE as usize).unwrap());
        }
        field(project(d, info), value, stamp, epoch)
    })
}

/// Read a service field or publish a successful scalar store. The caller
/// uses the same epoch and projection rules as for [peer].
///
/// # Original
/// E1 BTM's 24 service records start at 0x803d3508 with stride 60.
/// # Confidence
/// Tests check all service slots, including the last slot next to the peers.
pub fn service<T: Copy>(
    m: &Mem,
    p: u32,
    epoch: u64,
    value: Option<T>,
    project: impl FnOnce(&mut Service) -> &mut T,
) -> Option<T> {
    let i = index(m, p, service::TABLE, service::STRIDE, 24)?;
    with_native_state(|db: &mut Database| {
        let stamp = &mut db.runtime.services[i];
        let s = &mut db.services[i];
        if *stamp != Some(epoch) {
            *s = import_service(m.ram(p, service::STRIDE as usize).unwrap());
        }
        field(project(s), value, stamp, epoch)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_sdk::{checks::NoIo, select};
    use guest_cpu::direct::Session;

    #[test]
    fn runtime_reuses_a_loan_until_a_callback_or_direct_sdk_access() {
        let _session = Session::start_with_native(&[], false, true, select).unwrap();
        let mut m = Mem::new(Box::new(NoIo));
        let p = TABLE + 15 * STRIDE;
        let s = service::TABLE + 23 * service::STRIDE;
        let handle = |m: &Mem, epoch| peer(m, p, epoch, None, |d, _| &mut d.handle);
        let port = |m: &Mem, epoch| service(m, s, epoch, None, |d| &mut d.port);
        assert_eq!(handle(&m, 8), Some(0));
        assert_eq!(port(&m, 8), Some(0));

        // Distinguish actual reuse from decoding RAM on each getter.
        with_native_state(|db: &mut Database| {
            db.peers[15].handle = 17;
            db.services[23].port = 19;
        })
        .unwrap();
        assert_eq!(handle(&m, 8), Some(17));
        assert_eq!(port(&m, 8), Some(19));
        assert_eq!(handle(&m, 9), Some(0));
        assert_eq!(port(&m, 9), Some(0));

        // Even an SDK call through the uncached alias ends reuse.
        m.ram_mut(p + 24, 2).unwrap().copy_from_slice(&[1, 2]);
        m.ram_mut(s + 12, 2).unwrap().copy_from_slice(&[3, 4]);
        assert_eq!(super::super::flags(&m, p | 0x4000_0000), Some(0));
        assert_eq!(service::flags(&m, s | 0x4000_0000), Some(0));
        assert_eq!(handle(&m, 9), Some(0x102));
        assert_eq!(port(&m, 9), Some(0x304));

        m.write_u16(p + 24, 23).unwrap();
        assert_eq!(
            peer(&m, p, u64::MAX, Some(23), |d, _| &mut d.handle),
            Some(23)
        );
        with_native_state(|db: &mut Database| {
            assert_eq!(db.peers[15].handle, 23);
            assert_eq!(db.runtime.peers[15], Some(0));
        })
        .unwrap();
        assert_eq!(handle(&m, 0), Some(23));
        assert_eq!(peer(&m, p + 1, 0, None, |d, _| &mut d.handle), None);
        assert_eq!(
            service(&m, s + service::STRIDE, 0, None, |d| &mut d.port),
            None
        );
    }
}
