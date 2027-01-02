//! Checked E1 integer paths. Validate the executed code, RAM aliases and
//! branch polls before committing stores.

use super::ram_alarm_cancel::{reserve_span, word};
use super::ram_message::RamMessage;
use super::{integer_copy, MEMCPY, MEMCPY_END};
use super::{interrupts, ram_thread_wake, threads, AccountedLeaf, System, Version, OS_EXIT_THREAD};
use guest_cpu::{MSR_EE, MSR_FP, MSR_FP_FORCE, XER_CA};
use std::ops::Range;

pub(super) const GKI_DISABLE: u32 = 0x801f_8760;
pub(super) const OS_GET_TIME: u32 = 0x801b_5fb0;
const TIME_BASE_ENTRY: u32 = 0x801b_5f80;
const CLOCK_OFFSET: u32 = 0x8000_30d8;
#[rustfmt::skip]
const READ_TIME_BASE: &[u32] = &[
    0x7c6d42e6, 0x7c8c42e6, 0x7cad42e6, 0x7c032800, 0x4082fff0, 0x4e800020,
];
#[rustfmt::skip]
const OS_GET_TIME_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x4bffb179, 0x7c7f1b78,
    0x4bffffb1, 0x3cc08000, 0x80a630dc, 0x800630d8, 0x7fa52014, 0x7fc01914, 0x7fe3fb78, 0x4bffb195,
    0x7fa4eb78, 0x7fc3f378, 0x83e1001c, 0x83c10018, 0x83a10014, 0x80010024, 0x7c0803a6, 0x38210020,
    0x4e800020,
];
pub(super) const WUD_UPDATE_SC: u32 = 0x801f_63b0;
#[rustfmt::skip]
const WUD_UPDATE_SC_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x880db4e4, 0x2c000000, 0x41820028, 0x3c60803a, 0x386339d8,
    0x4bfe7131, 0x2c030000, 0x41820014, 0x38600000, 0x4bfe6891, 0x38000000, 0x980db4e4, 0x80010014,
    0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const AX_AUX_A: u32 = 0x801a_0ca0;
#[rustfmt::skip]
const AX_AUX_A_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x7c7f1b78, 0x93c10008, 0x7c9e2378, 0x48010485,
    0x2c1f0000, 0x93edaec0, 0x7c7f1b78, 0x93cdaeb4, 0x40820014, 0x386daecc, 0x38800001, 0x38a00003,
    0x4be639d5, 0x7fe3fb78, 0x48010499, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010,
    0x4e800020,
];
pub(super) const AX_AUX_B: u32 = 0x801a_0d10;
#[rustfmt::skip]
const AX_AUX_B_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x7c7f1b78, 0x93c10008, 0x7c9e2378, 0x48010415,
    0x2c1f0000, 0x93edaebc, 0x7c7f1b78, 0x93cdaeb0, 0x40820014, 0x386daec8, 0x38800001, 0x38a00003,
    0x4be63965, 0x7fe3fb78, 0x48010429, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010,
    0x4e800020,
];
pub(super) const AX_AUX_C: u32 = 0x801a_0d80;
#[rustfmt::skip]
const AX_AUX_C_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x7c7f1b78, 0x93c10008, 0x7c9e2378, 0x480103a5,
    0x2c1f0000, 0x93edaeb8, 0x7c7f1b78, 0x93cdaeac, 0x40820014, 0x386daec4, 0x38800001, 0x38a00003,
    0x4be638f5, 0x7fe3fb78, 0x480103b9, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010,
    0x4e800020,
];
pub(super) const DVD_FIRST: u32 = 0x801c_fc20;
#[rustfmt::skip]
const DVD_FIRST_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x4bfe1511, 0x3c808039, 0x38000004, 0x388458b0,
    0x7c0903a6, 0x60000000, 0x83e40000, 0x7c1f2040, 0x41820010, 0x4bfe152d, 0x7fe3fb78, 0x48000014,
    0x38840008, 0x4200ffe4, 0x4bfe1519, 0x38600000, 0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010,
    0x4e800020,
];
pub(super) const DVD_POP: u32 = 0x801c_fb20;
#[rustfmt::skip]
const DVD_POP_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x4bfe1611, 0x3c808039, 0x38000004, 0x3be00000,
    0x388458b0, 0x7c0903a6, 0x80040000, 0x7c002040, 0x41820048, 0x4bfe162d, 0x4bfe15e9, 0x3c808039,
    0x57e01838, 0x388458b0, 0x7fe4002e, 0x7ca40214, 0x801f0000, 0x90050000, 0x809f0000, 0x90a40004,
    0x4bfe1601, 0x38000000, 0x901f0000, 0x7fe3fb78, 0x901f0004, 0x48000018, 0x38840008, 0x3bff0001,
    0x4200ffa8, 0x4bfe15dd, 0x38600000, 0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const DVD_UNLINK: u32 = 0x801c_fc90;
#[rustfmt::skip]
const DVD_UNLINK_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x7c7f1b78, 0x4bfe149d, 0x809f0004, 0x80bf0000,
    0x2c040000, 0x4182000c, 0x2c050000, 0x40820010, 0x4bfe14c1, 0x38600000, 0x48000014, 0x90a40000,
    0x90850004, 0x4bfe14ad, 0x38600001, 0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const WUD_BUSY: u32 = 0x801f_51a0;
#[rustfmt::skip]
const WUD_BUSY_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x3fe0803a, 0x3bff3120, 0x4bfbbf89, 0x881f000c,
    0x2c000000, 0x40820034, 0x881f000d, 0x2c000000, 0x40820028, 0x881f000f, 0x28000004, 0x4082001c,
    0x881f0010, 0x28000006, 0x40820010, 0x4bfbbf95, 0x38600000, 0x4800000c, 0x4bfbbf89, 0x38600001,
    0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const AX_VOICE: u32 = 0x801a_3130;
#[rustfmt::skip]
const AX_VOICE_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x7c9f2378, 0x93c10008, 0x7c7e1b78, 0x4800dff5,
    0xa01e0038, 0x7c00f840, 0x4082000c, 0x4800e025, 0x48000028, 0x801e001c, 0x2c1f0000, 0xb3fe0038,
    0x60000004, 0x901e001c, 0x4082000c, 0x38000001, 0x901e0020, 0x4800dffd, 0x80010014, 0x83e1000c,
    0x83c10008, 0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const GX_THREAD: u32 = 0x801c_3760;
#[rustfmt::skip]
const GX_THREAD_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x93c10008, 0x4bfed9cd, 0x83cdb24c, 0x7c7f1b78,
    0x4bff13b1, 0x906db24c, 0x7fe3fb78, 0x4bfed9f5, 0x7fc3f378, 0x83e1000c, 0x83c10008, 0x80010014,
    0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const DVD_WORK: u32 = 0x801c_fbc0;
