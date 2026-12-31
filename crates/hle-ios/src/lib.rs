//! IOS high-level emulation: the requests the game sends through the IPC
//! registers (docs/PORT_PLAN.md, section 2.4).
//!
//! A request is 0x40 bytes in guest memory at a physical address:
//! `+0 command, +4 result, +8 fd, +0xC.. arguments`. Replying writes the
//! result, moves the command to `+8` and sets `+0` to 8 (reply), as IOS does.

#![forbid(unsafe_code)]

#[cfg(test)]
mod ipc_tests;

pub mod bt;
pub mod bt_passthrough;
mod di;
pub mod nand;
mod nand_metadata;
pub mod wiimote;

use std::collections::HashMap;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use guest_mem::Mem;

pub use di::Disc;

const CMD_OPEN: u32 = 1;
const CMD_CLOSE: u32 = 2;
const CMD_READ: u32 = 3;
const CMD_WRITE: u32 = 4;
const CMD_SEEK: u32 = 5;
const CMD_IOCTL: u32 = 6;
const CMD_IOCTLV: u32 = 7;
const CMD_REPLY: u32 = 8;

const IPC_EEXIST: i32 = -2;
const IPC_EINVAL: i32 = -4;
const IPC_EMAX: i32 = -5;
const IPC_ENOENT: i32 = -6;
const IPC_UNKNOWN: i32 = -9;
const IPC_MAX_FDS: usize = 24;
const FS_EINVAL: i32 = -101;
const FS_EACCES: i32 = -102;
const FS_EEXIST: i32 = -105;
const FS_ENOENT: i32 = -106;
const FS_ENFILE: i32 = -109;
const FS_ENAMELEN: i32 = -110;
const FS_EFDOPEN: i32 = -111;
const FS_ENOTEMPTY: i32 = -115;
const FS_MAX_FDS: usize = 16;
const FS_PATH_MAX: usize = 0x40;
const FS_MAX_DIRECTORY_DEPTH: usize = 8;
// The SDK's 0x4C-byte buffer adds two padding bytes after the IPC fields.
const FS_ATTR_SIZE: usize = 0x4A;
const FILE_READ: u8 = 1;
const FILE_WRITE: u8 = 2;
const FILE_READ_WRITE: u8 = FILE_READ | FILE_WRITE;
const ES_MAX_CONTEXTS: usize = 3;
const ES_MAX_OPEN_CONTENTS: usize = 16;
const ES_FD_EXHAUSTED: i32 = -1016;
const ES_EINVAL: i32 = -1017;
const TMD_HEADER_SIZE: usize = 0x1e4;
const TMD_CONTENT_SIZE: usize = 0x24;
const MAX_STORED_TMD_SIZE: usize = TMD_HEADER_SIZE + 512 * TMD_CONTENT_SIZE;
const CONTENT_HASH_SIZE: usize = 20;
const SHARED_CONTENT_NAME_SIZE: usize = 8;
const SHARED_MAP_RECORD_SIZE: usize = SHARED_CONTENT_NAME_SIZE + CONTENT_HASH_SIZE;
const TICKET_SIZE: usize = 0x2a4;
const TICKET_VIEW_SIZE: usize = 0xd8;
/// `/dev/di` reports success as 1.
const DI_OK: i32 = 1;
const DI_ERROR: i32 = 2;
const DI_COVER_CLOSED: i32 = 4;
const DI_READ_TIMED_OUT: i32 = 16;
const DI_SECURITY_ERROR: i32 = 32;
const DI_BAD_ARGUMENT: i32 = 128;
const DI_MEDIUM_NOT_PRESENT: u32 = 0x0002_3A00;
const DI_UNRECOVERED_READ: u32 = 0x0003_1100;
const DI_INVALID_COMMAND: u32 = 0x0005_2000;
const DI_BLOCK_OUT_OF_BOUNDS: u32 = 0x0005_2100;
const DI_INVALID_FIELD: u32 = 0x0005_2400;
const DI_INVALID_PERIOD: u32 = 0x0005_2402;
const DI_IOS_STATUS_MASKS: u32 = (1 << 1) | (1 << 3);
const DI_STATUS_MASKS: u32 = DI_IOS_STATUS_MASKS | (1 << 5);
const DI_COVER_IRQ_MASK: u32 = 1 << 1;
const DI_COVER_IRQ_FLAG: u32 = 1 << 2;

struct OpenFile {
    host: PathBuf,
    contents: Arc<Mutex<FileContents>>,
    pos: usize,
    access: u8,
}

struct EsContent {
    host: PathBuf,
    pos: u32,
    len: u32,
}

#[derive(Default, PartialEq, Eq)]
struct FileContents {
    data: Vec<u8>,
    dirty: bool,
}

enum Handle {
    Fs,
    Es,
    StmImmediate,
    StmEventHook,
    Di,
    /// Bluetooth (`/dev/usb/oh1/57e/305`) with the emulated Wii Remotes.
    Bluetooth,
    File(OpenFile),
}

/// Guest buffer `(physical address, length)`.
#[derive(Clone, Copy)]
struct Buf(u32, u32);

/// A submission owns its five arguments. Held requests keep their address
/// so device completion can still observe the live reply header.
struct RequestHeader {
    cmd: u32,
    fd: i32,
    arg: [u32; 5],
}

impl RequestHeader {
    fn read(mem: &Mem, address: u32) -> Option<Self> {
        let words: &[[u8; 4]; 8] = mem.ram(address, 32)?.as_chunks::<4>().0.try_into().ok()?;
        let [cmd, _, fd, arg @ ..] = words.map(u32::from_be_bytes);
        Some(Self {
            cmd,
            fd: fd as i32,
            arg,
        })
    }
}

fn ioctl_vectors<const N: usize>(mem: &Mem, address: u32) -> Option<[Buf; N]> {
    if address == 0 {
        return None;
    }
    let table = mem.ram(address, N * 8)?;
    let vectors = std::array::from_fn(|index| {
        let start = index * 8;
        Buf(
            u32::from_be_bytes(table[start..start + 4].try_into().unwrap()),
            u32::from_be_bytes(table[start + 4..start + 8].try_into().unwrap()),
        )
    });
    vectors
        .iter()
        .all(|&Buf(address, length)| address != 0 || length == 0)
        .then_some(vectors)
}

fn tmd_contents(tmd: &[u8]) -> Option<&[u8]> {
    let header = tmd.get(..TMD_HEADER_SIZE)?;
    if header[..4] != 0x0001_0001u32.to_be_bytes() {
        return None;
    }
    let count = u16::from_be_bytes(header[0x1de..0x1e0].try_into().unwrap()) as usize;
    tmd.get(TMD_HEADER_SIZE..TMD_HEADER_SIZE + count * TMD_CONTENT_SIZE)
}

fn tmd_view(tmd: &[u8]) -> Option<Vec<u8>> {
    const CONTENT_VIEW_SIZE: usize = 0x10;
    let contents = tmd_contents(tmd)?.as_chunks::<TMD_CONTENT_SIZE>().0;
    let count = contents.len();
    let mut view = Vec::with_capacity(0x5c + count * CONTENT_VIEW_SIZE);
    // A TMD view omits the signature, access rights, and each content hash.
    view.extend_from_slice(&tmd[0x180..0x1d8]);
    view.extend_from_slice(&tmd[0x1dc..0x1e0]);
    for content in contents {
        view.extend_from_slice(&content[..CONTENT_VIEW_SIZE]);
    }
    Some(view)
}

fn ticket_view(ticket: &[u8]) -> Option<[u8; TICKET_VIEW_SIZE]> {
    if ticket.len() != TICKET_SIZE
        || ticket[..4] != 0x0001_0001u32.to_be_bytes()
        || ticket[0x1bc] != 0
    {
        return None;
    }
    let mut view = [0; TICKET_VIEW_SIZE];
    // Version zero plus the fields starting at ticket ID. The signature and
    // encrypted title key are outside the view.
    view[4..].copy_from_slice(&ticket[0x1d0..]);
    Some(view)
}

fn write_es_view(mem: &mut Mem, req: u32, out: Buf, data: &[u8]) -> Option<()> {
    if (out.1 as usize) < data.len()
        || ram_spans_overlap(mem.ram(req, 12)?, mem.ram(out.0, data.len())?)
    {
        return None;
    }
    mem.ram_mut(out.0, data.len())?.copy_from_slice(data);
    Some(())
}

fn write_sized_es_data(
    mem: &mut Mem,
    req: u32,
    size: Option<Buf>,
    out: Buf,
    data: &[u8],
) -> Option<()> {
    if let Some(size) = size {
        if size.1 != 4 || mem.ram(size.0, 4)? != out.1.to_be_bytes() {
            return None;
        }
        write_es_view(mem, req, out, data)
    } else {
        if out.1 != 4 {
            return None;
        }
        let length = u32::try_from(data.len()).ok()?.to_be_bytes();
        write_es_view(mem, req, out, &length)
    }
}

// Mounted-drive states. The discriminants are also stored in checkpoints.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
enum DriveState {
    #[default]
    Ready = 0,
    ReadyNoReads = 1,
    DiscChanged = 2,
    MotorStopped = 4,
    DiscIdNotRead = 5,
    CoverOpened = 6,
}

impl DriveState {
    fn status_byte(self) -> u32 {
        match self {
            Self::ReadyNoReads => 0,
            Self::CoverOpened => 1,
            _ => self as u32,
        }
    }
}

impl Snapshot for DriveState {
    fn snap(&mut self, s: &mut Snap) {
        let mut value = *self as u8;
        value.snap(s);
        if s.loading() {
            *self = match value {
                0 => Self::Ready,
                1 => Self::ReadyNoReads,
                2 => Self::DiscChanged,
                4 => Self::MotorStopped,
                5 => Self::DiscIdNotRead,
                6 => Self::CoverOpened,
                _ => return s.fail(),
            };
        }
    }
}

#[derive(PartialEq, Eq)]
struct DriveRegisters {
    last_length: u32,
    immediate: u32,
    pending_error: u32,
    status_irq_masks: u32,
    cover_irq_enabled: bool,
    cover_irq_pending: bool,
    cover_waiters: Vec<u32>,
    state: DriveState,
}

impl Default for DriveRegisters {
    fn default() -> Self {
        Self {
            last_length: 0,
            immediate: 0,
            pending_error: 0,
            status_irq_masks: DI_IOS_STATUS_MASKS,
            cover_irq_enabled: false,
            cover_irq_pending: false,
            cover_waiters: Vec::new(),
            state: DriveState::Ready,
        }
    }
}

impl DriveRegisters {
    fn begin_transfer(&mut self, length: u32) {
        self.last_length = length;
        self.pending_error = 0;
    }

    fn read_error(&self) -> u32 {
        match self.state {
            DriveState::Ready | DriveState::ReadyNoReads => 0,
            DriveState::MotorStopped => 0x0002_0400,
            DriveState::DiscChanged => 0x0006_2800,
            DriveState::DiscIdNotRead => 0x0002_0401,
            DriveState::CoverOpened => DI_MEDIUM_NOT_PRESENT,
        }
    }

    fn start_read(&mut self, length: u32, disc_id: bool) -> Result<(), i32> {
        self.begin_transfer(length);
        if self.state == DriveState::DiscIdNotRead && disc_id {
            self.state = DriveState::ReadyNoReads;
            return Ok(());
        }
        self.pending_error = self.read_error();
        if self.pending_error == 0 {
            self.state = DriveState::Ready;
            Ok(())
        } else {
            Err(DI_ERROR)
        }
    }
}

#[derive(Clone, Copy, Default)]
struct StmHook {
    request: u32,
    event_out: u32,
    release: Option<u32>,
}

impl Snapshot for StmHook {
    fn snap(&mut self, s: &mut Snap) {
        guest_mem::snap!(s; self.request, self.event_out, self.release);
    }
}

