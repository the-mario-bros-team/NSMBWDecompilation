//! RAM operations for caller-verified guest message rings.

use crate::ram_alarm_cancel::reserve_span;
use crate::ram_thread_wake::Store;
use guest_mem::Mem;
use std::ops::Range;

const RECEIVE_QUEUE: u32 = 0x08;
const BUFFER: u32 = 0x10;
pub(super) const CAPACITY: u32 = 0x14;
const FIRST: u32 = 0x18;
pub(super) const USED: u32 = 0x1c;
const QUEUE_SIZE: usize = 0x20;
const RESCHEDULE_FROM_R13: u32 = 0x4f7c;

/// RAM-only operations for the guest SDK's message queue ABI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamMessage {
    Init,
    Send,
    Receive,
}

enum MessagePlan {
    Initialize {
        queue: u32,
        buffer: u32,
        capacity: u32,
    },
    Transfer {
        result: u32,
        writes: [Option<(u32, u32)>; 3],
    },
}

enum TransferMode<'a> {
    Plain,
    Wake(&'a mut Vec<Range<usize>>),
    Direct(&'a mut Vec<Range<usize>>),
}

impl RamMessage {
    pub(super) fn can_execute(self, mem: &Mem, gprs: &[u32; 32]) -> bool {
        self.plan(mem, gprs, TransferMode::Plain).is_some()
    }

    /// Takes arguments from r3–r5. Initialization writes only the caller's
    /// descriptor for the supplied ring pointer and capacity. Send and receive
    /// require both wait lists and the r13-relative reschedule word to be clear.
    /// Returning `None` leaves guest RAM unchanged and defers to the caller.
    pub(super) fn execute(self, mem: &mut Mem, gprs: &[u32; 32]) -> Option<u32> {
        match self.plan(mem, gprs, TransferMode::Plain)? {
            MessagePlan::Initialize {
                queue,
                buffer,
                capacity,
            } => {
                for (i, word) in [0, 0, 0, 0, buffer, capacity, 0, 0].into_iter().enumerate() {
                    mem.write_u32(queue + 4 * i as u32, word)
                        .expect("validated message descriptor");
                }
                // The dispatcher uses the original PPC return registers for void calls.
                Some(queue)
            }
            MessagePlan::Transfer { result, writes } => {
                for (address, value) in writes.into_iter().flatten() {
                    mem.write_u32(address, value)
                        .expect("validated message RAM");
                }
                Some(result)
            }
        }
    }

    /// Offset of the SDK queue passed to the original wakeup call.
    pub(super) fn wake_queue_offset(self) -> Option<u32> {
        match self {
            Self::Init => None,
            Self::Send => Some(RECEIVE_QUEUE),
            Self::Receive => Some(0),
        }
    }

    /// Classifies a possible wake path without following guest links.
    pub(super) fn has_wake_waiters(self, mem: &Mem, queue: u32) -> bool {
        let Some(offset) = self.wake_queue_offset() else {
            return false;
        };
        ram_words(mem, queue, QUEUE_SIZE).is_some_and(|descriptor| {
            word(descriptor, offset) != 0 || word(descriptor, offset + 4) != 0
        })
    }

    /// Protects the blocked transfer's RAM and returns the original sleep queue.
    pub(super) fn reserve_blocked_ring(
        self,
        mem: &Mem,
        gprs: &[u32; 32],
        protected: &mut Vec<Range<usize>>,
    ) -> Option<u32> {
        let (buffer, length) = self.blocked_ring(mem, gprs)?;
        let queue = gprs[3];
        let descriptor = ram_words(mem, queue, QUEUE_SIZE)?;
        let wake = self.wake_queue_offset()?;
        if word(descriptor, wake) != 0 || word(descriptor, wake + 4) != 0 {
            return None;
        }
        reserve_span(mem, protected, queue, QUEUE_SIZE as u32)?;
        reserve_span(mem, protected, buffer, length)?;
        if self == Self::Receive && gprs[4] != 0 {
            reserve_span(mem, protected, gprs[4], 4)?;
        }
        queue.checked_add(RECEIVE_QUEUE - wake)
    }

    /// Classifies a blocking transfer and returns the ring address and size.
    pub(super) fn blocked_ring(self, mem: &Mem, gprs: &[u32; 32]) -> Option<(u32, u32)> {
        if gprs[5] & 1 == 0 {
            return None;
        }
        let descriptor = ram_words(mem, gprs[3], QUEUE_SIZE)?;
        let capacity = word(descriptor, CAPACITY);
        let blocked_used = match self {
            Self::Send => capacity,
            Self::Receive => 0,
            Self::Init => return None,
        };
        if word(descriptor, USED) != blocked_used || word(descriptor, FIRST) >= capacity {
            return None;
        }
        Some((word(descriptor, BUFFER), capacity.checked_mul(4)?))
    }

    /// Plans the ring writes before the original wakeup call.
    pub(super) fn wake_stores(
        self,
        mem: &Mem,
        gprs: &[u32; 32],
        protected: &mut Vec<Range<usize>>,
    ) -> Option<Vec<Store>> {
        let MessagePlan::Transfer { result: 1, writes } =
            self.plan(mem, gprs, TransferMode::Wake(protected))?
        else {
            return None;
        };
        Some(
            writes
                .into_iter()
                .flatten()
                .map(|(address, value)| Store::Word(address, value))
                .collect(),
        )
    }

    /// Only an immediately successful transfer can skip the sleep loop.
    pub(super) fn direct_stores(
        self,
        mem: &Mem,
        gprs: &[u32; 32],
        protected: &mut Vec<Range<usize>>,
    ) -> Option<[Option<(u32, u32)>; 3]> {
        let MessagePlan::Transfer { result: 1, writes } =
            self.plan(mem, gprs, TransferMode::Direct(protected))?
        else {
            return None;
        };
        Some(writes)
    }

    fn plan(self, mem: &Mem, gprs: &[u32; 32], mode: TransferMode<'_>) -> Option<MessagePlan> {
        let (queue, arg, last) = (gprs[3], gprs[4], gprs[5]);
        let descriptor = ram_words(mem, queue, QUEUE_SIZE)?;
        if self == Self::Init {
            let words = ring_words(mem, arg, last)?;
            return (!overlaps(words, descriptor)).then_some(MessagePlan::Initialize {
                queue,
                buffer: arg,
                capacity: last,
            });
        }
        let flags = last;
        if flags & 1 != 0 && !matches!(mode, TransferMode::Direct(_)) {
            return None;
        }
        let hint = gprs[13].checked_sub(RESCHEDULE_FROM_R13)?;
        let reschedule = ram_words(mem, hint, 4)?;
        if overlaps(descriptor, reschedule) {
            return None;
        }
        if matches!(mode, TransferMode::Direct(_)) {
            let wake = self.wake_queue_offset()?;
            if word(descriptor, wake) != 0
                || word(descriptor, wake + 4) != 0
                || word(reschedule, 0) != 0
            {
                return None;
            }
        } else if matches!(mode, TransferMode::Wake(_)) {
            let wake = self.wake_queue_offset()?;
            let other = RECEIVE_QUEUE - wake;
            if word(descriptor, wake) == 0
                || word(descriptor, wake + 4) == 0
                || word(descriptor, other) != 0
                || word(descriptor, other + 4) != 0
            {
                return None;
            }
        } else if descriptor[..BUFFER as usize].iter().any(|&byte| byte != 0)
            || word(reschedule, 0) != 0
        {
            return None;
        }

        let buffer = word(descriptor, BUFFER);
        let capacity = word(descriptor, CAPACITY);
        let first = word(descriptor, FIRST);
        let used = word(descriptor, USED);
        if first >= capacity || used > capacity {
            return None;
        }
        let words = ring_words(mem, buffer, capacity)?;
        if overlaps(words, descriptor) || overlaps(words, reschedule) {
            return None;
        }
        if (self == Self::Send && used == capacity) || (self == Self::Receive && used == 0) {
            return matches!(mode, TransferMode::Plain).then_some(MessagePlan::Transfer {
                result: 0,
                writes: [None; 3],
            });
        }

        if let TransferMode::Wake(protected) | TransferMode::Direct(protected) = mode {
            reserve_span(mem, protected, queue, QUEUE_SIZE as u32)?;
            reserve_span(mem, protected, buffer, capacity.checked_mul(4)?)?;
            reserve_span(mem, protected, hint.checked_sub(4)?, 12)?;
            if self == Self::Receive && arg != 0 {
                reserve_span(mem, protected, arg, 4)?;
            }
        }

        let writes = match self {
            Self::Send => {
                let slot = first.checked_add(used)? % capacity;
                let address = buffer.checked_add(slot.checked_mul(4)?)?;
                [Some((address, arg)), Some((queue + USED, used + 1)), None]
            }
            Self::Receive => {
                let output = if arg == 0 {
                    None
                } else {
                    let dest = ram_words(mem, arg, 4)?;
                    if overlaps(dest, descriptor)
                        || overlaps(dest, reschedule)
                        || overlaps(dest, words)
                    {
                        return None;
                    }
                    Some((arg, word(words, first * 4)))
                };
                [
                    output,
                    Some((queue + USED, used - 1)),
                    Some((queue + FIRST, (first + 1) % capacity)),
                ]
            }
            Self::Init => unreachable!("initialization planned before transfer"),
        };
        Some(MessagePlan::Transfer { result: 1, writes })
    }
}

fn ring_words(mem: &Mem, address: u32, capacity: u32) -> Option<&[u8]> {
    if capacity == 0 {
        return None;
    }
    let len = usize::try_from(capacity.checked_mul(4)?).ok()?;
    ram_words(mem, address, len)
}

fn ram_words(mem: &Mem, address: u32, len: usize) -> Option<&[u8]> {
    if address == 0 || address & 3 != 0 {
        return None;
    }
    mem.ram_to_bank_end(address)?.get(..len)
}

fn word(bytes: &[u8], offset: u32) -> u32 {
    let offset = offset as usize;
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

// The borrowed spans share the physical backing even through guest mirrors.
fn overlaps(left: &[u8], right: &[u8]) -> bool {
    let left = left.as_ptr_range();
    let right = right.as_ptr_range();
    left.start.addr() < right.end.addr() && right.start.addr() < left.end.addr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;

    const QUEUE: u32 = 0x8000_4000;
    const RING: u32 = QUEUE + 0x40;
    const OUTPUT: u32 = RING + 0x40;
    const RESCHEDULE: u32 = OUTPUT + 0x40;

    fn fixture() -> (Mem, [u32; 32]) {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.write_u32(QUEUE + BUFFER, RING).unwrap();
        mem.write_u32(QUEUE + CAPACITY, 3).unwrap();
        mem.write_u32(QUEUE + FIRST, 2).unwrap();
        mem.write_u32(QUEUE + USED, 1).unwrap();
        mem.write_u32(RING + 8, 42).unwrap();
        let mut gprs = [0; 32];
        gprs[3] = QUEUE;
        gprs[13] = RESCHEDULE + RESCHEDULE_FROM_R13;
        (mem, gprs)
    }

    #[test]
    fn ram_message_init_writes_only_the_descriptor() {
        let (mut mem, mut gprs) = fixture();
        assert!(mem.fill_ram(QUEUE - 4, 0xa5, QUEUE_SIZE + 8));
        assert!(mem.fill_ram(RING, 0x5a, 12));
        gprs[4] = RING;
        gprs[5] = 3;
        gprs[13] = 0; // initialization has no scheduler dependency
        assert_eq!(RamMessage::Init.execute(&mut mem, &gprs), Some(QUEUE));
        for (i, expected) in [0, 0, 0, 0, RING, 3, 0, 0].into_iter().enumerate() {
            assert_eq!(mem.read_u32(QUEUE + 4 * i as u32), Ok(expected));
        }
        assert_eq!(mem.ram(QUEUE - 4, 4), Some(&[0xa5; 4][..]));
        assert_eq!(mem.ram(QUEUE + QUEUE_SIZE as u32, 4), Some(&[0xa5; 4][..]));
        assert_eq!(mem.ram(RING, 12), Some(&[0x5a; 12][..]));
    }

    #[test]
    fn ram_message_init_declines_bad_storage_without_writing_the_descriptor() {
        let (mut mem, mut gprs) = fixture();
        let header = mem.ram(QUEUE, QUEUE_SIZE).unwrap().to_vec();
        for (queue, ring, capacity) in [
            (QUEUE, RING, 0),
            (QUEUE, RING, u32::MAX),
            (QUEUE, RING + 1, 3),
            (QUEUE, QUEUE + 0x4000_0000, 3),
            (QUEUE, 0x817f_fffc, 2),
            (QUEUE, 0xcc00_0000, 3),
            (QUEUE + 1, RING, 3),
            (0x817f_fff0, RING, 3),
        ] {
            gprs[3..6].copy_from_slice(&[queue, ring, capacity]);
            assert_eq!(RamMessage::Init.execute(&mut mem, &gprs), None);
            assert_eq!(mem.ram(QUEUE, QUEUE_SIZE), Some(header.as_slice()));
        }
    }

    #[test]
    fn ram_message_ring_wraps_and_returns_nonblocking_full_or_empty() {
        let (mut mem, mut gprs) = fixture();
        gprs[4] = 51;
        assert_eq!(RamMessage::Send.execute(&mut mem, &gprs), Some(1));
        assert_eq!(mem.read_u32(RING), Ok(51));
        gprs[4] = 59;
        assert_eq!(RamMessage::Send.execute(&mut mem, &gprs), Some(1));
        assert_eq!(mem.read_u32(RING + 4), Ok(59));
        assert_eq!(RamMessage::Send.execute(&mut mem, &gprs), Some(0));
        gprs[4] = OUTPUT;
        assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), Some(1));
        assert_eq!(mem.read_u32(QUEUE + FIRST), Ok(0));
        assert_eq!(mem.read_u32(OUTPUT), Ok(42));
        gprs[4] = 0;
        assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), Some(1));
        assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), Some(1));
        assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), Some(0));
        assert_eq!(mem.read_u32(QUEUE + USED), Ok(0));
        assert_eq!(mem.read_u32(RING + 8), Ok(42));
    }

    #[test]
    fn ram_message_declines_invalid_ring_ranges_and_mirror_aliases() {
        let (mut mem, mut gprs) = fixture();
        gprs[4] = OUTPUT;
        for buffer in [QUEUE + 0x4000_0000, 0x817f_fffc, 0xcc00_0000] {
            mem.write_u32(QUEUE + BUFFER, buffer).unwrap();
            let header = mem.ram(QUEUE, QUEUE_SIZE).unwrap().to_vec();
            assert_eq!(RamMessage::Send.execute(&mut mem, &gprs), None);
            assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), None);
            assert_eq!(mem.ram(QUEUE, QUEUE_SIZE), Some(header.as_slice()));
        }
        mem.write_u32(QUEUE + BUFFER, RING).unwrap();
        for (field, invalid, original) in [
            (CAPACITY, 0, 3),
            (CAPACITY, u32::MAX, 3),
            (FIRST, 3, 2),
            (USED, 4, 1),
        ] {
            mem.write_u32(QUEUE + field, invalid).unwrap();
            let header = mem.ram(QUEUE, QUEUE_SIZE).unwrap().to_vec();
            assert_eq!(RamMessage::Send.execute(&mut mem, &gprs), None);
            assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), None);
            assert_eq!(mem.ram(QUEUE, QUEUE_SIZE), Some(header.as_slice()));
            mem.write_u32(QUEUE + field, original).unwrap();
        }
        for output in [
            RING + 0x4000_0000,
            QUEUE + 0x4000_001c,
            RESCHEDULE,
            OUTPUT + 1,
            0xcc00_0000,
        ] {
            gprs[4] = output;
            assert_eq!(RamMessage::Receive.execute(&mut mem, &gprs), None);
        }
        assert_eq!(mem.read_u32(QUEUE + USED), Ok(1));
        assert_eq!(mem.read_u32(QUEUE + FIRST), Ok(2));
        assert_eq!(mem.read_u32(RING + 8), Ok(42));
    }
}
