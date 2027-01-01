//! GKI free queues and pending events. Both allocation paths and the
//! release path use the same nine host records. A branch can resume
//! with different live registers, so reconcile only the selected record.
use super::{Mem, Pool, FREE_BASE};
use guest_cpu::direct::with_native_state;

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub(super) struct FreeQueue {
    pub first: u32,
    pub last: u32,
    pub size: u16,
    pub total: u16,
    pub used: u16,
    pub high: u16,
}

#[derive(Default)]
struct Records {
    pools: [FreeQueue; 9],
    events: [u16; 8],
}

#[repr(C)]
#[derive(Default)]
pub(super) struct Header {
    pub next: u32,
    pub task: u8,
    pub status: u8,
    pub kind: u8,
}

pub(super) fn allocated(task: u8) -> Header {
    let mut h = Header::default();
    // SAFETY: a single initialized host POOL_HEADER, borrowed exclusively.
    unsafe { ogws_gki_allocated(&mut h, task) };
    h
}

unsafe extern "C" {
    fn ogws_gki_allocated(header: &mut Header, task: u8);
    fn ogws_gki_unlink(q: &mut FreeQueue, next: u32) -> u32;
    fn ogws_gki_increment(q: &mut FreeQueue) -> u8;
    fn ogws_gki_high_water(q: &mut FreeQueue);
    fn ogws_gki_release(q: &mut FreeQueue, block: u32, header: &mut Header);
    fn ogws_gki_decrement(q: &mut FreeQueue);
    fn ogws_gki_send_event(slot: &mut u16, event: u16);
}

pub(super) fn access<R>(m: &Mem, pool: &Pool, f: impl FnOnce(&mut FreeQueue) -> R) -> Option<R> {
    let view = m.view();
    let start = view.offset(FREE_BASE - 0x7620, 9 * 16)?;
    let offset = view.offset(pool.head, 16)?.checked_sub(start)?;
    if offset >= 9 * 16 || offset % 16 != 0 {
        return None;
    }
    let b = m.ram(pool.head, 16)?;
    let observed = FreeQueue {
        first: u32::from_be_bytes(b[..4].try_into().unwrap()),
        last: u32::from_be_bytes(b[4..8].try_into().unwrap()),
        size: u16::from_be_bytes([b[8], b[9]]),
        total: u16::from_be_bytes([b[10], b[11]]),
        used: u16::from_be_bytes([b[12], b[13]]),
        high: u16::from_be_bytes([b[14], b[15]]),
    };
    with_native_state(|records: &mut Records| {
        let q = &mut records.pools[offset / 16];
        if *q != observed {
            *q = observed;
        }
        f(q)
    })
}

impl FreeQueue {
    // SAFETY: each call receives the exclusive host FREE_QUEUE_T and
    // fixed-width values. The C code never dereferences a guest handle.
    pub(super) fn unlink(&mut self, next: u32) -> u32 {
        unsafe { ogws_gki_unlink(self, next) }
    }

    pub(super) fn increment(&mut self) -> (u16, u16, bool) {
        let raised = unsafe { ogws_gki_increment(self) };
        (self.used, self.high, raised != 0)
    }

    pub(super) fn raise(&mut self) -> u16 {
        unsafe { ogws_gki_high_water(self) };
        self.high
    }

    pub(super) fn release(&mut self, block: u32) -> Header {
        let mut header = Header::default();
        // The output record is distinct from this queue.
        unsafe { ogws_gki_release(self, block, &mut header) };
        header
    }

    pub(super) fn decrement(&mut self, old: u32) -> u32 {
        // E1 subtracts from the old register even if an interrupt
        // changed the count between the zero test and this store.
        if old == 0 || old != u32::from(self.used) {
            let result = old.wrapping_sub(1);
            self.used = result as u16;
            return result;
        }
        unsafe { ogws_gki_decrement(self) };
        self.used.into()
    }
}

