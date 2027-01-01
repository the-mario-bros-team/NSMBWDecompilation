//! Optional E1 native implementations of residual SDK blocks. Selection
//! checks private compiled entries or the live decoded block. The CPU
//! invalidates the binding when code or hook boundaries change.

use guest_cpu::{direct::Native, Cpu};
use guest_mem::Mem;
use std::cmp::Ordering;

mod acl;
mod alarms;
mod allocator;
mod ax_commands;
mod ax_frame;
mod ax_studio;
mod bt_access;
mod bt_commands;
mod bt_config;
mod bt_devices;
mod bt_events;
mod bt_hci;
mod bt_host;
mod bt_l2cap;
mod bt_packets;
mod bt_power;
mod bt_reports;
mod bt_reset;
mod bt_service;
mod buffers;
mod calibration;
mod callbacks;
#[cfg(test)]
mod checks;
mod clock;
mod config;
mod context;
mod context_frames;
mod controller;
mod copy;
mod cx;
mod delay;
mod disc;
mod division;
mod dsp;
mod dvd;
mod edits;
mod esp;
mod fpu;
mod gki;
mod gki_records;
mod gx_control;
mod gx_display;
mod gx_fifo;
mod gx_init;
mod gx_tev;
mod gx_texture;
mod gx_transform;
mod heap;
mod interrupt;
mod ios_heap;
mod ios_ioctl;
mod ios_isfs;
mod ios_requests;
mod ipc;
mod kpad;
mod low;
mod lz;
mod mailbox;
mod manager;
mod matrix;
mod messages;
mod mutex;
mod nand;
mod nw4r_egg;
mod nw4r_g3d;
mod nw4r_snd_a;
mod nw4r_snd_b;
mod nw4r_ut;
mod pad_io;
mod parameters;
mod ptmf;
mod registers;
#[cfg(test)]
mod request_tests;
mod samples;
mod sdk_ai_os;
mod sdk_egg_arc;
mod sdk_egg_screen;
mod sdk_exi;
mod sdk_msl_fmt;
mod sdk_msl_math;
mod sdk_msl_str;
mod sdk_os_core;
mod sdk_os_irq;
mod sdk_os_link;
mod sdk_os_rtc;
mod sdk_si;
mod sdk_snd;
mod service;
mod speaker;
mod steps;
mod threads;
mod transport;
mod usb;
mod usb_host;
mod usb_transfer;
mod vertex;
mod vi;
mod voice;
mod wpad;
mod wud;
mod wud_events;

pub use bt_access::records::runtime as btm;
pub use bt_commands::packet::runtime as bt_packet;
pub use bt_devices::host::{hid_application, hid_control};
pub use bt_host::native::acl_link;
pub use bt_l2cap::native::runtime as l2cap;
pub use bt_reports::native::hid_transport;
pub use disc::records::{
    Command as DvdCommand, File as DvdFile, FstBuffer as DvdFstBuffer, Links as DvdLinks,
};
pub use gx_display::light::record::Light as GxLight;
pub use ios_isfs::prof::Profile as IpcProfile;
pub use ipc::queue::Requests as IpcQueue;
pub use ipc::records::heap::{Chunk as IpcChunk, Heap as IpcHeap};
pub use ipc::records::{
    buffer as ipc_buffer, Completion as IsfsCompletion, Reply as IsfsReply, Request as IpcRequest,
    Vector as IpcVector,
};
pub use mutex::native::{Mutex as OsMutex, Thread as OsThreadLocks};
pub use nand::{
    banner as nand_banner, compose as nand_compose, file_paths as nand_paths, split as nand_split,
    status as nand_status, File as NandFile, Request as NandRequest,
};
pub use pad_io::radio::average as wpad_radio_average;
pub use steps::select_step;
pub use threads::records::{
    Active as OsActive, Context as OsThreadContext, Queue as OsQueue, Thread as OsThread,
};
pub use wpad::input::{changed as wpad_buttons_changed, Input as WpadInput};
pub use wpad::native::{tick_counters as wpad_tick, Queue as WpadQueue};
pub use wpad::output::{rumble as wpad_rumble, Command as WpadCommand, Pending as WpadPending};

