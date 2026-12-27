//! GX on its own thread, as Dolphin's dual-core mode runs it, but with the
//! game-visible timing unchanged.
//!
//! The game thread runs a light [`Scanner`] over the FIFO stream. It finds
//! each command's length, raises the PE events (finish, tokens) at the same
//! point as inline decoding, copies display lists into the stream, and
//! resolves indexed XF loads. The [`Gpu`] on the worker thread does the rest
//! (vertex loading, transform, lighting, textures, EFB copies) from that
//! stream.
//!
//! The game thread waits for the worker at every PE event and when it takes
//! a field's output: at those points the worker has read everything the game
//! sent before, as the real GPU has once it signals finish. Vertex arrays and
//! textures are still read from guest RAM by the worker in between (a
//! [`RamView`]), as the real GPU reads them.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;

use guest_mem::{Mem, RamView};

use crate::brres::{
    self, MaterialSampler, ModelDrawMaterial, ModelDrawPlan, ModelDrawPose, ModelInjectError,
    OpaqueDrawPlan, OpaqueMaterial, OpaquePose,
};
use crate::host_draw::{DisplayListSequence, HostInsertError};
use crate::host_rlyt::{
    self, AnimationFrame, GroupClip, LoadedPictureLayout, LoadedPicturePattern, PictureAnimation,
    PictureFrame, PictureLayout,
};
use crate::u8_archive;
use crate::vertex::{Cp, Layout};
use crate::{
    be32, DisplayListCall, DisplayListPayload, Event, FifoMemoryRead, Gpu, Output, Raster, Rect,
};

/// Commands are sent to the worker in batches of about this many bytes.
const BATCH: usize = 16 << 10;

/// Finds command boundaries and PE events in the FIFO stream and rewrites
/// the commands that read RAM by address (display lists, indexed XF loads)
/// into plain commands, so the worker sees the bytes as they were when the
/// game sent them.
#[derive(Default)]
pub struct Scanner {
    cp: Cp,
    /// Draw sizes per VAT, valid until the next CP load.
    sizes: [Option<usize>; 8],
    /// BP 0x47 and 0x48 (tokens) and the BP write mask, for token values.
    tokens: [u32; 2],
    mask: u32,
    /// An incomplete command from the last call.
    pending: Vec<u8>,
}

impl Scanner {
    fn new() -> Self {
        Self {
            mask: 0xFF_FFFF,
            ..Default::default()
        }
    }

    /// Scans `bytes` after any incomplete command from before; complete
    /// commands go to `out` (rewritten where needed) and PE events to
    /// `events`. Returns true if it met an invalid opcode (the worker should
    /// then drop the rest of its batch, as inline decoding drops its buffer).
    ///
    /// This runs for every 32-byte burst, so it allocates nothing: with
    /// nothing left over (the usual case) it scans `bytes` where they are,
    /// and otherwise appends them to the leftover and scans that buffer.
    fn feed(
        &mut self,
        bytes: &[u8],
        mem: &Mem,
        out: &mut Vec<u8>,
        events: &mut Vec<Event>,
        mut observe: impl FnMut(usize, FifoMemoryRead<'_>),
    ) -> bool {
        let mut buf = std::mem::take(&mut self.pending);
        let bad = if buf.is_empty() {
            let (at, bad) = self.scan(bytes, mem, out, events, None, &mut observe);
            if !bad {
                buf.extend_from_slice(&bytes[at.min(bytes.len())..]);
            }
            bad
        } else {
            buf.extend_from_slice(bytes);
            let (at, bad) = self.scan(&buf, mem, out, events, None, &mut observe);
            buf.drain(..at.min(buf.len()));
            bad
        };
        if bad {
            buf.clear();
        }
        self.pending = buf;
        bad
    }

    fn draw_size(&mut self, vat: usize) -> usize {
        *self.sizes[vat].get_or_insert_with(|| Layout::new(&self.cp, vat).size)
    }

    /// Mirrors `Gpu::run`: returns the bytes consumed and whether an invalid
    /// opcode ended the buffer.
    fn scan(
        &mut self,
        buf: &[u8],
        mem: &Mem,
        out: &mut Vec<u8>,
        events: &mut Vec<Event>,
        parent_end: Option<usize>,
        observe: &mut impl FnMut(usize, FifoMemoryRead<'_>),
    ) -> (usize, bool) {
        let mut at = 0;
        while at < buf.len() {
            let rest = &buf[at..];
            let op = rest[0];
            let need = match op {
                0x00 | 0x44 | 0x48 => 1,
                0x08 => 6,
                0x10 => {
                    if rest.len() < 5 {
                        break;
                    }
                    5 + 4 * (((be32(&rest[1..]) >> 16) & 0xF) as usize + 1)
                }
                0x20 | 0x28 | 0x30 | 0x38 => 5,
                0x40 => 9,
                0x61 => 5,
                0x80..=0xBF => {
                    if rest.len() < 3 {
                        break;
                    }
                    let n = u16::from_be_bytes([rest[1], rest[2]]) as usize;
                    3 + n * self.draw_size((op & 7) as usize)
                }
                _ => {
                    // Inline decoding drops the rest of the buffer (of the
                    // list, inside one). At top level the worker gets the
                    // byte, counts it, and drops the rest of its batch.
                    if parent_end.is_none() {
                        out.push(op);
                    }
                    return (buf.len(), true);
                }
            };
            if rest.len() < need {
                break;
            }
            let cmd = &rest[..need];
            match op {
                0x08 => {
                    self.cp.load(cmd[1], be32(&cmd[2..]));
                    self.sizes = [None; 8];
                    out.extend_from_slice(cmd);
                }
                0x20 | 0x28 | 0x30 | 0x38 => {
                    // Indexed XF load: the words as they are now, as plain
                    // XF writes (one per word, skipping words outside RAM as
                    // the inline decoder does).
                    let v = be32(&cmd[1..]);
                    let array = 12 + ((op >> 3) & 3) as usize;
                    let (index, size, addr) = (v >> 16, ((v >> 12) & 0xF) + 1, v & 0xFFF);
                    let src =
                        self.cp.array_base[array].wrapping_add(index * self.cp.array_stride[array]);
                    let end = parent_end.unwrap_or(at + need);
                    let mut observe_word = |i, data| {
                        observe(
                            end,
                            FifoMemoryRead::IndexedXfWord {
                                op,
                                addr: src.wrapping_add(4 * i),
                                xf: addr + i,
                                list_offset: parent_end.map(|_| at),
                                data,
                            },
                        );
                    };
                    match mem.ram(src, 4 * size as usize) {
                        Some(words) => {
                            for (i, word) in words.as_chunks::<4>().0.iter().enumerate() {
                                observe_word(i as u32, Some(word));
                            }
                            out.push(0x10);
                            out.extend_from_slice(&(((size - 1) << 16) | addr).to_be_bytes());
                            out.extend_from_slice(words);
                        }
                        None => {
                            for i in 0..size {
                                let word = mem.ram(src.wrapping_add(4 * i), 4);
                                observe_word(i, word);
                                if let Some(w) = word {
                                    out.push(0x10);
                                    out.extend_from_slice(&(addr + i).to_be_bytes());
                                    out.extend_from_slice(w);
                                }
                            }
                        }
                    }
                }
                0x40 => {
                    let (addr, size) = (be32(&cmd[1..]), be32(&cmd[5..]));
                    let end = at + need;
                    if let Some(parent_end) = parent_end {
                        observe(
                            parent_end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::NestedSkipped { list_offset: at },
                            },
                        );
                    } else if let Some(list) = mem.ram(addr, size as usize) {
                        // RAM stays stable while the game thread scans.
                        observe(
                            end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::Read(list),
                            },
                        );
                        self.scan(list, mem, out, events, Some(end), observe);
                    } else {
                        observe(
                            end,
                            FifoMemoryRead::DisplayList {
                                addr,
                                size,
                                payload: DisplayListPayload::Unavailable,
                            },
                        );
                    }
                }
                0x61 => {
                    let v = be32(&cmd[1..]);
                    let reg = (v >> 24) as usize;
                    let val = v & 0xFF_FFFF;
                    if reg == 0xFE {
                        self.mask = val;
                    } else {
                        let mask = std::mem::replace(&mut self.mask, 0xFF_FFFF);
                        match reg {
                            0x45 => events.push(Event::Finish),
                            0x47 | 0x48 => {
                                let t = &mut self.tokens[reg - 0x47];
                                *t = (*t & !mask) | (val & mask);
                                events.push(if reg == 0x47 {
                                    Event::TokenInt(*t as u16)
                                } else {
                                    Event::Token(*t as u16)
                                });
                            }
                            _ => {}
                        }
                    }
                    out.extend_from_slice(cmd);
                }
                _ => out.extend_from_slice(cmd),
            }
            at += need;
        }
        (at, false)
    }
}

