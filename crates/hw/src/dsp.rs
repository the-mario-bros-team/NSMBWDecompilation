//! DSP interface (`0xCC005000`, 16-bit registers) and the audio interface
//! (`0xCD006C00`). Mailboxes answer the boot handshakes, ARAM DMA copies (on
//! the Wii, "ARAM" addresses land in MEM2, as in Dolphin), command lists run
//! on the host AX mixer (`ax`), and the AI DMA plays the frames it writes:
//! each finished block's samples go to [`Dsp::drain_audio`] for the host, at the
//! real cadence, so the game's audio thread runs as on hardware.

use std::collections::VecDeque;

use guest_mem::Mem;

use crate::ax::{Ax, MAX_COMPRESSOR_RELEASE};

const CSR_RES: u16 = 0x0001;
const CSR_HALT: u16 = 0x0004;
const CSR_AIDINT: u16 = 0x0008;
const CSR_AIDINTMSK: u16 = 0x0010;
const CSR_ARINT: u16 = 0x0020;
const CSR_ARINTMSK: u16 = 0x0040;
const CSR_DSPINT: u16 = 0x0080;
const CSR_DSPINTMSK: u16 = 0x0100;
const CSR_ARAM_BUSY: u16 = 0x0200;
const CSR_INITCODE: u16 = 0x0400;
const CSR_INIT: u16 = 0x0800;
/// Interrupt status bits, cleared by writing 1.
const CSR_INTS: u16 = CSR_AIDINT | CSR_ARINT | CSR_DSPINT;
const AI_DMA_PLAY: u16 = 0x8000;
const AI_DMA_SOURCE_MASK: u32 = 0x1FFF_FFE0;
const AI_DMA_BURST: usize = 32;
const AI_DMA_MAX_COUNT: u16 = 0x7fff;
const AI_DMA_MAX_BYTES: usize = AI_DMA_MAX_COUNT as usize * AI_DMA_BURST;
/// Mail the DSP boot ROM sends after it is released from halt.
pub const MAIL_ROM_READY: u32 = 0x8071_FEED;
const MAIL_INIT_READY: u32 = 0x8054_4348;
/// Roughly 130 Wii time-base ticks at 12 CPU cycles per tick.
const INIT_CODE_CYCLES: u64 = 130 * 12;
/// Task boot: the CPU sends five (command, value) pairs, then the task's
/// microcode sends this once running.
pub const MAIL_TASK_INIT: u32 = 0xDCD1_0000;
const MAIL_RESUMED: u32 = 0xDCD1_0001;
/// The AX microcode yields after each command list.
const MAIL_YIELD: u32 = 0xDCD1_0002;
const MAIL_SYNC: u32 = 0xDCD1_0004;
// CPU -> DSP requests understood by the task framework.
const REQ_RESUME: u32 = 0xCDD1_0000;
const REQ_NEW_UCODE: u32 = 0xCDD1_0001;
const REQ_RETURN_TO_ROM: u32 = 0xCDD1_0002;
const REQ_CONTINUE: u32 = 0xCDD1_0003;
const TASK_UPLOAD_WORDS: usize = 10;
/// `0xBABE<count>` gives the number of 16-bit words before the list address.
const REQ_CMDLIST: u32 = 0xBABE_0000;
/// Cycles between a command list and the yield mail (Dolphin: games need >= 814).
const AX_LATENCY: u64 = 2000;
/// ARAM DMA completion delay for each aligned 32-byte burst.
const ARAM_BURST_CYCLES: u64 = 246;

/// Contiguous interleaved left/right PCM at one AI DMA sample rate.
pub struct AudioBatch {
    pub rate: u32,
    pub samples: Vec<i16>,
}

// One second in units that represent both 32 and 48 kHz frame durations.
const AUDIO_QUEUE_TICKS: usize = 96_000;

#[derive(Default)]
struct AramDma {
    source: u32,
    destination: u32,
    bytes: u32,
    deadline: u64,
    copy_pending: bool,
}

impl guest_mem::snap::Snapshot for AramDma {
    fn snap(&mut self, s: &mut guest_mem::snap::Snap) {
        guest_mem::snap!(s; self.source, self.destination, self.bytes, self.deadline, self.copy_pending);
    }
}

/// Non-destructive copy of the CPU-facing mailbox for the lockstep
/// checker (lane DE): queued mail words in order (deadlines/`now`
/// carried so the checker can apply its own visibility rule), the
/// consumed-mail latch the low-half read falls back to, the register
/// file and the CSR state the control read is computed from.
pub struct MailboxSnapshot {
    pub queue: VecDeque<u32>,
    pub consumed_mail: u32,
    pub regs: [u16; 0x40],
    pub csr: u16,
    pub init_code_until: Option<u64>,
    pub now: u64,
}

pub struct Dsp {
    regs: [u16; 0x40],
    csr: u16,
    /// (mail, raises DSPINT, visible from cycle).
    to_cpu: VecDeque<(u32, bool, u64)>,
    /// Payload left in the CPU-facing mailbox after a low-half read.
    consumed_mail: u32,
    now: u64,
    /// Power-on or reset starts the ROM when the DSP can run.
    rom_start_pending: bool,
    /// Halted SDK bootstrap, pending until code load and halt release.
    init_code_until: Option<u64>,
    /// Mail the CPU sent, most recent last (for diagnostics and the boot state).
    pub from_cpu: Vec<u32>,
    /// Mails left in a ROM boot or a queued task upload.
    upload_left: usize,
    /// The queued successor is still eligible for a fresh AX mix.
    fresh_task_upload: bool,
    /// The current task accepted a continuation and now expects a command list.
    task_continued: bool,
    cmdlist_next: bool,
    cmdlist_words: Option<u16>,
    pub command_lists: u64,
    /// A command list to run at the next `advance`.
    frame_pending: Option<u32>,
    frame_words: Option<u16>,
    /// The AX microcode, on the host.
    pub ax: Ax,
    aram_dma: Option<AramDma>,
    /// AI DMA: next time a block "finishes", in cycles; 0 when stopped.
    ai_next: u64,
    /// The zero-based DMA count latched when the CPU clears PLAY.
    ai_stopped_blocks_left: u16,
    /// The current block's address and byte length, including a pending start.
    ai_block: (u32, u32),
    /// The sample rate that determined this block's duration.
    ai_block_rate: u32,
    /// Next 32-byte read from the active descriptor, or zero when unscheduled.
    ai_burst_at: u64,
    /// Bytes already transferred from the active descriptor.
    ai_captured: Vec<u8>,
    pub ai_blocks: u64,
    audio: VecDeque<AudioBatch>,
    audio_ticks: usize,
    audio_rate: u32,
    // Audio interface (0xCD006C00).
    aicr: u32,
    ai_regs: [u32; 4],
    scnt_base: u32,
    scnt_since: u64,
}

impl Default for Dsp {
    fn default() -> Self {
        Self {
            regs: [0; 0x40],
            csr: CSR_HALT,
            to_cpu: VecDeque::new(),
            consumed_mail: 0,
            now: 0,
            rom_start_pending: true,
            init_code_until: None,
            from_cpu: Vec::new(),
            upload_left: 0,
            fresh_task_upload: false,
            task_continued: false,
            cmdlist_next: false,
            cmdlist_words: None,
            command_lists: 0,
            frame_pending: None,
            frame_words: None,
            ax: Ax::default(),
            aram_dma: None,
            ai_next: 0,
            ai_stopped_blocks_left: 0,
            ai_block: (0, 0),
            ai_block_rate: 48_000,
            ai_burst_at: 0,
            ai_captured: Vec::new(),
            ai_blocks: 0,
            audio: VecDeque::new(),
            audio_ticks: 0,
            audio_rate: 32_000,
            aicr: 0,
            ai_regs: [0; 4],
            scnt_base: 0,
            scnt_since: 0,
        }
    }
}

/// Bus cycles (the CPU counter) per second.
const CPU_HZ: u64 = 729_000_000;
const AI_STREAM_PLAY: u32 = 0x1;
const AI_STREAM_48K: u32 = 0x2;
const AI_STREAM_IRQ_MASK: u32 = 0x4;
const AI_STREAM_IRQ: u32 = 0x8;
const AI_STREAM_IRQ_HOLD: u32 = 0x10;

impl Dsp {
    /// Copies the mailbox state without popping it (lane DE snapshot):
    /// the peek [`Dsp::read16`] at `0x04` cannot supply the low half, so
    /// the checker needs the queue itself.
    pub fn mailbox_snapshot(&self) -> MailboxSnapshot {
        MailboxSnapshot {
            queue: self.to_cpu.iter().map(|m| m.0).collect(),
            consumed_mail: self.consumed_mail,
            regs: self.regs,
            csr: self.csr,
            init_code_until: self.init_code_until,
            now: self.now,
        }
    }

