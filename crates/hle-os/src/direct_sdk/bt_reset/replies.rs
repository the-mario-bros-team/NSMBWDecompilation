//! HCI buffer and local version replies. Decode fields at the point
//! they are consumed, since a previous store can alias a later field.
use super::*;
const HCI: u32 = 0x803d_1650;
pub(super) fn start<const VERSION: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 1)?;
    push::<16, 32>(c, m)?;
    let status = byte(m, p).unwrap();
    c.gpr[0] = status;
    if VERSION {
        c.gpr[5] = BTM;
        branch(c, status.cmp(&0), status != 0, 0x8020_2fb0, 32)
    } else {
        branch(c, status.cmp(&0), status != 0, 0x8020_2ee8, 24)
    }
}

struct ReplyWord {
    high: u8,
    low: u8,
}
impl ReplyWord {
    fn read(m: &Mem, p: u32) -> Self {
        Self {
            high: byte(m, p + 1).unwrap() as u8,
            low: byte(m, p).unwrap() as u8,
        }
    }
    fn value(&self) -> u16 {
        u16::from_le_bytes([self.low, self.high])
    }
}
pub(super) fn buffers(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 6)?;
    m.ram(HCI + 0x7c, 4)?;
    let size = ReplyWord::read(m, p + 1).value();
    m.write_u16(HCI + 0x7c, size).unwrap();
    let count = ReplyWord::read(m, p + 4);
    let limit = u32::from(size) + 4;
    m.write_u16(HCI + 0x7e, limit as u16).unwrap();
    c.gpr[0] = limit;
    c.gpr[6] = HCI;
    c.gpr[4] = count.high.into();
    c.gpr[5] = count.low.into();
    c.gpr[3] = count.value().into();
    call(c, 0x8021_544c, c.pc + 64)
}
pub(super) fn host(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3..7].copy_from_slice(&[0x69b, 30, 20, 10]);
    call(c, 0x8020_e9ac, c.pc + 20)
}
pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x64e, 2)?;
    Phase {
        state: 3,
        retries: 4,
    }
    .write(m, BTM);
    c.gpr[3] = BTM;
    c.gpr[0] = 4;
    c.gpr[4] = 3;
    Some(0x8020_2f18)
}
pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let dst = c.gpr[5].wrapping_add(0x636);
    m.ram(p, 9)?;
    m.ram(dst, 10)?;
    m.ram(BTM + 0x64e, 2)?;
    let hci = byte(m, p + 1)?;
    crate::direct_sdk::bt_host::native::set_version(m, c.gpr[5], hci as u8).unwrap();
    let revision = ReplyWord::read(m, p + 2);
    m.write_u16(dst + 2, revision.value()).unwrap();
    let lmp = byte(m, p + 4).unwrap();
    m.write_u8(dst + 4, lmp as u8).unwrap();
    let manufacturer = ReplyWord::read(m, p + 5);
    m.write_u16(dst + 6, manufacturer.value()).unwrap();
    let subversion = ReplyWord::read(m, p + 7);
    m.write_u16(dst + 8, subversion.value()).unwrap();
    Phase {
        state: 4,
        retries: 4,
    }
    .write(m, BTM);
    c.gpr[0] = 4;
    c.gpr[4] = manufacturer.low.into();
    c.gpr[3] = BTM;
    Some(0x8020_2fdc)
}
