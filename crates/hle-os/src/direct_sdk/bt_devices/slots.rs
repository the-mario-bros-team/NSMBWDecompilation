//! Initialize HID device slots and the reverse handle map.
use super::*;
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    m.write_u8(c.gpr[1] + 8, 6).unwrap();
    c.gpr[0] = 6;
    c.gpr[29] = c.gpr[3];
    call(c, 0x8020_fdcc, c.pc + 40)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = HIGH;
    c.gpr[4] = 0;
    c.gpr[3] = HID;
    c.gpr[5] = 0x230;
    call(c, ZERO, c.pc + 20)
}
pub(super) fn config(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = hh::enable_mask(m, c.gpr[29])?;
    c.gpr[3] = c.gpr[13].wrapping_sub(0x5d60);
    call(c, 0x8021_040c, c.pc + 12)
}
pub(super) fn bind(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801f_f308;
    call(c, 0x8020_fe10, c.pc + 12)
}
pub(super) fn enabled(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[3] & 255;
    c.gpr[0] = code;
    branch(c, code.cmp(&0), code != 0, 0x801f_df94, 8)
}
struct Slots {
    records: u32,
    handles: u32,
    state: u8,
    invalid: u8,
    unused: u8,
    indices: [u8; 8],
}
impl Slots {
    fn new(base: u32, index: u32, values: [u8; 3]) -> Self {
        let first = index & 255;
        Self {
            records: base.wrapping_add(first * 32),
            handles: base.wrapping_add(first),
            state: values[0],
            invalid: values[1],
            unused: values[2],
            indices: std::array::from_fn(|i| (first + i as u32) as u8),
        }
    }
    fn addresses(&self, slot: usize) -> [u32; 4] {
        let p = self.records.wrapping_add(slot as u32 * 32);
        [
            p.wrapping_add(44),
            p.wrapping_add(38),
            p.wrapping_add(34),
            self.handles.wrapping_add(0x214 + slot as u32),
        ]
    }
    fn validate(&self, m: &Mem, fields: std::ops::Range<usize>) -> Option<()> {
        for i in fields {
            m.ram(self.addresses(i / 4)[i % 4], 1)?;
        }
        Some(())
    }
    fn write(&self, m: &mut Mem, fields: std::ops::Range<usize>) {
        for slot in fields.start / 4..fields.end.div_ceil(4) {
            let start = fields.start.saturating_sub(slot * 4);
            let end = (fields.end - slot * 4).min(4);
            let p = self.records.wrapping_add(16 + slot as u32 * 32);
            if start < 3 {
                host::initialize(
                    m,
                    p,
                    start..end.min(3),
                    self.indices[slot],
                    self.state,
                    self.invalid,
                );
            }
            if end == 4 {
                host::bind(m, self.addresses(slot)[3], self.unused).unwrap();
            }
        }
    }
    fn advance(&self, c: &mut Cpu, index: u32) {
        for (i, reg) in [8, 7, 6, 5, 4, 3, 0].into_iter().enumerate() {
            c.gpr[reg] = index.wrapping_add(1 + i as u32);
        }
        c.gpr[31] = self.records;
        c.gpr[30] = self.handles;
        c.gpr[29] = index.wrapping_add(8);
    }
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x1948);
    let callback = hh::enable_callback(m, c.gpr[29])?;
    let field = c.gpr[1].wrapping_add(8);
    let slots = Slots::new(base, 0, [1, 255, 16]);
    slots.validate(m, 0..9)?;
    m.ram(field, 1)?;
    host::enable(m, base, callback)?;
    m.write_u8(field, 0).unwrap();
    slots.write(m, 0..9);
    c.gpr[12] = base;
    c.gpr[11] = 1;
    c.gpr[10] = 255;
    c.gpr[9] = 16;
    c.ctr = 2;
    slots.advance(c, 0);
    Some(c.pc + 128)
}
pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[29];
    let slots = Slots::new(
        c.gpr[12],
        index,
        [c.gpr[11] as u8, c.gpr[10] as u8, c.gpr[9] as u8],
    );
    slots.validate(m, 0..20)?;
    slots.write(m, 0..20);
    slots.advance(c, index);
    Some(c.pc + 128)
}
pub(super) fn tail<const START: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slots = Slots {
        records: c.gpr[31],
        handles: c.gpr[30],
        state: c.gpr[11] as u8,
        invalid: c.gpr[10] as u8,
        unused: c.gpr[9] as u8,
        indices: [0, 0, 7, 6, 5, 4, 3, 0].map(|r| c.gpr[r] as u8),
    };
    slots.validate(m, START..32)?;
    slots.write(m, START..32);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { 0x801f_df94 } else { 0x801f_dee0 })
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = host::callback(m, HID)?;
    c.gpr[5] = HID;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = 0;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 28)
}
