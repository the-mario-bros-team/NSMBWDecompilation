//! E1 service descriptors and aligned request frames. IOS calls stay separate.
use super::transport::finish;
use super::wpad::call;
use super::{branch, pop, push, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

const TICKET: u32 = 27;
const DIRECTORY: u32 = 29;
const TITLE: u32 = 32;
const CONSUMPTION: u32 = 22;
const IOCTLV: u32 = 0x8022_59a0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_6230, 8) => (0x0a00_82a9_d293_8961, open),
        (0x801d_6250, 3) => (0xd19c_0758_7fd5_a8bc, path),
        (0x801d_625c, 3) => (0xf74d_2a42_9ea7_8d88, opened),
        (0x801d_626c, 6) => (0xf5bc_5a1d_146c_bc8b, status),
        (0x801d_6290, 7) => (0x2100_2320_b233_ff92, close),
        (0x801d_62b0, 3) => (0x43d8_25bc_d531_507d, closed),
        (0x801d_62bc, 7) => (0x4e1b_d691_35b1_4296, reset),
        (0x801d_64a0, 10) => (0x281a_7917_69f8_dfbf, frame::<TICKET>),
        (0x801d_64c8, 3) => (0xe8e8_e9d9_101c_a8db, pointer::<4, 5, 0x801d_64dc>),
        (0x801d_64dc, 2) => (0xf6bb_8906_d1e8_0364, aligned::<3, false, 0x801d_64ec>),
        (0x801d_64e4, 2) => (0x3a9c_ab8f_077f_0bf9, aligned::<4, true, 0x801d_64f4>),
        (0x801d_64f4, 3) => (0xab07_c60d_474d_3b05, ticket),
        (0x801d_6500, 2) => (0x1702_3824_41e7_a85a, empty),
        (0x801d_6510, 8) => (0xaf94_d7b2_72de_07bb, view),
        (0x801d_6530, 5) => (0xd9bf_9978_ffc0_e993, restore),
        (0x801d_6640, 11) => (0x6940_35ff_49b6_e813, frame::<DIRECTORY>),
        (0x801d_666c, 3) => (0xf12a_4083_d701_15b8, pointer::<5, 0, 0x801d_6680>),
        (0x801d_6680, 2) => (0x62ae_523e_d61d_7999, aligned::<5, true, 0x801d_6690>),
        (0x801d_6690, 13) => (0x5899_faed_3a22_2e36, directory),
        (0x801d_66c4, 5) => (0xd9bf_9978_ffc0_e993, restore),
        (0x801d_66e0, 12) => (0x666d_34b5_b63a_c73d, frame::<TITLE>),
        (0x801d_6710, 3) => (0xca66_4f41_17ab_81da, pointer::<3, 0, 0x801d_6724>),
        (0x801d_6724, 9) => (0xba10_36ae_5d9e_948a, title),
        (0x801d_6748, 2) => (0xb0a3_2ca9_23b2_5d4a, success),
        (0x801d_6750, 10) => (0x7fcd_d97f_e151_afc1, output::<true>),
        (0x801d_6780, 14) => (0xb698_74e9_eda3_3e80, frame::<CONSUMPTION>),
        (0x801d_67c0, 2) => (0x62ae_523e_d61d_7999, aligned::<5, true, 0x801d_67d0>),
        (0x801d_67d0, 8) => (0x5fd4_9981_ac48_8c79, consumption),
        (0x801d_67f0, 3) => (0x5deb_2789_0fa0_f539, unused),
        (0x801d_6810, 8) => (0xde65_edac_7423_8371, submit),
        (0x801d_6830, 8) => (0xa850_8154_34bf_81a7, output::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn slot(c: &Cpu) -> u32 {
    c.gpr[13].wrapping_sub(0x6020)
}
fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<16, 31>(c, m)?;
    let fd = word(m, addr).unwrap() as i32;
    c.gpr[0] = fd as u32;
    c.gpr[31] = 0;
    branch(c, fd.cmp(&0), fd >= 0, 0x801d_626c, 32)
}
fn path(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(0x6018);
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, c.pc + 12)
}
fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = c.gpr[3] as i32;
    store(m, slot(c), fd as u32)?;
    branch(c, fd.cmp(&0), fd >= 0, 0x801d_626c, 12)
}
fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = c.gpr[31];
    let target = pop::<16, 31>(c, m)?;
    c.gpr[3] = ret;
    Some(target)
}
fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<16, 32>(c, m)?;
    let fd = word(m, addr).unwrap() as i32;
    c.gpr[4] = 0;
    c.gpr[3] = fd as u32;
    branch(c, fd.cmp(&0), fd < 0, 0x801d_62c4, 28)
}
fn closed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v != 0, 0x801d_62c4, 12)
}
fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1].wrapping_add(20), 4)?;
    store(m, slot(c), u32::MAX)?;
    c.gpr[3] = c.gpr[4];
    finish::<16>(c, m)
}