pub(super) fn event(task: u8, observed: u16, bits: u16) -> u16 {
    with_native_state(|records: &mut Records| {
        let slot = records.events.get_mut(usize::from(task))?;
        if *slot != observed {
            *slot = observed;
        }
        // SAFETY: a checked, exclusive 16-bit event slot.
        unsafe { ogws_gki_send_event(slot, bits) };
        Some(*slot)
    })
    .flatten()
    .unwrap_or(observed | bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_sdk::{buffers, checks::NoIo};
    use guest_cpu::{direct::Session, Cpu};

    #[test]
    fn all_pool_slots_share_allocation_and_release_across_mirrors() {
        let _session = Session::start_with_native(&[], false, true, buffers::select).unwrap();
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        let base = FREE_BASE - 0x7620;
        for i in 0..9 {
            let pool = base + 16 * i;
            let block = 0x9000_1000 + 64 * i;
            m.write_u32(pool, block).unwrap();
            m.write_u32(pool + 4, block + 32).unwrap();
            m.write_u32(block, block + 32).unwrap();
            m.write_u16(pool + 10, 2).unwrap();
            c.gpr[4] = (pool + 0x7674) | 0x4000_0000;
            assert_eq!(buffers::pop_indexed(&mut c, &mut m), Some(0x801f_71c0));
            assert_eq!(c.gpr[31], block);
            assert_eq!(
                buffers::increment_indexed(&mut c, &mut m),
                Some(0x801f_71dc)
            );
            buffers::raise_indexed(&mut c, &mut m).unwrap();
            c.gpr[3] = 2;
            buffers::mark_indexed(&mut c, &mut m).unwrap();
            assert_eq!(m.ram(block + 5, 3).unwrap(), &[2, 1, 0]);
            c.gpr[4] = pool + 0x7620;
            c.gpr[3] = block + 32;
            buffers::link_previous(&mut c, &mut m).unwrap();
            buffers::mark_free(&mut c, &mut m).unwrap();
            assert_eq!(m.ram(block + 5, 2).unwrap(), &[0xf0, 0]);
            // A checkpoint can replace the count between branch and store.
            m.write_u16(pool + 12, 8).unwrap();
            buffers::decrement_used(&mut c, &mut m).unwrap();
            assert_eq!(m.read_u32(pool + 12), Ok(1));
        }
        with_native_state(|records: &mut Records| {
            for (i, pool) in records.pools.iter().enumerate() {
                let block = 0x9000_1000 + 64 * i as u32;
                assert_eq!((pool.first, pool.last), (block + 32, block));
                assert_eq!((pool.total, pool.used, pool.high), (2, 0, 1));
            }
        })
        .unwrap();
    }

    #[test]
    fn events_restore_outer_mask_and_observe_cleared_bits() {
        let _session = Session::start_with_native(&[], false, true, buffers::select).unwrap();
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        crate::direct_sdk::gki::save_mask(&mut m, 0x1234).unwrap();
        for task in 0..8 {
            let slot = buffers::EVENTS + 2 * task;
            c.gpr[30] = task;
            for pending in [0xff00, 0] {
                m.write_u16(slot | 0x4000_0000, pending).unwrap();
                c.gpr[3] = 0x55;
                c.gpr[31] = 1 << task;
                assert_eq!(buffers::send_event(&mut c, &mut m), Some(0x801b_1180));
                assert_eq!(c.gpr[3], 0x55);
                assert_eq!(m.read_u16(slot), Ok(pending | (1 << task)));
                assert_eq!(m.read_u8(buffers::DEPTH), Ok(1));
            }
        }
        let events = with_native_state(|r: &mut Records| r.events);
        assert_eq!(events, Some([1, 2, 4, 8, 16, 32, 64, 128]));
        assert_eq!(
            crate::direct_sdk::gki::restore_mask(&mut m),
            Some((0, 0x1234, 1))
        );
    }
}
