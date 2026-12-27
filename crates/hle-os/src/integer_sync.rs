//! Checked E1 integer paths. Validate the executed code, RAM aliases and
//! branch polls before committing stores.

use super::ram_alarm_cancel::{reserve_span, word};
use super::ram_message::RamMessage;
use super::{interrupts, ram_thread_wake, threads, AccountedLeaf, System, Version, OS_EXIT_THREAD};
use guest_cpu::{MSR_EE, MSR_FP, MSR_FP_FORCE, XER_CA};
use std::ops::Range;

pub(super) const GKI_DISABLE: u32 = 0x801f_8760;
pub(super) const GKI_ENABLE: u32 = 0x801f_8730;
pub(super) const LOCK: u32 = 0x801b_2e60;
pub(super) const UNLOCK: u32 = 0x801b_2f40;
pub(super) const AX_SERVICE: u32 = 0x801a_25c0;
pub(super) const SEND: u32 = 0x801b_23f0;
pub(super) const RECEIVE: u32 = 0x801b_24c0;
pub(super) const READ_MBOX: u32 = 0x801f_75c0;
pub(super) const FREEBUF: u32 = 0x801f_7240;
const GET_TASK: u32 = 0x801f_8720;
const TASK_TWO_HEADS: u32 = 0x803c_dbc8;
const POOLS: u32 = 0x803c_dca8;
const AX_RETURN: u32 = 0x801a_2af0;
const DEPTH: u32 = 0x803a_52c8;
const MASKS: u32 = DEPTH + 4;
// The first buffer pool starts at 0x803a531c.
const MASK_END: u32 = 0x803a_531c;
const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const GET_THREAD: u32 = 0x801b_4b30;
const WAKE_THREAD: u32 = 0x801b_5d80;
const EMPTY_QUEUE: u32 = 0x801b_5e38;

// Live E1 instruction signatures. The nonempty wake loop is never entered.
#[rustfmt::skip]
const PUSH: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x4bfb89d5, 0x3ca0803a, 0x880552c8, 0x388552c8,
    0x5400103a, 0x7c840214, 0x90640004, 0x886552c8, 0x38030001, 0x980552c8, 0x80010014,
    0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const POP: &[u32] = &[
    0x3ca0803a, 0x888552c8, 0x386552c8, 0x3804ffff, 0x980552c8, 0x540015ba, 0x7c630214,
    0x80630004, 0x4bfb8a30,
];
#[rustfmt::skip]
const ACQUIRE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x93810010,
    0x7c7c1b78, 0x4bffe2c1, 0x7c7d1b78, 0x48001ca9, 0x7c7e1b78, 0x3be00000, 0x801c0008,
    0x2c000000, 0x40820040, 0x807c000c, 0x93dc0008, 0x38030001, 0x901c000c, 0x807e02f8,
    0x2c030000, 0x4082000c, 0x939e02f4, 0x48000008, 0x93830010, 0x38000000, 0x907c0014,
    0x901c0010, 0x939e02f8, 0x4800003c, 0x7c00f040, 0x40820014, 0x807c000c, 0x38030001,
    0x901c000c, 0x48000024, 0x939e02f0, 0x807c0008, 0x809e02d0, 0x48001f51, 0x7f83e378,
    0x48002d89, 0x93fe02f0, 0x4bffff84, 0x7fa3eb78, 0x4bffe269, 0x80010024, 0x83e1001c,
    0x83c10018, 0x83a10014, 0x83810010, 0x7c0803a6, 0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const RELEASE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x7c7d1b78,
    0x4bffe1e5, 0x7c7f1b78, 0x48001bcd, 0x801d0008, 0x7c7e1b78, 0x7c001840, 0x40820070,
    0x801d000c, 0x3400ffff, 0x901d000c, 0x40820060, 0x809d0010, 0x80bd0014, 0x2c040000,
    0x4082000c, 0x90a302f8, 0x48000008, 0x90a40014, 0x2c050000, 0x4082000c, 0x908302f4,
    0x48000008, 0x90850010, 0x38000000, 0x901d0008, 0x808302d0, 0x800302d4, 0x7c040000,
    0x40800010, 0x7fc3f378, 0x48001c8d, 0x907e02d0, 0x7fa3eb78, 0x48002da1, 0x7fe3fb78,
    0x4bffe199, 0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x7c0803a6, 0x38210020,
    0x4e800020,
];
#[rustfmt::skip]
const CURRENT: &[u32] = &[
    0x3c608000, 0x806300e4, 0x4e800020,
];
#[rustfmt::skip]
const WAKE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x93c10008, 0x7c7e1b78, 0x4bffb3a9,
    0x3ca08039, 0x7c7f1b78, 0x38a5ec50, 0x38c00000, 0x38600001, 0x48000088,
];
#[rustfmt::skip]
const WAKE_TAIL: &[u32] = &[
    0x811e0000, 0x2c080000, 0x4082ff78, 0x800db084, 0x2c000000, 0x4182000c, 0x38600000,
    0x4bfff04d, 0x7fe3fb78, 0x4bffb325, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6,
    0x38210010, 0x4e800020,
];