    pub fn read16(&mut self, off: u32) -> u16 {
        match off {
            0x00 => self.regs[0] & 0x7FFF,
            0x04 => {
                let mail = self
                    .visible_mail()
                    .map_or(self.consumed_mail, |m| m | 0x8000_0000);
                (mail >> 16) as u16
            }
            0x06 => {
                if let Some(m) = self.visible_mail() {
                    self.to_cpu.pop_front();
                    self.consumed_mail = m & 0x7FFF_FFFF;
                }
                self.consumed_mail as u16
            }
            0x0A => {
                let busy = self.init_code_until.is_some_and(|end| self.now < end);
                self.csr | if busy { CSR_INITCODE } else { 0 }
            }
            // Legacy checkpoints can contain the original unmasked register words.
            0x30 => self.regs[0x30 / 2] & (AI_DMA_SOURCE_MASK >> 16) as u16,
            0x32 => self.regs[0x32 / 2] & AI_DMA_SOURCE_MASK as u16,
            0x3A => self.ai_dma_blocks_left(),
            _ => self.regs[(off / 2) as usize & 0x3F],
        }
    }

    pub fn write16(&mut self, off: u32, v: u16) {
        let previous = std::mem::replace(&mut self.regs[(off / 2) as usize & 0x3F], v);
        match off {
            0x02 => {
                let mail = (u32::from(self.regs[0]) << 16) | u32::from(v);
                self.mail_from_cpu(mail);
            }
            0x0A => {
                let was_halted = self.csr & CSR_HALT != 0;
                let armed = self.csr & (CSR_HALT | CSR_INIT) == (CSR_HALT | CSR_INIT);
                let ints = (self.csr & CSR_INTS) & !(v & CSR_INTS);
                let aram_busy = self.csr & CSR_ARAM_BUSY;
                self.csr =
                    (v & !(CSR_INTS | CSR_RES | CSR_ARAM_BUSY | CSR_INITCODE)) | ints | aram_busy;
                if v & CSR_RES != 0 {
                    // The boot ROM takes over from AX. Cancel any work the
                    // hardware poll has not executed yet.
                    self.reset_task();
                    self.regs[0x36 / 2] = 0;
                    self.ai_stopped_blocks_left = 0;
                    self.stop_ai_dma();
                } else if armed && self.csr & (CSR_HALT | CSR_INIT) == CSR_HALT {
                    self.to_cpu.clear();
                    // As elsewhere in DSP MMIO, the last hardware poll is the clock.
                    self.init_code_until = Some(self.now.saturating_add(INIT_CODE_CYCLES));
                }
                if self.csr & CSR_HALT == 0 && (was_halted || v & CSR_RES != 0) {
                    if self.init_code_until.is_some() {
                        self.finish_bootstrap();
                    } else {
                        self.publish_rom_ready();
                    }
                }
            }
            // ARAM DMA count, low half: start the transfer.
            0x2A => {
                self.aram_dma = Some(self.aram_dma_descriptor());
                self.csr |= CSR_ARAM_BUSY;
            }
            // AI DMA control: bit 15 starts it.
            0x36 => {
                if v & AI_DMA_PLAY == 0 {
                    if previous & AI_DMA_PLAY != 0 {
                        self.ai_stopped_blocks_left = self.ai_dma_active_blocks_left();
                        if !self.ai_captured.is_empty() {
                            // Stopping cancels unread bursts. These frames already reached AI.
                            self.queue_captured_ai_pcm();
                        }
                    }
                    self.stop_ai_dma();
                } else if previous & AI_DMA_PLAY == 0 {
                    self.ai_stopped_blocks_left = 0;
                    self.latch_ai_dma();
                }
            }
            _ => {}
        }
    }

    fn mail_from_cpu(&mut self, mail: u32) {
        self.from_cpu.push(mail);
        if self.from_cpu.len() > 256 {
            self.from_cpu.drain(..128);
        }
        if self.cmdlist_next {
            // The command list address: run it, and answer as AX does when done.
            self.cmdlist_next = false;
            self.command_lists += 1;
            self.frame_pending = Some(mail);
            self.frame_words = self.cmdlist_words.take();
            self.send(MAIL_YIELD, true, AX_LATENCY);
        } else if self.upload_left > 0 || mail >> 16 == 0x80F3 {
            // ROM boot uses tagged pairs. A task swap supplies ten raw words.
            if self.upload_left == 0 {
                self.upload_left = TASK_UPLOAD_WORDS;
            }
            if self.fresh_task_upload {
                // Outgoing and incoming DRAM triples must both be zero.
                self.fresh_task_upload = match self.upload_left {
                    10 | 9 | 8 | 3 | 2 | 1 => mail == 0,
                    7 => mail != 0,
                    6 => mail & 0xffff != 0,
                    _ => true,
                };
            }
            self.upload_left -= 1;
            if self.upload_left == 0 {
                if std::mem::take(&mut self.fresh_task_upload) {
                    self.ax.reset_task_mix();
                }
                self.send(MAIL_TASK_INIT, true, 0);
            }
        } else if mail == REQ_RESUME && !self.task_continued {
            self.send(MAIL_RESUMED, true, 0);
        } else if mail == REQ_NEW_UCODE && !self.task_continued {
            self.fresh_task_upload = self.task_yield_consumed();
            self.upload_left = TASK_UPLOAD_WORDS;
        } else if mail == REQ_RETURN_TO_ROM && self.task_yield_consumed() {
            // The scheduler consumed this task's yield before retiring it.
            self.reset_task();
            self.ax.reset_task_mix();
            self.publish_rom_ready();
        } else if mail == REQ_CONTINUE && self.task_yield_consumed() {
            self.task_continued = true;
        } else if mail & 0xFFFF_0000 == REQ_CMDLIST {
            self.task_continued = false;
            self.cmdlist_next = true;
            self.cmdlist_words = Some(mail as u16);
        }
    }

    fn task_yield_consumed(&self) -> bool {
        !self.task_continued
            && self.csr & CSR_HALT == 0
            && self.init_code_until.is_none()
            && self.consumed_mail == (MAIL_YIELD & 0x7FFF_FFFF)
            && self.frame_pending.is_none()
            && self.to_cpu.is_empty()
    }

    fn reset_task(&mut self) {
        self.rom_start_pending = true;
        self.to_cpu.clear();
        self.upload_left = 0;
        self.fresh_task_upload = false;
        self.task_continued = false;
        self.cmdlist_next = false;
        self.cmdlist_words = None;
        self.frame_pending = None;
        self.frame_words = None;
        self.init_code_until = None;
    }

    fn publish_rom_ready(&mut self) {
        if std::mem::take(&mut self.rom_start_pending) {
            self.send(MAIL_ROM_READY, false, 0);
        }
    }

    fn send(&mut self, mail: u32, int: bool, delay: u64) {
        self.to_cpu.push_back((mail, int, self.now + delay));
    }

    fn finish_bootstrap(&mut self) {
        if self.csr & CSR_HALT == 0 && self.init_code_until.is_some_and(|end| self.now >= end) {
            self.rom_start_pending = false;
            self.task_continued = false;
            self.init_code_until = None;
            self.send(MAIL_INIT_READY, false, 0);
        }
    }

    fn visible_mail(&self) -> Option<u32> {
        self.to_cpu.front().filter(|m| m.2 <= self.now).map(|m| m.0)
    }

    pub fn interrupt(&self) -> bool {
        let c = self.csr;
        (c & CSR_AIDINT != 0 && c & CSR_AIDINTMSK != 0)
            || (c & CSR_ARINT != 0 && c & CSR_ARINTMSK != 0)
            || (c & CSR_DSPINT != 0 && c & CSR_DSPINTMSK != 0)
    }

    pub(super) fn ai_stream_interrupt(&self) -> bool {
        let enabled_pending = AI_STREAM_IRQ | AI_STREAM_IRQ_MASK;
        self.aicr & enabled_pending == enabled_pending
    }

    fn reg32(&self, off: u32) -> u32 {
        (u32::from(self.regs[(off / 2) as usize]) << 16)
            | u32::from(self.regs[(off / 2 + 1) as usize])
    }

    fn aram_dma_descriptor(&self) -> AramDma {
        let mram = self.reg32(0x20) & 0x1FFF_FFE0;
        let aram = (self.reg32(0x24) & 0x03FF_FFE0) | 0x1000_0000;
        let count = self.reg32(0x28);
        let bytes = count & 0x03FF_FFE0;
        let (source, destination) = if count & 0x8000_0000 != 0 {
            (aram, mram)
        } else {
            (mram, aram)
        };
        let duration = u64::from(bytes / 32) * ARAM_BURST_CYCLES;
        AramDma {
            source,
            destination,
            bytes,
            // DSP MMIO uses the last hardware poll as its clock.
            deadline: self.now.saturating_add(duration),
            copy_pending: true,
        }
    }

