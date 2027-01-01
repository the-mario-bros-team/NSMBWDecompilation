//! E1 IOS requests shared by submission and interrupt delivery.
use super::{word, Mem};
use guest_cpu::direct::with_native_state;

pub(in crate::direct_sdk) const BASE: u32 = 0x803d_9e80;
pub(super) const SLOTS: u32 = 16;
const DATA: u32 = BASE + 16;

unsafe extern "C" {
    fn ogws_ipc_push(responses: *mut Requests, request: u32);
    fn ogws_ipc_advance(responses: *mut Requests);
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Requests {
    pub consumed: u32,
    pub submitted: u32,
    pub read: u32,
    pub write: u32,
    pub slots: [u32; SLOTS as usize],
}

impl Requests {
    /// Sample the E1 request ring before an interrupt or submission.
    ///
    /// # Original
    /// E1 0x803D9E80, IPCRequestQueue.
    /// # Confidence
    /// Reconcile all sixteen slots, including raw stores through RAM aliases.
    pub fn observe(m: &Mem) -> Option<Self> {
        access(m, |q| Some(*q))
    }

    /// Stage the slot and both counters after the capacity check.
    ///
    /// # Original
    /// E1 0x802249B8, __ipcQueueRequest.
    /// # Confidence
    /// Invalid write indices are handled by the caller's scalar path.
    pub fn enqueue(&mut self, request: u32) -> Option<u32> {
        let slot = self.write;
        self.slots.get(slot as usize)?;
        // SAFETY: repr(C) IPCRequestQueue, checked back index and no retained pointer.
        unsafe { ogws_ipc_push(self, request) };
        Some(slot)
    }

    /// Advance the front after the mailbox accepts the request.
    ///
    /// # Original
    /// E1 0x80224A60, __ipcSendRequest.
    /// # Confidence
    /// Unsigned counters wrap independently of the 16-entry index.
    pub fn advance(&mut self) {
        // SAFETY: the C function only advances two words in this repr(C) record.
        unsafe { ogws_ipc_advance(self) };
    }

    fn reconcile(&mut self, header: [u32; 4], slots: &[[u8; 4]]) {
        if [self.consumed, self.submitted, self.read, self.write] == header
            && self
                .slots
                .iter()
                .zip(slots)
                .all(|(a, b)| a.to_be_bytes() == *b)
        {
            return;
        }
        [self.consumed, self.submitted, self.read, self.write] = header;
        self.slots = std::array::from_fn(|i| u32::from_be_bytes(slots[i]));
    }
}

fn access<T>(m: &Mem, op: impl Fn(&mut Requests) -> Option<T>) -> Option<T> {
    let words = m.ram(BASE, 16 + SLOTS as usize * 4)?.as_chunks::<4>().0;
    let header = std::array::from_fn(|i| u32::from_be_bytes(words[i]));
    let run = |q: &mut Requests| {
        q.reconcile(header, &words[4..]);
        op(q)
    };
    // Standalone handlers in the CPU comparison harness have no session.
    with_native_state(run).unwrap_or_else(|| run(&mut Requests::default()))
}

pub(in crate::direct_sdk) fn counts(m: &Mem) -> Option<(u32, u32)> {
    access(m, |q| Some((q.consumed, q.submitted)))
}

pub(in crate::direct_sdk) fn front(m: &Mem) -> Option<(u32, u32)> {
    access(m, |q| {
        let offset = q.read.wrapping_mul(4);
        let request = match q.slots.get(q.read as usize) {
            Some(&request) => request,
            None => word(m, DATA.wrapping_add(offset))?,
        };
        Some((offset, request))
    })
}

pub(super) fn submit(m: &mut Mem, request: u32) -> Option<(u32, u32)> {
    let (slot, next, count) = access(m, |q| {
        let slot = q.enqueue(request)?;
        Some((slot, q.write, q.submitted))
    })?;
    // Keep the original publication order and per-store notifications.
    m.write_u32(DATA + 4 * slot, request).unwrap();
    m.write_u32(BASE + 12, next).unwrap();
    m.write_u32(BASE + 4, count).unwrap();
    Some((next, count))
}

pub(in crate::direct_sdk) fn advance(m: &mut Mem) -> Option<(u32, u32)> {
    let (old, next, count) = access(m, |q| {
        let old = q.read;
        q.advance();
        Some((old, q.read, q.consumed))
    })?;
    m.write_u32(BASE, count).unwrap();
    m.write_u32(BASE + 8, next).unwrap();
    Some((old, next))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_sdk::{checks::NoIo, select};
    use guest_cpu::direct::Session;

    #[test]
    fn submission_and_interrupt_share_the_wrapping_queue() {
        let _session = Session::start_with_native(&[], false, true, select).unwrap();
        let mut m = Mem::new(Box::new(NoIo));
        for (off, value) in [(0, u32::MAX), (4, u32::MAX), (8, 15), (12, 15)] {
            m.write_u32(BASE + off, value).unwrap();
        }
        assert_eq!(submit(&mut m, 0x9000_0100), Some((0, 0)));
        assert_eq!(submit(&mut m, 0x9000_0200), Some((1, 1)));
        assert_eq!(counts(&m), Some((u32::MAX, 1)));
        assert_eq!(front(&m), Some((60, 0x9000_0100)));
        m.raw_write_u32(DATA | 0x4000_0000, 0x9000_0300);
        assert_eq!(advance(&mut m), Some((15, 0)));
        assert_eq!(front(&m), Some((0, 0x9000_0300)));
        assert_eq!(advance(&mut m), Some((0, 1)));
        assert_eq!(counts(&m), Some((1, 1)));
        assert_eq!(with_native_state(|q: &mut Requests| q.read), Some(1));
    }

    #[test]
    fn recorded_request_transfers_match_steps_with_a_live_queue() {
        use crate::direct_sdk::checks::{check, recorded};
        use guest_cpu::{direct::Native, Cpu};

        const CREDIT: u32 = 0x9000_5000;
        fn memory() -> Mem {
            let mut m = Mem::new(Box::new(NoIo));
            m.track_writes();
            m.mark_code(BASE, 80).unwrap();
            m.mark_code(CREDIT, 4).unwrap();
            m
        }
        fn compare(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
            let _session = Session::start_with_native(&[], false, false, select).unwrap();
            for i in 0..64u32 {
                let mut c = Cpu::new();
                c.pc = pc;
                c.gpr[28] = (BASE + i % 16) | 0x4000_0000;
                c.gpr[13] = 0x5d18
                    + if pc == 0x8022_476c && i >= 32 {
                        (BASE + i % 12) | 0x4000_0000
                    } else {
                        CREDIT
                    };
                for mem in [&mut *m, &mut *oracle] {
                    let head = i % 16;
                    let count = if i < 32 { i } else { u32::MAX - i % 4 };
                    mem.write_u32(CREDIT, i).unwrap();
                    mem.write_u32(BASE, count).unwrap();
                    mem.write_u32(BASE + 4, count.wrapping_add(i % 5)).unwrap();
                    mem.write_u32(BASE + 8, head).unwrap();
                    mem.write_u32(BASE + 12, (head + i % 5) & 15).unwrap();
                    mem.write_u32(DATA + 4 * head, i.rotate_right(3)).unwrap();
                    mem.clear_dirty();
                }
                let mut expected = c.clone();
                for _ in 0..len {
                    expected.step(oracle).unwrap();
                }
                assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x} case {i}");
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                check(&c, &expected, m, oracle);
            }
        }
        recorded(
            0x8022_46f4..0x8022_4aa8,
            8,
            memory,
            |pc, words| match pc {
                0x8022_46f4 | 0x8022_4728 | 0x8022_476c | 0x8022_4964 | 0x8022_49b8
                | 0x8022_4a2c | 0x8022_4a60 | 0x8022_4aa4 => select(pc, words),
                _ => None,
            },
            compare,
        );
    }
}