// __AXServiceVPB with no dirty fields jumps over every outbound copy.
#[rustfmt::skip]
const AX_CLEAN: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x3bc30028, 0x93a10014,
    0x93810010, 0x7c7c1b78, 0x80adaf98, 0x808daf88, 0x38050001, 0x900daf98, 0x80030018,
    0x83a3001c, 0x1c000140, 0x2c1d0000, 0x7fe40214, 0x40820028, 0xa01f0010, 0xb01e0010,
    0xa01f006a, 0xb01e006a, 0xa01f007a, 0xb01e007a, 0xa01f007c, 0xb01e007c, 0x480004c4,
];
#[rustfmt::skip]
const AX_EPILOGUE: &[u32] = &[
    0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x83810010, 0x7c0803a6, 0x38210020, 0x4e800020,
];

// E1 message and GKI bodies, including the branches to the declined paths.
#[rustfmt::skip]
const SEND_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x7cbf2b78, 0x93c10018, 0x93a10014,
    0x7c9d2378, 0x93810010, 0x7c7c1b78, 0x4bffed29, 0x7c7e1b78, 0x57ff07fe, 0x48000024,
    0x2c1f0000, 0x40820014, 0x7fc3f378, 0x4bffed4d, 0x38600000, 0x4800005c, 0x7f83e378,
    0x4800384d, 0x809c001c, 0x80dc0014, 0x7c062000, 0x4081ffd4, 0x801c0018, 0x387c0008,
    0x80bc0010, 0x7c802214, 0x7c0433d6, 0x7c0031d6, 0x7c002050, 0x5400103a, 0x7fa5012e,
    0x809c001c, 0x38040001, 0x901c001c, 0x480038f9, 0x7fc3f378, 0x4bffecf1, 0x38600001,
    0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x83810010, 0x7c0803a6, 0x38210020,
    0x4e800020,
];
#[rustfmt::skip]
const RECEIVE_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x7c7f1b78, 0x93c10018, 0x7cbe2b78,
    0x93a10014, 0x93810010, 0x7c9c2378, 0x4bffec59, 0x7c7d1b78, 0x57de07fe, 0x48000024,
    0x2c1e0000, 0x40820014, 0x7fa3eb78, 0x4bffec7d, 0x38600000, 0x48000070, 0x387f0008,
    0x4800377d, 0x801f001c, 0x2c000000, 0x4182ffd8, 0x2c1c0000, 0x41820018, 0x801f0018,
    0x807f0010, 0x5400103a, 0x7c03002e, 0x901c0000, 0x809f0018, 0x7fe3fb78, 0x80df0014,
    0x38e40001, 0x809f001c, 0x7ca733d6, 0x3804ffff, 0x901f001c, 0x7c0531d6, 0x7c003850,
    0x901f0018, 0x48003815, 0x7fa3eb78, 0x4bffec0d, 0x38600001, 0x80010024, 0x83e1001c,
    0x83c10018, 0x83a10014, 0x83810010, 0x7c0803a6, 0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const READ_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x7c7d1b78,
    0x48001145, 0x5460063e, 0x7c7f1b78, 0x28000008, 0x3bc00000, 0x4080000c, 0x281d0004,
    0x4180000c, 0x38600000, 0x48000054, 0x4800115d, 0x3c60803a, 0x57e42536, 0x386352c8,
    0x57a515ba, 0x3c030003, 0x7c602214, 0x38c388e0, 0x7c86282e, 0x2c040000, 0x41820020,
    0x80040000, 0x38600000, 0x7c06292e, 0x38000001, 0x3bc40008, 0x90640000, 0x98040006,
    0x480010e5, 0x7fc3f378, 0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x7c0803a6,
    0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const TASK_CODE: &[u32] = &[
    0x38600002, 0x4e800020,
];
#[rustfmt::skip]
const FREE_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x3ca08034, 0x2c030000, 0x90010014, 0x38a573f8, 0x93e1000c,
    0x4182007c, 0x3be3fff8, 0x57e007ff, 0x4182000c, 0x38000000, 0x48000030, 0x881f0004,
    0x28000009, 0x40800020, 0x3c80803a, 0x54002536, 0x388452c8, 0x3c840003, 0x7c840214,
    0xa00489e8, 0x48000008, 0x38000000, 0x7c830214, 0x548007ff, 0x4182000c, 0x38000001,
    0x48000020, 0x3c60ddbb, 0x80840000, 0x3803ddba, 0x7c640050, 0x7c002050, 0x7c600378,
    0x54000ffe, 0x5400063f, 0x4182001c, 0x3c600001, 0x38850030, 0x3803ffff, 0x5403043e,
    0x480014c9, 0x480000b0, 0x881f0006, 0x28000001, 0x4182001c, 0x3c600001, 0x38850048,
    0x3803fffc, 0x5403043e, 0x480014a5, 0x4800008c, 0x881f0004, 0x28000009, 0x4180001c,
    0x3c600001, 0x3885005c, 0x3803fffd, 0x5403043e, 0x48001481, 0x48000068, 0x48001429,
    0x881f0004, 0x3c60803a, 0x386352c8, 0x3c630003, 0x54002036, 0x7c830214, 0x806489e4,
    0x2c030000, 0x4182000c, 0x93e30000, 0x48000008, 0x93e489e0, 0x93e489e4, 0x38600000,
    0x380000f0, 0x907f0000, 0x987f0006, 0x981f0005, 0xa06489ec, 0x2c030000, 0x4182000c,
    0x3803ffff, 0xb00489ec, 0x48001399, 0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010,
    0x4e800020,
];