#[rustfmt::skip]
const DVD_WORK_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x4bfe1575, 0x3c808039, 0x38000004, 0x388458b0, 0x7c0903a6,
    0x80040000, 0x7c002040, 0x41820010, 0x4bfe1595, 0x38600001, 0x48000014, 0x38840008, 0x4200ffe4,
    0x4bfe1581, 0x38600000, 0x80010014, 0x7c0803a6, 0x38210010, 0x4e800020,
];
pub(super) const FRAME_ALLOC: u32 = 0x801d_4c40;
#[rustfmt::skip]
const FRAME_ALLOC_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x2c040000, 0x90010024, 0x93e1001c, 0x7c7f1b78, 0x93c10018,
    0x7c9e2378, 0x93a10014, 0x7cbd2b78, 0x40820008, 0x3bc00001, 0x80030038, 0x389e0003,
    0x549e003a, 0x5400077b, 0x4182000c, 0x38630020, 0x4bfde1d9, 0x2c1d0000, 0x41800054,
    0x807f003c, 0x381dffff, 0x7c0500f8, 0x801f0040, 0x7c9d1a14, 0x3884ffff, 0x7cbd2038,
    0x7fdeea14, 0x7c1e0040, 0x4081000c, 0x3ba00000, 0x4800006c, 0x801f0038, 0x7ca3f050,
    0x540007ff, 0x4182000c, 0x38800000, 0x4be2f9dd, 0x93df003c, 0x4800004c, 0x80bf0040,
    0x201dffff, 0x7c0400f8, 0x801f003c, 0x7c7e2850, 0x7c9d1838, 0x7c1d0040, 0x4080000c,
    0x3ba00000, 0x48000024, 0x801f0038, 0x7cbd2850, 0x540007ff, 0x41820010, 0x7fa3eb78,
    0x38800000, 0x4be2f991, 0x93bf0040, 0x801f0038, 0x5400077b, 0x4182000c, 0x387f0020,
    0x4bfde205, 0x83e1001c, 0x7fa3eb78, 0x83c10018, 0x83a10014, 0x80010024, 0x7c0803a6,
    0x38210020, 0x4e800020,
];
pub(super) const EXP_FREE: u32 = 0x801d_4710;
#[rustfmt::skip]
const EXP_FREE_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x2c040000, 0x90010024, 0x93e1001c, 0x7c9f2378, 0x93c10018,
    0x7c7e1b78, 0x4182008c, 0x80030038, 0x5400077b, 0x4182000c, 0x38630020, 0x4bfde71d,
    0xa01ffff2, 0x38dffff0, 0x387e003c, 0x5400c67e, 0x7c003050, 0x90010008, 0x801ffff4,
    0x7c860214, 0x38040010, 0x9001000c, 0x80bffff8, 0x809ffffc, 0x2c050000, 0x4182000c,
    0x9085000c, 0x48000008, 0x90830008, 0x2c040000, 0x4182000c, 0x90a40008, 0x48000008,
    0x90a3000c, 0x38810008, 0x4bfffa6d, 0x801e0038, 0x5400077b, 0x4182000c, 0x387e0020,
    0x4bfde789, 0x80010024, 0x83e1001c, 0x83c10018, 0x7c0803a6, 0x38210020, 0x4e800020,
];
pub(super) const AX_CALLBACK: u32 = 0x801a_00e0;
#[rustfmt::skip]
const AX_CALLBACK_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x83adae80,
    0x2c1d0000, 0x4182000c, 0x801d0008, 0x900dae80, 0x3fc08038, 0x3be00000, 0x48000054,
    0x801d000c, 0x2c000000, 0x41820034, 0x819d0010, 0x2c0c0000, 0x41820010, 0x7fa3eb78,
    0x7d8903a6, 0x4e800421, 0x7fa3eb78, 0x48000131, 0x801e8c10, 0x901d0000, 0x93be8c10,
    0x93fd000c, 0x83adae80, 0x2c1d0000, 0x4182000c, 0x801d0008, 0x900dae80, 0x2c1d0000,
    0x4082ffac, 0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x7c0803a6, 0x38210020,
    0x4e800020,
];
pub(super) const SC_STATUS: u32 = 0x801d_b8e0;
#[rustfmt::skip]
const SC_STATUS_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x4bfd5849,
    0x8badb3d0, 0x281d0003, 0x408200d4, 0x38000001, 0x980db3d0, 0x4bfd5871, 0x3fe08039,
    0x3bff6140, 0x807f016c, 0x809f017c, 0x4800058d, 0x2c030000, 0x40820040, 0x4bfd5811,
    0x3ca08039, 0x809f016c, 0x38a562e0, 0x7c7d1b78, 0x7c052040, 0x41820010, 0x7ca32b78,
    0x38a04000, 0x4be28a11, 0x38000000, 0x980db3e5, 0x7fa3eb78, 0x4bfd581d, 0x48000064,
    0x4bfd57d5, 0x83ff016c, 0x7c7d1b78, 0x3bc04000, 0x38800000, 0x7fe3fb78, 0x38a04000,
    0x4be28d2d, 0x281e000c, 0x4081002c, 0x7fe3fb78, 0x388da148, 0x38a00004, 0x4be289c5,
    0x387f3ffc, 0x388da150, 0x38a00004, 0x4be289b5, 0x38000008, 0xb01f0006, 0x38000000,
    0x980db3e5, 0x7fa3eb78, 0x4bfd57b9, 0x3ba00000, 0x9badb3d0, 0x48000008, 0x4bfd57a9,
    0x83e1001c, 0x7fa3eb78, 0x83c10018, 0x83a10014, 0x80010024, 0x7c0803a6, 0x38210020,
    0x4e800020,
];
pub(super) const SPEAKER_UPDATE: u32 = 0x8027_0330;
#[rustfmt::skip]
const SPEAKER_UPDATE_CODE: &[u32] = &[
    0x88030005, 0x2c000000, 0x4c820020, 0x8083000c, 0x2c040000, 0x41820008, 0x48000008,
    0x80830010, 0x38000000, 0x9003000c, 0x90030010, 0x48000014, 0x4e800020,
];
pub(super) const SPEAKER_EXEC: u32 = 0x8027_0370;
#[rustfmt::skip]
const SPEAKER_EXEC_CODE: &[u32] = &[
    0x2c040001, 0x41820018, 0x2c040002, 0x41820034, 0x2c040003, 0x41820054, 0x4e800020,
    0x38000001, 0x3ca08027, 0x98030004, 0x38a50720, 0x38800001, 0x98030005, 0x90030008,
    0x80630034, 0x4bf71a74, 0x38c00001, 0x38000003, 0x3ca08027, 0x98c30004, 0x38a50830,
    0x38800004, 0x98c30005, 0x90030008, 0x80630034, 0x4bf71a4c, 0x38c00001, 0x38000005,
    0x3ca08027, 0x98c30004, 0x38a50920, 0x38800000, 0x98c30005, 0x90030008, 0x80630034,
    0x4bf71a24,
];
pub(super) const GKI_ENABLE: u32 = 0x801f_8730;
pub(super) const LOCK: u32 = 0x801b_2e60;
pub(super) const UNLOCK: u32 = 0x801b_2f40;
pub(super) const TRY_LOCK: u32 = 0x801b_3080;
pub(super) const TV_FORMAT: u32 = 0x801b_e010;
const TV_TABLE: u32 = 0x8034_0578;
pub(super) const WPAD_INIT: u32 = 0x801d_fa50;
pub(super) const END_PAD: u32 = 0x800d_08a0;
const WUD_INIT: u32 = 0x801f_3190;
const WUD_EXIT: u32 = 0x801f_3298;
const PAD_END: u32 = 0x8016_f410;
const END_FRAME: u32 = 0x802b_d970;
const FRAME_COUNT: u32 = 0x802b_db10;
pub(super) const AX_SERVICE: u32 = 0x801a_25c0;
pub(super) const SEND: u32 = 0x801b_23f0;
pub(super) const RECEIVE: u32 = 0x801b_24c0;
pub(super) const READ_MBOX: u32 = 0x801f_75c0;
pub(super) const FREEBUF: u32 = 0x801f_7240;
pub(super) const GETBUF: u32 = 0x801f_6fb0;
pub(super) const GETPOOLBUF: u32 = 0x801f_7150;
pub(super) const ENQUEUE: u32 = 0x801f_7670;
pub(super) const DEQUEUE: u32 = 0x801f_78f0;
pub(super) const CANCEL: u32 = 0x801a_b640;
const CANCEL_END: u32 = 0x801a_b73c;
pub(super) const GKI_SEND: u32 = 0x801f_7400;
pub(super) const BTA_SEND: u32 = 0x801f_a850;
pub(super) const USB_LOG: u32 = 0x801e_e9a0;
#[rustfmt::skip]
const USB_LOG_CODE: &[u32] = &[
    0x9421ff80, 0x7c0802a6, 0x90010084, 0x93e1007c, 0x7c7f1b78, 0x40860024, 0xd8210028,
    0xd8410030, 0xd8610038, 0xd8810040, 0xd8a10048, 0xd8c10050, 0xd8e10058, 0xd9010060,
    0x880db4a8, 0x90610008, 0x2c000000, 0x9081000c, 0x90a10010, 0x90c10014, 0x90e10018,
    0x9101001c, 0x91210020, 0x91410024, 0x41820034, 0x386da228, 0x4cc63182, 0x4bf70d25,
    0x38a10088, 0x38010008, 0x3c600100, 0x90610068, 0x38810068, 0x90a1006c, 0x7fe3fb78,
    0x90010070, 0x480f2b31, 0x80010084, 0x83e1007c, 0x7c0803a6, 0x38210080, 0x4e800020,
];
const BTA_SEND_CODE: &[u32] = &[
    0x808da280, 0x3cc0803d, 0x38c616d8, 0x7c651b78, 0x8866007d, 0x88840002, 0x4bffcb98,
];
pub(super) const SEND_EVENT: u32 = 0x801f_8670;
const TASK_READY: u32 = 0x803c_dac8;
const HEADS: u32 = 0x803c_dba8;
const GET_TASK: u32 = 0x801f_8720;
const TASK_TWO_HEADS: u32 = 0x803c_dbc8;
const POOLS: u32 = 0x803c_dca8;
const POOL_MASK: u32 = 0x803c_dd98;
const AX_RETURN: u32 = 0x801a_2af0;
const DEPTH: u32 = 0x803a_52c8;
const MASKS: u32 = DEPTH + 4;
// The first buffer pool starts at 0x803a531c.
const MASK_END: u32 = 0x803a_531c;
const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const GET_THREAD: u32 = 0x801b_4b30;
pub(super) const WAKE_THREAD: u32 = 0x801b_5d80;
const EMPTY_QUEUE: u32 = 0x801b_5e38;

// Only the empty-waiter path of the short wrapper may run on the shadow.
// Exclude the scheduler and the loop that detaches a waiting thread.
pub(super) const SHORT_RECEIVE_SPANS: &[(u32, u32)] = &[
    (RECEIVE, RECEIVE + 42 * 4),
    (DISABLE, DISABLE + 4 * 4),
    (WAKE_THREAD, WAKE_THREAD + 10 * 4),
    (WAKE_THREAD + 47 * 4, WAKE_THREAD + 49 * 4),
    (WAKE_THREAD + 52 * 4, WAKE_THREAD + 59 * 4),
    (RESTORE, RESTORE + 8 * 4),
];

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

#[rustfmt::skip]
const GKI_SEND_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x3ce0803a, 0x3cc08034, 0x90010024, 0x28030008, 0x38e752c8,
    0x38c673f8, 0x93e1001c, 0x7cbf2b78, 0x93c10018, 0x3bc70054, 0x93a10014, 0x7c9d2378,
    0x93810010, 0x7c7c1b78, 0x40800020, 0x28040004, 0x40800018, 0x3c1e0003, 0x7c601a14,
    0x880387ac, 0x2c000000, 0x40820024, 0x3c600001, 0x38860068, 0x3803fffb, 0x5403043e,
    0x48001341, 0x7fe3fb78, 0x4bfffdc9, 0x48000120, 0x3be5fff8, 0x57e007ff, 0x4182000c,
    0x38000000, 0x48000028, 0x881f0004, 0x28000009, 0x40800018, 0x3c670003, 0x54002536,
    0x7c630214, 0xa00389e8, 0x48000008, 0x38000000, 0x7c850214, 0x548007ff, 0x4182000c,
    0x38000001, 0x48000020, 0x3c60ddbb, 0x80840000, 0x3803ddba, 0x7c640050, 0x7c002050,
    0x7c600378, 0x54000ffe, 0x5400063f, 0x4182001c, 0x3c600001, 0x38860080, 0x3803ffff,
    0x5403043e, 0x480012b1, 0x48000098, 0x881f0006, 0x28000001, 0x4182001c, 0x3c600001,
    0x38860098, 0x3803fffa, 0x5403043e, 0x4800128d, 0x48000074, 0x48001235, 0x57842536,
    0x3c1e0003, 0x57a515ba, 0x7c002214, 0x7c602a14, 0x8003888c, 0x2c000000, 0x41820010,
    0x8063890c, 0x93e30000, 0x48000008, 0x93e3888c, 0x3c1e0003, 0x38600000, 0x7c802214,
    0x7c842a14, 0x38000002, 0x93e4890c, 0x907f0000, 0x981f0006, 0x9b9f0005, 0x480011ad,
    0x38000001, 0x7f83e378, 0x7c00e830, 0x5404043e, 0x480010d9, 0x80010024, 0x83e1001c,
    0x83c10018, 0x83a10014, 0x83810010, 0x7c0803a6, 0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const EVENT_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x28030008, 0x90010014, 0x93e1000c, 0x7c9f2378, 0x93c10008,
    0x7c7e1b78, 0x4180000c, 0x38600001, 0x48000064, 0x4bfb8aa5, 0x3ce0803a, 0x57c00dfc,
    0x88a752c8, 0x38c752c8, 0x3c860003, 0x54a5103a, 0x7ca62a14, 0x7c840214, 0x90650004,
    0x886752c8, 0x38030001, 0x980752c8, 0xa0048808, 0x7c00fb78, 0xb0048808, 0x886752c8,
    0x3803ffff, 0x980752c8, 0x540015ba, 0x7c660214, 0x80630004, 0x4bfb8a8d, 0x38600000,
    0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010, 0x4e800020,
];
// Union of the executed dirty-flag tests, copy calls and copybacks.
#[rustfmt::skip]
pub(super) const AX_SHORT: &[(u32, &[u32])] = &[
    (0x801a2630, &[
        0x57a00001, 0x41820018,
    ]),
    (0x801a264c, &[
        0x57a007ff, 0x41820014,
    ]),
    (0x801a2664, &[
        0x57a007bd, 0x4182000c,
    ]),
    (0x801a2674, &[
        0x57a0077b, 0x41820010,
    ]),
    (0x801a2688, &[
        0xa01f0010, 0xb01e0010, 0x57a00739, 0x4182000c,
    ]),
    (0x801a26a0, &[
        0x57a006f7, 0x41820014, 0x387f0014, 0x389e0014, 0x38a00030, 0x4be61cb1, 0x57a00673,
        0x41820018,
    ]),
    (0x801a26d4, &[
        0x57a006b5, 0x41820084,
    ]),
    (0x801a275c, &[
        0x57a00631, 0x41820014, 0x387f0052, 0x389e0052, 0x38a00018, 0x4be61bf5, 0x57a005ad,
        0x41820018,
    ]),
    (0x801a2790, &[
        0x57a005ef, 0x41820014,
    ]),
    (0x801a27a8, &[
        0x57a00469, 0x41820054,
    ]),
    (0x801a2800, &[
        0x57a0056b, 0x41820028,
    ]),
    (0x801a282c, &[
        0xa01f007a, 0xb01e007a, 0xa01f007c, 0xb01e007c, 0x57a00421, 0x41820054,
    ]),
    (0x801a2894, &[
        0x57a0039d, 0x41820018,
    ]),
    (0x801a28b0, &[
        0x57a003df, 0x4182003c,
    ]),
    (0x801a28f0, &[
        0x57a0035b, 0x4182001c,
    ]),
    (0x801a2910, &[
        0x57a002d7, 0x41820018,
    ]),
    (0x801a292c, &[
        0x57a00319, 0x41820024,
    ]),
    (0x801a2954, &[
        0x57a00253, 0x41820030,
    ]),
    (0x801a2988, &[
        0x57a00295, 0x41820054,
    ]),
    (0x801a29e0, &[
        0x57a00211, 0x4182000c,
    ]),
    (0x801a29f0, &[
        0x57a001cf, 0x4182000c,
    ]),
    (0x801a2a00, &[
        0x57a0018d, 0x41820014, 0x387f00da, 0x389e00da, 0x38a00020, 0x4be61951, 0x57a0014b,
        0x41820014, 0x387f00fa, 0x389e00fa, 0x38a00010, 0x4be61939, 0x57a00109, 0x41820014,
        0x387f010a, 0x389e010a, 0x38a0000a, 0x4be61921, 0x57a00085, 0x41820018,
    ]),
    (0x801a2a64, &[
        0x57a00043, 0x41820030,
    ]),
    (0x801a2a98, &[
        0x57a000c7, 0x41820054,
    ]),
];