    pub fn advance(&mut self, now: u64, mem: &mut Mem) {
        if let Some(dma) = self.aram_dma.as_mut() {
            // The RAM copy runs once when the DSP next gets guest memory.
            if dma.copy_pending {
                dma.copy_pending = false;
                let bytes = dma.bytes as usize;
                // `move_ram` validates both complete ranges and uses
                // `copy_within`, so DMA needs no temporary allocation even
                // when the two guest addresses alias or overlap.
                mem.move_ram(dma.destination, dma.source, bytes);
            }
            if now >= dma.deadline {
                self.aram_dma = None;
                self.csr = (self.csr & !CSR_ARAM_BUSY) | CSR_ARINT;
            }
        }
        self.advance_stream_timer(now);
        let elapsed = now.saturating_sub(self.now);
        self.now = now;
        self.finish_bootstrap();
        if self.csr & CSR_HALT == 0 {
            if let Some(list) = self.frame_pending.take() {
                let outputs = self
                    .ax
                    .frame_with_word_count(list, self.frame_words.take(), mem);
                if outputs != 0 {
                    // Output completion precedes this list's scheduled yield.
                    let before_yield = self
                        .to_cpu
                        .iter()
                        .rposition(|mail| mail.0 == MAIL_YIELD)
                        .unwrap_or(self.to_cpu.len());
                    for _ in 0..outputs {
                        self.to_cpu.insert(before_yield, (MAIL_SYNC, true, now));
                    }
                }
            }
        } else if self.frame_pending.is_some() {
            if let Some(mail) = self.to_cpu.iter_mut().rfind(|mail| mail.0 == MAIL_YIELD) {
                // The pending frame's DSP cycles do not run during HALT.
                mail.2 = mail.2.saturating_add(elapsed);
            }
        }
        // A pending mail with an interrupt raises DSPINT when it reaches the front.
        if let Some(m) = self.to_cpu.front_mut().filter(|m| m.2 <= now) {
            if m.1 {
                m.1 = false;
                self.csr |= CSR_DSPINT;
            }
        }
        // AI DMA: one interrupt per block of (length * 32) bytes of 16-bit
        // stereo. PLAY latches the first descriptor. Later descriptors load
        // at completion, and the interrupt lets the game program another.
        if self.ai_burst_at != 0 && now >= self.ai_burst_at {
            self.capture_ai_bursts(mem);
        }
        if self.ai_dma_enabled() && (self.ai_next == 0 || now >= self.ai_next) {
            let start = if self.ai_next == 0 {
                now
            } else {
                self.play_block(mem);
                self.latch_ai_dma();
                self.ai_next
            };
            self.ai_block_rate = self.configured_dma_rate();
            let frames = u64::from(self.ai_block.1 / 4).max(1);
            self.ai_next = start + frames * CPU_HZ / u64::from(self.ai_block_rate);
            self.ai_burst_at = if self.ai_block.1 == 0 {
                0
            } else {
                start + self.ai_burst_cycles()
            };
            self.csr |= CSR_AIDINT;
            self.ai_blocks += 1;
        }
    }

    fn ai_dma_enabled(&self) -> bool {
        self.regs[0x36 / 2] & AI_DMA_PLAY != 0
    }

    fn stop_ai_dma(&mut self) {
        self.ai_next = 0;
        self.ai_burst_at = 0;
        self.ai_captured.clear();
    }

    fn latch_ai_dma(&mut self) {
        let address = (self.reg32(0x30) & AI_DMA_SOURCE_MASK) | 0x8000_0000;
        let bytes = u32::from(self.regs[0x36 / 2] & !AI_DMA_PLAY) * AI_DMA_BURST as u32;
        self.ai_block = (address, bytes);
    }

    fn configured_dma_rate(&self) -> u32 {
        if self.aicr & 0x40 != 0 {
            32_000
        } else {
            48_000
        }
    }

    fn ai_burst_cycles(&self) -> u64 {
        8 * CPU_HZ / u64::from(self.ai_block_rate)
    }

    fn ai_bytes_due(&self) -> usize {
        if self.ai_next == 0 {
            return 0;
        }
        let bursts = u64::from(self.ai_block.1) / AI_DMA_BURST as u64;
        let remaining = self
            .ai_next
            .saturating_sub(self.now)
            .div_ceil(self.ai_burst_cycles());
        (bursts.saturating_sub(remaining) * AI_DMA_BURST as u64) as usize
    }

    fn capture_ai_bursts(&mut self, mem: &Mem) {
        let (addr, bytes) = self.ai_block;
        let Some(pcm) = mem.ram(addr, bytes as usize) else {
            self.ai_burst_at = 0;
            return;
        };
        let start = self.ai_captured.len();
        let end = self.ai_bytes_due();
        self.ai_captured.extend_from_slice(&pcm[start..end]);
        self.ai_burst_at = self
            .ai_burst_at
            .saturating_add(((end - start) / AI_DMA_BURST) as u64 * self.ai_burst_cycles());
    }

    fn ai_dma_blocks_left(&self) -> u16 {
        if self.ai_dma_enabled() {
            self.ai_dma_active_blocks_left()
        } else {
            self.ai_stopped_blocks_left
        }
    }

    /// The active transfer exposes the number of 32-byte bursts left minus one.
    fn ai_dma_active_blocks_left(&self) -> u16 {
        let bursts =
            u64::from((self.ai_block.1 / AI_DMA_BURST as u32).min(u32::from(AI_DMA_MAX_COUNT)));
        if bursts == 0 {
            return 0;
        }
        if self.ai_next == 0 {
            return (bursts - 1) as u16;
        }
        self.ai_next
            .saturating_sub(self.now)
            .div_ceil(self.ai_burst_cycles())
            .min(bursts)
            .saturating_sub(1) as u16
    }

    /// Drains the newest second of completed PCM in playback order.
    pub fn drain_audio(&mut self) -> impl Iterator<Item = AudioBatch> + '_ {
        self.audio_ticks = 0;
        self.audio.drain(..)
    }

    /// A fallback rate for a consumer with no queued PCM.
    pub fn audio_rate(&self) -> u32 {
        self.audio_rate
    }

    fn play_block(&mut self, mem: &Mem) {
        if self.ai_captured.is_empty() {
            let (addr, bytes) = self.ai_block;
            if let Some(pcm) = mem.ram(addr, bytes as usize) {
                self.queue_ai_pcm(pcm);
            }
        } else {
            self.queue_captured_ai_pcm();
        }
    }

    fn queue_captured_ai_pcm(&mut self) {
        let mut pcm = std::mem::take(&mut self.ai_captured);
        self.queue_ai_pcm(&pcm);
        pcm.clear();
        self.ai_captured = pcm;
    }

    /// Queues captured big-endian right/left samples as host left/right.
    fn queue_ai_pcm(&mut self, pcm: &[u8]) {
        let rate = self.ai_block_rate;
        self.audio_rate = rate;
        if pcm.is_empty() {
            return;
        }
        let pcm = &pcm[pcm.len().saturating_sub(4 * rate as usize)..];
        let ticks = pcm.len() / 4 * (AUDIO_QUEUE_TICKS / rate as usize);
        self.trim_audio(AUDIO_QUEUE_TICKS - ticks);
        if self.audio.back().is_none_or(|batch| batch.rate != rate) {
            self.audio.push_back(AudioBatch {
                rate,
                samples: Vec::new(),
            });
        }
        let samples = &mut self.audio.back_mut().unwrap().samples;
        for f in pcm.as_chunks::<4>().0 {
            samples.push(i16::from_be_bytes([f[2], f[3]]));
            samples.push(i16::from_be_bytes([f[0], f[1]]));
        }
        self.audio_ticks += ticks;
    }

    fn trim_audio(&mut self, limit: usize) {
        while self.audio_ticks > limit {
            let first = self.audio.front_mut().unwrap();
            let frame_ticks = AUDIO_QUEUE_TICKS / first.rate as usize;
            let frames = first.samples.len() / 2;
            let drop = (self.audio_ticks - limit).div_ceil(frame_ticks).min(frames);
            self.audio_ticks -= drop * frame_ticks;
            if drop == frames {
                self.audio.pop_front();
            } else {
                first.samples.drain(..2 * drop);
            }
        }
    }

    // Audio interface registers (offsets from 0xCD006C00).

    pub fn ai_read(&mut self, off: u32, now: u64) -> u32 {
        match off {
            0x00 => self.aicr,
            0x08 => self.sample_count(now),
            _ => self.ai_regs[(off / 4) as usize & 3],
        }
    }

    pub fn ai_write(&mut self, off: u32, v: u32, now: u64) {
        match off {
            0x00 => {
                let changed = self.aicr ^ v;
                let playing = self.aicr & AI_STREAM_PLAY != 0;
                if v & 0x20 != 0 {
                    self.scnt_base = 0;
                    self.scnt_since = now;
                } else if changed & AI_STREAM_PLAY != 0 || (playing && changed & AI_STREAM_48K != 0)
                {
                    // Preserve completed samples at the old rate and start
                    // a fresh fractional interval at the control write.
                    self.scnt_base = self.sample_count(now);
                    self.scnt_since = now;
                }
                // AIINT (bit 3) is cleared by writing 1; SCRESET (bit 5) self-clears.
                let int = self.aicr & AI_STREAM_IRQ & !v;
                self.aicr = (v & !(AI_STREAM_IRQ | 0x20)) | int;
            }
            _ => self.ai_regs[(off / 4) as usize & 3] = v,
        }
    }

    /// AISCNT follows the streaming clock selected by AISFR.
    fn sample_count(&self, now: u64) -> u32 {
        if self.aicr & AI_STREAM_PLAY == 0 {
            return self.scnt_base;
        }
        self.scnt_base
            .wrapping_add(self.streaming_samples_since(now, self.streaming_rate()) as u32)
    }

    fn streaming_rate(&self) -> u32 {
        if self.aicr & AI_STREAM_48K != 0 {
            48_000
        } else {
            32_000
        }
    }

    fn streaming_samples_since(&self, now: u64, rate: u32) -> u64 {
        let elapsed = u128::from(now.saturating_sub(self.scnt_since));
        (elapsed * u128::from(rate) / u128::from(CPU_HZ)) as u64
    }

    fn advance_stream_timer(&mut self, now: u64) {
        if self.aicr & (AI_STREAM_PLAY | AI_STREAM_IRQ | AI_STREAM_IRQ_HOLD) != AI_STREAM_PLAY {
            return;
        }
        let rate = self.streaming_rate();
        let previous = self.streaming_samples_since(self.now, rate);
        let advanced = self
            .streaming_samples_since(now, rate)
            .saturating_sub(previous);
        // Compare successive sample counts, including wrap and skipped samples.
        // An equal count from the previous poll will recur only after a full wrap.
        let next_count = self.scnt_base.wrapping_add(previous as u32).wrapping_add(1);
        let distance = u64::from(self.ai_regs[3].wrapping_sub(next_count)) + 1;
        if advanced >= distance {
            self.aicr |= AI_STREAM_IRQ;
        }
    }
}