enum Msg {
    /// Complete commands (an invalid opcode can only be the last byte).
    Data(Vec<u8>),
    // Explicit host calls carry their own reply so frame replies keep order.
    Host(Box<dyn FnOnce(&mut Gpu) + Send>),
    Poke {
        x: u32,
        y: u32,
        value: u32,
        z: bool,
    },
    Writeback(u32, Vec<u8>),
    Recycle(Box<Output>),
    Records(bool),
    GpuVertices(bool),
    Patches(bool),
    /// Reply once everything before has been decoded.
    Sync,
    /// Reply with the field's output.
    TakeOutput,
    Drop(bool),
    Wide(f32),
    World(Option<crate::WorldCamera>),
    Views([Option<crate::xf::View>; 4]),
    /// Reply with the registers saved ([`Gpu::snap_regs`]).
    SaveRegs,
    /// Load registers saved by `SaveRegs`.
    LoadRegs(Vec<u8>),
    /// Use this texture pack ([`Gpu::set_texture_pack`]).
    TexturePack(Option<Box<crate::replace::Pack>>),
}

enum Reply {
    Synced,
    Output(Box<Output>),
    Regs(Vec<u8>),
}

/// The worker thread and the game thread's side of it.
pub struct GxThread {
    scanner: Scanner,
    batch: Vec<u8>,
    to: Option<Sender<Msg>>,
    from: Receiver<Reply>,
    handle: Option<JoinHandle<()>>,
    /// Time the game thread spent waiting for the worker.
    pub waited: std::time::Duration,
    /// `NSMBW_GX_CAPTURE` ([`crate::capture`]).
    capture: Option<Box<Capturing>>,
    output_requested: bool,
}

/// A capture being taken: the file, the fields still to start and to
/// take, and what is taken so far.
struct Capturing {
    path: std::path::PathBuf,
    /// Fields to let pass before the first one taken.
    wait: u64,
    left: usize,
    /// RAM and registers are taken at the first command of the first field.
    started: bool,
    cap: crate::capture::Capture,
    field: Vec<crate::capture::Rec>,
    /// The game camera set last, which the first field starts with.
    world: Option<crate::WorldCamera>,
}

fn worker(mut gpu: Gpu, ram: RamView, msgs: Receiver<Msg>, replies: Sender<Reply>) {
    let mut events = Vec::new();
    // Time spent decoding this field (`Output::busy`).
    let mut busy = std::time::Duration::ZERO;
    // Of the time in `feed`, waiting for the transform thread.
    let mut back_waits = std::time::Duration::ZERO;
    for msg in msgs {
        match msg {
            Msg::Data(bytes) => {
                let (t, w) = (std::time::Instant::now(), gpu.waited_for_transform());
                gpu.feed(&bytes, &ram, &mut events);
                let waited = gpu.waited_for_transform() - w;
                busy += t.elapsed().saturating_sub(waited);
                back_waits += waited;
                events.clear();
            }
            Msg::Host(operation) => operation(&mut gpu),
            Msg::Poke { x, y, value, z } => gpu.poke(x, y, value, z),
            Msg::Writeback(addr, bytes) => gpu.note_writeback(addr, &bytes),
            Msg::Recycle(out) => gpu.recycle(*out),
            Msg::Records(on) => gpu.records_next = on,
            Msg::GpuVertices(on) => gpu.gpu_vertices = on,
            Msg::Patches(on) => gpu.patches = on,
            Msg::Drop(on) => gpu.set_drop(on),
            Msg::Wide(a) => gpu.set_wide(a),
            Msg::World(c) => gpu.set_world(c),
            Msg::Views(v) => gpu.set_views(v),
            Msg::Sync => {
                // Let the transform thread get on with what is decoded.
                gpu.flush_back();
                if replies.send(Reply::Synced).is_err() {
                    return;
                }
            }
            Msg::TakeOutput => {
                let mut out = gpu.take_output();
                out.busy[0] = std::mem::take(&mut busy);
                out.busy[2] = std::mem::take(&mut back_waits);
                if replies.send(Reply::Output(Box::new(out))).is_err() {
                    return;
                }
            }
            Msg::SaveRegs => {
                let mut s = guest_mem::snap::Snap::saver();
                gpu.snap_regs(&mut s);
                if replies.send(Reply::Regs(s.into_bytes())).is_err() {
                    return;
                }
            }
            Msg::LoadRegs(bytes) => {
                // Checked by the game thread before it was sent.
                gpu.snap_regs(&mut guest_mem::snap::Snap::loader(bytes));
            }
            Msg::TexturePack(pack) => gpu.set_texture_pack(pack.map(|p| *p)),
        }
    }
}