/// Select by E1 PC, instruction count and fingerprint, including branches.
///
/// # Original
/// E1 physical exception vectors and BAT setup, copies, division,
/// LZ headers and tokens, ESP requests, thread and
/// context state, member calls, audio, interrupt
/// selection, GKI messages, buffer pools, queues and timers, Bluetooth task
/// and system events, device management, HID host requests and reports,
/// ACL queues, link setup, feature callbacks, controller reset, HCI queues,
/// event packets, status and command replies, command builders and HID channels,
/// HID configuration, report delivery and transmission,
/// L2CAP service registration, channel states and link events,
/// packet windows, ACL receive and signaling commands,
/// peer configuration, RFCOMM registration and service discovery,
/// service class lists, IPC replies, interrupts and IOS file operations,
/// IOS ioctl/ioctlv requests, IOS heap allocation/freeing, IPC profiling and ISFS,
/// sound manager/playback/scene helpers, AI/AX/PPC/OS init, OS cache/context/alarm/font,
/// OS interrupt dispatch/masking and REL relocation, OS linking/queues/mutexes/reset/SRAM,
/// OS ROM/RTC/STM/thread scheduling, EXI transfers/play-record and SI/DBPrintf,
/// EGG screen/stateGX/archive/audio/effect helpers and MSL/C++ runtime, I/O, formatting and trig,
/// NW4R utility/font/stream/G3D/sound manager/AX voice and mix helpers,
/// local features, discovery, controller settings and events,
/// remote names, power modes, service records, connection callbacks, alarms, WPAD
/// management, calibration, user reports, controller reset, link events,
/// speaker commands, connection setup, command transmission, status reports,
/// WPAD reads, HID input, KPAD initialization and sampling, heap management, allocators and lists,
/// controller rings, wireless setup, registration and HID events, thread wakeups and
/// selection, audio tables, DSP tasks and mailboxes,
/// IPC vectors, adjusted system time, AX voice service, pools, studio, frames and commands, USB trace frames,
/// USB transfers, host transport and completion, system configuration, NAND, DVD files, queues,
/// low-level commands, GX initialization, vertex formats, command buffers,
/// texture coordinates, pixel engine, dirty state, display copy, lights,
/// channel colors, texture objects, cache regions, indirect texture
/// matrices, texture blending, fog, pixel settings, display lists, transforms,
/// viewport, metrics, video initialization, retrace, framebuffer configuration,
/// scan-out publication, encoder transfers, matrix and vector operations
/// and callee-saved registers.
/// # Confidence
/// Differential tests compare registers, branches and RAM with single steps.
pub fn select(pc: u32, words: &[u32]) -> Option<Native> {
    copy::select(pc, words)
        .or_else(|| delay::select(pc, words))
        .or_else(|| ptmf::select(pc, words))
        .or_else(|| callbacks::select(pc, words))
        .or_else(|| voice::select(pc, words))
        .or_else(|| parameters::select(pc, words))
        .or_else(|| service::select(pc, words))
        .or_else(|| ax_frame::select(pc, words))
        .or_else(|| ax_commands::select(pc, words))
        .or_else(|| ax_studio::select(pc, words))
        .or_else(|| dsp::select(pc, words))
        .or_else(|| division::select(pc, words))
        .or_else(|| lz::select(pc, words))
        .or_else(|| cx::select(pc, words))
        .or_else(|| esp::select(pc, words))
        .or_else(|| mutex::select(pc, words))
        .or_else(|| context::select(pc, words))
        .or_else(|| context_frames::select(pc, words))
        .or_else(|| fpu::select(pc, words))
        .or_else(|| clock::select(pc, words))
        .or_else(|| config::select(pc, words))
        .or_else(|| nand::select(pc, words))
        .or_else(|| dvd::select(pc, words))
        .or_else(|| vertex::select(pc, words))
        .or_else(|| gx_fifo::select(pc, words))
        .or_else(|| gx_init::select(pc, words))
        .or_else(|| gx_control::select(pc, words))
        .or_else(|| gx_display::select(pc, words))
        .or_else(|| gx_texture::select(pc, words))
        .or_else(|| gx_tev::select(pc, words))
        .or_else(|| gx_transform::select(pc, words))
        .or_else(|| matrix::select(pc, words))
        .or_else(|| disc::select(pc, words))
        .or_else(|| gki::select(pc, words))
        .or_else(|| gki_records::select(pc, words))
        .or_else(|| heap::select(pc, words))
        .or_else(|| allocator::select(pc, words))
        .or_else(|| messages::select(pc, words))
        .or_else(|| interrupt::select(pc, words))
        .or_else(|| vi::select(pc, words))
        .or_else(|| wpad::select(pc, words))
        .or_else(|| wud::select(pc, words))
        .or_else(|| wud_events::select(pc, words))
        .or_else(|| speaker::select(pc, words))
        .or_else(|| transport::select(pc, words))
        .or_else(|| controller::select(pc, words))
        .or_else(|| pad_io::select(pc, words))
        .or_else(|| calibration::select(pc, words))
        .or_else(|| kpad::select(pc, words))
        .or_else(|| manager::select(pc, words))
        .or_else(|| registers::select(pc, words))
        .or_else(|| acl::select(pc, words))
        .or_else(|| buffers::select(pc, words))
        .or_else(|| bt_events::select(pc, words))
        .or_else(|| bt_hci::select(pc, words))
        .or_else(|| bt_devices::select(pc, words))
        .or_else(|| bt_host::select(pc, words))
        .or_else(|| bt_l2cap::select(pc, words))
        .or_else(|| bt_packets::select(pc, words))
        .or_else(|| bt_power::select(pc, words))
        .or_else(|| bt_reports::select(pc, words))
        .or_else(|| bt_reset::select(pc, words))
        .or_else(|| bt_service::select(pc, words))
        .or_else(|| bt_config::select(pc, words))
        .or_else(|| bt_access::select(pc, words))
        .or_else(|| bt_commands::select(pc, words))
        .or_else(|| mailbox::select(pc, words))
        .or_else(|| alarms::select(pc, words))
        .or_else(|| samples::select(pc, words))
        .or_else(|| threads::select(pc, words))
        .or_else(|| usb::select(pc, words))
        .or_else(|| usb_transfer::select(pc, words))
        .or_else(|| usb_host::select(pc, words))
        .or_else(|| ipc::select(pc, words))
        .or_else(|| ios_requests::select(pc, words))
        .or_else(|| ios_ioctl::select(pc, words))
        .or_else(|| ios_heap::select(pc, words))
        .or_else(|| ios_isfs::select(pc, words))
        .or_else(|| sdk_snd::select(pc, words))
        .or_else(|| sdk_ai_os::select(pc, words))
        .or_else(|| sdk_os_core::select(pc, words))
        .or_else(|| sdk_os_irq::select(pc, words))
        .or_else(|| sdk_os_link::select(pc, words))
        .or_else(|| sdk_os_rtc::select(pc, words))
        .or_else(|| sdk_exi::select(pc, words))
        .or_else(|| sdk_si::select(pc, words))
        .or_else(|| sdk_egg_screen::select(pc, words))
        .or_else(|| sdk_egg_arc::select(pc, words))
        .or_else(|| sdk_msl_str::select(pc, words))
        .or_else(|| sdk_msl_fmt::select(pc, words))
        .or_else(|| sdk_msl_math::select(pc, words))
        .or_else(|| nw4r_ut::select(pc, words))
        .or_else(|| nw4r_g3d::select(pc, words))
        .or_else(|| nw4r_snd_a::select(pc, words))
        .or_else(|| nw4r_snd_b::select(pc, words))
        .or_else(|| nw4r_egg::select(pc, words))
        .or_else(|| low::select(pc, words))
}

