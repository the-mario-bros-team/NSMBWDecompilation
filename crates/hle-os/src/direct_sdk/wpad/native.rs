//! E1 WPAD command queues shared by the speaker, connection setup, HID
//! reports and the manager. The two queues for each of four controllers
//! can move between calls. Reconcile at each interruptible boundary.
use super::{call, compare, word, Cpu, Mem, XER_CA};
use guest_cpu::direct::with_native_state;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    pub front: i8,
    pub back: i8,
    pub base: u32,
    pub capacity: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Timers {
    sense: u32,
    check: u32,
    afh: u32,
}

unsafe extern "C" {
    fn ogws_wpad_difference(queue: &Queue) -> i8;
    fn ogws_wpad_wrap(queue: &Queue, remain: u32) -> u32;
    fn ogws_wpad_push(queue: &mut Queue) -> u32;
    fn ogws_wpad_pop(queue: &mut Queue) -> u32;
    fn ogws_wpad_clear(queue: &mut Queue);
    fn ogws_wpad_tick(timers: &mut Timers);
}

#[derive(Default)]
struct Controllers {
    queues: [Option<(usize, Queue)>; 8],
    replace: usize,
    timers: Timers,
}

impl Controllers {
    fn queue(&mut self, key: usize, observed: Queue) -> &mut Queue {
        let index = self
            .queues
            .iter()
            .position(|slot| slot.is_some_and(|(k, _)| k == key))
            .unwrap_or_else(|| {
                let slot = self.replace;
                self.replace = (slot + 1) % self.queues.len();
                slot
            });
        let entry = self.queues[index].get_or_insert((key, observed));
        if *entry != (key, observed) {
            *entry = (key, observed);
        }
        &mut entry.1
    }
}

impl Queue {
    pub(in crate::direct_sdk) fn read(m: &Mem, addr: u32) -> Option<Self> {
        let bytes = m.ram(addr, 12)?;
        Some(Self {
            front: bytes[0] as i8,
            back: bytes[1] as i8,
            base: u32::from_be_bytes(bytes[4..8].try_into().unwrap()),
            capacity: u32::from_be_bytes(bytes[8..].try_into().unwrap()),
        })
    }

    /// Reconcile a complete runtime descriptor with the SDK's controller slot.
    ///
    /// # Original
    /// E1 standard and extension queue descriptors at control +0x160 and +0x5ec.
    /// # Confidence
    /// RAM aliases share a slot. A split header still needs scalar accesses.
    pub fn observe(m: &Mem, addr: u32) -> Option<Self> {
        with_queue(m, addr, || None, |q| *q)
    }

    /// Return the low byte of the pending count from the sampled fields.
    ///
    /// # Original
    /// ogws WPAD.c __GetCmdNumber, inlined in E1 0x801DED84.
    /// # Confidence
    /// The signed difference is narrowed before the conditional wrap.
    pub fn pending(front: i8, back: i8, capacity: impl FnOnce() -> u32) -> u8 {
        let mut q = Self {
            front,
            back,
            ..Self::default()
        };
        // SAFETY: both operations read only fields of this native descriptor.
        let delta = unsafe { ogws_wpad_difference(&q) };
        if delta < 0 {
            q.capacity = capacity();
            unsafe { ogws_wpad_wrap(&q, delta as u32) as u8 }
        } else {
            delta as u8
        }
    }

    /// Advance one signed cursor, retaining the full result for E1 r0.
    ///
    /// # Original
    /// ogws WPAD.c WPADiPushCommand and WPADiPopCommand.
    /// # Confidence
    /// The C functions change one byte and never dereference the buffer handle.
    pub fn advance(&mut self, back: bool) -> u32 {
        // SAFETY: only the selected cursor of this exclusive record changes.
        unsafe {
            if back {
                ogws_wpad_push(self)
            } else {
                ogws_wpad_pop(self)
            }
        }
    }

    /// Clear both cursors before the caller clears the slot buffer.
    ///
    /// # Original
    /// ogws WPAD.c WPADiClearQueue, E1 0x801E540C.
    /// # Confidence
    /// The base and capacity survive the two byte stores.
    pub fn clear(&mut self) {
        // SAFETY: the C routine only updates this native descriptor.
        unsafe { ogws_wpad_clear(self) };
    }

    fn cursor(&self, back: bool) -> i8 {
        if back {
            self.back
        } else {
            self.front
        }
    }
}