impl GxThread {
    /// Moves `gpu` to a new thread reading RAM through `ram`, with its
    /// transform half on a third. Both threads run `on_start` first (the
    /// frontend raises their priority with it).
    pub fn spawn(mut gpu: Gpu, ram: RamView, on_start: fn()) -> Self {
        gpu.start_transform_thread(on_start);
        let (to, msgs) = channel();
        let (replies, from) = channel();
        let handle = std::thread::Builder::new()
            .name("gx".into())
            .spawn(move || {
                on_start();
                worker(gpu, ram, msgs, replies)
            })
            .expect("GX thread");
        let capture = crate::capture::requested().map(|(path, wait, left)| {
            Box::new(Capturing {
                path,
                wait,
                left,
                started: false,
                cap: Default::default(),
                field: Vec::new(),
                world: None,
            })
        });
        Self {
            scanner: Scanner::new(),
            batch: Vec::with_capacity(BATCH * 2),
            to: Some(to),
            from,
            handle: Some(handle),
            waited: Default::default(),
            capture,
            output_requested: false,
        }
    }

    fn send(&self, msg: Msg) {
        self.to
            .as_ref()
            .expect("GX thread")
            .send(msg)
            .expect("the GX thread stopped");
    }

    fn flush(&mut self) {
        if !self.batch.is_empty() {
            let batch = std::mem::replace(&mut self.batch, Vec::with_capacity(BATCH * 2));
            if let Some(c) = self.capture.as_mut().filter(|c| c.started) {
                c.field.push(crate::capture::Rec::Data(batch.clone()));
            }
            self.send(Msg::Data(batch));
        }
    }

    fn reply(&mut self) -> Reply {
        let t = std::time::Instant::now();
        let r = self.from.recv().expect("the GX thread stopped");
        self.waited += t.elapsed();
        r
    }

    fn host<T: Send + 'static>(
        &mut self,
        operation: impl FnOnce(&mut Gpu) -> T + Send + 'static,
    ) -> T {
        self.flush();
        let (reply, result) = std::sync::mpsc::sync_channel(1);
        self.send(Msg::Host(Box::new(move |gpu| {
            let _ = reply.send(operation(gpu));
        })));
        let start = std::time::Instant::now();
        let result = result.recv().expect("the GX thread stopped");
        self.waited += start.elapsed();
        result
    }

    /// The worker has decoded everything sent so far.
    fn sync(&mut self) {
        self.flush();
        self.send(Msg::Sync);
        match self.reply() {
            Reply::Synced => {}
            _ => unreachable!("unrequested reply"),
        }
    }

    fn feed(&mut self, bytes: &[u8], mem: &Mem, events: &mut Vec<Event>) {
        self.feed_observed(bytes, mem, events, |_, _| {});
    }

    fn feed_observed(
        &mut self,
        bytes: &[u8],
        mem: &Mem,
        events: &mut Vec<Event>,
        observe: impl FnMut(usize, FifoMemoryRead<'_>),
    ) {
        if self
            .capture
            .as_ref()
            .is_some_and(|c| c.wait == 0 && !c.started)
        {
            self.start_capture(mem);
        }
        let before = events.len();
        let bad = self
            .scanner
            .feed(bytes, mem, &mut self.batch, events, observe);
        if bad || self.batch.len() >= BATCH {
            self.flush();
        }
        if events.len() > before {
            // The game will act on these (a finish or a token): the GPU has
            // read everything before them.
            self.sync();
        }
    }

    fn request_output(&mut self) {
        self.flush();
        self.send(Msg::TakeOutput);
        self.output_requested = true;
        self.capture_field_done();
    }

    /// RAM and the decoder's registers as the first captured field starts.
    fn start_capture(&mut self, mem: &Mem) {
        self.flush();
        self.send(Msg::SaveRegs);
        let regs = match self.reply() {
            Reply::Regs(r) => r,
            _ => unreachable!("unrequested reply"),
        };
        let c = self.capture.as_mut().expect("capturing");
        c.cap.regs = regs;
        c.cap.mem1 = mem
            .ram(0x8000_0000, guest_mem::MEM1_SIZE)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        c.cap.mem2 = mem
            .ram(0x9000_0000, guest_mem::MEM2_SIZE)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        c.started = true;
        c.field.push(crate::capture::Rec::World(c.world));
        println!("gx capture: from this field, {} fields", c.left);
    }

    /// A field ends: counted towards the first captured one, or kept.
    fn capture_field_done(&mut self) {
        let Some(c) = self.capture.as_mut() else {
            return;
        };
        if !c.started {
            c.wait = c.wait.saturating_sub(1);
            return;
        }
        c.cap.fields.push(std::mem::take(&mut c.field));
        c.left = c.left.saturating_sub(1);
        if c.left == 0 {
            let c = self.capture.take().expect("capturing");
            match std::fs::write(&c.path, c.cap.write()) {
                Ok(()) => println!(
                    "gx capture: {} fields written to {}",
                    c.cap.fields.len(),
                    c.path.display()
                ),
                Err(e) => eprintln!("gx capture: {}: {e}", c.path.display()),
            }
        }
    }

    fn finish_output(&mut self) -> Output {
        match self.reply() {
            Reply::Output(out) => {
                self.output_requested = false;
                *out
            }
            _ => unreachable!("unrequested reply"),
        }
    }
}

impl guest_mem::snap::Snapshot for Scanner {
    fn snap(&mut self, s: &mut guest_mem::snap::Snap) {
        guest_mem::snap!(s; self.cp, self.tokens, self.mask, self.pending);
        if s.loading() {
            self.sizes = [None; 8];
        }
    }
}