struct Frame {
    top: u32,
    sp: u32,
    vectors: u32,
}
impl Frame {
    fn reserve(c: &mut Cpu, m: &mut Mem, saved: bool) -> Option<Self> {
        let top = c.gpr[1];
        let size = if saved { 320 } else { 288 };
        let sp = (top & !31).wrapping_sub(size);
        m.ram(sp, (size + 8 + (top & 31)) as usize)?;
        m.write_u32(sp, top).unwrap();
        m.write_u32(top + 4, c.lr).unwrap();
        if saved {
            m.write_u32(top - 4, c.gpr[31]).unwrap();
        }
        Some(Self {
            top,
            sp,
            vectors: sp + 240,
        })
    }
}
fn frame<const COMMAND: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    let f = Frame::reserve(c, m, COMMAND == TITLE || COMMAND == CONSUMPTION)?;
    let fd = word(m, addr).unwrap() as i32;
    c.gpr[1] = f.sp;
    c.gpr[11] = f.sp.wrapping_sub(f.top);
    c.gpr[12] = f.top;
    c.xer |= XER_CA;
    c.gpr[7] = f.vectors;
    c.gpr[0] = c.lr;
    let (take, dest, len) = match COMMAND {
        TICKET => {
            c.gpr[0] = fd as u32;
            (fd < 0, 0x801d_64d4, 40)
        }
        DIRECTORY => {
            c.gpr[9] = f.sp + 32;
            c.gpr[6] = fd as u32;
            (fd < 0, 0x801d_6678, 44)
        }
        TITLE => {
            c.gpr[31] = c.gpr[3];
            c.gpr[4] = fd as u32;
            (fd < 0, 0x801d_671c, 48)
        }
        CONSUMPTION => {
            c.gpr[0] = fd as u32;
            c.gpr[9] = f.sp + 32;
            c.gpr[10] = f.sp + 64;
            c.gpr[31] = c.gpr[6];
            (fd >= 0, 0x801d_67c0, 56)
        }
        _ => unreachable!(),
    };
    branch(c, fd.cmp(&0), take, dest, len)
}
fn pointer<const R: usize, const CLEAR: usize, const NEXT: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let arg = c.gpr[R];
    c.gpr[CLEAR] = 0;
    branch(c, arg.cmp(&0), arg != 0, NEXT, 12)
}
fn aligned<const R: usize, const YES: bool, const NEXT: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let bits = c.gpr[R] & 31;
    c.gpr[0] = bits;
    branch(c, bits.cmp(&0), (bits == 0) == YES, NEXT, 8)
}