// E1 GKI entry points and inactive OSCancelAlarm (no list or DEC updates).
#[rustfmt::skip]
const GETBUF_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x3c80803a, 0x2c030000, 0x90010014, 0x388452c8, 0x93e1000c,
    0x93c10008, 0x3bc40054, 0x40820024, 0x3c600001, 0x3c808034, 0x3803fff6, 0x5403043e,
    0x388473f8, 0x480017c5, 0x38600000, 0x48000144, 0x3c9e0003, 0x3be00000, 0x88a48a87,
    0x48000030, 0x57e4063e, 0x3c840003, 0x38048a7e, 0x7c1e00ae, 0x54042036, 0x3c840003,
    0x38048994, 0x7c1e022e, 0x7c030040, 0x40810014, 0x3bff0001, 0x57e0063e, 0x7c002840,
    0x4180ffcc, 0x57e0063e, 0x7c002840, 0x40820024, 0x3c600001, 0x3c808034, 0x3803fff7,
    0x5403043e, 0x38847410, 0x48001751, 0x38600000, 0x480000d0, 0x480016f5, 0x3cde0003,
    0x38a00001, 0x88e68a87, 0x480000a8, 0x57e4063e, 0xa0668a7c, 0x3c840003, 0x38048a7e,
    0x7c9e00ae, 0x7ca02030, 0x7c600039, 0x40820084, 0x54802536, 0x7c860214, 0xa0648998,
    0xa0048996, 0x7c030040, 0x4080006c, 0x83c4898c, 0x801e0000, 0x9004898c, 0x2c000000,
    0x4082000c, 0x38000000, 0x90048990, 0xa0648998, 0x38030001, 0xb0048998, 0x5403043e,
    0xa004899a, 0x7c030040, 0x4081000c, 0xa0048998, 0xb004899a, 0x48001639, 0x48001625,
    0x987e0005, 0x38800001, 0x38000000, 0x387e0008, 0x989e0006, 0x901e0000, 0x981e0007,
    0x4800001c, 0x3bff0001, 0x57e0063e, 0x7c003840, 0x4180ff54, 0x48001601, 0x38600000,
    0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const GETPOOLBUF_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x3c80803a, 0x28030009, 0x90010014, 0x388452c8, 0x93e1000c,
    0x7c7f1b78, 0x93c10008, 0x3bc40054, 0x4180000c, 0x38600000, 0x480000a0, 0x480015dd,
    0x57ff2536, 0x3c1e0003, 0x7c80fa14, 0xa0648998, 0xa0048996, 0x7c030040, 0x4080006c,
    0x83e4898c, 0x801f0000, 0x9004898c, 0x2c000000, 0x4082000c, 0x38000000, 0x90048990,
    0xa0648998, 0x38030001, 0xb0048998, 0x5403043e, 0xa004899a, 0x7c030040, 0x4081000c,
    0xa0048998, 0xb004899a, 0x4800154d, 0x48001539, 0x987f0005, 0x38800001, 0x38000000,
    0x387f0008, 0x989f0006, 0x901f0000, 0x981f0007, 0x48000018, 0x48001525, 0x3c1e0003,
    0x7c60fa14, 0xa0638994, 0x4bfffd95, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6,
    0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const ENQUEUE_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x3be4fff8, 0x57e007ff, 0x93c10018,
    0x7c9e2378, 0x93a10014, 0x7c7d1b78, 0x4182000c, 0x38000000, 0x48000030, 0x881f0004,
    0x28000009, 0x40800020, 0x3c60803a, 0x54002536, 0x386352c8, 0x3c630003, 0x7c630214,
    0xa00389e8, 0x48000008, 0x38000000, 0x7c840214, 0x548007ff, 0x4182000c, 0x38000001,
    0x48000020, 0x3c60ddbb, 0x80840000, 0x3803ddba, 0x7c640050, 0x7c002050, 0x7c600378,
    0x54000ffe, 0x5400063f, 0x41820020, 0x3c600001, 0x3c808034, 0x3803ffff, 0x5403043e,
    0x388474a8, 0x48001095, 0x48000070, 0x881f0006, 0x28000001, 0x41820020, 0x3c600001,
    0x3c808034, 0x3803fff9, 0x5403043e, 0x388474c4, 0x4800106d, 0x48000048, 0x48001015,
    0x801d0000, 0x2c000000, 0x41820010, 0x807d0004, 0x93e3fff8, 0x48000008, 0x93dd0000,
    0xa09d0008, 0x38600000, 0x93dd0004, 0x38000002, 0x38840001, 0xb09d0008, 0x907f0000,
    0x981f0006, 0x48000fa5, 0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x7c0803a6,
    0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const DEQUEUE_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x93c10008, 0x7c7e1b78, 0x48000e59,
    0x2c1e0000, 0x41820010, 0xa01e0008, 0x2c000000, 0x40820010, 0x48000e11, 0x38600000,
    0x48000050, 0x83fe0000, 0x807ffff8, 0x2c030000, 0x41820010, 0x38030008, 0x901e0000,
    0x48000010, 0x38000000, 0x901e0000, 0x901e0004, 0xa09e0008, 0x38600000, 0x38000001,
    0x3884ffff, 0xb09e0008, 0x907ffff8, 0x981ffffe, 0x48000dc1, 0x7fe3fb78, 0x80010014,
    0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const CANCEL_CODE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x7c7e1b78, 0x93a10014,
    0x48005ae5, 0x801e0000, 0x7c7f1b78, 0x2c000000, 0x4082000c, 0x48005b11, 0x480000c8,
];
#[rustfmt::skip]
const CANCEL_END_CODE: &[u32] = &[
    0x80010024, 0x83e1001c, 0x83c10018, 0x83a10014, 0x7c0803a6, 0x38210020, 0x4e800020,
];