impl guest_mem::snap::Snapshot for GpuPort {
    /// The game thread's scanner state, then the decoder's registers as a
    /// nested block (inline, the scanner part is taken from the decoder),
    /// so states move between inline and threaded decoding.
    fn snap(&mut self, s: &mut guest_mem::snap::Snap) {
        s.tag(b"GX  ");
        match self {
            Self::Inline(gpu) => {
                let mut sc = Scanner {
                    cp: gpu.cp.clone(),
                    tokens: [gpu.bp[0x47], gpu.bp[0x48]],
                    mask: gpu.bp_mask,
                    pending: gpu.pending.clone(),
                    ..Scanner::new()
                };
                sc.snap(s);
                let mut regs = Vec::new();
                if !s.loading() {
                    let mut inner = guest_mem::snap::Snap::saver();
                    gpu.snap_regs(&mut inner);
                    regs = inner.into_bytes();
                }
                regs.snap(s);
                if s.loading() {
                    let mut inner = guest_mem::snap::Snap::loader(regs);
                    gpu.snap_regs(&mut inner);
                    if inner.finish().is_err() {
                        s.fail();
                    }
                }
            }
            Self::Thread(t) => {
                t.scanner.snap(s);
                let mut regs = Vec::new();
                if !s.loading() {
                    t.flush();
                    t.send(Msg::SaveRegs);
                    regs = match t.reply() {
                        Reply::Regs(r) => r,
                        _ => unreachable!("unrequested reply"),
                    };
                }
                regs.snap(s);
                if s.loading() {
                    let mut check = Gpu::default();
                    let mut inner = guest_mem::snap::Snap::loader(regs.clone());
                    check.snap_regs(&mut inner);
                    if inner.finish().is_err() {
                        s.fail();
                        return;
                    }
                    t.flush();
                    t.send(Msg::LoadRegs(regs));
                }
            }
        }
    }
}