/// Console buttons delivered to the system-management event hook.
#[repr(u32)]
pub enum StmButton {
    Reset = 0x0002_0000,
    Power = 0x0000_0800,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum StmShutdown {
    #[default]
    Running,
    PendingReply(u32),
    Stopped,
}

impl Snapshot for StmShutdown {
    fn snap(&mut self, s: &mut Snap) {
        let (mut state, mut request) = match *self {
            Self::Running => (0u8, 0),
            Self::PendingReply(request) => (1, request),
            Self::Stopped => (2, 0),
        };
        state.snap(s);
        if state == 1 {
            request.snap(s);
        }
        if s.loading() {
            *self = match state {
                0 => Self::Running,
                1 => Self::PendingReply(request),
                2 => Self::Stopped,
                _ => return s.fail(),
            };
        }
    }
}

pub struct Ios {
    nand: PathBuf,
    nand_identity: Option<nand::Identity>,
    pub disc: Disc,
    partition_open: bool,
    drive: DriveRegisters,
    tmd: Vec<u8>,
    disc_ticket: Option<[u8; TICKET_SIZE]>,
    disc_ticket_view: Option<[u8; TICKET_VIEW_SIZE]>,
    disc_cert_chain: Option<Vec<u8>>,
    title_id: u64,
    fds: Vec<Option<Handle>>,
    es_contents: [Option<EsContent>; ES_MAX_OPEN_CONTENTS],
    stm_hook: Option<StmHook>,
    stm_shutdown: StmShutdown,
    restore_legacy_stm_hook: bool,
    /// Print every request and its result.
    pub trace: bool,
    /// Requests held without a reply (device, request address).
    pub held: Vec<(String, u32)>,
    pub bt: bt::Bt,
    /// Bluetooth passthrough's folder: its pairings, apart from the
    /// emulated remotes' (`start_passthrough`).
    passthrough: Option<PathBuf>,
    /// Extra detail for the trace line of the request being handled.
    note: String,
}

const SYSCONF: &str = "/shared2/sys/SYSCONF";
const LINK_KEYS: &str = "link_keys.txt";
const DINF: &str = "BT.DINF";

fn rd32(mem: &mut Mem, a: u32) -> u32 {
    mem.read_u32(a).unwrap_or(0)
}

fn wr32(mem: &mut Mem, a: u32, v: u32) {
    let _ = mem.write_u32(a, v);
}

fn ram_spans_overlap(a: &[u8], b: &[u8]) -> bool {
    let a_start = a.as_ptr().addr();
    let b_start = b.as_ptr().addr();
    !a.is_empty() && !b.is_empty() && a_start < b_start + b.len() && b_start < a_start + a.len()
}

fn di_command(mem: &Mem, input: Buf) -> Option<&[u8]> {
    if input.0 == 0 || input.1 != 0x20 {
        return None;
    }
    mem.ram(input.0, 0x20)
}

fn di_output(mem: &Mem, req: u32, out: Buf, len: usize, short: i32) -> Result<&[u8], i32> {
    if (out.1 as usize) < len {
        return Err(short);
    }
    if len == 0 {
        return Ok(&[]);
    }
    let reply = mem.ram(req, 12).ok_or(DI_ERROR)?;
    let output = mem.ram(out.0, len).ok_or(DI_ERROR)?;
    if ram_spans_overlap(reply, output) {
        return Err(DI_BAD_ARGUMENT);
    }
    Ok(output)
}

fn di_write(mem: &mut Mem, req: u32, out: Buf, data: &[u8], short: i32) -> i32 {
    if let Err(status) = di_output(mem, req, out, data.len(), short) {
        return status;
    }
    put(mem, out, data);
    DI_OK
}

#[cfg(test)]
fn cstr(mem: &mut Mem, mut a: u32, max: usize) -> String {
    if let Some(bytes) = mem.strnlen_ram(a, max).and_then(|len| mem.ram(a, len)) {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut s = Vec::new();
    while s.len() < max {
        match mem.read_u8(a) {
            Ok(0) | Err(_) => break,
            Ok(b) => s.push(b),
        }
        a = a.wrapping_add(1);
    }
    String::from_utf8_lossy(&s).into_owned()
}

/// Copies `data` into the buffer, truncated to its length; returns bytes copied.
fn put(mem: &mut Mem, b: Buf, data: &[u8]) -> usize {
    let n = data.len().min(b.1 as usize);
    if let Some(dst) = mem.ram_mut(b.0, n) {
        dst.copy_from_slice(&data[..n]);
    }
    n
}

impl Ios {
    /// `game` is the extracted disc, `nand` the host folder for NAND files.
    pub fn new(game: &Path, nand: PathBuf, title_id: u64) -> Result<Self, String> {
        std::fs::create_dir_all(&nand).map_err(|e| format!("{}: {e}", nand.display()))?;
        // Recover before boot creates files that might have been moved or
        // deleted by the previous run. Hold the lock through those writes.
        let metadata =
            nand_metadata::Metadata::open(&nand).map_err(|e| format!("{}: {e}", nand.display()))?;
        // IOS supplies the parent for SDK scratch directories such as /tmp/sys.
        let scratch = nand.join("tmp");
        std::fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
        nand::ensure_system_files(&nand).map_err(|e| format!("{}: {e}", nand.display()))?;
        nand::set_region(&nand, title_id).map_err(|e| format!("{}: {e}", nand.display()))?;
        // The title's data directory exists once a title has run, as the
        // system menu creates it.
        let data = nand.join(format!(
            "title/{:08x}/{:08x}/data",
            title_id >> 32,
            title_id as u32
        ));
        std::fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
        // A version played for the first time starts from another's save.
        match nand::adopt_save(&nand, title_id) {
            Ok(Some(from)) => println!("save: no save for {}, so the one {} left was copied (the saves are kept apart from now on)", game_name(title_id), game_name(from)),
            Ok(None) => {}
            Err(e) => eprintln!("save: copying another version's save: {e}"),
        }
        let remotes: Vec<[u8; 6]> = (0..bt::REMOTES).map(bt::remote_address).collect();
        nand::register_wiimotes(&nand, &remotes).map_err(|e| format!("{}: {e}", nand.display()))?;
        let tmd = std::fs::read(game.join("tmd.bin")).map_err(|e| format!("tmd.bin: {e}"))?;
        let disc = Disc::open(game)?;
        let nand_identity =
            if tmd_contents(&tmd).is_some() && tmd[0x18c..0x194] == title_id.to_be_bytes() {
                let gid = u16::from_be_bytes(tmd[0x198..0x19a].try_into().unwrap());
                metadata
                    .title_identity(title_id, gid)
                    .map_err(|e| format!("sys/uid.sys: {e}"))?
            } else {
                None
            };
        drop(metadata);
        let (disc_ticket, disc_ticket_view) = match std::fs::File::open(game.join("ticket.bin")) {
            Ok(file) => {
                let mut ticket = Vec::with_capacity(TICKET_SIZE + 1);
                file.take((TICKET_SIZE + 1) as u64)
                    .read_to_end(&mut ticket)
                    .ok()
                    .and_then(|_| {
                        let view = ticket_view(&ticket)
                            .filter(|view| view[0x10..0x18] == title_id.to_be_bytes())?;
                        Some((Some(ticket.try_into().ok()?), Some(view)))
                    })
                    .unwrap_or_default()
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                // Older extracted folders can boot from the title ID alone.
                let mut view = [0; TICKET_VIEW_SIZE];
                view[0x10..0x18].copy_from_slice(&title_id.to_be_bytes());
                (None, Some(view))
            }
            Err(_) => (None, None),
        };
        Ok(Self {
            nand,
            nand_identity,
            disc,
            // The port starts after the disc apploader has opened the game partition.
            partition_open: true,
            drive: DriveRegisters::default(),
            tmd,
            disc_ticket,
            disc_ticket_view,
            disc_cert_chain: std::fs::read(game.join("cert.bin")).ok(),
            title_id,
            fds: Vec::new(),
            es_contents: std::array::from_fn(|_| None),
            stm_hook: None,
            stm_shutdown: StmShutdown::Running,
            restore_legacy_stm_hook: false,
            trace: false,
            held: Vec::new(),
            bt: bt::Bt::default(),
            passthrough: None,
            note: String::new(),
        })
    }

    /// Bluetooth passthrough from now on, before the game starts: `adapter`
    /// in place of the emulated remotes (`bt_passthrough`). Its pairings
    /// live in `folder`: the link keys (`link_keys.txt`), and the game's
    /// list of paired remotes (`BT.DINF`), put in `SYSCONF` in place of the
    /// emulated remotes' and copied back whenever the game writes it.
    pub fn start_passthrough(
        &mut self,
        adapter: Box<dyn bt_passthrough::Adapter>,
        wii_module: bool,
        folder: PathBuf,
    ) -> Result<(), String> {
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let keys = std::fs::read_to_string(folder.join(LINK_KEYS))
            .map(|t| bt_passthrough::parse_link_keys(&t))
            .unwrap_or_default();
        let dinf = std::fs::read(folder.join(DINF))
            .ok()
            .filter(|d| d.len() == 0x461)
            .unwrap_or_else(|| nand::bt_dinf(&[]));
        let path = nand::host_path(&self.nand, SYSCONF).ok_or("SYSCONF")?;
        let mut conf = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !nand::set_sysconf_big(&mut conf, "BT.DINF", &dinf) {
            return Err("SYSCONF has no BT.DINF".into());
        }
        std::fs::write(&path, conf).map_err(|e| format!("{}: {e}", path.display()))?;
        self.bt.passthrough = Some(bt_passthrough::Passthrough::new(adapter, wii_module, keys));
        self.passthrough = Some(folder);
        Ok(())
    }

    /// Passthrough's pairings to its folder (when the game wrote them).
    fn save_link_keys(&mut self) {
        let (Some(p), Some(folder)) = (&mut self.bt.passthrough, &self.passthrough) else {
            return;
        };
        if p.take_keys_changed() {
            let _ = std::fs::write(
                folder.join(LINK_KEYS),
                bt_passthrough::format_link_keys(&p.link_keys),
            );
        }
    }

    /// The console's sync button (passthrough only): pressed, or held 10 s.
    pub fn sync_button(&mut self, held: bool) {
        if let Some(p) = &mut self.bt.passthrough {
            p.sync_button(held);
        }
    }

    /// The game is done: passthrough's adapter is reset and let go, and
    /// its counts returned (with the game's commands by opcode).
    pub fn stop_passthrough(
        &mut self,
    ) -> Option<(bt_passthrough::Stats, std::collections::BTreeMap<u16, u64>)> {
        self.save_link_keys();
        let mut p = self.bt.passthrough.take()?;
        p.shutdown();
        Some((p.stats, std::mem::take(&mut p.command_counts)))
    }

    /// Runs the request at physical address `req`. Returns true if it was
    /// answered (the reply is already written to guest memory), false if the
    /// device holds it or the request is outside RAM.
    pub fn execute(&mut self, mem: &mut Mem, req: u32) -> bool {
        // Validate all five argument words before any device can change state.
        let Some(header) = RequestHeader::read(mem, req) else {
            return false;
        };
        self.recover_stm_hook(mem);
        self.note.clear();
        let (what, result) = self.dispatch(mem, req, header);
        if self.trace {
            match result {
                Some(r) => println!("  [ios] {what} -> {r}{}", self.note),
                None => println!("  [ios] {what} -> held{}", self.note),
            }
        }
        match result {
            Some(r) => {
                write_reply(mem, req, r);
                true
            }
            None => {
                self.held.push((what, req));
                false
            }
        }
    }

    /// Advances the Wii Remotes and completes held requests at guest cycle
    /// `now`, returning their addresses for the IPC reply queue.
    pub fn poll(&mut self, mem: &mut Mem, now: u64) -> Vec<u32> {
        self.bt.update(now);
        self.save_link_keys();
        let mut done = Vec::new();
        if let Some(StmHook {
            request,
            event_out,
            release: Some(release),
        }) = self.stm_hook
        {
            self.stm_hook = None;
            wr32(mem, event_out, 0);
            write_reply(mem, request, 0);
            write_reply(mem, release, 0);
            done.extend([request, release]);
        }
        if self.drive.state != DriveState::CoverOpened {
            for request in self.drive.cover_waiters.drain(..) {
                write_reply(mem, request, DI_COVER_CLOSED);
                done.push(request);
            }
        }
        while self.bt.has_event() && !self.bt.intr_waiting.is_empty() {
            let (req, buf, len) = self.bt.intr_waiting.pop_front().unwrap();
            let ev = self.bt.next_event().unwrap();
            let n = put(mem, Buf(buf, len), &ev);
            write_reply(mem, req, n as i32);
            done.push(req);
        }
        while self.bt.has_acl() && !self.bt.bulk_waiting.is_empty() {
            let (req, buf, len) = self.bt.bulk_waiting.pop_front().unwrap();
            let p = self.bt.next_acl().unwrap();
            let n = put(mem, Buf(buf, len), &p);
            write_reply(mem, req, n as i32);
            done.push(req);
        }
        if !done.is_empty() {
            self.held.retain(|h| !done.contains(&h.1));
        }
        done
    }

    /// Completes one armed STM event and returns the reply address for IPC.
    pub fn stm_button(&mut self, mem: &mut Mem, button: StmButton) -> Option<u32> {
        self.recover_stm_hook(mem);
        let StmHook {
            request,
            event_out,
            release: None,
        } = self.stm_hook?
        else {
            return None;
        };
        let header = mem.ram(request, 12)?;
        let fd = u32::from_be_bytes(header[8..12].try_into().ok()?) as usize;
        if !matches!(self.fds.get(fd), Some(Some(Handle::StmEventHook))) {
            return None;
        }
        Self::stm_event_output(mem, request, Buf(event_out, 4))?;
        self.stm_hook = None;
        wr32(mem, event_out, button as u32);
        write_reply(mem, request, 0);
        self.held.retain(|(_, held)| *held != request);
        Some(request)
    }

    /// Ejects or reinserts the extraction mounted in this machine's drive.
    pub fn set_disc_inserted(&mut self, inserted: bool) {
        if inserted == (self.drive.state != DriveState::CoverOpened) {
            return;
        }
        self.drive.state = if inserted {
            DriveState::DiscChanged
        } else {
            DriveState::CoverOpened
        };
        self.partition_open = false;
        self.drive.pending_error = 0;
        self.drive.cover_irq_pending = true;
    }

    /// Shared value for the hardware DICVR and the IOS cover query.
    pub fn disc_cover_register(&self) -> u32 {
        u32::from(self.drive.state == DriveState::CoverOpened)
            | (u32::from(self.drive.cover_irq_enabled) * DI_COVER_IRQ_MASK)
            | (u32::from(self.drive.cover_irq_pending) * DI_COVER_IRQ_FLAG)
    }

    /// Updates the interrupt mask and acknowledges the latch on a write of one.
    pub fn write_disc_cover_register(&mut self, value: u32) {
        self.drive.cover_irq_enabled = value & DI_COVER_IRQ_MASK != 0;
        if value & DI_COVER_IRQ_FLAG != 0 {
            self.drive.cover_irq_pending = false;
        }
    }

    pub fn disc_cover_interrupt_pending(&self) -> bool {
        self.drive.cover_irq_enabled && self.drive.cover_irq_pending
    }

    /// IOS enables the transfer and error masks and completes transfers through IPC.
    pub fn disc_status_register(&self) -> u32 {
        self.drive.status_irq_masks
    }

    pub fn write_disc_status_register(&mut self, value: u32) {
        self.drive.status_irq_masks = value & DI_STATUS_MASKS;
    }

    /// Shared value for the hardware DIIMMBUF and IOS GetImmBuf.
    pub fn disc_immediate_register(&self) -> u32 {
        self.drive.immediate
    }

    pub fn write_disc_immediate_register(&mut self, value: u32) {
        self.drive.immediate = value;
    }

    /// Older checkpoints kept the request address in the held list.
    fn recover_stm_hook(&mut self, mem: &Mem) {
        if !std::mem::take(&mut self.restore_legacy_stm_hook) {
            return;
        }
        self.stm_hook = self.held.iter().find_map(|(_, request)| {
            let RequestHeader {
                cmd: CMD_IOCTL,
                fd,
                arg: [0x1000, _, _, event_out, len],
            } = RequestHeader::read(mem, *request)?
            else {
                return None;
            };
            if !matches!(self.fds.get(fd as usize), Some(Some(Handle::StmEventHook))) {
                return None;
            }
            Self::stm_event_output(mem, *request, Buf(event_out, len))?;
            Some(StmHook {
                request: *request,
                event_out,
                release: None,
            })
        });
    }

    fn stm_event_output(mem: &Mem, request: u32, out: Buf) -> Option<()> {
        let event = mem.ram(out.0, 4)?;
        let header = mem.ram(request, 32)?;
        (out.0 != 0 && out.1 >= 4 && !ram_spans_overlap(event, header)).then_some(())
    }

    fn stm_arm(&mut self, mem: &Mem, req: u32, out: Buf) -> Option<i32> {
        if self.stm_hook.is_some() {
            return Some(IPC_EEXIST);
        }
        if Self::stm_event_output(mem, req, out).is_none() {
            return Some(IPC_EINVAL);
        }
        self.stm_hook = Some(StmHook {
            request: req,
            event_out: out.0,
            release: None,
        });
        None
    }

    fn stm_release(&mut self, mem: &Mem, req: u32) -> Option<i32> {
        let Some(hook) = &mut self.stm_hook else {
            return Some(IPC_ENOENT);
        };
        let (Some(release), Some(armed), Some(event)) = (
            mem.ram(req, 32),
            mem.ram(hook.request, 32),
            mem.ram(hook.event_out, 4),
        ) else {
            return Some(IPC_EINVAL);
        };
        if hook.release.is_some() {
            return Some(IPC_ENOENT);
        }
        if ram_spans_overlap(release, armed) || ram_spans_overlap(release, event) {
            return Some(IPC_EINVAL);
        }
        // Complete both requests in one poll, with the held hook reply first.
        hook.release = Some(req);
        None
    }

    fn stm_request_shutdown(&mut self, mem: &Mem, req: u32, input: Buf, output: Buf) -> i32 {
        let (Some(_), Some(output_ram), Some(header)) = (
            mem.ram(input.0, 32),
            mem.ram(output.0, 32),
            mem.ram(req, 32),
        ) else {
            return IPC_EINVAL;
        };
        if input.0 == 0
            || output.0 == 0
            || input.1 != 32
            || output.1 != 32
            || ram_spans_overlap(output_ram, header)
        {
            return IPC_EINVAL;
        }
        if self.stm_shutdown == StmShutdown::Running {
            self.stm_shutdown = StmShutdown::PendingReply(req);
        }
        0
    }

    /// Called when Hollywood presents an IPC reply to the guest.
    pub fn ipc_reply_posted(&mut self, request: u32) {
        if self.stm_shutdown == StmShutdown::PendingReply(request) {
            self.stm_shutdown = StmShutdown::Stopped;
        }
    }

    /// The guest can observe its final STM reply and the console can stop.
    pub fn shutdown_requested(&self) -> bool {
        self.stm_shutdown == StmShutdown::Stopped
    }

    fn dispatch(
        &mut self,
        mem: &mut Mem,
        req: u32,
        RequestHeader { cmd, fd, arg }: RequestHeader,
    ) -> (String, Option<i32>) {
        if cmd == CMD_OPEN {
            let Some(bytes) = mem
                .strnlen_ram(arg[0], FS_PATH_MAX)
                .filter(|&len| arg[0] != 0 && len < FS_PATH_MAX)
                .and_then(|len| mem.ram(arg[0], len))
            else {
                return ("open invalid path".into(), Some(FS_EINVAL));
            };
            let Ok(path) = std::str::from_utf8(bytes) else {
                return ("open invalid path encoding".into(), Some(FS_EINVAL));
            };
            let r = self.open(path, arg[1]);
            return (format!("open {path:?} mode {}", arg[1]), Some(r));
        }
        let Some(Some(h)) = self.fds.get_mut(fd as usize) else {
            return (format!("command {cmd} on bad fd {fd}"), Some(IPC_EINVAL));
        };
        let dev = match h {
            Handle::Fs => "fs",
            Handle::Es => "es",
            Handle::StmImmediate => "stm/immediate",
            Handle::StmEventHook => "stm/eventhook",
            Handle::Di => "di",
            Handle::Bluetooth => "bt",
            Handle::File(_) => "file",
        };
        let what = format!(
            "{dev}#{fd} cmd {cmd} args {:08x} {:08x} {:08x} {:08x} {:08x}",
            arg[0], arg[1], arg[2], arg[3], arg[4]
        );
        let r = match cmd {
            CMD_CLOSE => {
                if let Handle::File(f) = h {
                    let mut contents = f.contents.lock().unwrap();
                    if contents.dirty && f.access & FILE_WRITE != 0 {
                        if let Err(err) = commit_nand_file(&f.host, &contents.data) {
                            // Keep the buffered data and descriptor available for a retry.
                            self.note = format!(" (host write: {err})");
                            let status = if err.kind() == std::io::ErrorKind::NotFound {
                                FS_ENOENT
                            } else {
                                FS_EINVAL
                            };
                            return (what, Some(status));
                        }
                        contents.dirty = false;
                        // Passthrough's paired remotes, as the game left them.
                        if let Some(folder) = self.passthrough.as_ref().filter(|_| {
                            nand::host_path(&self.nand, SYSCONF).as_ref() == Some(&f.host)
                        }) {
                            if let Some(dinf) = nand::sysconf_big(&contents.data, "BT.DINF") {
                                let _ = std::fs::write(folder.join(DINF), dinf);
                            }
                        }
                    }
                }
                self.fds[fd as usize] = None;
                Some(0)
            }
            CMD_READ | CMD_WRITE | CMD_SEEK => match h {
                Handle::File(f) => Some(file_io(mem, req, f, cmd, arg)),
                _ => Some(IPC_EINVAL),
            },
            CMD_IOCTL => {
                let (inb, out) = (Buf(arg[1], arg[2]), Buf(arg[3], arg[4]));
                let i = arg[0];
                match h {
                    Handle::Fs => Some(self.fs_ioctl(mem, req, i, inb, out)),
                    Handle::File(f) if i == 11 => {
                        // GetFileStats: size, position.
                        let (Some(reply), Some(stats)) = (mem.ram(req, 12), mem.ram(out.0, 8))
                        else {
                            return (what, Some(FS_EINVAL));
                        };
                        if out.1 < 8 || ram_spans_overlap(reply, stats) {
                            return (what, Some(FS_EINVAL));
                        }
                        let words = [f.contents.lock().unwrap().data.len() as u32, f.pos as u32];
                        put(mem, out, words.map(u32::to_be_bytes).as_flattened());
                        Some(0)
                    }
                    Handle::StmImmediate if i == 0x3002 => self.stm_release(mem, req),
                    Handle::StmImmediate if matches!(i, 0x2003 | 0x2004) => {
                        Some(self.stm_request_shutdown(mem, req, inb, out))
                    }
                    Handle::StmImmediate => Some(0),
                    Handle::StmEventHook if i == 0x1000 => self.stm_arm(mem, req, out),
                    Handle::StmEventHook => Some(IPC_UNKNOWN),
                    Handle::Di if i == 0x79 && self.drive.state == DriveState::CoverOpened => {
                        if di_command(mem, inb).is_none() {
                            Some(DI_SECURITY_ERROR)
                        } else {
                            self.drive.cover_waiters.push(req);
                            None
                        }
                    }
                    Handle::Di => Some(self.di_ioctl(mem, req, i, inb, out)),
                    Handle::Bluetooth => None,
                    _ => Some(IPC_EINVAL),
                }
            }
            CMD_IOCTLV => {
                if matches!(h, Handle::Di) {
                    return (what, Some(self.di_ioctlv(mem, req, arg)));
                }
                if matches!(h, Handle::Fs) {
                    return (what, Some(self.fs_ioctlv(mem, req, arg)));
                }
                if matches!(h, Handle::Es) && matches!(arg[0], 0x1d | 0x20) {
                    let result = self.es_title_query(mem, req, arg).map_or(ES_EINVAL, |_| 0);
                    return (what, Some(result));
                }
                if matches!(h, Handle::Es) && matches!(arg[0], 0x12 | 0x13) {
                    let result = self
                        .es_installed_ticket_query(mem, req, arg)
                        .map_or(ES_EINVAL, |_| 0);
                    return (what, Some(result));
                }
                if matches!(h, Handle::Es) && matches!(arg[0], 0x19..=0x1b | 0x39 | 0x3a) {
                    let view = match arg[0] {
                        0x1b => self.es_disc_ticket_view(mem, req, arg),
                        0x39 | 0x3a => self.es_disc_tmd_bytes(mem, req, arg),
                        _ => self.es_disc_tmd_view(mem, req, arg),
                    };
                    return (what, Some(view.map_or(ES_EINVAL, |_| 0)));
                }
                match h {
                    Handle::Es => Some(self.es_ioctlv(mem, req, arg)),
                    Handle::Bluetooth => self.bt_ioctlv(mem, req, arg),
                    _ => Some(IPC_EINVAL),
                }
            }
            _ => Some(IPC_EINVAL),
        };
        (what, r)
    }

    fn open(&mut self, path: &str, mode: u32) -> i32 {
        // Older checkpoints may still hold live descriptors above the PPC limit.
        let fd = self
            .fds
            .iter()
            .take(IPC_MAX_FDS)
            .position(Option::is_none)
            .unwrap_or(self.fds.len());
        if fd >= IPC_MAX_FDS {
            return IPC_EMAX;
        }
        // The FS service counts its control handles and open files together.
        if (path == "/dev/fs" || !path.starts_with("/dev/")) && self.fs_handle_count() >= FS_MAX_FDS
        {
            return FS_ENFILE;
        }
        let h = match path {
            "/dev/fs" => Handle::Fs,
            "/dev/es" => {
                let active = self
                    .fds
                    .iter()
                    .flatten()
                    .filter(|fd| matches!(fd, Handle::Es));
                if active.take(ES_MAX_CONTEXTS).count() == ES_MAX_CONTEXTS {
                    return ES_FD_EXHAUSTED;
                }
                Handle::Es
            }
            "/dev/stm/immediate" => Handle::StmImmediate,
            "/dev/stm/eventhook" => Handle::StmEventHook,
            "/dev/di" => Handle::Di,
            "/dev/usb/oh1/57e/305" => Handle::Bluetooth,
            p if p.starts_with("/dev/") => return IPC_ENOENT,
            p => {
                let Some(host) = nand::host_path(&self.nand, p) else {
                    return FS_EINVAL;
                };
                let host = nand::resolve_file_spelling(&self.nand, host);
                let existing = self.fds.iter().flatten().find_map(|handle| match handle {
                    Handle::File(file) if file.host == host => Some(&file.contents),
                    _ => None,
                });
                let contents = if let Some(existing) = existing {
                    existing.clone()
                } else {
                    let Ok(data) = std::fs::read(&host) else {
                        return match std::fs::metadata(&host) {
                            Ok(metadata) if metadata.is_dir() => FS_EINVAL,
                            Ok(metadata) if metadata.is_file() => FS_EACCES,
                            _ => FS_ENOENT,
                        };
                    };
                    Arc::new(Mutex::new(FileContents { data, dirty: false }))
                };
                Handle::File(OpenFile {
                    host,
                    contents,
                    pos: 0,
                    access: mode as u8 & FILE_READ_WRITE,
                })
            }
        };
        if fd == self.fds.len() {
            self.fds.push(Some(h));
        } else {
            self.fds[fd] = Some(h);
        }
        fd as i32
    }

    fn nand_path(&mut self, mem: &mut Mem, at: u32) -> Option<PathBuf> {
        let len = mem
            .strnlen_ram(at, FS_PATH_MAX)
            .filter(|&n| n < FS_PATH_MAX)?;
        let path = std::str::from_utf8(mem.ram(at, len)?).ok()?;
        self.note.push_str(&format!(" ({path})"));
        nand::host_path(&self.nand, path)
    }

    fn nand_mutation_path(&mut self, mem: &mut Mem, address: u32) -> Option<PathBuf> {
        let name = mem.ram(address, FS_PATH_MAX)?;
        let nul = name.iter().position(|&byte| byte == 0)?;
        if name[..nul].ends_with(b"/") {
            return None;
        }
        self.nand_path(mem, address)
            .filter(|path| *path != self.nand)
    }

    fn nand_path_in_use(&self, path: &Path) -> bool {
        let resolved = std::fs::canonicalize(path).ok();
        let in_use = |host: &Path| {
            host.starts_with(path)
                || resolved.as_ref().is_some_and(|path| {
                    // Compare whole components and recognize host spelling aliases.
                    std::fs::canonicalize(host).is_ok_and(|open| open.starts_with(path))
                })
        };
        self.fds
            .iter()
            .flatten()
            .any(|handle| matches!(handle, Handle::File(file) if in_use(&file.host)))
            || self
                .es_contents
                .iter()
                .flatten()
                .any(|content| in_use(&content.host))
    }

    fn fs_handle_count(&self) -> usize {
        self.fds
            .iter()
            .flatten()
            .filter(|handle| matches!(handle, Handle::Fs | Handle::File(_)))
            .count()
            + self.es_contents.iter().flatten().count()
    }

    fn fs_ioctl(&mut self, mem: &mut Mem, req: u32, i: u32, inb: Buf, out: Buf) -> i32 {
        match i {
            2 => self.fs_stats(mem, req, out),
            // CreateDirectory / CreateFile: attribute block, path at +6.
            3 | 9 => self.fs_create(mem, i == 3, inb),
            5 | 6 => self.fs_attributes(mem, req, i == 5, inb, out),
            // Delete
            7 => {
                if inb.1 < 64 {
                    return FS_EINVAL;
                }
                let Some(p) = self.nand_mutation_path(mem, inb.0) else {
                    return FS_EINVAL;
                };
                if self.nand_path_in_use(&p) {
                    return FS_EFDOPEN;
                }
                nand_metadata::Metadata::open(&self.nand)
                    .and_then(|mut data| {
                        data.require_parent_access(&p, self.nand_identity, FILE_WRITE)?;
                        data.remove(&p)
                    })
                    .map_or_else(fs_status, |()| 0)
            }
            // Rename: two 64-byte paths.
            8 => {
                if inb.1 < 128 || mem.ram(inb.0, 128).is_none() {
                    return FS_EINVAL;
                }
                let (Some(a), Some(b)) = (
                    self.nand_mutation_path(mem, inb.0),
                    self.nand_mutation_path(mem, inb.0 + 64),
                ) else {
                    return FS_EINVAL;
                };
                // IOS permits moving a regular file to another directory under the same name.
                if a.file_name() != b.file_name()
                    && b.parent().is_some_and(Path::is_dir)
                    && std::fs::symlink_metadata(&a).is_ok_and(|metadata| metadata.is_file())
                {
                    return FS_EINVAL;
                }
                if self.nand_path_in_use(&a) || self.nand_path_in_use(&b) {
                    return FS_EFDOPEN;
                }
                nand_metadata::Metadata::open(&self.nand)
                    .and_then(|mut data| {
                        data.require_parent_access(&a, self.nand_identity, FILE_WRITE)?;
                        data.require_parent_access(&b, self.nand_identity, FILE_WRITE)?;
                        data.rename(&a, &b)
                    })
                    .map_or_else(fs_status, |()| 0)
            }
            // Shutdown notification. Staged file data is committed on close.
            0x0d => 0,
            _ => FS_EINVAL,
        }
    }

    fn fs_create(&mut self, mem: &mut Mem, directory: bool, input: Buf) -> i32 {
        if (input.1 as usize) < FS_ATTR_SIZE {
            return FS_EINVAL;
        }
        let Some(record) = mem.ram(input.0, FS_ATTR_SIZE) else {
            return FS_EINVAL;
        };
        let attributes =
            nand_metadata::Attributes::from_ipc(record, true).with_identity(self.nand_identity);
        let Some(path) = self.nand_mutation_path(mem, input.0 + 6) else {
            return FS_EINVAL;
        };
        if directory
            && path
                .strip_prefix(&self.nand)
                .is_ok_and(|relative| relative.components().count() > FS_MAX_DIRECTORY_DEPTH)
        {
            return FS_ENAMELEN;
        }
        nand_metadata::Metadata::open(&self.nand)
            .and_then(|mut data| {
                data.require_parent_access(&path, self.nand_identity, FILE_WRITE)?;
                data.create(&path, attributes, directory)
            })
            .map_or_else(fs_status, |()| 0)
    }

    fn fs_attributes(&mut self, mem: &mut Mem, req: u32, set: bool, inb: Buf, out: Buf) -> i32 {
        let (size, path_at) = if set {
            (FS_ATTR_SIZE, 6)
        } else {
            (FS_PATH_MAX, 0)
        };
        if (inb.1 as usize) < size {
            return FS_EINVAL;
        }
        let Some(input) = mem.ram(inb.0, size) else {
            return FS_EINVAL;
        };
        let path = &input[path_at..path_at + FS_PATH_MAX];
        let Some(nul) = path.iter().position(|&byte| byte == 0) else {
            return FS_EINVAL;
        };
        let path = &path[..nul];
        let Ok(name) = std::str::from_utf8(path) else {
            return FS_EINVAL;
        };
        self.note = format!(" ({name})");
        let Some(host) = nand::host_path(&self.nand, name) else {
            return FS_EINVAL;
        };
        if !set {
            let (Some(reply), Some(output)) = (mem.ram(req, 12), mem.ram(out.0, FS_ATTR_SIZE))
            else {
                return FS_EINVAL;
            };
            if (out.1 as usize) < FS_ATTR_SIZE || ram_spans_overlap(reply, output) {
                return FS_EINVAL;
            }
        }
        let mut data = match nand_metadata::Metadata::open(&self.nand) {
            Ok(data) => data,
            Err(error) => return fs_status(error),
        };
        if set {
            let attributes = nand_metadata::Attributes::from_ipc(input, false);
            let previous = match data.attributes(&host) {
                Ok(previous) => previous,
                Err(error) => return fs_status(error),
            };
            if self.nand_identity.is_some_and(|identity| {
                identity.uid != previous.owner() || attributes.owner() != previous.owner()
            }) {
                return FS_EACCES;
            }
            if attributes.owner() != previous.owner() {
                let metadata = match std::fs::metadata(&host) {
                    Ok(metadata) => metadata,
                    Err(error) => return fs_status(error),
                };
                if metadata.is_file() {
                    // Guest writes count before the host file is replaced on close.
                    let resolved = nand::resolve_file_spelling(&self.nand, host.clone());
                    if metadata.len() != 0
                        || self.fds.iter().flatten().any(|handle| {
                            let Handle::File(file) = handle else {
                                return false;
                            };
                            file.host == resolved && !file.contents.lock().unwrap().data.is_empty()
                        })
                    {
                        return FS_ENOTEMPTY;
                    }
                }
            }
            data.set(&host, attributes).map_or_else(fs_status, |()| 0)
        } else {
            if host != self.nand {
                if let Err(error) = data.require_parent_access(&host, self.nand_identity, FILE_READ)
                {
                    return fs_status(error);
                }
            }
            let mut attrs = [0; FS_ATTR_SIZE];
            attrs[6..6 + path.len()].copy_from_slice(path);
            match data.attributes(&host) {
                Ok(record) => record.write_ipc(&mut attrs),
                Err(error) => return fs_status(error),
            }
            put(mem, out, &attrs);
            0
        }
    }

    fn fs_ioctlv(&mut self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> i32 {
        match arg {
            [4, 1, 1, table, _] => ioctl_vectors(mem, table).map_or(FS_EINVAL, |[path, count]| {
                self.fs_read_directory(mem, req, &[path], &[count])
            }),
            [4, 2, 2, table, _] => {
                ioctl_vectors(mem, table).map_or(FS_EINVAL, |[path, limit, names, count]| {
                    self.fs_read_directory(mem, req, &[path, limit], &[names, count])
                })
            }
            [12, 1, 2, table, _] => ioctl_vectors(mem, table)
                .map_or(FS_EINVAL, |[path, clusters, inodes]| {
                    self.fs_usage(mem, req, &[path], &[clusters, inodes])
                }),
            _ => FS_EINVAL,
        }
    }

    fn nand_usage(&self, directory: &Path) -> Result<nand::DirectoryUsage, i32> {
        let mut lengths = HashMap::new();
        for handle in self.fds.iter().flatten() {
            let Handle::File(file) = handle else { continue };
            let contents = file.contents.lock().unwrap();
            if contents.dirty {
                lengths
                    .entry(file.host.clone())
                    .or_insert(contents.data.len() as u64);
            }
        }
        nand::directory_usage(&self.nand, directory, lengths).map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => FS_ENOENT,
            std::io::ErrorKind::PermissionDenied => FS_EACCES,
            _ => FS_EINVAL,
        })
    }

    fn fs_stats(&self, mem: &mut Mem, req: u32, out: Buf) -> i32 {
        let (Some(reply), Some(stats)) = (mem.ram(req, 12), mem.ram(out.0, 28)) else {
            return FS_EINVAL;
        };
        if out.1 < 28 || ram_spans_overlap(reply, stats) {
            return FS_EINVAL;
        }
        let usage = match self.nand_usage(&self.nand) {
            Ok(usage) => usage,
            Err(status) => return status,
        };
        // IOS exposes bad and reserved clusters separately from used space.
        let words = [
            nand::CLUSTER_SIZE,
            nand::USABLE_CLUSTERS - usage.clusters,
            usage.clusters,
            0,
            nand::RESERVED_CLUSTERS,
            nand::TOTAL_INODES - usage.inodes,
            usage.inodes,
        ];
        for (index, word) in words.into_iter().enumerate() {
            wr32(mem, out.0 + 4 * index as u32, word);
        }
        0
    }

    fn fs_usage(&mut self, mem: &mut Mem, req: u32, ins: &[Buf], ios: &[Buf]) -> i32 {
        let ([Buf(path, 64)], [Buf(clusters, 4), Buf(inodes, 4)]) = (ins, ios) else {
            return FS_EINVAL;
        };
        let (Some(reply), Some(cluster_out), Some(inode_out)) =
            (mem.ram(req, 12), mem.ram(*clusters, 4), mem.ram(*inodes, 4))
        else {
            return FS_EINVAL;
        };
        if ram_spans_overlap(cluster_out, inode_out)
            || ram_spans_overlap(reply, cluster_out)
            || ram_spans_overlap(reply, inode_out)
            || !mem.ram(*path, 64).is_some_and(|bytes| bytes.contains(&0))
        {
            return FS_EINVAL;
        }
        let Some(path) = self.nand_path(mem, *path) else {
            return FS_EINVAL;
        };
        let usage = match self.nand_usage(&path) {
            Ok(usage) => usage,
            Err(status) => return status,
        };
        wr32(mem, *clusters, usage.clusters);
        wr32(mem, *inodes, usage.inodes);
        0
    }

    fn fs_read_directory(&mut self, mem: &mut Mem, req: u32, ins: &[Buf], ios: &[Buf]) -> i32 {
        // The SDK reserves 12 filename bytes plus a NUL per requested entry.
        const NAME_WINDOW: usize = 13;
        let (path, count, list) = match (ins, ios) {
            ([Buf(path, 64)], [Buf(count, 4)]) => (*path, *count, None),
            ([Buf(path, 64), Buf(limit, 4)], [Buf(addr, len), Buf(count, 4)]) => {
                let Some(word) = mem.ram(*limit, 4) else {
                    return FS_EINVAL;
                };
                let limit = u32::from_be_bytes(word.try_into().unwrap());
                if limit.checked_mul(NAME_WINDOW as u32) != Some(*len) {
                    return FS_EINVAL;
                }
                (*path, *count, Some((*addr, *len as usize, limit as usize)))
            }
            _ => return FS_EINVAL,
        };
        let (Some(name), Some(count_out), Some(reply)) =
            (mem.ram(path, 64), mem.ram(count, 4), mem.ram(req, 12))
        else {
            return FS_EINVAL;
        };
        if !name.contains(&0) || ram_spans_overlap(reply, count_out) {
            return FS_EINVAL;
        }
        if let Some((addr, len, _)) = list.filter(|&(_, len, _)| len != 0) {
            let Some(names_out) = mem.ram(addr, len) else {
                return FS_EINVAL;
            };
            if ram_spans_overlap(names_out, count_out) || ram_spans_overlap(names_out, reply) {
                return FS_EINVAL;
            }
        }
        let Some(path) = self.nand_path(mem, path) else {
            return FS_EINVAL;
        };
        // Save-file probes distinguish an existing file from a missing path.
        if path.is_file() {
            return FS_EINVAL;
        }
        let metadata = if self.nand_identity.is_some() {
            let index = match nand_metadata::Metadata::open(&self.nand) {
                Ok(index) => index,
                Err(error) => return fs_status(error),
            };
            if let Err(error) = index.require_access(&path, self.nand_identity, FILE_READ) {
                return fs_status(error);
            }
            Some(index)
        } else {
            list.and_then(|_| nand_metadata::Metadata::open(&self.nand).ok())
        };
        let Ok(entries) = std::fs::read_dir(&path) else {
            return FS_ENOENT;
        };
        let Ok(mut names) = entries
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<Vec<_>>>()
        else {
            return FS_EINVAL;
        };
        if let Some((addr, len, limit)) = list {
            let ordered =
                metadata.is_some_and(|index| index.sort_directory(&path, &mut names).is_ok());
            if !ordered {
                names.sort();
            }
            names.truncate(limit);
            let mut packed = Vec::new();
            let mut written = 0;
            for name in &names {
                // Each returned name clears a window starting at its packed offset.
                written = packed.len() + NAME_WINDOW;
                packed.extend_from_slice(name.as_bytes());
                packed.push(0);
            }
            let written = written.max(packed.len());
            if written > len {
                return FS_EINVAL;
            }
            if written != 0 {
                let dst = mem
                    .ram_mut(addr, written)
                    .expect("validated NAND directory buffer");
                dst.fill(0);
                dst[..packed.len()].copy_from_slice(&packed);
            }
        }
        wr32(mem, count, names.len() as u32);
        0
    }

    fn es_ioctlv(&mut self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> i32 {
        let written = match arg {
            // GetDeviceID
            [0x07, 0, 1, table, _] => ioctl_vectors(mem, table)
                .and_then(|[out]| write_es_view(mem, req, out, &0x0403_ac68u32.to_be_bytes())),
            [0x09..=0x0b | 0x23, ..] => {
                return self
                    .es_content_request(mem, req, arg)
                    .unwrap_or_else(|error| error);
            }
            [0x0c..=0x0f, ..] => self.es_title_inventory(mem, req, arg),
            [0x10 | 0x11, ..] => {
                return self
                    .es_installed_contents_query(mem, req, arg)
                    .err()
                    .unwrap_or(0);
            }
            // GetConsumption: no limits, zero entries.
            [0x16, 1, 2, table, _] => {
                ioctl_vectors(mem, table).and_then(|[ticket, limits, count]| {
                    if ticket.1 != 8 {
                        return None;
                    }
                    mem.ram(ticket.0, 8)?;
                    if limits.1 != 0 {
                        mem.ram(limits.0, limits.1 as usize)?;
                    }
                    write_es_view(mem, req, count, &[0; 4])
                })
            }
            [0x14 | 0x15 | 0x34 | 0x35, ..] => {
                return self
                    .es_installed_tmd_query(mem, req, arg)
                    .err()
                    .unwrap_or(0);
            }
            [0x36, 0, 1, table, _] => {
                let Some([out]) = ioctl_vectors(mem, table) else {
                    return ES_EINVAL;
                };
                if out.1 != 4 {
                    return ES_EINVAL;
                }
                write_es_view(mem, req, out, &self.shared_content_count().to_be_bytes())
            }
            [0x37, 1, 1, table, _] => self.es_shared_hashes(mem, req, table),
            _ => None,
        };
        written.map_or(ES_EINVAL, |()| 0)
    }

    fn es_title_query(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        match arg {
            [0x20, 0, 1, table, _] => {
                let [out] = ioctl_vectors(mem, table)?;
                write_es_view(mem, req, out, &self.title_id.to_be_bytes())
            }
            [0x1d, 1, 1, table, _] => {
                let [title, out] = ioctl_vectors(mem, table)?;
                let id = Self::es_title_id(mem, title)?;
                let path = format!("/title/{:08x}/{:08x}/data\0", id >> 32, id as u32);
                write_es_view(mem, req, out, path.as_bytes())
            }
            _ => None,
        }
    }

    fn es_title_id(mem: &Mem, title: Buf) -> Option<u64> {
        if title.1 < 8 {
            return None;
        }
        Some(u64::from_be_bytes(mem.ram(title.0, 8)?.try_into().ok()?))
    }

    fn es_title_inventory(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        let (limit, out) = match arg {
            [0x0c | 0x0e, 0, 1, table, _] => {
                let [out] = ioctl_vectors(mem, table)?;
                if out.1 != 4 {
                    return None;
                }
                (None, out)
            }
            [0x0d | 0x0f, 1, 1, table, _] => {
                let [limit, out] = ioctl_vectors(mem, table)?;
                if limit.1 != 4 {
                    return None;
                }
                let count = u32::from_be_bytes(mem.ram(limit.0, 4)?.try_into().ok()?);
                if count.checked_mul(8) != Some(out.1) {
                    return None;
                }
                (Some(count as usize), out)
            }
            _ => return None,
        };
        mem.ram(out.0, out.1 as usize)?;
        let owned = matches!(arg[0], 0x0c | 0x0d);
        let ids = self.nand_title_ids(owned);
        if let Some(limit) = limit {
            let bytes: Vec<_> = ids
                .into_iter()
                .take(limit)
                .flat_map(u64::to_be_bytes)
                .collect();
            if bytes.is_empty() {
                return Some(());
            }
            write_es_view(mem, req, out, &bytes)
        } else {
            let count = u32::try_from(ids.len()).ok()?;
            write_es_view(mem, req, out, &count.to_be_bytes())
        }
    }

    fn nand_title_ids(&self, owned: bool) -> Vec<u64> {
        let parse_part = |name: &str| {
            if name.len() != 8 || !name.as_bytes().iter().all(u8::is_ascii_hexdigit) {
                return None;
            }
            u32::from_str_radix(name, 16).ok()
        };
        let metadata = nand_metadata::Metadata::open(&self.nand).ok();
        let directory = |path: &Path| {
            if !nand::usage_metadata(&self.nand, path).is_ok_and(|entry| entry.is_dir()) {
                return Vec::new();
            }
            let Ok(entries) = std::fs::read_dir(path) else {
                return Vec::new();
            };
            let mut names: Vec<_> = entries
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect();
            let ordered = metadata
                .as_ref()
                .is_some_and(|index| index.sort_directory(path, &mut names).is_ok());
            if !ordered {
                names.sort();
            }
            names
        };
        let root = self.nand.join(if owned { "ticket" } else { "title" });
        let mut titles = Vec::new();
        for kind in directory(&root) {
            let Some(high) = parse_part(&kind) else {
                continue;
            };
            let path = root.join(kind);
            for name in directory(&path) {
                let stem = if owned {
                    name.strip_suffix(".tik")
                        .or_else(|| name.strip_suffix(".tv1"))
                } else {
                    Some(name.as_str())
                };
                let Some(low) = stem.and_then(parse_part) else {
                    continue;
                };
                let Ok(metadata) = nand::usage_metadata(&self.nand, &path.join(name)) else {
                    continue;
                };
                let valid_kind = if owned {
                    metadata.is_file()
                } else {
                    metadata.is_dir()
                };
                if !valid_kind {
                    continue;
                }
                titles.push(u64::from(high) << 32 | u64::from(low));
            }
        }
        titles
    }

    fn es_installed_ticket_query(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        match arg {
            [0x12, 1, 1, table, _] => {
                let [title, out] = ioctl_vectors(mem, table)?;
                let id = Self::es_title_id(mem, title)?;
                let (count, _) = self.installed_ticket_views(id, 0).unwrap_or_default();
                write_es_view(mem, req, out, &count.to_be_bytes())
            }
            [0x13, 2, 1, table, _] => {
                let [title, limit, out] = ioctl_vectors(mem, table)?;
                let id = Self::es_title_id(mem, title)?;
                if limit.1 != 4 {
                    return None;
                }
                let limit = u32::from_be_bytes(mem.ram(limit.0, 4)?.try_into().ok()?);
                let capacity = limit.checked_mul(TICKET_VIEW_SIZE as u32)?;
                if out.1 < capacity {
                    return None;
                }
                mem.ram(out.0, capacity as usize)?;
                let (_, views) = self.installed_ticket_views(id, limit).unwrap_or_default();
                if views.is_empty() {
                    return Some(());
                }
                write_es_view(mem, req, out, &views)
            }
            _ => None,
        }
    }

    fn installed_ticket_views(&self, title: u64, limit: u32) -> Option<(u32, Vec<u8>)> {
        let path = self.nand.join(format!(
            "ticket/{:08x}/{:08x}.tik",
            title >> 32,
            title as u32
        ));
        if !nand::usage_metadata(&self.nand, &path).ok()?.is_file() {
            return None;
        }
        let file = std::fs::File::open(path).ok()?;
        let len = file.metadata().ok()?.len();
        if !len.is_multiple_of(TICKET_SIZE as u64) {
            return None;
        }
        let count = u32::try_from(len / TICKET_SIZE as u64).ok()?;
        let mut views = Vec::with_capacity(count.min(limit) as usize * TICKET_VIEW_SIZE);
        let mut file = BufReader::new(file);
        let mut ticket = [0; TICKET_SIZE];
        for i in 0..count {
            file.read_exact(&mut ticket).ok()?;
            let view =
                ticket_view(&ticket).filter(|view| view[0x10..0x18] == title.to_be_bytes())?;
            if i < limit {
                views.extend_from_slice(&view);
            }
        }
        // Publish a view only after validating all records in the file.
        (file.read(&mut [0]).ok()? == 0).then_some((count, views))
    }

    fn es_installed_tmd_query(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Result<(), i32> {
        let (title, size, out) = match arg {
            [0x14 | 0x34, 1, 1, table, _] => {
                let [title, out] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                if out.1 != 4 {
                    return Err(ES_EINVAL);
                }
                (title, None, out)
            }
            [0x15 | 0x35, 2, 1, table, _] => {
                let [title, size, out] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                (title, Some(size), out)
            }
            _ => return Err(ES_EINVAL),
        };
        if title.1 != 8 {
            return Err(ES_EINVAL);
        }
        let id = Self::es_title_id(mem, title).ok_or(ES_EINVAL)?;
        let tmd = self.installed_tmd(id).ok_or(FS_ENOENT)?;
        let data = if matches!(arg[0], 0x14 | 0x15) {
            tmd_view(&tmd).ok_or(FS_ENOENT)?
        } else {
            if arg[0] == 0x35 && out.1 as usize != tmd.len() {
                return Err(ES_EINVAL);
            }
            tmd
        };
        write_sized_es_data(mem, req, size, out, &data).ok_or(ES_EINVAL)
    }

    fn installed_tmd(&self, title: u64) -> Option<Vec<u8>> {
        let path = self.title_content_dir(title).join("title.tmd");
        let mut tmd = Vec::new();
        self.open_nand_file(&path)?
            .take(MAX_STORED_TMD_SIZE as u64 + 1)
            .read_to_end(&mut tmd)
            .ok()?;
        if tmd.len() > MAX_STORED_TMD_SIZE {
            return None;
        }
        tmd_contents(&tmd)?;
        (tmd[0x18c..0x194] == title.to_be_bytes()).then_some(tmd)
    }

    fn es_content_request(&mut self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Result<i32, i32> {
        fn input_word(mem: &Mem, input: Buf) -> Result<u32, i32> {
            if input.1 != 4 {
                return Err(ES_EINVAL);
            }
            let word = mem.ram(input.0, 4).ok_or(ES_EINVAL)?;
            Ok(u32::from_be_bytes(word.try_into().unwrap()))
        }

        let (descriptor, output, seek) = match arg {
            [0x09, 1, 0, table, _] => {
                let [index] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                let index = u16::try_from(input_word(mem, index)?).map_err(|_| ES_EINVAL)?;
                if self.fs_handle_count() >= FS_MAX_FDS {
                    return Err(FS_ENFILE);
                }
                let slot = self
                    .es_contents
                    .iter()
                    .position(Option::is_none)
                    .ok_or(FS_ENFILE)?;
                self.es_contents[slot] = Some(self.open_es_content(index)?);
                return Ok(slot as i32);
            }
            [0x0a, 1, 1, table, _] => {
                let [fd, out] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                (input_word(mem, fd)?, Some(out), None)
            }
            [0x0b, 1, 0, table, _] => {
                let [fd] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                (input_word(mem, fd)?, None, None)
            }
            [0x23, 3, 0, table, _] => {
                let [fd, offset, mode] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                let fd = input_word(mem, fd)?;
                let offset = input_word(mem, offset)? as i32;
                let mode = input_word(mem, mode)?;
                (fd, None, Some((offset, mode)))
            }
            _ => return Err(ES_EINVAL),
        };
        let slot = descriptor as usize;
        let content = self
            .es_contents
            .get(slot)
            .ok_or(ES_EINVAL)?
            .as_ref()
            .ok_or(IPC_EINVAL)?;
        if let Some(out) = output {
            let dest = mem.ram(out.0, out.1 as usize).ok_or(ES_EINVAL)?;
            if ram_spans_overlap(dest, mem.ram(req, 12).ok_or(ES_EINVAL)?) {
                return Err(ES_EINVAL);
            }
            let size = out.1.min(content.len - content.pos);
            if size == 0 {
                return Ok(0);
            }
            // Ordinary FS closes publish staged changes by replacing the
            // host file. Follow the bound NAND path after that publication.
            let mut file = self.open_nand_file(&content.host).ok_or(FS_ENOENT)?;
            let mut data = vec![0; size as usize];
            file.seek(SeekFrom::Start(u64::from(content.pos)))
                .map_err(|_| FS_EINVAL)?;
            file.read_exact(&mut data).map_err(|_| FS_EINVAL)?;
            write_es_view(mem, req, out, &data).ok_or(ES_EINVAL)?;
            self.es_contents[slot].as_mut().unwrap().pos += size;
            Ok(size as i32)
        } else if let Some((offset, mode)) = seek {
            let base = match mode {
                0 => 0,
                1 => content.pos,
                2 => content.len,
                _ => return Err(FS_EINVAL),
            };
            let pos = i64::from(base) + i64::from(offset);
            if !(0..=i64::from(content.len)).contains(&pos) {
                return Err(FS_EINVAL);
            }
            self.es_contents[slot].as_mut().unwrap().pos = pos as u32;
            Ok(pos as i32)
        } else {
            self.es_contents[slot] = None;
            Ok(0)
        }
    }

    fn open_es_content(&self, index: u16) -> Result<EsContent, i32> {
        let installed;
        let tmd = if let Some(tmd) = self.active_disc_tmd() {
            tmd
        } else {
            installed = self.installed_tmd(self.title_id).ok_or(FS_ENOENT)?;
            &installed
        };
        let records = tmd_contents(tmd)
            .ok_or(ES_EINVAL)?
            .as_chunks::<TMD_CONTENT_SIZE>()
            .0;
        let index_bytes = index.to_be_bytes();
        let record = records
            .iter()
            .find(|record| record[4..6] == index_bytes)
            .ok_or(ES_EINVAL)?;
        let id = u32::from_be_bytes(record[..4].try_into().unwrap());
        let host = if record[6] & 0x80 != 0 {
            let entry = self
                .shared_content_map()
                .find(|entry| {
                    entry[SHARED_CONTENT_NAME_SIZE..]
                        == record[TMD_CONTENT_SIZE - CONTENT_HASH_SIZE..]
                })
                .ok_or(FS_ENOENT)?;
            self.shared_content_path(&entry[..SHARED_CONTENT_NAME_SIZE])
                .ok_or(FS_ENOENT)?
        } else {
            self.title_content_dir(self.title_id)
                .join(format!("{id:08x}.app"))
        };
        self.open_bound_es_content(host)
    }

    fn open_bound_es_content(&self, host: PathBuf) -> Result<EsContent, i32> {
        let file = self.open_nand_file(&host).ok_or(FS_ENOENT)?;
        let len = file.metadata().map_err(|_| FS_EINVAL)?.len();
        let len = i32::try_from(len).map_err(|_| FS_EINVAL)? as u32;
        Ok(EsContent { host, pos: 0, len })
    }

    fn restore_es_content(&self, path: &Path) -> Result<EsContent, i32> {
        let local = self.title_content_dir(self.title_id);
        let local = local.strip_prefix(&self.nand).map_err(|_| ES_EINVAL)?;
        let parent = path.parent().ok_or(ES_EINVAL)?;
        let stem = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".app"))
            .ok_or(ES_EINVAL)?;
        if (parent != local && parent != Path::new("shared1"))
            || stem.len() != 8
            || !stem.as_bytes().iter().all(u8::is_ascii_hexdigit)
        {
            return Err(ES_EINVAL);
        }
        self.open_bound_es_content(self.nand.join(path))
    }

    fn es_installed_contents_query(
        &self,
        mem: &mut Mem,
        req: u32,
        arg: [u32; 5],
    ) -> Result<(), i32> {
        let (title, limit, out) = match arg {
            [0x10, 1, 1, table, _] => {
                let [title, out] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                if out.1 != 4 {
                    return Err(ES_EINVAL);
                }
                (title, None, out)
            }
            [0x11, 2, 1, table, _] => {
                let [title, limit, out] = ioctl_vectors(mem, table).ok_or(ES_EINVAL)?;
                if limit.1 != 4 {
                    return Err(ES_EINVAL);
                }
                let count =
                    u32::from_be_bytes(mem.ram(limit.0, 4).ok_or(ES_EINVAL)?.try_into().unwrap());
                if count.checked_mul(4) != Some(out.1) {
                    return Err(ES_EINVAL);
                }
                (title, Some(count as usize), out)
            }
            _ => return Err(ES_EINVAL),
        };
        if title.1 != 8 {
            return Err(ES_EINVAL);
        }
        mem.ram(out.0, out.1 as usize).ok_or(ES_EINVAL)?;
        let id = Self::es_title_id(mem, title).ok_or(ES_EINVAL)?;
        let tmd = self.installed_tmd(id).ok_or(FS_ENOENT)?;
        let records = tmd_contents(&tmd).ok_or(FS_ENOENT)?;
        let mut contents = self.installed_content_ids(id, records);
        if let Some(limit) = limit {
            contents.truncate(limit * 4);
            if contents.is_empty() {
                return Ok(());
            }
        } else {
            contents = ((contents.len() / 4) as u32).to_be_bytes().to_vec();
        }
        write_es_view(mem, req, out, &contents).ok_or(ES_EINVAL)
    }

    fn installed_content_ids(&self, title: u64, records: &[u8]) -> Vec<u8> {
        const HASH_OFFSET: usize = TMD_CONTENT_SIZE - CONTENT_HASH_SIZE;
        let is_shared = |record: &[u8; TMD_CONTENT_SIZE]| record[6] & 0x80 != 0;
        let (records, _) = records.as_chunks::<TMD_CONTENT_SIZE>();
        let local_dir = self.title_content_dir(title);
        let mut shared_names: HashMap<_, Option<[u8; SHARED_CONTENT_NAME_SIZE]>> = records
            .iter()
            .filter(|record| is_shared(record))
            .map(|record| (&record[HASH_OFFSET..], None))
            .collect();
        // Retain only hashes requested by the TMD, keeping their first complete map entry.
        if !shared_names.is_empty() {
            let mut unmatched = shared_names.len();
            for entry in self.shared_content_map() {
                let (name, hash) = entry.split_at(SHARED_CONTENT_NAME_SIZE);
                if let Some(slot @ None) = shared_names.get_mut(hash) {
                    *slot = Some(name.try_into().unwrap());
                    unmatched -= 1;
                    if unmatched == 0 {
                        break;
                    }
                }
            }
        }
        let mut ids = Vec::new();
        for record in records {
            let id = u32::from_be_bytes(record[..4].try_into().unwrap());
            let path = if is_shared(record) {
                let Some(name) = shared_names[&record[HASH_OFFSET..]] else {
                    continue;
                };
                let Some(path) = self.shared_content_path(&name) else {
                    continue;
                };
                path
            } else {
                local_dir.join(format!("{id:08x}.app"))
            };
            if self.open_nand_file(&path).is_some() {
                ids.extend_from_slice(&record[..4]);
            }
        }
        ids
    }

    fn es_shared_hashes(&self, mem: &mut Mem, req: u32, table: u32) -> Option<()> {
        let [limit, out] = ioctl_vectors(mem, table)?;
        if limit.1 != 4 {
            return None;
        }
        let limit = u32::from_be_bytes(mem.ram(limit.0, 4)?.try_into().ok()?);
        if limit.checked_mul(CONTENT_HASH_SIZE as u32) != Some(out.1) {
            return None;
        }
        mem.ram(out.0, out.1 as usize)?;
        let mut hashes = Vec::new();
        for entry in self.shared_content_map().take(limit as usize) {
            hashes.extend_from_slice(&entry[SHARED_CONTENT_NAME_SIZE..]);
        }
        if hashes.is_empty() {
            return Some(());
        }
        write_es_view(mem, req, out, &hashes)
    }

    fn shared_content_map(&self) -> impl Iterator<Item = [u8; SHARED_MAP_RECORD_SIZE]> {
        let path = self.nand.join("shared1/content.map");
        let mut map = self.open_nand_file(&path).map(BufReader::new);
        std::iter::from_fn(move || {
            let mut entry = [0; SHARED_MAP_RECORD_SIZE];
            map.as_mut()?.read_exact(&mut entry).ok()?;
            Some(entry)
        })
    }

    fn shared_content_path(&self, name: &[u8]) -> Option<PathBuf> {
        if name.len() != SHARED_CONTENT_NAME_SIZE || !name.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let name = std::str::from_utf8(name).ok()?;
        Some(self.nand.join(format!("shared1/{name}.app")))
    }

    fn shared_content_count(&self) -> u32 {
        let path = self.nand.join("shared1");
        if !nand::usage_metadata(&self.nand, &path).is_ok_and(|metadata| metadata.is_dir()) {
            return 0;
        }
        let Ok(entries) = std::fs::read_dir(path) else {
            return 0;
        };
        entries
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_type().is_ok_and(|kind| kind.is_file())
                    && entry.file_name().to_str().is_some_and(|name| {
                        name.len() == SHARED_CONTENT_NAME_SIZE + 4 && name.ends_with(".app")
                    })
            })
            .count() as u32
    }

