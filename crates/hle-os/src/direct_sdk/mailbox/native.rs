//! Native GKI task mailboxes. The 8x4 head and tail tables use block
//! handles directly, unlike BUFFER_Q, whose endpoints point past the header.
use super::{word, Mem};
use guest_cpu::direct::with_native_state;
use std::collections::VecDeque;

#[cfg(test)]
mod tests;

const HEADS: u32 = 0x803c_dba8;
const BYTES: usize = 8 * 4 * 4;

#[repr(C)]
#[derive(Default)]
struct Mailbox {
    first: u32,
    last: u32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(in crate::direct_sdk) struct Message {
    pub block: u32,
    pub next: u32,
    pub status: u8,
    pub task: u8,
}

unsafe extern "C" {
    fn ogws_gki_send_msg(slot: &mut Mailbox, task: u8, msg: &mut Message, previous: &mut Message);
    fn ogws_gki_read_mbox(slot: &mut Mailbox, msg: &mut Message) -> u32;
}

#[derive(Default)]
struct Inbox {
    slot: Mailbox,
    messages: VecDeque<Message>,
}

#[derive(Default)]
struct Mailboxes([Inbox; 32]);

// Always recheck the head and the one link the caller is consuming.
// A raw write, checkpoint or unhandled path can change either one.
// A foreign chain stays in guest memory until the next empty send.
fn access<T>(
    m: &Mem,
    head: u32,
    block: u32,
    op: impl FnOnce(&mut Inbox, u32) -> Option<T>,
) -> Option<T> {
    let view = m.view();
    let tables = view.offset(HEADS, BYTES * 2)?;
    let offset = view.offset(head, 4)?.checked_sub(tables)?;
    if offset >= BYTES || offset % 4 != 0 || block == 0 {
        return None;
    }
    let buffer = view.offset(block, 8)?;
    if buffer < tables + BYTES * 2 && tables < buffer + 8 {
        return None;
    }
    let first = word(m, head)?;
    with_native_state(|boxes: &mut Mailboxes| {
        let inbox = &mut boxes.0[offset / 4];
        let result = op(inbox, first);
        if result.is_none() {
            inbox.messages.clear();
            inbox.slot = Mailbox::default();
        }
        result
    })?
}

pub(in crate::direct_sdk) fn send<const EMPTY: bool>(
    m: &Mem,
    head: u32,
    block: u32,
    task: u8,
) -> Option<Message> {
    access(m, head, block, |inbox, first| {
        let mut unused = Message::default();
        let previous = if EMPTY {
            if first != 0 {
                return None;
            }
            // GKI_read_mbox leaves the last pointer stale after draining.
            inbox.messages.clear();
            inbox.slot.first = 0;
            &mut unused
        } else {
            if first != inbox.slot.first || inbox.messages.len() >= 256 {
                return None;
            }
            let tail = word(m, head.wrapping_add(BYTES as u32))?;
            if tail != inbox.slot.last || word(m, tail)? != block {
                return None;
            }
            let view = m.view();
            let buffer = view.offset(block, 8)?;
            for prior in &inbox.messages {
                if buffer.abs_diff(view.offset(prior.block, 8)?) < 8 {
                    return None;
                }
            }
            inbox.messages.back_mut()?
        };
        let mut msg = Message {
            block,
            ..Message::default()
        };
        // SAFETY: three disjoint host records. No references escape this call.
        unsafe { ogws_gki_send_msg(&mut inbox.slot, task, &mut msg, previous) };
        inbox.messages.push_back(msg);
        Some(msg)
    })
}

pub(super) fn receive(m: &Mem, head: u32, block: u32, next: u32) -> Option<(u32, Message, u32)> {
    access(m, head, block, |inbox, first| {
        if first != block || inbox.slot.first != block {
            return None;
        }
        let mut msg = inbox.messages.pop_front()?;
        if msg.block != block || msg.next != next {
            return None;
        }
        // SAFETY: the removed message and the slot are exclusive host records.
        let payload = unsafe { ogws_gki_read_mbox(&mut inbox.slot, &mut msg) };
        Some((inbox.slot.first, msg, payload))
    })
}