impl Drop for GxThread {
    fn drop(&mut self) {
        drop(self.to.take());
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// GX decoding inline on the game thread, or on its own thread.
pub enum GpuPort {
    Inline(Box<Gpu>),
    Thread(Box<GxThread>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostPortError {
    OutputPending,
    CaptureUnsupported,
    Injection(ModelInjectError),
    Resource(brres::Error),
    Layout(host_rlyt::Error),
    LayoutInsert(HostInsertError),
}

impl Default for GpuPort {
    fn default() -> Self {
        Self::Inline(Box::default())
    }
}

impl GpuPort {
    /// Time the game thread has waited for the GX thread so far.
    pub fn waited(&self) -> std::time::Duration {
        match self {
            GpuPort::Thread(t) => t.waited,
            GpuPort::Inline(_) => Default::default(),
        }
    }

    /// Moves decoding to its own thread (no-op if it already is); its
    /// threads run `on_start` first.
    pub fn start_thread(&mut self, ram: RamView, on_start: fn()) {
        if let Self::Inline(gpu) = std::mem::take(self) {
            *self = Self::Thread(Box::new(GxThread::spawn(*gpu, ram, on_start)));
        }
    }

    /// Bytes the GP reads from its FIFO; PE events go to `events`.
    pub fn feed(&mut self, bytes: &[u8], mem: &Mem, events: &mut Vec<Event>) {
        match self {
            Self::Inline(gpu) => gpu.feed(bytes, mem, events),
            Self::Thread(t) => t.feed(bytes, mem, events),
        }
    }

    /// Feeds a contiguous linked FIFO slice starting at raw stream `offset`.
    /// Calls the observer synchronously for display lists completed by this
    /// slice. The slice's end offset must fit in `u64`. Payload bytes are
    /// borrowed for the duration of each callback.
    pub fn feed_with_display_lists(
        &mut self,
        bytes: &[u8],
        mem: &Mem,
        events: &mut Vec<Event>,
        offset: u64,
        mut observe: impl FnMut(DisplayListCall<'_>),
    ) {
        self.feed_with_memory_reads(bytes, mem, events, offset, |fifo_end, read| {
            if let FifoMemoryRead::DisplayList {
                addr,
                size,
                payload,
            } = read
            {
                observe(DisplayListCall {
                    fifo_end,
                    addr,
                    size,
                    payload,
                });
            }
        });
    }

    /// Report FIFO memory reads with the raw end offset of their top-level command.
    pub fn feed_with_memory_reads(
        &mut self,
        bytes: &[u8],
        mem: &Mem,
        events: &mut Vec<Event>,
        offset: u64,
        mut observe: impl FnMut(u64, FifoMemoryRead<'_>),
    ) {
        let pending = match self {
            Self::Inline(gpu) => gpu.pending.len(),
            Self::Thread(thread) => thread.scanner.pending.len(),
        };
        let observe = |end: usize, read: FifoMemoryRead<'_>| {
            // A complete command consumes at least one byte from this slice.
            // Its start may precede a gap of unlinked raw FIFO bytes.
            let fifo_end = offset + (end - pending) as u64;
            observe(fifo_end, read);
        };
        match self {
            Self::Inline(gpu) => gpu.feed_observed(bytes, mem, events, observe),
            Self::Thread(thread) => thread.feed_observed(bytes, mem, events, observe),
        }
    }

    /// Checks whether an explicit host submission can proceed before a
    /// hardware caller drains earlier MMIO work into this port. FIFO packet
    /// boundaries are checked separately after that drain.
    pub fn host_work_ready(&self) -> Result<(), HostPortError> {
        if let Self::Thread(thread) = self {
            if thread.output_requested {
                return Err(HostPortError::OutputPending);
            }
            // FIFO captures have no representation for host draw packets.
            if thread.capture.is_some() {
                return Err(HostPortError::CaptureUnsupported);
            }
        }
        Ok(())
    }

    /// Submits opaque draws at the port's current FIFO command boundary.
    pub fn submit_opaque_draws(
        &mut self,
        plan: &OpaqueDrawPlan<'_>,
        pose: &OpaquePose<'_>,
        materials: &[Option<OpaqueMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), HostPortError> {
        self.submit_model_draws(plan, pose, materials, scissor)
    }

    /// Submits an authored model draw pass at the current FIFO command boundary.
    /// Threaded decoding receives all preceding complete commands before the draw.
    pub fn submit_model_draws(
        &mut self,
        plan: &ModelDrawPlan<'_>,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<(), HostPortError> {
        self.host_work_ready()?;
        let submitted = match self {
            Self::Inline(gpu) => gpu.submit_model_draws(plan, pose, materials, scissor),
            Self::Thread(thread) => {
                if !thread.scanner.pending.is_empty() {
                    return Err(HostPortError::Injection(ModelInjectError::IncompleteFifo));
                }
                let mut draws = Output::default();
                plan.append_to(&mut draws, pose, materials, scissor)
                    .map_err(|error| HostPortError::Injection(ModelInjectError::Submit(error)))?;
                if draws.cmds.is_empty() {
                    return Ok(());
                }
                thread.host(move |gpu| gpu.submit_model_packet(draws))
            }
        };
        submitted.map_err(HostPortError::Injection)
    }

    /// Checks a caller-owned FIFO span and commits its host replacement as
    /// one operation. The caller retains the original FIFO until `Ok(true)`.
    /// The host plan must reproduce the selected guest triangles. This check
    /// verifies packet boundaries and order, while the caller verifies parity.
    pub fn replace_pure_model_fifo(
        &mut self,
        fifo: &[u8],
        plan: &ModelDrawPlan<'_>,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<bool, HostPortError> {
        self.replace_pure_model_fifo_spans(&[fifo], plan, pose, materials, scissor)
    }

    /// Checks each bounded triangle span using the same live CP state, then
    /// commits one host packet. A triangle command may not cross span
    /// boundaries, just as it may not cross CALL_DL payloads in the GX parser.
    /// The caller retains the original FIFO until `Ok(true)`.
    pub fn replace_pure_model_fifo_spans(
        &mut self,
        spans: &[&[u8]],
        plan: &ModelDrawPlan<'_>,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<bool, HostPortError> {
        self.host_work_ready()?;
        if matches!(self, Self::Thread(thread) if !thread.scanner.pending.is_empty()) {
            return Ok(false);
        }
        let mut draws = Output::default();
        plan.append_to(&mut draws, pose, materials, scissor)
            .map_err(|error| HostPortError::Injection(ModelInjectError::Submit(error)))?;
        if !plan.supports_staged_primitives(pose, false) {
            return Ok(false);
        }
        let replaced = match self {
            Self::Inline(gpu) => gpu.replace_model_packet(spans.iter().copied(), draws),
            Self::Thread(thread) => {
                let spans: Vec<_> = spans.iter().map(|span| span.to_vec()).collect();
                thread.host(move |gpu| {
                    gpu.replace_model_packet(spans.iter().map(Vec::as_slice), draws)
                })
            }
        };
        replaced.map_err(HostPortError::Injection)
    }

    /// Checks all bounded lists under their staged CP formats, then commits
    /// the complete host packet and retains the checked setup for later FIFO.
    /// Each list contains either triangle commands or whitelisted setup. A
    /// strip or a mesh with COLOR1 requires the full primitive sequence and
    /// indexed formats to match the visible MDL0 meshes.
    /// The caller verifies RAM payload identity and keeps the original FIFO
    /// until `Ok(true)`.
    #[expect(clippy::too_many_arguments, reason = "preserve the public FIFO replacement API")]
    pub fn replace_model_fifo_with_setup(
        &mut self,
        mem: &Mem,
        sequence: &DisplayListSequence,
        spans: &[&[u8]],
        plan: &ModelDrawPlan<'_>,
        pose: &ModelDrawPose<'_>,
        materials: &[Option<ModelDrawMaterial<'_>>],
        scissor: Rect,
    ) -> Result<bool, HostPortError> {
        self.host_work_ready()?;
        if matches!(self, Self::Thread(thread) if !thread.scanner.pending.is_empty()) {
            return Ok(false);
        }
        let mut draws = Output::default();
        plan.append_to(&mut draws, pose, materials, scissor)
            .map_err(|error| HostPortError::Injection(ModelInjectError::Submit(error)))?;
        if !plan.supports_staged_primitives(pose, true) {
            return Ok(false);
        }
        let authored: Vec<_> = plan
            .draws()
            .iter()
            .filter(|draw| pose.visible_bones[usize::from(draw.visibility_bone_id)])
            .map(|draw| {
                plan.mesh(draw.shape_id)
                    .expect("validated model draw shape")
                    .primitives
                    .clone()
            })
            .collect();
        let replaced = match self {
            Self::Inline(gpu) => gpu.replace_model_sequence(mem, sequence, spans, &authored, draws),
            Self::Thread(thread) => {
                let ram = mem.view();
                let staged = sequence.clone();
                let spans: Vec<_> = spans.iter().map(|span| span.to_vec()).collect();
                let result = thread.host(move |gpu| {
                    let spans: Vec<_> = spans.iter().map(Vec::as_slice).collect();
                    gpu.replace_model_sequence(&ram, &staged, &spans, &authored, draws)
                });
                if let Ok(Some(setup)) = &result {
                    // The worker already consumed this same setup. Retain the
                    // CP and BP-mask changes in the CPU-side scanner as well.
                    let mut discard = Vec::new();
                    let mut events = Vec::new();
                    let bad = thread
                        .scanner
                        .feed(setup, mem, &mut discard, &mut events, |_, _| {});
                    debug_assert!(!bad && events.is_empty() && thread.scanner.pending.is_empty());
                }
                result
            }
        };
        replaced
            .map(|setup| setup.is_some())
            .map_err(HostPortError::Injection)
    }

    /// Registers a checked material's authored samplers on this decoder's texture cache.
    pub fn upload_mdl0_sampler(
        &mut self,
        archive: &brres::Archive<'_>,
        model_name: &[u8],
        material_name: &[u8],
    ) -> Result<Option<MaterialSampler>, HostPortError> {
        self.host_work_ready()?;
        let Some(recipe) = archive
            .sampler_recipe(model_name, material_name)
            .map_err(HostPortError::Resource)?
        else {
            return Ok(None);
        };
        self.upload_sampler_recipe(recipe).map(Some)
    }

    /// Samples an exact raw-named PAT0 v4 clip and leases the selected
    /// TEXMAP0 and optional TEXMAP1 samplers. The caller supplies the frame after
    /// applying playback policy. A finite frame outside the key range holds
    /// the first or last key, and an unbound material retains its base image.
    /// Model and animation archives may be shared or separate. The model
    /// archive supplies the named textures and palettes for both.
    /// A missing clip, model or material returns `Ok(None)`.
    pub fn upload_mdl0_pat0_sampler(
        &mut self,
        archive: &brres::Archive<'_>,
        model_name: &[u8],
        material_name: &[u8],
        animations: &brres::Archive<'_>,
        animation_name: &[u8],
        frame: f32,
    ) -> Result<Option<MaterialSampler>, HostPortError> {
        self.host_work_ready()?;
        let Some(recipe) = archive
            .pat0_sampler_recipe(model_name, material_name, animations, animation_name, frame)
            .map_err(HostPortError::Resource)?
        else {
            return Ok(None);
        };
        self.upload_sampler_recipe(recipe).map(Some)
    }

    fn upload_sampler_recipe(
        &mut self,
        recipe: brres::SamplerRecipe<&[u8]>,
    ) -> Result<MaterialSampler, HostPortError> {
        let uploaded = match self {
            Self::Inline(gpu) => recipe.upload(gpu, true),
            Self::Thread(thread) => {
                let owned = recipe.into_owned();
                thread.host(move |gpu| owned.upload(gpu, true))
            }
        };
        uploaded.map_err(HostPortError::Resource)
    }

    /// Drops a port-owned sampler, retiring it after all dependent outputs
    /// have been recycled or dropped. Standalone uploads release immediately.
    pub fn release_mdl0_sampler(&mut self, sampler: MaterialSampler) {
        let Some(ids) = sampler.into_standalone_ids() else {
            return;
        };
        match self {
            Self::Inline(gpu) => gpu.textures.release_host_ids(ids),
            Self::Thread(thread) => thread.host(move |gpu| gpu.textures.release_host_ids(ids)),
        }
    }

    /// Resolves an exact archive layout and its TPL materials on this port.
    /// Invalid resources leave pending uploads and texture IDs untouched.
    pub fn load_rlyt_layout(
        &mut self,
        archive: &u8_archive::Archive<'_>,
        layout_path: &[u8],
        resource_root: &[u8],
        raster: Raster,
    ) -> Result<LoadedPictureLayout, HostPortError> {
        self.host_work_ready()?;
        let (layout, recipe) = PictureLayout::prepare_from_u8(archive, layout_path, resource_root)
            .map_err(HostPortError::Layout)?;
        match self {
            Self::Inline(gpu) => recipe.upload_layout(gpu, raster, layout),
            Self::Thread(thread) => {
                let owned = recipe.into_owned();
                thread.host(move |gpu| owned.upload_layout(gpu, raster, layout))
            }
        }
        .map_err(HostPortError::Layout)
    }

    /// Resolves a named layout and pattern clip from the same archive.
    /// All replacement images are checked before reserving their shared lease.
    pub fn load_rlyt_pattern_layout(
        &mut self,
        archive: &u8_archive::Archive<'_>,
        layout_path: &[u8],
        animation_path: &[u8],
        resource_root: &[u8],
        raster: Raster,
    ) -> Result<LoadedPicturePattern, HostPortError> {
        self.host_work_ready()?;
        let (layout, recipe) = PictureLayout::prepare_from_u8(archive, layout_path, resource_root)
            .map_err(HostPortError::Layout)?;
        let animation =
            PictureAnimation::from_u8(archive, animation_path).map_err(HostPortError::Layout)?;
        let pattern = recipe
            .prepare_pattern(&layout, &animation, archive, resource_root)
            .map_err(HostPortError::Layout)?;
        match self {
            Self::Inline(gpu) => {
                recipe.upload_pattern_layout(gpu, raster, layout, animation, pattern)
            }
            Self::Thread(thread) => {
                let recipe = recipe.into_owned();
                let pattern = pattern.into_owned();
                thread.host(move |gpu| {
                    recipe.upload_pattern_layout(gpu, raster, layout, animation, pattern)
                })
            }
        }
        .map_err(HostPortError::Layout)
    }

    /// Inserts a layout loaded on this port at a complete FIFO command boundary.
    /// Earlier copies keep their order and later copies include the picture.
    /// Returns false when the layout contributes no draws.
    pub fn submit_rlyt_layout(
        &mut self,
        layout: &LoadedPictureLayout,
        pixels: Rect,
        scissor: Rect,
        depth: f32,
    ) -> Result<bool, HostPortError> {
        self.submit_picture(layout, pixels, scissor, depth, None, None)
    }

    /// Samples a complete layout tree at an absolute frame and inserts its
    /// visible draws at the same FIFO boundary as a static picture. Missing or
    /// ambiguous pane bindings leave pending draws and texture leases intact.
    pub fn submit_animated_rlyt_layout(
        &mut self,
        layout: &LoadedPictureLayout,
        frame: AnimationFrame<'_>,
        pixels: Rect,
        scissor: Rect,
        depth: f32,
    ) -> Result<bool, HostPortError> {
        self.submit_picture(
            layout,
            pixels,
            scissor,
            depth,
            None,
            Some(PictureFrame {
                sample: frame,
                group: None,
                more: &[],
                pattern: None,
            }),
        )
    }

    /// As [Self::submit_animated_rlyt_layout], with several clips playing at
    /// once, each at its own frame and on its own pane group. Where two of them
    /// change the same thing about a pane the later one counts. Two clips for
    /// one material are refused.
    pub fn submit_animated_rlyt_clips(
        &mut self,
        layout: &LoadedPictureLayout,
        clips: &[GroupClip<'_>],
        pixels: Rect,
        scissor: Rect,
        depth: f32,
    ) -> Result<bool, HostPortError> {
        let frame = clips.split_first().map(|(first, more)| PictureFrame {
            sample: first.clip,
            group: first.group,
            more,
            pattern: None,
        });
        self.submit_picture(layout, pixels, scissor, depth, None, frame)
    }

    /// Samples a bound texture pattern at an absolute frame and inserts the
    /// layout at a complete FIFO boundary. The material's sampler is retained.
    pub fn submit_rlyt_pattern_layout(
        &mut self,
        loaded: &LoadedPicturePattern,
        frame: f32,
        pixels: Rect,
        scissor: Rect,
        depth: f32,
    ) -> Result<bool, HostPortError> {
        self.submit_picture(
            &loaded.layout,
            pixels,
            scissor,
            depth,
            None,
            Some(PictureFrame {
                sample: AnimationFrame {
                    animation: &loaded.animation,
                    frame,
                },
                group: None,
                more: &[],
                pattern: Some(&loaded.pattern),
            }),
        )
    }

    /// Replaces one VAT0 triangle list of six literal XYZ f32 / RGBA8 vertices,
    /// optionally with direct ST0 f32, and NOPs to the next 32-byte boundary.
    /// The caller retains the FIFO bytes until success and verifies that the
    /// loaded picture and live guest geometry, state and textures agree.
    pub fn replace_pure_rlyt_fifo(
        &mut self,
        fifo: &[u8],
        layout: &LoadedPictureLayout,
        pixels: Rect,
        scissor: Rect,
        depth: f32,
    ) -> Result<bool, HostPortError> {
        // Six 16- or 24-byte vertices plus the three-byte packet header.
        if !matches!(fifo.len(), 128 | 160) {
            return Ok(false);
        }
        self.submit_picture(layout, pixels, scissor, depth, Some(fifo), None)
    }

    fn submit_picture(
        &mut self,
        layout: &LoadedPictureLayout,
        pixels: Rect,
        scissor: Rect,
        depth: f32,
        fifo: Option<&[u8]>,
        animation: Option<PictureFrame<'_>>,
    ) -> Result<bool, HostPortError> {
        self.host_work_ready()?;
        let pending = match self {
            Self::Inline(gpu) => &gpu.pending,
            Self::Thread(thread) => &thread.scanner.pending,
        };
        if !pending.is_empty() {
            if fifo.is_some() {
                return Ok(false);
            }
            return Err(HostPortError::LayoutInsert(HostInsertError::IncompleteFifo));
        }
        let mut draws = Output::default();
        layout
            .layout
            .append_frame(
                &mut draws,
                pixels,
                scissor,
                &layout.materials,
                depth,
                animation,
                None,
            )
            .map_err(HostPortError::Layout)?;
        if draws.cmds.is_empty()
            || (fifo.is_some() && (draws.cmds.len() != 1 || draws.indices.len() != 6))
        {
            return Ok(false);
        }
        let textures = layout.textures.clone();
        let submit = move |gpu: &mut Gpu, fifo: Option<&[u8]>| {
            if fifo.is_some_and(|bytes| !gpu.accepts_picture_replacement(bytes)) {
                return Ok(false);
            }
            if !gpu.textures.owns_host_textures(&textures) {
                return Err(HostPortError::Layout(host_rlyt::Error::WrongGpu));
            }
            draws.host_texture_uses.push(textures);
            gpu.submit_host_draws(draws)
                .map_err(HostPortError::LayoutInsert)?;
            Ok(true)
        };
        match self {
            Self::Inline(gpu) => submit(gpu, fifo),
            Self::Thread(thread) => {
                let fifo = fifo.map(<[u8]>::to_vec);
                thread.host(move |gpu| submit(gpu, fifo.as_deref()))
            }
        }
    }

    /// Drops the layout handle. The allocating port evicts its textures after
    /// all dependent outputs have been recycled or dropped.
    pub fn release_rlyt_layout(&mut self, layout: LoadedPictureLayout) {
        drop(layout);
    }

    pub fn poke(&mut self, x: u32, y: u32, value: u32, z: bool) {
        match self {
            Self::Inline(gpu) => gpu.poke(x, y, value, z),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::Poke { x, y, value, z });
            }
        }
    }

    /// The field's output (see [`Gpu::take_output`]).
    pub fn take_output(&mut self) -> Output {
        self.request_output();
        self.finish_output()
    }

    /// Asks for the field's output without waiting for it: the GX threads
    /// finish it while the caller does something else (a paced game thread
    /// sleeps until the field's slot ends). [`GpuPort::finish_output`] takes
    /// it; nothing else may reach the GPU in between.
    pub fn request_output(&mut self) {
        if let Self::Thread(t) = self {
            t.request_output();
        }
    }

    /// The output asked for with [`GpuPort::request_output`].
    pub fn finish_output(&mut self) -> Output {
        match self {
            Self::Inline(gpu) => gpu.take_output(),
            Self::Thread(t) => t.finish_output(),
        }
    }

    pub fn recycle(&mut self, out: Output) {
        match self {
            Self::Inline(gpu) => gpu.recycle(out),
            Self::Thread(t) => t.send(Msg::Recycle(Box::new(out))),
        }
    }

    /// Whether fields from the next one carry interpolation records.
    /// The game camera for the draws sent from now on (see
    /// [`Gpu::set_world`]).
    pub fn set_world(&mut self, camera: Option<crate::WorldCamera>) {
        match self {
            Self::Inline(gpu) => gpu.set_world(camera),
            Self::Thread(t) => {
                t.flush();
                if let Some(c) = t.capture.as_mut() {
                    c.world = camera;
                    if c.started {
                        c.field.push(crate::capture::Rec::World(camera));
                    }
                }
                t.send(Msg::World(camera));
            }
        }
    }

    /// Each player's window (see [`Gpu::set_views`]).
    pub fn set_views(&mut self, views: [Option<crate::xf::View>; 4]) {
        match self {
            Self::Inline(gpu) => gpu.set_views(views),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::Views(views));
            }
        }
    }

    /// Whether EFB copies into part of a texture patch it ([`crate::Cmd::Patch`]).
    pub fn set_patches(&mut self, on: bool) {
        match self {
            Self::Inline(gpu) => gpu.patches = on,
            Self::Thread(t) => t.send(Msg::Patches(on)),
        }
    }

    /// The draws sent from now on are dropped (`on`) or drawn, in order
    /// with the commands.
    pub fn set_drop(&mut self, on: bool) {
        match self {
            Self::Inline(gpu) => gpu.set_drop(on),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::Drop(on));
            }
        }
    }

    /// The draws sent from now on widen 16:9 projections to `aspect` (0: none).
    pub fn set_wide(&mut self, aspect: f32) {
        match self {
            Self::Inline(gpu) => gpu.set_wide(aspect),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::Wide(aspect));
            }
        }
    }