    fn title_content_dir(&self, title: u64) -> PathBuf {
        self.nand.join(format!(
            "title/{:08x}/{:08x}/content",
            title >> 32,
            title as u32
        ))
    }

    fn open_nand_file(&self, path: &Path) -> Option<std::fs::File> {
        if !nand::usage_metadata(&self.nand, path).ok()?.is_file() {
            return None;
        }
        std::fs::File::open(path).ok()
    }

    fn es_disc_tmd_view(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        let (source, size, out) = match arg {
            [0x19, 1, 1, table, _] => {
                let [source, out] = ioctl_vectors(mem, table)?;
                (source, None, out)
            }
            [0x1a, 2, 1, table, _] => {
                let [source, size, out] = ioctl_vectors(mem, table)?;
                (source, Some(size), out)
            }
            _ => return None,
        };
        let tmd = match source.1 {
            0 => self.active_disc_tmd()?,
            size if size < 4 * 1024 * 1024 => mem.ram(source.0, size as usize)?,
            _ => return None,
        };
        write_sized_es_data(mem, req, size, out, &tmd_view(tmd)?)
    }

    fn es_disc_tmd_bytes(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        let tmd = self.active_disc_tmd()?;
        let (size, out) = match arg {
            [0x39, 0, 1, table, _] => {
                let [out] = ioctl_vectors(mem, table)?;
                (None, out)
            }
            [0x3a, 1, 1, table, _] => {
                let [size, out] = ioctl_vectors(mem, table)?;
                (Some(size), out)
            }
            _ => return None,
        };
        write_sized_es_data(mem, req, size, out, tmd)
    }

    fn active_disc_tmd(&self) -> Option<&[u8]> {
        self.disc_ticket_view.as_ref()?;
        tmd_contents(&self.tmd)?;
        (self.tmd[0x18c..0x194] == self.title_id.to_be_bytes()).then_some(self.tmd.as_slice())
    }

