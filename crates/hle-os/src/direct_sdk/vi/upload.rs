//! Scan-out shadow masks and frame publication.
use super::*;

const HIGH: u32 = 0x4e78;
const LOW: u32 = 0x4e74;
struct Pending {
    high: u32,
    low: u32,
}
impl Pending {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        Some(Self {
            high: get(c, m, HIGH)?,
            low: get(c, m, LOW)?,
        })
    }
    fn clear(&mut self, c: &mut Cpu, m: &mut Mem) {
        let high = !c.gpr[3];
        let low = !c.gpr[4];
        self.low &= low;
        self.high &= high;
        write(c, m, LOW, self.low);
        write(c, m, HIGH, self.high);
        c.gpr[5] = high;
        c.gpr[4] = low;
    }
}

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[30];
    c.gpr[31] = u32::MAX;
    c.gpr[27] = DEVICE;
    Some(0x801b_be74)
}
pub(super) fn index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mask = Pending::read(c, m)?;
    let bit = mask.high.leading_zeros();
    c.gpr[0] = mask.low & c.gpr[31];
    c.gpr[3] = mask.low;
    c.gpr[4] = bit;
    branch(c, bit.cmp(&32), bit == 32, 0x801b_be2c, 24)
}
pub(super) fn submit<const LOW_HALF: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = if LOW_HALF {
        32 + c.gpr[0].leading_zeros()
    } else {
        c.gpr[4]
    };
    let off = index << 1;
    let value = half(m, c.gpr[26].wrapping_add(off))?;
    let base = c.gpr[27].wrapping_add(0x2000);
    let dst = base.wrapping_add(off);
    if base != VI || index >= 64 {
        m.ram(dst, 2)?;
    }
    m.write_u16(dst, value).unwrap();
    c.gpr[0] = value.into();
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    c.gpr[5] = 63u32.wrapping_sub(index);
    carry(c, index <= 63);
    call(c, 0x802d_d1ec, 0x801b_be54)
}
pub(super) fn pending<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut mask = Pending::read(c, m)?;
    if CLEAR {
        mask.clear(c, m);
    }
    let active = mask.high | mask.low;
    c.gpr[0] = active;
    c.gpr[3] = mask.low;
    compare(c, (active as i32).cmp(&0));
    Some(if active == 0 {
        0x801b_be84
    } else {
        0x801b_be10
    })
}
struct ScanOut {
    buffer: u32,
    timing: u32,
    format: u32,
}
pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let display = c.gpr[30].wrapping_add(0xf0);
    let next = ScanOut {
        buffer: get(c, m, 0x4e54)?,
        timing: word(m, display.wrapping_add(84))?,
        format: word(m, display.wrapping_add(40))?,
    };
    check_words(c, m, &[0x4e80, 0x4e4c, 0x4e50, 0x4e58])?;
    write(c, m, 0x4e80, 0);
    write(c, m, 0x4e4c, next.timing);
    write(c, m, 0x4e50, next.format);
    write(c, m, 0x4e58, next.buffer);
    c.gpr[0] = next.buffer;
    c.gpr[3] = next.format;
    c.gpr[4] = next.timing;
    c.gpr[5] = 0;
    c.gpr[6] = 1;
    Some(0x801b_beb4)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x4e18), 0)?;
    c.gpr[0] = 0;
    call(c, 0x801b_b920, c.pc + 12)
}