#[cfg(test)]
pub(super) const CODE: &[(u32, &[u32])] = &[
    (SEND, SEND_CODE),
    (RECEIVE, RECEIVE_CODE),
    (READ_MBOX, READ_CODE),
    (GET_TASK, TASK_CODE),
    (FREEBUF, FREE_CODE),
    (AX_SERVICE, AX_CLEAN),
    (AX_RETURN, AX_EPILOGUE),
    (threads::INSTALL_CONTEXT, threads::INSTALL_CODE),
    (GKI_DISABLE, PUSH),
    (GKI_ENABLE, POP),
    (LOCK, ACQUIRE),
    (UNLOCK, RELEASE),
    (DISABLE, &interrupts::DISABLE),
    (RESTORE, &interrupts::RESTORE),
    (GET_THREAD, CURRENT),
    (WAKE_THREAD, WAKE),
    (EMPTY_QUEUE, WAKE_TAIL),
];

impl System {
    fn sync_code(&self, protected: &mut Vec<Range<usize>>, pc: u32, words: &[u32]) -> Option<()> {
        let size = words.len() * 4;
        reserve_span(&self.mem, protected, pc, size as u32)?;
        if self.interpreter_observes_body(pc, pc + size as u32 - 4)
            || self.gx_trace_sites.contains(&pc)
            || !self
                .mem
                .ram(pc, size)?
                .as_chunks::<4>()
                .0
                .iter()
                .copied()
                .map(u32::from_be_bytes)
                .eq(words.iter().copied())
        {
            return None;
        }
        Some(())
    }

