//! Video encoder requests in the caller's stack frame.
use super::*;

const SEND: u32 = 0x801b_e860;
const FLAGS: u32 = 0x4e08;

struct Packet<const N: usize> {
    addr: u32,
    bytes: [u8; N],
}
impl<const N: usize> Packet<N> {
    fn send(self, c: &mut Cpu, m: &mut Mem, next: u32) -> Option<u32> {
        m.ram(self.addr, N)?;
        for (i, b) in self.bytes.into_iter().enumerate() {
            m.write_u8(self.addr + i as u32, b).unwrap();
        }
        c.gpr[3] = 0xe0;
        c.gpr[4] = self.addr;
        c.gpr[5] = N as u32;
        call(c, SEND, c.pc + next)
    }
}

pub(super) fn delay(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, 0x801b_e480, c.pc + 8)
}
pub(super) fn boot<const FRAME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if FRAME {
        push::<16, 32>(c, m)?;
    }
    let tv = word(m, BOOT).unwrap();
    c.gpr[4] = 0x8000_0000;
    c.gpr[0] = tv;
    branch(
        c,
        tv.cmp(&1),
        tv == 1,
        if FRAME { 0x801b_edd8 } else { 0x801c_00b8 },
        if FRAME { 28 } else { 16 },
    )
}
pub(super) fn format<const ID: u32, const NEXT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let tv = c.gpr[0];
    branch(c, tv.cmp(&ID), tv == ID, NEXT, 8)
}
pub(super) fn clear<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x4df4), 0)?;
    c.gpr[R] = 0;
    Some(c.pc + 20)
}
pub(super) fn yuv<const R: usize, const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = ((c.gpr[3] & 255) << 5) | c.gpr[R];
    let packet = Packet {
        addr: c.gpr[1].wrapping_add(OFF),
        bytes: [1, mode as u8],
    };
    let target = packet.send(c, m, 36)?;
    c.gpr[0] = mode;
    Some(target)
}
pub(super) fn filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let addr = c.gpr[1] + 8;
    m.write_u8(addr + 1, c.gpr[3] as u8).unwrap();
    m.write_u8(addr, 0x6e).unwrap();
    c.gpr[0] = 0x6e;
    c.gpr[3] = 0xe0;
    c.gpr[4] = addr;
    c.gpr[5] = 2;
    call(c, SEND, c.pc + 40)
}

struct Signalling {
    first: u8,
    second: u8,
    third: u8,
    fourth: u8,
}
impl Signalling {
    fn read(m: &Mem, addr: u32) -> Self {
        let [first, second, third, fourth] = m.ram(addr, 4).unwrap().try_into().unwrap();
        Self {
            first,
            second,
            third,
            fourth,
        }
    }
    fn wide(self) -> [u8; 2] {
        [
            (self.first & 15) | (self.second << 4),
            (self.third & 7) | ((self.fourth & 7) << 3),
        ]
    }
    fn caption(self) -> [u8; 4] {
        [self.first, self.second, self.third, self.fourth].map(|x| x & 127)
    }
}
pub(super) fn signal<const CAPTION: bool, const RESET: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let addr = sda(c, if CAPTION { 0x60e5 } else { 0x60e9 });
    m.ram(addr, 4)?;
    let dest = if RESET {
        let out = c.gpr[1].wrapping_add(if CAPTION { 48 } else { 36 });
        m.ram(out, if CAPTION { 5 } else { 3 })?;
        let flags = get(c, m, FLAGS)?;
        for i in 0..4 {
            m.write_u8(addr + i, 0).unwrap();
        }
        write(c, m, FLAGS, flags | if CAPTION { 4 } else { 2 });
        out
    } else {
        push::<16, 32>(c, m)?;
        c.gpr[1] + 8
    };
    // Read after frame creation: the saved link and input can alias.
    let fields = Signalling::read(m, addr);
    if CAPTION {
        let [a, b, d, e] = fields.caption();
        c.gpr[9] = 0x7a;
        c.gpr[8] = a.into();
        c.gpr[7] = b.into();
        c.gpr[6] = d.into();
        c.gpr[0] = e.into();
        Packet {
            addr: dest,
            bytes: [0x7a, a, b, d, e],
        }
        .send(c, m, if RESET { 104 } else { 84 })
    } else {
        c.gpr[6] = fields.second.into();
        let [a, b] = fields.wide();
        c.gpr[7] = 8;
        c.gpr[0] = b.into();
        m.write_u8(dest + 1, a).unwrap();
        m.write_u8(dest, 8).unwrap();
        m.write_u8(dest + 2, b).unwrap();
        c.gpr[3] = 0xe0;
        c.gpr[4] = dest;
        c.gpr[5] = 3;
        call(c, SEND, c.pc + if RESET { 96 } else { 76 })
    }
}
pub(super) fn dirty<const OFF: u32, const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = byte(m, sda(c, OFF))?;
    c.gpr[0] = b;
    branch(c, b.cmp(&0), b != 0, NEXT, 12)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<112, 28>(c, m)?;
    c.gpr[0] = 0x6a;
    c.gpr[28] = 1;
    Packet {
        addr: c.gpr[1] + 32,
        bytes: [0x6a, 1],
    }
    .send(c, m, 60)
}
pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = Packet {
        addr: c.gpr[1].wrapping_add(28),
        bytes: [0x65, c.gpr[28] as u8],
    };
    let next = packet.send(c, m, 28)?;
    c.gpr[0] = 0x65;
    Some(next)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = Packet {
        addr: c.gpr[1].wrapping_add(20),
        bytes: [0, 0],
    }
    .send(c, m, 28)?;
    c.gpr[28] = 0;
    Some(next)
}
pub(super) fn gains(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = Packet {
        addr: c.gpr[1].wrapping_add(44),
        bytes: [0x71, 0x8e, 0x8e],
    }
    .send(c, m, 36)?;
    c.gpr[0] = 0x8e;
    Some(next)
}
pub(super) fn pair<const OFF: u32, const ID: u8, const VALUE: u8>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next = Packet {
        addr: c.gpr[1].wrapping_add(OFF),
        bytes: [ID, VALUE],
    }
    .send(c, m, 32)?;
    c.gpr[0] = VALUE.into();
    Some(next)
}
pub(super) fn blank(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(40);
    let src = sda(c, 0x60ec);
    m.ram(addr, 3)?;
    m.ram(src, 3)?;
    let b = c.gpr[28] as u8;
    for i in 0..3 {
        m.write_u8(src + i, b).unwrap();
    }
    c.gpr[0] = 5;
    Packet {
        addr,
        bytes: [5, b, b],
    }
    .send(c, m, 44)
}
pub(super) fn gamma(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8034_0714;
    call(c, 0x801b_fd40, c.pc + 16)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 120)?;
    store(m, sda(c, 0x4e04), 0)?;
    pop::<112, 28>(c, m)
}
