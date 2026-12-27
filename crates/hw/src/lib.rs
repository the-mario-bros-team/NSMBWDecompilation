//! Hollywood/Flipper hardware registers for the P2 boot (docs/PORT_PLAN.md):
//! the processor interface (interrupt cause/mask, CPU FIFO), video timing
//! interrupts, the IPC registers that carry IOS requests, DSP/AI, EXI/SI,
//! and the CP/PE registers in front of the `gx` command decoder.
//!
//! Register writes that need memory (DMA, IOS requests, the gather pipe) are
//! queued and carried out by [`Hw::advance`], which the run loop calls every
//! few hundred instructions with the current cycle count.

#![forbid(unsafe_code)]

#[cfg(test)]
mod register_tests;

pub mod audio;
pub mod ax;
#[path = "audio/brstm.rs"]
pub mod brstm;
mod dsp;
mod exi;
mod gx_trace;

use std::collections::{HashMap, VecDeque};

use guest_mem::Mem;
use hle_ios::{Ios, StmButton};

pub use dsp::{Dsp, MailboxSnapshot};
pub use gx_trace::{GxRamWatch, GxTrace};

// Processor-interface interrupt causes.
pub const INT_DI: u32 = 0x4;
pub const INT_SI: u32 = 0x8;
pub const INT_EXI: u32 = 0x10;
pub const INT_AI: u32 = 0x20;
pub const INT_DSP: u32 = 0x40;
pub const INT_VI: u32 = 0x100;
pub const INT_PE_TOKEN: u32 = 0x200;
pub const INT_PE_FINISH: u32 = 0x400;
pub const INT_IPC: u32 = 0x4000;
/// Reset button state (1 = released); a level, not an interrupt.
const INT_RESET_BUTTON: u32 = 0x10000;
/// Hollywood IRQ flag for IPC from IOS to Broadway.
const HW_IRQ_IPC: u32 = 0x4000_0000;
const DI_BASE: u32 = 0x0D00_6000;
const DI_STATUS_OFFSET: u32 = 0x000;
const DI_COVER_OFFSET: u32 = 0x004;
const DI_IMMEDIATE_OFFSET: u32 = 0x020;
const DI_STATUS_REGISTER: u32 = DI_BASE + DI_STATUS_OFFSET;
const DI_COVER_REGISTER: u32 = DI_BASE + DI_COVER_OFFSET;
const DI_IMMEDIATE_REGISTER: u32 = DI_BASE + DI_IMMEDIATE_OFFSET;

/// Bus cycles (the CPU counter) per second.
const CPU_HZ: u64 = 729_000_000;
/// NTSC: 525 lines per frame at 29.97 frames/s (two fields, 59.94 Hz).
const LINES_PER_FRAME: u64 = 525;
pub const CYCLES_PER_LINE: u64 = CPU_HZ * 1001 / (30_000 * LINES_PER_FRAME);

#[derive(Default)]
struct Ipc {
    ppcmsg: u32,
    armmsg: u32,
    x1: bool,
    x2: bool,
    y1: bool,
    y2: bool,
    iy1: bool,
    iy2: bool,
    requests: VecDeque<u32>,
    replies: VecDeque<u32>,
}

impl Ipc {
    fn ctrl(&self) -> u32 {
        (self.iy2 as u32) << 5
            | (self.iy1 as u32) << 4
            | (self.x2 as u32) << 3
            | (self.y1 as u32) << 2
            | (self.y2 as u32) << 1
            | self.x1 as u32
    }
}

/// Non-destructive copy of the Hollywood IPC registers for the lockstep
/// checker (lane DE): the message/control words, the IRQ flag/mask and
/// the generic register map behind the remaining words. Reads of these
/// words in [`Hw::read32`] do not pop anything; it is the paired writes
/// (the control word pushes a request) that must stay shadow-local.
pub struct IpcSnapshot {
    pub ppcmsg: u32,
    pub armmsg: u32,
    pub x1: bool,
    pub x2: bool,
    pub y1: bool,
    pub y2: bool,
    pub iy1: bool,
    pub iy2: bool,
    pub hw_irq_flag: u32,
    pub hw_irq_mask: u32,
    pub hollywood: HashMap<u32, u32>,
}

/// An access to a register this model does not know, kept for the boot report.
#[derive(Clone, Copy)]
pub struct Unknown {
    pub first: u64,
    pub count: u64,
    pub last: u32,
}

pub struct Hw {
    now: u64,
    pub ios: Ios,
    // Processor interface.
    pi_mask: u32,
    pi_regs: [u32; 0x40],
    /// Gather pipe: bytes until a 32-byte burst is complete.
    gather: Vec<u8>,
    /// Bytes written to the gather pipe, and those in bursts already given
    /// to the GP: stream positions for `drops`.
    gather_in: u64,
    gather_out: u64,
    gx_trace: Option<GxTrace>,
    /// Successful staged model replacements since boot, for replay diagnostics.
    pub native_gx_model_replacements: u64,
    /// Successful staged layout replacements since boot, for replay diagnostics.
    pub native_gx_layout_replacements: u64,
    /// Switches of the GX decoder's draw drop ([`Hw::drop_draws`]), at the
    /// stream positions they were made.
    drops: std::collections::VecDeque<(u64, bool)>,
    /// Gather-pipe bursts and EFB pokes, in program order.
    bursts: Vec<Burst>,
    /// GX command decoder fed from the CPU FIFO.
    /// GX decoding, inline or on its own thread (`gx::thread`).
    pub gpu: gx::thread::GpuPort,
    // Hollywood registers (IPC and IRQ at 0x0D000000).
    ipc: Ipc,
    /// Diagnostic counter (not in save states): IOS poll/execute writes to RAM.
    pub ios_writes: u64,
    hw_irq_flag: u32,
    hw_irq_mask: u32,
    hollywood: HashMap<u32, u32>,
    // Video interface.
    vi: [u16; 0x80],
    vi_line: u64,
    pub retraces: u64,
    // CP/PE.
    cp: [u16; 0x40],
    pe: [u16; 0x80],
    pe_token: u16,
    pub pe_finishes: u64,
    // MI, DI, and anything else stored as written.
    other: HashMap<u32, u32>,
    pub dsp: Dsp,
    exi: exi::Exi,
    si: exi::Si,
    /// (address, size, write) -> statistics, in first-seen order.
    pub unknown: Vec<((u32, u32, bool), Unknown)>,
    /// The EFB as the renderer last read it back (640x528 RGBA8, 24-bit
    /// depth), answering CPU peeks.
    pub efb: Option<(Vec<u8>, Vec<u32>)>,
    /// CPU reads of the EFB so far; the frontend keeps `efb` fresh while
    /// this grows.
    pub efb_peeks: u64,
}