// A split descriptor at a RAM edge can still supply exactly the operands
// of this block. Use the partial record once and never cache it.
fn with_queue<R>(
    m: &Mem,
    addr: u32,
    partial: impl FnOnce() -> Option<Queue>,
    action: impl Fn(&mut Queue) -> R,
) -> Option<R> {
    let Some(mut observed) = Queue::read(m, addr) else {
        return Some(action(&mut partial()?));
    };
    let key = m.view().offset(addr, 12)?;
    Some(
        with_native_state(|r: &mut Controllers| action(r.queue(key, observed)))
            .unwrap_or_else(|| action(&mut observed)),
    )
}

/// Start __GetCmdNumber, keeping both the full subtraction and signed count.
///
/// # Original
/// E1 0x801DED84 and 0x801E4DE0, ogws WPAD.c __GetCmdNumber.
///
/// # Confidence
/// The branch tests the signed low byte. The scratch register keeps the full delta.
pub fn count(c: &mut Cpu, m: &Mem, addr: u32, reg: usize) -> Option<u32> {
    let (front, delta, signed) = with_queue(
        m,
        addr,
        || {
            let pair = m.ram(addr, 2)?;
            Some(Queue {
                front: pair[0] as i8,
                back: pair[1] as i8,
                ..Queue::default()
            })
        },
        |q| {
            let front = u32::from(q.front as u8);
            let delta = u32::from(q.back as u8).wrapping_sub(front);
            // SAFETY: C reads only the signed cursors of this owned record.
            (front, delta, unsafe { ogws_wpad_difference(q) })
        },
    )?;
    c.gpr[4] = front;
    c.gpr[0] = delta;
    c.gpr[reg] = signed as u32;
    compare(c, signed.cmp(&0));
    Some(c.pc + if signed < 0 { 20 } else { 32 })
}

fn with_capacity<R>(m: &Mem, addr: u32, action: impl Fn(&mut Queue) -> R) -> Option<R> {
    with_queue(
        m,
        addr,
        || {
            Some(Queue {
                capacity: word(m, addr.wrapping_add(8))?,
                ..Queue::default()
            })
        },
        action,
    )
}

/// Read the live queue capacity for the reservation and full checks.
///
/// # Original
/// E1 0x801E260C and 0x801E4E04, ogws WPAD.c __CanPushCmdQueue and WPADiPushCommand.
///
/// # Confidence
/// Both read the word at queue offset 8 after the count returns.
pub fn capacity(m: &Mem, addr: u32) -> Option<u32> {
    with_capacity(m, addr, |q| q.capacity)
}

/// Resume the negative count branch after the first signed subtraction.
///
/// # Original
/// E1 0x801DF0B4 and 0x801DF2F4, ogws WPAD.c __GetCmdNumber.
///
/// # Confidence
/// The add uses the saved count and the newly loaded capacity.
pub fn wrapped(m: &Mem, addr: u32, remain: u32) -> Option<u32> {
    // SAFETY: only the capacity and the live register are consumed.
    with_capacity(m, addr, |q| unsafe { ogws_wpad_wrap(q, remain) })
}

/// Resolve the signed index and the current buffer before a copy or clear.
///
/// # Original
/// E1 0x801DF0D8 and 0x801E4E44, ogws WPAD.c WPADiGetCommand and WPADiPushCommand.
///
/// # Confidence
/// E1 sign extends the selected byte and adds 48 times that index to the buffer handle.
pub fn slot(m: &Mem, addr: u32, back: bool) -> Option<(i8, u32)> {
    with_queue(
        m,
        addr,
        || {
            let cursor = m.ram(addr.wrapping_add(u32::from(back)), 1)?[0] as i8;
            Some(Queue {
                front: cursor,
                back: cursor,
                base: word(m, addr.wrapping_add(4))?,
                capacity: 0,
            })
        },
        |q| (q.cursor(back), q.base),
    )
}