    pub fn set_records(&mut self, on: bool) {
        match self {
            Self::Inline(gpu) => gpu.records_next = on,
            Self::Thread(t) => t.send(Msg::Records(on)),
        }
    }

    /// Whether triangles' vertices are left for the renderer to transform
    /// ([`Gpu::gpu_vertices`]), from the next draw on.
    pub fn set_gpu_vertices(&mut self, on: bool) {
        match self {
            Self::Inline(gpu) => gpu.gpu_vertices = on,
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::GpuVertices(on));
            }
        }
    }

    pub fn note_writeback(&mut self, addr: u32, ram: &[u8]) {
        match self {
            Self::Inline(gpu) => gpu.note_writeback(addr, ram),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::Writeback(addr, ram.to_vec()));
            }
        }
    }

    /// Draws textures from `pack` from the next draw on (`None`: the
    /// game's own); see [`crate::replace`].
    pub fn set_texture_pack(&mut self, pack: Option<crate::replace::Pack>) {
        match self {
            Self::Inline(gpu) => gpu.set_texture_pack(pack),
            Self::Thread(t) => {
                t.flush();
                t.send(Msg::TexturePack(pack.map(Box::new)));
            }
        }
    }

    /// The decoder, when it runs inline.
    pub fn inline(&self) -> Option<&Gpu> {
        match self {
            Self::Inline(gpu) => Some(gpu),
            Self::Thread(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bp(v: u32) -> [u8; 5] {
        let b = v.to_be_bytes();
        [0x61, b[0], b[1], b[2], b[3]]
    }

    #[test]
    fn display_list_trace_reads_each_invocation_at_its_fifo_completion() {
        use crate::{DisplayListCall, DisplayListPayload};

        const LIST: u32 = 0x8000_2000;
        const NESTED: u32 = 0x8000_4000;
        const UNMAPPED: u32 = 0x0c00_0000;

        #[derive(Debug, PartialEq, Eq)]
        enum Payload {
            Read(Vec<u8>),
            Unavailable,
            NestedSkipped(usize),
        }

        fn call(addr: u32) -> Vec<u8> {
            let mut cmd = vec![0x40];
            cmd.extend(addr.to_be_bytes());
            cmd.extend(32u32.to_be_bytes());
            cmd
        }

        fn list(token: u16) -> Vec<u8> {
            let mut list = Vec::new();
            list.extend(bp(0x4800_0000 | u32::from(token)));
            list.extend(call(NESTED));
            list.extend(bp(0x4a00_1c07)); // 8x8
            list.extend(bp(0x4b00_0180)); // XFB at 0x3000
            list.extend(bp(0x5200_4000));
            list.resize(32, 0);
            list
        }

        for threaded in [false, true] {
            let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
            let mut observed = GpuPort::default();
            let mut reference = GpuPort::default();
            if threaded {
                observed.start_thread(mem.view(), || {});
                reference.start_thread(mem.view(), || {});
            }
            mem.ram_mut(NESTED, 5)
                .unwrap()
                .copy_from_slice(&bp(0x4800_dead));
            mem.ram_mut(LIST, 32)
                .unwrap()
                .copy_from_slice(&list(0x9999));

            let mut traced_events = Vec::new();
            let mut ordinary_events = Vec::new();
            let mut captured = Vec::new();
            let cmd = call(LIST);
            // The prefix arrives before the selected field with tracing off.
            observed.feed(&cmd[..5], &mem, &mut traced_events);
            reference.feed(&cmd[..5], &mem, &mut ordinary_events);
            let mut feed = |offset, bytes: &[u8], mem: &Mem| {
                observed.feed_with_display_lists(
                    bytes,
                    mem,
                    &mut traced_events,
                    offset,
                    |event: DisplayListCall<'_>| {
                        let payload = match event.payload {
                            DisplayListPayload::Read(bytes) => Payload::Read(bytes.to_vec()),
                            DisplayListPayload::Unavailable => Payload::Unavailable,
                            DisplayListPayload::NestedSkipped { list_offset } => {
                                Payload::NestedSkipped(list_offset)
                            }
                        };
                        captured.push((event.fifo_end, event.addr, event.size, payload));
                    },
                );
                reference.feed(bytes, mem, &mut ordinary_events);
            };

            mem.ram_mut(LIST, 32)
                .unwrap()
                .copy_from_slice(&list(0x1234));
            let mut rest = cmd[5..].to_vec();
            rest.extend(call(UNMAPPED));
            feed(128, &rest, &mem); // The intervening raw bytes were unlinked.
            mem.ram_mut(LIST, 32)
                .unwrap()
                .copy_from_slice(&list(0x5678));
            feed(160, &cmd, &mem);

            assert_eq!(
                captured,
                [
                    (132, LIST, 32, Payload::Read(list(0x1234))),
                    (132, NESTED, 32, Payload::NestedSkipped(5)),
                    (141, UNMAPPED, 32, Payload::Unavailable),
                    (169, LIST, 32, Payload::Read(list(0x5678))),
                    (169, NESTED, 32, Payload::NestedSkipped(5)),
                ]
            );
            assert_eq!(traced_events, [Event::Token(0x1234), Event::Token(0x5678)]);
            assert_eq!(traced_events, ordinary_events);
            let output = observed.take_output();
            assert!(matches!(
                output.cmds.as_slice(),
                [
                    crate::Cmd::CopyXfb { addr: 0x3000, .. },
                    crate::Cmd::CopyXfb { addr: 0x3000, .. }
                ]
            ));
            assert_eq!(output.digest(), reference.take_output().digest());
        }
    }

    /// The same stream inline and threaded gives the same output and events,
    /// with a display list and an indexed XF load in it.
    #[test]
    fn threaded_matches_inline() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        // A display list at 0x80001000: a token, then a BP write.
        let mut list = Vec::new();
        list.extend(bp(0x48_00_12_34));
        list.extend(bp(0x41_00_00_18));
        list.resize(32, 0);
        mem.ram_mut(0x8000_1000, 32).unwrap().copy_from_slice(&list);
        // XF array 12 at 0x80002000: one matrix row.
        for (i, w) in [1.0f32, 2.0, 3.0, 4.0].iter().enumerate() {
            mem.write_u32(0x8000_2000 + 4 * i as u32, w.to_bits())
                .unwrap();
        }
        let mut s = Vec::new();
        s.extend([0x08, 0xAC, 0x00, 0x00, 0x20, 0x00]); // CP array base 12 = 0x2000
        s.extend([0x08, 0xBC, 0x00, 0x00, 0x00, 0x10]); // stride 16
        s.extend([0x20, 0x00, 0x00, 0x30, 0x00]); // index 0, 4 words to XF 0
        s.extend([0x40, 0x80, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x20]);
        s.extend(bp(0xFE_00_00_FF)); // mask, then a masked token
        s.extend(bp(0x47_00_00_56));
        s.extend(bp(0x45_00_00_02)); // finish

        let mut inline = GpuPort::default();
        let mut threaded = GpuPort::default();
        threaded.start_thread(mem.view(), || {});
        let (mut e1, mut e2) = (Vec::new(), Vec::new());
        // Fed in uneven pieces, as bursts arrive.
        for piece in s.chunks(7) {
            inline.feed(piece, &mem, &mut e1);
            threaded.feed(piece, &mem, &mut e2);
        }
        assert_eq!(e1, e2);
        assert_eq!(
            e2,
            vec![Event::Token(0x1234), Event::TokenInt(0x0056), Event::Finish]
        );
        let (o1, o2) = (inline.take_output(), threaded.take_output());
        assert_eq!(format!("{:?}", o1.cmds), format!("{:?}", o2.cmds));
    }
}
