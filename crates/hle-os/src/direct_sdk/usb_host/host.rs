//! Controller packet dispatch and receive transport initialization.
use super::*;

const RECEIVE: u32 = 0x803c_dda8;
const TRANSPORT: u32 = 0x4b00;

struct Packet {
    base: u32,
    kind: u16,
    offset: u16,
}
impl Packet {
    fn read(m: &Mem, base: u32) -> Option<Self> {
        Some(Self {
            base,
            kind: half(m, base)?,
            offset: half(m, base.wrapping_add(4))?,
        })
    }
    fn data(&self) -> u32 {
        self.base.wrapping_add(self.offset as u32).wrapping_add(8)
    }
}
pub(super) fn packet(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = Packet::read(m, c.gpr[4])?;
    c.gpr[5] = packet.kind.into();
    c.gpr[27] = packet.base;
    c.gpr[0] = packet.offset.into();
    c.gpr[6] = packet.data();
    c.gpr[3] = c.gpr[6].wrapping_sub(8);
    branch(
        c,
        packet.kind.cmp(&0x2100),
        packet.kind != 0x2100,
        0x801f_8bf8,
        28,
    )
}
pub(super) fn acl(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = 2;
    Some(0x801f_8c14)
}
pub(super) fn kind<const TYPE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5];
    branch(c, value.cmp(&TYPE), value != TYPE, TARGET, 8)
}
pub(super) fn control(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = 0;
    let value = c.gpr[5];
    branch(c, value.cmp(&0x2100), value != 0x2100, 0x801f_8d38, 12)
}
pub(super) fn threshold(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = half(m, c.gpr[4].wrapping_add(2))?;
    let max = half(m, 0x803d_16ce)?;
    c.gpr[3] = HIGH;
    c.gpr[4] = len.into();
    c.gpr[30] = 0x803d_1650;
    c.gpr[0] = max.into();
    branch(c, len.cmp(&max), len <= max, 0x801f_8d38, 24)
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = half(m, c.gpr[27].wrapping_add(2))?.into();
    c.gpr[4] = c.gpr[6];
    c.gpr[3] = c.gpr[28];
    c.gpr[6] = c.gpr[27];
    call(c, 0x801f_9840, c.pc + 20)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(RECEIVE + 18, 15)?;
    for off in [30, 26, 27, 28] {
        m.write_u8(RECEIVE + off, 0).unwrap();
    }
    m.write_u8(RECEIVE + 31, c.gpr[3] as u8).unwrap();
    m.write_u8(RECEIVE + 32, c.gpr[4] as u8).unwrap();
    m.write_u16(RECEIVE + 18, c.gpr[5] as u16).unwrap();
    c.gpr[6] = RECEIVE;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let config = c.gpr[3];
    m.ram(config, 4)?;
    m.ram(RECEIVE + 30, 2)?;
    push::<32, 32>(c, m)?;
    let sp = c.gpr[1];
    // The source may be a mirror of the just-created stack frame.
    m.write_u8(sp + 19, 0).unwrap();
    let first = half(m, config).unwrap();
    m.write_u16(sp + 12, first).unwrap();
    let queue = byte(m, RECEIVE + 31).unwrap();
    let second = half(m, config + 2).unwrap();
    m.write_u16(sp + 14, second).unwrap();
    m.write_u16(sp + 16, queue as u16).unwrap();
    m.write_u8(RECEIVE + 30, 2).unwrap();
    c.gpr[0] = 2;
    c.gpr[5] = RECEIVE;
    c.gpr[4] = queue;
    c.gpr[6] = second.into();
    c.gpr[3] = sp + 8;
    call(c, 0x801f_9490, c.pc + 68)
}
pub(super) fn open(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x801f_8800;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801f_96a0, c.pc + 16)
}
pub(super) fn success<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = finish::<SIZE>(c, m)?;
    c.gpr[3] = 1;
    Some(target)
}
pub(super) fn forward(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[5] = HIGH;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = RECEIVE;
    call(c, 0x801f_8bc0, c.pc + 28)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x14a78;
    Some(c.lr & !3)
}
pub(super) fn message(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[13].wrapping_sub(TRANSPORT);
    m.ram(slot, 4)?;
    m.ram(c.gpr[3], 2)?;
    m.write_u16(c.gpr[3], c.gpr[4] as u16).unwrap();
    let table = word(m, slot).unwrap();
    c.gpr[4] = table;
    branch(c, (table as i32).cmp(&0), table == 0, 0x801f_9b6c, 16)
}
pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[4].wrapping_add(12))?;
    c.gpr[12] = target;
    c.ctr = target;
    Some(target & !3)
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[13].wrapping_sub(TRANSPORT);
    m.ram(slot, 4)?;
    push::<16, 32>(c, m)?;
    let table = word(m, slot).unwrap();
    c.gpr[3] = table;
    branch(c, (table as i32).cmp(&0), table == 0, 0x801f_9bc4, 24)
}
pub(super) fn entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[3])?;
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, 0x801f_9ba8, 12)
}
pub(super) fn initialize(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    c.gpr[4] = 1;
    c.gpr[5] = 0x800;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 20)
}
pub(super) fn task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, c.gpr[13].wrapping_sub(TRANSPORT))?;
    let target = word(m, table.wrapping_add(4))?;
    c.gpr[3] = table;
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, 0x801f_9bc4, 16)
}
pub(super) fn launch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4afc))?;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 12)
}
pub(super) fn enqueue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[3];
    c.gpr[3] = 2;
    c.gpr[4] = 0;
    Some(0x801f_7400)
}
pub(super) fn stack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x8021_879c, c.pc + 16)
}
pub(super) fn fiber(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x803d_1620;
    c.gpr[3] = 0x801f_9fa0;
    Some(0x801a_cf20)
}