/// Work for the GP, in the order the CPU issued it.
enum Burst {
    /// 32 bytes written to the CPU FIFO at a RAM address; `linked`: the GP
    /// reads them too.
    Fifo {
        addr: u32,
        data: [u8; 32],
        linked: bool,
    },
    /// A CPU write to one EFB pixel (colour, or depth when `z`).
    Poke { x: u32, y: u32, value: u32, z: bool },
}

/// The caller-verified offset and bytes of a draw span still in the gather queue.
#[derive(Clone, Copy)]
pub struct StagedFifoDraws<'a> {
    pub start: u64,
    pub bytes: &'a [u8],
}

/// A staged CALL_DL and the caller-verified bytes at its RAM address.
#[derive(Clone, Copy)]
pub struct StagedFifoDisplayList<'a> {
    pub fifo: StagedFifoDraws<'a>,
    pub payload: &'a [u8],
}

/// The complete staged CALL_DL sequence and its verified payloads in FIFO order.
#[derive(Clone, Copy)]
pub struct StagedFifoDisplayLists<'a> {
    pub fifo: StagedFifoDraws<'a>,
    pub payloads: &'a [&'a [u8]],
}

enum StagedModelSpan<'a> {
    Draws(StagedFifoDraws<'a>),
    DisplayLists(StagedFifoDisplayLists<'a>),
    DisplayListsWithSetup(StagedFifoDisplayLists<'a>),
}

/// Physical address with the 0x0D8 mirror and legacy 0x0C006 window folded in.
fn normalize(addr: u32) -> u32 {
    let a = addr & 0x0FFF_FFFF;
    match a >> 20 {
        0x0D8 => a - 0x0080_0000,
        0x0C0 if a >> 12 == 0x0C006 => a + 0x0100_0000,
        _ => a,
    }
}

fn is_disc_word_register(addr: u32) -> bool {
    matches!(
        addr & !3,
        DI_STATUS_REGISTER | DI_COVER_REGISTER | DI_IMMEDIATE_REGISTER
    )
}

impl Hw {
    pub fn new(ios: Ios) -> Self {
        Self {
            now: 0,
            ios,
            pi_mask: 0,
            pi_regs: [0; 0x40],
            gather: Vec::new(),
            gather_in: 0,
            gather_out: 0,
            gx_trace: None,
            native_gx_model_replacements: 0,
            native_gx_layout_replacements: 0,
            drops: Default::default(),
            bursts: Vec::new(),
            gpu: gx::thread::GpuPort::default(),
            ipc: Ipc::default(),
            ios_writes: 0,
            hw_irq_flag: 0,
            hw_irq_mask: 0,
            hollywood: HashMap::new(),
            vi: [0; 0x80],
            vi_line: 0,
            retraces: 0,
            cp: [0; 0x40],
            pe: [0; 0x80],
            pe_token: 0,
            pe_finishes: 0,
            other: HashMap::new(),
            dsp: Dsp::default(),
            exi: exi::Exi::default(),
            si: exi::Si::default(),
            unknown: Vec::new(),
            efb: None,
            efb_peeks: 0,
        }
    }

    fn note_unknown(&mut self, addr: u32, size: u32, write: bool, value: u32) {
        let key = (addr, size, write);
        match self.unknown.iter_mut().find(|e| e.0 == key) {
            Some(e) => {
                e.1.count += 1;
                e.1.last = value;
            }
            None => self.unknown.push((
                key,
                Unknown {
                    first: self.now,
                    count: 1,
                    last: value,
                },
            )),
        }
    }

    /// Set a shared power-on RTC (seconds since 2000) before starting a
    /// lockstep session. Ordinary boots default to the host's clock.
    pub fn set_boot_rtc(&mut self, seconds: u32) {
        self.exi.set_boot_rtc(seconds);
    }

    /// Interrupt causes currently asserted (before the mask).
    pub fn cause(&self) -> u32 {
        let mut c = 0;
        if self.ios.disc_cover_interrupt_pending() {
            c |= INT_DI;
        }
        if self.si.interrupt() {
            c |= INT_SI;
        }
        if self.exi.interrupt() {
            c |= INT_EXI;
        }
        if self.dsp.ai_stream_interrupt() {
            c |= INT_AI;
        }
        if self.dsp.interrupt() {
            c |= INT_DSP;
        }
        if self.vi_interrupt() {
            c |= INT_VI;
        }
        let pe = self.pe[0x0A / 2];
        if pe & 0x5 == 0x5 {
            c |= INT_PE_TOKEN;
        }
        if pe & 0xA == 0xA {
            c |= INT_PE_FINISH;
        }
        if self.hw_irq_flag & self.hw_irq_mask != 0 {
            c |= INT_IPC;
        }
        c
    }

    /// An external interrupt is waiting for MSR[EE].
    pub fn interrupt_pending(&self) -> bool {
        self.cause() & self.pi_mask != 0
    }

    fn vi_interrupt(&self) -> bool {
        (0..4).any(|i| {
            let hi = self.vi[0x30 / 2 + 2 * i];
            hi & 0x8000 != 0 && hi & 0x1000 != 0
        })
    }

    fn update_ipc_irq(&mut self) {
        let i = &self.ipc;
        if (i.y1 && i.iy1) || (i.y2 && i.iy2) {
            self.hw_irq_flag |= HW_IRQ_IPC;
        }
    }

    // ---- 16-bit register files: CP, PE, VI, MI, DSP ----

    fn read16(&mut self, a: u32) -> Option<u16> {
        let off = a & 0xFFF;
        Some(match a >> 12 {
            0x0C000 => match off {
                // Status: GP idle for reads and commands, FIFO below the low watermark.
                0x00 => 0x0E,
                // Read/write distance 0; read pointer = write pointer = PI's.
                0x30 | 0x32 => 0,
                0x34 | 0x38 => (self.pi_regs[0x14 / 4] & 0xFFFF) as u16,
                0x36 | 0x3A => (self.pi_regs[0x14 / 4] >> 16) as u16,
                _ => self.cp[(off / 2) as usize & 0x3F],
            },
            0x0C001 => match off {
                0x0E => self.pe_token,
                _ => self.pe[(off / 2) as usize & 0x7F],
            },
            0x0C002 => match off {
                0x2C => (self.vi_line % LINES_PER_FRAME) as u16 + 1,
                0x2E => ((self.now % CYCLES_PER_LINE) * 858 / CYCLES_PER_LINE) as u16 + 1,
                _ => self.vi[(off / 2) as usize & 0x7F],
            },
            0x0C004 => *self.other.get(&a).unwrap_or(&0) as u16,
            0x0C005 => self.dsp.read16(off & 0x7F),
            _ => return None,
        })
    }

    fn write16(&mut self, a: u32, v: u16) -> bool {
        let off = a & 0xFFF;
        match a >> 12 {
            0x0C000 => self.cp[(off / 2) as usize & 0x3F] = v,
            0x0C001 => {
                if off == 0x0A {
                    // Status bits 2 (token) and 3 (finish) clear on 1.
                    let st = self.pe[5] & 0xC & !(v & 0xC);
                    self.pe[5] = (v & 0x3) | st;
                } else {
                    self.pe[(off / 2) as usize & 0x7F] = v;
                }
            }
            0x0C002 => self.vi[(off / 2) as usize & 0x7F] = v,
            0x0C004 => {
                self.other.insert(a, u32::from(v));
            }
            0x0C005 => self.dsp.write16(off & 0x7F, v),
            _ => return false,
        }
        true
    }

    // ---- 32-bit register files: PI, Hollywood, DI, SI, EXI, AI ----

    fn read32(&mut self, a: u32) -> Option<u32> {
        let off = a & 0xFFF;
        Some(match a >> 12 {
            0x0C003 => match off {
                0x00 => self.cause() | (!self.pi_regs[0] & INT_RESET_BUTTON),
                0x04 => self.pi_mask,
                0x2C => 0x2465_00B1, // Flipper revision
                _ => self.pi_regs[(off / 4) as usize & 0x3F],
            },
            0x0D000 => match off {
                0x00 => self.ipc.ppcmsg,
                0x04 => self.ipc.ctrl(),
                0x08 => self.ipc.armmsg,
                0x30 => self.hw_irq_flag,
                0x34 => self.hw_irq_mask,
                _ => {
                    if !self.hollywood.contains_key(&a) {
                        self.note_unknown(a, 4, false, 0);
                    }
                    *self.hollywood.get(&a).unwrap_or(&0)
                }
            },
            0x0D006 => match off {
                DI_STATUS_OFFSET => self.ios.disc_status_register(),
                DI_COVER_OFFSET => self.ios.disc_cover_register(),
                DI_IMMEDIATE_OFFSET => self.ios.disc_immediate_register(),
                0x400..=0x7FF => self.si.read(off - 0x400),
                0x800..=0xBFF => self.exi.read(off - 0x800),
                0xC00..=0xFFF => self.dsp.ai_read(off - 0xC00, self.now),
                _ => *self.other.get(&a).unwrap_or(&0),
            },
            _ => return None,
        })
    }

    fn write32(&mut self, a: u32, v: u32) -> bool {
        let off = a & 0xFFF;
        match a >> 12 {
            0x0C003 => match off {
                // Causes are levels from the devices; nothing to acknowledge here.
                0x00 => {}
                0x04 => self.pi_mask = v,
                _ => self.pi_regs[(off / 4) as usize & 0x3F] = v,
            },
            0x0D000 => match off {
                0x00 => self.ipc.ppcmsg = v,
                0x04 => {
                    let i = &mut self.ipc;
                    if v & 1 != 0 {
                        i.x1 = true;
                        i.requests.push_back(i.ppcmsg);
                    }
                    if v & 2 != 0 {
                        i.y2 = false;
                    }
                    if v & 4 != 0 {
                        i.y1 = false;
                    }
                    i.x2 = v & 8 != 0;
                    i.iy1 = v & 0x10 != 0;
                    i.iy2 = v & 0x20 != 0;
                    self.update_ipc_irq();
                }
                0x30 => self.hw_irq_flag &= !v,
                0x34 => self.hw_irq_mask = v,
                _ => {
                    self.note_unknown(a, 4, true, v);
                    self.hollywood.insert(a, v);
                }
            },
            0x0D006 => match off {
                DI_STATUS_OFFSET => self.ios.write_disc_status_register(v),
                DI_COVER_OFFSET => self.ios.write_disc_cover_register(v),
                DI_IMMEDIATE_OFFSET => self.ios.write_disc_immediate_register(v),
                0x400..=0x7FF => self.si.write(off - 0x400, v),
                0x800..=0xBFF => self.exi.write(off - 0x800, v),
                0xC00..=0xFFF => self.dsp.ai_write(off - 0xC00, v, self.now),
                _ => {
                    self.other.insert(a, v);
                }
            },
            _ => return false,
        }
        true
    }

    /// Runs queued work up to cycle `now`: gather-pipe data, DMA, IOS
    /// requests and replies, video lines, audio DMA timing.
    pub fn advance(&mut self, now: u64, mem: &mut Mem) {
        self.now = now;
        self.flush_gather(mem);
        self.dsp.advance(now, mem);
        self.exi.now = now;
        self.exi.advance(mem);
        self.run_ipc(mem);
        let line = now / CYCLES_PER_LINE;
        if self.vi_line < line {
            // Count matches in (previous, line] even when a restored clock
            // skips many frames. VCT is one-based and wraps to 1 each frame.
            for i in 0..4 {
                let idx = 0x30 / 2 + 2 * i;
                let hi = self.vi[idx];
                let vct = u64::from(hi & 0x7ff);
                if hi & 0x1000 == 0 || !(1..=LINES_PER_FRAME).contains(&vct) {
                    continue;
                }
                let bias = LINES_PER_FRAME + 1 - vct;
                let hits =
                    (line + bias) / LINES_PER_FRAME - (self.vi_line + bias) / LINES_PER_FRAME;
                if hits != 0 {
                    self.vi[idx] = hi | 0x8000;
                    if i < 2 {
                        self.retraces = self.retraces.wrapping_add(hits);
                    }
                }
            }
            self.vi_line = line;
        }
    }

    /// Copies the DSP mailbox state without popping it (lane DE snapshot).
    pub fn mailbox_snapshot(&self) -> MailboxSnapshot {
        self.dsp.mailbox_snapshot()
    }

    /// Copies the Hollywood IPC registers (lane DE snapshot).
    pub fn ipc_snapshot(&self) -> IpcSnapshot {
        IpcSnapshot {
            ppcmsg: self.ipc.ppcmsg,
            armmsg: self.ipc.armmsg,
            x1: self.ipc.x1,
            x2: self.ipc.x2,
            y1: self.ipc.y1,
            y2: self.ipc.y2,
            iy1: self.ipc.iy1,
            iy2: self.ipc.iy2,
            hw_irq_flag: self.hw_irq_flag,
            hw_irq_mask: self.hw_irq_mask,
            hollywood: self.hollywood.clone(),
        }
    }

    /// Sets the physical Reset level. Returns whether a new press notified IOS.
    pub fn set_reset_button(&mut self, mem: &mut Mem, pressed: bool) -> bool {
        // PI cause is computed. Its backing slot keeps the press state in
        // checkpoints, with zero matching the released level in old states.
        let was_pressed = self.pi_regs[0] & INT_RESET_BUTTON != 0;
        self.pi_regs[0] = if pressed { INT_RESET_BUTTON } else { 0 };
        pressed && !was_pressed && self.queue_stm_button(mem, StmButton::Reset)
    }

    /// Returns whether the simulated Power button notified IOS.
    pub fn press_power_button(&mut self, mem: &mut Mem) -> bool {
        self.queue_stm_button(mem, StmButton::Power)
    }

    fn queue_stm_button(&mut self, mem: &mut Mem, button: StmButton) -> bool {
        let Some(reply) = self.ios.stm_button(mem, button) else {
            return false;
        };
        self.ios_writes += 1;
        self.ipc.replies.push_back(reply);
        true
    }

    fn run_ipc(&mut self, mem: &mut Mem) {
        if self.ios.shutdown_requested() {
            return;
        }
        let done = self.ios.poll(mem, self.now);
        if !done.is_empty() {
            self.ios_writes += done.len() as u64;
        }
        self.ipc.replies.extend(done);
        if self.ipc.y1 || self.ipc.y2 {
            return;
        }
        if let Some(req) = self.ipc.requests.pop_front() {
            // Acknowledge, then run it; the reply follows once the ack is cleared.
            self.ipc.x1 = false;
            self.ipc.armmsg = req;
            self.ipc.y2 = true;
            self.ios_writes += 1;
            if self.ios.execute(mem, req) {
                self.ipc.replies.push_back(req);
            }
        } else if let Some(rep) = self.ipc.replies.pop_front() {
            self.ipc.armmsg = rep;
            self.ipc.y1 = true;
            self.ios.ipc_reply_posted(rep);
        }
        self.update_ipc_irq();
    }

    /// The CPU FIFO in RAM (PI's base and end), as cached virtual addresses.
    /// Gather-pipe bursts reach it only when `advance` runs, so a check made
    /// right after a call must not compare it.
    pub fn cpu_fifo(&self) -> (u32, u32) {
        let (base, end) = (
            self.pi_regs[0x0C / 4] & 0x1FFF_FFE0,
            self.pi_regs[0x10 / 4] & 0x1FFF_FFE0,
        );
        (base | 0x8000_0000, end.max(base) | 0x8000_0000)
    }

    /// A gather-pipe write: every 32 bytes form a burst to the CPU FIFO in
    /// RAM at PI's write pointer, which advances (and wraps) right away so the
    /// guest sees consistent pointers; the copy happens in `advance`.
    fn gather_write(&mut self, bytes: &[u8]) {
        self.gather_in += bytes.len() as u64;
        self.gather.extend_from_slice(bytes);
        while self.gather.len() >= 32 {
            let burst: [u8; 32] = self.gather[..32].try_into().unwrap();
            self.gather.drain(..32);
            let (base, end) = (
                self.pi_regs[0x0C / 4] & 0x1FFF_FFE0,
                self.pi_regs[0x10 / 4] & 0x1FFF_FFE0,
            );
            let wp = self.pi_regs[0x14 / 4] & 0x1FFF_FFE0;
            // CP control bit 4: the GP reads what the CPU writes (not when
            // the CPU is recording a display list).
            let linked = self.cp[1] & 0x10 != 0;
            self.bursts.push(Burst::Fifo {
                addr: wp,
                data: burst,
                linked,
            });
            let next = wp + 32;
            self.pi_regs[0x14 / 4] = if next >= end && base < end {
                base
            } else {
                next
            };
        }
    }

    fn flush_gather(&mut self, mem: &mut Mem) {
        if self.bursts.is_empty() {
            return;
        }
        // Taken out while the GPU reads them, then put back emptied: a new
        // vector every slice cost an allocation and its regrowth.
        let mut bursts = std::mem::take(&mut self.bursts);
        let mut events = Vec::new();
        for b in &bursts {
            match *b {
                Burst::Fifo {
                    addr,
                    ref data,
                    linked,
                } => {
                    let start = self.publish_fifo_burst(mem, addr, linked, data);
                    // Fed in pieces at the draw-drop switches inside it.
                    let mut from = 0;
                    while let Some(&(at, on)) = self.drops.front().filter(|d| d.0 < start + 32) {
                        let cut = at.saturating_sub(start) as usize;
                        if linked && cut > from {
                            self.feed_gx_fifo(
                                &data[from..cut],
                                mem,
                                &mut events,
                                start + from as u64,
                            );
                        }
                        from = from.max(cut);
                        if let Some(trace) = self.gx_trace.as_mut() {
                            trace.record(format_args!("drop offset={at} enabled={}", u8::from(on)));
                        }
                        self.gpu.set_drop(on);
                        self.drops.pop_front();
                    }
                    if linked && from < 32 {
                        self.feed_gx_fifo(&data[from..], mem, &mut events, start + from as u64);
                    }
                }
                Burst::Poke { x, y, value, z } => {
                    if let Some(trace) = self.gx_trace.as_mut() {
                        trace.record(format_args!(
                            "poke offset={} x={x} y={y} value={value:08x} depth={}",
                            self.gather_out,
                            u8::from(z)
                        ));
                    }
                    self.gpu.poke(x, y, value, z);
                }
            }
        }
        bursts.clear();
        self.bursts = bursts;
        for e in events {
            match e {
                gx::Event::Finish => {
                    self.pe[5] |= 0x8;
                    self.pe_finishes += 1;
                }
                gx::Event::TokenInt(t) => {
                    self.pe_token = t;
                    self.pe[5] |= 0x4;
                }
                gx::Event::Token(t) => self.pe_token = t,
            }
        }
    }

    fn publish_fifo_burst(
        &mut self,
        mem: &mut Mem,
        addr: u32,
        linked: bool,
        data: &[u8; 32],
    ) -> u64 {
        if let Some(dest) = mem.ram_mut(addr, data.len()) {
            dest.copy_from_slice(data);
        }
        let start = self.gather_out;
        self.gather_out += data.len() as u64;
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.burst(start, addr, linked, data);
        }
        start
    }

    fn feed_gx_fifo(&mut self, bytes: &[u8], mem: &Mem, events: &mut Vec<gx::Event>, offset: u64) {
        if let Some(trace) = self.gx_trace.as_mut().filter(|trace| trace.is_active()) {
            self.gpu
                .feed_with_memory_reads(bytes, mem, events, offset, |fifo_end, read| {
                    trace.memory_read(fifo_end, read);
                });
        } else {
            self.gpu.feed(bytes, mem, events);
        }
    }

    /// Submits a host model after earlier FIFO bursts and EFB pokes, using
    /// the normal drain without advancing hardware time. A partial 32-byte
    /// gather stays pending until the guest completes the burst.
    pub fn submit_opaque_draws(
        &mut self,
        mem: &mut Mem,
        plan: &gx::brres::OpaqueDrawPlan<'_>,
        pose: &gx::brres::OpaquePose<'_>,
        materials: &[Option<gx::brres::OpaqueMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<(), gx::thread::HostPortError> {
        if !self.drain_host_fifo(mem)? {
            return Err(gx::thread::HostPortError::Injection(
                gx::brres::OpaqueInjectError::IncompleteFifo,
            ));
        }
        self.gpu
            .submit_opaque_draws(plan, pose, materials, scissor)?;
        self.trace_host_draw();
        Ok(())
    }

    /// Replaces every queued linked FIFO burst when the offset and bytes
    /// match a span of triangle-list packets and padding. Partial gathers
    /// and queued draw switches decline. The caller verifies the replacement
    /// against the guest draw and establishes that earlier GPU work is
    /// independent of writes to these FIFO RAM destinations.
    /// An unsupported span or a failed submission leaves the guest packets
    /// available to the normal drain. Success writes the original FIFO bytes
    /// to RAM and advances the same FIFO offsets without advancing hardware time.
    pub fn replace_staged_model_draws(
        &mut self,
        mem: &mut Mem,
        expected: StagedFifoDraws<'_>,
        plan: &gx::brres::ModelDrawPlan<'_>,
        pose: &gx::brres::ModelDrawPose<'_>,
        materials: &[Option<gx::brres::ModelDrawMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<bool, gx::thread::HostPortError> {
        self.replace_staged_model_span(
            mem,
            StagedModelSpan::Draws(expected),
            plan,
            pose,
            materials,
            scissor,
        )
    }

    /// Replaces a matched queue of linked FIFO bursts with one loaded picture.
    /// The span must contain one VAT0 triangle list with six literal facepoints
    /// and alignment NOPs. The caller verifies the picture's equivalence and
    /// independence from earlier work reading the queued FIFO RAM destinations.
    /// Success publishes the original bytes to FIFO RAM and advances the
    /// drained stream offset. A decline or error leaves those bytes queued.
    pub fn replace_staged_rlyt_layout(
        &mut self,
        mem: &mut Mem,
        expected: StagedFifoDraws<'_>,
        layout: &gx::host_rlyt::LoadedPictureLayout,
        pixels: gx::Rect,
        scissor: gx::Rect,
        depth: f32,
    ) -> Result<bool, gx::thread::HostPortError> {
        if !self.staged_fifo_matches(mem, expected)
            || !self
                .gpu
                .replace_pure_rlyt_fifo(expected.bytes, layout, pixels, scissor, depth)?
        {
            return Ok(false);
        }
        self.publish_staged_fifo(mem);
        self.native_gx_layout_replacements += 1;
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.record(format_args!(
                "replace-rlyt start={} end={}",
                expected.start, self.gather_out
            ));
        }
        self.trace_host_draw();
        Ok(true)
    }

    /// Replaces one staged CALL_DL whose current RAM payload exactly matches
    /// the caller's witness. The list itself must contain only triangle lists
    /// and NOP padding. FIFO writes must leave its RAM range intact, including
    /// when the call and the FIFO use different aliases of the same bytes.
    /// The same caller obligations as [Self::replace_staged_model_draws] apply.
    pub fn replace_staged_model_display_list(
        &mut self,
        mem: &mut Mem,
        expected: StagedFifoDisplayList<'_>,
        plan: &gx::brres::ModelDrawPlan<'_>,
        pose: &gx::brres::ModelDrawPose<'_>,
        materials: &[Option<gx::brres::ModelDrawMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<bool, gx::thread::HostPortError> {
        self.replace_staged_model_display_lists(
            mem,
            StagedFifoDisplayLists {
                fifo: expected.fifo,
                payloads: &[expected.payload],
            },
            plan,
            pose,
            materials,
            scissor,
        )
    }

    /// Replaces a staged sequence of CALL_DL commands with NOP padding.
    /// Every payload must match its live RAM bytes and contain complete
    /// triangle-list commands. Any alias between a payload and a staged FIFO
    /// write declines the whole sequence. The same caller obligations as
    /// [Self::replace_staged_model_draws] apply.
    pub fn replace_staged_model_display_lists(
        &mut self,
        mem: &mut Mem,
        expected: StagedFifoDisplayLists<'_>,
        plan: &gx::brres::ModelDrawPlan<'_>,
        pose: &gx::brres::ModelDrawPose<'_>,
        materials: &[Option<gx::brres::ModelDrawMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<bool, gx::thread::HostPortError> {
        self.replace_staged_model_span(
            mem,
            StagedModelSpan::DisplayLists(expected),
            plan,
            pose,
            materials,
            scissor,
        )
    }

    /// Replaces a staged list sequence while preserving its direct vertex,
    /// position matrix and raster setup for later FIFO packets. Each live list
    /// must contain only eligible setup writes or only complete triangles
    /// under the setup at its call. At least one primitive list is required.
    /// VAT0 strips require exact authored bytes and indexed formats for the
    /// whole visible model pass.
    /// The same caller obligations as [Self::replace_staged_model_draws] apply.
    pub fn replace_staged_model_display_lists_with_setup(
        &mut self,
        mem: &mut Mem,
        expected: StagedFifoDisplayLists<'_>,
        plan: &gx::brres::ModelDrawPlan<'_>,
        pose: &gx::brres::ModelDrawPose<'_>,
        materials: &[Option<gx::brres::ModelDrawMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<bool, gx::thread::HostPortError> {
        self.replace_staged_model_span(
            mem,
            StagedModelSpan::DisplayListsWithSetup(expected),
            plan,
            pose,
            materials,
            scissor,
        )
    }

    fn replace_staged_model_span(
        &mut self,
        mem: &mut Mem,
        witness: StagedModelSpan<'_>,
        plan: &gx::brres::ModelDrawPlan<'_>,
        pose: &gx::brres::ModelDrawPose<'_>,
        materials: &[Option<gx::brres::ModelDrawMaterial<'_>>],
        scissor: gx::Rect,
    ) -> Result<bool, gx::thread::HostPortError> {
        let (expected, lists, preserve_setup) = match witness {
            StagedModelSpan::Draws(fifo) => (fifo, None, false),
            StagedModelSpan::DisplayLists(StagedFifoDisplayLists { fifo, payloads })
            | StagedModelSpan::DisplayListsWithSetup(StagedFifoDisplayLists { fifo, payloads }) => {
                (
                    fifo,
                    Some(payloads),
                    matches!(witness, StagedModelSpan::DisplayListsWithSetup(_)),
                )
            }
        };
        if !self.staged_fifo_matches(mem, expected) {
            return Ok(false);
        }
        let setup;
        let pure_calls;
        let (calls, setup) = if let Some(payloads) = lists {
            let result = if preserve_setup {
                let Some(parsed) =
                    gx::host_draw::DisplayListSequence::parse(expected.bytes, payloads.len())
                else {
                    return Ok(false);
                };
                setup = parsed;
                (setup.calls(), Some(&setup))
            } else {
                let Some(parsed) =
                    gx::host_draw::display_list_calls(expected.bytes, payloads.len())
                else {
                    return Ok(false);
                };
                pure_calls = parsed;
                (pure_calls.as_slice(), None)
            };
            for (&(addr, size), &payload) in result.0.iter().zip(payloads) {
                if size != payload.len() {
                    return Ok(false);
                }
                let Some(live) = mem.ram(addr, size) else {
                    return Ok(false);
                };
                if live != payload || self.fifo_writes_overlap(mem, live) {
                    return Ok(false);
                }
            }
            result
        } else {
            (&[][..], None)
        };
        let spans = lists.unwrap_or_else(|| std::slice::from_ref(&expected.bytes));
        let replaced = if let Some(setup) = setup {
            self.gpu
                .replace_model_fifo_with_setup(mem, setup, spans, plan, pose, materials, scissor)?
        } else {
            self.gpu
                .replace_pure_model_fifo_spans(spans, plan, pose, materials, scissor)?
        };
        if !replaced {
            return Ok(false);
        }

        self.publish_staged_fifo(mem);
        self.native_gx_model_replacements += 1;
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.record(format_args!(
                "replace-model start={} end={}",
                expected.start, self.gather_out
            ));
            for &(addr, size) in calls {
                trace.record(format_args!(
                    "replace-model-list addr={addr:08x} size={size}"
                ));
            }
        }
        self.trace_host_draw();
        Ok(true)
    }

    fn staged_fifo_matches(&self, mem: &Mem, expected: StagedFifoDraws<'_>) -> bool {
        let (expected_bursts, partial) = expected.bytes.as_chunks::<32>();
        expected.start == self.gather_out
            && !expected_bursts.is_empty()
            && expected_bursts.len() == self.bursts.len()
            && partial.is_empty()
            && self.gather.is_empty()
            && self.drops.is_empty()
            && self
                .bursts
                .iter()
                .zip(expected_bursts)
                .all(|(burst, expected)| {
                    matches!(burst, Burst::Fifo { addr, data, linked: true }
                    if data == expected && mem.ram(*addr, data.len()).is_some())
                })
    }

    fn publish_staged_fifo(&mut self, mem: &mut Mem) {
        let mut bursts = std::mem::take(&mut self.bursts);
        for burst in &bursts {
            let Burst::Fifo { addr, data, linked } = burst else {
                unreachable!("validated linked FIFO burst");
            };
            self.publish_fifo_burst(mem, *addr, *linked, data);
        }
        bursts.clear();
        self.bursts = bursts;
    }

    fn fifo_writes_overlap(&self, mem: &Mem, list: &[u8]) -> bool {
        let list = list.as_ptr_range();
        self.bursts.iter().any(|burst| {
            let Burst::Fifo { addr, data, .. } = burst else {
                return true;
            };
            mem.ram(*addr, data.len()).is_none_or(|destination| {
                let destination = destination.as_ptr_range();
                // RAM slices resolve both cached and uncached addresses.
                list.start.addr() < destination.end.addr()
                    && destination.start.addr() < list.end.addr()
            })
        })
    }

    /// Inserts a prepared archive layout after earlier FIFO bursts and EFB
    /// pokes, without advancing hardware time. An incomplete gather or GX
    /// command stays pending, so the guest can still issue the original draw.
    /// Returns false when the layout contributes no draws.
    pub fn submit_rlyt_layout(
        &mut self,
        mem: &mut Mem,
        layout: &gx::host_rlyt::LoadedPictureLayout,
        pixels: gx::Rect,
        scissor: gx::Rect,
        depth: f32,
    ) -> Result<bool, gx::thread::HostPortError> {
        if !self.drain_host_fifo(mem)? {
            return Err(gx::thread::HostPortError::LayoutInsert(
                gx::host_draw::HostInsertError::IncompleteFifo,
            ));
        }
        let submitted = self
            .gpu
            .submit_rlyt_layout(layout, pixels, scissor, depth)?;
        if submitted {
            self.trace_host_draw();
        }
        Ok(submitted)
    }

    fn drain_host_fifo(&mut self, mem: &mut Mem) -> Result<bool, gx::thread::HostPortError> {
        self.gpu.host_work_ready()?;
        self.flush_gather(mem);
        Ok(self.gather.is_empty())
    }

    fn trace_host_draw(&mut self) {
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.record(format_args!("host-draw offset={}", self.gather_out));
        }
    }

    pub fn set_gx_trace(&mut self, trace: GxTrace) {
        self.gx_trace = Some(trace);
    }

    pub fn begin_gx_trace_field(&mut self, field: u64, cycle: u64) {
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.begin(field, cycle, self.gather_in, self.gather_out);
        }
    }

    pub fn finish_gx_trace_field(&mut self, cycle: u64, complete: bool) -> std::io::Result<()> {
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.finish(cycle, self.gather_in, self.gather_out, complete)?;
        }
        Ok(())
    }

    pub fn trace_gx_pc(&mut self, cycle: u64, steps: u64, pc: u32, lr: u32, args: &[u32]) {
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.record(format_args!(
                "pc cycle={cycle} steps={steps} at={pc:08x} lr={lr:08x} written={} drained={} args={args:08x?}",
                self.gather_in, self.gather_out
            ));
        }
    }

    pub fn trace_gx_pc_ram(&mut self, pc: u32, gprs: &[u32; 32], mem: &Mem) {
        if let Some(trace) = self.gx_trace.as_mut() {
            trace.capture_ram(pc, gprs, mem);
        }
    }

    /// From the bytes written to the gather pipe so far on, the GX decoder
    /// drops draws (`on`) or draws them again: a switch in the command
    /// stream, at the point the CPU has reached (the GX thread decodes
    /// later). Guest memory never sees it.
    pub fn drop_draws(&mut self, on: bool) {
        self.drops.push_back((self.gather_in, on));
    }

    /// A CPU read of the EFB window (physical 0x08000000): x in bits 2..11,
    /// y in bits 12..21, depth when bit 22 is set. Colour reads as
    /// 0xAARRGGBB. Answered from the last snapshot.
    fn efb_peek(&mut self, a: u32) -> u32 {
        self.efb_peeks += 1;
        let (x, y) = (((a >> 2) & 0x3FF) as usize, ((a >> 12) & 0x3FF) as usize);
        let Some((color, depth)) = &self.efb else {
            return 0;
        };
        let i = y.min(527) * 640 + x.min(639);
        if a & (1 << 22) != 0 {
            depth[i]
        } else {
            let p = &color[4 * i..4 * i + 4];
            u32::from_be_bytes([p[3], p[0], p[1], p[2]])
        }
    }

    /// Physical address of the XFB the video interface scans out (top
    /// field, VI register 0x1C).
    /// The video interface shows a picture: VISetBlack sets the active lines
    /// (VTR's ACV) to zero while the screen is black, as before the game
    /// first sets up the video.
    pub fn display_on(&self) -> bool {
        (self.vi[0] >> 4) & 0x3FF != 0
    }

    pub fn xfb_addr(&self) -> u32 {
        let v = u32::from(self.vi[0x1C / 2]) << 16 | u32::from(self.vi[0x1E / 2]);
        if v & (1 << 28) != 0 {
            (v & 0xFF_FFFF) << 5
        } else {
            v & 0xFF_FFFF
        }
    }
}

/// `Mmio` for [`Mem`]: shares the [`Hw`] with the run loop.
pub struct HwPort(pub std::rc::Rc<std::cell::RefCell<Hw>>);

impl guest_mem::Mmio for HwPort {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        if !matches!(size, 1 | 2 | 4) {
            return 0;
        }
        let mut hw = self.0.borrow_mut();
        let a = normalize(addr);
        if a >> 24 == 0x08 {
            return hw.efb_peek(a);
        }
        let is16 = matches!(a >> 12, 0x0C000 | 0x0C001 | 0x0C002 | 0x0C004 | 0x0C005);
        let v = if size != 4 && is_disc_word_register(a) {
            None
        } else if is16 {
            match size {
                4 => hw
                    .read16(a)
                    .map(|h| (u32::from(h) << 16) | u32::from(hw.read16(a + 2).unwrap_or(0))),
                2 => hw.read16(a).map(u32::from),
                _ => hw
                    .read16(a & !1)
                    .map(|h| u32::from(if a & 1 == 0 { h >> 8 } else { h & 0xFF })),
            }
        } else {
            hw.read32(a & !3).map(|w| match size {
                4 => w,
                2 => (w >> (16 - 8 * (a & 2))) & 0xFFFF,
                _ => (w >> (24 - 8 * (a & 3))) & 0xFF,
            })
        };
        match v {
            Some(v) => v,
            None => {
                hw.note_unknown(a, size, false, 0);
                0
            }
        }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        if !matches!(size, 1 | 2 | 4) {
            return;
        }
        let mut hw = self.0.borrow_mut();
        let a = normalize(addr);
        if a >> 12 == 0x0C008 {
            // Gather pipe: bytes in program order.
            hw.gather_write(&value.to_be_bytes()[4 - size as usize..]);
            return;
        }
        if a >> 24 == 0x08 {
            let (x, y) = ((a >> 2) & 0x3FF, (a >> 12) & 0x3FF);
            hw.bursts.push(Burst::Poke {
                x,
                y,
                value,
                z: a & (1 << 22) != 0,
            });
            return;
        }
        let is16 = matches!(a >> 12, 0x0C000 | 0x0C001 | 0x0C002 | 0x0C004 | 0x0C005);
        // DI registers accept word writes. A narrower read-modify-write could clear the cover latch.
        let ok = if size != 4 && is_disc_word_register(a) {
            false
        } else if is16 {
            match size {
                4 => hw.write16(a, (value >> 16) as u16) && hw.write16(a + 2, value as u16),
                2 => hw.write16(a, value as u16),
                _ => {
                    let old = hw.read16(a & !1).unwrap_or(0);
                    let v = if a & 1 == 0 {
                        (old & 0xFF) | (value as u16) << 8
                    } else {
                        (old & 0xFF00) | (value as u16 & 0xFF)
                    };
                    hw.write16(a & !1, v)
                }
            }
        } else if size == 4 {
            hw.write32(a, value)
        } else {
            let old = hw.read32(a & !3).unwrap_or(0);
            let shift = if size == 2 {
                16 - 8 * (a & 2)
            } else {
                24 - 8 * (a & 3)
            };
            let mask = if size == 2 { 0xFFFF } else { 0xFF } << shift;
            hw.write32(a & !3, (old & !mask) | ((value << shift) & mask))
        };
        if !ok {
            hw.note_unknown(a, size, true, value);
        }
    }
}

use guest_mem::snap::{Snap, Snapshot};

impl Snapshot for Ipc {
    fn snap(&mut self, s: &mut Snap) {
        guest_mem::snap!(s; self.ppcmsg, self.armmsg, self.x1, self.x2, self.y1, self.y2, self.iy1, self.iy2, self.requests, self.replies);
    }
}

impl Default for Burst {
    fn default() -> Self {
        Burst::Poke {
            x: 0,
            y: 0,
            value: 0,
            z: false,
        }
    }
}

impl Snapshot for Burst {
    fn snap(&mut self, s: &mut Snap) {
        let mut fifo = matches!(self, Burst::Fifo { .. });
        fifo.snap(s);
        if s.loading() {
            *self = if fifo {
                Burst::Fifo {
                    addr: 0,
                    data: [0; 32],
                    linked: false,
                }
            } else {
                Burst::default()
            };
        }
        match self {
            Burst::Fifo { addr, data, linked } => guest_mem::snap!(s; *addr, *data, *linked),
            Burst::Poke { x, y, value, z } => guest_mem::snap!(s; *x, *y, *value, *z),
        }
    }
}

/// Everything but host-side state: the register-access statistics
/// (`unknown`) and the renderer's EFB for CPU peeks (`efb`, `efb_peeks`).
/// GX is saved by its port: the scanner, and the decoder's registers.
impl Snapshot for Hw {
    fn snap(&mut self, s: &mut Snap) {
        s.tag(b"HW  ");
        guest_mem::snap!(s; self.now, self.ios, self.pi_mask, self.pi_regs, self.gather, self.bursts, self.gpu, self.ipc, self.hw_irq_flag, self.hw_irq_mask, self.hollywood, self.vi, self.vi_line, self.retraces, self.cp, self.pe, self.pe_token, self.pe_finishes, self.other, self.dsp, self.exi, self.si);
        if s.loading() {
            // Stream positions start again from the loaded bursts, with
            // nothing dropped.
            let queued = self
                .bursts
                .iter()
                .filter(|b| matches!(b, Burst::Fifo { .. }))
                .count() as u64;
            (self.gather_out, self.gather_in) = (0, 32 * queued + self.gather.len() as u64);
            if let Some(trace) = self.gx_trace.as_mut() {
                trace.reset(self.gather_in);
            }
            self.drops.clear();
            self.gpu.set_drop(false);
        }
    }
}