    /// Both successful transfers call OSWakeupThread even with an empty list.
    /// Its scheduler hint, saved registers and nested interrupt pair still matter.
    fn direct_message(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        let receive = pc == RECEIVE;
        let ee = u32::from(self.cpu.msr & MSR_EE != 0);
        let output = receive && self.cpu.gpr[4] != 0;
        let cycles = 93 + 5 * u64::from(output) + u64::from(ee);
        if self.cpu.cycles.saturating_add(cycles) >= end {
            return None;
        }
        let (op, code, wake_lr) = if receive {
            (RamMessage::Receive, RECEIVE_CODE, 0x801b_2570)
        } else {
            (RamMessage::Send, SEND_CODE, 0x801b_248c)
        };
        self.sync_code(protected, pc, code)?;
        self.sync_code(protected, DISABLE, &interrupts::DISABLE)?;
        self.sync_code(protected, RESTORE, &interrupts::RESTORE)?;
        self.sync_code(protected, WAKE_THREAD, WAKE)?;
        self.sync_code(protected, EMPTY_QUEUE, WAKE_TAIL)?;
        let sp = self.cpu.gpr[1];
        let frame = sp.checked_sub(0x20)?;
        reserve_span(&self.mem, protected, frame.checked_sub(16)?, 0x38)?;
        let stores = op.direct_stores(&self.mem, &self.cpu.gpr, protected)?;
        let flag = self.cpu.gpr[5] & 1;
        let (r31, r30) = if receive {
            // r7 retains first + 1 before the division reduces it modulo capacity.
            self.cpu.gpr[7] = word(&self.mem, self.cpu.gpr[3] + 0x18)? + 1;
            (self.cpu.gpr[3], flag)
        } else {
            (flag, ee)
        };

        self.mem.write_u32(frame, sp).unwrap();
        self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
        for reg in 28..32 {
            self.mem
                .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                .unwrap();
        }
        for (addr, value) in stores.into_iter().flatten() {
            self.mem.write_u32(addr, value).unwrap();
        }
        self.mem.write_u32(frame - 16, frame).unwrap();
        self.mem.write_u32(frame + 4, wake_lr).unwrap();
        self.mem.write_u32(frame - 4, r31).unwrap();
        self.mem.write_u32(frame - 8, r30).unwrap();
        self.cpu.gpr[0] = self.cpu.lr;
        self.cpu.gpr[3] = 1;
        self.cpu.gpr[6] = 0;
        self.cpu.gpr[8] = 0;
        Some((cycles, pc + code.len() as u32 * 4 - 4, 5))
    }