// CR0 contains LT, GT, EQ and a copy of XER's summary overflow bit.
fn compare(cpu: &mut Cpu, order: Ordering) {
    let code = match order {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    cpu.cr = (cpu.cr & 0x0fff_ffff) | ((code | (cpu.xer >> 31)) << 28);
}

fn word(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u32::from_be_bytes(mem.ram(addr, 4)?.try_into().ok()?))
}

// Decline devices before the first store. Keep code and watch notifications.
fn store(mem: &mut Mem, addr: u32, value: u32) -> Option<()> {
    mem.ram(addr, 4)?;
    mem.write_u32(addr, value).ok()
}

fn byte(m: &Mem, addr: u32) -> Option<u32> {
    Some(m.ram(addr, 1)?[0].into())
}

fn put(m: &mut Mem, addr: u32, value: u32) -> Option<()> {
    m.ram(addr, 1)?;
    m.write_u8(addr, value as u8).ok()
}

fn branch(
    c: &mut Cpu,
    order: std::cmp::Ordering,
    taken: bool,
    target: u32,
    next: u32,
) -> Option<u32> {
    compare(c, order);
    Some(if taken { target } else { c.pc + next })
}

fn result<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

// In-line save sequences have no external register helper call.
fn push<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<()> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for r in (FIRST..32).rev() {
        m.write_u32(top - (32 - r) as u32 * 4, c.gpr[r]).unwrap();
    }
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    Some(())
}

fn pop<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp, SIZE as usize + 8)?;
    let top = sp + SIZE;
    for r in (FIRST..32).rev() {
        c.gpr[r] = word(m, top - (32 - r) as u32 * 4).unwrap();
    }
    transport::finish::<SIZE>(c, m)
}

// Predict an address reload after one store before committing either
// change. Physical byte identity covers mirrors and partial overlap.
fn after_store(m: &Mem, source: u32, dest: u32, value: u32) -> Option<u32> {
    let src = m.ram(source, 4)?;
    let dst = m.ram(dest, 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    for (i, b) in dst.iter().enumerate() {
        if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
            bytes[j] = value.to_be_bytes()[i];
        }
    }
    Some(u32::from_be_bytes(bytes))
}

// FNV-1a of the full guest-order block, following nested_strcmp.
fn fingerprint(words: &[u32]) -> u64 {
    words
        .iter()
        .flat_map(|word| word.to_be_bytes())
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}