/// The guest memset/memcpy calls have already returned. Reload the cursor
/// and capacity even when the buffer used for that call has been replaced.
///
/// # Original
/// E1 0x801DF338 and 0x801E2724, ogws WPAD.c WPADiPopCommand and WPADiPushCommand.
///
/// # Confidence
/// Both cursors wrap on equality with capacity minus one. The stored byte can truncate r0.
pub fn advance(c: &mut Cpu, m: &mut Mem, addr: u32, back: bool, token: usize) -> Option<u32> {
    let field = addr.wrapping_add(u32::from(back));
    let (cursor, delta, next, stored) = with_queue(
        m,
        addr,
        || {
            let cursor = m.ram(field, 1)?[0] as i8;
            Some(Queue {
                front: cursor,
                back: cursor,
                capacity: word(m, addr.wrapping_add(8))?,
                base: 0,
            })
        },
        |q| {
            let cursor = q.cursor(back) as u32;
            let delta = cursor.wrapping_sub(q.capacity.wrapping_sub(1));
            let next = q.advance(back);
            (cursor, delta, next, q.cursor(back) as u8)
        },
    )?;
    m.write_u8(field, stored).unwrap();
    let mask = u32::from(delta == 0).wrapping_neg();
    c.gpr[0] = next;
    c.gpr[3] = c.gpr[token];
    c.gpr[4..7].copy_from_slice(&[mask, delta, cursor]);
    c.xer = (c.xer & !XER_CA) | (mask & XER_CA);
    call(c, 0x801b_1180, c.pc + 52)
}

/// Reset both cursors and return the arguments for the guest buffer clear.
///
/// # Original
/// E1 0x801DF760 and 0x801E540C, ogws WPAD.c WPADiClearQueue.
///
/// # Confidence
/// The two byte stores preserve padding and precede the dispatched memset.
pub(in crate::direct_sdk) fn clear(m: &mut Mem, addr: u32, fill: u8) -> Option<Queue> {
    let q = with_queue(
        m,
        addr,
        || None,
        |q| {
            if fill == 0 {
                q.clear();
            } else {
                // A direct entry can carry a nonzero reset register.
                q.front = fill as i8;
                q.back = fill as i8;
            }
            *q
        },
    )?;
    m.write_u8(addr, q.front as u8).unwrap();
    m.write_u8(addr + 1, q.back as u8).unwrap();
    Some(q)
}

fn tick(timers: &mut Timers, observed: Timers) -> Timers {
    if *timers != observed {
        *timers = observed;
    }
    // SAFETY: three exclusive native integers, with no pointers or callbacks.
    unsafe { ogws_wpad_tick(timers) };
    let result = *timers;
    timers.sense &= 0xffff;
    timers.check &= 0xff;
    timers.afh &= 0xffff;
    result
}

fn sampled_tick(observed: Timers) -> Timers {
    with_native_state(|r: &mut Controllers| tick(&mut r.timers, observed))
        .unwrap_or_else(|| tick(&mut Timers::default(), observed))
}

/// Advance the manager's three period counters at their guest storage widths.
///
/// # Original
/// E1 0x801DF4C4, ogws WPAD.c manager counters.
///
/// # Confidence
/// E1 compares each value for equality before incrementing, even above the limit.
pub fn tick_counters(sense: u16, check: u8, afh: u16) -> (u16, u8, u16) {
    let next = sampled_tick(Timers {
        sense: u32::from(sense),
        check: u32::from(check),
        afh: u32::from(afh),
    });
    (next.sense as u16, next.check as u8, next.afh as u16)
}

pub(super) fn advance_counters(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[13].wrapping_sub(0x4c0e);
    let fields = m.ram(base, 6)?;
    let observed = Timers {
        sense: u32::from(u16::from_be_bytes([fields[0], fields[1]])),
        check: u32::from(fields[2]),
        afh: u32::from(u16::from_be_bytes([fields[4], fields[5]])),
    };
    let next = sampled_tick(observed);
    // Narrow only at the three separate tracked stores. Preserve padding.
    m.write_u16(base, next.sense as u16).unwrap();
    m.write_u8(base + 2, next.check as u8).unwrap();
    m.write_u16(base + 4, next.afh as u16).unwrap();
    let mask = |value| u32::from(value == 0).wrapping_neg();
    c.gpr[0] = next.afh;
    c.gpr[3] = mask(next.afh);
    c.gpr[4] = next.check;
    c.gpr[5] = mask(next.check);
    c.gpr[6] = next.sense;
    c.gpr[7] = mask(next.sense);
    c.gpr[8] = observed.check;
    c.gpr[9] = observed.afh;
    c.xer = (c.xer & !XER_CA) | (c.gpr[3] & XER_CA);
    call(c, 0x801f_f91c, 0x801d_f534)
}