struct Descriptor {
    buffer: u32,
    size: u32,
}
impl Descriptor {
    fn write(self, m: &mut Mem, dest: u32) {
        m.write_u32(dest, self.buffer).unwrap();
        m.write_u32(dest + 4, self.size).unwrap();
    }
}
struct TitleId {
    high: u32,
    low: u32,
}
impl TitleId {
    fn write(self, m: &mut Mem, dest: u32) {
        m.write_u32(dest + 4, self.low).unwrap();
        m.write_u32(dest, self.high).unwrap();
    }
}
fn ticket(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[1].wrapping_add(240), c.gpr[3])?;
    let order = c.gpr[3].cmp(&c.gpr[5]);
    branch(c, order, !order.is_eq(), 0x801d_6508, 12)
}
fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[1].wrapping_add(244), c.gpr[5])?;
    Some(0x801d_6510)
}
fn request(c: &mut Cpu, fd: u32, command: u32, size: u32, resume: u32) -> Option<u32> {
    c.gpr[0] = size;
    c.gpr[3] = fd;
    c.gpr[4] = command;
    c.gpr[5] = u32::from(command != TITLE);
    c.gpr[6] = if command == CONSUMPTION { 2 } else { 1 };
    call(c, IOCTLV, c.pc + resume)
}
// The handle is sampled between the address store and its length store.
fn last<const COMMAND: u32, const OFF: u32, const REG: usize, const SIZE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let dest = c.gpr[1].wrapping_add(OFF);
    let addr = slot(c);
    m.ram(dest, 8)?;
    m.ram(addr, 4)?;
    m.write_u32(dest, c.gpr[REG]).unwrap();
    let fd = word(m, addr).unwrap();
    m.write_u32(dest + 4, SIZE).unwrap();
    request(c, fd, COMMAND, SIZE, 32)
}
fn view(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    last::<TICKET, 248, 4, 216>(c, m)
}
fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    last::<CONSUMPTION, 256, 10, 4>(c, m)
}
fn header(c: &Cpu, m: &mut Mem, len: usize) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(32);
    let dest = c.gpr[1].wrapping_add(240);
    m.ram(addr, 8)?;
    m.ram(dest, len)?;
    TitleId {
        high: c.gpr[3],
        low: c.gpr[4],
    }
    .write(m, addr);
    Some(dest)
}
fn directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = header(c, m, 16)?;
    m.write_u32(dest + 8, c.gpr[5]).unwrap();
    Descriptor {
        buffer: c.gpr[9],
        size: 8,
    }
    .write(m, dest);
    m.write_u32(dest + 12, 30).unwrap();
    c.gpr[8] = 8;
    request(c, c.gpr[6], DIRECTORY, 30, 52)
}
fn title(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[1].wrapping_add(240);
    m.ram(dest, 8)?;
    Descriptor {
        buffer: c.gpr[1].wrapping_add(32),
        size: 8,
    }
    .write(m, dest);
    request(c, c.gpr[4], TITLE, 8, 36)
}
fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    branch(c, result.cmp(&0), result != 0, 0x801d_6760, 8)
}
fn consumption(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = header(c, m, 8)?;
    Descriptor {
        buffer: c.gpr[9],
        size: 8,
    }
    .write(m, dest);
    c.gpr[0] = 0;
    c.gpr[8] = 8;
    let arg = c.gpr[5];
    branch(c, arg.cmp(&0), arg != 0, 0x801d_67fc, 32)
}
fn unused(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[1].wrapping_add(248);
    m.ram(dest, 8)?;
    Descriptor {
        buffer: c.gpr[0],
        size: c.gpr[0],
    }
    .write(m, dest);
    Some(0x801d_6810)
}
fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = word(m, c.gpr[1])?;
    let lr = word(m, top.wrapping_add(4))?;
    c.gpr[10] = top;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = top;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{decline, NoIo};
    use super::*;
    const BASE: u32 = 0x8002_0200;
    const END: u32 = 0x8180_0000;
    #[test]
    fn all_stack_alignments_keep_the_original_top() {
        let mut m = Mem::new(Box::new(NoIo));
        for offset in 0..32 {
            let mut c = Cpu::new();
            c.gpr[1] = BASE + offset;
            c.gpr[13] = BASE + 0x6020 + 64;
            c.lr = 0x1237;
            assert_eq!(frame::<DIRECTORY>(&mut c, &mut m), Some(44));
            assert_eq!(c.gpr[7] & 31, 16);
            assert_eq!(c.gpr[1], BASE - 288);
            assert_eq!(restore(&mut c, &mut m), Some(0x1234));
            assert_eq!(c.gpr[1], BASE + offset);
        }
    }
    #[test]
    fn partial_alias_rejects_unmapped_back_chain_before_storing() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[1] = BASE;
        c.gpr[31] = (BASE - 1) | 0x4000_0000;
        m.write_u32(BASE, BASE + 128).unwrap();
        m.write_u32(BASE + 32, 0xffff_ffff).unwrap();
        m.write_u32(BASE + 36, 0x8000_0000).unwrap();
        assert!(m.ram(0xffff_ff80, 4).is_none());
        m.track_writes();
        decline(output::<true>, &mut c, &mut m);
        assert_eq!(word(&m, BASE), Some(BASE + 128));
    }
    #[test]
    fn partial_alias_into_mapped_ram_is_valid() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[1] = BASE;
        c.gpr[31] = (BASE + 1) | 0x4000_0000;
        m.write_u32(BASE, BASE + 128).unwrap();
        m.write_u32(BASE + 32, 0xffff_ffff).unwrap();
        m.write_u32(0x8100_0003, 0x1237).unwrap();
        assert_eq!(output::<true>(&mut c, &mut m), Some(0x1234));
        assert_eq!(c.gpr[1], 0x80ff_ffff);
    }
    #[test]
    fn redirected_result_reloads_saved_registers() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[1] = BASE;
        c.gpr[31] = BASE | 0x4000_0000;
        m.write_u32(BASE + 64, BASE + 128).unwrap();
        m.write_u32(BASE + 124, 42).unwrap();
        m.write_u32(BASE + 132, 0x1003).unwrap();
        assert_eq!(output::<false>(&mut c, &mut m), Some(0x1000));
        assert_eq!(c.gpr[31], 42);
        assert_eq!(c.gpr[1], BASE + 128);
    }
    #[test]
    fn vector_failure_keeps_header_untouched() {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        let mut c = Cpu::new();
        c.gpr[1] = END - 255;
        decline(directory, &mut c, &mut m);
        c.gpr[1] = END - 247;
        decline(consumption, &mut c, &mut m);
    }
    #[test]
    fn descriptor_handle_reloads_between_stores() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[1] = BASE;
        c.gpr[4] = 128;
        c.gpr[13] = (BASE + 248 + 0x6020) | 0x4000_0000;
        assert_eq!(view(&mut c, &mut m), Some(IOCTLV));
        assert_eq!(c.gpr[3], 128);
        assert_eq!(word(&m, BASE + 252), Some(216));
    }
}
// An output can overwrite the back chain, even through a different RAM
// mirror. Predict its final bytes before allowing either store.
fn return_frame(m: &Mem, sp: u32, dest: u32, bytes: &[u8]) -> Option<u32> {
    let chain = m.ram(sp, 4)?;
    let out = m.ram(dest, bytes.len())?;
    let mut raw: [u8; 4] = chain.try_into().ok()?;
    for (i, b) in chain.iter().enumerate() {
        if let Some(index) = out.iter().position(|v| std::ptr::eq(v, b)) {
            raw[i] = bytes[index];
        }
    }
    let top = u32::from_be_bytes(raw);
    m.ram(top.wrapping_sub(4), 12)?;
    Some(top)
}
fn output<const ID: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let dst = c.gpr[31];
    let top = if ID {
        let id = TitleId {
            high: word(m, sp.wrapping_add(32))?,
            low: word(m, sp.wrapping_add(36))?,
        };
        let bytes = ((u64::from(id.high) << 32) | u64::from(id.low)).to_be_bytes();
        let top = return_frame(m, sp, dst, &bytes)?;
        c.gpr[4] = id.low;
        id.write(m, dst);
        top
    } else {
        let count = word(m, sp.wrapping_add(64))?;
        let top = return_frame(m, sp, dst, &count.to_be_bytes())?;
        m.write_u32(dst, count).unwrap();
        top
    };
    c.gpr[31] = word(m, top - 4).unwrap();
    let lr = word(m, top + 4).unwrap();
    c.gpr[10] = top;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = top;
    Some(lr & !3)
}