    /// Both GKI operations push a zero interrupt mask and pop it before
    /// returning. Keep the nested frame and mask slot visible in guest RAM.
    fn direct_gki_buffer(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        let read = pc == READ_MBOX;
        let arg = self.cpu.gpr[3];
        let sp = self.cpu.gpr[1];
        let (code, size, disable_lr) = if read {
            if arg >= 4 {
                return None;
            }
            self.sync_code(protected, GET_TASK, TASK_CODE)?;
            (READ_CODE, 0x20, 0x801f_7608)
        } else {
            (FREE_CODE, 0x10, 0x801f_733c)
        };
        self.sync_code(protected, pc, code)?;
        self.sync_code(protected, GKI_DISABLE, PUSH)?;
        self.sync_code(protected, GKI_ENABLE, POP)?;
        self.sync_code(protected, DISABLE, &interrupts::DISABLE)?;
        self.sync_code(protected, RESTORE, &interrupts::RESTORE)?;
        let frame = sp.checked_sub(size)?;
        reserve_span(&self.mem, protected, frame.checked_sub(16)?, size + 24)?;
        reserve_span(&self.mem, protected, DEPTH, MASK_END - DEPTH)?;
        let depth = self.mem.ram(DEPTH, 1)?[0];
        let mask = MASKS + 4 * u32::from(depth);
        if mask >= MASK_END {
            return None;
        }

        let enter = |system: &mut System| {
            system.mem.write_u32(frame, sp).unwrap();
            system.mem.write_u32(sp + 4, system.cpu.lr).unwrap();
            system.mem.write_u32(sp - 4, system.cpu.gpr[31]).unwrap();
            if read {
                system.mem.write_u32(sp - 8, system.cpu.gpr[30]).unwrap();
                system.mem.write_u32(sp - 12, system.cpu.gpr[29]).unwrap();
            }
            system.mem.write_u32(frame - 16, frame).unwrap();
            system.mem.write_u32(frame + 4, disable_lr).unwrap();
            system.mem.write_u32(mask, 0).unwrap();
            system.mem.write_u8(DEPTH, depth + 1).unwrap();
        };
        let cycles = if read {
            // The verified GKI_get_taskid returns 2. No tail update, even
            // when removing the last element of the mailbox.
            let slot = TASK_TWO_HEADS + 4 * arg;
            reserve_span(&self.mem, protected, slot, 4)?;
            let block = word(&self.mem, slot)?;
            let cycles = if block == 0 { 75 } else { 82 };
            if self.cpu.cycles.saturating_add(cycles) >= end {
                return None;
            }
            let next = if block != 0 {
                reserve_span(&self.mem, protected, block, 8)?;
                word(&self.mem, block)?
            } else {
                0
            };
            enter(self);
            if block != 0 {
                self.mem.write_u32(slot, next).unwrap();
                self.mem.write_u32(block, 0).unwrap();
                self.mem.write_u8(block + 6, 1).unwrap();
            }
            self.cpu.gpr[3] = if block == 0 { 0 } else { block + 8 };
            self.cpu.gpr[6] = TASK_TWO_HEADS;
            cycles
        } else {
            let block = arg.checked_sub(8)?;
            let header = self.mem.ram(block, 8)?;
            let pool = header[4];
            if pool >= 9 || header[6] != 1 || block == 0 {
                return None;
            }
            let record = POOLS + 16 * u32::from(pool);
            reserve_span(&self.mem, protected, record, 16)?;
            let size = self.mem.read_u16(record + 8).ok()?;
            let guard = arg.checked_add(u32::from(size))?;
            reserve_span(&self.mem, protected, block, u32::from(size) + 12)?;
            if guard & 3 != 0 || word(&self.mem, guard)? != 0xddba_ddba {
                return None;
            }
            let head = word(&self.mem, record)?;
            let tail = word(&self.mem, record + 4)?;
            if (head == 0) != (tail == 0) {
                return None;
            }
            if tail != 0 {
                reserve_span(&self.mem, protected, tail, 8)?;
                if word(&self.mem, tail)? != 0 {
                    return None;
                }
            }
            let used = self.mem.read_u16(record + 12).ok()?;
            let cycles = 103 + u64::from(tail != 0) + 2 * u64::from(used != 0);
            if self.cpu.cycles.saturating_add(cycles) >= end {
                return None;
            }
            enter(self);
            self.mem
                .write_u32(if tail == 0 { record } else { tail }, block)
                .unwrap();
            self.mem.write_u32(record + 4, block).unwrap();
            self.mem.write_u32(block, 0).unwrap();
            self.mem.write_u8(block + 6, 0).unwrap();
            self.mem.write_u8(block + 5, 0xf0).unwrap();
            if used != 0 {
                self.mem.write_u16(record + 12, used - 1).unwrap();
            }
            cycles
        };
        self.mem.write_u8(DEPTH, depth).unwrap();
        self.cpu.gpr[0] = self.cpu.lr;
        Some((
            cycles,
            pc + code.len() as u32 * 4 - 4,
            if read { 4 } else { 3 },
        ))
    }