// Only the initialized WUD return and the zero-controller endFrame path.
#[rustfmt::skip]
const TRY_ACQUIRE: &[u32] = &[
    0x9421ffe0, 0x7c0802a6, 0x90010024, 0x93e1001c, 0x93c10018, 0x93a10014, 0x7c7d1b78,
    0x4bffe0a5, 0x7c7f1b78, 0x48001a8d, 0x801d0008, 0x2c000000, 0x40820044, 0x809d000c,
    0x907d0008, 0x38040001, 0x901d000c, 0x808302f8, 0x2c040000, 0x4082000c, 0x93a302f4,
    0x48000008, 0x93a40010, 0x38000000, 0x909d0014, 0x3bc00001, 0x901d0010, 0x93a302f8,
    0x48000024, 0x7c001840, 0x40820018, 0x807d000c, 0x3bc00001, 0x38030001, 0x901d000c,
    0x48000008, 0x3bc00000, 0x7fe3fb78, 0x4bffe069, 0x7fc3f378, 0x83e1001c, 0x83c10018,
    0x83a10014, 0x80010024, 0x7c0803a6, 0x38210020, 0x4e800020,
];
#[rustfmt::skip]
const WPAD_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x3be00001, 0x880db3f0, 0x93edb400,
    0x2c000000, 0x40820014, 0x3c608034, 0x38633b18, 0x4bfd3855, 0x9bedb3f0, 0x4801370d,
    0x2c030000, 0x41820020, 0x38800000, 0x3860ffff, 0x38000032, 0x908db42c, 0x906da174,
    0x900db404, 0x4bfffd49, 0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const WUD_READY: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x3fe0803a, 0x3bff3120, 0x800db4b0,
    0x2c000000, 0x4182000c, 0x38600000, 0x480000e0,
];
#[rustfmt::skip]
const WUD_RETURN: &[u32] = &[
    0x80010014, 0x83e1000c, 0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const END_PAD_CODE: &[u32] = &[
    0x4809eb70,
];
#[rustfmt::skip]
const PAD_DISPATCH: &[u32] = &[
    0x806dade0, 0x81830010, 0x818c000c, 0x7d8903a6, 0x4e800420,
];
#[rustfmt::skip]
const END_FRAME_CODE: &[u32] = &[
    0x9421ffd0, 0x7c0802a6, 0x90010034, 0x93e1002c, 0x3be00000, 0x93c10028, 0x7c7e1b78,
    0x93a10024, 0x3ba00000, 0x93810020, 0x48000178,
];
#[rustfmt::skip]
const END_FRAME_EMPTY: &[u32] = &[
    0x807e0018, 0x7c1f1800, 0x4180fe84, 0x80010034, 0x83e1002c, 0x83c10028, 0x83a10024,
    0x83810020, 0x7c0803a6, 0x38210030, 0x4e800020,
];

// VIGetTvFormat dispatches through a nine-word table in E1 .rodata.
#[rustfmt::skip]
const TV_CODE: &[u32] = &[
    0x9421fff0, 0x7c0802a6, 0x90010014, 0x93e1000c, 0x4bff3121, 0x83edb1b0, 0x281f0008,
    0x41810028, 0x3c808034, 0x57e0103a, 0x38840578, 0x7c84002e, 0x7c8903a6, 0x4e800420,
    0x3be00000, 0x48000008, 0x3be00001, 0x4bff312d, 0x7fe3fb78, 0x83e1000c, 0x80010014,
    0x7c0803a6, 0x38210010, 0x4e800020,
];
#[rustfmt::skip]
const TV_TARGETS: &[u32] = &[
    0x801be048, 0x801be050, 0x801be054, 0x801be048, 0x801be050, 0x801be054, 0x801be048,
    0x801be048, 0x801be048,
];

#[cfg(test)]
pub(super) const CODE: &[(u32, &[u32])] = &[
    (OS_GET_TIME, OS_GET_TIME_CODE),
    (TIME_BASE_ENTRY, READ_TIME_BASE),
    (FRAME_ALLOC, FRAME_ALLOC_CODE),
    (EXP_FREE, EXP_FREE_CODE),
    (AX_CALLBACK, AX_CALLBACK_CODE),
    (AX_VOICE, AX_VOICE_CODE),
    (AX_AUX_A, AX_AUX_A_CODE),
    (AX_AUX_B, AX_AUX_B_CODE),
    (AX_AUX_C, AX_AUX_C_CODE),
    (DVD_FIRST, DVD_FIRST_CODE),
    (DVD_POP, DVD_POP_CODE),
    (DVD_UNLINK, DVD_UNLINK_CODE),
    (WUD_BUSY, WUD_BUSY_CODE),
    (WUD_UPDATE_SC, WUD_UPDATE_SC_CODE),
    (GX_THREAD, GX_THREAD_CODE),
    (DVD_WORK, DVD_WORK_CODE),
    (SC_STATUS, SC_STATUS_CODE),
    (SPEAKER_UPDATE, SPEAKER_UPDATE_CODE),
    (SPEAKER_EXEC, SPEAKER_EXEC_CODE),
    (TV_FORMAT, TV_CODE),
    (TV_TABLE, TV_TARGETS),
    (TRY_LOCK, TRY_ACQUIRE),
    (WPAD_INIT, WPAD_CODE),
    (WUD_INIT, WUD_READY),
    (WUD_EXIT, WUD_RETURN),
    (END_PAD, END_PAD_CODE),
    (PAD_END, PAD_DISPATCH),
    (END_FRAME, END_FRAME_CODE),
    (FRAME_COUNT, END_FRAME_EMPTY),
    (GETBUF, GETBUF_CODE),
    (GETPOOLBUF, GETPOOLBUF_CODE),
    (ENQUEUE, ENQUEUE_CODE),
    (DEQUEUE, DEQUEUE_CODE),
    (CANCEL, CANCEL_CODE),
    (CANCEL_END, CANCEL_END_CODE),
    (GKI_SEND, GKI_SEND_CODE),
    (BTA_SEND, BTA_SEND_CODE),
    (USB_LOG, USB_LOG_CODE),
    (SEND_EVENT, EVENT_CODE),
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

    /// run_interrupt checks the exact disable leaf and executes it on the
    /// shadow CPU. Allow that same registered hook in the E1 sleep prefix.
    pub(super) fn receive_disable_hook(
        &self,
        operation: ram_thread_wake::ThreadOperation,
        entry: u32,
        blr: u32,
    ) -> bool {
        self.version == Version::E1
            && self.cpu.pc == RECEIVE
            && matches!(
                operation,
                ram_thread_wake::ThreadOperation::MessageBlock(RamMessage::Receive)
            )
            && entry == DISABLE
            && blr == DISABLE + 16
            && self
                .sync_code(&mut Vec::new(), RECEIVE, RECEIVE_CODE)
                .is_some()
    }

    /// The shorter receive wrapper saves r30 and r29 together and calls
    /// the mask leaf two instructions earlier. Use the general shadow
    /// comparison for that layout. Keep other E1 calls on the exact check.
    pub(super) fn receive_uses_short_prologue(&self) -> bool {
        if word(&self.mem, RECEIVE + 0x10) != Some(0x93c1_0018)
            || word(&self.mem, RECEIVE + 0x14) != Some(0x93a1_0014)
            || word(&self.mem, RECEIVE) != Some(0x9421_ffe0)
        {
            return false;
        }
        for (offset, target) in [(0x20, DISABLE), (0x74, WAKE_THREAD), (0x88, RESTORE)] {
            let pc = RECEIVE + offset;
            let bl = 0x4800_0001 | (target.wrapping_sub(pc) & 0x03ff_fffc);
            if word(&self.mem, pc) != Some(bl) {
                return false;
            }
        }
        // The shadow comparison ignores stack scratch. Protect both
        // 32-byte frames and the caller's linkage word against RAM aliases.
        let Some(frame) = self.cpu.gpr[1].checked_sub(0x40) else {
            return false;
        };
        let mut protected = Vec::with_capacity(12);
        for &(start, last) in SHORT_RECEIVE_SPANS {
            if reserve_span(&self.mem, &mut protected, start, last - start + 4).is_none() {
                return false;
            }
        }
        reserve_span(&self.mem, &mut protected, frame, 0x48).is_some()
            && reserve_span(&self.mem, &mut protected, self.cpu.lr & !3, 4).is_some()
            && RamMessage::Receive
                .direct_stores(&self.mem, &self.cpu.gpr, &mut protected)
                .is_some()
    }

    /// Account the returning E1 paths only. The dispatcher handles blocked
    /// rings and sender wakes separately, before reaching this check.
    pub(super) fn accounted_receive(&mut self, end: u64) -> Option<u64> {
        let ret = self.cpu.lr & !3;
        if self.cpu.pc != RECEIVE
            || self.cpu.msr & MSR_FP_FORCE != 0
            || self.cpu.lr == OS_EXIT_THREAD.0
            || self.addrs.special.binary_search(&ret).is_ok()
            || self.native_body(ret).is_some()
            || self.gx_trace_sites.contains(&ret)
        {
            return None;
        }
        let mut protected = Vec::with_capacity(12);
        reserve_span(&self.mem, &mut protected, ret, 4)?;
        reserve_span(&self.mem, &mut protected, super::CURRENT_THREAD, 4)?;
        let (cycles, blr, calls) = self.direct_message(RECEIVE, end, &mut protected, true)?;
        self.finish_mask_restore(RECEIVE);
        self.cpu.calls += calls;
        self.cpu.cycles += cycles;
        self.cpu.finish_native_leaf(blr);
        Some(cycles)
    }

    /// Both successful transfers call OSWakeupThread even with an empty list.
    /// Its scheduler hint, saved registers and nested interrupt pair still matter.
    fn direct_message(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
        allow_empty: bool,
    ) -> Option<(u64, u32, u64)> {
        let receive = pc == RECEIVE;
        let ee = u32::from(self.cpu.msr & MSR_EE != 0);
        let output = receive && self.cpu.gpr[4] != 0;
        let empty =
            allow_empty && receive && word(&self.mem, self.cpu.gpr[3].checked_add(0x1c)?)? == 0;
        let cycles = if empty {
            43
        } else {
            93 + 5 * u64::from(output)
        } + u64::from(ee);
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
        let sp = self.cpu.gpr[1];
        let frame = sp.checked_sub(0x20)?;
        if empty {
            // A nonblocking miss never touches the output or calls the scheduler.
            // The frame and linkage word must not overwrite the ring or queue.
            if !op.can_execute(&self.mem, &self.cpu.gpr) {
                return None;
            }
            let queue = self.cpu.gpr[3];
            reserve_span(&self.mem, protected, frame, 0x28)?;
            reserve_span(&self.mem, protected, queue, 0x20)?;
            reserve_span(
                &self.mem,
                protected,
                word(&self.mem, queue + 16)?,
                word(&self.mem, queue + 20)?.checked_mul(4)?,
            )?;
            reserve_span(
                &self.mem,
                protected,
                self.cpu.gpr[13].checked_sub(0x4f7c)?,
                4,
            )?;
            self.save_message_frame(sp, frame);
            self.cpu.gpr[0] = self.cpu.lr;
            self.cpu.gpr[3] = 0;
            return Some((cycles, pc + code.len() as u32 * 4 - 4, 2));
        }
        self.sync_code(protected, WAKE_THREAD, WAKE)?;
        self.sync_code(protected, EMPTY_QUEUE, WAKE_TAIL)?;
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

        self.save_message_frame(sp, frame);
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

    fn save_message_frame(&mut self, sp: u32, frame: u32) {
        self.mem.write_u32(frame, sp).unwrap();
        self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
        for reg in (28..32).rev() {
            self.mem
                .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                .unwrap();
        }
    }

    /// Successful GKI_getbuf and GKI_getpoolbuf share the free-list pop.
    /// Exhaustion can recurse into getbuf or log an error. Leave both to PPC.
    fn direct_gki_alloc(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
        depth: u8,
        enter: impl FnOnce(&mut Self),
    ) -> Option<u64> {
        let arg = self.cpu.gpr[3];
        reserve_span(&self.mem, protected, POOLS, 9 * 16)?;
        let half =
            |at| -> Option<u16> { Some(u16::from_be_bytes(self.mem.ram(at, 2)?.try_into().ok()?)) };
        let mut cycles = if pc == GETBUF { 120u64 } else { 87 };
        let mut count = 0;
        let pool = if pc == GETBUF {
            reserve_span(&self.mem, protected, POOL_MASK, 12)?;
            let mask = half(POOL_MASK)?;
            let order = self.mem.ram(POOL_MASK + 2, 10)?;
            count = order[9];
            if arg == 0 || !(1..=9).contains(&count) {
                return None;
            }
            // First scan by size, then skip restricted or full pools.
            let mut fit = false;
            let mut selected = None;
            for &id in &order[..count as usize] {
                if id >= 9 {
                    return None;
                }
                let record = POOLS + 16 * u32::from(id);
                if !fit {
                    if u32::from(half(record + 8)?) < arg {
                        cycles += 14;
                        continue;
                    }
                    fit = true;
                }
                if mask & (1 << id) != 0 {
                    cycles += 12;
                } else if half(record + 12)? >= half(record + 10)? {
                    cycles += 18;
                } else {
                    selected = Some(u32::from(id));
                    break;
                }
            }
            selected?
        } else if arg < 9 {
            arg
        } else {
            return None;
        };
        let record = POOLS + 16 * pool;
        let size = u32::from(half(record + 8)?);
        let capacity = half(record + 10)?;
        let used = half(record + 12)?;
        let peak = half(record + 14)?;
        if used >= capacity || size == 0 || size & 3 != 0 || (pc == GETBUF && size < arg) {
            return None;
        }
        let block = word(&self.mem, record)?;
        let tail = word(&self.mem, record + 4)?;
        reserve_span(&self.mem, protected, block, size + 12)?;
        let next = word(&self.mem, block)?;
        let header = self.mem.ram(block + 4, 4)?;
        if block == 0
            || tail == 0
            || header[0] != pool as u8
            || header[2] != 0
            || word(&self.mem, block + 8 + size)? != 0xddba_ddba
            || (next == 0) != (tail == block)
            || (next == 0) != (used + 1 == capacity)
        {
            return None;
        }
        if next != 0 {
            reserve_span(&self.mem, protected, next, 8)?;
            if next != tail {
                reserve_span(&self.mem, protected, tail, 8)?;
            }
            if word(&self.mem, tail)? != 0 {
                return None;
            }
        }
        cycles += 2 * u64::from(next == 0) + 2 * u64::from(used + 1 > peak);
        if self.cpu.cycles.saturating_add(cycles) >= end {
            return None;
        }
        enter(self);
        self.mem.write_u32(record, next).unwrap();
        if next == 0 {
            self.mem.write_u32(record + 4, 0).unwrap();
        }
        self.mem.write_u16(record + 12, used + 1).unwrap();
        if used + 1 > peak {
            self.mem.write_u16(record + 14, used + 1).unwrap();
        }
        self.mem.write_u8(DEPTH, depth).unwrap();
        self.mem.write_u8(block + 5, 2).unwrap(); // checked GKI_get_taskid
        self.mem.write_u8(block + 6, 1).unwrap();
        self.mem.write_u32(block, 0).unwrap();
        self.mem.write_u8(block + 7, 0).unwrap();
        self.cpu.gpr[3] = block + 8;
        if pc == GETBUF {
            self.cpu.gpr[6] = MASK_END + 0x30000;
            self.cpu.gpr[7] = u32::from(count);
        }
        Some(cycles)
    }

    /// GKI queues hold payload addresses, but their links point to headers.
    fn direct_gki_queue(
        &mut self,
        enqueue: bool,
        end: u64,
        protected: &mut Vec<Range<usize>>,
        enter: impl FnOnce(&mut Self),
    ) -> Option<u64> {
        let queue = self.cpu.gpr[3];
        reserve_span(&self.mem, protected, queue, 12)?;
        let head = word(&self.mem, queue)?;
        let tail = word(&self.mem, queue + 4)?;
        let count = self.mem.read_u16(queue + 8).ok()?;
        if queue == 0
            || (head == 0) != (count == 0)
            || (tail == 0) != (count == 0)
            || (head == tail) != (count <= 1)
        {
            return None;
        }
        let cycles = match (enqueue, count) {
            (true, 0) => 95,
            (true, u16::MAX) => return None,
            (true, _) => 97,
            (false, 0) => 59,
            (false, _) => 72,
        };
        if self.cpu.cycles.saturating_add(cycles) >= end {
            return None;
        }
        let mut next = 0;
        if count != 0 {
            let first = head.checked_sub(8)?;
            let last = tail.checked_sub(8)?;
            reserve_span(&self.mem, protected, first, 8)?;
            if last != first {
                reserve_span(&self.mem, protected, last, 8)?;
            }
            let link = word(&self.mem, first)?;
            if first == 0
                || last == 0
                || (link == 0) != (count == 1)
                || word(&self.mem, last)? != 0
                || self.mem.ram(first + 6, 1)?[0] != 2
                || self.mem.ram(last + 6, 1)?[0] != 2
            {
                return None;
            }
            if link != 0 {
                if (link == last) != (count == 2) {
                    return None;
                }
                if link != last {
                    reserve_span(&self.mem, protected, link, 8)?;
                }
                next = link.checked_add(8)?;
            }
        }
        if enqueue {
            let payload = self.cpu.gpr[4];
            let (block, _) = self.checked_gki_payload(payload, protected)?;
            enter(self);
            if count == 0 {
                self.mem.write_u32(queue, payload).unwrap();
            } else {
                self.mem.write_u32(tail - 8, block).unwrap();
            }
            self.mem.write_u32(queue + 4, payload).unwrap();
            self.mem.write_u16(queue + 8, count + 1).unwrap();
            self.mem.write_u32(block, 0).unwrap();
            self.mem.write_u8(block + 6, 2).unwrap();
        } else {
            enter(self);
            if head != 0 {
                self.mem.write_u32(queue, next).unwrap();
                if next == 0 {
                    self.mem.write_u32(queue + 4, 0).unwrap();
                }
                self.mem.write_u16(queue + 8, count - 1).unwrap();
                self.mem.write_u32(head - 8, 0).unwrap();
                self.mem.write_u8(head - 2, 1).unwrap();
            }
            self.cpu.gpr[3] = head;
        }
        Some(cycles)
    }

    fn checked_gki_payload(
        &mut self,
        payload: u32,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u32, u32)> {
        let block = payload.checked_sub(8)?;
        let header = self.mem.ram(block, 8)?;
        let pool = header[4];
        if pool >= 9 || header[6] != 1 || block == 0 {
            return None;
        }
        let record = POOLS + 16 * u32::from(pool);
        reserve_span(&self.mem, protected, record, 16)?;
        let size = self.mem.read_u16(record + 8).ok()?;
        let guard = payload.checked_add(u32::from(size))?;
        reserve_span(&self.mem, protected, block, u32::from(size) + 12)?;
        if guard & 3 != 0 || word(&self.mem, guard)? != 0xddba_ddba {
            return None;
        }
        Some((block, record))
    }

    /// GKI operations push a zero interrupt mask and pop it before
    /// returning. Keep the nested frame and mask slot visible in guest RAM.
    fn direct_gki_buffer(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        // bta_sys_sendmsg tail-branches without linking. Resolve its arguments
        // before any mutation and charge the seven instructions at the same poll.
        let (pc, arg, mailbox, message, prefix) = if pc == BTA_SEND {
            if !super::nest_allowed(GKI_SEND) || self.direct.off.contains_key(&GKI_SEND) {
                return None;
            }
            self.sync_code(protected, pc, BTA_SEND_CODE)?;
            let slot = self.cpu.gpr[13].checked_sub(0x5d80)?;
            reserve_span(&self.mem, protected, slot, 4)?;
            let config = word(&self.mem, slot)?;
            if config == 0 {
                return None;
            }
            reserve_span(&self.mem, protected, config, 4)?;
            reserve_span(&self.mem, protected, 0x803d_1754, 4)?;
            let task = self.mem.ram(0x803d_1755, 1)?[0];
            let mailbox = self.mem.ram(config, 4)?[2];
            (
                GKI_SEND,
                u32::from(task),
                u32::from(mailbox),
                self.cpu.gpr[3],
                BTA_SEND_CODE.len() as u64,
            )
        } else {
            (pc, self.cpu.gpr[3], self.cpu.gpr[4], self.cpu.gpr[5], 0)
        };
        let read = pc == READ_MBOX;
        let send = pc == GKI_SEND;
        let sp = self.cpu.gpr[1];
        let alloc = matches!(pc, GETBUF | GETPOOLBUF);
        let (code, size, disable_lr) = if alloc {
            self.sync_code(protected, GET_TASK, TASK_CODE)?;
            if pc == GETBUF {
                (GETBUF_CODE, 0x10, 0x801f_7070)
            } else {
                (GETPOOLBUF_CODE, 0x10, 0x801f_7188)
            }
        } else if pc == ENQUEUE {
            (ENQUEUE_CODE, 0x20, 0x801f_7750)
        } else if pc == DEQUEUE {
            (DEQUEUE_CODE, 0x10, 0x801f_790c)
        } else if read {
            if arg >= 4 {
                return None;
            }
            self.sync_code(protected, GET_TASK, TASK_CODE)?;
            (READ_CODE, 0x20, 0x801f_7608)
        } else if send {
            self.sync_code(protected, SEND_EVENT, EVENT_CODE)?;
            (GKI_SEND_CODE, 0x20, 0x801f_7530)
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

        let old_ee = u32::from(self.cpu.msr & MSR_EE != 0);
        let enter = |system: &mut System| {
            system.mem.write_u32(frame, sp).unwrap();
            system.mem.write_u32(sp + 4, system.cpu.lr).unwrap();
            system.mem.write_u32(sp - 4, system.cpu.gpr[31]).unwrap();
            if pc != FREEBUF {
                system.mem.write_u32(sp - 8, system.cpu.gpr[30]).unwrap();
            }
            if size == 0x20 {
                system.mem.write_u32(sp - 12, system.cpu.gpr[29]).unwrap();
            }
            if send {
                system.mem.write_u32(sp - 16, system.cpu.gpr[28]).unwrap();
            }
            system.mem.write_u32(frame - 16, frame).unwrap();
            system.mem.write_u32(frame + 4, disable_lr).unwrap();
            system.mem.write_u32(mask, old_ee).unwrap();
            system.mem.write_u8(DEPTH, depth + 1).unwrap();
        };
        let cycles = if alloc {
            self.direct_gki_alloc(pc, end, protected, depth, enter)?
        } else if matches!(pc, ENQUEUE | DEQUEUE) {
            self.direct_gki_queue(pc == ENQUEUE, end, protected, enter)?
        } else if read {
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
            let payload = if send { message } else { arg };
            let (block, record) = self.checked_gki_payload(payload, protected)?;
            if send {
                if arg >= 8 || mailbox >= 4 || self.mem.ram(TASK_READY + arg, 1)?[0] == 0 {
                    return None;
                }
                reserve_span(&self.mem, protected, TASK_READY, 24)?;
                reserve_span(&self.mem, protected, HEADS, 0x100)?;
                let slot = HEADS + 16 * arg + 4 * mailbox;
                let head = word(&self.mem, slot)?;
                let link = if head == 0 {
                    // GKI_read_mbox leaves a stale tail when draining the queue.
                    slot
                } else {
                    let tail = word(&self.mem, slot + 0x80)?;
                    if tail == 0 || word(&self.mem, tail)? != 0 {
                        return None;
                    }
                    reserve_span(&self.mem, protected, tail, 8)?;
                    if head != tail {
                        reserve_span(&self.mem, protected, head, 8)?;
                    }
                    tail
                };
                let event = TASK_READY + 8 + 2 * arg;
                let pending = self.mem.read_u16(event).ok()?;
                let cycles = prefix + if head == 0 { 172 } else { 174 } + 2 * u64::from(old_ee != 0);
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                enter(self);
                self.mem.write_u32(link, block).unwrap();
                self.mem.write_u32(slot + 0x80, block).unwrap();
                self.mem.write_u32(block, 0).unwrap();
                self.mem.write_u8(block + 6, 2).unwrap();
                self.mem.write_u8(block + 5, arg as u8).unwrap();
                self.mem.write_u8(DEPTH, depth).unwrap();

                // E1 GKI_send_event only ORs a halfword under a second mask.
                self.mem.write_u32(frame - 16, frame).unwrap();
                self.mem.write_u32(frame + 4, 0x801f_759c).unwrap();
                self.mem.write_u32(frame - 4, block).unwrap();
                self.mem.write_u32(frame - 8, MASK_END).unwrap();
                self.mem.write_u32(mask, old_ee).unwrap();
                self.mem.write_u8(DEPTH, depth + 1).unwrap();
                self.mem.write_u16(event, pending | (1 << mailbox)).unwrap();
                self.mem.write_u8(DEPTH, depth).unwrap();
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[6] = DEPTH;
                self.cpu.gpr[7] = DEPTH & 0xffff_0000;
                return Some((cycles, GKI_SEND + 0x1b8, 6));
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
        if !alloc {
            self.mem.write_u8(DEPTH, depth).unwrap();
        }
        self.cpu.gpr[0] = self.cpu.lr;
        Some((
            cycles,
            pc + code.len() as u32 * 4 - 4,
            if read || alloc { 4 } else { 3 },
        ))
    }

    // No mutex, zero-fill or recycling calls on these exact E1 branches.
    fn direct_heap(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        let sp = self.cpu.gpr[1];
        let frame = sp.checked_sub(32)?;
        reserve_span(&self.mem, protected, frame, 40)?;
        let requested = self.cpu.gpr[4];
        let (cycles, blr, pending) = if pc == EXP_FREE {
            if requested != 0 || self.cpu.cycles.saturating_add(15) >= end {
                return None;
            }
            self.sync_code(protected, pc, EXP_FREE_CODE)?;
            (15, pc + 0xc0, None)
        } else {
            self.sync_code(protected, pc, FRAME_ALLOC_CODE)?;
            let heap = self.cpu.gpr[3];
            let alignment = self.cpu.gpr[5] as i32;
            let (arena, store, result) = super::heap::frame_alloc_stores(
                &self.mem,
                heap,
                requested,
                alignment,
                &mut Vec::with_capacity(5),
            )?;
            reserve_span(&self.mem, protected, heap, 0x48)?;
            reserve_span(&self.mem, protected, arena.start, arena.end - arena.start)?;
            let back = alignment < 0;
            let cycles = match (back, store.is_some()) {
                (false, true) => 45,
                (false, false) => 41,
                (true, true) => 42,
                (true, false) => 39,
            } + u64::from(requested == 0);
            if self.cpu.cycles.saturating_add(cycles) >= end {
                return None;
            }
            let first = word(&self.mem, heap + 0x3c)?;
            let last = word(&self.mem, heap + 0x40)?;
            let mask = alignment.unsigned_abs() - 1;
            let size = (requested.max(1) + 3) & !3;
            // r4 retains the address before alignment or the back mask.
            // The failure paths skip the subtraction that sets r5.
            let (r4, r5) = match (back, store.is_some()) {
                (false, true) => (first + mask, result + size - first),
                (false, false) => (first + mask, !mask),
                (true, true) => (!mask, last - result),
                (true, false) => (!mask, last),
            };
            self.cpu.gpr[3..6].copy_from_slice(&[result, r4, r5]);
            if back {
                self.cpu.xer |= XER_CA; // subfic r0,r29,-1
            }
            (cycles, pc + 0x11c, store)
        };
        self.mem.write_u32(frame, sp).unwrap();
        self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
        self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
        self.mem.write_u32(sp - 8, self.cpu.gpr[30]).unwrap();
        if pc == FRAME_ALLOC {
            self.mem.write_u32(sp - 12, self.cpu.gpr[29]).unwrap();
        }
        if let Some(store) = pending {
            store.apply(&mut self.mem);
        }
        self.cpu.gpr[0] = self.cpu.lr;
        self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
        Some((cycles, blr, 0))
    }

    // The update tail-calls ExecCommand. Busy slots return before reading
    // either command. Commands 1..=3 can issue WPAD requests, so leave both
    // pending words intact for the original in that case.
    fn idle_speaker(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        let slot = self.cpu.gpr[3];
        let mut command = self.cpu.gpr[4];
        let mut cycles = 7;
        let so = self.cpu.xer >> 31;
        if pc == SPEAKER_UPDATE {
            self.sync_code(protected, pc, SPEAKER_UPDATE_CODE)?;
            if slot == 0 {
                return None;
            }
            reserve_span(&self.mem, protected, slot, 0x14)?;
            let busy = self.mem.ram(slot, 0x14)?[5];
            if busy != 0 {
                if self.cpu.cycles.saturating_add(3) >= end {
                    return None;
                }
                self.cpu.gpr[0] = u32::from(busy);
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((4 | so) << 28);
                return Some((3, pc + 8, 0));
            }
            if !super::nest_allowed(SPEAKER_EXEC) || self.direct.off.contains_key(&SPEAKER_EXEC) {
                return None;
            }
            command = word(&self.mem, slot + 12)?;
            if command == 0 {
                command = word(&self.mem, slot + 16)?;
            }
            cycles += 11;
        }
        if (1..=3).contains(&command) || self.cpu.cycles.saturating_add(cycles) >= end {
            return None;
        }
        self.sync_code(protected, SPEAKER_EXEC, SPEAKER_EXEC_CODE)?;
        if pc == SPEAKER_UPDATE {
            self.cpu.gpr[0] = 0;
            self.cpu.gpr[4] = command;
            self.mem.write_u32(slot + 12, 0).unwrap();
            self.mem.write_u32(slot + 16, 0).unwrap();
        }
        let cr0 = if (command as i32) < 3 { 8 } else { 4 };
        self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((cr0 | so) << 28);
        Some((cycles, SPEAKER_EXEC + 24, 0))
    }

    // These routines have a 16-byte frame and restore the incoming
    // interrupt mask. Only GX calls a third leaf (OSGetCurrentThread).
    fn masked_sdk(
        &mut self,
        pc: u32,
        end: u64,
        protected: &mut Vec<Range<usize>>,
    ) -> Option<(u64, u32, u64)> {
        let sp = self.cpu.gpr[1];
        let frame = sp.checked_sub(16)?;
        reserve_span(&self.mem, protected, frame, 24)?;
        self.sync_code(protected, DISABLE, &interrupts::DISABLE)?;
        self.sync_code(protected, RESTORE, &interrupts::RESTORE)?;
        let save = |s: &mut Self| {
            s.mem.write_u32(frame, sp).unwrap();
            s.mem.write_u32(sp + 4, s.cpu.lr).unwrap();
            if pc != DVD_WORK {
                s.mem.write_u32(sp - 4, s.cpu.gpr[31]).unwrap();
                if matches!(pc, AX_VOICE | AX_AUX_A | AX_AUX_B | AX_AUX_C | GX_THREAD) {
                    s.mem.write_u32(sp - 8, s.cpu.gpr[30]).unwrap();
                }
            }
            s.cpu.gpr[0] = s.cpu.lr;
        };
        match pc {
            AX_AUX_A | AX_AUX_B | AX_AUX_C => {
                // Null registrations also clear a channel buffer via memset.
                // No callback is executed by a non-null registration.
                let callback = self.cpu.gpr[3];
                if callback == 0 || self.cpu.cycles.saturating_add(33) >= end {
                    return None;
                }
                let (offset, code) = match pc {
                    AX_AUX_A => (0x5140, AX_AUX_A_CODE),
                    AX_AUX_B => (0x5144, AX_AUX_B_CODE),
                    _ => (0x5148, AX_AUX_C_CODE),
                };
                self.sync_code(protected, pc, code)?;
                let context = self.cpu.gpr[13].checked_sub(offset + 12)?;
                reserve_span(&self.mem, protected, context, 16)?;
                save(self);
                self.mem.write_u32(context + 12, callback).unwrap();
                self.mem.write_u32(context, self.cpu.gpr[4]).unwrap();
                Some((33, pc + 0x60, 2))
            }
            WUD_BUSY => {
                self.sync_code(protected, pc, WUD_BUSY_CODE)?;
                reserve_span(&self.mem, protected, 0x803a_312c, 8)?;
                let state = self.mem.ram(0x803a_312c, 5)?;
                // Each failed comparison skips the remaining byte loads.
                let (busy, cycles) = match state {
                    [0, 0, _, 4, 6] => (0, 39),
                    [0, 0, _, 4, _] => (1, 38),
                    [0, 0, ..] => (1, 35),
                    [0, ..] => (1, 32),
                    _ => (1, 29),
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                save(self);
                self.cpu.gpr[3] = busy;
                Some((cycles, pc + 0x70, 2))
            }
            DVD_UNLINK => {
                self.sync_code(protected, pc, DVD_UNLINK_CODE)?;
                let node = self.cpu.gpr[3];
                if node == 0 {
                    return None;
                }
                reserve_span(&self.mem, protected, node, 8)?;
                let prev = word(&self.mem, node + 4)?;
                let next = word(&self.mem, node)?;
                let cycles = if prev == 0 {
                    30
                } else if next == 0 {
                    32
                } else {
                    reserve_span(&self.mem, protected, prev, 8)?;
                    if next != prev {
                        reserve_span(&self.mem, protected, next, 8)?;
                    }
                    if word(&self.mem, prev)? != node || word(&self.mem, next + 4)? != node {
                        return None;
                    }
                    33
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                save(self);
                let linked = prev != 0 && next != 0;
                if linked {
                    // The SDK leaves the removed node's own links intact.
                    self.mem.write_u32(prev, next).unwrap();
                    self.mem.write_u32(next + 4, prev).unwrap();
                }
                self.cpu.gpr[3] = u32::from(linked);
                Some((cycles, pc + 0x5c, 2))
            }
            AX_VOICE => {
                self.sync_code(protected, pc, AX_VOICE_CODE)?;
                let voice = self.cpu.gpr[3];
                let state = self.cpu.gpr[4];
                if voice == 0 {
                    return None;
                }
                reserve_span(&self.mem, protected, voice, 0x3c)?;
                // cmplw compares all 32 bits, sth stores only the low 16.
                let changed = u32::from(self.mem.read_u16(voice + 0x38).ok()?) != state;
                let flags = word(&self.mem, voice + 0x1c)?;
                let cycles = if changed {
                    36 + 2 * u64::from(state == 0)
                } else {
                    31
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                save(self);
                if changed {
                    self.mem.write_u16(voice + 0x38, state as u16).unwrap();
                    self.mem.write_u32(voice + 0x1c, flags | 4).unwrap();
                    if state == 0 {
                        self.mem.write_u32(voice + 0x20, 1).unwrap();
                    }
                }
                Some((cycles, pc + 0x6c, 2))
            }
            GX_THREAD => {
                self.sync_code(protected, pc, GX_THREAD_CODE)?;
                self.sync_code(protected, GET_THREAD, CURRENT)?;
                let slot = self.cpu.gpr[13].checked_sub(0x4db4)?;
                reserve_span(&self.mem, protected, slot, 4)?;
                let previous = word(&self.mem, slot)?;
                let current = word(&self.mem, super::CURRENT_THREAD)?;
                if self.cpu.cycles.saturating_add(34) >= end {
                    return None;
                }
                save(self);
                self.mem.write_u32(slot, current).unwrap();
                self.cpu.gpr[3] = previous;
                Some((34, pc + 0x48, 3))
            }
            DVD_WORK | DVD_FIRST | DVD_POP => {
                let code = match pc {
                    DVD_WORK => DVD_WORK_CODE,
                    DVD_FIRST => DVD_FIRST_CODE,
                    _ => DVD_POP_CODE,
                };
                self.sync_code(protected, pc, code)?;
                // Four intrusive queue sentinels. Do not follow a link or
                // touch the drive. A hit exits before the bdnz decrement.
                let base = 0x8039_58b0;
                reserve_span(&self.mem, protected, base, 32)?;
                let mut left = 4;
                let mut first = 0;
                while left != 0 {
                    let head = base + (4 - left) * 8;
                    let link = word(&self.mem, head)?;
                    if link != head {
                        if pc == DVD_POP {
                            return None;
                        }
                        first = link;
                        break;
                    }
                    left -= 1;
                }
                let (cycles, result) = match pc {
                    DVD_POP => (53, 0),
                    DVD_FIRST => (
                        if left == 0 {
                            49
                        } else {
                            33 + 5 * u64::from(4 - left)
                        },
                        first,
                    ),
                    _ => (
                        if left == 0 {
                            46
                        } else {
                            30 + 5 * u64::from(4 - left)
                        },
                        u32::from(left != 0),
                    ),
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                save(self);
                self.cpu.ctr = left;
                self.cpu.gpr[3] = result;
                Some((cycles, pc + code.len() as u32 * 4 - 4, 2))
            }
            _ => None,
        }
    }

    pub(super) fn try_direct_sync(&mut self, pc: u32) -> Option<()> {
        let end = self.slices.borrow().end;
        self.try_direct_sync_with_budget(pc, end)
    }

    pub(super) fn try_direct_sync_with_budget(&mut self, pc: u32, end: u64) -> Option<()> {
        let nested_only = matches!(pc, SEND | RECEIVE | TRY_LOCK | WPAD_INIT | END_PAD)
            || (pc == WAKE_THREAD && self.cpu.msr & (MSR_FP | MSR_EE) != 0);
        if (nested_only && !self.in_native)
            || (!self.in_native && self.linked.is_empty())
            || !self.direct.nest
            || !self.direct.integer_leaves
            || self.version != Version::E1
            || self.cpu.msr & MSR_FP_FORCE != 0
            || (!matches!(
                pc,
                SEND | RECEIVE
                    | WAKE_THREAD
                    | TRY_LOCK
                    | WPAD_INIT
                    | END_PAD
                    | LOCK
                    | UNLOCK
                    | SEND_EVENT
                    | GKI_SEND
                    | BTA_SEND
            ) && self.cpu.msr & (MSR_FP | MSR_EE) != 0)
            || self.cpu.lr == OS_EXIT_THREAD.0
            || self.cpu.lr & !3 == 0
        {
            return None;
        }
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
        if matches!(
            pc,
            SEND | RECEIVE
                | WAKE_THREAD
                | READ_MBOX
                | FREEBUF
                | GKI_SEND
                | BTA_SEND
                | SEND_EVENT
                | GETBUF
                | GETPOOLBUF
                | ENQUEUE
                | DEQUEUE
                | CANCEL
                | TV_FORMAT
                | WPAD_INIT
                | END_PAD
                | AX_CALLBACK
                | AX_VOICE
                | AX_AUX_A
                | AX_AUX_B
                | AX_AUX_C
                | DVD_FIRST
                | DVD_POP
                | DVD_UNLINK
                | WUD_BUSY
                | WUD_UPDATE_SC
                | GX_THREAD
                | DVD_WORK
                | SC_STATUS
                | EXP_FREE
                | FRAME_ALLOC
                | SPEAKER_UPDATE
        ) {
            reserve_span(&self.mem, &mut protected, super::CURRENT_THREAD, 4)?;
        }
        let sp = self.cpu.gpr[1];
        let (cycles, blr, calls) = match pc {
            USB_LOG => {
                // Varargs logger: when cr1.EQ (bit 6, mask 1<<25) is clear, `bne cr1` skips all
                // 8 `stfd` instructions; when the log-enable byte at `r13 - 0x4b58` is 0, it
                // writes its 0x80-byte frame and returns immediately in 22 cycles.
                const CYCLES: u64 = 22;
                if self.cpu.cycles.saturating_add(CYCLES) >= end
                    || self.cpu.cr & (1 << 25) != 0
                {
                    return None;
                }
                let frame = sp.checked_sub(0x80)?;
                let flag = self.cpu.gpr[13].checked_sub(0x4b58)?;
                reserve_span(&self.mem, &mut protected, frame, 0x88)?;
                reserve_span(&self.mem, &mut protected, flag, 1)?;
                self.sync_code(&mut protected, USB_LOG, USB_LOG_CODE)?;
                if self.mem.ram(flag, 1)?[0] != 0 {
                    return None;
                }
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(frame + 0x7c, self.cpu.gpr[31]).unwrap();
                for i in 0..8u32 {
                    self.mem
                        .write_u32(frame + 8 + 4 * i, self.cpu.gpr[3 + i as usize])
                        .unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (CYCLES, USB_LOG + 0xa4, 0)
            }
            OS_GET_TIME => {
                // 25 body + 5 OSDisableInterrupts + 6 raw timebase + 7 OSRestoreInterrupts(0).
                const CYCLES: u64 = 43;
                if self.cpu.cycles.saturating_add(CYCLES) >= end {
                    return None;
                }
                let frame = sp.checked_sub(0x20)?;
                reserve_span(&self.mem, &mut protected, frame, 0x28)?;
                reserve_span(&self.mem, &mut protected, CLOCK_OFFSET, 8)?;
                self.sync_code(&mut protected, OS_GET_TIME, OS_GET_TIME_CODE)?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, TIME_BASE_ENTRY, READ_TIME_BASE)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                let mut probe = self.cpu.clone();
                probe.cycles += 15;
                let tb_hi0 = (probe.timebase() >> 32) as u32;
                probe.cycles += 1;
                let tb_lo = probe.timebase() as u32;
                probe.cycles += 1;
                let tb_hi1 = (probe.timebase() >> 32) as u32;
                if tb_hi0 != tb_hi1 {
                    return None;
                }
                let base_hi = word(&self.mem, CLOCK_OFFSET)?;
                let base_lo = word(&self.mem, CLOCK_OFFSET + 4)?;
                let (sum_lo, c1) = base_lo.overflowing_add(tb_lo);
                let (sum_hi1, c2) = base_hi.overflowing_add(tb_hi0);
                let (sum_hi, c3) = sum_hi1.overflowing_add(u32::from(c1));
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(frame + 0x1c, self.cpu.gpr[31]).unwrap();
                self.mem.write_u32(frame + 0x18, self.cpu.gpr[30]).unwrap();
                self.mem.write_u32(frame + 0x14, self.cpu.gpr[29]).unwrap();
                self.cpu.tb_reads += 3;
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[3] = sum_hi;
                self.cpu.gpr[4] = sum_lo;
                self.cpu.gpr[5] = self.cpu.msr;
                self.cpu.gpr[6] = 0x8000_0000;
                if c2 || c3 {
                    self.cpu.xer |= XER_CA;
                } else {
                    self.cpu.xer &= !XER_CA;
                }
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (CYCLES, OS_GET_TIME + 0x60, 3)
            }
            WUD_UPDATE_SC => {
                // A dirty configuration can submit an asynchronous SC flush.
                let frame = sp.checked_sub(16)?;
                let dirty = self.cpu.gpr[13].checked_sub(0x4b1c)?;
                reserve_span(&self.mem, &mut protected, frame, 24)?;
                reserve_span(&self.mem, &mut protected, dirty, 4)?;
                self.sync_code(&mut protected, pc, WUD_UPDATE_SC_CODE)?;
                if self.mem.ram(dirty, 1)?[0] != 0 || self.cpu.cycles.saturating_add(10) >= end {
                    return None;
                }
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (10, pc + 0x48, 0)
            }
            AX_VOICE | GX_THREAD | DVD_WORK | AX_AUX_A | AX_AUX_B | AX_AUX_C | DVD_FIRST
            | DVD_POP | DVD_UNLINK | WUD_BUSY => self.masked_sdk(pc, end, &mut protected)?,
            FRAME_ALLOC | EXP_FREE => self.direct_heap(pc, end, &mut protected)?,
            SPEAKER_UPDATE | SPEAKER_EXEC => self.idle_speaker(pc, end, &mut protected)?,
            AX_CALLBACK | SC_STATUS => {
                // Both prologues save LR and r29..r31 in a 32-byte frame.
                // AX must not pop a voice. SC state 3 starts a reload.
                let frame = sp.checked_sub(32)?;
                reserve_span(&self.mem, &mut protected, frame, 40)?;
                let (cycles, blr, calls, status) = if pc == AX_CALLBACK {
                    let head = self.cpu.gpr[13].checked_sub(0x5180)?;
                    self.sync_code(&mut protected, pc, AX_CALLBACK_CODE)?;
                    reserve_span(&self.mem, &mut protected, head, 4)?;
                    if word(&self.mem, head)? != 0 {
                        return None;
                    }
                    (21, pc + 0xa8, 0, None)
                } else {
                    let state = self.cpu.gpr[13].checked_sub(0x4c30)?;
                    self.sync_code(&mut protected, pc, SC_STATUS_CODE)?;
                    self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                    self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                    reserve_span(&self.mem, &mut protected, state, 4)?;
                    let status = self.mem.ram(state, 1)?[0];
                    if status == 3 {
                        return None;
                    }
                    // 10 entry instructions, 5 disable, 9 exit and 7 restore.
                    (31, pc + 0x118, 2, Some(status))
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in (29..32).rev() {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                if let Some(status) = status {
                    self.cpu.gpr[3] = u32::from(status);
                } else {
                    self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                }
                (cycles, blr, calls)
            }
            SEND | RECEIVE => self.direct_message(pc, end, &mut protected, false)?,
            TV_FORMAT => {
                let slot = self.cpu.gpr[13].checked_sub(0x4e50)?;
                let frame = sp.checked_sub(16)?;
                let mode = word(&self.mem, slot)?;
                let target = TV_TARGETS.get(mode as usize).copied();
                // The out-of-range branch never touches CTR. In-range formats
                // execute six dispatch instructions and zero to two fixups.
                let (cycles, result) = match target {
                    Some(0x801b_e048) => (35, 0),
                    Some(0x801b_e050) => (34, 1),
                    Some(0x801b_e054) => (33, mode),
                    None => (27, mode),
                    _ => return None,
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                self.sync_code(&mut protected, pc, TV_CODE)?;
                self.sync_code(&mut protected, TV_TABLE, TV_TARGETS)?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                reserve_span(&self.mem, &mut protected, slot, 4)?;
                reserve_span(&self.mem, &mut protected, frame, 24)?;
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
                if let Some(target) = target {
                    self.cpu.ctr = target;
                }
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[3] = result;
                (cycles, TV_FORMAT + 0x5c, 2)
            }
            WPAD_INIT => {
                // Shutdown hook installed and WUD already initialized. Otherwise
                // WUDInit may call BTA_Init, SCInit and install periodic alarms.
                let r13 = self.cpu.gpr[13];
                let registered = r13.checked_sub(0x4c10)?;
                let status = registered + 0x10;
                let ready = registered + 0xc0;
                let frame = sp.checked_sub(0x10)?;
                if self.cpu.cycles.saturating_add(33) >= end
                    || self.mem.ram(registered, 1)?[0] == 0
                    || word(&self.mem, ready)? == 0
                    || self.native_body(WUD_EXIT).is_some()
                {
                    return None;
                }
                self.sync_code(&mut protected, pc, WPAD_CODE)?;
                self.sync_code(&mut protected, WUD_INIT, WUD_READY)?;
                self.sync_code(&mut protected, WUD_EXIT, WUD_RETURN)?;
                for at in [registered, status, ready] {
                    reserve_span(&self.mem, &mut protected, at, 4)?;
                }
                reserve_span(&self.mem, &mut protected, frame.checked_sub(16)?, 40)?;
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
                self.mem.write_u32(status, 1).unwrap();
                self.mem.write_u32(frame - 16, frame).unwrap();
                self.mem.write_u32(frame + 4, WPAD_INIT + 0x38).unwrap();
                self.mem.write_u32(frame - 4, 1).unwrap();
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[3] = 0;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (33, WPAD_INIT + 0x6c, 1)
            }
            END_PAD => {
                // Two tail branches, including the virtual CoreControllerMgr
                // dispatch. A nonzero count enters the per-controller callbacks.
                let slot = self.cpu.gpr[13].checked_sub(0x5220)?;
                let manager = word(&self.mem, slot)?;
                let frame = sp.checked_sub(0x30)?;
                if self.cpu.cycles.saturating_add(28) >= end || manager == 0 {
                    return None;
                }
                reserve_span(&self.mem, &mut protected, slot, 4)?;
                reserve_span(&self.mem, &mut protected, manager, 0x1c)?;
                let vtable = word(&self.mem, manager + 0x10)?;
                if vtable == 0 || word(&self.mem, manager + 0x18)? != 0 {
                    return None;
                }
                reserve_span(&self.mem, &mut protected, vtable, 16)?;
                if word(&self.mem, vtable + 12)? != END_FRAME
                    || self.native_body(FRAME_COUNT).is_some()
                {
                    return None;
                }
                self.sync_code(&mut protected, pc, END_PAD_CODE)?;
                self.sync_code(&mut protected, PAD_END, PAD_DISPATCH)?;
                self.sync_code(&mut protected, END_FRAME, END_FRAME_CODE)?;
                self.sync_code(&mut protected, FRAME_COUNT, END_FRAME_EMPTY)?;
                reserve_span(&self.mem, &mut protected, frame, 0x38)?;
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in 28..32 {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[3] = 0;
                self.cpu.gpr[12] = END_FRAME;
                self.cpu.ctr = END_FRAME;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (28, FRAME_COUNT + 0x28, 0)
            }
            WAKE_THREAD => {
                // Even an empty queue can run SelectThread via the scheduler hint.
                let cycles = 39 + u64::from(self.cpu.msr & MSR_EE != 0);
                let queue = self.cpu.gpr[3];
                let hint = self.cpu.gpr[13].checked_sub(0x4f7c)?;
                let frame = sp.checked_sub(16)?;
                if self.cpu.cycles.saturating_add(cycles) >= end
                    || queue == 0
                    || word(&self.mem, queue)? != 0
                    || word(&self.mem, hint)? != 0
                {
                    return None;
                }
                self.sync_code(&mut protected, pc, WAKE)?;
                self.sync_code(&mut protected, EMPTY_QUEUE, WAKE_TAIL)?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                for (addr, len) in [(queue, 8), (hint, 4), (frame, 24)] {
                    reserve_span(&self.mem, &mut protected, addr, len)?;
                }
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
                self.mem.write_u32(sp - 8, self.cpu.gpr[30]).unwrap();
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[6] = 0;
                self.cpu.gpr[8] = 0;
                (cycles, EMPTY_QUEUE + 0x3c, 2)
            }
            CANCEL => {
                let alarm = self.cpu.gpr[3];
                let frame = sp.checked_sub(0x20)?;
                if self.cpu.cycles.saturating_add(33) >= end
                    || alarm == 0
                    || word(&self.mem, alarm)? != 0
                    || self.native_body(CANCEL_END).is_some()
                {
                    return None;
                }
                self.sync_code(&mut protected, pc, CANCEL_CODE)?;
                self.sync_code(&mut protected, CANCEL_END, CANCEL_END_CODE)?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                reserve_span(&self.mem, &mut protected, alarm, 0x30)?;
                reserve_span(&self.mem, &mut protected, frame, 0x28)?;
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in 29..32 {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                (33, CANCEL_END + 0x18, 2)
            }
            READ_MBOX | FREEBUF | GKI_SEND | BTA_SEND | GETBUF | GETPOOLBUF | ENQUEUE | DEQUEUE => {
                self.direct_gki_buffer(pc, end, &mut protected)?
            }
            SEND_EVENT => {
                let task = self.cpu.gpr[3];
                let event = self.cpu.gpr[4] as u16;
                let frame = sp.checked_sub(16)?;
                reserve_span(&self.mem, &mut protected, frame, 24)?;
                self.sync_code(&mut protected, pc, EVENT_CODE)?;
                if task >= 8 {
                    const FAIL_CYCLES: u64 = 17;
                    if self.cpu.cycles.saturating_add(FAIL_CYCLES) >= end {
                        return None;
                    }
                    self.mem.write_u32(frame, sp).unwrap();
                    self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                    self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
                    self.mem.write_u32(sp - 8, self.cpu.gpr[30]).unwrap();
                    self.cpu.gpr[0] = self.cpu.lr;
                    self.cpu.gpr[3] = 1;
                    let cr0 = if task == 8 { 2 } else { 4 };
                    self.cpu.cr =
                        (self.cpu.cr & 0x0fff_ffff) | ((cr0 | (self.cpu.xer >> 31)) << 28);
                    self.cpu.cycles += FAIL_CYCLES;
                    self.cpu.finish_native_leaf(SEND_EVENT + 0xa0);
                    self.steps += FAIL_CYCLES;
                    self.direct.calls += 1;
                    return Some(());
                }
                let old_ee = u32::from(self.cpu.msr & MSR_EE != 0);
                let cycles = 51 + u64::from(old_ee != 0);
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                reserve_span(&self.mem, &mut protected, DEPTH, MASK_END - DEPTH)?;
                let depth = self.mem.ram(DEPTH, 1)?[0];
                let mask = MASKS + 4 * u32::from(depth);
                if mask >= MASK_END {
                    return None;
                }
                let slot = TASK_READY + 8 + 2 * task;
                reserve_span(&self.mem, &mut protected, slot, 2)?;
                let pending = self.mem.read_u16(slot).ok()?;
                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                self.mem.write_u32(sp - 4, self.cpu.gpr[31]).unwrap();
                self.mem.write_u32(sp - 8, self.cpu.gpr[30]).unwrap();
                self.mem.write_u32(mask, old_ee).unwrap();
                self.mem.write_u16(slot, pending | event).unwrap();
                self.mem.write_u8(DEPTH, depth).unwrap();
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.gpr[6] = DEPTH;
                self.cpu.gpr[7] = DEPTH & 0xffff_0000;
                (cycles, SEND_EVENT + 0xa0, 2)
            }
            AX_SERVICE => {
                let mut cycles = (AX_CLEAN.len() + AX_EPILOGUE.len()) as u64;
                let voice = self.cpu.gpr[3];
                if self.cpu.cycles.saturating_add(cycles) >= end
                    || voice == 0
                    || self.native_body(AX_RETURN).is_some()
                {
                    return None;
                }
                // Only one flag at a time. Each path has one memcpy and
                // three disjoint halfword copybacks (no clean-only 0x6a).
                let copy = match word(&self.mem, voice.checked_add(0x1c)?)? {
                    0 => None,
                    0x10 => Some((0x14, 0x30, 0x801a_26b8)),
                    0x80 => Some((0x52, 0x18, 0x801a_2774)),
                    0x0200_0000 => Some((0xda, 0x20, 0x801a_2a18)),
                    0x0400_0000 => Some((0xfa, 0x10, 0x801a_2a30)),
                    0x0800_0000 => Some((0x10a, 0x0a, 0x801a_2a48)),
                    _ => return None,
                };
                self.sync_code(&mut protected, pc, AX_CLEAN)?;
                self.sync_code(&mut protected, AX_RETURN, AX_EPILOGUE)?;
                let frame = sp.checked_sub(0x20)?;
                let counter = self.cpu.gpr[13].checked_sub(0x5068)?;
                let table_ptr = self.cpu.gpr[13].checked_sub(0x5078)?;
                let voice_len = if copy.is_some() { 0x168 } else { 0xa6 };
                for (addr, len) in [
                    (frame, 0x28),
                    (counter, 4),
                    (table_ptr, 4),
                    (voice, voice_len),
                ] {
                    reserve_span(&self.mem, &mut protected, addr, len)?;
                }
                let table = word(&self.mem, table_ptr)?;
                if table == 0 {
                    return None;
                }
                let index = word(&self.mem, voice + 0x18)?;
                let source = table.checked_add(index.checked_mul(0x140)?)?;
                let pb_len = if copy.is_some() { 0x140 } else { 0x7e };
                reserve_span(&self.mem, &mut protected, source, pb_len)?;
                let count = word(&self.mem, counter)?;
                if let Some((offset, len, resume)) = copy {
                    let start = AX_SHORT[0].0;
                    reserve_span(&self.mem, &mut protected, start, AX_RETURN - start)?;
                    reserve_span(&self.mem, &mut protected, MEMCPY.0, MEMCPY_END - MEMCPY.0)?;
                    if self.interpreter_observes_body(start, AX_RETURN - 4)
                        || self.native_body(start).is_some()
                        || self.gx_trace_sites.contains(&start)
                        || self.interpreter_observes_body(MEMCPY.0, MEMCPY_END - 4)
                        || self.gx_trace_sites.contains(&MEMCPY.0)
                    {
                        return None;
                    }
                    for &(addr, words) in AX_SHORT {
                        let bytes = self.mem.ram(addr, words.len() * 4)?;
                        if !bytes
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .copied()
                            .map(u32::from_be_bytes)
                            .eq(words.iter().copied())
                        {
                            return None;
                        }
                    }
                    // The validated spans are disjoint. Commit the copy only
                    // after budgeting every instruction outside memcpy too.
                    let mut next = self.cpu.clone();
                    next.pc = MEMCPY.0;
                    next.lr = resume;
                    next.gpr[3..6].copy_from_slice(&[source + offset, voice + 0x28 + offset, len]);
                    if !integer_copy::try_copy(&mut next, &mut self.mem, end.saturating_sub(95)) {
                        return None;
                    }
                    cycles = 95 + (next.cycles - self.cpu.cycles);
                    self.cpu.gpr[3..13].copy_from_slice(&next.gpr[3..13]);
                    self.cpu.ctr = next.ctr;
                    self.cpu.cr = next.cr;
                } else {
                    self.cpu.gpr[4] = table;
                    self.cpu.gpr[5] = count;
                }

                self.mem.write_u32(frame, sp).unwrap();
                self.mem.write_u32(sp + 4, self.cpu.lr).unwrap();
                for reg in 28..32 {
                    self.mem
                        .write_u32(sp - 4 * (32 - reg), self.cpu.gpr[reg as usize])
                        .unwrap();
                }
                self.mem.write_u32(counter, count.wrapping_add(1)).unwrap();
                for offset in [0x10, 0x6a, 0x7a, 0x7c] {
                    if copy.is_some() && offset == 0x6a {
                        continue;
                    }
                    let value = self.mem.read_u16(source + offset).unwrap();
                    self.mem.write_u16(voice + 0x28 + offset, value).unwrap();
                }
                self.cpu.gpr[0] = self.cpu.lr;
                self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((2 | (self.cpu.xer >> 31)) << 28);
                (cycles, AX_RETURN + 0x1c, u64::from(copy.is_some()))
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
            LOCK | UNLOCK | TRY_LOCK => {
                let lock = pc == LOCK;
                let code = match pc {
                    LOCK => ACQUIRE,
                    TRY_LOCK => TRY_ACQUIRE,
                    _ => RELEASE,
                };
                self.sync_code(&mut protected, pc, code)?;
                self.sync_code(&mut protected, DISABLE, &interrupts::DISABLE)?;
                self.sync_code(&mut protected, GET_THREAD, CURRENT)?;
                self.sync_code(&mut protected, RESTORE, &interrupts::RESTORE)?;
                let frame = sp.checked_sub(0x20)?;
                reserve_span(&self.mem, &mut protected, frame, 0x28)?;
                let (stores, cycles, wake, result) = if pc == TRY_LOCK {
                    let (stores, cycles, result) = ram_thread_wake::direct_try_lock_stores(
                        &self.mem,
                        &self.cpu,
                        &mut protected,
                    )?;
                    (
                        stores,
                        cycles + u64::from(self.cpu.msr & MSR_EE != 0),
                        false,
                        result,
                    )
                } else {
                    let (stores, cycles, wake) = ram_thread_wake::direct_mutex_stores(
                        &self.mem,
                        &self.cpu,
                        &mut protected,
                        lock,
                    )?;
                    (
                        stores,
                        cycles + u64::from(self.cpu.msr & MSR_EE != 0),
                        wake,
                        0,
                    )
                };
                if self.cpu.cycles.saturating_add(cycles) >= end {
                    return None;
                }
                if wake {
                    let current = word(&self.mem, super::CURRENT_THREAD)?;
                    let old_ee = u32::from(self.cpu.msr & MSR_EE != 0);
                    self.sync_code(&mut protected, WAKE_THREAD, WAKE)?;
                    self.sync_code(&mut protected, EMPTY_QUEUE, WAKE_TAIL)?;
                    reserve_span(&self.mem, &mut protected, frame.checked_sub(16)?, 16)?;
                    // OSWakeupThread saves the caller's r31 (old EE) and r30 (current thread).
                    self.mem.write_u32(frame - 16, frame).unwrap();
                    self.mem.write_u32(frame + 4, UNLOCK + 0xa4).unwrap();
                    self.mem.write_u32(frame - 4, old_ee).unwrap();
                    self.mem.write_u32(frame - 8, current).unwrap();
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
                self.cpu.gpr[3] = result;
                if pc == UNLOCK {
                    self.cpu.xer |= XER_CA; // addic. r0,r0,-1 on a positive count
                }
                (
                    cycles,
                    pc + code.len() as u32 * 4 - 4,
                    if wake { 6 } else { 3 },
                )
            }
            _ => return None,
        };
        self.finish_mask_restore(pc);
        self.cpu.calls += calls;
        self.cpu.cycles += cycles;
        self.cpu.finish_native_leaf(blr);
        self.steps += cycles;
        self.direct.calls += 1;
        Some(())
    }

    fn finish_mask_restore(&mut self, pc: u32) {
        // The final OSRestoreInterrupts sees EE masked. Allocations later
        // load r4 = 1 for the buffer status byte.
        if !matches!(
            pc,
            GKI_DISABLE
                | OS_GET_TIME
                | USB_LOG
                | AX_SERVICE
                | WUD_UPDATE_SC
                | WPAD_INIT
                | END_PAD
                | AX_CALLBACK
                | FRAME_ALLOC
                | EXP_FREE
                | SPEAKER_UPDATE
                | SPEAKER_EXEC
        ) {
            if !matches!(
                pc,
                READ_MBOX
                    | SEND
                    | RECEIVE
                    | GETBUF
                    | GETPOOLBUF
                    | DEQUEUE
                    | TRY_LOCK
                    | TV_FORMAT
                    | GX_THREAD
                    | DVD_WORK
                    | DVD_FIRST
                    | DVD_POP
                    | DVD_UNLINK
                    | WUD_BUSY
                    | SC_STATUS
            ) {
                self.cpu.gpr[3] = 0;
            }
            self.cpu.gpr[4] = if matches!(pc, GETBUF | GETPOOLBUF) {
                1
            } else {
                self.cpu.msr & !MSR_EE
            };
            self.cpu.gpr[5] = self.cpu.msr;
            let cr0 = if self.cpu.msr & MSR_EE == 0 { 2 } else { 4 };
            self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((cr0 | (self.cpu.xer >> 31)) << 28);
        }
    }
}
