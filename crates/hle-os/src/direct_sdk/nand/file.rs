//! Synchronous reads, aligned file stats and shared asynchronous requests.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, INITIALIZED, c.pc + 40)
}

pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = records::File::descriptor(m, c.gpr[29])?;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, 0x8022_78a0, c.pc + 16)
}

pub(super) fn begin_async(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..8, 27);
    call(c, INITIALIZED, c.pc + 24)
}

pub(super) fn read_async(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let file = c.gpr[27];
    m.ram(file, 4)?;
    store(m, c.gpr[31].wrapping_add(4), c.gpr[30])?;
    c.gpr[6] = 0x801d_ab50;
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    c.gpr[3] = records::File::descriptor(m, file).unwrap();
    c.gpr[7] = c.gpr[31];
    call(c, 0x8022_78c0, c.pc + 32)
}

pub(super) fn length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    aligned::<96, 31, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, INITIALIZED, c.pc + 44)
}

pub(super) fn stats(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = records::File::descriptor(m, c.gpr[30])?;
    c.gpr[4] = c.gpr[1].wrapping_add(32);
    call(c, 0x8022_7730, c.pc + 12)
}

pub(super) fn write_length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let length = word(m, c.gpr[1].wrapping_add(32))?;
    store(m, c.gpr[31], length)?;
    c.gpr[0] = length;
    Some(0x801d_90a8)
}

pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let path = c.gpr[1].wrapping_add(8);
    zero_path(m, path)?;
    c.gpr[0] = 0;
    c.gpr[27] = c.gpr[4];
    c.gpr[4] = c.gpr[3];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    c.gpr[30] = c.gpr[7];
    c.gpr[3] = path;
    c.gpr[31] = 0;
    call(c, ABSOLUTE, c.pc + 100)
}

pub(super) fn private<const BASE: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[BASE].wrapping_add(8);
    call(c, PRIVATE, c.pc + 8)
}

pub(super) fn mode<const ACCESS: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = ACCESS;
    Some(0x801d_9568)
}

pub(super) fn submit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 0x801d_97d0;
    c.gpr[4] = c.gpr[31];
    c.gpr[6] = c.gpr[28];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8022_7670, c.pc + 24)
}

struct Request {
    callback: u32,
    file: u32,
}

impl Request {
    fn publish(self, m: &mut Mem, addr: u32) -> Option<()> {
        let fields = addr.wrapping_add(4);
        m.ram(fields, 8)?;
        m.write_u32(fields, self.callback).unwrap();
        m.write_u32(fields + 4, self.file).unwrap();
        Some(())
    }
}

pub(super) fn open<const PRIVILEGED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Request {
        callback: c.gpr[30],
        file: c.gpr[28],
    }
    .publish(m, c.gpr[31])?;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[31];
    c.gpr[6] = 1;
    c.gpr[7] = u32::from(PRIVILEGED);
    call(c, 0x801d_94a0, c.pc + 32)
}

pub(super) fn close_mode<const MODE: u32, const EQ: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = records::File::mark(m, c.gpr[29])?;
    c.gpr[0] = mode;
    branch(c, mode.cmp(&MODE), (mode == MODE) == EQ, c.pc + 20, 12)
}

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let file = c.gpr[29];
    m.ram(file, 4)?;
    Request {
        callback: c.gpr[30],
        file,
    }
    .publish(m, c.gpr[31])?;
    c.gpr[4] = 0x801d_9f00;
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = records::File::descriptor(m, file).unwrap();
    call(c, 0x8022_7a50, c.pc + 28)
}

pub(super) fn completion<const OPEN: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[4];
    let rc = c.gpr[3] as i32;
    branch(
        c,
        rc.cmp(&0),
        if OPEN { rc < 0 } else { rc != 0 },
        if OPEN { 0x801d_9820 } else { 0x801d_9f34 },
        28,
    )
}

// Preflight the exact value a pointer reload will see after each store.
// Pointer equality on RAM slices also handles mirrors and unaligned overlap.
struct FilePointer<'a> {
    slot: &'a [u8],
    value: u32,
}

impl<'a> FilePointer<'a> {
    fn load(m: &'a Mem, request: u32) -> Option<Self> {
        let slot = m.ram(request.wrapping_add(8), 4)?;
        Some(Self {
            slot,
            value: u32::from_be_bytes(slot.try_into().ok()?),
        })
    }
    fn after(&mut self, m: &Mem, address: u32, data: &[u8]) -> Option<u32> {
        let dst = m.ram(address, data.len())?;
        let mut bytes = self.value.to_be_bytes();
        for (i, byte) in dst.iter().enumerate() {
            if let Some(j) = self.slot.iter().position(|field| std::ptr::eq(field, byte)) {
                bytes[j] = data[i];
            }
        }
        self.value = u32::from_be_bytes(bytes);
        Some(self.value)
    }
}

pub(super) fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let request = c.gpr[4];
    let callback = request.wrapping_add(4);
    m.ram(callback, 4)?;
    let mut ptr = FilePointer::load(m, request)?;
    let descriptor = ptr.value;
    let state = ptr
        .after(m, descriptor, &c.gpr[3].to_be_bytes())?
        .wrapping_add(0x89);
    let file = ptr.after(m, state, &[2])?;
    let mode = file.wrapping_add(0x8a);
    m.ram(mode, 1)?;
    m.write_u32(descriptor, c.gpr[3]).unwrap();
    m.write_u8(state, 2).unwrap();
    m.write_u8(mode, 1).unwrap();
    c.gpr[5] = file;
    c.gpr[6] = 2;
    c.gpr[0] = 1;
    c.gpr[3] = 0;
    c.gpr[12] = records::Request::callback(m, request).unwrap();
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 48)
}

pub(super) fn closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut ptr = FilePointer::load(m, c.gpr[4])?;
    let file = ptr.value;
    let state = file.wrapping_add(0x89);
    let next = ptr.after(m, state, &[7])?;
    let mode = next.wrapping_add(0x8a);
    m.ram(mode, 1)?;
    m.write_u8(state, 7).unwrap();
    m.write_u8(mode, 2).unwrap();
    c.gpr[5] = file;
    c.gpr[6] = 7;
    c.gpr[0] = 2;
    c.gpr[4] = next;
    call(c, ERROR, c.pc + 28)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[12] = records::Request::callback(m, c.gpr[31])?;
    c.gpr[4] = c.gpr[31];
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 16)
}