    pub(super) fn try_direct_sync(&mut self, pc: u32) -> Option<()> {
        if !self.in_native
            || !self.direct.nest
            || !self.direct.integer_leaves
            || self.version != Version::E1
            || self.cpu.msr & MSR_FP_FORCE != 0
            || (!matches!(pc, SEND | RECEIVE) && self.cpu.msr & (MSR_FP | MSR_EE) != 0)
            || self.cpu.lr == OS_EXIT_THREAD.0
            || self.cpu.lr & !3 == 0
        {
            return None;
        }
        let end = self.slices.borrow().end;
        if pc == threads::INSTALL_CONTEXT {
            if self.interpreter_observes_body(pc, pc + threads::CONTEXT_INSTALL_BOUND)
                || self.gx_trace_sites.contains(&pc)
            {
                return None;
            }
            let AccountedLeaf::Retired(cycles) =
                threads::run_e1_context_install(&mut self.cpu, &mut self.mem, end)
            else {
                return None;
            };
            self.steps += cycles;
            self.direct.calls += 1;
            return Some(());
        }
        let mut protected = Vec::with_capacity(12);
        reserve_span(&self.mem, &mut protected, self.cpu.lr & !3, 4)?;
        if matches!(pc, SEND | RECEIVE | READ_MBOX | FREEBUF) {
            reserve_span(&self.mem, &mut protected, super::CURRENT_THREAD, 4)?;
        }
        let sp = self.cpu.gpr[1];
        let (cycles, blr, calls) = match pc {
            SEND | RECEIVE => self.direct_message(pc, end, &mut protected)?,
            READ_MBOX | FREEBUF => self.direct_gki_buffer(pc, end, &mut protected)?,
            AX_SERVICE => {
                let cycles = (AX_CLEAN.len() + AX_EPILOGUE.len()) as u64;
                let voice = self.cpu.gpr[3];
                if self.cpu.cycles.saturating_add(cycles) >= end
                    || voice == 0
                    || word(&self.mem, voice.checked_add(0x1c)?)? != 0
                    || self.native_body(AX_RETURN).is_some()
                {
                    return None;
                }
                self.sync_code(&mut protected, pc, AX_CLEAN)?;
                self.sync_code(&mut protected, AX_RETURN, AX_EPILOGUE)?;
                let frame = sp.checked_sub(0x20)?;
                let counter = self.cpu.gpr[13].checked_sub(0x5068)?;
                let table_ptr = self.cpu.gpr[13].checked_sub(0x5078)?;
                for (addr, len) in [(frame, 0x28), (counter, 4), (table_ptr, 4), (voice, 0xa6)] {
                    reserve_span(&self.mem, &mut protected, addr, len)?;
                }
                let table = word(&self.mem, table_ptr)?;
                if table == 0 {
                    return None;
                }
                let index = word(&self.mem, voice + 0x18)?;
                let source = table.checked_add(index.checked_mul(0x140)?)?;
                reserve_span(&self.mem, &mut protected, source, 0x7e)?;
                let count = word(&self.mem, counter)?;

                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in 28..32 {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                self.mem.write_u32(counter, count.wrapping_add(1)).unwrap();
                for offset in [0x10, 0x6a, 0x7a, 0x7c] {
                    let value = self.mem.read_u16(source + offset).unwrap();
                    self.mem.write_u16(voice + 0x28 + offset, value).unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[4] = table;
                self.cpu.gpr[5] = count;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (cycles, AX_RETURN + 0x1c, 0)
            }
            GKI_DISABLE | GKI_ENABLE => {
                let push = pc == GKI_DISABLE;
                let cycles = if push { 22 } else { 16 };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                self.sync_code(&mut protected, pc, if push { PUSH } else { POP })?;
                reserve_span(&self.mem, &mut protected, DEPTH, MASK_END - DEPTH)?;
                let depth = u32::from(self.mem.ram(DEPTH, 1)?[0]);
                let index = if push { depth } else { depth.checked_sub(1)? };
                let slot = MASKS + 4 * index;
                if slot >= MASK_END {
                    return None;
                }
                if push {
                    self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                    let frame = sp.checked_sub(0x10)?;
                    reserve_span(&self.mem, &mut protected, frame, 0x18)?;
                    self.mem.write_u32(frame, sp).unwrap();
                    self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                    self.mem.write_u32(slot, 0).unwrap();
                    self.mem.write_u8(DEPTH, (depth + 1) as u8).unwrap();
                    self.cpu.gpr[0] = self.cpu.lr;
                    self.cpu.gpr[3] = depth;
                    self.cpu.gpr[4] = slot - 4;
                    self.cpu.gpr[5] = DEPTH & 0xffff_0000;
                    (cycles, GKI_DISABLE + 0x40, 1)
                } else {
                    self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                    if word(&self.mem, slot)? != 0 {
                        return None;
                    }
                    self.mem.write_u8(DEPTH, index as u8).unwrap();
                    self.cpu.gpr[0] = index * 4;
                    (cycles, RESTORE + 0x20, 0)
                }
            }
            LOCK | UNLOCK => {
                let lock = pc == LOCK;
                self.sync_code(&mut protected, pc, if lock { ACQUIRE } else { RELEASE })?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, GET_THREAD, CURRENT)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                let frame = sp.checked_sub(0x20)?;
                reserve_span(&self.mem, &mut protected, frame, 0x28)?;
                let (stores, cycles, wake) = ram_thread_wake::direct_mutex_stores(
                    &self.mem,
                    &self.cpu,
                    &mut protected,
                    lock,
                )?;
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                if wake {
                    self.sync_code(&mut protected, WAKE_THREAD, WAKE)?;
                    self.sync_code(&mut protected, EMPTY_QUEUE, WAKE_TAIL)?;
                    reserve_span(&self.mem, &mut protected, frame.checked_sub(16)?, 16)?;
                    // OSWakeupThread saves the caller's r31 (old EE) and r30.
                    self.mem.write_u32(frame - 16, frame).unwrap();
                    self.mem.write_u32(frame + 4, UNLOCK + 0xa4).unwrap();
                    self.mem.write_u32(frame - 4, 0).unwrap();
                    self.mem.write_u32(frame - 8, self.direct.thread).unwrap();
                    self.cpu.gpr[6] = 0;
                    self.cpu.gpr[8] = 0;
                }
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in (if lock { 28 } else { 29 })..32 {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                for store in stores {
                    store.apply(&mut self.mem);
                }
                self.cpu.gpr[0] = self.cpu.lr;
                if !lock {
                    self.cpu.xer |= XER_CA; // addic. r0,r0,-1 on a positive count
                }
                (
                    cycles,
                    if lock { LOCK + 0xd8 } else { UNLOCK + 0xc4 },
                    if wake { 6 } else { 3 },
                )
            }
            _ => return None,
        };
        // The final OSRestoreInterrupts sees EE masked. Message transfers
        // return 1 and GKI_read_mbox returns the payload after the restore.
        if !matches!(pc, GKI_DISABLE | AX_SERVICE) {
            if !matches!(pc, READ_MBOX | SEND | RECEIVE) {
                self.cpu.gpr[3] = 0;
            }
            self.cpu.gpr[4] = self.cpu.msr & !MSR_EE;
            self.cpu.gpr[5] = self.cpu.msr;
            let cr0 = if self.cpu.msr & MSR_EE == 0 { 2 } else { 4 };
            self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((cr0 | (self.cpu.xer >> 31)) << 28);
        }
        self.cpu.calls += calls;
        self.cpu.cycles += cycles;
        self.cpu.finish_native_leaf(blr);
        self.steps += cycles;
        self.direct.calls += 1;
        Some(())
    }
}
