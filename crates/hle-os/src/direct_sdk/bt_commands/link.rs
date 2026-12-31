//! Build controller commands without retaining a borrow across a guest call.
use super::*;

pub(super) const SEND: u32 = 0x8020_ac78;

pub(super) fn allocate<const SIZE: u32, const FIRST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    push::<SIZE, FIRST>(c, m)?;
    c.gpr.copy_within(3..3 + (32 - FIRST), FIRST);
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 20 + (32 - FIRST) as u32 * 8)
}

pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3] as i32;
    branch(c, p.cmp(&0), p != 0, c.pc + 16, 8)
}

pub(super) fn success<const SIZE: u32, const FIRST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let dest = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = 1;
    Some(dest)
}

// The buffer header is big endian, the embedded HCI opcode is little endian.
pub(super) struct Command {
    pub(super) opcode: u16,
    pub(super) length: u8,
}

impl Command {
    /// Check the bytes touched in this block and return the first payload address.
    ///
    /// # Original
    /// E1 command headers at 0x8020CFE8 and 0x8020E630.
    ///
    /// # Confidence
    /// The name command declares 248 bytes before any payload copies run.
    pub(super) fn start(self, m: &mut Mem, p: u32, checked_payload: usize) -> Option<u32> {
        m.ram(p, 11 + checked_payload)?;
        m.write_u16(p + 2, 3 + self.length as u16).unwrap();
        m.write_u16(p + 4, 0).unwrap();
        let [lo, hi] = self.opcode.to_le_bytes();
        m.write_u8(p + 8, lo).unwrap();
        m.write_u8(p + 9, hi).unwrap();
        m.write_u8(p + 10, self.length).unwrap();
        Some(p + 11)
    }

    /// Write the header and the complete parameter list in packet order.
    ///
    /// # Original
    /// E1 fixed controller commands at 0x8020D624 and 0x8020E9F0.
    ///
    /// # Confidence
    /// Checked against single stepping with watched guest memory.
    pub(super) fn emit(self, m: &mut Mem, p: u32, params: &[u8]) -> Option<()> {
        let out = self.start(m, p, params.len())?;
        for (i, &b) in params.iter().enumerate() {
            m.write_u8(out + i as u32, b).unwrap();
        }
        Some(())
    }
}

// Device addresses may overlap the outgoing packet through a RAM mirror.
// Read each byte only when needed, after the preceding writes.
pub(super) fn reverse(m: &mut Mem, src: u32, out: u32, n: u32) -> u32 {
    let mut last = 0;
    for i in 0..n {
        last = byte(m, src + (n - 1 - i)).unwrap();
        m.write_u8(out + i, last as u8).unwrap();
    }
    last
}

pub(super) fn address<const CODE: u32, const GROUP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    m.ram(src, 6)?;
    let out = Command {
        opcode: (GROUP << 8 | CODE) as u16,
        length: 7,
    }
    .start(m, c.gpr[3], 7)?;
    c.gpr[0] = reverse(m, src, out, 6);
    m.write_u8(out + 6, c.gpr[5] as u8).unwrap();
    c.gpr[6..10].copy_from_slice(&[GROUP, CODE, 0, 10]);
    Some(SEND)
}

pub(super) fn signed_high(c: &mut Cpu, x: u32) -> u32 {
    c.xer &= !guest_cpu::XER_CA;
    if (x as i32) < 0 && x & 255 != 0 {
        c.xer |= guest_cpu::XER_CA;
    }
    ((x as i32) >> 8) as u32
}

pub(super) fn pair<const CODE: u32, const GROUP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = c.gpr[30];
    let [a, b] = (handle as u16).to_le_bytes();
    let [lo, hi] = (c.gpr[31] as u16).to_le_bytes();
    Command {
        opcode: (GROUP << 8 | CODE) as u16,
        length: 4,
    }
    .emit(m, c.gpr[3], &[a, b, lo, hi])?;
    c.gpr[0] = hi.into();
    c.gpr[4] = signed_high(c, handle);
    c.gpr[5] = 4;
    if GROUP == 4 {
        c.gpr[6] = CODE;
        call(c, SEND, c.pc + 64)
    } else {
        c.gpr[6] = GROUP;
        c.gpr[7] = CODE;
        call(c, SEND, c.pc + 68)
    }
}

pub(super) fn handle<const CODE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bytes = (c.gpr[31] as u16).to_le_bytes();
    Command {
        opcode: 0x400 | CODE as u16,
        length: 2,
    }
    .emit(m, c.gpr[3], &bytes)?;
    c.gpr[0] = bytes[1].into();
    c.gpr[4..7].copy_from_slice(&[2, 4, CODE]);
    call(c, SEND, c.pc + 56)
}

pub(super) fn name_request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[28];
    m.ram(src, 6)?;
    let out = Command {
        opcode: 0x419,
        length: 10,
    }
    .start(m, c.gpr[3], 10)?;
    c.gpr[4] = reverse(m, src, out, 6);
    let [lo, hi] = (c.gpr[31] as u16).to_le_bytes();
    for (i, b) in [c.gpr[29] as u8, c.gpr[30] as u8, lo, hi]
        .into_iter()
        .enumerate()
    {
        m.write_u8(out + 6 + i as u32, b).unwrap();
    }
    c.gpr[0] = hi.into();
    c.gpr[5] = 4;
    c.gpr[6] = 25;
    call(c, SEND, c.pc + 112)
}

pub(super) fn sniff_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(4..9, 27);
    let p = c.gpr[3] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8020_dd2c, 28)
}

pub(super) fn sniff(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = Command {
        opcode: 0x803,
        length: 10,
    }
    .start(m, c.gpr[3], 10)?;
    for i in 0..5 {
        let value = c.gpr[27 + i];
        let [lo, hi] = (value as u16).to_le_bytes();
        m.write_u8(out + i as u32 * 2, lo).unwrap();
        m.write_u8(out + i as u32 * 2 + 1, hi).unwrap();
        if i == 4 {
            c.gpr[0] = hi.into();
        } else {
            c.gpr[7 - i] = signed_high(c, value);
        }
    }
    c.gpr[8] = 10;
    c.gpr[9] = 8;
    call(c, SEND, c.pc + 104)
}

pub(super) fn sniff_done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}