    fn es_disc_ticket_view(&self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> Option<()> {
        if (arg[1], arg[2]) != (1, 1) {
            return None;
        }
        let [source, out] = ioctl_vectors(mem, arg[3])?;
        if out.1 as usize != TICKET_VIEW_SIZE {
            return None;
        }
        let data = match source.1 as usize {
            0 => self.disc_ticket_view?,
            TICKET_SIZE => ticket_view(mem.ram(source.0, TICKET_SIZE)?)?,
            _ => return None,
        };
        write_es_view(mem, req, out, &data)
    }

    fn di_ioctl(&mut self, mem: &mut Mem, req: u32, i: u32, inb: Buf, out: Buf) -> i32 {
        let Some(command) = di_command(mem, inb) else {
            return DI_SECURITY_ERROR;
        };
        match i {
            0x12 => {
                let mut inquiry = [0; 0x20];
                inquiry[..4].copy_from_slice(&2u32.to_be_bytes());
                inquiry[4..8].copy_from_slice(&0x2006_0526u32.to_be_bytes());
                inquiry[8..12].copy_from_slice(&0x4100_0000u32.to_be_bytes());
                let result = di_write(mem, req, out, &inquiry, DI_READ_TIMED_OUT);
                if result == DI_OK {
                    self.drive.begin_transfer(0x20);
                }
                result
            }
            0x70 => {
                if let Err(status) = di_output(mem, req, out, 0x20, DI_READ_TIMED_OUT) {
                    return status;
                }
                if out.0 & 0x1f != 0 {
                    return DI_BAD_ARGUMENT;
                }
                if let Err(status) = self.drive.start_read(0x20, true) {
                    return status;
                }
                put(mem, out, self.disc.disc_id());
                DI_OK
            }
            0x71 if !self.partition_open => DI_SECURITY_ERROR,
            // Read / UnencryptedRead: in = [cmd, length, offset >> 2].
            0x71 | 0x8D => {
                let len = rd32(mem, inb.0 + 4) as usize;
                let offset_words = rd32(mem, inb.0 + 8);
                let off = u64::from(offset_words) << 2;
                let short = if i == 0x71 {
                    DI_SECURITY_ERROR
                } else {
                    DI_READ_TIMED_OUT
                };
                if let Err(status) = di_output(mem, req, out, len, short) {
                    return status;
                }
                if i == 0x8D {
                    let end = off + len as u64;
                    let capacity_check = [0x460a_0000u32, 0x7ed4_0000]
                        .into_iter()
                        .map(|word_offset| u64::from(word_offset) << 2)
                        .any(|start| off >= start && end <= start + 0x20);
                    if !capacity_check && end > di::WII_SYSTEM_AREA_SIZE as u64 {
                        return DI_SECURITY_ERROR;
                    }
                    if len & 0x1f != 0 || out.0 & 0x1f != 0 {
                        return DI_BAD_ARGUMENT;
                    }
                    if capacity_check {
                        // IOS permits these windows past the end of pressed media.
                        // A read cannot obtain those bytes from the mounted disc.
                        if let Err(status) = self.drive.start_read(len as u32, false) {
                            return status;
                        }
                        self.drive.pending_error = DI_BLOCK_OUT_OF_BOUNDS;
                        return DI_ERROR;
                    }
                    if let Some(area) = self.disc.system_area() {
                        if let Err(status) = self.drive.start_read(len as u32, false) {
                            return status;
                        }
                        put(mem, out, &area[off as usize..end as usize]);
                        return DI_OK;
                    }
                }
                // IOS records the sector argument, rather than the DMA byte
                // count, for a decrypting read.
                let length = if i == 0x71 { offset_words } else { len as u32 };
                if let Err(status) = self.drive.start_read(length, false) {
                    return status;
                }
                if i == 0x71 && !self.disc.contains_read(off, len) {
                    self.drive.pending_error = DI_BLOCK_OUT_OF_BOUNDS;
                    return DI_ERROR;
                }
                // Commit only after the full read so a host error leaves guest RAM intact.
                let mut buf = vec![0u8; len];
                if let Some(f) = self.disc.file_at(off) {
                    self.note = format!(
                        " ({}+{:#x})",
                        f.file_name()
                            .map_or(f.to_string_lossy(), |n| n.to_string_lossy()),
                        off
                    );
                }
                if !self.disc.read(off, &mut buf) {
                    self.drive.pending_error = DI_UNRECOVERED_READ;
                    return DI_ERROR;
                }
                put(mem, out, &buf);
                DI_OK
            }
            // An open cover holds the request in dispatch until reinsertion.
            0x79 => DI_COVER_CLOSED,
            0x7A => {
                let cover = self.disc_cover_register();
                di_write(mem, req, out, &cover.to_be_bytes(), DI_SECURITY_ERROR)
            }
            0x85 | 0x89 => {
                self.drive.cover_irq_enabled = i == 0x89;
                DI_OK
            }
            0x86 => {
                self.drive.cover_irq_pending = false;
                DI_OK
            }
            // UnmaskStatusInterrupts is a no-op in IOS.
            0x87 => DI_OK,
            // GetLength and GetImmBuf.
            0x83 => di_write(
                mem,
                req,
                out,
                &self.drive.last_length.to_be_bytes(),
                DI_SECURITY_ERROR,
            ),
            0x84 => di_write(
                mem,
                req,
                out,
                &self.disc_immediate_register().to_be_bytes(),
                DI_SECURITY_ERROR,
            ),
            0x80 | 0x82 | 0xA4 => {
                let dma_length = if i == 0xA4 { 0x20 } else { 0x800 };
                if let Err(status) =
                    di_output(mem, req, out, dma_length as usize, DI_READ_TIMED_OUT)
                {
                    return status;
                }
                if out.0 & 0x1f != 0 {
                    return DI_BAD_ARGUMENT;
                }
                // IOS sets up DMA before the retail drive rejects these commands.
                self.drive.begin_transfer(dma_length);
                self.drive.pending_error = DI_INVALID_COMMAND;
                DI_ERROR
            }
            // ReadDvdCopyright copies the previous immediate word when the drive rejects it.
            0x81 => {
                let result = di_write(
                    mem,
                    req,
                    out,
                    &self.disc_immediate_register().to_be_bytes(),
                    DI_BAD_ARGUMENT,
                );
                if result != DI_OK {
                    return result;
                }
                self.drive.pending_error = DI_INVALID_COMMAND;
                DI_ERROR
            }
            // DVDLowSeek is an immediate command with no result copy. Reads
            // on the extracted disc continue to carry their own offsets.
            0xAB => {
                self.drive.pending_error = 0;
                DI_OK
            }
            0xDA => {
                if let Err(status) = di_output(mem, req, out, di::BCA_SIZE, DI_READ_TIMED_OUT) {
                    return status;
                }
                if out.0 & 0x1f != 0 {
                    return DI_BAD_ARGUMENT;
                }
                self.drive.begin_transfer(di::BCA_SIZE as u32);
                if self.drive.state == DriveState::CoverOpened {
                    self.drive.pending_error = DI_MEDIUM_NOT_PRESENT;
                    return DI_ERROR;
                }
                let Some(bca) = self.disc.bca() else {
                    self.drive.pending_error = DI_UNRECOVERED_READ;
                    return DI_ERROR;
                };
                put(mem, out, bca);
                DI_OK
            }
            // DVDLowSetMaximumRotation uses the two low bits of the mode word.
            0xDD if inb.0 & 3 != 0 => DI_SECURITY_ERROR,
            0xDD => {
                if rd32(mem, inb.0 + 4) & 3 == 3 {
                    self.drive.pending_error = DI_INVALID_FIELD;
                    DI_ERROR
                } else {
                    self.drive.pending_error = 0;
                    DI_OK
                }
            }
            0xE0 => {
                let status = self.drive.state.status_byte();
                let error = (status << 24) | self.drive.pending_error;
                let result = di_write(mem, req, out, &error.to_be_bytes(), DI_BAD_ARGUMENT);
                if result == DI_OK {
                    self.drive.immediate = error;
                    self.drive.pending_error = 0;
                }
                result
            }
            // AudioBufferConfig returns the previous immediate word even on a drive error.
            0xE4 => {
                let result = di_write(
                    mem,
                    req,
                    out,
                    &self.drive.immediate.to_be_bytes(),
                    DI_BAD_ARGUMENT,
                );
                if result != DI_OK {
                    return result;
                }
                self.drive.pending_error = if self.drive.state == DriveState::Ready {
                    DI_INVALID_PERIOD
                } else {
                    self.drive.read_error()
                };
                if self.drive.pending_error == 0 {
                    DI_OK
                } else {
                    DI_ERROR
                }
            }
            0xE3 => {
                let eject = command[7] & 1 != 0 && command[11] & 1 == 0;
                let result = if eject && out.0 == 0 && out.1 == 0 {
                    DI_OK
                } else {
                    di_write(
                        mem,
                        req,
                        out,
                        &self.drive.immediate.to_be_bytes(),
                        DI_BAD_ARGUMENT,
                    )
                };
                if result == DI_OK {
                    self.drive.pending_error = 0;
                    if eject {
                        self.set_disc_inserted(false);
                    } else if !matches!(
                        self.drive.state,
                        DriveState::DiscChanged | DriveState::CoverOpened
                    ) {
                        self.drive.state = DriveState::MotorStopped;
                    }
                }
                result
            }
            0x88 => {
                let status = if self.drive.state == DriveState::CoverOpened {
                    1u32
                } else {
                    2
                };
                di_write(mem, req, out, &status.to_be_bytes(), DI_SECURITY_ERROR)
            }
            0x95 => di_write(
                mem,
                req,
                out,
                &self.disc_status_register().to_be_bytes(),
                DI_SECURITY_ERROR,
            ),
            // The file-backed drive completes via IOS without starting PPC DMA.
            0x96 => di_write(mem, req, out, &0u32.to_be_bytes(), DI_SECURITY_ERROR),
            // NotifyReset and Reset close the partition and mask cover interrupts.
            0x7E | 0x8A => {
                self.partition_open = false;
                self.drive.cover_irq_enabled = false;
                self.drive.status_irq_masks |= DI_IOS_STATUS_MASKS;
                if i == 0x8A {
                    self.drive.pending_error = 0;
                    if self.drive.state != DriveState::CoverOpened {
                        self.drive.state = if rd32(mem, inb.0 + 4) == 0 {
                            DriveState::DiscChanged
                        } else {
                            DriveState::DiscIdNotRead
                        };
                    }
                }
                DI_OK
            }
            0x8C => {
                self.partition_open = false;
                DI_OK
            }
            // The obsolete SetSpinupFlag command is recognized but invalid.
            0x7F => DI_BAD_ARGUMENT,
            _ => DI_SECURITY_ERROR,
        }
    }

    /// USB v0 control, interrupt, and short or long bulk messages.
    fn bt_ioctlv(&mut self, mem: &Mem, req: u32, arg: [u32; 5]) -> Option<i32> {
        let transfer = match arg {
            [0, 6, 1, table, _] => ioctl_vectors::<7>(mem, table).and_then(|vectors| {
                for (&Buf(address, len), width) in vectors[..6].iter().zip([1, 1, 2, 2, 2, 1]) {
                    if len != width {
                        return None;
                    }
                    mem.ram(address, width as usize)?;
                }
                let length = u16::from_le_bytes(mem.ram(vectors[4].0, 2)?.try_into().ok()?);
                Some((0, vectors[6], u32::from(length)))
            }),
            [kind @ (1 | 2 | 0x0a), 2, 1, table, _] => {
                ioctl_vectors(mem, table).and_then(|[endpoint, length, data]| {
                    if endpoint.1 != 1 {
                        return None;
                    }
                    let length = match (kind, mem.ram(length.0, length.1 as usize)?) {
                        (0x0a, &[a, b, c, d]) => u32::from_be_bytes([a, b, c, d]),
                        (1 | 2, &[a, b]) => u32::from(u16::from_be_bytes([a, b])),
                        _ => return None,
                    };
                    Some((mem.ram(endpoint.0, 1)?[0], data, length))
                })
            }
            _ => None,
        };
        let Some((endpoint, Buf(address, capacity), length)) = transfer else {
            return Some(IPC_EINVAL);
        };
        let Some(packet) = mem
            .ram(address, capacity as usize)
            .and_then(|b| b.get(..length as usize))
        else {
            return Some(IPC_EINVAL);
        };
        if arg[0] == 0 {
            self.bt.command(packet);
        } else if endpoint & 0x80 != 0 {
            let Some(reply) = mem.ram(req, 12) else {
                return Some(IPC_EINVAL);
            };
            if ram_spans_overlap(reply, packet) {
                return Some(IPC_EINVAL);
            }
            let waiting = (req, address, length);
            if arg[0] == 2 {
                self.bt.intr_waiting.push_back(waiting);
            } else {
                self.bt.bulk_waiting.push_back(waiting);
            }
            return None;
        } else if matches!(arg[0], 1 | 0x0a) {
            self.bt.acl(packet);
        }
        Some(length as i32)
    }

    fn di_check_certificate_chain(&self, mem: &Mem, cert: Buf) -> Result<(), i32> {
        if cert.1 == 0 {
            return Ok(());
        }
        let supplied = mem
            .ram(cert.0, cert.1 as usize)
            .filter(|_| cert.0 != 0)
            .ok_or(DI_BAD_ARGUMENT)?;
        if self.disc_cert_chain.as_deref() != Some(supplied) {
            return Err(DI_SECURITY_ERROR);
        }
        Ok(())
    }

    fn di_ioctlv(&mut self, mem: &mut Mem, req: u32, arg: [u32; 5]) -> i32 {
        let counts = match arg[0] {
            0x8B => (3, 2),
            0x94 => (4, 1),
            _ => return DI_BAD_ARGUMENT,
        };
        if (arg[1], arg[2]) != counts {
            return DI_BAD_ARGUMENT;
        }
        let Some([command, ticket, input_metadata, output_tmd_or_cert, es]) =
            ioctl_vectors(mem, arg[3])
        else {
            return DI_BAD_ARGUMENT;
        };
        let Some(command) = di_command(mem, command) else {
            return DI_BAD_ARGUMENT;
        };
        let offset_words = u32::from_be_bytes(command[4..8].try_into().unwrap());
        if self.drive.state == DriveState::CoverOpened || !self.disc.matches_partition(offset_words)
        {
            return DI_SECURITY_ERROR;
        }
        let Ok(es_out) = di_output(mem, req, es, 4, DI_BAD_ARGUMENT) else {
            return DI_BAD_ARGUMENT;
        };
        if arg[0] == 0x94 {
            // The port mounts one extracted partition. Accept the cached view
            // and TMD for that partition without replacing its metadata.
            let (Some(view), Some(tmd)) = (
                mem.ram(ticket.0, ticket.1 as usize)
                    .filter(|_| ticket.0 != 0 && ticket.1 as usize == TICKET_VIEW_SIZE),
                mem.ram(input_metadata.0, input_metadata.1 as usize)
                    .filter(|tmd| input_metadata.0 != 0 && !tmd.is_empty()),
            ) else {
                return DI_BAD_ARGUMENT;
            };
            if let Err(status) = self.di_check_certificate_chain(mem, output_tmd_or_cert) {
                return status;
            }
            if self.disc_ticket_view.as_ref().map(|view| view.as_slice()) != Some(view)
                || self.active_disc_tmd() != Some(tmd)
            {
                return DI_SECURITY_ERROR;
            }
        } else {
            if ticket.0 != 0 || ticket.1 != 0 {
                let Some(supplied) = mem
                    .ram(ticket.0, TICKET_SIZE)
                    .filter(|_| ticket.0 != 0 && ticket.1 as usize == TICKET_SIZE)
                else {
                    return DI_BAD_ARGUMENT;
                };
                if self.disc_ticket.as_ref().map(|ticket| ticket.as_slice()) != Some(supplied) {
                    return DI_SECURITY_ERROR;
                }
            }
            if let Err(status) = self.di_check_certificate_chain(mem, input_metadata) {
                return status;
            }
            // OpenPartition returns the extracted partition's TMD.
            let tmd = output_tmd_or_cert;
            let Ok(tmd_out) = di_output(mem, req, tmd, self.tmd.len(), DI_BAD_ARGUMENT) else {
                return DI_BAD_ARGUMENT;
            };
            if ram_spans_overlap(tmd_out, es_out) {
                return DI_BAD_ARGUMENT;
            }
            put(mem, tmd, &self.tmd);
        }

        wr32(mem, es.0, 0);
        self.partition_open = true;
        DI_OK
    }
}

fn write_reply(mem: &mut Mem, req: u32, result: i32) {
    // Deferred requests can also come from a restored device snapshot.
    if mem.ram(req, 12).is_none() {
        return;
    }
    let cmd = rd32(mem, req);
    wr32(mem, req + 4, result as u32);
    wr32(mem, req + 8, cmd);
    wr32(mem, req, CMD_REPLY);
}

fn fs_status(error: std::io::Error) -> i32 {
    use std::io::ErrorKind;

    match error.kind() {
        ErrorKind::AlreadyExists => FS_EEXIST,
        ErrorKind::NotFound | ErrorKind::NotADirectory => FS_ENOENT,
        ErrorKind::PermissionDenied => FS_EACCES,
        _ => FS_EINVAL,
    }
}

fn commit_nand_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::fs::{self, OpenOptions};
    use std::io::{Error, ErrorKind, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);
    let mut target = path.to_path_buf();
    let permissions = match fs::symlink_metadata(path) {
        Ok(mut metadata) => {
            // Write through an existing link, just as opening the original file does.
            if metadata.file_type().is_symlink() {
                target = fs::canonicalize(path)?;
                metadata = fs::metadata(&target)?;
            }
            if !metadata.is_file() {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "NAND target is not a regular file",
                ));
            }
            // Replacing a directory entry otherwise bypasses the target's write permissions.
            drop(OpenOptions::new().write(true).open(&target)?);
            Some(metadata.permissions())
        }
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };
    let parent = target
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "NAND target has no parent"))?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if permissions.is_some() {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let (staged, mut file) = loop {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let staged = parent.join(format!(".hle-ios-{}-{sequence}.tmp", std::process::id()));
        match options.open(&staged) {
            Ok(file) => break (staged, file),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let written = (|| {
        file.write_all(data)?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()
    })();
    // Close the stage before replacing the destination, including on Windows.
    drop(file);
    let result = written.and_then(|()| fs::rename(&staged, &target));
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

fn file_io(mem: &mut Mem, req: u32, f: &mut OpenFile, cmd: u32, arg: [u32; 5]) -> i32 {
    let mut contents = f.contents.lock().unwrap();
    match cmd {
        CMD_READ => {
            if f.access & FILE_READ == 0 {
                return FS_EACCES;
            }
            let len = arg[1] as usize;
            if len == 0 {
                return 0;
            }
            let (Some(reply), Some(output)) = (mem.ram(req, 12), mem.ram(arg[0], len)) else {
                return FS_EINVAL;
            };
            let n = len.min(contents.data.len() - f.pos);
            if ram_spans_overlap(reply, &output[..n]) {
                return FS_EINVAL;
            }
            let dst = mem.ram_mut(arg[0], n).expect("validated NAND read buffer");
            dst.copy_from_slice(&contents.data[f.pos..f.pos + n]);
            f.pos += n;
            n as i32
        }
        CMD_WRITE => {
            if f.access & FILE_WRITE == 0 {
                return FS_EACCES;
            }
            let len = arg[1] as usize;
            if len == 0 {
                return 0;
            }
            let Some(data) = mem.ram(arg[0], len) else {
                return FS_EINVAL;
            };
            let Some(end) = f
                .pos
                .checked_add(len)
                .filter(|&end| end <= i32::MAX as usize)
            else {
                return FS_EINVAL;
            };
            if contents.data.len() < end {
                contents.data.resize(end, 0);
            }
            contents.data[f.pos..end].copy_from_slice(data);
            f.pos = end;
            contents.dirty = true;
            len as i32
        }
        _ => {
            let base = match arg[1] {
                0 => 0,
                1 => f.pos as i64,
                2 => contents.data.len() as i64,
                _ => return FS_EINVAL,
            };
            let to = base + i64::from(arg[0] as i32);
            if to < 0 || to as usize > contents.data.len() {
                return FS_EINVAL;
            }
            f.pos = to as usize;
            to as i32
        }
    }
}

use guest_mem::snap::{Snap, Snapshot};

/// Open descriptors and the Bluetooth stack. An open file is saved with its
/// path relative to the NAND root, so it reopens under the loading
/// machine's own root. The disc, the TMD and the NAND root itself are the
/// loading machine's.
impl Snapshot for Ios {
    fn snap(&mut self, s: &mut Snap) {
        // Earlier formats encoded only the partition state.
        let mut tag = if self.drive.status_irq_masks != DI_IOS_STATUS_MASKS {
            *b"IOS9"
        } else if self.drive.state == DriveState::CoverOpened
            || self.drive.cover_irq_pending
            || !self.drive.cover_waiters.is_empty()
        {
            *b"IOS8"
        } else if self.stm_shutdown != StmShutdown::Running {
            *b"IOS7"
        } else if self.es_contents.iter().any(Option::is_some) {
            *b"IOS6"
        } else if self.drive.state != DriveState::Ready {
            *b"IOS5"
        } else if self.stm_hook.is_some() {
            *b"IOS4"
        } else if self.drive != DriveRegisters::default() {
            *b"IOS3"
        } else if self.partition_open {
            *b"IOS "
        } else {
            *b"IOS2"
        };
        s.bytes(&mut tag);
        if matches!(
            &tag,
            b"IOS3" | b"IOS4" | b"IOS5" | b"IOS6" | b"IOS7" | b"IOS8" | b"IOS9"
        ) {
            guest_mem::snap!(s;
                self.partition_open, self.drive.last_length, self.drive.immediate,
                self.drive.pending_error, self.drive.cover_irq_enabled
            );
        } else if s.loading() {
            self.drive = DriveRegisters::default();
            match &tag {
                b"IOS " => self.partition_open = true,
                b"IOS2" => self.partition_open = false,
                _ => s.fail(),
            }
        }
        if matches!(&tag, b"IOS5" | b"IOS6" | b"IOS7" | b"IOS8" | b"IOS9") {
            self.drive.state.snap(s);
        } else if s.loading() {
            self.drive.state = DriveState::Ready;
        }
        if matches!(&tag, b"IOS8" | b"IOS9") {
            guest_mem::snap!(s; self.drive.cover_irq_pending, self.drive.cover_waiters);
        } else if s.loading() {
            self.drive.cover_irq_pending = false;
            self.drive.cover_waiters.clear();
        }
        if &tag == b"IOS9" {
            self.drive.status_irq_masks.snap(s);
            if self.drive.status_irq_masks & !DI_STATUS_MASKS != 0 {
                return s.fail();
            }
        } else if s.loading() {
            self.drive.status_irq_masks = DI_IOS_STATUS_MASKS;
        }
        if matches!(
            &tag,
            b"IOS4" | b"IOS5" | b"IOS6" | b"IOS7" | b"IOS8" | b"IOS9"
        ) {
            self.stm_hook.snap(s);
        } else if s.loading() {
            self.stm_hook = None;
        }
        if matches!(&tag, b"IOS7" | b"IOS8" | b"IOS9") {
            self.stm_shutdown.snap(s);
        } else if s.loading() {
            self.stm_shutdown = StmShutdown::Running;
        }
        let n = s.len(self.fds.len(), 1 << 16);
        if s.loading() {
            self.fds.clear();
            self.fds.resize_with(n, || None);
        }
        let mut restored_files: HashMap<PathBuf, Arc<Mutex<FileContents>>> = HashMap::new();
        for fd in &mut self.fds {
            let mut tag: u8 = match fd {
                None => 0,
                Some(Handle::Fs) => 1,
                Some(Handle::Es) => 2,
                Some(Handle::StmImmediate) => 3,
                Some(Handle::StmEventHook) => 4,
                Some(Handle::Di) => 5,
                Some(Handle::Bluetooth) => 6,
                // Tag 7 is the original descriptor layout with unrestricted access.
                Some(Handle::File(f)) if f.access == FILE_READ_WRITE => 7,
                Some(Handle::File(f)) => 8 + f.access,
            };
            tag.snap(s);
            if s.loading() {
                *fd = match tag {
                    1 => Some(Handle::Fs),
                    2 => Some(Handle::Es),
                    3 => Some(Handle::StmImmediate),
                    4 => Some(Handle::StmEventHook),
                    5 => Some(Handle::Di),
                    6 => Some(Handle::Bluetooth),
                    7..=10 => Some(Handle::File(OpenFile {
                        host: PathBuf::new(),
                        contents: Arc::default(),
                        pos: 0,
                        access: if tag == 7 { FILE_READ_WRITE } else { tag - 8 },
                    })),
                    _ => None,
                };
            }
            if let Some(Handle::File(f)) = fd {
                let mut rel = f
                    .host
                    .strip_prefix(&self.nand)
                    .map(Path::to_path_buf)
                    .unwrap_or_default();
                {
                    let mut contents = f.contents.lock().unwrap();
                    guest_mem::snap!(s; rel, contents.data, f.pos, contents.dirty);
                    if s.loading() && f.pos > contents.data.len() {
                        s.fail();
                    }
                }
                if s.loading() {
                    f.host = nand::resolve_file_spelling(&self.nand, self.nand.join(rel));
                    if let Some(existing) = restored_files.get(&f.host) {
                        // Older checkpoints could keep different pending bytes per descriptor.
                        if *existing.lock().unwrap() == *f.contents.lock().unwrap() {
                            f.contents = existing.clone();
                        }
                    } else {
                        restored_files.insert(f.host.clone(), f.contents.clone());
                    }
                }
            }
        }
        guest_mem::snap!(s; self.held, self.bt);
        if s.loading() {
            self.restore_legacy_stm_hook = !matches!(
                &tag,
                b"IOS4" | b"IOS5" | b"IOS6" | b"IOS7" | b"IOS8" | b"IOS9"
            ) && self
                .held
                .iter()
                .any(|(description, _)| description.starts_with("stm/eventhook#"));
            self.es_contents.fill_with(|| None);
        }
        if matches!(&tag, b"IOS6" | b"IOS7" | b"IOS8" | b"IOS9") {
            self.snap_es_contents(s);
        }
    }
}

impl Ios {
    fn snap_es_contents(&mut self, s: &mut Snap) {
        for slot in 0..ES_MAX_OPEN_CONTENTS {
            let mut open = self.es_contents[slot].is_some();
            open.snap(s);
            if !open {
                continue;
            }
            let (mut pos, mut len, mut path) = self.es_contents[slot]
                .as_ref()
                .map(|content| {
                    let path = content.host.strip_prefix(&self.nand).unwrap();
                    (content.pos, content.len, path.to_path_buf())
                })
                .unwrap_or_default();
            guest_mem::snap!(s; pos, len, path);
            if s.loading() {
                let Ok(mut content) = self.restore_es_content(&path) else {
                    s.fail();
                    return;
                };
                if content.len != len || pos > len {
                    s.fail();
                    return;
                }
                content.pos = pos;
                self.es_contents[slot] = Some(content);
            }
        }
        if s.loading() && self.fs_handle_count() > FS_MAX_FDS {
            s.fail();
        }
    }
}

/// "SMNE" for title 00010000/534d4e45.
fn game_name(title_id: u64) -> String {
    (title_id as u32)
        .to_be_bytes()
        .iter()
        .map(|&b| if b.is_ascii_graphic() { b as char } else { '?' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;
    use std::fs;

    #[test]
    fn request_and_vectors_outlive_their_big_endian_frame() {
        let (request, [Buf(start, size)]) = {
            let mut mem = Mem::new(Box::new(NullMmio));
            let frame = 0x8000_1401;
            let table = 0x8000_1603;
            let words = [CMD_IOCTLV, 33, u32::MAX, 77, 1, 0, table, 99];
            for (i, value) in words.into_iter().enumerate() {
                mem.write_u32(frame + 4 * i as u32, value).unwrap();
            }
            mem.write_u32(table, 0x1234).unwrap();
            mem.write_u32(table + 4, 72).unwrap();
            let header = RequestHeader::read(&mem, frame | 0x4000_0000).unwrap();
            let vectors = ioctl_vectors(&mem, header.arg[3]).unwrap();
            mem.write_u32(frame, CMD_REPLY).unwrap();
            mem.write_u32(table, 0).unwrap();
            assert!(ioctl_vectors::<1>(&mem, table).is_none());
            (header, vectors)
        };
        assert_eq!(request.cmd, CMD_IOCTLV);
        assert_eq!(request.fd, -1);
        assert_eq!(request.arg, [77, 1, 0, 0x8000_1603, 99]);
        assert_eq!((start, size), (0x1234, 72));
    }

    #[test]
    fn submission_requires_the_entire_header_in_ram() {
        let mem = Mem::new(Box::new(NullMmio));
        assert!(RequestHeader::read(&mem, 0x817f_ffe0).is_some());
        for address in [0x817f_ffe1, 0xcc00_0000, u32::MAX] {
            assert!(RequestHeader::read(&mem, address).is_none());
        }
    }

    pub(super) struct Fixture(pub(super) PathBuf);

    impl Fixture {
        pub(super) fn new() -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            use std::time::{SystemTime, UNIX_EPOCH};
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let id = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root =
                std::env::temp_dir().join(format!("hle-ios-{}-{id}-{serial}", std::process::id()));
            fs::create_dir(&root).unwrap();
            Self(root)
        }

        pub(super) fn disc(&self) -> PathBuf {
            let disc = self.0.join("disc");
            let sys = disc.join("sys");
            fs::create_dir_all(&sys).unwrap();
            let mut header = vec![0; 0x440];
            header[0x420..0x424].copy_from_slice(&0xC00u32.to_be_bytes());
            header[0x424..0x428].copy_from_slice(&0xD00u32.to_be_bytes());
            fs::write(sys.join("boot.bin"), header).unwrap();
            let mut fst = [0u8; 12];
            fst[0] = 1;
            fst[11] = 1;
            fs::write(sys.join("fst.bin"), fst).unwrap();
            for name in ["bi2.bin", "apploader.img", "main.dol"] {
                fs::write(sys.join(name), []).unwrap();
            }
            fs::write(disc.join("tmd.bin"), []).unwrap();
            disc
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn request(ios: &mut Ios, mem: &mut Mem, cmd: u32, fd: i32, args: &[u32]) -> i32 {
        let req = 0x1000;
        mem.write_u32(req, cmd).unwrap();
        mem.write_u32(req + 8, fd as u32).unwrap();
        for i in 0..5 {
            mem.write_u32(req + 12 + 4 * i as u32, args.get(i).copied().unwrap_or(0))
                .unwrap();
        }
        assert!(ios.execute(mem, req));
        assert_eq!(mem.read_u32(req).unwrap(), CMD_REPLY);
        mem.read_u32(req + 4).unwrap() as i32
    }

    fn write_test_disc_identity(disc: &Path, title: u64, group: u16) {
        let mut tmd = [0; TMD_HEADER_SIZE];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&title.to_be_bytes());
        tmd[0x198..0x19a].copy_from_slice(&group.to_be_bytes());
        fs::write(disc.join("tmd.bin"), tmd).unwrap();
    }

    #[test]
    fn imported_nand_assigns_stable_title_uids() {
        const TITLE: u64 = 0x0001_0000_5445_5354;
        const GROUP: u16 = 0x4242;
        let fixture = Fixture::new();
        let disc = fixture.disc();
        write_test_disc_identity(&disc, TITLE, GROUP);
        let nand = fixture.0.join("nand");
        fs::create_dir_all(nand.join("sys")).unwrap();
        let uid_path = nand.join("sys/uid.sys");
        let mut uid_sys = Vec::new();
        uid_sys.extend_from_slice(&0x0001_0000_5445_5355u64.to_be_bytes());
        uid_sys.extend_from_slice(&0x103du32.to_be_bytes());
        uid_sys.extend_from_slice(&0x0000_0001_0000_0002u64.to_be_bytes());
        uid_sys.extend_from_slice(&0x1000u32.to_be_bytes());
        fs::write(&uid_path, &uid_sys).unwrap();

        uid_sys.extend_from_slice(&TITLE.to_be_bytes());
        uid_sys.extend_from_slice(&0x103eu32.to_be_bytes());
        for _ in 0..2 {
            let ios = Ios::new(&disc, nand.clone(), TITLE).unwrap();
            assert_eq!(
                ios.nand_identity.map(|id| (id.uid, id.gid)),
                Some((0x103e, GROUP))
            );
            assert_eq!(fs::read(&uid_path).unwrap(), uid_sys);
        }

        let mut partial = uid_sys.clone();
        partial.push(0xa5);
        let mut exhausted = 0x0000_0001_0000_0002u64.to_be_bytes().to_vec();
        exhausted.extend_from_slice(&u32::MAX.to_be_bytes());
        for invalid in [partial, exhausted] {
            fs::write(&uid_path, &invalid).unwrap();
            let ios = Ios::new(&disc, nand.clone(), TITLE).unwrap();
            assert!(ios.nand_identity.is_none());
            assert_eq!(fs::read(&uid_path).unwrap(), invalid);
        }
    }

    #[test]
    fn imported_nand_serializes_simultaneous_title_uid_assignments() {
        const FIRST: u64 = 0x0001_0000_5445_5354;
        const SECOND: u64 = 0x0001_0000_5445_5355;
        const SYSTEM_MENU: u64 = 0x0000_0001_0000_0002;
        let fixture = Fixture::new();
        let other = Fixture::new();
        let first_disc = fixture.disc();
        let second_disc = other.disc();
        write_test_disc_identity(&first_disc, FIRST, 1);
        write_test_disc_identity(&second_disc, SECOND, 2);
        let nand = fixture.0.join("nand");
        fs::create_dir_all(nand.join("sys")).unwrap();
        let uid_path = nand.join("sys/uid.sys");
        fs::write(&uid_path, []).unwrap();

        let barrier = std::sync::Barrier::new(2);
        let mount = |disc: &Path, title, group| {
            barrier.wait();
            let identity = Ios::new(disc, nand.clone(), title)
                .unwrap()
                .nand_identity
                .unwrap();
            assert_eq!(identity.gid, group);
            identity.uid
        };
        let (first_uid, second_uid) = std::thread::scope(|scope| {
            let first = scope.spawn(|| mount(&first_disc, FIRST, 1));
            let second = scope.spawn(|| mount(&second_disc, SECOND, 2));
            (first.join().unwrap(), second.join().unwrap())
        });

        let mut assigned = [first_uid, second_uid];
        assigned.sort();
        assert_eq!(assigned, [0x1001, 0x1002]);
        let saved = fs::read(&uid_path).unwrap();
        assert_eq!(saved.len(), 36);
        assert_eq!(saved[..8], SYSTEM_MENU.to_be_bytes());
        assert_eq!(saved[8..12], 0x1000u32.to_be_bytes());
        for (disc, title, uid) in [
            (first_disc, FIRST, first_uid),
            (second_disc, SECOND, second_uid),
        ] {
            let ios = Ios::new(&disc, nand.clone(), title).unwrap();
            assert_eq!(ios.nand_identity.map(|id| id.uid), Some(uid));
            assert_eq!(fs::read(&uid_path).unwrap(), saved);
        }
    }

    #[test]
    fn legacy_high_descriptors_survive_restore_without_being_reallocated() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        // The old allocator could append beyond the PPC limit.
        ios.fds.resize_with(24, || Some(Handle::Fs));
        ios.fds.push(Some(Handle::Di));
        let mut saved = Snap::saver();
        ios.snap(&mut saved);
        let saved = saved.into_bytes();
        assert_eq!(&saved[..4], b"IOS ");

        let mut restored = Ios::new(&disc, nand, 0).unwrap();
        let mut state = Snap::loader(saved);
        restored.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        mem.write_u32(0x2100, 0x8800_0000).unwrap();
        let open = |ios: &mut Ios, mem: &mut Mem| request(ios, mem, CMD_OPEN, 0, &[0x2000, 0]);
        assert_eq!(open(&mut restored, &mut mem), -5);
        let cover = [0x88, 0x2100, 0x20, 0x3000, 4];
        assert_eq!(
            request(&mut restored, &mut mem, CMD_IOCTL, 24, &cover),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x3000), Ok(2));
        assert_eq!(request(&mut restored, &mut mem, CMD_CLOSE, 24, &[]), 0);
        assert_eq!(open(&mut restored, &mut mem), -5);
        assert_eq!(request(&mut restored, &mut mem, CMD_CLOSE, 6, &[]), 0);
        put(&mut mem, Buf(0x2200, 8), b"/dev/fs\0");
        assert_eq!(
            request(&mut restored, &mut mem, CMD_OPEN, 0, &[0x2200, 0]),
            FS_ENFILE
        );
        let stats = [2, 0, 0, 0x3000, 28];
        assert_eq!(request(&mut restored, &mut mem, CMD_IOCTL, 23, &stats), 0);
        assert_eq!(open(&mut restored, &mut mem), 6);
    }

    #[test]
    fn stm_release_recovers_legacy_hooks_and_preserves_pending_reply_order() {
        const ARM: u32 = 0x3000;
        const RELEASE: u32 = 0x3040;
        const EVENT: u32 = 0x3100;
        const TITLE: u64 = 0x0001_0000_5445_5354;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        let eventhook = ios.open("/dev/stm/eventhook", 0) as u32;
        let immediate = ios.open("/dev/stm/immediate", 0) as u32;
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, eventhook as i32, &[0xffff]),
            IPC_UNKNOWN
        );
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                eventhook as i32,
                &[0x1000, 0, 0, 0xc000_1004, 4],
            ),
            IPC_EINVAL
        );
        let packet = [CMD_IOCTL, 0, eventhook, 0x1000, 0x3400, 32, EVENT, 32];
        for (i, word) in packet.into_iter().enumerate() {
            wr32(&mut mem, ARM + 4 * i as u32, word);
        }
        wr32(&mut mem, EVENT, 0x5a5a_5a5a);
        // Before IOS4, the pending hook was represented only in the held list.
        ios.held.push(("stm/eventhook#0 cmd 6".into(), ARM));
        ios.drive.last_length = 32;
        let mut old = Snap::saver();
        ios.snap(&mut old);
        let old = old.into_bytes();
        assert_eq!(&old[..4], b"IOS3");

        let mut read = Snap::loader(old);
        ios.snap(&mut read);
        read.finish().unwrap();
        let packet = [CMD_IOCTL, 0, immediate, 0x3002, 0x3400, 32, 0x3420, 32];
        for (i, word) in packet.into_iter().enumerate() {
            wr32(&mut mem, RELEASE + 4 * i as u32, word);
        }
        assert!(!ios.execute(&mut mem, RELEASE));
        let mut pending = Snap::saver();
        ios.snap(&mut pending);
        let pending = pending.into_bytes();
        assert_eq!(&pending[..4], b"IOS4");
        let mut resumed = Ios::new(&disc, fixture.0.join("resume"), TITLE).unwrap();
        let mut read = Snap::loader(pending);
        resumed.snap(&mut read);
        read.finish().unwrap();

        assert_eq!(rd32(&mut mem, EVENT), 0x5a5a_5a5a);
        assert_eq!(resumed.poll(&mut mem, 0), [ARM, RELEASE]);
        assert!(resumed.poll(&mut mem, 0).is_empty());
        assert!(resumed.held.is_empty());
        assert_eq!(rd32(&mut mem, EVENT), 0);
        for address in [ARM, RELEASE] {
            assert_eq!(rd32(&mut mem, address), CMD_REPLY);
            assert_eq!(rd32(&mut mem, address + 4), 0);
        }
        assert_eq!(resumed.drive.last_length, 32);
    }

    #[test]
    fn guest_paths_keep_the_limit_and_stop_at_unmapped_memory() {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 9), b"/\xffok\0tail");
        assert_eq!(cstr(&mut mem, 0xc000_2000, 9), "/\u{fffd}ok");
        assert_eq!(cstr(&mut mem, 0x2000, 2), "/\u{fffd}");
        assert_eq!(cstr(&mut mem, 0x2000, 0), "");

        mem.ram_mut(0x817f_fffe, 2).unwrap().copy_from_slice(b"ab");
        assert_eq!(cstr(&mut mem, 0x817f_fffe, 4), "ab");
        assert_eq!(cstr(&mut mem, 0x8180_0000, 4), "");
    }

    #[test]
    fn nand_open_requires_the_terminator_in_guest_ram() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        fs::write(nand.join("a".repeat(62)), b"valid").unwrap();
        fs::write(nand.join("a".repeat(63)), b"too long").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut name = [b'a'; 65];
        name[0] = b'/';
        name[64] = 0;
        mem.ram_mut(0x2000, 65).unwrap().copy_from_slice(&name);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_OPEN, 0, &[0xc000_2000, 1]),
            FS_EINVAL
        );

        // The last valid path may end exactly at the RAM bank boundary.
        name[63] = 0;
        const EDGE: u32 = 0x817f_ffc0;
        mem.ram_mut(EDGE, 64).unwrap().copy_from_slice(&name[..64]);
        assert_eq!(request(&mut ios, &mut mem, CMD_OPEN, 0, &[EDGE, 1]), 0);
        assert_eq!(request(&mut ios, &mut mem, CMD_READ, 0, &[0x3000, 5]), 5);
        assert_eq!(mem.ram(0x3000, 5).unwrap(), b"valid");
    }

    #[test]
    fn usb_v0_control_and_interrupt_validate_vector_records() {
        const TABLE: u32 = 0x3000;
        const SETUP: u32 = 0x4000;
        const PACKET: u32 = 0x4100;
        const EVENT: u32 = 0x4200;
        const REQ: u32 = 0x1000;
        let fixture = Fixture::new();
        let mut ios = Ios::new(&fixture.disc(), fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        let path = b"/dev/usb/oh1/57e/305\0";
        put(&mut mem, Buf(0x2000, path.len() as u32), path);
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        assert_eq!(fd, 0);

        let set_vectors = |mem: &mut Mem, vectors: &[(u32, u32)]| {
            for (i, &(address, len)) in vectors.iter().enumerate() {
                mem.write_u32(TABLE + i as u32 * 8, address).unwrap();
                mem.write_u32(TABLE + i as u32 * 8 + 4, len).unwrap();
            }
        };
        mem.write_u8(SETUP, 0x20).unwrap();
        mem.write_u8(SETUP + 6, 3).unwrap();
        mem.ram_mut(PACKET, 3)
            .unwrap()
            .copy_from_slice(&[3, 0x0c, 0]);
        set_vectors(
            &mut mem,
            &[
                (SETUP, 1),
                (SETUP + 1, 1),
                (SETUP + 2, 2),
                (SETUP + 4, 2),
                (SETUP + 6, 2),
                (SETUP + 8, 1),
                (PACKET, 3),
            ],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0, 5, 1, TABLE]),
            IPC_EINVAL
        );
        assert!(!ios.bt.has_event());
        mem.write_u32(TABLE + 4, 0).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0, 6, 1, TABLE]),
            IPC_EINVAL
        );
        assert!(!ios.bt.has_event());
        mem.write_u32(TABLE + 4, 1).unwrap();

        mem.write_u8(SETUP + 6, 0).unwrap();
        mem.write_u32(TABLE + 48, 0).unwrap();
        mem.write_u32(TABLE + 52, 0).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0, 6, 1, TABLE]),
            0
        );
        assert!(!ios.bt.has_event());
        mem.write_u8(SETUP + 6, 3).unwrap();
        mem.write_u32(TABLE + 48, PACKET).unwrap();
        mem.write_u32(TABLE + 52, 3).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0, 6, 1, TABLE]),
            3
        );

        mem.write_u8(SETUP, 0x81).unwrap();
        mem.write_u16(SETUP + 2, 8).unwrap();
        mem.ram_mut(EVENT, 8).unwrap().fill(0xa5);
        set_vectors(&mut mem, &[(SETUP, 1), (SETUP + 2, 2), (EVENT, 8)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[2, 2, 0, TABLE]),
            IPC_EINVAL
        );
        assert!(ios.bt.has_event());
        for (i, word) in [CMD_IOCTLV, 0, fd as u32, 2, 2, 1, TABLE, 0]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(REQ + i as u32 * 4, word).unwrap();
        }
        assert!(!ios.execute(&mut mem, REQ));
        assert_eq!(ios.poll(&mut mem, 0), [REQ]);
        assert_eq!(mem.read_u32(REQ), Ok(CMD_REPLY));
        assert_eq!(mem.read_u32(REQ + 4), Ok(6));
        assert_eq!(
            mem.ram(EVENT, 8).unwrap(),
            &[0x0e, 4, 1, 3, 0x0c, 0, 0xa5, 0xa5]
        );

        mem.write_u8(SETUP, 0x02).unwrap();
        mem.write_u16(SETUP + 2, 0).unwrap();
        set_vectors(&mut mem, &[(SETUP, 1), (SETUP + 2, 2), (0, 0)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[1, 2, 1, TABLE]),
            0
        );
        mem.write_u32(TABLE + 12, 0).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[1, 2, 1, TABLE]),
            IPC_EINVAL
        );

        mem.write_u32(SETUP + 4, 4).unwrap();
        mem.ram_mut(PACKET, 4).unwrap().fill(0);
        set_vectors(&mut mem, &[(SETUP, 1), (SETUP + 4, 4), (PACKET, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x0a, 2, 1, TABLE]),
            4
        );
        mem.write_u32(SETUP + 4, 5).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x0a, 2, 1, TABLE]),
            IPC_EINVAL
        );
    }

    #[test]
    fn es_device_id_and_consumption_validate_vector_records() {
        const TABLE: u32 = 0x3000;
        const ID_OR_COUNT: u32 = 0x4000;
        const TICKET_ID: u32 = 0x4010;
        const LIMITS: u32 = 0x4020;
        const SENTINEL: u32 = 0xa5a5_a5a5;
        let fixture = Fixture::new();
        let mut ios = Ios::new(&fixture.disc(), fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        assert_eq!(fd, 0);

        mem.write_u32(TABLE, ID_OR_COUNT).unwrap();
        mem.write_u32(TABLE + 4, 4).unwrap();
        mem.write_u32(ID_OR_COUNT, SENTINEL).unwrap();
        mem.write_u32(ID_OR_COUNT + 4, SENTINEL).unwrap();
        let device_id = [0x07, 0, 1, TABLE];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &device_id), 0);
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(0x0403_ac68));
        assert_eq!(mem.read_u32(ID_OR_COUNT + 4), Ok(SENTINEL));

        mem.write_u32(ID_OR_COUNT, SENTINEL).unwrap();
        mem.write_u32(TABLE + 4, 3).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &device_id),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(SENTINEL));
        mem.write_u32(TABLE + 4, 4).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x07, 0, 2, TABLE]),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(SENTINEL));

        for (index, word) in [TICKET_ID, 8, LIMITS, 8, ID_OR_COUNT, 4]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(TABLE + index as u32 * 4, word).unwrap();
        }
        mem.write_u32(TICKET_ID, 1).unwrap();
        mem.write_u32(TICKET_ID + 4, 8).unwrap();
        mem.write_u32(LIMITS, SENTINEL).unwrap();
        mem.write_u32(LIMITS + 4, SENTINEL).unwrap();
        let consumption = [0x16, 1, 2, TABLE];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &consumption), 0);
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(0));
        assert_eq!(mem.read_u32(LIMITS), Ok(SENTINEL));
        assert_eq!(mem.read_u32(LIMITS + 4), Ok(SENTINEL));

        mem.write_u32(ID_OR_COUNT, SENTINEL).unwrap();
        mem.write_u32(TABLE + 20, 2).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &consumption),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(SENTINEL));
        mem.write_u32(TABLE + 20, 4).unwrap();
        mem.write_u32(TABLE + 4, 4).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &consumption),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(ID_OR_COUNT), Ok(SENTINEL));
    }

    #[test]
    fn es_disc_ticket_view_reads_metadata_and_preserves_legacy_disc_support() {
        const TITLE: u64 = 0x0001_0000_5445_5354;
        const VECTORS: u32 = 0x3000;
        const TICKET: u32 = 0x4000;
        const VIEW: u32 = 0x5000;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut ticket = [0x5c; 0x2a4];
        ticket[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        ticket[0x1bc] = 0;
        ticket[0x1d0..].fill(0x3a);
        ticket[0x1dc..0x1e4].copy_from_slice(&TITLE.to_be_bytes());
        let mut legacy = Ios::new(&disc, fixture.0.join("legacy-nand"), TITLE).unwrap();
        fs::write(disc.join("ticket.bin"), ticket).unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let args = [0x1b, 1, 1, VECTORS];
        mem.write_u32(VECTORS + 8, VIEW).unwrap();
        mem.write_u32(VECTORS + 12, 0xd8).unwrap();
        mem.ram_mut(VIEW, 0xdc).unwrap().fill(0x7e);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args), 0);
        assert_eq!(mem.ram(VIEW, 4).unwrap(), &[0; 4]);
        assert_eq!(mem.ram(VIEW + 4, 0xd4).unwrap(), &ticket[0x1d0..]);
        assert_eq!(mem.read_u64(VIEW + 0x10), Ok(TITLE));
        assert_eq!(mem.ram(VIEW + 0xd8, 4).unwrap(), &[0x7e; 4]);

        // A caller can request the view of a different, explicitly supplied ticket.
        let other = TITLE + 1;
        ticket[0x1dc..0x1e4].copy_from_slice(&other.to_be_bytes());
        put(&mut mem, Buf(TICKET, ticket.len() as u32), &ticket);
        mem.write_u32(VECTORS, TICKET).unwrap();
        mem.write_u32(VECTORS + 4, ticket.len() as u32).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args), 0);
        assert_eq!(mem.read_u64(VIEW + 0x10), Ok(other));

        mem.ram_mut(VIEW, 0xdc).unwrap().fill(0x7e);
        mem.write_u32(VECTORS + 12, 0xd7).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            ES_EINVAL
        );
        mem.write_u32(VECTORS + 12, 0xd8).unwrap();
        mem.write_u8(TICKET + 0x1bc, 1).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            ES_EINVAL
        );
        assert_eq!(mem.ram(VIEW, 0xdc).unwrap(), &[0x7e; 0xdc]);

        let fd = request(&mut legacy, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.write_u32(VECTORS + 4, 0).unwrap();
        assert_eq!(request(&mut legacy, &mut mem, CMD_IOCTLV, fd, &args), 0);
        assert_eq!(mem.ram(VIEW, 0x10).unwrap(), &[0; 0x10]);
        assert_eq!(mem.read_u64(VIEW + 0x10), Ok(TITLE));
        assert_eq!(mem.ram(VIEW + 0x18, 0xc0).unwrap(), &[0; 0xc0]);

        fs::write(disc.join("ticket.bin"), ticket).unwrap();
        let mut mismatched = Ios::new(&disc, fixture.0.join("mismatched-nand"), TITLE).unwrap();
        let fd = request(&mut mismatched, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.ram_mut(VIEW, 0xdc).unwrap().fill(0x7e);
        assert_eq!(
            request(&mut mismatched, &mut mem, CMD_IOCTLV, fd, &args),
            ES_EINVAL
        );
        assert_eq!(mem.ram(VIEW, 0xdc).unwrap(), &[0x7e; 0xdc]);
    }

    #[test]
    fn es_disc_tmd_view_reads_partition_and_guest_metadata_without_copying_hashes() {
        const TITLE: u64 = 0x0001_0000_5445_5354;
        const TMD: u32 = 0x3000;
        const VECTORS: u32 = 0x4000;
        const IN_SIZE: u32 = 0x5000;
        const OUT: u32 = 0x6000;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut tmd = vec![0xe1; 0x1e4 + 2 * 0x24];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x180..0x1d8].fill(0x11);
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        tmd[0x1dc..0x1e0].copy_from_slice(&[0x12, 0x34, 0, 2]);
        tmd[0x1e4..0x1f4].fill(0x22);
        tmd[0x208..0x218].fill(0x33);
        fs::write(disc.join("tmd.bin"), &tmd).unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let table = |mem: &mut Mem, vectors: &[(u32, u32)]| {
            for (i, &(address, len)) in vectors.iter().enumerate() {
                mem.write_u32(VECTORS + 8 * i as u32, address).unwrap();
                mem.write_u32(VECTORS + 8 * i as u32 + 4, len).unwrap();
            }
        };

        let size_args = [0x19, 1, 1, VECTORS];
        mem.write_u32(0, 0x7e7e_7e7e).unwrap();
        table(&mut mem, &[(0, 0), (0, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &size_args),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(0), Ok(0x7e7e_7e7e));
        table(&mut mem, &[(0, 0), (OUT, 4)]);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &size_args), 0);
        assert_eq!(mem.read_u32(OUT), Ok(0x7c));
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTLV,
                fd,
                &[0x19, u32::MAX, 1, VECTORS]
            ),
            ES_EINVAL
        );

        let view_args = [0x1a, 2, 1, VECTORS];
        mem.write_u32(IN_SIZE, 0x80).unwrap();
        table(&mut mem, &[(0, 0), (IN_SIZE, 4), (OUT, 0x80)]);
        mem.ram_mut(OUT, 0x84).unwrap().fill(0x7e);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &view_args), 0);
        assert_eq!(mem.ram(OUT, 0xc).unwrap(), &[0x11; 0xc]);
        assert_eq!(mem.read_u64(OUT + 0xc), Ok(TITLE));
        assert_eq!(mem.ram(OUT + 0x14, 0x44).unwrap(), &[0x11; 0x44]);
        assert_eq!(mem.ram(OUT + 0x58, 4).unwrap(), &[0x12, 0x34, 0, 2]);
        assert_eq!(mem.ram(OUT + 0x5c, 16).unwrap(), &[0x22; 16]);
        assert_eq!(mem.ram(OUT + 0x6c, 16).unwrap(), &[0x33; 16]);
        assert_eq!(mem.ram(OUT + 0x7c, 8).unwrap(), &[0x7e; 8]);

        table(&mut mem, &[(OUT, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x39, 0, 1, VECTORS]),
            0
        );
        assert_eq!(mem.read_u32(OUT), Ok(tmd.len() as u32));
        let capacity = tmd.len() as u32 + 4;
        mem.write_u32(IN_SIZE, capacity).unwrap();
        table(&mut mem, &[(IN_SIZE, 4), (OUT, capacity)]);
        mem.ram_mut(OUT, capacity as usize).unwrap().fill(0x7e);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x3a, 1, 1, VECTORS]),
            0
        );
        assert_eq!(mem.ram(OUT, tmd.len()).unwrap(), tmd);
        assert_eq!(mem.ram(OUT + tmd.len() as u32, 4).unwrap(), &[0x7e; 4]);

        tmd[0x208] = 0x4a;
        put(&mut mem, Buf(TMD, tmd.len() as u32), &tmd);
        mem.write_u32(IN_SIZE, 0x80).unwrap();
        table(
            &mut mem,
            &[(TMD, tmd.len() as u32), (IN_SIZE, 4), (OUT, 0x80)],
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &view_args), 0);
        assert_eq!(mem.read_u8(OUT + 0x6c), Ok(0x4a));

        mem.ram_mut(OUT, 0x84).unwrap().fill(0x7e);
        mem.write_u32(IN_SIZE, 0x7b).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &view_args),
            ES_EINVAL
        );
        table(
            &mut mem,
            &[(TMD, tmd.len() as u32), (IN_SIZE, 4), (OUT, 0x7b)],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &view_args),
            ES_EINVAL
        );
        mem.write_u32(IN_SIZE, 0x80).unwrap();
        table(
            &mut mem,
            &[(TMD, tmd.len() as u32 - 1), (IN_SIZE, 4), (OUT, 0x80)],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &view_args),
            ES_EINVAL
        );
        assert_eq!(mem.ram(OUT, 0x84).unwrap(), &[0x7e; 0x84]);
        table(&mut mem, &[(0, 0), (0xc000_1004, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &size_args),
            ES_EINVAL
        );
        assert_eq!(mem.read_u32(0x1008), Ok(CMD_IOCTLV));
    }

    #[test]
    fn es_reads_installed_title_tmd_and_view_from_nand() {
        const TITLE: u64 = 0x0001_0001_5445_5354;
        const TITLE_ID: u32 = 0x2100;
        const SIZE: u32 = 0x2200;
        const TABLE: u32 = 0x2300;
        const OUT: u32 = 0x2400;
        const RAW_SIZE: u32 = 0x1e4 + 0x24;
        const VIEW_SIZE: u32 = 0x5c + 0x10;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let installed = nand.join("title/00010001/54455354/content");
        fs::create_dir_all(&installed).unwrap();
        let path = installed.join("title.tmd");
        let mut tmd = [0xa7; RAW_SIZE as usize];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        tmd[0x1dc..0x1e0].copy_from_slice(&[0, 2, 0, 1]);
        tmd[0x1e4..0x1f4].copy_from_slice(&[0x38; 0x10]);
        let mut ios = Ios::new(&disc, nand, TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        put(&mut mem, Buf(TITLE_ID, 8), &TITLE.to_be_bytes());
        let query = |ios: &mut Ios, mem: &mut Mem, cmd, size, out_len| {
            mem.write_u32(TABLE, TITLE_ID).unwrap();
            mem.write_u32(TABLE + 4, 8).unwrap();
            let inputs = if let Some(size) = size {
                mem.write_u32(SIZE, size).unwrap();
                mem.write_u32(TABLE + 8, SIZE).unwrap();
                mem.write_u32(TABLE + 12, 4).unwrap();
                2
            } else {
                1
            };
            mem.write_u32(TABLE + 8 * inputs, OUT).unwrap();
            mem.write_u32(TABLE + 8 * inputs + 4, out_len).unwrap();
            request(ios, mem, CMD_IOCTLV, fd, &[cmd, inputs, 1, TABLE])
        };

        fs::write(&path, tmd).unwrap();
        assert_eq!(query(&mut ios, &mut mem, 0x34, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(RAW_SIZE));
        assert_eq!(query(&mut ios, &mut mem, 0x35, Some(RAW_SIZE), RAW_SIZE), 0);
        assert_eq!(mem.ram(OUT, RAW_SIZE as usize).unwrap(), &tmd);
        assert_eq!(query(&mut ios, &mut mem, 0x14, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(VIEW_SIZE));
        mem.ram_mut(OUT, RAW_SIZE as usize).unwrap().fill(0x7e);
        assert_eq!(
            query(&mut ios, &mut mem, 0x15, Some(VIEW_SIZE + 4), VIEW_SIZE + 4),
            0
        );
        assert_eq!(mem.ram(OUT, 0x58).unwrap(), &tmd[0x180..0x1d8]);
        assert_eq!(mem.ram(OUT + 0x58, 4).unwrap(), &[0, 2, 0, 1]);
        assert_eq!(mem.ram(OUT + 0x5c, 0x10).unwrap(), &[0x38; 0x10]);
        assert_eq!(mem.read_u32(OUT + VIEW_SIZE), Ok(0x7e7e_7e7e));

        mem.ram_mut(OUT, RAW_SIZE as usize).unwrap().fill(0x7e);
        for (cmd, size, out_len) in [
            (0x34, None, 8),
            (0x35, Some(RAW_SIZE), RAW_SIZE - 1),
            (0x35, Some(RAW_SIZE - 1), RAW_SIZE - 1),
            (0x15, Some(VIEW_SIZE - 1), VIEW_SIZE - 1),
        ] {
            assert_eq!(query(&mut ios, &mut mem, cmd, size, out_len), ES_EINVAL);
        }
        for invalid in [
            &tmd[..RAW_SIZE as usize - 1],
            &[&tmd[..0x18c], &(TITLE + 1).to_be_bytes(), &tmd[0x194..]].concat(),
        ] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(query(&mut ios, &mut mem, 0x34, None, 4), FS_ENOENT);
        }
        fs::remove_file(&path).unwrap();
        assert_eq!(query(&mut ios, &mut mem, 0x14, None, 4), FS_ENOENT);
        assert_eq!(
            mem.ram(OUT, RAW_SIZE as usize).unwrap(),
            &[0x7e; RAW_SIZE as usize]
        );
    }

    #[test]
    fn es_enumerates_only_installed_local_and_shared_contents_in_tmd_order() {
        const TITLE: u64 = 0x0001_0001_5445_5355;
        const TITLE_ID: u32 = 0x2100;
        const LIMIT: u32 = 0x2200;
        const TABLE: u32 = 0x2300;
        const OUT: u32 = 0x2400;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let local = nand.join("title/00010001/54455355/content");
        let shared = nand.join("shared1");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&shared).unwrap();
        let mut tmd = [0; TMD_HEADER_SIZE + 4 * TMD_CONTENT_SIZE];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        tmd[0x1de..0x1e0].copy_from_slice(&4u16.to_be_bytes());
        for (record, (id, kind, hash)) in tmd[TMD_HEADER_SIZE..]
            .as_chunks_mut::<TMD_CONTENT_SIZE>()
            .0
            .iter_mut()
            .zip([
                (17u32, 1u16, 0),
                (5, 0x8001, 0x55),
                (99, 1, 0),
                (31, 0x8001, 0x31),
            ])
        {
            record[..4].copy_from_slice(&id.to_be_bytes());
            record[6..8].copy_from_slice(&kind.to_be_bytes());
            record[16..].fill(hash);
        }
        fs::write(local.join("title.tmd"), tmd).unwrap();
        fs::write(local.join("00000011.app"), b"local").unwrap();
        fs::write(
            local.join("0000001f.app"),
            b"shared record must use the map",
        )
        .unwrap();
        fs::write(shared.join("0000002a.app"), b"shared").unwrap();
        let mut map = Vec::new();
        map.extend_from_slice(b"0000002a");
        map.extend_from_slice(&[0x55; 20]);
        map.extend_from_slice(b"0000002b");
        map.extend_from_slice(&[0x31; 20]);
        map.extend_from_slice(b"0000002c");
        fs::write(shared.join("content.map"), map).unwrap();

        let mut ios = Ios::new(&disc, nand, TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        put(&mut mem, Buf(TITLE_ID, 8), &TITLE.to_be_bytes());
        let query = |ios: &mut Ios, mem: &mut Mem, limit, out_len| {
            let (cmd, inputs) = if let Some(count) = limit {
                mem.write_u32(LIMIT, count).unwrap();
                mem.write_u32(TABLE + 8, LIMIT).unwrap();
                mem.write_u32(TABLE + 12, 4).unwrap();
                (0x11, 2)
            } else {
                (0x10, 1)
            };
            mem.write_u32(TABLE, TITLE_ID).unwrap();
            mem.write_u32(TABLE + 4, 8).unwrap();
            mem.write_u32(TABLE + inputs * 8, OUT).unwrap();
            mem.write_u32(TABLE + inputs * 8 + 4, out_len).unwrap();
            request(ios, mem, CMD_IOCTLV, fd, &[cmd, inputs, 1, TABLE])
        };
        assert_eq!(query(&mut ios, &mut mem, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(2));
        mem.ram_mut(OUT, 12).unwrap().fill(0x7e);
        assert_eq!(query(&mut ios, &mut mem, Some(3), 12), 0);
        assert_eq!(mem.read_u32(OUT), Ok(17));
        assert_eq!(mem.read_u32(OUT + 4), Ok(5));
        assert_eq!(mem.read_u32(OUT + 8), Ok(0x7e7e_7e7e));

        mem.ram_mut(OUT, 12).unwrap().fill(0x7e);
        assert_eq!(query(&mut ios, &mut mem, Some(1), 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(17));
        assert_eq!(mem.read_u32(OUT + 4), Ok(0x7e7e_7e7e));
        assert_eq!(query(&mut ios, &mut mem, Some(0), 0), 0);
        assert_eq!(query(&mut ios, &mut mem, Some(2), 4), ES_EINVAL);
        assert_eq!(query(&mut ios, &mut mem, Some(u32::MAX), 4), ES_EINVAL);
        assert_eq!(query(&mut ios, &mut mem, None, 8), ES_EINVAL);
        fs::remove_file(local.join("title.tmd")).unwrap();
        assert_eq!(query(&mut ios, &mut mem, Some(3), 12), FS_ENOENT);
        assert_eq!(mem.read_u32(OUT), Ok(17));
        assert_eq!(mem.ram(OUT + 4, 8).unwrap(), &[0x7e; 8]);

        fs::create_dir(shared.join("0000002d.app")).unwrap();
        mem.write_u32(TABLE, OUT).unwrap();
        mem.write_u32(TABLE + 4, 4).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[0x36, 0, 1, TABLE]),
            0
        );
        assert_eq!(mem.read_u32(OUT), Ok(1));

        let shared_hashes = |ios: &mut Ios, mem: &mut Mem, limit, out_len| {
            mem.write_u32(LIMIT, limit).unwrap();
            mem.write_u32(TABLE, LIMIT).unwrap();
            mem.write_u32(TABLE + 4, 4).unwrap();
            mem.write_u32(TABLE + 8, OUT).unwrap();
            mem.write_u32(TABLE + 12, out_len).unwrap();
            request(ios, mem, CMD_IOCTLV, fd, &[0x37, 1, 1, TABLE])
        };
        mem.ram_mut(OUT, 60).unwrap().fill(0x7e);
        assert_eq!(shared_hashes(&mut ios, &mut mem, 3, 60), 0);
        assert_eq!(mem.ram(OUT, 20).unwrap(), &[0x55; 20]);
        assert_eq!(mem.ram(OUT + 20, 20).unwrap(), &[0x31; 20]);
        assert_eq!(mem.ram(OUT + 40, 20).unwrap(), &[0x7e; 20]);
        assert_eq!(shared_hashes(&mut ios, &mut mem, 3, 40), ES_EINVAL);
        assert_eq!(mem.ram(OUT + 40, 20).unwrap(), &[0x7e; 20]);
    }

    #[test]
    fn es_discovers_installed_and_ticketed_titles_from_separate_nand_trees() {
        const LIMIT: u32 = 0x2100;
        const TABLE: u32 = 0x2200;
        const OUT: u32 = 0x2300;
        const ACTIVE: u64 = 0x0001_0000_5445_5354;
        const SYSTEM: u64 = 0x0000_0001_0000_0002;
        const CHANNEL: u64 = 0x0001_0001_484f_4d45;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), ACTIVE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let query = |ios: &mut Ios, mem: &mut Mem, command, limit, len| {
            let inputs = if let Some(limit) = limit {
                mem.write_u32(LIMIT, limit).unwrap();
                mem.write_u32(TABLE, LIMIT).unwrap();
                mem.write_u32(TABLE + 4, 4).unwrap();
                1
            } else {
                0
            };
            mem.write_u32(TABLE + 8 * inputs, OUT).unwrap();
            mem.write_u32(TABLE + 8 * inputs + 4, len).unwrap();
            request(ios, mem, CMD_IOCTLV, fd, &[command, inputs, 1, TABLE])
        };

        assert_eq!(query(&mut ios, &mut mem, 0x0c, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(0));
        mem.ram_mut(OUT, 24).unwrap().fill(0x7e);
        assert_eq!(query(&mut ios, &mut mem, 0x0d, Some(1), 8), 0);
        assert_eq!(mem.ram(OUT, 24).unwrap(), &[0x7e; 24]);
        assert!(!nand.join("ticket").exists());

        fs::create_dir_all(nand.join("title/00010001/484f4d45")).unwrap();
        fs::create_dir_all(nand.join("title/00000001/00000002")).unwrap();
        fs::create_dir_all(nand.join("title/00010001/nothex0z")).unwrap();
        fs::write(nand.join("title/00010001/00000007"), []).unwrap();
        fs::create_dir_all(nand.join("ticket/00010001/00000004.tik")).unwrap();
        fs::create_dir_all(nand.join("ticket/00000001")).unwrap();
        fs::write(nand.join("ticket/00010001/484f4d45.tv1"), []).unwrap();
        fs::write(nand.join("ticket/00000001/00000007.tik"), []).unwrap();
        fs::write(nand.join("ticket/00000001/00000002.bin"), []).unwrap();

        assert_eq!(query(&mut ios, &mut mem, 0x0e, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(3));
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(3), 24), 0);
        let titles: Vec<_> = [SYSTEM, ACTIVE, CHANNEL]
            .into_iter()
            .flat_map(u64::to_be_bytes)
            .collect();
        assert_eq!(mem.ram(OUT, 24).unwrap(), titles);

        assert_eq!(query(&mut ios, &mut mem, 0x0c, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(2));
        mem.ram_mut(OUT, 24).unwrap().fill(0x7e);
        assert_eq!(query(&mut ios, &mut mem, 0x0d, Some(3), 24), 0);
        assert_eq!(
            mem.ram(OUT, 8).unwrap(),
            &0x0000_0001_0000_0007u64.to_be_bytes()
        );
        assert_eq!(mem.ram(OUT + 8, 8).unwrap(), &CHANNEL.to_be_bytes());
        assert_eq!(mem.ram(OUT + 16, 8).unwrap(), &[0x7e; 8]);

        mem.ram_mut(OUT, 24).unwrap().fill(0x7e);
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(1), 8), 0);
        assert_eq!(mem.ram(OUT, 8).unwrap(), &SYSTEM.to_be_bytes());
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(0), 0), 0);
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(2), 8), ES_EINVAL);
        assert_eq!(
            query(&mut ios, &mut mem, 0x0d, Some(u32::MAX), 8),
            ES_EINVAL
        );
        assert_eq!(query(&mut ios, &mut mem, 0x0e, None, 8), ES_EINVAL);
        assert_eq!(mem.ram(OUT + 8, 16).unwrap(), &[0x7e; 16]);

        {
            let mut metadata = nand_metadata::Metadata::open(&nand).unwrap();
            for path in ["title/00000001/00000003", "title/00000001/00000004"] {
                metadata
                    .create(&nand.join(path), nand_metadata::Attributes::default(), true)
                    .unwrap();
            }
        }
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(1), 8), 0);
        assert_eq!(
            mem.ram(OUT, 8).unwrap(),
            &0x0000_0001_0000_0004u64.to_be_bytes()
        );

        fs::rename(nand.join("title"), nand.join("fixture-title-tree")).unwrap();
        assert_eq!(query(&mut ios, &mut mem, 0x0e, None, 4), 0);
        assert_eq!(mem.read_u32(OUT), Ok(0));
        assert_eq!(query(&mut ios, &mut mem, 0x0f, Some(1), 8), 0);
        assert_eq!(mem.read_u32(OUT), Ok(0));
        assert!(!nand.join("title").exists());
    }

    #[test]
    fn es_active_title_contents_read_seek_close_and_restore() {
        const TITLE: u64 = 0x0001_0001_5445_5356;
        const TABLE: u32 = 0x2100;
        const ARG: u32 = 0x2200;
        const DATA: u32 = 0x2300;
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let local = nand.join("title/00010001/54455356/content");
        let shared = nand.join("shared1");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&shared).unwrap();
        let mut tmd = [0; TMD_HEADER_SIZE + 2 * TMD_CONTENT_SIZE];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        tmd[0x1de..0x1e0].copy_from_slice(&2u16.to_be_bytes());
        for (record, (id, index, kind, hash)) in tmd[TMD_HEADER_SIZE..]
            .as_chunks_mut::<TMD_CONTENT_SIZE>()
            .0
            .iter_mut()
            .zip([(0x28u32, 0u16, 1u16, 0), (0x31, 1, 0x8001, 0x71)])
        {
            record[..4].copy_from_slice(&id.to_be_bytes());
            record[4..6].copy_from_slice(&index.to_be_bytes());
            record[6..8].copy_from_slice(&kind.to_be_bytes());
            record[8..16].copy_from_slice(&6u64.to_be_bytes());
            record[16..].fill(hash);
        }
        fs::write(local.join("title.tmd"), tmd).unwrap();
        fs::write(local.join("00000028.app"), b"abcdef").unwrap();
        fs::write(shared.join("0000003a.app"), b"UVWXYZ").unwrap();
        let mut map = [0x71; SHARED_MAP_RECORD_SIZE];
        map[..8].copy_from_slice(b"0000003a");
        fs::write(shared.join("content.map"), map).unwrap();

        let mut ios = Ios::new(&disc, nand.clone(), TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        let es = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let call = |ios: &mut Ios, mem: &mut Mem, opcode, inputs: &[u32], output: Option<u32>| {
            for (i, &value) in inputs.iter().enumerate() {
                let arg = ARG + i as u32 * 4;
                let vector = TABLE + i as u32 * 8;
                mem.write_u32(arg, value).unwrap();
                mem.write_u32(vector, arg).unwrap();
                mem.write_u32(vector + 4, 4).unwrap();
            }
            if let Some(len) = output {
                let vector = TABLE + inputs.len() as u32 * 8;
                mem.write_u32(vector, DATA).unwrap();
                mem.write_u32(vector + 4, len).unwrap();
            }
            request(
                ios,
                mem,
                CMD_IOCTLV,
                es,
                &[
                    opcode,
                    inputs.len() as u32,
                    u32::from(output.is_some()),
                    TABLE,
                ],
            )
        };
        assert_eq!(call(&mut ios, &mut mem, 0x09, &[0], None), 0);
        assert_eq!(call(&mut ios, &mut mem, 0x09, &[1], None), 1);
        assert_eq!(call(&mut ios, &mut mem, 0x09, &[2], None), ES_EINVAL);
        put(&mut mem, Buf(0x2400, 8), b"/dev/fs\0");
        let fs = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2400, 0]);
        put(
            &mut mem,
            Buf(0x2500, 64),
            b"/title/00010001/54455356/content/00000028.app\0",
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[7, 0x2500, 64, 0, 0]),
            FS_EFDOPEN
        );
        assert_eq!(call(&mut ios, &mut mem, 0x0a, &[0], Some(2)), 2);
        assert_eq!(mem.ram(DATA, 2).unwrap(), b"ab");
        let writer = request(
            &mut ios,
            &mut mem,
            CMD_OPEN,
            0,
            &[0x2500, u32::from(FILE_WRITE)],
        );
        put(&mut mem, Buf(DATA, 6), b"ABCDEF");
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, writer, &[DATA, 6]),
            6
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, writer, &[]), 0);
        assert_eq!(call(&mut ios, &mut mem, 0x0a, &[0], Some(1)), 1);
        assert_eq!(mem.ram(DATA, 1).unwrap(), b"C");
        assert_eq!(call(&mut ios, &mut mem, 0x23, &[0, 2, 0], None), 2);
        assert_eq!(
            call(&mut ios, &mut mem, 0x23, &[1, (-2i32) as u32, 2], None),
            4
        );
        assert_eq!(call(&mut ios, &mut mem, 0x23, &[1, 3, 1], None), FS_EINVAL);
        put(&mut mem, Buf(0x2500, 64), b"/shared1/content.map\0");
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[7, 0x2500, 64, 0, 0]),
            0
        );

        let mut state = Snap::saver();
        ios.snap(&mut state);
        let mut restored = Ios::new(&disc, nand, TITLE).unwrap();
        let mut state = Snap::loader(state.into_bytes());
        restored.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        mem.ram_mut(DATA, 8).unwrap().fill(0x7e);
        assert_eq!(call(&mut restored, &mut mem, 0x0a, &[1], Some(8)), 2);
        assert_eq!(mem.ram(DATA, 8).unwrap(), b"YZ~~~~~~");
        assert_eq!(call(&mut restored, &mut mem, 0x0a, &[1], Some(8)), 0);
        assert_eq!(call(&mut restored, &mut mem, 0x0a, &[0], Some(4)), 4);
        assert_eq!(mem.ram(DATA, 4).unwrap(), b"CDEF");
        assert_eq!(call(&mut restored, &mut mem, 0x0b, &[0], None), 0);
        assert_eq!(
            call(&mut restored, &mut mem, 0x0a, &[0], Some(1)),
            IPC_EINVAL
        );
        assert_eq!(call(&mut restored, &mut mem, 0x09, &[1], None), FS_ENOENT);
        fs::write(shared.join("content.map"), map).unwrap();
        assert_eq!(call(&mut restored, &mut mem, 0x09, &[1], None), 0);
        assert_eq!(call(&mut restored, &mut mem, 0x0a, &[0], Some(1)), 1);
        assert_eq!(mem.ram(DATA, 1).unwrap(), b"U");
        for slot in 2..ES_MAX_OPEN_CONTENTS - 1 {
            assert_eq!(call(&mut restored, &mut mem, 0x09, &[1], None), slot as i32);
        }
        assert_eq!(call(&mut restored, &mut mem, 0x09, &[1], None), FS_ENFILE);
        assert_eq!(
            request(&mut restored, &mut mem, CMD_OPEN, 0, &[0x2400, 0]),
            FS_ENFILE
        );
        assert_eq!(request(&mut restored, &mut mem, CMD_CLOSE, fs, &[]), 0);
        assert_eq!(call(&mut restored, &mut mem, 0x09, &[1], None), 15);
        assert_eq!(
            request(&mut restored, &mut mem, CMD_OPEN, 0, &[0x2400, 0]),
            FS_ENFILE
        );
    }

    #[test]
    fn es_rejects_invalid_active_disc_metadata_without_writing_the_size() {
        const TITLE: u64 = 0x0001_0000_5445_5354;
        const TABLE: u32 = 0x2100;
        const OUT: u32 = 0x2200;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut tmd = [0; 0x1e4];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        fs::write(disc.join("tmd.bin"), &tmd[..0x194]).unwrap();
        let mut truncated = Ios::new(&disc, fixture.0.join("short-nand"), TITLE).unwrap();
        fs::write(disc.join("tmd.bin"), tmd).unwrap();
        let mut different_title =
            Ios::new(&disc, fixture.0.join("different-nand"), TITLE + 1).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/es\0");
        mem.write_u32(OUT, 0x5c5c_5c5c).unwrap();
        for ios in [&mut truncated, &mut different_title] {
            let fd = request(ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
            mem.write_u32(TABLE, OUT).unwrap();
            mem.write_u32(TABLE + 4, 4).unwrap();
            assert_eq!(
                request(ios, &mut mem, CMD_IOCTLV, fd, &[0x39, 0, 1, TABLE]),
                ES_EINVAL
            );
            mem.write_u32(TABLE, 0).unwrap();
            mem.write_u32(TABLE + 4, 0).unwrap();
            mem.write_u32(TABLE + 8, OUT).unwrap();
            mem.write_u32(TABLE + 12, 4).unwrap();
            assert_eq!(
                request(ios, &mut mem, CMD_IOCTLV, fd, &[0x19, 1, 1, TABLE]),
                ES_EINVAL
            );
        }
        assert_eq!(mem.read_u32(OUT), Ok(0x5c5c_5c5c));
    }

    #[test]
    fn disc_read_through_ipc_validates_buffers_and_publishes_only_complete_reads() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let dol = disc.join("sys/main.dol");
        fs::write(&dol, b"abcd").unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        assert!(fd >= 0);
        let input = 0x3000;
        let output = 0x4000;
        mem.write_u32(input + 4, 4).unwrap();
        mem.write_u32(input + 8, 0xC00).unwrap();
        mem.ram_mut(output, 4).unwrap().fill(0xaa);
        mem.ram_mut(0x817f_fffe, 2).unwrap().fill(0xbb);

        for cmd in [0x71, 0x8D] {
            mem.write_u32(input, cmd << 24).unwrap();
            let short_input = [cmd, input, 8, output, 4];
            let unmapped_output = [cmd, input, 0x20, 0x817f_fffe, 4];
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTL, fd, &short_input),
                DI_SECURITY_ERROR
            );
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTL, fd, &unmapped_output),
                DI_ERROR
            );
        }
        assert_eq!(mem.ram(output, 4).unwrap(), &[0xaa; 4]);
        assert_eq!(mem.ram(0x817f_fffe, 2).unwrap(), &[0xbb; 2]);

        fs::write(&dol, b"ab").unwrap();
        mem.write_u32(input, 0x7100_0000).unwrap();
        let args = [0x71, input, 0x20, output, 4];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &args), DI_ERROR);
        assert_eq!(mem.ram(output, 4).unwrap(), &[0xaa; 4]);

        fs::write(dol, b"wxyz").unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &args), DI_OK);
        assert_eq!(mem.ram(output, 4).unwrap(), b"wxyz");
        mem.ram_mut(output, 4).unwrap().fill(b'.');
        let short_decrypting_read = [0x71, input, 0x20, output, 2];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &short_decrypting_read),
            DI_SECURITY_ERROR
        );
        mem.write_u32(input, 0x8d00_0000).unwrap();
        mem.write_u32(input + 4, 0x20).unwrap();
        let short_read = [0x8D, input, 0x20, 0xc000_4000, 2];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &short_read),
            DI_READ_TIMED_OUT
        );
        assert_eq!(mem.ram(output, 4).unwrap(), b"....");
        let aliased = [0x8D, input, 0x20, 0xc000_4000, 0x20];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &aliased), DI_OK);
        assert_eq!(mem.ram(output, 4).unwrap(), b"wxyz");
    }

    #[test]
    fn disc_registers_report_drive_failures_and_survive_checkpoint_restore() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let dol = disc.join("sys/main.dol");
        fs::write(&dol, b"game").unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let read = [0x71, 0x3000, 0x20, 0x4000, 4];
        let length = [0x83, 0x3000, 0x20, 0x4100, 8];
        let immediate = [0x84, 0x3000, 0x20, 0x4100, 8];
        let error = [0xe0, 0x3000, 0x20, 0x4100, 8];
        let short_error = [0xe0, 0x3000, 0x20, 0x4100, 3];
        mem.ram_mut(0x4100, 8).unwrap().fill(0x7e);
        mem.write_u32(0x3004, 4).unwrap();
        mem.write_u32(0x3008, 0xc00).unwrap();
        let mut legacy = Snap::saver();
        ios.snap(&mut legacy);
        let legacy = legacy.into_bytes();
        assert_eq!(&legacy[..4], b"IOS ");

        fs::write(&dol, b"ga").unwrap();
        mem.ram_mut(0x4000, 4).unwrap().fill(0xcc);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_ERROR);
        assert_eq!(mem.ram(0x4000, 4).unwrap(), &[0xcc; 4]);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &length), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0xc00));
        assert_eq!(mem.ram(0x4104, 4).unwrap(), &[0x7e; 4]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &immediate),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &short_error),
            DI_BAD_ARGUMENT
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        let mut pending = Snap::saver();
        ios.snap(&mut pending);

        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &error), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0x0003_1100));
        mem.ram_mut(0x4100, 4).unwrap().fill(0x7e);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &immediate),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0x0003_1100));
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &error), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &immediate),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        let mut state = Snap::loader(pending.into_bytes());
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &error), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0x0003_1100));

        let mut state = Snap::loader(legacy);
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &length), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &immediate),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0));
        fs::write(dol, b"game").unwrap();
        mem.write_u32(0x3000, 0x8d00_0000).unwrap();
        mem.write_u32(0x3004, 0x20).unwrap();
        let unencrypted = [0x8d, 0x3000, 0x20, 0x4000, 0x20];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &unencrypted),
            DI_OK
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &length), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0x20));
    }

    #[test]
    fn disc_bca_returns_only_complete_mounted_metadata() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let raw = std::array::from_fn::<_, 64, _>(|i| i as u8 ^ 0x6a);
        let file = disc.join("bca.bin");
        fs::write(&file, raw).unwrap();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.write_u32(0x3000, 0xda00_0000).unwrap();
        let read = [0xda, 0x3000, 0x20, 0x4000, 0x48];
        mem.ram_mut(0x4000, 0x48).unwrap().fill(0x77);
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0xda, 0x3000, 0x20, 0x4000, 0x3f]
            ),
            DI_READ_TIMED_OUT
        );
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0xda, 0x3000, 0x20, 0x4004, 0x40]
            ),
            DI_BAD_ARGUMENT
        );
        assert_eq!(mem.ram(0x4000, 0x48).unwrap(), &[0x77; 0x48]);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(mem.ram(0x4000, 0x40).unwrap(), &raw);
        assert_eq!(mem.ram(0x4040, 8).unwrap(), &[0x77; 8]);
        let length = [0x83, 0x3000, 0x20, 0x4100, 4];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &length), DI_OK);
        assert_eq!(mem.read_u32(0x4100), Ok(0x40));

        fs::remove_file(&file).unwrap();
        let mut no_bca = Ios::new(&disc, nand.clone(), 0).unwrap();
        let no_bca_fd = request(&mut no_bca, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.ram_mut(0x4000, 0x48).unwrap().fill(0x77);
        assert_eq!(
            request(&mut no_bca, &mut mem, CMD_IOCTL, no_bca_fd, &read),
            DI_ERROR
        );
        assert_eq!(mem.ram(0x4000, 0x48).unwrap(), &[0x77; 0x48]);
        let error = [0xe0, 0x3000, 0x20, 0x4100, 4];
        assert_eq!(
            request(&mut no_bca, &mut mem, CMD_IOCTL, no_bca_fd, &error),
            DI_OK
        );
        assert_eq!(mem.read_u32(0x4100), Ok(0x0003_1100));
        for size in [63, 65] {
            fs::write(&file, vec![0; size]).unwrap();
            assert!(Ios::new(&disc, nand.clone(), 0)
                .err()
                .is_some_and(|error| error.contains("bca.bin")));
        }
    }

    #[test]
    fn disc_cover_commands_keep_the_mask_and_notify_reset_closes_partition() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let cover = [0x7a, 0x3000, 0x20, 0x4000, 4];
        let wait = [0x79, 0x3000, 0x20, 0, 0];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &wait), 4);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &cover), DI_OK);
        assert_eq!(mem.read_u32(0x4000), Ok(0));
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0x89, 0x3000, 0x20, 0, 0]
            ),
            DI_OK
        );
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0x86, 0x3000, 0x20, 0, 0]
            ),
            DI_OK
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &cover), DI_OK);
        assert_eq!(mem.read_u32(0x4000), Ok(2));
        let mut enabled = Snap::saver();
        ios.snap(&mut enabled);
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0x85, 0x3000, 0x20, 0, 0]
            ),
            DI_OK
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &cover), DI_OK);
        assert_eq!(mem.read_u32(0x4000), Ok(0));

        let mut state = Snap::loader(enabled.into_bytes());
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &cover), DI_OK);
        assert_eq!(mem.read_u32(0x4000), Ok(2));
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0x7e, 0x3000, 0x20, 0, 0]
            ),
            DI_OK
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &cover), DI_OK);
        assert_eq!(mem.read_u32(0x4000), Ok(0));
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[0x71, 0x3000, 0x20, 0x4000, 4]
            ),
            DI_SECURITY_ERROR
        );
    }

    #[test]
    fn disc_control_outputs_use_their_full_width_and_preserve_guard_bytes() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut header = fs::read(disc.join("sys/boot.bin")).unwrap();
        header[..0x20].fill(0x1a);
        fs::write(disc.join("sys/boot.bin"), header).unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        for command in [0x12, 0x70] {
            mem.write_u32(0x3000, command << 24).unwrap();
            mem.ram_mut(0x4000, 0x28).unwrap().fill(0x7e);
            let short = [command, 0x3000, 0x20, 0x4000, 31];
            let full = [command, 0x3000, 0x20, 0x4000, 0x28];
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTL, fd, &short),
                DI_READ_TIMED_OUT
            );
            assert_eq!(mem.ram(0x4000, 0x28).unwrap(), &[0x7e; 0x28]);
            assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &full), DI_OK);
            assert_eq!(mem.ram(0x4020, 8).unwrap(), &[0x7e; 8]);
            if command == 0x12 {
                assert_eq!(mem.read_u32(0x4000), Ok(2));
                assert_eq!(mem.read_u32(0x4004), Ok(0x2006_0526));
                assert_eq!(mem.read_u32(0x4008), Ok(0x4100_0000));
                assert_eq!(mem.ram(0x400c, 20).unwrap(), &[0; 20]);
            } else {
                assert_eq!(mem.ram(0x4000, 32).unwrap(), &[0x1a; 32]);
            }
        }
        mem.write_u32(0x3000, 0).unwrap();
        let aliased_reply = [0x88, 0x3000, 0x20, 0xc000_1000, 4];
        let short_cover = [0x88, 0x3000, 0x20, 0x4020, 3];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &short_cover),
            DI_SECURITY_ERROR
        );
        assert_eq!(mem.ram(0x4020, 8).unwrap(), &[0x7e; 8]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &aliased_reply),
            DI_BAD_ARGUMENT
        );
        assert_eq!(mem.read_u32(0x1008), Ok(CMD_IOCTL));
    }

    #[test]
    fn disc_open_partition_commits_tmd_and_es_result_together() {
        const TABLE: u32 = 0x3000;
        const TMD: u32 = 0x4000;
        const ES: u32 = 0x5000;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let tmd = [0x5c; 0x24];
        fs::write(disc.join("tmd.bin"), tmd).unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.write_u32(0x2100, 0x8b00_0000).unwrap();
        mem.write_u32(0x2104, 0x8000).unwrap();
        for (index, (address, length)) in [(0x2100, 32), (0, 0), (0, 0), (TMD, 0x28), (ES, 4)]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(TABLE + 8 * index as u32, address).unwrap();
            mem.write_u32(TABLE + 8 * index as u32 + 4, length).unwrap();
        }
        mem.ram_mut(TMD, 0x28).unwrap().fill(0x7e);
        mem.ram_mut(ES, 8).unwrap().fill(0x7e);
        for args in [[0x8b, 2, 2, TABLE], [0x8b, 3, 2, 0x817f_fff0]] {
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
                DI_BAD_ARGUMENT
            );
        }
        let args = [0x8b, 3, 2, TABLE];
        for (offset, bad, original) in [
            (4, 4, 32),
            (4, 36, 32),
            (0, 0x817f_fff8, 0x2100),
            (28, 0x23, 0x28),
            (32, 0xc000_4004, ES),
            (32, 0, ES),
            (36, 3, 4),
            (32, 0xc000_1004, ES),
        ] {
            mem.write_u32(TABLE + offset, bad).unwrap();
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
                DI_BAD_ARGUMENT
            );
            mem.write_u32(TABLE + offset, original).unwrap();
        }
        assert_eq!(mem.ram(TMD, 0x28).unwrap(), &[0x7e; 0x28]);
        assert_eq!(mem.ram(ES, 8).unwrap(), &[0x7e; 8]);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args), DI_OK);
        assert_eq!(mem.ram(TMD, tmd.len()).unwrap(), &tmd);
        assert_eq!(mem.ram(TMD + 0x24, 4).unwrap(), &[0x7e; 4]);
        assert_eq!(mem.read_u32(ES), Ok(0));
        assert_eq!(mem.ram(ES + 4, 4).unwrap(), &[0x7e; 4]);
    }

    #[test]
    fn disc_open_partition_checks_supplied_ticket_and_certificate_chain() {
        const COMMAND: u32 = 0x3000;
        const VECTORS: u32 = 0x3100;
        const TICKET: u32 = 0x4000;
        const CERT: u32 = 0x5000;
        const TMD: u32 = 0x6000;
        const ES: u32 = 0x7000;
        const TITLE: u64 = 0x0001_0000_5445_5354;
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut ticket = [0; TICKET_SIZE];
        ticket[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        ticket[0x1dc..0x1e4].copy_from_slice(&TITLE.to_be_bytes());
        let view = ticket_view(&ticket).unwrap();
        fs::write(disc.join("ticket.bin"), ticket).unwrap();
        let cert = [0x69; 32];
        fs::write(disc.join("cert.bin"), cert).unwrap();
        let mut tmd = [0; TMD_HEADER_SIZE];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        fs::write(disc.join("tmd.bin"), tmd).unwrap();
        let mut ios = Ios::new(&disc, fixture.0.join("nand"), TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let vectors = |mem: &mut Mem, desc: [(u32, u32); 5]| {
            for (i, (address, size)) in desc.into_iter().enumerate() {
                mem.write_u32(VECTORS + i as u32 * 8, address).unwrap();
                mem.write_u32(VECTORS + i as u32 * 8 + 4, size).unwrap();
            }
        };
        let close = [0x8c, COMMAND, 0x20, 0, 0];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &close), DI_OK);
        mem.write_u32(COMMAND, 0x8b00_0000).unwrap();
        mem.ram_mut(TICKET, TICKET_SIZE)
            .unwrap()
            .copy_from_slice(&ticket);
        mem.ram_mut(CERT, cert.len())
            .unwrap()
            .copy_from_slice(&cert);
        mem.ram_mut(TMD, tmd.len()).unwrap().fill(0x7e);
        mem.ram_mut(ES, 0x20).unwrap().fill(0x7e);
        vectors(
            &mut mem,
            [
                (COMMAND, 0x20),
                (TICKET, TICKET_SIZE as u32),
                (CERT, cert.len() as u32),
                (TMD, tmd.len() as u32),
                (ES, 0x20),
            ],
        );
        let open = [0x8b, 3, 2, VECTORS];
        for (offset, bad, original) in [
            (8, 0, TICKET),
            (12, TICKET_SIZE as u32 - 1, TICKET_SIZE as u32),
            (16, 0x817f_fff8, CERT),
        ] {
            mem.write_u32(VECTORS + offset, bad).unwrap();
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open),
                DI_BAD_ARGUMENT
            );
            mem.write_u32(VECTORS + offset, original).unwrap();
        }
        // The ticket signature lies outside the ticket view.
        mem.write_u8(TICKET + 0x10, 1).unwrap();
        assert_eq!(
            ticket_view(mem.ram(TICKET, TICKET_SIZE).unwrap()),
            Some(view)
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open),
            DI_SECURITY_ERROR
        );
        mem.write_u8(TICKET + 0x10, 0).unwrap();
        mem.write_u8(CERT + 1, 0xff).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open),
            DI_SECURITY_ERROR
        );
        assert!(!ios.partition_open);
        assert_eq!(mem.ram(TMD, tmd.len()).unwrap(), &[0x7e; TMD_HEADER_SIZE]);
        assert_eq!(mem.ram(ES, 0x20).unwrap(), &[0x7e; 0x20]);
        mem.write_u8(CERT + 1, cert[1]).unwrap();
        mem.write_u32(VECTORS + 16, CERT | 0xc000_0000).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open), DI_OK);
        assert!(ios.partition_open);
        assert_eq!(mem.ram(TMD, tmd.len()).unwrap(), &tmd);
        assert_eq!(mem.read_u32(ES), Ok(0));

        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &close), DI_OK);
        mem.write_u32(COMMAND, 0x9400_0000).unwrap();
        mem.ram_mut(TICKET, view.len())
            .unwrap()
            .copy_from_slice(&view);
        mem.ram_mut(ES, 0x20).unwrap().fill(0x7e);
        vectors(
            &mut mem,
            [
                (COMMAND, 0x20),
                (TICKET, view.len() as u32),
                (TMD, tmd.len() as u32),
                (CERT, cert.len() as u32),
                (ES, 0x20),
            ],
        );
        let reopen = [0x94, 4, 1, VECTORS];
        mem.write_u8(CERT + 1, 0xff).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &reopen),
            DI_SECURITY_ERROR
        );
        assert!(!ios.partition_open);
        assert_eq!(mem.ram(ES, 0x20).unwrap(), &[0x7e; 0x20]);
        mem.write_u8(CERT + 1, cert[1]).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &reopen), DI_OK);
        assert!(ios.partition_open);
        assert_eq!(mem.read_u32(ES), Ok(0));
    }

    #[test]
    fn disc_partition_lifecycle_through_ipc_and_checkpoints() {
        const INPUT: u32 = 0x3000;
        const OUTPUT: u32 = 0x4000;
        const VECTORS: u32 = 0x5000;
        const TICKET: u32 = 0x6000;
        const TMD: u32 = 0x7000;
        const ES: u32 = 0x8000;
        const TITLE: u64 = 0x0001_0000_5445_5354;

        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        fs::write(disc.join("sys/main.dol"), b"game").unwrap();
        let mut tmd = [0; TMD_HEADER_SIZE];
        tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        tmd[0x18c..0x194].copy_from_slice(&TITLE.to_be_bytes());
        fs::write(disc.join("tmd.bin"), tmd).unwrap();
        let mut ticket = [0; TICKET_SIZE];
        ticket[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        ticket[0x1d0..0x1d8].copy_from_slice(&123u64.to_be_bytes());
        ticket[0x1dc..0x1e4].copy_from_slice(&TITLE.to_be_bytes());
        fs::write(disc.join("ticket.bin"), ticket).unwrap();

        let mut ios = Ios::new(&disc, nand, TITLE).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let read = [0x71, INPUT, 0x20, OUTPUT, 4];
        let close = [0x8c, INPUT, 0x20, 0, 0];
        let reset = [0x8a, INPUT, 0x20, 0, 0];
        mem.write_u32(INPUT + 4, 4).unwrap();
        mem.write_u32(INPUT + 8, 0xc00).unwrap();
        let mut legacy = Snap::saver();
        ios.snap(&mut legacy);
        let legacy = legacy.into_bytes();
        assert_eq!(&legacy[..4], b"IOS ");
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(mem.ram(OUTPUT, 4), Some(b"game".as_slice()));

        let bad_close = [0x8c, INPUT, 4, 0, 0];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &bad_close),
            DI_SECURITY_ERROR
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &close), DI_OK);
        mem.ram_mut(OUTPUT, 4).unwrap().fill(0xcc);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &read),
            DI_SECURITY_ERROR
        );
        assert_eq!(mem.ram(OUTPUT, 4).unwrap(), &[0xcc; 4]);
        mem.write_u32(INPUT, 0x8d00_0000).unwrap();
        mem.write_u32(INPUT + 4, 0x20).unwrap();
        let unencrypted = [0x8d, INPUT, 0x20, OUTPUT, 0x20];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &unencrypted),
            DI_OK
        );
        assert_eq!(mem.ram(OUTPUT, 4), Some(b"game".as_slice()));
        mem.write_u32(INPUT, 0x7100_0000).unwrap();
        mem.write_u32(INPUT + 4, 4).unwrap();

        let mut closed = Snap::saver();
        ios.snap(&mut closed);
        let mut state = Snap::loader(legacy);
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        let mut state = Snap::loader(closed.into_bytes());
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &read),
            DI_SECURITY_ERROR
        );

        let open_view = [0x94, 4, 1, VECTORS];
        mem.ram_mut(TICKET, TICKET_VIEW_SIZE)
            .unwrap()
            .copy_from_slice(&ticket_view(&ticket).unwrap());
        mem.ram_mut(TMD, tmd.len()).unwrap().copy_from_slice(&tmd);
        for (index, (address, length)) in [
            (INPUT, 0x20),
            (TICKET, 0xd8),
            (TMD, tmd.len() as u32),
            (0, 0),
            (ES, 0x20),
        ]
        .into_iter()
        .enumerate()
        {
            let entry = VECTORS + 8 * index as u32;
            mem.write_u32(entry, address).unwrap();
            mem.write_u32(entry + 4, length).unwrap();
        }
        mem.write_u32(INPUT, 0x9400_0000).unwrap();
        mem.ram_mut(ES, 0x20).unwrap().fill(0x77);
        mem.write_u8(TICKET + 4, 1).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open_view),
            DI_SECURITY_ERROR
        );
        assert_eq!(mem.ram(ES, 0x20).unwrap(), &[0x77; 0x20]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &read),
            DI_SECURITY_ERROR
        );
        mem.write_u8(TICKET + 4, 0).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open_view),
            DI_OK
        );
        assert_eq!(mem.read_u32(ES), Ok(0));
        assert_eq!(mem.ram(ES + 4, 0x1c).unwrap(), &[0x77; 0x1c]);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(mem.ram(OUTPUT, 4), Some(b"game".as_slice()));

        mem.write_u32(INPUT, 0x8a00_0000).unwrap();
        mem.write_u32(INPUT + 4, 1).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &reset), DI_OK);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &read),
            DI_SECURITY_ERROR
        );
        mem.write_u32(INPUT, 0x7000_0000).unwrap();
        let disc_id = [0x70, INPUT, 0x20, OUTPUT, 0x20];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &disc_id), DI_OK);
        mem.write_u32(INPUT, 0x8b00_0000).unwrap();
        mem.write_u32(INPUT + 4, 0).unwrap();
        for (offset, value) in [
            (8, 0),
            (12, 0),
            (16, 0),
            (20, 0),
            (24, TMD),
            (28, tmd.len() as u32),
        ] {
            mem.write_u32(VECTORS + offset, value).unwrap();
        }
        let open = [0x8b, 3, 2, VECTORS];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open), DI_OK);
        mem.write_u32(INPUT, 0x7100_0000).unwrap();
        mem.write_u32(INPUT + 4, 4).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
    }

    #[test]
    fn decrypting_reads_respect_the_exported_partition_extent() {
        const END: u32 = 0x7c00;
        const INPUT: u32 = 0x3000;
        const OUTPUT: u32 = 0x4000;
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let boot = disc.join("sys/boot.bin");
        let mut header = fs::read(&boot).unwrap();
        header[0x420..0x424].copy_from_slice(&((END - 4) >> 2).to_be_bytes());
        fs::write(boot, header).unwrap();
        fs::write(disc.join("sys/main.dol"), b"last").unwrap();
        let nand = fixture.0.join("nand");
        let mut legacy = Ios::new(&disc, nand.clone(), 0).unwrap();
        fs::write(
            disc.join("partition-size.bin"),
            u64::from(END).to_be_bytes(),
        )
        .unwrap();
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let legacy_fd = request(&mut legacy, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let read = [0x71, INPUT, 0x20, OUTPUT, 8];
        mem.write_u32(INPUT, 0x7100_0000).unwrap();
        mem.write_u32(INPUT + 4, 4).unwrap();
        mem.write_u32(INPUT + 8, (END - 8) >> 2).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(mem.ram(OUTPUT, 4).unwrap(), &[0; 4]);
        mem.write_u32(INPUT + 8, (END - 4) >> 2).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
        assert_eq!(mem.ram(OUTPUT, 4).unwrap(), b"last");

        mem.write_u32(INPUT + 4, 8).unwrap();
        assert_eq!(
            request(&mut legacy, &mut mem, CMD_IOCTL, legacy_fd, &read),
            DI_OK
        );
        assert_eq!(mem.ram(OUTPUT, 8).unwrap(), b"last\0\0\0\0");
        mem.ram_mut(OUTPUT, 8).unwrap().fill(0x5a);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_ERROR);
        assert_eq!(mem.ram(OUTPUT, 8).unwrap(), &[0x5a; 8]);
        assert_eq!(ios.drive.last_length, (END - 4) >> 2);
        let mut saved = Snap::saver();
        ios.snap(&mut saved);
        let mut resumed = Ios::new(&disc, nand, 0).unwrap();
        let mut state = Snap::loader(saved.into_bytes());
        resumed.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        let error = [0xe0, INPUT, 0x20, OUTPUT, 4];
        assert_eq!(
            request(&mut resumed, &mut mem, CMD_IOCTL, fd, &error),
            DI_OK
        );
        assert_eq!(mem.read_u32(OUTPUT), Ok(DI_BLOCK_OUT_OF_BOUNDS));
        assert_eq!(
            request(&mut resumed, &mut mem, CMD_IOCTL, fd, &error),
            DI_OK
        );
        assert_eq!(mem.read_u32(OUTPUT), Ok(0));

        mem.write_u32(INPUT + 8, END >> 2).unwrap();
        assert_eq!(
            request(&mut resumed, &mut mem, CMD_IOCTL, fd, &read),
            DI_ERROR
        );
        mem.write_u32(INPUT + 4, 0).unwrap();
        assert_eq!(request(&mut resumed, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
    }

    #[test]
    fn disc_system_area_is_read_at_raw_offsets_through_ipc() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let mut raw = vec![0; 0x50000];
        raw[..8].copy_from_slice(b"RAWID001");
        raw[0x40000..0x40004].copy_from_slice(&2u32.to_be_bytes());
        raw[0x40004..0x40008].copy_from_slice(&0x10008u32.to_be_bytes());
        raw[0x40020..0x40028].copy_from_slice(&[0, 1, 0x40, 0, 0, 0, 0, 1]);
        raw[0x40028..0x40030].copy_from_slice(&[0, 3, 0xe0, 0, 0, 0, 0, 0]);
        raw[0x4fff0..].fill(0x6a);
        fs::write(disc.join("disc-system.bin"), &raw).unwrap();
        let tmd = [0x89; 0x20];
        fs::write(disc.join("tmd.bin"), tmd).unwrap();

        let mut ios = Ios::new(&disc, fixture.0.join("nand"), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/di\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let id = [0x70, 0x3000, 0x20, 0x4000, 0x20];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &id), DI_OK);
        assert_eq!(mem.ram(0x4000, 0x20).unwrap(), &raw[..0x20]);

        let read = [0x8d, 0x3000, 0x20, 0x4000, 0x20];
        for (start, length) in [(0x40000u32, 0x20u32), (0x40020, 0x20), (0x4ffe0, 0x20)] {
            mem.write_u32(0x3004, length).unwrap();
            mem.write_u32(0x3008, start >> 2).unwrap();
            assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &read), DI_OK);
            assert_eq!(
                mem.ram(0x4000, length as usize).unwrap(),
                &raw[start as usize..(start + length) as usize]
            );
        }
        mem.write_u32(0x3008, 0x4fff0 >> 2).unwrap();
        mem.ram_mut(0x4000, 0x20).unwrap().fill(0xee);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &read),
            DI_SECURITY_ERROR
        );
        assert_eq!(mem.ram(0x4000, 0x20).unwrap(), &[0xee; 0x20]);

        let close = [0x8c, 0x3000, 0x20, 0, 0];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fd, &close), DI_OK);
        for (offset, word) in [
            (0, 0x3000),
            (4, 0x20),
            (24, 0x6000),
            (28, 0x20),
            (32, 0x7000),
            (36, 4),
        ] {
            mem.write_u32(0x5000 + offset, word).unwrap();
        }
        let open = [0x8b, 3, 2, 0x5000];
        mem.write_u32(0x3000, 0x8b00_0000).unwrap();
        mem.write_u32(0x3004, 0x14000).unwrap();
        mem.ram_mut(0x6000, 0x20).unwrap().fill(0xee);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open),
            DI_SECURITY_ERROR
        );
        assert_eq!(mem.ram(0x6000, 0x20).unwrap(), &[0xee; 0x20]);
        mem.write_u32(0x3004, 0x3e000).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTLV, fd, &open), DI_OK);
        assert_eq!(mem.ram(0x6000, 0x20).unwrap(), &tmd);
    }

    #[test]
    fn nand_descriptor_modes_and_seek_positions_survive_checkpoint_restore() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let file = nand.join("save");
        fs::write(&file, b"original").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 6), b"/save\0");
        put(&mut mem, Buf(0x3000, 3), b"new");

        let [metadata, read, write, both] =
            [0, 1, 2, 3].map(|mode| request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, mode]));
        assert_eq!([metadata, read, write, both], [0, 1, 2, 3]);
        let stats = [11, 0, 0, 0x4000, 8];
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, metadata, &stats), 0);
        assert_eq!(mem.read_u32(0x4000), Ok(8));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, read, &[0x3000, 3]),
            -102
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, write, &[0x5000, 3]),
            -102
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, metadata, &[0x5000, 1]),
            -102
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_SEEK, write, &[2, 0]), 2);
        assert_eq!(request(&mut ios, &mut mem, CMD_READ, both, &[0x5000, 1]), 1);

        let mut state = Snap::saver();
        ios.snap(&mut state);
        let mut restored = Ios::new(&disc, nand, 0).unwrap();
        let mut state = Snap::loader(state.into_bytes());
        restored.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));

        assert_eq!(
            request(&mut restored, &mut mem, CMD_WRITE, read, &[0x3000, 3]),
            -102
        );
        assert_eq!(
            request(&mut restored, &mut mem, CMD_READ, write, &[0x5000, 3]),
            -102
        );
        assert_eq!(
            request(&mut restored, &mut mem, CMD_WRITE, metadata, &[0x3000, 3]),
            -102
        );
        assert_eq!(
            request(&mut restored, &mut mem, CMD_IOCTL, write, &stats),
            0
        );
        assert_eq!(mem.read_u32(0x4004), Ok(2));
        assert_eq!(
            request(&mut restored, &mut mem, CMD_READ, both, &[0x5000, 1]),
            1
        );
        assert_eq!(mem.ram(0x5000, 1).unwrap(), b"r");
        assert_eq!(
            request(&mut restored, &mut mem, CMD_WRITE, write, &[0x3000, 3]),
            3
        );
        assert_eq!(request(&mut restored, &mut mem, CMD_CLOSE, write, &[]), 0);
        assert_eq!(fs::read(file).unwrap(), b"ornewnal");
    }

    #[test]
    fn nand_invalid_file_buffers_leave_ram_and_file_position_untouched() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let file = nand.join("save");
        fs::write(&file, b"data").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 6), b"/save\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 3]);
        assert!(fd >= 0);
        const EDGE: u32 = 0x817f_fffc;
        mem.ram_mut(EDGE, 4).unwrap().fill(0x5a);
        for cmd in [CMD_READ, CMD_WRITE] {
            assert_eq!(request(&mut ios, &mut mem, cmd, fd, &[EDGE, 8]), FS_EINVAL);
        }
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[11, 0, 0, EDGE, 8]),
            FS_EINVAL
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[11, 0, 0, EDGE, 4]),
            FS_EINVAL
        );
        assert_eq!(mem.ram(EDGE, 4).unwrap(), &[0x5a; 4]);
        // The output can start before the IPC header and still overlap it
        // through a different RAM alias.
        mem.ram_mut(0x0ffe, 2).unwrap().fill(0x5a);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, fd, &[0xc000_0ffe, 4]),
            FS_EINVAL
        );
        assert_eq!(mem.read_u32(0x1008), Ok(CMD_READ));
        assert_eq!(mem.ram(0x0ffe, 2).unwrap(), &[0x5a; 2]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[11, 0, 0, 0x4000, 8]),
            0
        );
        assert_eq!((mem.read_u32(0x4000), mem.read_u32(0x4004)), (Ok(4), Ok(0)));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, fd, &[0xc000_5000, 8]),
            4
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, fd, &[0xc000_5000, 8]),
            0
        );
        assert_eq!(mem.ram(0x5000, 4).unwrap(), b"data");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), 0);
        assert_eq!(fs::read(file).unwrap(), b"data");
    }

    #[test]
    fn nand_directory_ipc_returns_complete_entries_and_validates_output_vectors() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let saves = nand.join("saves");
        fs::create_dir(&saves).unwrap();
        for name in ["z", "beta", "alpha"] {
            fs::write(saves.join(name), []).unwrap();
        }
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        put(&mut mem, Buf(0x2100, 7), b"/saves\0");
        const VECS: u32 = 0x3000;
        const COUNT: u32 = 0x4000;
        const LIST: u32 = 0x5000;
        let vectors = |mem: &mut Mem, descriptors: &[(u32, u32)]| {
            for (index, &(addr, len)) in descriptors.iter().enumerate() {
                let slot = VECS + 8 * index as u32;
                mem.write_u32(slot, addr).unwrap();
                mem.write_u32(slot + 4, len).unwrap();
            }
        };
        vectors(&mut mem, &[(0x2100, 64), (COUNT, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 1, 1, VECS]),
            0
        );
        assert_eq!(mem.read_u32(COUNT), Ok(3));

        mem.write_u32(COUNT, 2).unwrap();
        mem.ram_mut(LIST, 27).unwrap().fill(0xaa);
        vectors(&mut mem, &[(0x2100, 64), (COUNT, 4), (LIST, 2), (COUNT, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 2, 2, VECS]),
            FS_EINVAL
        );
        assert_eq!(mem.ram(LIST, 27).unwrap(), &[0xaa; 27]);
        assert_eq!(mem.read_u32(COUNT), Ok(2));

        vectors(
            &mut mem,
            &[(0x2100, 64), (COUNT, 4), (LIST, 26), (0x817f_fffe, 4)],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 2, 2, VECS]),
            FS_EINVAL
        );
        assert_eq!(mem.ram(LIST, 27).unwrap(), &[0xaa; 27]);
        assert_eq!(mem.read_u32(COUNT), Ok(2));

        vectors(
            &mut mem,
            &[(0x2100, 64), (COUNT, 4), (LIST, 26), (0xc000_5000, 4)],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 2, 2, VECS]),
            FS_EINVAL
        );
        assert_eq!(mem.ram(LIST, 27).unwrap(), &[0xaa; 27]);
        assert_eq!(mem.read_u32(COUNT), Ok(2));

        vectors(
            &mut mem,
            &[(0x2100, 64), (COUNT, 4), (LIST, 26), (COUNT, 4)],
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 2, 2, VECS]),
            0
        );
        assert_eq!(mem.read_u32(COUNT), Ok(2));
        assert_eq!(mem.ram(LIST, 11).unwrap(), b"alpha\0beta\0");
        assert_eq!(mem.read_u8(LIST + 26), Ok(0xaa));

        put(&mut mem, Buf(0x2100, 13), b"/saves/alpha\0");
        vectors(&mut mem, &[(0x2100, 64), (COUNT, 4)]);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 1, 1, VECS]),
            FS_EINVAL
        );
    }

    #[test]
    fn nand_directory_ipc_requires_a_terminated_path() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand, 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let path = 0x2100;
        let vectors = 0x3000;
        let count = 0x4000;
        mem.ram_mut(path, 64).unwrap().fill(b'/');
        for (index, word) in [path, 64, count, 4].into_iter().enumerate() {
            mem.write_u32(vectors + 4 * index as u32, word).unwrap();
        }
        mem.write_u32(count, u32::MAX).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &[4, 1, 1, vectors]),
            FS_EINVAL
        );
        assert_eq!(mem.read_u32(count), Ok(u32::MAX));
    }

    #[test]
    fn nand_stats_and_usage_count_clusters_and_staged_file_growth() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let stats = |ios: &mut Ios, mem: &mut Mem| {
            assert_eq!(request(ios, mem, CMD_IOCTL, fd, &[2, 0, 0, 0x4000, 32]), 0);
            std::array::from_fn::<_, 7, _>(|i| mem.read_u32(0x4000 + 4 * i as u32).unwrap())
        };
        mem.write_u32(0x401c, 0xface_b00c).unwrap();
        let before = stats(&mut ios, &mut mem);
        assert_eq!(before[0], 0x4000);
        assert_eq!(before[1] + before[2] + before[3] + before[4], 0x7ec0);
        assert_eq!(before[5] + before[6], 0x17ff);
        assert_eq!(mem.read_u32(0x401c), Ok(0xface_b00c));

        let folder = nand.join("saves");
        fs::create_dir_all(folder.join("nested")).unwrap();
        fs::write(folder.join("empty"), []).unwrap();
        fs::write(folder.join("nested/large"), vec![0u8; 0x4001]).unwrap();
        let small = folder.join("Small");
        fs::write(&small, [5u8]).unwrap();
        let after = stats(&mut ios, &mut mem);
        assert_eq!(after[2], before[2] + 3);
        assert_eq!(after[6], before[6] + 5);
        assert_eq!(after[1], before[1] - 3);
        assert_eq!(after[5], before[5] - 5);

        put(&mut mem, Buf(0x2100, 7), b"/saves\0");
        for (index, (address, size)) in [(0x2100, 64), (0x4100, 4), (0x4104, 4)]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(0x3000 + 8 * index as u32, address).unwrap();
            mem.write_u32(0x3004 + 8 * index as u32, size).unwrap();
        }
        let usage = |ios: &mut Ios, mem: &mut Mem| {
            assert_eq!(request(ios, mem, CMD_IOCTLV, fd, &[12, 1, 2, 0x3000]), 0);
            (mem.read_u32(0x4100).unwrap(), mem.read_u32(0x4104).unwrap())
        };
        assert_eq!(usage(&mut ios, &mut mem), (3, 5));

        let open_name = if nand.join("SAVES/small").is_file() {
            b"/SAVES/small\0"
        } else {
            b"/saves/Small\0"
        };
        put(&mut mem, Buf(0x2200, 13), open_name);
        let file = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2200, 3]);
        mem.ram_mut(0x5000, 0x4001).unwrap().fill(0x5a);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, file, &[0x5000, 0x4001]),
            0x4001
        );
        assert_eq!(fs::metadata(&small).unwrap().len(), 1);
        assert_eq!(usage(&mut ios, &mut mem), (4, 5));
        assert_eq!(stats(&mut ios, &mut mem)[2], after[2] + 1);
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, file, &[]), 0);
        assert_eq!(usage(&mut ios, &mut mem), (4, 5));
        assert_eq!(fs::metadata(&small).unwrap().len(), 0x4001);
    }

    #[test]
    fn nand_stats_and_usage_reject_malformed_outputs_before_writing() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        fs::write(nand.join("save"), []).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        put(&mut mem, Buf(0x2100, 2), b"/\0");
        put(&mut mem, Buf(0x2200, 6), b"/save\0");
        put(&mut mem, Buf(0x2300, 9), b"/missing\0");
        mem.ram_mut(0x2400, 64).unwrap().fill(b'/');
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        mem.ram_mut(0x4000, 28).unwrap().fill(0x5a);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[2, 0, 0, 0x4000, 27]),
            FS_EINVAL
        );
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[2, 0, 0, 0xc000_1000, 28],
            ),
            FS_EINVAL
        );
        assert_eq!(mem.read_u32(0x1008), Ok(CMD_IOCTL));
        for (index, (address, size)) in [(0x2100, 64), (0x4000, 4), (0xc000_4000, 4)]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(0x3000 + 8 * index as u32, address).unwrap();
            mem.write_u32(0x3004 + 8 * index as u32, size).unwrap();
        }
        let args = [12, 1, 2, 0x3000];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_EINVAL
        );
        mem.write_u32(0x3010, 0x4004).unwrap();
        mem.write_u32(0x3014, 3).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_EINVAL
        );
        mem.write_u32(0x3014, 4).unwrap();
        mem.write_u32(0x3000, 0x2200).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_EINVAL
        );
        mem.write_u32(0x3000, 0x2300).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_ENOENT
        );
        mem.write_u32(0x3000, 0x2400).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_EINVAL
        );
        mem.write_u32(0x3000, 0x2100).unwrap();
        mem.write_u32(0x3008, 0xc000_1004).unwrap();
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTLV, fd, &args),
            FS_EINVAL
        );
        assert_eq!(mem.read_u32(0x1008), Ok(CMD_IOCTLV));
        assert_eq!(mem.ram(0x4000, 28).unwrap(), &[0x5a; 28]);
    }

    #[test]
    fn nand_get_attributes_checks_buffers_before_writing_one_record() {
        const PATH: u32 = 0x2200;
        const OUT: u32 = 0x4000;
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        fs::write(nand.join("save"), b"data").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        put(&mut mem, Buf(PATH, 6), b"/save\0");
        put(&mut mem, Buf(0x2300, 9), b"/missing\0");
        mem.ram_mut(0x2400, 64).unwrap().fill(b'/');
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);

        mem.ram_mut(OUT, 80).unwrap().fill(0x5a);
        let edge = 0x017f_ffe0;
        mem.ram_mut(edge, 32).unwrap().fill(0x6b);
        for (input, in_len, output, out_len, expected) in [
            (PATH, 64, OUT, 0x49, FS_EINVAL),
            (PATH, 63, OUT, 0x4c, FS_EINVAL),
            (PATH, 64, edge, 0x4c, FS_EINVAL),
            (PATH, 64, 0xc000_1000, 0x4c, FS_EINVAL),
            (0x2400, 64, OUT, 0x4c, FS_EINVAL),
            (0x2300, 64, OUT, 0x4c, FS_ENOENT),
        ] {
            assert_eq!(
                request(
                    &mut ios,
                    &mut mem,
                    CMD_IOCTL,
                    fd,
                    &[6, input, in_len, output, out_len],
                ),
                expected
            );
            assert_eq!(mem.ram(OUT, 80).unwrap(), &[0x5a; 80]);
            assert_eq!(mem.ram(edge, 32).unwrap(), &[0x6b; 32]);
            assert_eq!(mem.read_u32(0x100c), Ok(6));
        }

        let mut expected = [0; 0x4a];
        expected[..4].copy_from_slice(&0x1000u32.to_be_bytes());
        expected[6..11].copy_from_slice(b"/save");
        expected[0x46..0x49].fill(3);
        for (input, output, size) in [(PATH, OUT, 0x4a), (0x8000_2200, 0xc000_4000, 0x4c)] {
            assert_eq!(
                request(
                    &mut ios,
                    &mut mem,
                    CMD_IOCTL,
                    fd,
                    &[6, input, 64, output, size]
                ),
                0
            );
            assert_eq!(mem.ram(OUT, 0x4a).unwrap(), &expected);
            assert_eq!(mem.ram(OUT + 0x4a, 6).unwrap(), &[0x5a; 6]);
        }
    }

    #[test]
    fn nand_set_attributes_checks_the_record_and_target() {
        const IN: u32 = 0x2200;
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let saved = nand.join("save");
        fs::write(&saved, b"original").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let mut attrs = [0; 0x4c];
        attrs[..4].copy_from_slice(&0x1000u32.to_be_bytes());
        attrs[4..6].copy_from_slice(&0x0123u16.to_be_bytes());
        attrs[6..12].copy_from_slice(b"/save\0");
        attrs[0x46..0x4a].copy_from_slice(&[3, 1, 0, 2]);
        put(&mut mem, Buf(IN, 0x4c), &attrs);
        let edge = 0x017f_ffe0;
        mem.ram_mut(edge, 32).unwrap().copy_from_slice(&attrs[..32]);
        for (input, size, expected) in [
            (IN, 0x49, FS_EINVAL),
            (edge, 0x4a, FS_EINVAL),
            (IN, 0x4a, 0),
            (0x8000_2200, 0x4c, 0),
        ] {
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTL, fd, &[5, input, size, 0, 0]),
                expected
            );
        }
        mem.ram_mut(IN + 6, 64).unwrap().fill(b'/');
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[5, IN, 0x4c, 0, 0]),
            FS_EINVAL
        );
        put(&mut mem, Buf(IN + 6, 9), b"/missing\0");
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[5, IN, 0x4c, 0, 0]),
            FS_ENOENT
        );
        assert_eq!(fs::read(saved).unwrap(), b"original");
    }

    #[test]
    fn nand_creates_check_the_attribute_span_and_path() {
        const IN: u32 = 0x2200;
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let mut attrs = [0; 0x4c];
        attrs[6..13].copy_from_slice(b"/short\0");
        put(&mut mem, Buf(IN, 0x4c), &attrs);
        let edge = 0x0180_0000 - 70;
        put(&mut mem, Buf(edge, 70), &attrs[..70]);
        attrs[6..70].fill(b'x');
        attrs[6] = b'/';
        put(&mut mem, Buf(IN + 0x100, 0x4c), &attrs);
        attrs[7] = 0;
        put(&mut mem, Buf(IN + 0x200, 0x4c), &attrs);
        for op in [3, 9] {
            for (input, size) in [
                (IN, 0x49),
                (edge, 0x4a),
                (IN + 0x100, 0x4c),
                (IN + 0x200, 0x4c),
            ] {
                assert_eq!(
                    request(&mut ios, &mut mem, CMD_IOCTL, fd, &[op, input, size, 0, 0]),
                    FS_EINVAL
                );
            }
        }
        assert!(!nand.join("short").exists());
        assert!(!nand.join("x".repeat(63)).exists());
    }

    #[test]
    fn nand_attributes_follow_nodes_across_reopen_rename_and_delete() {
        const INPUT: u32 = 0x2200;
        const OUTPUT: u32 = 0x2400;
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let mut fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let attr_request = |ios: &mut Ios, mem: &mut Mem, fd, op, path: &[u8], tail: [u8; 4]| {
            let mut record = [0; FS_ATTR_SIZE];
            let path_at = if op == 6 { 0 } else { 6 };
            record[path_at..path_at + path.len()].copy_from_slice(path);
            if op != 6 {
                record[..6].copy_from_slice(&[0, 0, 0x12, 0x34, 0, 0x56]);
            }
            record[0x46..].copy_from_slice(&tail);
            put(mem, Buf(INPUT, FS_ATTR_SIZE as u32), &record);
            request(
                ios,
                mem,
                CMD_IOCTL,
                fd,
                &[op, INPUT, FS_ATTR_SIZE as u32, OUTPUT, FS_ATTR_SIZE as u32],
            )
        };
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 3, b"/parent", [3, 3, 1, 4]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 9, b"/parent/save", [3, 1, 0, 5]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 6, b"/parent/save", [0; 4]),
            0
        );
        assert_eq!(mem.ram(OUTPUT + 0x46, 4).unwrap(), [3, 1, 0, 5]);
        let mut state = Snap::saver();
        ios.snap(&mut state);
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 5, b"/parent/save", [3, 2, 1, 6]),
            0
        );
        // Restoring a machine checkpoint must not revert committed NAND metadata.
        let mut checkpoint = Snap::loader(state.into_bytes());
        ios.snap(&mut checkpoint);
        checkpoint.finish().unwrap();
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 6, b"/parent/save", [0; 4]),
            0
        );
        assert_eq!(mem.ram(OUTPUT + 0x46, 4).unwrap(), [3, 2, 1, 6]);
        put(&mut mem, Buf(INPUT, 13), b"/parent/save\0");
        let file = request(&mut ios, &mut mem, CMD_OPEN, 0, &[INPUT, 3]);
        assert!(file >= 0);
        put(&mut mem, Buf(INPUT, 4), b"save");
        assert_eq!(request(&mut ios, &mut mem, CMD_WRITE, file, &[INPUT, 4]), 4);
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, file, &[]), 0);
        drop(ios);
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let mut rename = [0; 128];
        rename[..7].copy_from_slice(b"/parent");
        rename[64..70].copy_from_slice(b"/moved");
        put(&mut mem, Buf(INPUT, 128), &rename);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[8, INPUT, 128, 0, 0]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 6, b"/moved/save", [0; 4]),
            0
        );
        assert_eq!(mem.ram(OUTPUT, 6).unwrap(), [0, 0, 0x12, 0x34, 0, 0x56]);
        assert_eq!(mem.ram(OUTPUT + 0x46, 4).unwrap(), [3, 2, 1, 6]);
        assert_eq!(fs::read(nand.join("moved/save")).unwrap(), b"save");
        let mut old = [0; 64];
        old[..6].copy_from_slice(b"/moved");
        put(&mut mem, Buf(INPUT, 64), &old);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fd, &[7, INPUT, 64, 0, 0]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 3, b"/moved", [3; 4]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 9, b"/moved/save", [3, 3, 3, 0]),
            0
        );
        assert_eq!(
            attr_request(&mut ios, &mut mem, fd, 6, b"/moved/save", [0; 4]),
            0
        );
        assert_eq!(mem.read_u32(OUTPUT), Ok(0x1000));
        assert_eq!(mem.ram(OUTPUT + 0x46, 4).unwrap(), [3, 3, 3, 0]);
    }

    #[test]
    fn nand_creates_require_a_parent_and_keep_existing_nodes() {
        const IN: u32 = 0x2200;
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 8), b"/dev/fs\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 0]);
        let mut create = |op, path: &[u8], size| {
            let mut attrs = [0; 0x4c];
            attrs[6..6 + path.len()].copy_from_slice(path);
            attrs[0x46..0x49].fill(3);
            put(&mut mem, Buf(IN, 0x4c), &attrs);
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fd,
                &[op, 0xc000_2200, size, 0, 0],
            )
        };

        assert_eq!(create(3, b"/parent/child", 0x4c), FS_ENOENT);
        assert_eq!(create(9, b"/parent/save", 0x4c), FS_ENOENT);
        assert!(!nand.join("parent").exists());
        assert_eq!(create(3, b"/parent", 0x4c), 0);
        assert_eq!(create(3, b"/parent/child", 0x4a), 0);
        assert!(nand.join("parent/child").is_dir());
        assert_eq!(create(3, b"/parent/child", 0x4c), FS_EEXIST);
        assert_eq!(create(9, b"/parent/child", 0x4c), FS_EEXIST);

        let save = nand.join("parent/save");
        assert_eq!(create(9, b"/parent/save", 0x4a), 0);
        assert_eq!(fs::read(&save).unwrap(), b"");
        fs::write(&save, b"original").unwrap();
        assert_eq!(create(9, b"/parent/save", 0x4c), FS_EEXIST);
        assert_eq!(create(3, b"/parent/save", 0x4c), FS_EEXIST);
        assert_eq!(create(3, b"/parent/save/child", 0x4c), FS_ENOENT);
        assert_eq!(create(9, b"/parent/save/child", 0x4c), FS_ENOENT);
        assert_eq!(fs::read(save).unwrap(), b"original");
    }

    #[test]
    fn nand_mutations_preserve_open_saves_and_can_retry_after_close() {
        const PATHS: u32 = 0x2000;
        const OPEN_PATH: u32 = 0x2200;
        const TREE: u32 = 0x2300;
        const DATA: u32 = 0x3000;

        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        fs::create_dir(nand.join("Temp")).unwrap();
        fs::create_dir(nand.join("slot")).unwrap();
        let source = nand.join("Temp/save");
        let destination = nand.join("slot/save");
        fs::write(&source, b"old").unwrap();
        fs::write(&destination, b"backup").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2400, 8), b"/dev/fs\0");
        let fs = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2400, 0]);
        put(&mut mem, Buf(PATHS, 11), b"/Temp/save\0");
        put(&mut mem, Buf(PATHS + 64, 11), b"/slot/save\0");
        let alias = if nand.join("temp/save").is_file() {
            b"/temp/save\0"
        } else {
            b"/Temp/save\0"
        };
        put(&mut mem, Buf(OPEN_PATH, 11), alias);
        put(&mut mem, Buf(TREE, 6), b"/Temp\0");
        put(&mut mem, Buf(TREE + 64, 9), b"/scratch\0");
        put(&mut mem, Buf(DATA, 3), b"new");
        let writer = request(&mut ios, &mut mem, CMD_OPEN, 0, &[OPEN_PATH, 3]);
        assert!(writer >= 0);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, writer, &[DATA, 3]),
            3
        );

        for (op, path, len) in [
            (7, PATHS, 64),
            (7, TREE, 64),
            (8, PATHS, 128),
            (8, TREE, 128),
        ] {
            assert_eq!(
                request(&mut ios, &mut mem, CMD_IOCTL, fs, &[op, path, len, 0, 0]),
                FS_EFDOPEN
            );
        }
        assert_eq!(fs::read(&source).unwrap(), b"old");
        assert_eq!(fs::read(&destination).unwrap(), b"backup");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, writer, &[]), 0);

        let reader = request(&mut ios, &mut mem, CMD_OPEN, 0, &[PATHS + 64, 1]);
        assert!(reader >= 0);
        let rename = [8, PATHS, 128, 0, 0];
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &rename),
            FS_EFDOPEN
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, reader, &[]), 0);
        assert_eq!(request(&mut ios, &mut mem, CMD_IOCTL, fs, &rename), 0);
        assert!(!source.exists());
        assert_eq!(fs::read(&destination).unwrap(), b"new");
        assert_eq!(
            request(
                &mut ios,
                &mut mem,
                CMD_IOCTL,
                fs,
                &[7, PATHS + 64, 64, 0, 0]
            ),
            0
        );
        assert!(!destination.exists());
    }

    #[test]
    fn nand_mutations_reject_short_unterminated_and_root_paths() {
        const PATHS: u32 = 0x2000;

        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let source = nand.join("save");
        let target = nand.join("slot/save");
        fs::create_dir(nand.join("slot")).unwrap();
        fs::write(&source, b"original").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2400, 8), b"/dev/fs\0");
        let fs = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2400, 0]);
        put(&mut mem, Buf(PATHS, 6), b"/save\0");
        put(&mut mem, Buf(PATHS + 64, 11), b"/slot/save\0");
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[8, PATHS, 127, 0, 0]),
            FS_EINVAL
        );
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[7, PATHS, 63, 0, 0]),
            FS_EINVAL
        );
        mem.ram_mut(PATHS + 64, 64).unwrap().fill(b'/');
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[8, PATHS, 128, 0, 0]),
            FS_EINVAL
        );
        put(&mut mem, Buf(PATHS, 2), b"/\0");
        assert_eq!(
            request(&mut ios, &mut mem, CMD_IOCTL, fs, &[7, PATHS, 64, 0, 0]),
            FS_EINVAL
        );
        assert_eq!(fs::read(&source).unwrap(), b"original");
        assert!(!target.exists());
    }

    #[test]
    fn nand_descriptors_share_staged_bytes_across_a_checkpoint() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let file = nand.join("Save");
        fs::write(&file, b"abcd").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 6), b"/Save\0");
        let alias = if nand.join("save").is_file() {
            b"/save\0"
        } else {
            b"/Save\0"
        };
        put(&mut mem, Buf(0x2010, 6), alias);
        put(&mut mem, Buf(0x3000, 2), b"XY");
        let first = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 3]);
        let second = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2010, 3]);
        let observer = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2010, 1]);
        assert_ne!(first, second);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, first, &[0x3000, 1]),
            1
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_SEEK, second, &[3, 0]), 3);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, second, &[0x3001, 1]),
            1
        );
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, observer, &[]), 0);
        assert_eq!(fs::read(&file).unwrap(), b"abcd");

        if alias == b"/save\0" {
            // A checkpoint from before spelling resolution may store this alias.
            let Some(Handle::File(handle)) = &mut ios.fds[second as usize] else {
                panic!("expected the second file descriptor");
            };
            handle.host = nand.join("save");
        }
        let mut state = Snap::saver();
        ios.snap(&mut state);
        let mut ios = Ios::new(&disc, nand, 0).unwrap();
        let mut state = Snap::loader(state.into_bytes());
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, first, &[0x4000, 3]),
            3
        );
        assert_eq!(mem.ram(0x4000, 3).unwrap(), b"bcY");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, second, &[]), 0);
        assert_eq!(fs::read(&file).unwrap(), b"XbcY");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, first, &[]), 0);

        let read = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 1]);
        assert_eq!(request(&mut ios, &mut mem, CMD_READ, read, &[0x4000, 8]), 4);
        assert_eq!(mem.ram(0x4000, 4).unwrap(), b"XbcY");
    }

    #[test]
    fn nand_loads_an_original_read_write_descriptor() {
        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let mut legacy = Snap::saver();
        legacy.tag(b"IOS ");
        1u64.snap(&mut legacy);
        7u8.snap(&mut legacy);
        let (mut path, mut data, mut pos, mut dirty) =
            (PathBuf::from("save"), b"abcd".to_vec(), 1usize, false);
        guest_mem::snap!(&mut legacy; path, data, pos, dirty, ios.held, ios.bt);

        let mut state = Snap::loader(legacy.into_bytes());
        ios.snap(&mut state);
        assert_eq!(state.finish(), Ok(()));
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x3000, 1), b"X");
        assert_eq!(request(&mut ios, &mut mem, CMD_WRITE, 0, &[0x3000, 1]), 1);
        assert_eq!(request(&mut ios, &mut mem, CMD_SEEK, 0, &[0, 0]), 0);
        assert_eq!(request(&mut ios, &mut mem, CMD_READ, 0, &[0x3000, 4]), 4);
        assert_eq!(mem.ram(0x3000, 4).unwrap(), b"aXcd");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, 0, &[]), 0);
        assert_eq!(fs::read(nand.join("save")).unwrap(), b"aXcd");
    }

    #[test]
    fn nand_close_reports_a_failed_write_and_can_retry() {
        let fixture = Fixture::new();
        let disc = fixture.disc();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&disc, nand.clone(), 0).unwrap();
        let saves = nand.join("saves");
        let displaced = nand.join("displaced");
        fs::create_dir(&saves).unwrap();
        fs::write(saves.join("state"), b"old").unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 13), b"/saves/state\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 3]);
        assert!(fd >= 0);
        put(&mut mem, Buf(0x3000, 3), b"new");
        assert_eq!(request(&mut ios, &mut mem, CMD_WRITE, fd, &[0x3000, 3]), 3);

        fs::rename(&saves, &displaced).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), FS_ENOENT);
        assert_eq!(fs::read(displaced.join("state")).unwrap(), b"old");

        fs::rename(&displaced, &saves).unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), 0);
        assert_eq!(fs::read(saves.join("state")).unwrap(), b"new");
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), IPC_EINVAL);

        drop(ios);
        let mut reopened = Ios::new(&disc, nand, 0).unwrap();
        let fd = request(&mut reopened, &mut mem, CMD_OPEN, 0, &[0x2000, 1]);
        assert!(fd >= 0);
        assert_eq!(
            request(&mut reopened, &mut mem, CMD_READ, fd, &[0x4000, 4]),
            3
        );
        assert_eq!(mem.ram(0x4000, 3).unwrap(), b"new");
        assert_eq!(
            request(&mut reopened, &mut mem, CMD_READ, fd, &[0x4000, 4]),
            0
        );
        assert_eq!(request(&mut reopened, &mut mem, CMD_CLOSE, fd, &[]), 0);
    }

    #[cfg(windows)]
    #[test]
    fn nand_close_keeps_the_original_when_replacement_is_blocked() {
        use std::os::windows::fs::OpenOptionsExt;

        let fixture = Fixture::new();
        let nand = fixture.0.join("nand");
        let mut ios = Ios::new(&fixture.disc(), nand.clone(), 0).unwrap();
        let saves = nand.join("saves");
        let target = saves.join("state");
        fs::create_dir(&saves).unwrap();
        let old = b"previous save";
        let updated = b"replacement save";
        fs::write(&target, old).unwrap();
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, Buf(0x2000, 13), b"/saves/state\0");
        let fd = request(&mut ios, &mut mem, CMD_OPEN, 0, &[0x2000, 3]);
        assert!(fd >= 0);
        let len = updated.len() as u32;
        put(&mut mem, Buf(0x3000, len), updated);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_WRITE, fd, &[0x3000, len]),
            len as i32
        );

        // Allow reads and writes, while denying the share access required to replace a file.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0x3)
            .open(&target)
            .unwrap();
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), FS_EINVAL);
        assert_eq!(fs::read(&target).unwrap(), old);
        let entries: Vec<_> = fs::read_dir(&saves)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(entries.as_slice(), std::slice::from_ref(&target));
        assert_eq!(request(&mut ios, &mut mem, CMD_SEEK, fd, &[0, 0]), 0);
        assert_eq!(
            request(&mut ios, &mut mem, CMD_READ, fd, &[0x4000, len]),
            len as i32
        );
        assert_eq!(mem.ram(0x4000, len as usize), Some(updated.as_slice()));

        drop(held);
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), 0);
        assert_eq!(fs::read(target).unwrap(), updated);
        assert_eq!(request(&mut ios, &mut mem, CMD_CLOSE, fd, &[]), IPC_EINVAL);
    }
}