/// The statistics (`from_cpu`, `command_lists`, `ai_blocks`, the mixer's
/// counters) and completed host audio output are left out.
impl guest_mem::snap::Snapshot for Dsp {
    fn snap(&mut self, s: &mut guest_mem::snap::Snap) {
        // DSPA stores sampled bytes from a live AI descriptor. DSP9 records
        // the pending SDK bootstrap. DSP8 stores a latched ARAM DMA. DSP7
        // records consumed mail. DSP6 records active 32 kHz AISCNT. DSP5
        // preserves AI DMA before its first hardware slice.
        let stream_clock = AI_STREAM_PLAY | AI_STREAM_48K;
        let mut tag = if self.ai_burst_at != 0 {
            *b"DSPA"
        } else if self.init_code_until.is_some() {
            *b"DSP9"
        } else if self.aram_dma.is_some() {
            *b"DSP8"
        } else if self.consumed_mail != 0 {
            *b"DSP7"
        } else if self.aicr & stream_clock == AI_STREAM_PLAY {
            *b"DSP6"
        } else if self.ai_next == 0 && self.ai_dma_enabled() {
            *b"DSP5"
        } else {
            *b"DSP4"
        };
        // Prefixes record a halted task (DSPB), a fresh upload in flight
        // (DSPC), an accepted continuation (DSPD), a stopped DMA count
        // (DSPE), or nonzero AX mix planes (DSPF).
        let save_working_mix = !s.loading() && self.ax.has_working_mix();
        if !s.loading() {
            if self.csr & CSR_HALT != 0 && !self.rom_start_pending {
                s.tag(b"DSPB");
            }
            if self.fresh_task_upload {
                s.tag(b"DSPC");
            }
            if self.task_continued {
                s.tag(b"DSPD");
            }
            if self.ai_stopped_blocks_left != 0 {
                s.tag(b"DSPE");
                guest_mem::snap!(s; self.ai_stopped_blocks_left);
            }
            if save_working_mix {
                s.tag(b"DSPF");
            }
        }
        s.bytes(&mut tag);
        let paused = &tag == b"DSPB";
        if paused {
            s.bytes(&mut tag);
        }
        let fresh_task_upload = &tag == b"DSPC";
        if fresh_task_upload {
            s.bytes(&mut tag);
        }
        let task_continued = &tag == b"DSPD";
        if task_continued {
            s.bytes(&mut tag);
        }
        let stopped_dma = &tag == b"DSPE";
        if stopped_dma {
            guest_mem::snap!(s; self.ai_stopped_blocks_left);
            s.bytes(&mut tag);
        } else if s.loading() {
            self.ai_stopped_blocks_left = 0;
        }
        let has_working_mix = save_working_mix || &tag == b"DSPF";
        if s.loading() && has_working_mix {
            s.bytes(&mut tag);
        }
        if !matches!(
            &tag,
            b"DSP "
                | b"DSP2"
                | b"DSP3"
                | b"DSP4"
                | b"DSP5"
                | b"DSP6"
                | b"DSP7"
                | b"DSP8"
                | b"DSP9"
                | b"DSPA"
        ) {
            s.fail();
            return;
        }
        let mut dma_pending = self.aram_dma.is_some();
        guest_mem::snap!(s; self.regs, self.csr, self.to_cpu, self.now, self.upload_left, self.cmdlist_next, self.frame_pending, dma_pending, self.ai_next, self.ai_block, self.ax.last_main_volume, self.ax.last_aux_volume, self.aicr, self.ai_regs, self.scnt_base, self.scnt_since);
        if s.loading() {
            self.fresh_task_upload = fresh_task_upload;
            self.task_continued = task_continued;
            if stopped_dma
                && (self.ai_dma_enabled()
                    || self.ai_next != 0
                    || self.ai_stopped_blocks_left >= AI_DMA_MAX_COUNT)
            {
                s.fail();
            }
            if fresh_task_upload && !(1..=TASK_UPLOAD_WORDS).contains(&self.upload_left) {
                s.fail();
            }
            if task_continued && (self.upload_left != 0 || self.cmdlist_next) {
                s.fail();
            }
            let halted = self.csr & CSR_HALT != 0;
            if paused && !halted {
                s.fail();
            }
            // Older states inferred a pending boot whenever the DSP was halted.
            self.rom_start_pending = halted && !paused;
        }
        if &tag != b"DSP " {
            guest_mem::snap!(s; self.ai_block_rate);
            if !matches!(self.ai_block_rate, 32_000 | 48_000) {
                s.fail();
                self.ai_block_rate = self.configured_dma_rate();
            }
        } else {
            // A legacy state only knows the rate in the control register.
            self.ai_block_rate = self.configured_dma_rate();
        }
        if matches!(
            &tag,
            b"DSP3" | b"DSP4" | b"DSP5" | b"DSP6" | b"DSP7" | b"DSP8" | b"DSP9" | b"DSPA"
        ) {
            guest_mem::snap!(s; self.ax.compressor_release);
            if self.ax.compressor_release > MAX_COMPRESSOR_RELEASE {
                s.fail();
                self.ax.compressor_release = 0;
            }
        } else {
            self.ax.compressor_release = 0;
        }
        if matches!(
            &tag,
            b"DSP4" | b"DSP5" | b"DSP6" | b"DSP7" | b"DSP8" | b"DSP9" | b"DSPA"
        ) {
            guest_mem::snap!(s; self.cmdlist_words, self.frame_words);
        } else {
            // Older checkpoints have addresses and handshake state but no counts.
            self.cmdlist_words = None;
            self.frame_words = None;
        }
        if matches!(&tag, b"DSP7" | b"DSP8" | b"DSP9" | b"DSPA") {
            guest_mem::snap!(s; self.consumed_mail);
            if self.consumed_mail >> 31 != 0 {
                s.fail();
                self.consumed_mail = 0;
            }
        } else {
            self.consumed_mail = 0;
        }
        if matches!(&tag, b"DSP8" | b"DSP9" | b"DSPA") {
            guest_mem::snap!(s; self.aram_dma);
        } else if s.loading() {
            // Legacy DMA used the live descriptor at the next hardware poll.
            self.aram_dma = dma_pending.then(|| AramDma {
                deadline: self.now,
                ..self.aram_dma_descriptor()
            });
        }
        if &tag == b"DSP9" {
            let mut end = self.init_code_until.unwrap_or(0);
            guest_mem::snap!(s; end);
            self.init_code_until = Some(end);
        } else if &tag == b"DSPA" {
            guest_mem::snap!(s; self.init_code_until);
        } else if s.loading() {
            self.init_code_until = None;
        }
        if &tag == b"DSPA" {
            let len = s.len(self.ai_captured.len(), AI_DMA_MAX_BYTES);
            if s.loading() {
                self.ai_captured.resize(len, 0);
            }
            s.bytes(&mut self.ai_captured);
        } else if s.loading() {
            self.ai_captured.clear();
        }
        self.ax.snap_working_mix(s, has_working_mix);
        if s.loading() {
            if !matches!(
                &tag,
                b"DSP5" | b"DSP6" | b"DSP7" | b"DSP8" | b"DSP9" | b"DSPA"
            ) && self.ai_next == 0
                && self.ai_dma_enabled()
            {
                self.latch_ai_dma();
            }
            if !matches!(&tag, b"DSP6" | b"DSP7" | b"DSP8" | b"DSP9" | b"DSPA")
                && self.aicr & stream_clock == AI_STREAM_PLAY
            {
                // Older checkpoints accumulated running counts at 48 kHz.
                let completed = self.streaming_samples_since(self.now, 48_000);
                self.scnt_base = self.scnt_base.wrapping_add(completed as u32);
                self.scnt_since = self.now;
            }
            self.ai_burst_at = 0;
            // A legacy active descriptor finishes with its original whole-block read.
            if &tag == b"DSPA" {
                let bytes = self.ai_block.1 as usize;
                if !self.ai_dma_enabled()
                    || self.ai_next == 0
                    || bytes > AI_DMA_MAX_BYTES
                    || !bytes.is_multiple_of(AI_DMA_BURST)
                    || !self.ai_captured.len().is_multiple_of(AI_DMA_BURST)
                    || self.ai_captured.len() > self.ai_bytes_due()
                    || self.ai_captured.len() >= bytes
                {
                    s.fail();
                } else {
                    let remaining = (bytes - self.ai_captured.len()) / AI_DMA_BURST;
                    self.ai_burst_at = self
                        .ai_next
                        .saturating_sub((remaining - 1) as u64 * self.ai_burst_cycles());
                }
            }
            self.audio.clear();
            self.audio_ticks = 0;
            self.audio_rate = if self.ai_next == 0 {
                self.configured_dma_rate()
            } else {
                self.ai_block_rate
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::snap::{Snap, Snapshot};

    fn mail(d: &mut Dsp) -> Option<u32> {
        let hi = d.read16(0x04);
        (hi & 0x8000 != 0)
            .then(|| (u32::from(hi & 0x7FFF) << 16 | u32::from(d.read16(0x06))) | 0x8000_0000)
    }

    fn send(d: &mut Dsp, m: u32) {
        d.write16(0x00, (m >> 16) as u16);
        d.write16(0x02, m as u16);
    }

    fn legacy_dsp_snapshot(d: &mut Dsp, version: &[u8; 4]) -> Vec<u8> {
        let mut s = Snap::saver();
        s.tag(version);
        let mut dma_pending = d.aram_dma.is_some();
        guest_mem::snap!(&mut s; d.regs, d.csr, d.to_cpu, d.now, d.upload_left, d.cmdlist_next, d.frame_pending, dma_pending, d.ai_next, d.ai_block, d.ax.last_main_volume, d.ax.last_aux_volume, d.aicr, d.ai_regs, d.scnt_base, d.scnt_since);
        if version != b"DSP " {
            d.ai_block_rate.snap(&mut s);
        }
        if matches!(version, b"DSP3" | b"DSP4" | b"DSP5" | b"DSP6") {
            d.ax.compressor_release.snap(&mut s);
        }
        if matches!(version, b"DSP4" | b"DSP5" | b"DSP6") {
            guest_mem::snap!(&mut s; d.cmdlist_words, d.frame_words);
        }
        s.tag(b"NEXT");
        s.into_bytes()
    }

    fn load_with_trailing_section(d: &mut Dsp, bytes: Vec<u8>) {
        let mut s = Snap::loader(bytes);
        d.snap(&mut s);
        s.tag(b"NEXT");
        s.finish().unwrap();
    }

    #[test]
    fn legacy_dsp_checkpoint_clears_the_previous_ax_mix() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (list, studio, out) = (0x8000_1000, 0x8000_2000, 0x8000_6000);
        mem.write_u32(studio, 0x1234).unwrap();
        let commands = [0, 0x8000, 0x2000, 0x0b, 0x8000, 0, 0, 0x8000, 0x6000, 0x0e];
        for (i, command) in commands.into_iter().enumerate() {
            mem.write_u16(list + 2 * i as u32, command).unwrap();
        }

        let mut legacy = Dsp::default();
        legacy.ax.last_main_volume = 0x4000;
        let mut restored = Dsp::default();
        for version in [b"DSP ", b"DSP2", b"DSP3", b"DSP4", b"DSP5", b"DSP6"] {
            restored.ax.last_main_volume = 0x8000;
            restored.ax.frame(list, &mut mem);
            assert_eq!(mem.read_u32(out), Ok(0x1234));
            load_with_trailing_section(&mut restored, legacy_dsp_snapshot(&mut legacy, version));
            assert_eq!(restored.ax.last_main_volume, 0x4000);
            restored.ax.frame(list + 6, &mut mem);
            assert_eq!(mem.read_u32(out), Ok(0));
        }
    }

    #[test]
    fn legacy_dsp_snapshots_default_to_empty_mail_payload() {
        let mut dsp = Dsp::default();
        dsp.write16(0x0A, 0);
        assert_eq!(mail(&mut dsp), Some(MAIL_ROM_READY));
        assert_eq!(dsp.read16(0x06), 0xFEED);
        for version in [b"DSP ", b"DSP2", b"DSP3", b"DSP4", b"DSP5", b"DSP6"] {
            let snapshot = legacy_dsp_snapshot(&mut dsp, version);
            let mut restored = Dsp::default();
            restored.write16(0x0A, 0);
            assert_eq!(mail(&mut restored), Some(MAIL_ROM_READY));
            load_with_trailing_section(&mut restored, snapshot);
            assert_eq!(restored.read16(0x04), 0, "{version:?}");
            assert_eq!(restored.read16(0x06), 0, "{version:?}");
        }
    }

    #[test]
    fn legacy_halted_dsp_checkpoint_preserves_the_pending_rom_start() {
        let mut halted = Dsp::default();
        let snapshot = legacy_dsp_snapshot(&mut halted, b"DSP4");
        let mut restored = Dsp::default();
        restored.write16(0x0A, 0);
        assert_eq!(mail(&mut restored), Some(MAIL_ROM_READY));
        load_with_trailing_section(&mut restored, snapshot);
        assert_eq!(mail(&mut restored), None);
        restored.write16(0x0A, 0);
        assert_eq!(mail(&mut restored), Some(MAIL_ROM_READY));
        assert_eq!(mail(&mut restored), None);
    }

    #[test]
    fn legacy_dsp_checkpoint_clears_a_previously_latched_stopped_dma_count() {
        let mut dsp = Dsp::default();
        dsp.write16(0x36, 0x8004);
        dsp.write16(0x36, 4);
        assert_eq!(dsp.read16(0x3a), 3);
        let snapshot = legacy_dsp_snapshot(&mut dsp, b"DSP4");
        load_with_trailing_section(&mut dsp, snapshot);
        assert_eq!(dsp.read16(0x3a), 0);
    }

    #[test]
    fn rom_handshake_task_boot_and_command_lists() {
        let mut d = Dsp::default();
        assert_eq!(mail(&mut d), None);
        // Release from halt: the ROM says hello.
        d.write16(0x0A, 0);
        assert_eq!(mail(&mut d), Some(MAIL_ROM_READY));
        // Five command/value pairs boot a task, which then reports in with DSPINT.
        for (c, v) in [
            (0x80F3_A001, 0x10),
            (0x80F3_C002, 0),
            (0x80F3_A002, 0x2000),
            (0x80F3_B002, 0),
            (0x80F3_D001, 0x10),
        ] {
            send(&mut d, c);
            send(&mut d, v);
        }
        d.csr |= CSR_DSPINTMSK;
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        d.advance(0, &mut mem);
        assert!(d.interrupt());
        assert_eq!(mail(&mut d), Some(MAIL_TASK_INIT));
        // A command list is answered with a yield, but not before the latency.
        send(&mut d, REQ_CMDLIST | 0x80);
        send(&mut d, 0x8037_BEA0);
        assert_eq!(mail(&mut d), None);
        d.advance(AX_LATENCY, &mut mem);
        assert_eq!(mail(&mut d), Some(MAIL_YIELD));
        assert_eq!(d.command_lists, 1);
    }

    #[test]
    fn mailbox_word_count_bounds_ax_commands_across_checkpoints() {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        enum Checkpoint {
            Uninterrupted,
            WaitingForAddress,
            PendingFrame,
            LegacyPendingFrame,
        }

        const LIST: u32 = 0x8000_1000;
        const STUDIO: u32 = 0x8000_2000;
        const OUT: u32 = 0x8000_3000;
        const AUX: u32 = 0x8000_4000;
        const START: u64 = 128;
        const DMA_CYCLES: u64 = 182_250; // Eight frames at 32 kHz.
        let words = |address: u32| [(address >> 16) as u16, address as u16];
        let mut commands = vec![0];
        commands.extend(words(STUDIO));
        commands.extend([0x0b, 0x8000, 0, 0]);
        commands.extend(words(OUT));
        // The transfer includes this opcode and one argument. Without the
        // word count it clears AUX and replaces the already emitted PCM.
        commands.extend([5, 0x8000]);
        let declared = commands.len() as u32;
        commands.extend(words(AUX));
        commands.extend(words(0));
        commands.push(0);
        commands.extend(words(STUDIO + 0x100));
        commands.extend([0x0b, 0x8000, 0, 0]);
        commands.extend(words(OUT));
        commands.push(0x0e);

        for checkpoint in [
            Checkpoint::Uninterrupted,
            Checkpoint::WaitingForAddress,
            Checkpoint::PendingFrame,
            Checkpoint::LegacyPendingFrame,
        ] {
            let mut d = Dsp::default();
            let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
            for (i, &word) in commands.iter().enumerate() {
                mem.write_u16(LIST + 2 * i as u32, word).unwrap();
            }
            mem.write_u32(STUDIO, 1234).unwrap();
            mem.write_u32(STUDIO + 6, -567i32 as u32).unwrap();
            mem.write_u32(STUDIO + 0x100, 2345).unwrap();
            mem.write_u32(STUDIO + 0x106, -678i32 as u32).unwrap();
            mem.write_u32(AUX, 0xA55A_A55A).unwrap();

            let masks = CSR_AIDINTMSK | CSR_DSPINTMSK;
            d.write16(0x0a, masks);
            assert_eq!(mail(&mut d), Some(MAIL_ROM_READY));
            d.ai_write(0, 0x40, START);
            d.write16(0x30, words(OUT)[0]);
            d.write16(0x32, words(OUT)[1]);
            d.write16(0x36, 0x8001);
            d.advance(START, &mut mem);
            d.write16(0x0a, masks | CSR_AIDINT);

            let reload = |d: &mut Dsp| {
                let mut s = Snap::saver();
                d.snap(&mut s);
                s.tag(b"NEXT");
                let mut restored = Dsp::default();
                load_with_trailing_section(&mut restored, s.into_bytes());
                restored
            };
            send(&mut d, REQ_CMDLIST | declared);
            if checkpoint == Checkpoint::WaitingForAddress {
                d = reload(&mut d);
            }
            send(&mut d, LIST);
            if checkpoint == Checkpoint::PendingFrame {
                d = reload(&mut d);
            } else if checkpoint == Checkpoint::LegacyPendingFrame {
                let bytes = legacy_dsp_snapshot(&mut d, b"DSP3");
                d = Dsp::default();
                load_with_trailing_section(&mut d, bytes);
            }

            d.advance(START + 1, &mut mem);
            let legacy = checkpoint == Checkpoint::LegacyPendingFrame;
            for _ in 0..(1 + usize::from(legacy)) {
                assert_eq!(d.read16(0x0a) & CSR_INTS, CSR_DSPINT);
                d.write16(0x0a, masks | CSR_DSPINT);
                assert_eq!(mail(&mut d), Some(MAIL_SYNC));
                d.advance(START + 1, &mut mem);
            }
            d.advance(START + AX_LATENCY - 1, &mut mem);
            assert_eq!(mail(&mut d), None);
            assert!(!d.interrupt());
            d.advance(START + AX_LATENCY, &mut mem);
            assert_eq!(mail(&mut d), Some(MAIL_YIELD));
            assert_eq!(d.read16(0x0a) & CSR_INTS, CSR_DSPINT);
            d.write16(0x0a, masks | CSR_DSPINT);
            d.advance(START + DMA_CYCLES - 1, &mut mem);
            assert!(d.audio.is_empty());
            assert!(!d.interrupt());
            d.advance(START + DMA_CYCLES, &mut mem);
            assert_eq!(d.read16(0x0a) & CSR_INTS, CSR_AIDINT);

            let expected = if legacy { [2345, -678] } else { [1234, -567] };
            let audio = d.drain_audio().next().unwrap();
            assert_eq!(audio.rate, 32_000);
            assert_eq!(
                audio.samples,
                expected.repeat(8),
                "checkpoint={checkpoint:?}"
            );
            assert_eq!(mem.read_u32(AUX), Ok(if legacy { 0 } else { 0xA55A_A55A }));
        }
    }

    #[test]
    fn ai_rate_change_keeps_the_pending_block_rate_and_order() {
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (first, second) = (0x8000_1000, 0x8000_2000);
        mem.write_u32(first, 0xfedc_1234).unwrap();
        mem.write_u32(second, 0x4567_dcbb).unwrap();

        let start = 128;
        d.ai_write(0, 0x40, start); // 32 kHz.
        d.write16(0x30, (first >> 16) as u16);
        d.write16(0x32, first as u16);
        d.write16(0x36, 0x8001); // Eight stereo frames.
        d.write16(0x0a, CSR_AIDINTMSK);
        d.advance(start, &mut mem);
        assert!(d.interrupt());
        d.write16(0x0a, CSR_AIDINTMSK | CSR_AIDINT);

        let first_end = start + 182_250; // Eight frames at 32 kHz.
        d.ai_write(0, 0, first_end - 1); // Set 48 kHz while the first block is pending.
        d.write16(0x32, second as u16 | 0x001f);
        d.write16(0x36, 0x8002); // Sixteen stereo frames in the next block.
        d.advance(first_end - 1, &mut mem);
        assert!(!d.interrupt());
        assert!(d.audio.is_empty());

        let mut snapshot = Snap::saver();
        d.snap(&mut snapshot);
        snapshot.tag(b"NEXT");
        let mut restored = Dsp::default();
        load_with_trailing_section(&mut restored, snapshot.into_bytes());
        let mut legacy = Dsp::default();
        load_with_trailing_section(&mut legacy, legacy_dsp_snapshot(&mut d, b"DSP "));

        let second_end = first_end + 243_000; // Sixteen frames at 48 kHz.
        for (d, first_rate) in [
            (&mut d, 32_000),
            (&mut restored, 32_000),
            (&mut legacy, 48_000),
        ] {
            assert_eq!(d.read16(0x30), 0);
            assert_eq!(d.read16(0x32), 0x2000);
            d.advance(first_end, &mut mem);
            assert!(d.interrupt());
            assert_eq!(d.audio_rate(), first_rate);
            d.write16(0x0a, CSR_AIDINTMSK | CSR_AIDINT);

            d.advance(second_end - 1, &mut mem);
            assert!(!d.interrupt());
            d.advance(second_end, &mut mem);
            assert!(d.interrupt());
            assert_eq!(d.audio_rate(), 48_000);

            let mut played = d.drain_audio();
            let old = played.next().unwrap();
            assert_eq!(old.rate, first_rate);
            let mut expected_old = [0; 16];
            expected_old[..2].copy_from_slice(&[0x1234, -0x124]);
            let mut expected_new = [0; 32];
            expected_new[..2].copy_from_slice(&[-0x2345, 0x4567]);
            if first_rate == 32_000 {
                assert_eq!(old.samples, expected_old);
                let new = played.next().unwrap();
                assert_eq!(new.rate, 48_000);
                assert_eq!(new.samples, expected_new);
            } else {
                // The legacy format uses the only stored rate and coalesces the batches.
                assert_eq!(
                    old.samples,
                    [expected_old.as_slice(), &expected_new].concat()
                );
            }
            assert!(played.next().is_none());
        }
    }

    #[test]
    fn loading_an_idle_legacy_snapshot_clears_completed_audio() {
        let mut d = Dsp::default();
        let mut idle = Dsp::default();
        idle.ai_write(0, 0x40, 1);
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        d.write16(0x36, 0x8001);
        d.advance(1, &mut mem);
        d.advance(121_501, &mut mem); // Eight frames at 48 kHz.
        assert_eq!(d.audio_ticks, 16);

        load_with_trailing_section(&mut d, legacy_dsp_snapshot(&mut idle, b"DSP "));
        assert_eq!(d.ai_next, 0);
        assert_eq!(d.ai_read(0, 1), 0x40);
        assert_eq!(d.audio_ticks, 0);
        assert!(d.drain_audio().next().is_none());
        d.advance(200_000, &mut mem);
        assert!(d.drain_audio().next().is_none());
    }

    #[test]
    fn legacy_pending_ai_start_recovers_the_programmed_descriptor() {
        let mut old = Dsp::default();
        old.ai_write(0, 0x40, 1);
        old.write16(0x32, 0x2000);
        old.write16(0x36, 0x8003);
        // Before DSP5, ai_block could still describe the previous transfer.
        old.ai_block = (0x8000_1000, 32);
        for version in [b"DSP ", b"DSP2", b"DSP3", b"DSP4"] {
            let mut restored = Dsp::default();
            load_with_trailing_section(&mut restored, legacy_dsp_snapshot(&mut old, version));
            assert_eq!(restored.read16(0x3a), 2);
            let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
            restored.advance(128, &mut mem);
            assert_eq!(restored.ai_block, (0x8000_2000, 96));
            assert_eq!(restored.ai_next, 128 + 546_750); // 24 stereo frames at 32 kHz.
        }
    }

    #[test]
    fn legacy_mid_ai_descriptor_finishes_with_the_original_whole_block_read() {
        const ADDRESS: u32 = 0x8000_2000;
        const START: u64 = 700;
        const BURST: u64 = 121_500;
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut old = Dsp::default();
        old.write16(0x32, ADDRESS as u16);
        old.write16(0x36, 0x8002);
        old.advance(START, &mut mem);
        old.advance(START + BURST, &mut mem);
        assert_eq!(old.read16(0x3a), 0);
        let snapshot = legacy_dsp_snapshot(&mut old, b"DSP4");
        load_with_trailing_section(&mut old, snapshot);

        mem.write_u32(ADDRESS, 0xfffe_0003).unwrap();
        old.advance(START + 2 * BURST, &mut mem);
        let batch = old.drain_audio().next().unwrap();
        assert_eq!(batch.rate, 48_000);
        assert_eq!(&batch.samples[..2], &[3, -2]);
        assert_eq!(batch.samples.len(), 32);

        old.advance(START + 3 * BURST, &mut mem);
        mem.write_u32(ADDRESS, 0xfffc_0005).unwrap();
        old.advance(START + 4 * BURST, &mut mem);
        let batch = old.drain_audio().next().unwrap();
        assert_eq!(&batch.samples[..2], &[3, -2]);
    }

    #[test]
    fn legacy_streaming_counter_preserves_completed_samples_on_load() {
        const SAVED_AT: u64 = 128 + 91_125;
        let mut old = Dsp {
            aicr: AI_STREAM_PLAY,
            now: SAVED_AT,
            scnt_base: 7,
            scnt_since: 128,
            ..Dsp::default()
        };
        for version in [b"DSP ", b"DSP2", b"DSP3", b"DSP4", b"DSP5"] {
            let mut restored = Dsp::default();
            load_with_trailing_section(&mut restored, legacy_dsp_snapshot(&mut old, version));
            assert_eq!(restored.ai_read(0x08, SAVED_AT), 13); // Six completed at the old 48 kHz.
            assert_eq!(restored.ai_read(0x08, SAVED_AT + 91_125), 17); // Four more at 32 kHz.
        }
    }

    #[test]
    fn streaming_counter_checkpoint_keeps_the_first_dma_descriptor_latched() {
        let mut original = Dsp::default();
        original.ai_write(0, AI_STREAM_PLAY | 0x40, 128);
        original.write16(0x32, 0x1000);
        original.write16(0x36, 0x8001);
        original.write16(0x32, 0x2000);
        original.write16(0x36, 0x8002);

        let mut snapshot = Snap::saver();
        original.snap(&mut snapshot);
        snapshot.tag(b"NEXT");
        let snapshot = snapshot.into_bytes();
        assert_eq!(&snapshot[..4], b"DSP6");
        let mut restored = Dsp::default();
        load_with_trailing_section(&mut restored, snapshot);
        assert_eq!(restored.ai_block, (0x8000_1000, 32));
        assert_eq!(restored.read16(0x32), 0x2000);
        assert_eq!(restored.read16(0x36), 0x8002);
        assert_eq!(restored.ai_read(0x08, 128 + 91_125), 4);
    }

    #[test]
    fn ai_sample_timer_matches_at_wrap_and_restores_the_latch() {
        const CONTROL: u32 = AI_STREAM_PLAY | AI_STREAM_48K | AI_STREAM_IRQ_MASK;
        let mut original = Dsp {
            scnt_base: u32::MAX,
            ..Dsp::default()
        };
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        original.ai_write(0x0c, 0, 0);
        original.ai_write(0, CONTROL, 0);
        original.advance(15_187, &mut mem);
        assert_eq!(original.ai_read(0x08, 15_187), u32::MAX);
        assert!(!original.ai_stream_interrupt());
        original.advance(15_188, &mut mem);
        assert_eq!(original.ai_read(0x08, 15_188), 0);
        assert!(original.ai_stream_interrupt());

        let mut snapshot = Snap::saver();
        original.snap(&mut snapshot);
        snapshot.tag(b"NEXT");
        let mut restored = Dsp::default();
        load_with_trailing_section(&mut restored, snapshot.into_bytes());
        for dsp in [&mut original, &mut restored] {
            assert!(dsp.ai_stream_interrupt());
            assert!(!dsp.interrupt());
            dsp.ai_write(0, CONTROL | AI_STREAM_IRQ, 15_188);
            dsp.advance(15_188, &mut mem);
            assert!(!dsp.ai_stream_interrupt());
            dsp.advance(30_375, &mut mem);
            assert_eq!(dsp.ai_read(0x08, 30_375), 1);
            assert!(!dsp.ai_stream_interrupt());
        }
    }

    #[test]
    fn legacy_dsp_checkpoints_restore_an_idle_compressor() {
        let mut original = Dsp {
            ai_block_rate: 32_000,
            ..Dsp::default()
        };
        let mut restored = Dsp::default();
        for (version, rate) in [(b"DSP ", 48_000), (b"DSP2", 32_000)] {
            restored.ax.compressor_release = 3;
            load_with_trailing_section(&mut restored, legacy_dsp_snapshot(&mut original, version));
            assert_eq!(restored.ax.compressor_release, 0);
            assert_eq!(restored.ai_block_rate, rate);
        }
    }

    #[test]
    fn ai_audio_queue_evicts_oldest_frames_across_sample_rates() {
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let first = 0x8000_1000;
        for i in 0..8u32 {
            mem.write_u32(first + 4 * i, ((0x1000 + i) << 16) | (0x2000 + i))
                .unwrap();
        }
        d.ai_write(0, 0x40, 1);
        d.write16(0x32, first as u16);
        d.write16(0x36, 0x8001);
        d.advance(1, &mut mem);

        d.ai_write(0, 0, 2);
        d.write16(0x32, 0x2000);
        d.write16(0x36, 0x8000 | 5999); // 47,992 frames at 48 kHz.
        d.advance(182_251, &mut mem);
        d.advance(182_251 + 728_878_500, &mut mem);
        assert_eq!(d.audio_ticks, 95_999);

        let mut played = d.drain_audio();
        let old = played.next().unwrap();
        assert_eq!(old.rate, 32_000);
        assert_eq!(
            old.samples,
            [0x2003, 0x1003, 0x2004, 0x1004, 0x2005, 0x1005, 0x2006, 0x1006, 0x2007, 0x1007]
        );
        let new = played.next().unwrap();
        assert_eq!(new.rate, 48_000);
        assert_eq!(new.samples.len(), 2 * 47_992);
        assert!(new.samples.iter().all(|&sample| sample == 0));
        assert!(played.next().is_none());
    }

    #[test]
    fn ax_mailbox_and_latched_ai_dma_continue_after_snapshot() {
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let (list, aux, first, second) = (0x8000_1000, 0x8000_2000, 0x8000_3000, 0x8000_4000);
        // Model two samples returned by an effect callback on the planar aux bus.
        let right_bus = aux + 4 * crate::ax::FRAME as u32;
        for (frame, left, right) in [(0, 0x1234, -0x2345), (7, -7, 11)] {
            mem.write_u32(aux + 4 * frame, left as u32).unwrap();
            mem.write_u32(right_bus + 4 * frame, right as u32).unwrap();
        }
        let clear = [0x0000, 0, 0];
        let aux_return = [0x0005, 0x8000, 0, 0, (aux >> 16) as u16, aux as u16];
        let output = [0x000B, 0x8000, 0, 0, (first >> 16) as u16, first as u16];
        let commands = [&clear[..], &aux_return, &output, &[0x000E]];
        let mut addr = list;
        for &word in commands.into_iter().flatten() {
            mem.write_u16(addr, word).unwrap();
            addr += 2;
        }
        mem.write_u32(second, 0x4567_FEDC).unwrap();

        let masks = CSR_AIDINTMSK | CSR_DSPINTMSK;
        d.write16(0x0A, masks);
        assert_eq!(mail(&mut d), Some(MAIL_ROM_READY));
        d.ax.aux_return = true;
        let start = 128;
        d.ai_write(0, 0x40, start); // 32 kHz
        d.write16(0x30, (first >> 16) as u16);
        d.write16(0x32, first as u16);
        d.write16(0x36, 0x8001); // 32 bytes, eight stereo frames
        d.advance(start, &mut mem);
        assert!(d.interrupt());
        assert_ne!(d.read16(0x0A) & CSR_AIDINT, 0);
        assert!(d.audio.is_empty());
        d.write16(0x0A, masks | CSR_AIDINT);

        // The next slot is already programmed before the current transfer ends.
        d.write16(0x30, (second >> 16) as u16);
        d.write16(0x32, second as u16);
        d.write16(0x36, 0x8002);
        send(&mut d, REQ_CMDLIST | ((addr - list) / 2));
        send(&mut d, list);

        // Save with both a pending command and a latched block whose address
        // and length differ from the current AI registers.
        let mut snapshot = Snap::saver();
        mem.snap(&mut snapshot);
        d.snap(&mut snapshot);
        let mut restored_mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut restored = Dsp::default();
        restored.ax.aux_return = true; // Same host audio setting as the original.
        let mut snapshot = Snap::loader(snapshot.into_bytes());
        restored_mem.snap(&mut snapshot);
        restored.snap(&mut snapshot);
        snapshot.finish().unwrap();
        drop(snapshot);

        for (d, mem) in [(&mut d, &mut mem), (&mut restored, &mut restored_mem)] {
            assert_eq!(d.now, start);
            assert_eq!(mem.read_u32(first), Ok(0));
            assert_eq!(mail(d), None);
            let yield_at = start + AX_LATENCY;
            d.advance(start + 1, mem);
            assert_eq!(d.read16(0x0a) & CSR_INTS, CSR_DSPINT);
            assert_eq!(mem.read_u32(first), Ok(0xDCBB_1234)); // AX writes right first.
            d.write16(0x0A, masks | CSR_DSPINT);
            assert_eq!(mail(d), Some(MAIL_SYNC));
            d.advance(yield_at - 1, mem);
            assert_eq!(mail(d), None);
            assert!(!d.interrupt());

            d.advance(yield_at, mem);
            assert_eq!(mail(d), Some(MAIL_YIELD));
            assert_eq!(mail(d), None);
            assert!(d.interrupt());
            assert_eq!(d.read16(0x0A) & CSR_INTS, CSR_DSPINT);
            d.write16(0x0A, masks | CSR_DSPINT);

            send(d, REQ_RESUME);
            d.advance(yield_at + 1, mem);
            assert_eq!(mail(d), Some(MAIL_RESUMED));
            assert_eq!(mail(d), None);
            assert!(d.interrupt());
            assert_eq!(d.read16(0x0A) & CSR_INTS, CSR_DSPINT);
            d.write16(0x0A, masks | CSR_DSPINT);

            let eight_frames = 182_250; // 250 microseconds of guest cycles.
            let first_deadline = start + eight_frames;
            d.advance(first_deadline - 1, mem);
            assert!(!d.interrupt());
            assert!(d.audio.is_empty());

            d.advance(first_deadline, mem);
            assert_eq!(
                d.audio[0].samples,
                [0x1234, -0x2345, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -7, 11]
            );
            assert!(d.interrupt());
            assert_eq!(d.read16(0x0A) & CSR_INTS, CSR_AIDINT);
            d.write16(0x0A, masks | CSR_AIDINT);

            let second_deadline = first_deadline + 2 * eight_frames;
            d.advance(second_deadline - 1, mem);
            assert!(!d.interrupt());
            assert_eq!(d.audio[0].samples.len(), 16);

            d.advance(second_deadline, mem);
            assert_eq!(d.audio.len(), 1);
            let batch = &d.audio[0];
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples.len(), 48);
            assert_eq!(batch.samples[16..18], [-0x124, 0x4567]);
            assert!(batch.samples[18..].iter().all(|&sample| sample == 0));
            assert!(d.interrupt());
            assert_eq!(d.read16(0x0A) & CSR_INTS, CSR_AIDINT);
            assert_eq!(mail(d), None);
        }
        assert_eq!(restored.audio[0].samples, d.audio[0].samples);
    }

    #[test]
    fn aram_dma_copies_and_raises_arint() {
        const END: u64 = 2 * ARAM_BURST_CYCLES;
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        mem.write_u32(0x8100_0000, 0xDEAD_BEEF).unwrap();
        mem.write_u32(0x8100_0020, 0x1234_5678).unwrap();
        // MRAM 0x01000000 -> ARAM 0x40 (MEM2 on the Wii), two bursts.
        for (off, v) in [
            (0x20, 0x0100),
            (0x22, 0),
            (0x24, 0),
            (0x26, 0x40),
            (0x28, 0),
            (0x2A, 0x40),
        ] {
            d.write16(off, v);
        }
        assert_eq!(d.read16(0x0A) & CSR_ARINT, 0);
        d.advance(1, &mut mem);
        assert_eq!(mem.read_u32(0x9000_0040), Ok(0xDEAD_BEEF));
        assert_eq!(mem.read_u32(0x9000_0060), Ok(0x1234_5678));
        assert_eq!(d.read16(0x0A) & (CSR_ARAM_BUSY | CSR_ARINT), CSR_ARAM_BUSY);
        let mut snapshot = Snap::saver();
        d.snap(&mut snapshot);
        snapshot.tag(b"NEXT");
        let mut restored = Dsp::default();
        load_with_trailing_section(&mut restored, snapshot.into_bytes());
        mem.write_u32(0x9000_0040, 0xFEED_0123).unwrap();

        restored.advance(END - 1, &mut mem);
        assert_eq!(
            restored.read16(0x0A) & (CSR_ARAM_BUSY | CSR_ARINT),
            CSR_ARAM_BUSY
        );
        restored.advance(END, &mut mem);
        assert_eq!(
            restored.read16(0x0A) & (CSR_ARAM_BUSY | CSR_ARINT),
            CSR_ARINT
        );
        assert_eq!(mem.read_u32(0x9000_0040), Ok(0xFEED_0123));
        d.advance(END, &mut mem);
        assert_ne!(d.read16(0x0A) & CSR_ARINT, 0);
        // Writing 1 clears it.
        d.write16(0x0A, CSR_ARINT);
        assert_eq!(d.read16(0x0A) & CSR_ARINT, 0);
    }

    #[test]
    fn aram_dma_overlapping_ranges_use_memmove_semantics() {
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let source = 0x9000_0040;
        let destination = 0x9000_0060;
        let bytes: Vec<u8> = (0..64).map(|n| n as u8).collect();
        mem.ram_mut(source, bytes.len())
            .unwrap()
            .copy_from_slice(&bytes);

        // The ARAM address resolves into the same MEM2 backing as MRAM here;
        // the ranges overlap by 32 bytes.
        for (off, value) in [
            (0x20, 0x1000),
            (0x22, 0x0040),
            (0x24, 0x0000),
            (0x26, 0x0060),
            (0x28, 0x0000),
            (0x2A, 0x0040),
        ] {
            d.write16(off, value);
        }
        d.advance(1, &mut mem);

        assert_eq!(mem.ram(destination, 64).unwrap(), &bytes[..]);
    }

    #[test]
    fn legacy_aram_dma_finishes_on_the_following_hardware_poll() {
        let mut d = Dsp::default();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        mem.write_u32(0x8000_0100, 0x0123_ABCD).unwrap();
        for (off, value) in [(0x22, 0x100), (0x26, 0x40), (0x2A, 0x20)] {
            d.write16(off, value);
        }
        let snapshot = legacy_dsp_snapshot(&mut d, b"DSP6");
        let mut restored = Dsp::default();
        load_with_trailing_section(&mut restored, snapshot);
        assert_eq!(
            restored.read16(0x0A) & (CSR_ARAM_BUSY | CSR_ARINT),
            CSR_ARAM_BUSY
        );
        restored.advance(1, &mut mem);
        assert_eq!(mem.read_u32(0x9000_0040), Ok(0x0123_ABCD));
        assert_eq!(
            restored.read16(0x0A) & (CSR_ARAM_BUSY | CSR_ARINT),
            CSR_ARINT
        );
    }
}
