//! Encoder gamma curve and format record. Stack writes may affect later reads.
use super::*;

struct Coefficient {
    high: u8,
    low: u8,
}
impl Coefficient {
    fn read(m: &Mem, addr: u32) -> Self {
        let [high, low] = half(m, addr).unwrap().to_be_bytes();
        Self {
            high,
            low: low & 0xc0,
        }
    }
    fn publish(self, c: &mut Cpu, m: &mut Mem, dest: u32, last: bool) {
        m.write_u8(dest, self.high).unwrap();
        if last {
            c.gpr[6] = self.high.into();
            c.gpr[0] = self.low.into();
        } else {
            m.write_u8(dest + 1, self.low).unwrap();
        }
    }
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    m.ram(src, 13)?;
    push::<48, 32>(c, m)?;
    let dest = c.gpr[1] + 8;
    m.write_u8(dest, 16).unwrap();
    for i in (0..12).step_by(2) {
        let [hi, lo] = half(m, src + i).unwrap().to_be_bytes();
        m.write_u8(dest + i + 2, lo).unwrap();
        m.write_u8(dest + i + 1, hi).unwrap();
    }
    c.gpr[0] = byte(m, src + 12).unwrap();
    c.gpr[4] = dest;
    c.gpr[5] = 34;
    Some(c.pc + 128)
}
pub(super) fn middle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3].wrapping_add(13);
    let dest = c.gpr[1].wrapping_add(21);
    m.ram(src, 15)?;
    m.ram(dest, 14)?;
    m.write_u8(dest, c.gpr[0] as u8).unwrap();
    for i in 0..6 {
        let b = byte(m, src + i).unwrap();
        m.write_u8(dest + 1 + i, b as u8).unwrap();
    }
    for i in (0..8).step_by(2) {
        Coefficient::read(m, src + 7 + i).publish(c, m, dest + 7 + i, i == 6);
    }
    Some(c.pc + 128)
}
pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3].wrapping_add(28);
    let dest = c.gpr[1].wrapping_add(35);
    m.ram(src, 6)?;
    m.ram(dest, 7)?;
    m.write_u8(dest, c.gpr[0] as u8).unwrap();
    for i in (0..6).step_by(2) {
        Coefficient::read(m, src + i).publish(c, m, dest + 1 + i, i == 4);
    }
    m.write_u8(dest + 6, c.gpr[0] as u8).unwrap();
    c.gpr[3] = 0xe0;
    call(c, 0x801b_e860, c.pc + 72)
}

const FORMAT: u32 = 0x8038_fb60;

// The first byte is published before fetching the eight-byte lookahead.
// Preserve this order even when the stack points back into the table.
pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[1].wrapping_add(56);
    m.ram(dest, 11)?;
    let mut fields = [0u8; 17];
    fields[0] = byte(m, FORMAT)? as u8;
    m.write_u8(dest + 1, fields[0]).unwrap();
    fields[1..9].copy_from_slice(m.ram(FORMAT + 1, 8).unwrap());
    m.write_u8(dest + 2, fields[1]).unwrap();
    for i in 9..17 {
        fields[i] = byte(m, FORMAT + i as u32).unwrap() as u8;
        m.write_u8(dest + i as u32 - 6, fields[i - 7]).unwrap();
    }
    c.gpr[29] = FORMAT;
    c.gpr[28] = 0x40;
    c.gpr[31] = fields[9].into();
    for i in 0..6 {
        c.gpr[12 - i] = fields[10 + i].into();
    }
    c.gpr[30] = fields[16].into();
    c.gpr[4] = dest;
    c.gpr[3] = 0xe0;
    c.gpr[5] = 27;
    Some(c.pc + 128)
}
pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[29].wrapping_add(17);
    let dest = c.gpr[1].wrapping_add(56);
    m.ram(src, 9)?;
    m.ram(dest, 27)?;
    let mut tail = [0u8; 9];
    for (i, field) in tail.iter_mut().enumerate() {
        *field = byte(m, src + i as u32).unwrap() as u8;
        if i < 6 {
            m.write_u8(dest + 11 + i as u32, c.gpr[12 - i] as u8)
                .unwrap();
        }
    }
    m.write_u8(dest, c.gpr[28] as u8).unwrap();
    m.write_u8(dest + 17, c.gpr[30] as u8).unwrap();
    for (i, reg) in [31, 12, 11, 10, 9, 8, 7, 6, 0].into_iter().enumerate() {
        c.gpr[reg] = tail[i].into();
        m.write_u8(dest + 18 + i as u32, tail[i]).unwrap();
    }
    call(c, 0x801b_e860, c.pc + 108)
}
