//! OS-level HLE (docs/PORT_PLAN.md, section 2.3): direct boot of `main.dol`
//! the way the apploader leaves it, the run loop that delivers external and
//! decrementer interrupts between instruction slices, and the `OSLink` hook
//! that records where each REL module was placed.

pub mod alarms;
mod axfx_delay;
pub mod hook_entry;
pub mod prologue;
pub mod camera;
pub mod direct_sdk;
mod fp_off;
mod integer_copy;
mod nested_strcmp;
mod integer_sync;
mod memcpy_validation;
mod native_memcpy;
#[cfg(test)]
mod synthetic_actor_gate;
pub mod display;
mod gx_e1;
pub mod gx_light_init;
pub mod gx_matrix;
mod gx_preloaded_tail;
pub mod gx_projection;
pub mod gx_registers;
pub mod gx_texobj;
pub mod gx_texobj_init;
mod gx_tlut_tail;
pub mod gx_viewport;
pub mod heap;
pub mod interrupts;
pub mod light_texture;
pub mod message_queue;
pub mod nw4r_stream;
pub mod os_state;
mod matrix_tail;
pub mod ram_affine;
mod ram_alarm_cancel;
mod ram_init;
pub mod ram_libc;
pub mod ram_message;
mod ram_thread_wake;
pub mod ram_vector;
pub mod ready_queue;
pub mod reverb;
pub mod sleep;
pub mod threads;

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use game_version::{Version, E1};
use guest_cpu::blocks::Blocks;
pub use hook_entry::{
    hook_entry, hook_entry_cr, hook_entry_ctr, hook_entry_dar, hook_entry_dsisr, hook_entry_fpscr, hook_entry_gqr,
    hook_entry_hid2, hook_entry_lr, hook_entry_msr, hook_entry_wpar, hook_entry_xer, set_hook_entry,
};
use guest_cpu::{Cpu, GuestRuntime, GuestWord, Stop, MSR_EE, SPR_HID0, SPR_HID4};
use guest_mem::{Mem, LOCKED_CACHE_SIZE, MEM1_SIZE, MEM2_SIZE};
use hle_ios::Ios;
use hw::{Hw, HwPort};

// The game's addresses here and in the other modules are USA revision 1's
// ([`E1`]); [`Addrs`] and `E1::va` give the running version's.

/// `OSLink(module, bss)` and `OSLinkFixed(module, bss)`.
pub const OS_LINK: E1 = E1(0x801B_1F20);
pub const OS_LINK_FIXED: E1 = E1(0x801B_1F30);
/// Cycles between hardware updates and interrupt checks. A slice ends at
/// the first instruction after a branch once this many have run (or when
/// the scheduler goes idle): the interpreter's blocks end at branches, and
/// recompiled code checks after each branch, so both engines end slices at
/// the same instructions and recompiled code never has to stop mid-block.
pub const SLICE: u64 = 500;
/// With recompiled code: instructions stepped one at a time looking for a
/// block start before decoding interpreter blocks.
const PROBE: u32 = 16;
/// Head of the scheduler's idle loop (`lwz r0,-0x4F78(r13)`; `cmpwi`; `beq`),
/// spun with interrupts on while the run-queue bitmap is empty.
const IDLE_LOOP: E1 = E1(0x801B_4FF0);
const RUN_QUEUE_BITS: E1 = E1(0x8042_A708);
/// Functions answered on the host with an immediate return:
/// - the data-cache range loops (`DCInvalidateRange`, `DCFlushRange`,
///   `DCStoreRange`): cache operations do nothing in this emulator, and the
///   loops cost a few percent of guest time;
/// - the AX aux-bus effect callbacks (`AXFXReverbHi`, `ReverbStd`, `Delay`
///   and `Chorus`, stereo and Dolby Pro Logic II): their output only reaches
///   the speakers, which P5 adds (they will run natively then). In menus they
///   were over a third of guest time, and the delay on the world map 2-3%.
/// The first [`DC_LOOPS`] of [`RETURN_AT_ONCE`] are the cache loops, the
/// rest the AXFX callbacks.
const DC_LOOPS: usize = 3;
const DELAY_EXP: usize = 6;
const DELAY_EXP_DPL2: usize = 7;
const RETURN_AT_ONCE: [u32; 12] = [
    0x801A_C440, 0x801A_C470, 0x801A_C4A0, // DC range loops
    0x801A_3450, 0x801A_3880, 0x801A_48F0, // AXFXReverbHi
    0x801A_5C10, 0x801A_6580, // AXFXDelay
    0x801A_6D30, 0x801A_7A80, // AXFXReverbStd
    0x801A_88B0, 0x801A_93F0, // AXFXChorus
];
/// fdlibm's bit-by-bit `sqrt` (`__ieee754_sqrt`), computed natively: it is
/// correctly rounded, so `f64::sqrt` gives the same bits.
const SQRT: E1 = E1(0x802E_8620);
/// MSL's `strcmp`, computed natively (the first differing bytes' difference,
/// as unsigned chars). Scene loads compare every effect name with it.
const STRCMP: E1 = E1(0x802E_1AB4);
const MSR_GET: u32 = 0x801A_9B20;
const MSR_SET: u32 = 0x801A_9B30;
/// The boot library's memcpy entry in USA revision 1.
const MEMCPY: E1 = E1(0x8000_4364);
/// The following routine's entry in USA revision 1.
const MEMCPY_END: u32 = 0x8000_4600;
/// Its `errno` (r13 - 0x4698) and the NaN it returns for negative inputs.
const ERRNO: E1 = E1(0x8042_AFE8);
const EDOM: u32 = 0x21;
/// [`System::call_guest`]'s data, in low memory the game leaves unused,
/// and its 64 KiB stack in MEM2 above the game's (from 0x93400000: IOS's
/// own memory on a real Wii, which nothing uses here).
const CALL_SCRATCH: u32 = 0x8000_1800;
const CALL_SCRATCH_CAPACITY: usize = 0x400;
/// `OSExitThread`, where `OSCreateThread` has a thread's main function return.
const OS_EXIT_THREAD: E1 = E1(0x801B_53A0);
/// Where a guest call returns to: never executed, the call ends there.
const CALL_RETURN: u32 = CALL_SCRATCH;
/// A guest call from a body in direct mode that takes more fields than this
/// is stuck (a loop with no exit, or a thread that never wakes).
const CALL_FIELDS: u64 = 600;
const CALL_STACK_ARG_CAPACITY: usize = 0x400;
const CALL_STACK_LINKAGE: usize = 8;
const CALL_STACK_TOP: u32 = 0x9341_0000 - 0x10;
/// The Rust bodies' copies of the original functions' stack locals
/// (`nsmbw::platform::GUEST_LOCALS`): ignored by the body checker like the
/// stacks, since the original keeps them on its own stack instead.
const GUEST_LOCALS: (u32, u32) = (0x9380_0000, 0x9390_0000);
/// The OS's current thread (`OSGetCurrentThread`), and `OSThread`'s size.
const CURRENT_THREAD: u32 = 0x8000_00E4;
const OS_THREAD_SIZE: usize = 0x318;
/// The scheduler's hold count (r13 - 0x4F80; `OSDisableScheduler` adds
/// one): `SelectThread` switches no thread while it is above 0.
const RESCHEDULE: E1 = E1(0x8042_A700);

/// The addresses the run loop checks at every block, in the version that
/// runs: taken from their USA ones once, at boot. One the version lacks is
/// 0, which no code runs at (its hook never acts).
#[derive(Clone)]
pub(crate) struct Addrs {
    return_at_once: [u32; 12],
    sqrt: u32,
    strcmp: u32,
    memcpy: u32,
    errno: u32,
    update_buffer: u32,
    idle_loop: u32,
    run_queue_bits: u32,
    os_link: u32,
    os_link_fixed: u32,
    draw_and_capture: u32,
    pub(crate) display_hooks: [u32; 4],
    /// Every address [`System::before`] acts on (`OSLink` returns aside),
    /// and a bit `(pc >> 2) & 255` set for each.
    special: Vec<u32>,
    filter: [u64; 4],
}

fn va_or_none(a: E1, missing: &mut Vec<u32>) -> u32 {
    a.try_va().unwrap_or_else(|| {
        missing.push(a.0);
        0
    })
}

impl Addrs {
    fn new() -> Self {
        Self::with_memcpy(std::env::var("NSMBW_RUST_MEMCPY").as_deref() == Ok("1"))
    }

    fn with_memcpy(rust_memcpy: bool) -> Self {
        let memcpy = if rust_memcpy && game_version::current() == Version::E1 {
            MEMCPY.0
        } else {
            0
        };
        let mut missing = Vec::new();
        let mut va = |a: u32| va_or_none(E1(a), &mut missing);
        let return_at_once = RETURN_AT_ONCE.map(&mut va);
        let display_hooks = display::HOOKS.map(|h| va(h.0));
        let mut a = Self {
            return_at_once,
            sqrt: va(SQRT.0),
            strcmp: va(STRCMP.0),
            memcpy,
            errno: va(ERRNO.0),
            update_buffer: va(reverb::UPDATE_BUFFER.0),
            idle_loop: va(IDLE_LOOP.0),
            run_queue_bits: va(RUN_QUEUE_BITS.0),
            os_link: va(OS_LINK.0),
            os_link_fixed: va(OS_LINK_FIXED.0),
            draw_and_capture: va(light_texture::DRAW_AND_CAPTURE.0),
            display_hooks,
            special: Vec::new(),
            filter: [0; 4],
        };
        if !missing.is_empty() {
            let list: Vec<String> = missing.iter().map(|m| format!("{m:#010x}")).collect();
            eprintln!("{}: no counterpart of these USA addresses, their hooks are off: {}", game_version::current().describe(), list.join(", "));
        }
        let mut special: Vec<u32> = a.return_at_once.to_vec();
        special.extend([a.sqrt, a.strcmp, a.memcpy, a.draw_and_capture, a.update_buffer, a.idle_loop, a.os_link, a.os_link_fixed]);
        special.extend(a.display_hooks);
        special.retain(|&x| x != 0);
        special.sort_unstable();
        special.dedup();
        for &x in &special {
            let b = (x >> 2) & 255;
            a.filter[(b >> 6) as usize] |= 1 << (b & 63);
        }
        a.special = special;
        a
    }

    #[inline(always)]
    fn may_be_special(&self, pc: u32) -> bool {
        let b = (pc >> 2) & 255;
        self.filter[(b >> 6) as usize] & (1 << (b & 63)) != 0
    }
}

/// Every address [`System::before`] acts on in the version that runs
/// ([`game_version::set`] first). Recompiled code never runs through one of
/// these (`ppc-recomp` bakes this list in, and
/// [`guest_cpu::recomp::Rt::new`] checks it). The USA revision 1 memcpy
/// experiment (`NSMBW_RUST_MEMCPY=1`) uses the interpreter dispatcher.
pub fn special() -> Vec<u32> {
    Addrs::new().special
}

/// The hooks that replace a whole function: return at once (DC loops,
/// AXFX callbacks), the native reverb, [`STRCMP`], and [`SQRT`]. Runs
/// the one at `pc` if it applies, returning to `lr`; true if
/// it ran. One that
/// does not apply changes nothing, so recompiled code calls this at a call
/// to a hook (`Rt::set_hook`) instead of unwinding to the dispatcher, and
/// unwinds only when it declines ([`System::before`] then asks again).
fn replace(cpu: &mut Cpu, mem: &mut Mem, a: &Addrs, pc: u32, aux_effects: bool) -> bool {
    if pc == 0 {
        return false;
    }
    if let Some(i) = a.return_at_once.iter().position(|&r| r == pc) {
        if !aux_effects || i < DC_LOOPS {
            cpu.pc = cpu.lr;
            return true;
        }
        if i == DELAY_EXP && axfx_delay::callback_3ch(mem, cpu.gpr[3], cpu.gpr[4]) {
            cpu.pc = cpu.lr;
            return true;
        }
        if i == DELAY_EXP_DPL2 && axfx_delay::callback_4ch(mem, cpu.gpr[3], cpu.gpr[4]) {
            cpu.pc = cpu.lr;
            return true;
        }
    }
    if pc == a.update_buffer && aux_effects && reverb::update_buffer(mem, cpu.gpr[3], cpu.gpr[5], cpu.gpr[8]) {
        cpu.pc = cpu.lr;
        return true;
    }
    if pc == a.strcmp {
        if let Some(r) = ram_libc::strcmp(mem, cpu.gpr[3], cpu.gpr[4]) {
            cpu.gpr[3] = r as u32;
            cpu.pc = cpu.lr;
            return true;
        }
        return false;
    }
    // With the FPU off, f1 may still be another thread's: let the real
    // code run and take the FP-unavailable exception first.
    if pc == a.sqrt && cpu.msr & guest_cpu::MSR_FP != 0 {
        cpu.fpr[1][0] = sqrt(mem, a.errno, cpu.fpr[1][0]);
        cpu.pc = cpu.lr;
        return true;
    }
    false
}

/// Byte-copy candidate for the diagnostic validator.
fn replace_memcpy(cpu: &mut Cpu, mem: &mut Mem) -> bool {
    if !mem.copy_ram_nonoverlapping(cpu.gpr[3], cpu.gpr[4], cpu.gpr[5] as usize) {
        return false;
    }
    cpu.pc = cpu.lr;
    true
}

/// [`SQRT`]'s result, with its special cases and `errno`.
fn sqrt(mem: &mut Mem, errno: u32, x: f64) -> f64 {
    if !x.is_finite() {
        // NaN stays NaN, +inf stays +inf, -inf becomes NaN.
        let _ = mem.write_u32(errno, EDOM);
        return x + x * x;
    }
    if x == 0.0 {
        return x;
    }
    if x < 0.0 {
        let _ = mem.write_u32(errno, EDOM);
        return f64::from_bits(0x7FFF_FFFF_0000_0000);
    }
    x.sqrt()
}

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

const MODULE_LIST_HEAD: u32 = 0x8000_30c8;

fn resolve_rel_address_in_memory(
    mem: &Mem,
    address: RelAddress,
    len: usize,
    executable: bool,
) -> Option<u32> {
    let span = len.max(if executable { 4 } else { 1 });
    if address.module == 0 || span > guest_mem::MEM2_SIZE {
        return None;
    }
    // OSLink and OSUnlink maintain this list and the relocated section
    // tables. Read them from RAM so loaded snapshots need no extra metadata.
    let mut current = be32(mem.ram(MODULE_LIST_HEAD, 4)?, 0);
    let mut previous = 0;
    while current != 0 {
        let header = mem.ram(current, 20)?;
        if be32(header, 8) != previous {
            return None;
        }
        if be32(header, 0) == address.module {
            if address.section >= be32(header, 12) {
                return None;
            }
            let table = be32(header, 16);
            if table == 0 {
                return None;
            }
            let entry = mem.ram(table.checked_add(address.section.checked_mul(8)?)?, 8)?;
            let base_and_flags = be32(entry, 0);
            let base = base_and_flags & !1;
            if base == 0 || address.offset.checked_add(span as u32)? > be32(entry, 4) {
                return None;
            }
            let resolved = base.checked_add(address.offset)?;
            if executable && (base_and_flags & 1 == 0 || resolved % 4 != 0) {
                return None;
            }
            return mem.ram(resolved, span).map(|_| resolved);
        }
        previous = current;
        current = be32(header, 4);
    }
    None
}

/// A REL module after `OSLink` returned.
#[derive(Debug, Clone)]
pub struct LinkedModule {
    pub id: u32,
    pub header: u32,
    pub ok: bool,
    /// (address, size, executable) of each non-empty section.
    pub sections: Vec<(u32, u32, bool)>,
    pub at_step: u64,
}

pub use guest_cpu::{GuestCallResult, RelAddress};
pub use hw::GxRamWatch;

/// A Rust body that replaces the guest function at one address.
///
/// It receives the incoming GPRs and FPRs, returns the value for `r3`, and
/// must leave `cpu.pc = cpu.lr`; [`System::before`] does the return. Bodies
/// run under `platform::with_guest_runtime`, so their guest loads, stores and
/// calls use the same `System`.
pub type NativeBody =
    unsafe fn(&mut (dyn GuestRuntime + 'static), &[u32; 32], &[[f64; 2]; 32]) -> u32;

enum AccountedLeaf {
    Unsupported,
    Poll,
    Retired(u64),
}

impl AccountedLeaf {
    /// Runs the final instructions of a verified read-only leaf from its
    /// native pre-tail CPU state. Commit only after the tail retires.
    fn finish(
        cpu: &mut Cpu,
        mem: &mut Mem,
        mut before_tail: Cpu,
        retired: u64,
        tail_steps: u64,
    ) -> Self {
        before_tail.cycles += retired - tail_steps;
        for _ in 0..tail_steps {
            if before_tail.step(mem).is_err() {
                return Self::Unsupported;
            }
        }
        *cpu = before_tail;
        Self::Retired(retired)
    }
}

// Keep input requirements on the binding, including in the nested cache.
// Replacing a function at the same PC must replace both together.
#[derive(Clone, Copy)]
struct NativeFunction {
    body: NativeBody,
    gpr_only: bool,
}

#[derive(Clone, Copy)]
enum RegisteredBody {
    Function(NativeFunction),
    RamLibc(ram_libc::RamLibc),
    RamClearPair,
    RamConditionInit,
    RamAlarm(ram_alarm_cancel::AlarmOperation),
    RamAlarmUserData(ram_alarm_cancel::AlarmUserData),
    RamReadTimeBase,
    RamThread(ram_thread_wake::ThreadOperation),
    RamContextClear,
    RamContextInit,
    RamContextSave,
    RamContextInstallOwner,
    RamContextLoad,
    InterruptMask(interrupts::InterruptMask),
    RamCurrentRecord(threads::CurrentGuestRecord),
    RamThreadBasePriority,
    RamThreadTerminated,
    RamHeapSetCurrent,
    RamExpHeapBlockSize,
    RamUnitHeapFree,
    RamHeapListInit,
    RamHeapCall(heap::HeapOperation),
    RamMessage(ram_message::RamMessage),
    RamMessageAdaptive(ram_message::RamMessage),
    RamAffine(ram_affine::RamAffine),
    RamMatrix(ram_affine::RamMatrix),
    RamMatrixInverse(ram_affine::RamInverse),
    RamQuaternion,
    RamProjection(ram_affine::RamProjection),
    RamMatrixTail(u32, matrix_tail::MatrixKind),
    RamGxLightInit(gx_light_init::LightInit),
    RamGxMatrix(gx_matrix::MatrixUpload),
    RamGxPreloadedTail(u32),
    RamGxProjection(gx_projection::ProjectionState),
    RamGxRegisters(gx_registers::RegisterState),
    RamGxTexObj(gx_texobj::TextureObject),
    RamGxTexInitTail(u32, gx_texobj_init::Constructor),
    RamGxTlutTail(u32),
    RamGxViewport(gx_viewport::ViewportState),
    RamRotationTrig,
    RamRotationAxis,
    RamVector(ram_vector::RamVector),
    RamVectorScalar(ram_vector::RamVectorScalar),
}

impl RegisteredBody {
    fn requires_accounting(self) -> bool {
        self.leaf_return_offset().is_some()
            || self.checked_call_code().is_some()
            || matches!(
                self,
                Self::RamClearPair
                    | Self::RamLibc(ram_libc::RamLibc::Wmemcpy)
                    | Self::RamConditionInit
                    | Self::RamAlarm(_)
                    | Self::RamThread(_)
                    | Self::RamContextClear
                    | Self::RamContextInit
                    | Self::RamContextSave
                    | Self::RamContextLoad
                    | Self::InterruptMask(_)
                    | Self::RamCurrentRecord(_)
                    | Self::RamHeapSetCurrent
                    | Self::RamExpHeapBlockSize
                    | Self::RamUnitHeapFree
                    | Self::RamHeapCall(_)
                    | Self::RamMessage(_)
                    | Self::RamMatrixTail(..)
                    | Self::RamGxTlutTail(_)
                    | Self::RamGxPreloadedTail(_)
                    | Self::RamGxTexInitTail(..)
                    | Self::RamMessageAdaptive(_)
            )
    }

    fn leaf_return_offset(self) -> Option<u32> {
        match self {
            Self::RamLibc(operation) => operation.leaf_return_offset(),
            Self::RamThreadBasePriority => Some(threads::BASE_PRIORITY_BLR),
            Self::RamThreadTerminated => Some(threads::THREAD_TERMINATED_BLR),
            Self::RamReadTimeBase => Some(ram_alarm_cancel::TIME_BASE_RETURN_OFFSET),
            Self::RamAlarmUserData(_) => Some(ram_alarm_cancel::ALARM_USER_DATA_RETURN_OFFSET),
            Self::RamContextInstallOwner => Some(threads::CONTEXT_INSTALL_BOUND),
            Self::RamHeapListInit => Some(ram_init::HEAP_LIST_INIT_BLR),
            Self::RamUnitHeapFree => Some(heap::UNIT_HEAP_FREE_BLR),
            Self::RamMatrixInverse(operation) => Some(operation.return_offset()),
            Self::RamQuaternion => Some(ram_affine::QUATERNION_RETURN_OFFSET),
            Self::RamVector(ram_vector::RamVector::Normalize) => {
                Some(ram_vector::REFINED_VECTOR_RETURN_OFFSET)
            }
            Self::RamVectorScalar(operation) => Some(operation.return_offset()),
            Self::RamProjection(operation) => Some(operation.return_offset()),
            Self::RamGxLightInit(operation) => Some(operation.return_offset()),
            Self::RamGxMatrix(operation) => Some(operation.return_offset()),
            Self::RamGxProjection(operation) => Some(operation.return_offset()),
            Self::RamGxRegisters(operation) => Some(operation.return_offset()),
            Self::RamGxTexObj(operation) => Some(operation.return_offset()),
            Self::RamGxViewport(operation) => Some(operation.return_offset()),
            Self::RamRotationTrig | Self::RamRotationAxis => Some(0xac),
            _ => None,
        }
    }

    fn checked_call_code(self) -> Option<&'static [(u32, u32)]> {
        match self {
            Self::RamVector(ram_vector::RamVector::HalfAngle) => Some(&ram_vector::HALF_ANGLE_CODE),
            Self::RamLibc(operation) => operation.locale_call_code(),
            _ => None,
        }
    }

    fn exact_ram_cycle_bound(self) -> Option<u64> {
        match self {
            Self::RamContextClear => Some(threads::CONTEXT_CLEAR_MAX_CYCLES),
            Self::RamContextInit => Some(threads::CONTEXT_INIT_MAX_CYCLES),
            Self::RamContextSave => Some(threads::CONTEXT_SAVE_CYCLES),
            Self::RamCurrentRecord(_) => Some(threads::CurrentGuestRecord::MAX_CYCLES),
            Self::RamThreadBasePriority => Some(threads::BASE_PRIORITY_CYCLES),
            Self::RamUnitHeapFree => Some(heap::UNIT_HEAP_FREE_MAX_CYCLES),
            _ => None,
        }
    }

    fn writes_gx_fifo(self) -> bool {
        matches!(self, Self::RamGxMatrix(_))
            || matches!(self, Self::RamGxRegisters(operation) if operation != gx_registers::RegisterState::GetScissor)
    }

    fn supports_entry(self, cpu: &Cpu) -> bool {
        let (paired_load, paired_store) = match self {
            Self::RamMessage(ram_message::RamMessage::Init) => return true,
            Self::RamMessage(_) | Self::RamMessageAdaptive(_) => {
                return cpu.msr & MSR_EE == 0 && cpu.gpr[5] & 1 == 0;
            }
            Self::RamGxMatrix(gx_matrix::MatrixUpload::Viewport) | Self::RamGxViewport(_) => {
                (false, false)
            }
            Self::RamAffine(ram_affine::RamAffine::PairedPoint)
            | Self::RamMatrixInverse(_)
            | Self::RamQuaternion
            | Self::RamGxMatrix(_)
            | Self::RamRotationAxis
            | Self::RamVector(_) => (true, true),
            Self::RamVectorScalar(_) => (true, false),
            Self::RamMatrix(operation) => (operation.reads_matrix(), true),
            Self::RamGxProjection(gx_projection::ProjectionState::SetMatrix) => return true,
            Self::RamGxProjection(_) => (true, true),
            Self::RamRotationTrig => (false, true),
            Self::RamAffine(_) | Self::RamProjection(_) | Self::RamMatrixTail(..) => {
                (false, false)
            }
            _ => return true,
        };
        // Keep the guest's FPU-unavailable exception and lazy context switch.
        if cpu.msr & guest_cpu::MSR_FP == 0 {
            return false;
        }
        let gqr0 = cpu.gqr(0);
        // The interpreter uses float storage for both load/store tags 0..=3.
        (!paired_load || (gqr0 >> 16) & 7 < 4) && (!paired_store || gqr0 & 7 < 4)
    }
}

/// Bisecting nested bodies: NSMBW_NEST_RANGE=lo-hi,... (hex, hi exclusive), NSMBW_NEST_SKIP=a,b,...
fn nest_allowed(pc: u32) -> bool {
    static F: std::sync::OnceLock<(Vec<(u32, u32)>, std::collections::HashSet<u32>)> = std::sync::OnceLock::new();
    let (ranges, skip) = F.get_or_init(|| {
        let hex = |s: &str| u32::from_str_radix(s.trim(), 16).unwrap();
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        let r = var("NSMBW_NEST_RANGE").split(',').filter_map(|s| s.split_once('-')).map(|(a, b)| (hex(a), hex(b))).collect();
        (r, var("NSMBW_NEST_SKIP").split(',').filter(|s| !s.is_empty()).map(hex).collect())
    });
    !skip.contains(&pc) && (ranges.is_empty() || ranges.iter().any(|&(a, b)| (a..b).contains(&pc)))
}

std::thread_local! {
    /// The switched function whose Rust body is running, for the panic message.
    static RUNNING_BODY: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The `f1` a body returns (see [`set_native_f1`]).
    static NATIVE_F1: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    /// The `r4` a body returns alongside `r3` (see [`set_native_r4`]).
    static NATIVE_R4: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// Called by a body registered with [`System::register_native_float`]: the
/// value it returns in `f1`.
pub fn set_native_f1(value: f64) {
    NATIVE_F1.with(|f| f.set(Some(value)));
}

/// The `f1` the last body reported, for a checker.
pub fn take_native_f1() -> Option<f64> {
    NATIVE_F1.with(|f| f.take())
}

/// Called by a body registered with [`System::register_native_pair`]: the
/// second word it returns in `r4` alongside `r3`.
pub fn set_native_r4(value: u32) {
    NATIVE_R4.with(|r| r.set(Some(value)));
}

/// The `r4` the last body reported, for a checker.
pub fn take_native_r4() -> Option<u32> {
    NATIVE_R4.with(|r| r.take())
}

/// Runs a switched body, naming its address if the body panics (release
/// builds abort on panic, so the hook is the only place to say which one).
unsafe fn run_native(
    addr: u32,
    body: RegisteredBody,
    runtime: &mut (dyn GuestRuntime + 'static),
    gprs: &[u32; 32],
    fprs: &[[f64; 2]; 32],
    lr: u32,
) -> Option<u32> {
    let body = match body {
        RegisteredBody::Function(function) => function.body,
        RegisteredBody::RamLibc(operation) => return operation.execute(runtime.memory(), gprs),
        RegisteredBody::RamClearPair => {
            return ram_init::clear_pair(runtime.memory(), addr, gprs[3]);
        }
        RegisteredBody::RamContextClear => {
            return threads::clear_guest_context(runtime.memory(), addr, gprs[3]);
        }
        RegisteredBody::RamContextInit => {
            return threads::init_guest_context(runtime.memory(), addr, gprs, lr);
        }
        RegisteredBody::RamContextSave
        | RegisteredBody::RamContextInstallOwner
        | RegisteredBody::RamContextLoad
        | RegisteredBody::RamConditionInit
        | RegisteredBody::RamMatrixInverse(_)
        | RegisteredBody::RamQuaternion
        | RegisteredBody::RamMatrixTail(..)
        | RegisteredBody::RamGxLightInit(_)
        | RegisteredBody::RamGxMatrix(_)
        | RegisteredBody::RamGxTexObj(_)
        | RegisteredBody::RamGxTlutTail(_)
        | RegisteredBody::RamGxPreloadedTail(_)
        | RegisteredBody::RamGxTexInitTail(..)
        | RegisteredBody::RamAlarm(_)
        | RegisteredBody::RamAlarmUserData(_)
        | RegisteredBody::RamReadTimeBase
        | RegisteredBody::RamThread(_)
        | RegisteredBody::RamThreadTerminated
        | RegisteredBody::RamHeapListInit
        | RegisteredBody::RamHeapCall(_)
        | RegisteredBody::InterruptMask(_) => return None,
        RegisteredBody::RamCurrentRecord(record) => return record.read(runtime.memory(), addr),
        RegisteredBody::RamThreadBasePriority => {
            return threads::thread_base_priority(runtime.memory(), addr, gprs[3]);
        }
        RegisteredBody::RamHeapSetCurrent => {
            return heap::set_current_guest_heap(runtime.memory(), addr, gprs[13], gprs[3]);
        }
        RegisteredBody::RamExpHeapBlockSize => {
            return heap::exp_heap_block_size(runtime.memory(), addr, gprs[3]);
        }
        RegisteredBody::RamUnitHeapFree => {
            return heap::free_unit_heap(runtime.memory(), addr, gprs, lr);
        }
        RegisteredBody::RamMessage(operation) | RegisteredBody::RamMessageAdaptive(operation) => {
            return operation.execute(runtime.memory(), gprs);
        }
        RegisteredBody::RamAffine(operation) => {
            operation.execute(runtime.memory(), [gprs[3], gprs[4], gprs[5]])?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamMatrix(operation) => {
            let xyz = [fprs[1][0], fprs[2][0], fprs[3][0]];
            operation.execute(runtime.memory(), [gprs[3], gprs[4], gprs[5], gprs[6]], xyz)?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamProjection(operation) => {
            operation.execute(runtime.memory(), addr, gprs[2], gprs[3], fprs)?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamRotationTrig => {
            let trig = [fprs[1][0], fprs[2][0]];
            ram_affine::rotation_trig(runtime.memory(), gprs[2], gprs[3], gprs[4], trig)?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamRotationAxis => {
            let trig = [fprs[1][0], fprs[2][0]];
            ram_affine::rotation_axis(runtime.memory(), gprs[2], gprs[3], gprs[4], trig)?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamGxProjection(operation) => {
            operation.execute(runtime.memory(), gprs[2], gprs[3], gprs[4])?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamGxRegisters(operation) => {
            if operation != gx_registers::RegisterState::GetScissor {
                return None;
            }
            gx_registers::RegisterState::readback(
                runtime.memory(),
                gprs[2],
                [gprs[3], gprs[4], gprs[5], gprs[6]],
            )?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamGxViewport(operation) => {
            operation.execute(runtime.memory(), gprs[2], gprs[3], fprs)?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamVector(operation) => {
            operation.execute(runtime.memory(), [gprs[2], gprs[3], gprs[4], gprs[5]], fprs[1][0])?;
            return Some(gprs[3]);
        }
        RegisteredBody::RamVectorScalar(operation) => {
            set_native_f1(operation.execute(runtime.memory(), gprs[2], gprs[3], gprs[4])?);
            return Some(gprs[3]);
        }
    };
    use std::sync::atomic::{AtomicU64, Ordering};
    // Only the watchdog needs a clock. Publish the current PC on each
    // transition, even when returning to idle (PC zero) or re-entering
    // the same body between samples. Zero means no transition.
    const CHANGED: u64 = 1 << 32;
    static BODY: AtomicU64 = AtomicU64::new(0);
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        std::thread::spawn(|| {
            let mut body = 0;
            let mut since = std::time::Instant::now();
            let mut named = 0;
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let update = BODY.swap(0, Ordering::Relaxed);
                if update != 0 {
                    body = update as u32;
                    since = std::time::Instant::now();
                    continue;
                }
                let secs = since.elapsed().as_secs();
                if body != 0 && body != named && secs >= 30 {
                    eprintln!("the Rust body for {body:#010x} has run for {secs} s");
                    named = body;
                }
            }
        });
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let running = RUNNING_BODY.with(|b| b.get());
            if running != 0 {
                eprintln!("panic in the Rust body for {running:#010x}:");
            }
            previous(info);
        }));
    });
    struct RestoreBody(u32);
    impl Drop for RestoreBody {
        fn drop(&mut self) {
            BODY.store(CHANGED | u64::from(self.0), Ordering::Relaxed);
            RUNNING_BODY.with(|b| b.set(self.0));
        }
    }
    let _restore = RestoreBody(RUNNING_BODY.with(|b| b.replace(addr)));
    let _ = take_native_f1();
    BODY.store(CHANGED | u64::from(addr), Ordering::Relaxed);
    Some(body(runtime, gprs, fprs))
}

/// Runs a body with the saved entry CPU available to accounted and lockstep calls.
unsafe fn run_accounted_body(
    addr: u32,
    body: RegisteredBody,
    runtime: &mut (dyn GuestRuntime + 'static),
    cpu: &Cpu,
) -> Option<u32> {
    if matches!(body, RegisteredBody::RamContextSave) {
        return threads::save_guest_context(runtime.memory(), addr, cpu);
    }
    let outer = set_hook_entry(cpu.hook_entry_regs());
    let r3 = unsafe { run_native(addr, body, runtime, &cpu.gpr, &cpu.fpr, cpu.lr) };
    set_hook_entry(outer);
    r3
}

/// Pre-call state of a switched function, held until it returns so the body
/// can be run on a shadow machine and compared.
struct PendingNative {
    addr: u32,
    return_to: u32,
    cpu: Cpu,
    sp: u32,
    /// `cpu.exceptions` when the call began.
    exceptions: u64,
    /// `hw.ios_writes` when the call began (async IOS replies write to RAM
    /// even when MSR_EE is clear).
    ios_writes: u64,
    /// `cpu.tb_reads` when the call began (`mftb` depends on guest cycle count).
    tb_reads: u64,
    /// The OS thread that made the call, and whether another one ran before
    /// it returned (the RAM it left then includes that thread's work).
    thread: u32,
    switched: bool,
    /// A poll separated entry and return. Require an independent guest replay.
    crossed_slice: bool,
    /// Length of the live gather-pipe log when the call began.
    fifo_mark: usize,
    parent: Option<Box<SuspendedCall>>,
}

/// Why a lockstep check ended inconclusive (`NSMBW_RUST_LOCKSTEP_STATS=1`).
#[derive(Clone, Copy)]
enum Why {
    RamBodyPoll,
    DspMailbox,
    ShadowLoad,
    ExceptionOrIrq,
    IosReply,
    ThreadSwitch,
    MftbUnreplayed,
    TbInexact,
    BodyNone,
    ReplaySlicesCap,
    ReplayPagesCap,
    ExtraDirtyPages,
    ReplayMmio,
    ReplayCpuDiff,
    CrossSliceMmio,
    NestedDepthCap,
    NestedOther,
    ParentResume,
    SliceEndDrop,
    ExtendDrop,
    HleReplace,
    SliceNoReplay,
    SliceCycles,
    SliceExceptions,
    SliceTimebase,
    SliceThread,
    SliceBodyKind,
    SliceMmioBody,
    ExtendIos,
    ReplayMmioFifo,
    ExtendIrq,
}

const WHY_NAMES: [&str; 31] = [
    "ram_body_poll", "dsp_mailbox", "shadow_load", "exception_or_irq", "ios_reply", "thread_switch",
    "mftb_unreplayed", "mftb_inexact", "body_none", "replay_slices_cap", "replay_pages_cap",
    "extra_dirty_pages", "replay_mmio", "replay_cpu_diff", "cross_slice_mmio", "nested_depth_cap",
    "nested_other", "parent_resume", "slice_end_drop", "extend_drop",
    "hle_replace", "slice_no_replay", "slice_cycles", "slice_exceptions", "slice_timebase", "slice_thread",
    "slice_body_kind", "slice_mmio_body", "extend_ios", "replay_mmio_fifo",
    "extend_irq",
];

/// Parents a nested check may keep suspended at once.
const MAX_SUSPENDED: usize = 8;

const REPLAY_CYCLES: u64 = 512 * SLICE;
const REPLAY_PAGES: usize = 256;

/// After a nested check, restored entry pages are dirty on the shadow.
/// Live dirty bits cover only writes since the last shadow load.
fn replay_pages<'a>(live: &'a Mem, shadow: &'a Mem) -> impl Iterator<Item = u32> + 'a {
    live.dirty_pages()
        .chain(shadow.dirty_pages().filter(|&page| !live.is_dirty(page)))
}

/// One outer check can survive a nested hook. Keep only the original
/// contents of changed pages, never a second full copy of guest memory.
struct SuspendedCall {
    pending: PendingNative,
    pages: Vec<(u32, Vec<u8>)>,
}

impl SuspendedCall {
    /// Called before loading the child and again before its Rust body runs.
    /// At the latter point a page first dirtied by the guest child still
    /// contains the parent's entry bytes in the shadow.
    fn capture(&mut self, live: &Mem, shadow: &Mem) -> bool {
        for addr in replay_pages(live, shadow) {
            if self.pages.iter().any(|&(page, _)| page == addr) {
                continue;
            }
            if self.pages.len() == REPLAY_PAGES {
                return false;
            }
            let Some(bytes) = shadow.ram(addr, PAGE) else {
                return false;
            };
            self.pages.push((addr, bytes.to_vec()));
        }
        true
    }
}

/// The shadow's stack for the body's guest calls (inside the ignored
/// [`CALL_STACK_TOP`] area) when the original's frame is unknown.
const SHADOW_STACK_TOP: u32 = 0x9340_FFE0;

/// Some REL prologues load constants before allocating their frame. Never
/// borrow a stack adjustment from beyond the first control transfer.
fn original_frame(mem: &Mem, addr: u32, entry_r1: u32) -> Option<u32> {
    // Validate the whole window once. Only decode words up to the frame
    // allocation or first branch, and always look at the current guest code.
    let bytes = mem.ram(addr, 8 * 4)?;
    let words = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes);
    // Most prologues start with stwu, occasionally preceded by mflr r0.
    // Read live code even on this path. Indexed frames need the full decoder.
    let mut prefix = words.clone();
    let first = prefix.next()?;
    let setup = if first == 0x7c08_02a6 {
        prefix.next()?
    } else {
        first
    };
    if setup & 0xffff_8000 == 0x9421_8000 {
        return Some(u32::from((setup as i16).unsigned_abs()));
    }
    Some(prologue::frame_size_with_sp(words, entry_r1))
}

/// Begin-of-call copy of the DSP mailbox and the Hollywood IPC registers
/// (lane DE), served to the shadow body of an [`MMIO_SNAPSHOT`] check in
/// place of the live hardware.
///
/// Delegation (below) is unsound for these bodies: the DSP mailbox low
/// half (`0xCC005006`) pops the live queue, which the original has
/// already consumed from by the time the shadow runs, and the IPC
/// doorbell write (`0xCD000004` bit 0) enqueues a second request on the
/// live device. The snapshot is taken in `begin_lockstep`, before the
/// original runs, by peeking [`hw::MailboxSnapshot`]/[`hw::IpcSnapshot`]
/// -- no live register is read destructively to build it. Shadow reads
/// then replay the live read semantics against the copy (a mailbox pop
/// advances only the copy's queue; an IPC control read recomputes the
/// control word from the copied bits), and shadow writes update only
/// the copy, with the same bit updates [`Hw`] applies. Two live side
/// effects are deliberately not replicated, because no snapshot body
/// reads their result back within the call: `mail_from_cpu` queueing a
/// reply mail after a `0xCC005000`/`0xCC005002` write pair, and the IPC
/// request queue push on a control write with bit 0 set. (The CSR
/// write's reset/bootstrap queue effects are likewise not replicated;
/// see `dsp_write16`.) Queue deadlines are dropped: mails are served
/// in queue order, so a poll that the live original exits once its mail
/// becomes visible exits at once here -- the loop has no RAM effect in
/// these bodies, and the message it then reads is the same one.
struct MmioSnapshot {
    dsp: hw::MailboxSnapshot,
    ipc: hw::IpcSnapshot,
    /// SI `COMCSR` (`0xCD006434`) and `SISR` (`0xCD006438`) at entry.
    /// `CompleteTransfer` (`0x801BA800`) reads them, then clears `SISR`
    /// error bits: the live hardware no longer holds the entry value when
    /// the shadow runs.
    si: [u32; 2],
}

impl MmioSnapshot {
    fn capture(hw: &Rc<RefCell<Hw>>) -> Self {
        let (dsp, ipc) = {
            let h = hw.borrow();
            (h.mailbox_snapshot(), h.ipc_snapshot())
        };
        // SI register reads have no side effects.
        let mut port = HwPort(hw.clone());
        let si = [0xCD00_6434, 0xCD00_6438].map(|a| guest_mem::Mmio::read(&mut port, a, 4));
        Self { dsp, ipc, si }
    }

    /// `Dsp::read16` against the copy (see the struct doc for the
    /// deadline rule). Offset `0x06` pops the copy's queue.
    fn dsp_read16(&mut self, off: u32) -> u16 {
        let d = &mut self.dsp;
        match off & 0x7F {
            0x00 => d.regs[0] & 0x7FFF,
            0x04 => {
                let mail = d.queue.front().map_or(d.consumed_mail, |m| m | 0x8000_0000);
                (mail >> 16) as u16
            }
            0x06 => {
                if let Some(m) = d.queue.pop_front() {
                    d.consumed_mail = m & 0x7FFF_FFFF;
                }
                d.consumed_mail as u16
            }
            // CSR bit 10 (init code busy), as in Dsp::read16.
            0x0A => d.csr | if d.init_code_until.is_some_and(|end| d.now < end) { 0x0400 } else { 0 },
            other => d.regs[((other / 2) as usize) & 0x3F],
        }
    }

    /// `Dsp::write16` against the copy: the register store, plus the
    /// CSR interrupt-clear update. `mail_from_cpu` (offset `0x02`) and
    /// the reset/bootstrap queue effects of a CSR write are not
    /// replicated (see the struct doc).
    fn dsp_write16(&mut self, off: u32, v: u16) {
        let d = &mut self.dsp;
        let off = off & 0x7F;
        d.regs[((off / 2) as usize) & 0x3F] = v;
        if off == 0x0A {
            // CSR_INTS (AIDINT|ARINT|DSPINT), CSR_RES, CSR_ARAM_BUSY and
            // CSR_INITCODE bits, as in Dsp::write16.
            const CSR_INTS: u16 = 0x0008 | 0x0020 | 0x0080;
            let ints = (d.csr & CSR_INTS) & !(v & CSR_INTS);
            let aram_busy = d.csr & 0x0200;
            d.csr = (v & !(CSR_INTS | 0x0001 | 0x0200 | 0x0400)) | ints | aram_busy;
        }
    }

    /// `Hw::read32` for the `0x0D000` window against the copy.
    fn ipc_read32(&self, a: u32) -> u32 {
        let i = &self.ipc;
        match a & 0xFFF {
            0x00 => i.ppcmsg,
            0x04 => (i.iy2 as u32) << 5 | (i.iy1 as u32) << 4 | (i.x2 as u32) << 3 | (i.y1 as u32) << 2 | (i.y2 as u32) << 1 | i.x1 as u32,
            0x08 => i.armmsg,
            0x30 => i.hw_irq_flag,
            0x34 => i.hw_irq_mask,
            _ => *i.hollywood.get(&a).unwrap_or(&0),
        }
    }

    /// `Hw::write32` for the `0x0D000` window against the copy, minus
    /// the request-queue push on control bit 0 (see the struct doc).
    /// `0x4000_0000` is Hw's IPC IRQ flag bit.
    fn ipc_write32(&mut self, a: u32, v: u32) {
        match a & 0xFFF {
            0x00 => self.ipc.ppcmsg = v,
            0x04 => {
                let i = &mut self.ipc;
                if v & 1 != 0 {
                    i.x1 = true;
                }
                if v & 2 != 0 {
                    i.y2 = false;
                }
                if v & 4 != 0 {
                    i.y1 = false;
                }
                i.x2 = v & 8 != 0;
                i.iy1 = v & 0x10 != 0;
                i.iy2 = v & 0x20 != 0;
                if (i.y1 && i.iy1) || (i.y2 && i.iy2) {
                    i.hw_irq_flag |= 0x4000_0000;
                }
            }
            0x30 => self.ipc.hw_irq_flag &= !v,
            0x34 => self.ipc.hw_irq_mask = v,
            _ => {
                self.ipc.hollywood.insert(a, v);
            }
        }
    }

    /// Serves a read inside the snapshot windows, with the size
    /// handling of `HwPort` (a word read at `0xCC005004` is the high
    /// peek then the low pop). `None` outside the windows. Addresses
    /// are folded as `HwPort::normalize` folds them.
    fn read(&mut self, addr: u32, size: u32) -> Option<u32> {
        let a = addr & 0x0FFF_FFFF;
        if (0x0C005_000..0x0C005_080).contains(&a) {
            let off = a & 0x7F;
            return Some(match size {
                4 => {
                    let hi = self.dsp_read16(off);
                    let lo = self.dsp_read16(off + 2);
                    (u32::from(hi) << 16) | u32::from(lo)
                }
                2 => u32::from(self.dsp_read16(off)),
                _ => {
                    let h = self.dsp_read16(off & !1);
                    u32::from(if off & 1 == 0 { h >> 8 } else { h & 0xFF })
                }
            });
        }
        if size == 4 && matches!(a, 0x0D006_434 | 0x0D006_438) {
            return Some(self.si[((a - 0x0D006_434) / 4) as usize]);
        }
        if (0x0D000_000..0x0D000_100).contains(&a) {
            let w = self.ipc_read32(a & !3);
            return Some(match size {
                4 => w,
                2 => (w >> (16 - 8 * (a & 2))) & 0xFFFF,
                _ => (w >> (24 - 8 * (a & 3))) & 0xFF,
            });
        }
        None
    }

    /// Serves a write inside the snapshot windows. Returns whether the
    /// write was consumed.
    fn write(&mut self, addr: u32, size: u32, value: u32) -> bool {
        let a = addr & 0x0FFF_FFFF;
        if (0x0C005_000..0x0C005_080).contains(&a) {
            let off = a & 0x7F;
            match size {
                4 => {
                    self.dsp_write16(off, (value >> 16) as u16);
                    self.dsp_write16(off + 2, value as u16);
                }
                2 => self.dsp_write16(off, value as u16),
                _ => {
                    let old = self.dsp_read16(off & !1);
                    let v = if off & 1 == 0 { (old & 0xFF) | (value as u16) << 8 } else { (old & 0xFF00) | (value as u16 & 0xFF) };
                    self.dsp_write16(off & !1, v);
                }
            }
            return true;
        }
        if size == 4 && matches!(a, 0x0D006_434 | 0x0D006_438) {
            // `Si::write`: SISR error bits clear on 1; COMCSR interrupt bits
            // clear on 1 and TSTART's transfer effect is shadow-local.
            if a == 0x0D006_438 {
                self.si[1] &= !(value & 0x0F0F_0F0F);
            } else {
                let ints = self.si[0] & 0x9000_0000 & !(value & 0x9000_0000);
                self.si[0] = (value & !0x9000_0001) | ints;
                if value & 1 != 0 {
                    self.si[0] |= 0xA000_0000;
                    self.si[1] |= 1 << (27 - 8 * ((value >> 1) & 3));
                }
            }
            return true;
        }
        if (0x0D000_000..0x0D000_100).contains(&a) {
            match size {
                4 => self.ipc_write32(a, value),
                2 => {
                    let old = self.ipc_read32(a & !3);
                    let shift = 16 - 8 * (a & 2);
                    let mask = 0xFFFFu32 << shift;
                    self.ipc_write32(a & !3, (old & !mask) | ((value << shift) & mask));
                }
                _ => {
                    let old = self.ipc_read32(a & !3);
                    let shift = 24 - 8 * (a & 3);
                    let mask = 0xFFu32 << shift;
                    self.ipc_write32(a & !3, (old & !mask) | ((value << shift) & mask));
                }
            }
            return true;
        }
        false
    }
}

/// Records shadow hardware accesses so RAM-only calls can decline them.
///
/// For the pure-read bodies in [`MMIO_READ_DELEGATE`] reads are delegated
/// to the live hardware while their check runs (see `finish_lockstep`):
/// the original has just read the same registers live within the same
/// slice, so the values match. Writes are never delegated (a delegated
/// write would reach the device twice, on top of the original's), and no
/// other body delegates: a destructive read (the DSP mailbox low half
/// pops the queue) or a poll loop would disagree with, or steal from,
/// the live original that already consumed the value. The bodies in
/// [`MMIO_SNAPSHOT`] instead serve their DSP/IPC window from the
/// begin-of-call snapshot above; every other window still reads 0.
struct ShadowMmio {
    /// Any MMIO access, gather pipe included.
    accessed: Rc<Cell<bool>>,
    /// An access other than a gather-pipe write (those are in `fifo`).
    other: Rc<Cell<bool>>,
    /// Bytes written to the gather pipe, in program order.
    fifo: Rc<RefCell<FifoLog>>,
    /// Writer attribution is on (`NSMBW_RUST_LOCKSTEP_STATS`).
    diag: Rc<Cell<bool>>,
    /// The Rust body running now: the outermost one, or the nested callee
    /// between its `enter_frame` and `leave_frame`.
    active: Rc<Cell<u32>>,
    hw: Rc<RefCell<Option<Rc<RefCell<Hw>>>>>,
    /// Live only for the duration of an [`MMIO_SNAPSHOT`] check; set in
    /// `begin_lockstep` and cleared by every `load`.
    snapshot: Rc<RefCell<Option<MmioSnapshot>>>,
}

/// Bytes a run wrote to the GX gather pipe (`0xCC008000`), for comparing the
/// original's output with the body's byte for byte. Past the cap the log is
/// unusable (`overflow`) and the check stays inconclusive.
#[derive(Default)]
struct FifoLog {
    bytes: Vec<u8>,
    overflow: bool,
    /// Diagnostics only: `(offset, body)` where the Rust body doing the
    /// writing changed, so a differing byte can be traced to a nested callee.
    spans: Vec<(usize, u32)>,
}

const FIFO_LOG_CAP: usize = 64 * 1024;

impl FifoLog {
    /// Notes that `pc` is the body writing from here on.
    fn note_writer(&mut self, pc: u32) {
        if self.spans.last().map(|s| s.1) != Some(pc) {
            self.spans.push((self.bytes.len(), pc));
        }
    }

    /// The body that wrote byte `at`.
    fn writer_of(&self, at: usize) -> Option<u32> {
        self.spans.iter().rev().find(|s| s.0 <= at).map(|s| s.1)
    }

    fn push(&mut self, addr: u32, size: u32, value: u32) {
        if self.bytes.len() + size as usize > FIFO_LOG_CAP {
            self.overflow = true;
        } else {
            self.bytes.extend_from_slice(&value.to_be_bytes()[4 - size as usize..]);
        }
        let _ = addr;
    }
}

/// Where two gather-pipe logs first differ: the offset and the eight bytes
/// from 4 before it, body's then original's (`--` past a log's end).
fn first_fifo_diff(body: &[u8], orig: &[u8]) -> usize {
    body.iter().zip(orig).position(|(a, b)| a != b).unwrap_or(body.len().min(orig.len()))
}

/// ` nested=[..]` (the bodies this check's body called) and, with a
/// differing gather byte `at`, ` fifo_writer=0x..` (the body that wrote it).
fn attribution(nested: &[u32], body_fifo: &FifoLog, at: Option<usize>) -> String {
    let mut text = String::new();
    if !nested.is_empty() {
        let list: Vec<String> = nested.iter().map(|pc| format!("{pc:#010x}")).collect();
        text.push_str(&format!(" nested=[{}]", list.join(", ")));
    }
    if let Some(pc) = at.and_then(|at| body_fifo.writer_of(at)) {
        text.push_str(&format!(" fifo_writer={pc:#010x}"));
    }
    text
}

fn fifo_diff_text(body: &[u8], orig: &[u8]) -> String {
    let at = first_fifo_diff(body, orig);
    let window = |log: &[u8]| {
        (at.saturating_sub(4)..at.saturating_sub(4) + 8)
            .map(|i| log.get(i).map_or(String::from("--"), |b| format!("{b:02x}")))
            .collect::<String>()
    };
    format!("@{at:#x} (window from {:#x}) body={} orig={}", at.saturating_sub(4), window(body), window(orig))
}

/// A gather-pipe store (`0x0C008000` window) of 1, 2 or 4 bytes.
fn is_gather_write(addr: u32, size: u32) -> bool {
    matches!(size, 1 | 2 | 4) && (addr & 0x0FFF_FFFF) >> 12 == 0x0C008
}

/// The live machine's MMIO: [`HwPort`], plus a copy of the gather-pipe bytes
/// written while a lockstep check is running.
struct LivePort {
    hw: HwPort,
    log: Rc<RefCell<FifoLog>>,
    recording: Rc<Cell<bool>>,
}

impl guest_mem::Mmio for LivePort {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        guest_mem::Mmio::read(&mut self.hw, addr, size)
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        if self.recording.get() && is_gather_write(addr, size) {
            self.log.borrow_mut().push(addr, size, value);
        }
        guest_mem::Mmio::write(&mut self.hw, addr, size, value);
    }
}

impl guest_mem::Mmio for ShadowMmio {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        self.accessed.set(true);
        self.other.set(true);
        if let Some(snap) = self.snapshot.borrow_mut().as_mut() {
            if let Some(v) = snap.read(addr, size) {
                return v;
            }
        }
        match self.hw.borrow().as_ref() {
            Some(hw) => guest_mem::Mmio::read(&mut HwPort(hw.clone()), addr, size),
            None => 0,
        }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        self.accessed.set(true);
        if is_gather_write(addr, size) {
            let mut log = self.fifo.borrow_mut();
            if self.diag.get() {
                log.note_writer(self.active.get());
            }
            log.push(addr, size, value);
            return;
        }
        self.other.set(true);
        if let Some(snap) = self.snapshot.borrow_mut().as_mut() {
            if snap.write(addr, size, value) {
                return;
            }
        }
    }
}

/// Pure-read MMIO bodies whose lockstep check delegates shadow reads to
/// the live hardware (see [`ShadowMmio`]): `DSPCheckMailFromDSP` (a
/// non-destructive mailbox peek), `AIGetDMABytesLeft` (a pure counter
/// read) and `IPCReadReg` (the IPC register table). The DSP mailbox
/// reader `0x801D5700` is not listed here: its low-halfword read pops
/// the mailbox queue, so a delegated read would take the next message;
/// it and the other destructive/poll bodies below are checked against
/// a begin-of-call snapshot instead (lane DE).
const MMIO_READ_DELEGATE: &[u32] = &[0x801D_56F0, 0x8019_F1A0, 0x8022_4340];

/// Bodies whose only lockstep early-out is a timebase-read count
/// difference (lane EF): the live original reads `mftb` in I2C/GX delay
/// leaves (0x801BE480) whose value feeds no RAM output, so the shadow
/// check proceeds; a shadow delay loop that spins on the frozen shadow
/// timebase still fails loudly by step limit, never silently passes.
const TB_TIMING_EXEMPT: &[u32] = &[0x801B_EF50, 0x801B_EEE0, 0x801C_0020, 0x801A_B5B0];

/// Destructive/poll MMIO bodies whose lockstep check serves the DSP
/// mailbox and Hollywood IPC windows from a begin-of-call snapshot
/// (see [`MmioSnapshot`]): `DSPReadMailFromDSP` (the low-halfword read
/// pops the queue), the DSP IRQ dispatcher `0x801D5990` (polls the
/// ready bit, reads -- popping -- one mail, then writes commands back
/// through the mailbox), and the IPC reply/interrupt handlers
/// `0x802243C0`/`0x80224620` (read the arm message and control words,
/// write the control/IRQ words and the doorbell). Writes stay
/// shadow-local in all four: a delegated IPC control write with bit 0
/// set would enqueue a duplicate request on the live device.
const MMIO_SNAPSHOT: &[u32] = &[0x801D_5700, 0x801D_5990, 0x8022_43C0, 0x8022_4620, 0x801B_A800];

/// A CPU and RAM that run the body for validation without touching the live
/// machine. Guest calls the body makes run here too.
struct ShadowRuntime {
    replay_slices: bool,
    cpu: Cpu,
    mem: Mem,
    blocks: Blocks,
    /// Blocks that stop at every [`Addrs::special`] pc, for replaying a
    /// cross-slice call the way the live machine ran it. Built on first use.
    replay_blocks: Option<Blocks>,
    mmio_accessed: Rc<Cell<bool>>,
    mmio_other: Rc<Cell<bool>>,
    fifo: Rc<RefCell<FifoLog>>,
    diag: Rc<Cell<bool>>,
    active: Rc<Cell<u32>>,
    /// Diagnostics: entered bodies, innermost last, and the distinct ones
    /// (at most 16) this check's body called.
    body_stack: Vec<u32>,
    nested: Vec<u32>,
    /// The outermost body of this check.
    outer: u32,
    /// Live hardware for delegated MMIO reads; set only for the duration
    /// of a [`MMIO_READ_DELEGATE`] check and cleared by every `load`.
    mmio_hw: Rc<RefCell<Option<Rc<RefCell<Hw>>>>>,
    /// Begin-of-call DSP/IPC snapshot for an [`MMIO_SNAPSHOT`] check;
    /// set in `begin_lockstep` for the duration of the shadow run and
    /// cleared by every `load`.
    mmio_snapshot: Rc<RefCell<Option<MmioSnapshot>>>,
    /// Where the body's guest calls start their stack. Set per check to the
    /// original's own frame (entry `sp` minus its `stwu` size), so callees
    /// that read stack bytes nobody wrote see the same leftovers as in the
    /// original; [`SHADOW_STACK_TOP`] otherwise.
    stack_top: u32,
}

impl ShadowRuntime {
    /// Starts attributing gather-pipe writes and nested calls to `outer`.
    fn begin_attribution(&mut self, outer: u32) {
        self.outer = outer;
        self.active.set(outer);
        self.body_stack.clear();
        self.nested.clear();
    }

    fn new() -> Self {
        let mmio_accessed = Rc::new(Cell::new(false));
        let mmio_other = Rc::new(Cell::new(false));
        let fifo = Rc::new(RefCell::new(FifoLog::default()));
        let diag = Rc::new(Cell::new(std::env::var_os("NSMBW_RUST_LOCKSTEP_STATS").is_some_and(|v| v != "0")));
        let active = Rc::new(Cell::new(0));
        let mmio_hw = Rc::new(RefCell::new(None));
        let mmio_snapshot = Rc::new(RefCell::new(None));
        Self {
            replay_slices: std::env::var("NSMBW_RUST_LOCKSTEP_REPLAY").as_deref() == Ok("1"),
            cpu: Cpu::new(),
            mem: Mem::new(Box::new(ShadowMmio {
                accessed: mmio_accessed.clone(),
                other: mmio_other.clone(),
                fifo: fifo.clone(),
                diag: diag.clone(),
                active: active.clone(),
                hw: mmio_hw.clone(),
                snapshot: mmio_snapshot.clone(),
            })),
            blocks: Blocks::new(&[]),
            replay_blocks: None,
            mmio_accessed,
            mmio_other,
            fifo,
            diag,
            active,
            body_stack: Vec::new(),
            nested: Vec::new(),
            outer: 0,
            mmio_hw,
            mmio_snapshot,
            stack_top: SHADOW_STACK_TOP,
        }
    }

    /// Makes the shadow's RAM equal to the live RAM and restores the entry
    /// CPU. Only the pages either side wrote since the last call are copied:
    /// the rest are still equal.
    fn load(&mut self, cpu: &Cpu, live: &Mem) -> bool {
        self.mmio_accessed.set(false);
        self.mmio_other.set(false);
        *self.fifo.borrow_mut() = FifoLog::default();
        self.mmio_hw.borrow_mut().take();
        self.mmio_snapshot.borrow_mut().take();
        self.mem.track_writes();
        for (base, len) in RAM_REGIONS {
            for at in (0..len).step_by(PAGE) {
                let addr = base + at as u32;
                if !live.is_dirty(addr) && !self.mem.is_dirty(addr) {
                    continue;
                }
                let n = PAGE.min(len - at);
                let (Some(src), Some(dst)) = (live.ram(addr, n), self.mem.ram_mut(addr, n)) else {
                    return false;
                };
                dst.copy_from_slice(src);
            }
        }
        live.clear_dirty();
        self.mem.clear_dirty();
        self.cpu = cpu.clone();
        true
    }

    fn call_guest(&mut self, addr: u32, gprs: &[u32], fprs: &[f64]) -> Result<GuestCallResult, String> {
        self.call_guest_at(addr, gprs, fprs, self.stack_top)
    }

    fn call_guest_at(
        &mut self,
        addr: u32,
        gprs: &[u32],
        fprs: &[f64],
        stack_top: u32,
    ) -> Result<GuestCallResult, String> {
        const RETURN: u32 = 0x8000_1800; // never executed: the call stops here
        if gprs.len() > 8 || fprs.len() > 8 {
            return Err("shadow call exceeds the argument registers".into());
        }
        // The DC range helpers are answered in closed form instead of
        // stepped (lane DD): DCInvalidateRange (0x801AC440, `dcbi`),
        // DCFlushRange (0x801AC470, `dcbf` + `sc`), DCStoreRange
        // (0x801AC4A0, `dcbst` + `sc`) and DCZeroRange (0x801AC530, `dcbz`)
        // are 11-12 instruction leaves with no callees and no RAM stores
        // except DCZeroRange's `dcbz` zero-fill. Stepped on the shadow they
        // cannot finish: the `sc` forms trap to the system-call exception
        // vector (interp opcode 17) and never reach RETURN, burning the
        // 1M-step limit below, and the loops are caller-sized (3 steps per
        // 32-byte line: a >10.6 MiB range exceeds the limit by itself).
        // The exit registers are the listing's: size 0 returns `start`
        // unchanged, otherwise r3 = start + 32*blocks and r4 = blocks with
        // blocks = (size + (start & 31) + 31) >> 5 (wrapping adds, as the
        // `rlwinm`s compute it); f1 is untouched. `dcbi`/`dcbf`/`dcbst`/`sc`
        // change no RAM in this emulator (interp cache hints are no-ops,
        // and live execution already returns at once from the first three
        // via `RETURN_AT_ONCE`), while `dcbz` zero-fills the aligned lines
        // it covers, first line included, so DCZeroRange fills here. A
        // range leaving RAM errors without the stepped loop's partial
        // zero-fill; the calling body faults either way. Shadow only: this
        // is `ShadowRuntime`, never the live `System::call_guest`.
        if matches!(addr, 0x801A_C440 | 0x801A_C470 | 0x801A_C4A0 | 0x801A_C530) {
            let start = gprs.first().copied().unwrap_or(self.cpu.gpr[3]);
            let size = gprs.get(1).copied().unwrap_or(self.cpu.gpr[4]);
            let f1 = fprs.first().copied().unwrap_or(self.cpu.fpr[1][0]);
            if size == 0 {
                return Ok(GuestCallResult { r3: start, r4: size, f1, r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]) });
            }
            let blocks = size.wrapping_add(start & 0x1f).wrapping_add(0x1f) >> 5;
            if blocks == 0 {
                // Wrapping size: ctr underflows to ~2^32 lines in the
                // listing's loop, which the stepped path reports with
                // the same step-limit error.
                return Err("shadow call did not return".into());
            }
            if addr == 0x801A_C530 {
                let total = (blocks as usize) * 32;
                let Some(range) = self.mem.ram_mut(start & !31, total) else {
                    return Err("shadow call fault: dcbz outside RAM".into());
                };
                range.fill(0);
            }
            return Ok(GuestCallResult {
                r3: start.wrapping_add(blocks << 5),
                r4: blocks,
                f1,
                r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]),
            });
        }
        // The time-base replay cursor must outlive this call's register restore.
        let replay = self.cpu.tb_replay.take();
        let mut saved = self.cpu.clone();
        self.cpu.tb_replay = replay;
        self.cpu.gpr[1] = stack_top;
        self.cpu.gpr[3..3 + gprs.len()].copy_from_slice(gprs);
        for (register, &value) in self.cpu.fpr[1..].iter_mut().zip(fprs) {
            register[0] = value;
        }
        self.cpu.lr = RETURN;
        self.cpu.pc = addr;
        let mut steps = 0u64;
        while self.cpu.pc != RETURN {
            // FP override without touching the guest-visible MSR: guest code
            // reading MSR (mfmsr, e.g. OSDisableInterrupts) must see the true
            // value, not a forced MSR_FP (lane DA). Re-asserted per block
            // because guest mtmsr/rfi may clear it.
            self.cpu.msr |= guest_cpu::MSR_FP_FORCE;
            let (n, _) = self
                .cpu
                .run_block(&mut self.mem, &mut self.blocks)
                .map_err(|e| format!("shadow call fault: {e:?}"))?;
            // At least one per block, so a block that runs nothing cannot spin.
            steps += u64::from(n).max(1);
            if steps > 1_000_000 {
                return Err("shadow call did not return".into());
            }
        }
        let result = GuestCallResult {
            r3: self.cpu.gpr[3],
            r4: self.cpu.gpr[4],
            f1: self.cpu.fpr[1][0],
            r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]),
        };
        saved.tb_replay = self.cpu.tb_replay.take();
        self.cpu = saved;
        Ok(result)
    }

    /// Prove the live return is reproducible from entry RAM without hardware
    /// advances. This check has no stack, FIFO or ABI exemptions. Preserve
    /// entry bytes for the Rust run. A replay writing any additional page
    /// cannot be rewound here, so decline it. On rejection the next load
    /// resynchronizes every page dirtied by either machine.
    fn replay_return(&mut self, pending: &PendingNative, live: &Mem, cpu: &mut Cpu, addrs: &Addrs, aux_effects: bool, tb_log: Option<&guest_cpu::TbLog>, live_fifo: Option<&[u8]>, fifo: (u32, u32)) -> Result<(), Why> {
        let elapsed = cpu.cycles.saturating_sub(pending.cpu.cycles);
        if elapsed > REPLAY_CYCLES {
            return Err(Why::ReplaySlicesCap);
        }
        let mut saved = Vec::new();
        for page in replay_pages(live, &self.mem) {
            if saved.len() == REPLAY_PAGES {
                return Err(Why::ReplayPagesCap);
            }
            let Some(bytes) = self.mem.ram(page, PAGE) else {
                return Err(Why::ReplayPagesCap);
            };
            saved.push((page, bytes.to_vec()));
        }
        // The live original's time-base reads, served in order to the replay.
        self.cpu.tb_replay = tb_log.map(|log| Box::new(guest_cpu::TbLog { next: 0, bad: false, ..log.clone() }));
        let steps = self.run_function_replaced(pending.addr, pending.return_to, elapsed, addrs, aux_effects);
        let tb_exact = match self.cpu.tb_replay.take() {
            Some(log) => !log.bad && log.next == log.reads.len(),
            None => true,
        };
        if !tb_exact {
            return Err(Why::TbInexact);
        }
        if steps != Some(elapsed)
            || self.cpu.calls != cpu.calls
            || !same_cpu_state(&mut self.cpu, cpu)
        {
            return Err(if self.mmio_other.get() { Why::ReplayMmio } else { Why::ReplayCpuDiff });
        }
        if self.mmio_other.get() {
            return Err(Why::ReplayMmio);
        }
        // Gather-pipe stores are the one MMIO the replay may make, and only if
        // they are exactly the bytes the live original wrote: the live FIFO
        // RAM then holds bursts the shadow never published, so that range is
        // skipped for such a call and for no other.
        let replayed_fifo = std::mem::take(&mut *self.fifo.borrow_mut());
        if replayed_fifo.overflow || live_fifo.is_none_or(|live| live != replayed_fifo.bytes) {
            return Err(Why::ReplayMmioFifo);
        }
        let ignore: &[(u32, u32)] = if replayed_fifo.bytes.is_empty() { &[] } else { &[fifo] };
        if self
            .mem
            .dirty_pages()
            .any(|page| !saved.iter().any(|&(addr, _)| addr == page))
        {
            return Err(Why::ExtraDirtyPages);
        }
        if first_ram_difference(&self.mem, live, ignore, None).is_some() {
            return Err(Why::ReplayCpuDiff);
        }
        for (page, bytes) in saved {
            self.mem
                .ram_mut(page, PAGE)
                .unwrap()
                .copy_from_slice(&bytes);
        }
        self.cpu = pending.cpu.clone();
        Ok(())
    }

    /// [`Self::run_function`] for a replay of the live run: where the live
    /// dispatcher took a [`replace`] shortcut (strcmp, sqrt, the reverb, the
    /// return-at-once hooks) the replay takes the same one, since the live
    /// original never ran that code. `replace` is a pure function of the CPU
    /// and RAM, so a replay that disagrees with live still disagrees.
    fn run_function_replaced(
        &mut self,
        entry: u32,
        return_to: u32,
        max_steps: u64,
        addrs: &Addrs,
        aux_effects: bool,
    ) -> Option<u64> {
        let entry_sp = self.cpu.gpr[1];
        self.cpu.pc = entry;
        let blocks = self.replay_blocks.get_or_insert_with(|| Blocks::new(&addrs.special));
        let mut steps = 0u64;
        while !(self.cpu.pc == return_to && self.cpu.gpr[1] == entry_sp) {
            let pc = self.cpu.pc;
            // The entry pc itself is the call being replayed, not a nested one.
            if pc != entry && addrs.may_be_special(pc) && replace(&mut self.cpu, &mut self.mem, addrs, pc, aux_effects) {
                continue;
            }
            let (n, _) = self.cpu.run_block(&mut self.mem, blocks).ok()?;
            steps += u64::from(n).max(1);
            if steps > max_steps {
                return None;
            }
        }
        Some(steps)
    }

    /// Runs the guest function at `entry` on the shadow until it returns to
    /// `return_to`. Supplied code spans bound the skipped instructions to
    /// those covered by the live dispatcher's observer checks.
    fn run_function(
        &mut self,
        entry: u32,
        return_to: u32,
        max_steps: u64,
        code: &[(u32, u32)],
    ) -> Option<u64> {
        let entry_sp = self.cpu.gpr[1];
        self.cpu.pc = entry;
        let mut steps = 0u64;
        while !(self.cpu.pc == return_to && self.cpu.gpr[1] == entry_sp) {
            let block_start = self.cpu.pc;
            let max_block_steps = if code.is_empty() {
                u32::MAX
            } else {
                let &(_, last) = code
                    .iter()
                    .find(|&&(start, last)| (start..=last).contains(&block_start))?;
                (last - block_start) / 4 + 1
            };
            let (n, _) = self.cpu.run_block(&mut self.mem, &mut self.blocks).ok()?;
            if n > max_block_steps {
                return None;
            }
            steps += u64::from(n).max(1);
            if steps > max_steps {
                return None;
            }
        }
        Some(steps)
    }
}

/// Interprets a verified instruction path through its terminal instruction.
fn run_through(cpu: &mut Cpu, mem: &mut Mem, terminal: u32, cycles: u64) -> bool {
    for step in 1..=cycles {
        if (cpu.pc == terminal) != (step == cycles) || cpu.step(mem).is_err() {
            return false;
        }
    }
    true
}

fn same_cpu_state(a: &mut Cpu, b: &mut Cpu) -> bool {
    let mut a_state = Snap::saver();
    let mut b_state = Snap::saver();
    a.snap(&mut a_state);
    b.snap(&mut b_state);
    a_state.into_bytes() == b_state.into_bytes()
        && a.exceptions == b.exceptions
        && a.tb_reads == b.tb_reads
}

impl GuestRuntime for ShadowRuntime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn resolve_rel_address(&self, address: guest_cpu::RelAddress, len: usize, executable: bool) -> Option<u32> {
        resolve_rel_address_in_memory(&self.mem, address, len, executable)
    }

    fn call_registers(&mut self, addr: u32, gprs: &[u32], fprs: &[f64]) -> Result<GuestCallResult, String> {
        self.call_guest(addr, gprs, fprs)
    }

    fn replace_f31(&mut self, value: [f64; 2]) -> Option<[f64; 2]> {
        Some(std::mem::replace(&mut self.cpu.fpr[31], value))
    }

    /// Lowers the guest-call stack by the original's frame at `addr`, as its
    /// own callees would see it.
    fn enter_frame(&mut self, addr: u32) -> u32 {
        if self.diag.get() {
            self.body_stack.push(addr);
            self.active.set(addr);
            if self.nested.len() < 16 && !self.nested.contains(&addr) {
                self.nested.push(addr);
            }
        }
        let saved = self.stack_top;
        if let Some(size) = original_frame(&self.mem, addr, self.stack_top) {
            self.stack_top = self.stack_top.wrapping_sub(size);
        }
        saved
    }

    fn leave_frame(&mut self, saved: u32) {
        if self.diag.get() {
            self.body_stack.pop();
            self.active.set(self.body_stack.last().copied().unwrap_or(self.outer));
        }
        self.stack_top = saved;
    }

    /// The body's guest calls already start at the original's frame.
    fn frame_base(&mut self) -> u32 {
        self.stack_top
    }

    /// As the live machine's: scratch at [`CALL_SCRATCH`], stack words from
    /// `r1 + 8`. Both areas are in the checker's ignore ranges, and the shadow
    /// is reloaded for every check, so nothing is restored.
    fn call_frame_with_scratch(
        &mut self,
        addr: u32,
        gprs: &[GuestWord],
        fprs: &[f64],
        stack: &[u8],
        scratch: &mut [u8],
    ) -> Result<GuestCallResult, String> {
        let len = scratch.len();
        if gprs.len() > 8 || fprs.len() > 8 || len > CALL_SCRATCH_CAPACITY || stack.len() > CALL_STACK_ARG_CAPACITY {
            return Err("shadow call exceeds the argument registers, scratch or stack area".into());
        }
        let mut words = [0; 8];
        for (word, arg) in words.iter_mut().zip(gprs) {
            *word = match *arg {
                GuestWord::Immediate(value) => value,
                GuestWord::ScratchOffset(offset) if offset < len => CALL_SCRATCH + offset as u32,
                GuestWord::ScratchOffset(_) => return Err("guest scratch offset is outside the buffer".into()),
            };
        }
        self.mem.ram_mut(CALL_SCRATCH, len).ok_or("scratch memory")?.copy_from_slice(scratch);
        let stack_top = self.stack_top - stack.len().next_multiple_of(16) as u32;
        if !stack.is_empty() {
            self.mem
                .ram_mut(stack_top + CALL_STACK_LINKAGE as u32, stack.len())
                .ok_or("guest call stack")?
                .copy_from_slice(stack);
        }
        let result = self.call_guest_at(addr, &words[..gprs.len()], fprs, stack_top);
        if result.is_ok() {
            scratch.copy_from_slice(self.mem.ram(CALL_SCRATCH, len).ok_or("scratch memory")?);
        }
        result
    }
}

/// The granularity of [`Mem::is_dirty`].
const PAGE: usize = 1 << guest_mem::CODE_PAGE_SHIFT;

const RAM_REGIONS: [(u32, usize); 3] = [
    (0x8000_0000, MEM1_SIZE),
    (0x9000_0000, MEM2_SIZE),
    (0xE000_0000, LOCKED_CACHE_SIZE),
];

/// First differing guest address outside `ignore`, or `None` if equal.
///
/// With `entry_sp`, a word where one side holds an address in the guest-call
/// stack and the other an address near `entry_sp` is not a difference: game
/// code that stores a pointer to its own stack slot gets the body's call
/// stack on one side and the original's stack on the other.
/// A page neither machine wrote since they were last made equal
/// ([`ShadowRuntime::load`]) is skipped.
fn first_ram_difference(a: &Mem, b: &Mem, ignore: &[(u32, u32)], entry_sp: Option<u32>) -> Option<u32> {
    let ignored = |addr: u32| ignore.iter().any(|&(lo, hi)| addr >= lo && addr < hi);
    let call_stack = |w: u32| (CALL_STACK_TOP.saturating_sub(0x10000)..=CALL_STACK_TOP + 0x10).contains(&w);
    // A body hands guest callees the address of a `GuestLocal` where the
    // original used its own stack slot; a callee that stores that address
    // leaves a guest-locals pointer on one side and a stack pointer on
    // the other. They are the same local, as with the call stack above.
    let guest_local = |w: u32| (GUEST_LOCALS.0..GUEST_LOCALS.1).contains(&w);
    let stack_twins = |wa: u32, wb: u32| {
        entry_sp.is_some_and(|sp| {
            let near = |w: u32| (sp.saturating_sub(0x10000)..sp.saturating_add(0x1000)).contains(&w);
            let local = |w: u32| call_stack(w) || guest_local(w);
            (local(wa) && near(wb)) || (local(wb) && near(wa))
        })
    };
    for (base, len) in RAM_REGIONS {
        let (Some(x), Some(y)) = (a.ram(base, len), b.ram(base, len)) else {
            return Some(base);
        };
        let mut i = 0;
        while i < len {
            // Equal 4 KiB blocks are skipped with one slice compare: a byte
            // loop over 88 MB on every check made big gates take hours.
            // Unwritten ones are not even compared.
            if i % PAGE == 0 {
                let end = (i + PAGE).min(len);
                let page = base + i as u32;
                if (!a.is_dirty(page) && !b.is_dirty(page)) || x[i..end] == y[i..end] {
                    i = end;
                    continue;
                }
            }
            let addr = base.wrapping_add(i as u32);
            if x[i] != y[i] && !ignored(addr) {
                let w = i & !3;
                if w + 4 <= len {
                    let word = |m: &[u8]| u32::from_be_bytes(m[w..w + 4].try_into().unwrap());
                    if stack_twins(word(x), word(y)) {
                        i = w + 4;
                        continue;
                    }
                }
                return Some(addr);
            }
            i += 1;
        }
    }
    None
}

fn ignore_ranges(entry_sp: u32, return_sp: u32) -> [(u32, u32); 6] {
    [
        (entry_sp.saturating_sub(0x4000), entry_sp.saturating_add(0x1000)),
        (return_sp.saturating_sub(0x4000), return_sp.saturating_add(0x1000)),
        (CALL_STACK_TOP.saturating_sub(0x8000), CALL_STACK_TOP.saturating_add(0x1000)),
        (CALL_SCRATCH.saturating_sub(0x1000), CALL_SCRATCH.saturating_add(0x1000)),
        (CURRENT_THREAD, CURRENT_THREAD.saturating_add(0x10)),
        GUEST_LOCALS,
    ]
}

fn copy_all_ram(src: &Mem, dst: &mut Mem) {
    for (base, len) in RAM_REGIONS {
        if let (Some(s), Some(d)) = (src.ram(base, len), dst.ram_mut(base, len)) {
            d.copy_from_slice(s);
        }
    }
}

fn copy_ranges(src: &Mem, dst: &mut Mem, ranges: &[(u32, u32)]) {
    for &(lo, hi) in ranges {
        for (base, len) in RAM_REGIONS {
            let start = base.max(lo);
            let end = (base + len as u32).min(hi);
            if start < end {
                if let (Some(s), Some(d)) = (src.ram(start, (end - start) as usize), dst.ram_mut(start, (end - start) as usize)) {
                    d.copy_from_slice(s);
                }
            }
        }
    }
}

/// Every direct return needs to know whether to preserve r3. Use an exact
/// bit per aligned MEM1 entry, keeping unusual addresses distinct.
#[derive(Default)]
struct VoidBodies {
    bits: Vec<u64>,
    other: std::collections::HashSet<u32>,
}

impl VoidBodies {
    fn word(addr: u32) -> Option<usize> {
        let offset = addr.wrapping_sub(0x8000_0000) as usize;
        (offset < MEM1_SIZE && offset & 3 == 0).then_some(offset / 4)
    }

    fn insert(&mut self, addr: u32) {
        if let Some(word) = Self::word(addr) {
            if self.bits.is_empty() {
                self.bits = vec![0; MEM1_SIZE / 4 / 64];
            }
            self.bits[word / 64] |= 1 << (word % 64);
        } else {
            self.other.insert(addr);
        }
    }

    fn remove(&mut self, addr: u32) {
        if let Some(word) = Self::word(addr) {
            if let Some(bits) = self.bits.get_mut(word / 64) {
                *bits &= !(1 << (word % 64));
            }
        } else {
            self.other.remove(&addr);
        }
    }

    #[inline]
    fn contains(&self, addr: &u32) -> bool {
        match Self::word(*addr) {
            Some(word) => self
                .bits
                .get(word / 64)
                .is_some_and(|b| b >> (word % 64) & 1 != 0),
            None => self.other.contains(addr),
        }
    }
}

/// One bit per MEM1 instruction: whether a body may be registered there.
/// Empty until the first one is.
#[derive(Default)]
struct BodyFilter {
    bits: Vec<u64>,
    /// Hints into the sorted table. Linking a module can shift indices,
    /// so always check the address and read the body from the live table.
    recent: Vec<Cell<usize>>,
    /// Validated nested bindings, tagged with the PC and the size of the
    /// append-only disabled set. Retaining a subset rebuilds the filter.
    nested: Vec<Option<(u32, usize, NativeFunction)>>,
    /// A body outside MEM1: every address there may have one.
    elsewhere: bool,
}

impl BodyFilter {
    const SLOTS: usize = 8192;

    fn slot(pc: u32) -> usize {
        (pc as usize >> 4) & (Self::SLOTS - 1)
    }

    fn insert(&mut self, addr: u32) {
        if let Some(slot) = self.nested.get_mut(Self::slot(addr)) {
            *slot = None;
        }
        let word = (addr.wrapping_sub(0x8000_0000) >> 2) as usize;
        if word >= MEM1_SIZE / 4 {
            self.elsewhere = true;
            return;
        }
        if self.bits.is_empty() {
            self.bits = vec![0; MEM1_SIZE / 4 / 64];
            self.recent = vec![Cell::new(0); Self::SLOTS];
        }
        self.bits[word / 64] |= 1 << (word % 64);
    }

    #[inline(always)]
    fn may_contain(&self, pc: u32) -> bool {
        let word = (pc.wrapping_sub(0x8000_0000) >> 2) as usize;
        if word >= MEM1_SIZE / 4 {
            return self.elsewhere;
        }
        self.bits.get(word / 64).is_some_and(|b| b >> (word % 64) & 1 != 0)
    }

    #[inline]
    fn lookup(&self, pc: u32, bodies: &[(u32, RegisteredBody)]) -> Option<RegisteredBody> {
        if !self.may_contain(pc) {
            return None;
        }
        let slot = self.recent.get(Self::slot(pc));
        if let Some(slot) = slot {
            if let Some(&(addr, body)) = bodies.get(slot.get()) {
                if addr == pc {
                    return Some(body);
                }
            }
        }
        let i = bodies.binary_search_by_key(&pc, |(addr, _)| *addr).ok()?;
        if let Some(slot) = slot {
            slot.set(i);
        }
        Some(bodies[i].1)
    }
}

/// Direct mode (`NSMBW_RUST_BODIES=direct`): the Rust body replaces the
/// original on the live machine, with no shadow. Its guest calls run in
/// place ([`System::call_in_place`]).
#[derive(Default)]
struct Direct {
    /// Bodies switched off for the rest of the run, and why.
    off: std::collections::HashMap<u32, DirectOff>,
    /// Bodies run, and the guest calls they made.
    calls: u64,
    guest_calls: u64,
    /// Nested function calls entered without running the guest dispatcher.
    nested_calls: u64,
    /// Registered word adapters with the shared NW4R/MEM list layout.
    list_next: Vec<u32>,
    /// Generated adapters that call the original two-instruction MSR leaf.
    msr_helpers: Vec<u32>,
    /// Verified text of the E1 comparison leaf, checked again on every use.
    strcmp_code: Option<Box<[u8]>>,
    /// Whether bodies run inside other bodies' guest calls.
    nest: bool,
    /// Opt-in E1 integer leaves while both FP and EE are clear.
    integer_leaves: bool,
    /// Live addresses resolved from audited (module, text offset) pairs.
    rel_leaves: std::collections::HashSet<u32>,
    /// The thread the running bodies are on.
    thread: u32,
    /// Calls left to the original: on another thread than the running
    /// bodies', and with the FPU and interrupts off.
    other_thread: u64,
    fpu_off: u64,
    /// Cycles a body is charged for each guest memory access it makes
    /// (`NSMBW_RUST_BODIES_CYCLES`).
    access_cycles: u64,
    /// When the running body next lets the hardware and interrupts run.
    poll_at: u64,
    /// In [`System::poll_in_place`], within one of the body's memory
    /// accesses: no other body can open its scope now.
    polling: bool,
    /// Current direct-mode Rust body nesting depth (guards against runaway
    /// recursion on the host stack).
    depth: u16,
}

const MAX_DIRECT_DEPTH: u16 = 128;
const PTMF_SCALL: u32 = 0x802d_cbfc;
#[rustfmt::skip]
const PTMF_SCALL_CODE: [u32; 10] = [
    0x800c_0000, // lwz r0, 0(r12)
    0x816c_0004, // lwz r11, 4(r12)
    0x818c_0008, // lwz r12, 8(r12)
    0x7c63_0214, // add r3, r3, r0
    0x2c0b_0000, // cmpwi r11, 0
    0x4180_000c, // blt 0x802dcc1c
    0x7d83_602e, // lwzx r12, r3, r12
    0x7d8c_582e, // lwzx r12, r12, r11
    0x7d89_03a6, // mtctr r12
    0x4e80_0420, // bctr
];

/// Privileged SPR/MSR wrapper shims whose Rust bodies call their own guest
/// address to execute one PowerPC instruction Rust has no native form for.
#[inline]
fn is_self_forwarding_shim(pc: u32) -> bool {
    matches!(
        pc,
        0x801a_9b20
            | 0x801a_9b30
            | 0x801a_9b40
            | 0x801a_9b50
            | 0x801a_9b60
            | 0x801a_9b70
            | 0x801a_9c70
            | 0x801a_9c80
            | 0x801a_d610
    )
}

impl Direct {
    fn needs_fpu_restore(&self, pc: u32, msr: u32) -> bool {
        msr & guest_cpu::MSR_FP == 0
            && (msr & MSR_EE != 0
                || !self.integer_leaves
                || (fp_off::DOL.binary_search(&pc).is_err() && !self.rel_leaves.contains(&pc)))
    }

    fn register_rel_leaf(&mut self, at: RelAddress, pc: u32, kind: u8) {
        if !self.integer_leaves || at.section != 1 || kind > 1 {
            return;
        }
        let offsets = match at.module {
            1 => fp_off::REL_1,
            2 => fp_off::REL_2,
            3 => fp_off::REL_3,
            4 => fp_off::REL_4,
            _ => return,
        };
        if offsets.binary_search(&at.offset).is_ok() {
            self.rel_leaves.insert(pc);
        }
    }
}

/// A body in direct mode that has run this long without a guest call gets a
/// slice end of its own, as its original had.
const POLL_CYCLES: u64 = 10 * SLICE;

/// Why direct mode went back to the original for a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectOff {
    /// It panicked. Its writes before that stay.
    Panicked,
    /// A guest call it made slept over a field's end. The host only gets a
    /// field back once the body returns, so such a body would swallow fields.
    Slept,
}

pub struct System {
    memcpy_validator: Option<memcpy_validation::Validator>,
    native_memcpy: Option<native_memcpy::NativeCopy>,
    /// Gather-pipe bytes the live machine wrote while lockstep is on (see [`LivePort`]).
    live_fifo: Rc<RefCell<FifoLog>>,
    live_fifo_on: Rc<Cell<bool>>,
    e1_ring_copy: Option<nw4r_stream::E1RingCopy>,
    /// Opt-in Rust bodies by guest address ([`System::register_native`]).
    native_bodies: Vec<(u32, RegisteredBody)>,
    native_filter: BodyFilter,
    /// REL bodies waiting for their module to link ([`System::register_native_rel`]):
    /// the location, the body and its kind (0 word, 1 void, 2 float).
    native_rel_pending: Vec<(RelAddress, NativeBody, u8)>,
    /// Live PCs from a coverage run, checked only when a REL address resolves.
    native_rel_skip: std::collections::HashSet<u32>,
    /// Bodies registered with [`System::register_native_void`]: `r3` isn't compared,
    /// and a switched body leaves the caller's `r3` as it was.
    native_void: VoidBodies,
    /// Bodies of functions that return a float: checked on `f1`, not `r3`.
    native_float: Vec<u32>,
    /// Bodies of functions that return an `r3:r4` pair: checked on both `r3` and `r4`.
    native_pair: Vec<u32>,
    /// Run the original guest function first and validate the body against it
    /// (lockstep), instead of replacing it directly.
    native_lockstep: bool,
    /// Accounted replacement: run the body on live state and take cycles from
    /// the shadow original.
    native_accounted: bool,
    /// Set while a body runs, so its guest calls do not re-enter a body.
    in_native: bool,
    /// Direct mode's own state (see [`Direct`]).
    direct: Direct,
    /// Calls to validate in full (the shadow RAM copy is expensive): per body
    /// in lockstep mode, so a hot body can't use up a rarer one's share; in
    /// accounted mode, what remains for all bodies together.
    native_budget: u32,
    /// Optional independent accounted validation limits for explicit SDK entries.
    accounted_entry_budgets: Vec<(u32, u32)>,
    /// Per body, by address: lockstep calls begun, and how they ended
    /// (validated, failed, inconclusive).
    native_per_body: Vec<(u32, [u64; 4])>,
    /// A switched call waiting for its return, with the pre-call machine.
    native_pending: Option<PendingNative>,
    /// The switched body now running on the live machine: its address, entry
    /// `sp` and how far [`GuestRuntime::enter_frame`] has lowered its frame,
    /// for [`GuestRuntime::frame_base`]. The frame size is read only when a
    /// body asks for it.
    native_frame: (u32, u32, u32),
    /// The shadow machine, allocated the first time validation needs it.
    native_shadow: Option<ShadowRuntime>,
    /// Validated bodies: RAM and r3 matched the original on a real call.
    native_validated: u64,
    /// Bodies that differed from the original on a validated call.
    native_failed: u64,
    /// Accounted commits and rollbacks of game bodies, excluding typed SDK routes.
    native_game_report: (u64, u64),
    /// Calls not compared because the original took an exception (an
    /// interrupt, the decrementer, FP unavailable) before returning: the
    /// handler's own writes, such as the thread's saved context, would show
    /// up as differences that aren't the body's.
    native_inconclusive: u64,
    /// Inconclusive reasons, kept only when `NSMBW_RUST_LOCKSTEP_STATS` is set.
    lockstep_why: Option<Box<[u64; 31]>>,
    pub cpu: Cpu,
    pub mem: Mem,
    pub hw: Rc<RefCell<Hw>>,
    gx_trace_sites: Vec<u32>,
    pub ios_version: u32,
    pub linked: Vec<LinkedModule>,
    /// `OSLink` calls in flight: (module header, return address).
    link_calls: Vec<(u32, u32)>,
    pub steps: u64,
    /// Slice ends: the hardware clock, interrupt delivery, when a field's
    /// run stops. Shared with recompiled code, which ends slices itself.
    pub slices: Rc<RefCell<Slices>>,
    /// Cycles skipped while idle.
    pub idle_cycles: u64,
    /// Decoded blocks for [`System::run_field`].
    pub blocks: Blocks,
    /// Light-texture redraws skipped while nothing they read changed.
    pub light_textures: light_texture::LightTextures,
    /// Run the game's AX aux effect callbacks (reverb, delay, chorus); the
    /// DSP then mixes their output back. Off: they return at once and the
    /// aux returns are left out (`NSMBW_AUXFX=off`).
    pub aux_effects: bool,
    /// Recompiled code (P6), if registered.
    pub recomp: Option<guest_cpu::recomp::Rt>,
    /// Depth Blur and the widened picture ([`display`]).
    pub display: display::Display,
    /// Instructions run by recompiled code (the rest were interpreted).
    pub recomp_steps: u64,
    /// Times the dispatcher entered recompiled code: after an interrupt, a
    /// thread switch, a hook or interpreted code (calls within recompiled
    /// code stay native).
    pub recomp_entries: u64,
    /// The version that runs, and its addresses for the run loop.
    pub version: Version,
    addrs: Addrs,
}

/// What happens at the end of each slice ([`SLICE`]).
pub struct Slices {
    hw: Rc<RefCell<Hw>>,
    /// The current slice ends after a branch once `cpu.cycles` reaches this.
    pub end: u64,
    /// [`System::run_field`] stops once VI retraces pass this count, or
    /// `cpu.cycles` reaches `limit`.
    until_retraces: u64,
    limit: u64,
    pub stop: bool,
    pub interrupts: u64,
    pub decrementers: u64,
    /// The PC after each slice end, counted (`--profile-guest`).
    pub samples: Option<std::collections::HashMap<u32, u64>>,
    /// The interrupt [`Slices::advance`] found to take, for [`Slices::take`].
    pending: Option<Pending>,
}

#[derive(Clone, Copy)]
enum Pending {
    External,
    Decrementer,
}

impl Slices {
    /// Ends the slice: the hardware runs up to the CPU clock, and a pending
    /// external or decrementer interrupt is taken. Returns false if code
    /// running natively must return to the dispatcher (an interrupt was
    /// taken, or the run is over).
    pub fn end_slice(&mut self, cpu: &mut Cpu, mem: &mut Mem) -> bool {
        let go = self.advance(cpu, mem);
        self.take(cpu);
        go
    }

    /// [`Slices::end_slice`] up to the CPU: the hardware runs up to the CPU
    /// clock, the stop and the next slice are decided, and an interrupt to
    /// take is noted for [`Slices::take`]. False as `end_slice` returns.
    pub fn advance(&mut self, cpu: &Cpu, mem: &mut Mem) -> bool {
        let mut hw = self.hw.borrow_mut();
        hw.advance(cpu.cycles, mem);
        if hw.ios.shutdown_requested() {
            self.pending = None;
            self.stop = true;
            self.end = cpu.cycles;
            return false;
        }
        self.pending = if cpu.msr & MSR_EE == 0 {
            None
        } else if hw.interrupt_pending() {
            Some(Pending::External)
        } else if cpu.decrementer_pending() {
            Some(Pending::Decrementer)
        } else {
            None
        };
        if hw.retraces > self.until_retraces || cpu.cycles >= self.limit {
            self.stop = true;
        }
        drop(hw);
        if self.pending.is_none() {
            self.sample(cpu.pc);
        }
        self.end = cpu.cycles + SLICE;
        self.pending.is_none() && !self.stop
    }

    /// Takes the interrupt [`Slices::advance`] noted, if any.
    pub fn take(&mut self, cpu: &mut Cpu) {
        match self.pending.take() {
            Some(Pending::External) => {
                self.interrupts += 1;
                cpu.exception(0x500, cpu.pc);
            }
            Some(Pending::Decrementer) => {
                self.decrementers += 1;
                cpu.take_decrementer();
            }
            None => return,
        }
        self.sample(cpu.pc);
    }

    fn sample(&mut self, pc: u32) {
        if let Some(s) = &mut self.samples {
            *s.entry(pc).or_default() += 1;
        }
    }
}

fn load_dol(mem: &mut Mem, dol: &[u8]) -> Result<u32, String> {
    // The DOL's BSS range spans .sdata/.sdata2 too (0x80351680..0x8042FC3C
    // covers .sdata at 0x80427680), so clear it first and load sections over it.
    let (bss, bss_size) = (be32(dol, 0xD8), be32(dol, 0xDC) as usize);
    if let Some(b) = mem.ram_mut(bss, bss_size) {
        b.fill(0);
    }
    for (count, off_base, addr_base, size_base) in [(7, 0x00, 0x48, 0x90), (11, 0x1C, 0x64, 0xAC)] {
        for i in 0..count {
            let (off, addr, size) = (be32(dol, off_base + 4 * i) as usize, be32(dol, addr_base + 4 * i), be32(dol, size_base + 4 * i) as usize);
            if size == 0 {
                continue;
            }
            let dst = mem.ram_mut(addr, size).ok_or(format!("DOL section at {addr:#x} is outside RAM"))?;
            dst.copy_from_slice(dol.get(off..off + size).ok_or("DOL section past end of file")?);
        }
    }
    Ok(be32(dol, 0xE0))
}

/// Low-memory globals the apploader and IOS leave for the game.
// Values follow Dolphin's direct-boot setup for Wii titles; the boot report
// lists which of them OSInit reads.
fn setup_low_memory(mem: &mut Mem, boot_bin: &[u8], fst: &[u8], ios: u32) -> Result<(), String> {
    let mut w = |addr: u32, v: u32| mem.write_u32(addr, v).map_err(|_| format!("low memory {addr:#x}"));
    for i in 0..8 {
        w(0x8000_0000 + 4 * i, be32(boot_bin, 4 * i as usize))?; // disc header: id, maker, version, magic
    }
    w(0x8000_0020, 0x0D15_EA5E)?; // normal boot
    w(0x8000_0024, 1)?;
    w(0x8000_0028, 0x0180_0000)?; // MEM1 size
    w(0x8000_002C, 0x23)?; // retail console
    w(0x8000_00CC, 0)?; // NTSC video
    w(0x8000_00F0, 0x0180_0000)?; // simulated MEM1 size
    w(0x8000_00F8, 243_000_000)?; // bus clock
    w(0x8000_00FC, 729_000_000)?; // CPU clock
    w(0x8000_3100, 0x0180_0000)?;
    w(0x8000_3104, 0x0180_0000)?;
    w(0x8000_3118, 0x0400_0000)?; // MEM2 size
    w(0x8000_311C, 0x0400_0000)?;
    w(0x8000_3120, 0x9340_0000)?; // end of MEM2 for the game
    w(0x8000_3124, 0x9000_0800)?; // usable MEM2 start
    w(0x8000_3128, 0x933E_0000)?; // usable MEM2 end
    w(0x8000_3130, 0x933E_0000)?; // IOS IPC buffer
    w(0x8000_3134, 0x9340_0000)?;
    w(0x8000_3138, 0x11)?; // Hollywood revision
    w(0x8000_3140, ios << 16)?; // IOS version (revision unknown)
    w(0x8000_3158, 0x0000_FF16)?; // GDDR vendor
    w(0x8000_3180, be32(boot_bin, 0))?; // game id
    w(0x8000_3188, ios << 16)?;

    // FST at the top of MEM1, 32-byte aligned.
    let fst_addr = (0x8180_0000 - fst.len() as u32) & !0x1F;
    mem.ram_mut(fst_addr, fst.len()).ok_or("FST does not fit")?.copy_from_slice(fst);
    mem.write_u32(0x8000_0038, fst_addr).unwrap();
    mem.write_u32(0x8000_003C, fst.len() as u32).unwrap();
    Ok(())
}

impl Drop for System {
    /// One summary line when `NSMBW_RUST_LOCKSTEP_STATS` is set.
    fn drop(&mut self) {
        if let Some(counts) = self.lockstep_why.as_deref() {
            let parts: Vec<String> = WHY_NAMES
                .iter()
                .zip(counts)
                .filter(|(_, &n)| n != 0)
                .map(|(name, n)| format!("{name}={n}"))
                .collect();
            eprintln!("lockstep inconclusive reasons: {}", parts.join(" "));
        }
    }
}

impl System {
    /// Loads the game from the extracted disc folder `game`; NAND files live
    /// under `nand`.
    pub fn boot(game: &Path, nand: PathBuf) -> Result<Self, String> {
        Self::boot_with(game, nand, Vec::new())
    }

    /// [`System::boot`] with `mods`: files served in place of the disc's
    /// (disc path, bytes).
    pub fn boot_with(game: &Path, nand: PathBuf, mods: Vec<(String, Vec<u8>)>) -> Result<Self, String> {
        let read = |p: &str| fs::read(game.join(p)).map_err(|e| format!("{p}: {e}"));
        let (dol, boot_bin, tmd) = (read("sys/main.dol")?, read("sys/boot.bin")?, read("tmd.bin")?);
        let ios_version = tmd.get(0x18B).copied().ok_or("tmd.bin too short")? as u32;
        // A disc of no known version (a test's, a mod's own ID) runs as the
        // USA one.
        let version = Version::from_boot_bin(&boot_bin).unwrap_or(Version::E1);
        game_version::set(version);
        let addrs = Addrs::new();

        let mut ios = Ios::new(game, nand, version.title_id())?;
        for (path, data) in mods {
            if !ios.disc.replace(&path, data) {
                eprintln!("mods: {path} is not on the disc (only files the disc has can be replaced)");
            }
        }
        let fst = ios.disc.fst().to_vec();
        let hw = Rc::new(RefCell::new(Hw::new(ios)));
        let live_fifo = Rc::new(RefCell::new(FifoLog::default()));
        let live_fifo_on = Rc::new(Cell::new(false));
        let mut mem = Mem::new(Box::new(LivePort { hw: HwPort(hw.clone()), log: live_fifo.clone(), recording: live_fifo_on.clone() }));
        let entry = load_dol(&mut mem, &dol)?;
        setup_low_memory(&mut mem, &boot_bin, &fst, ios_version)?;

        let mut cpu = Cpu::new();
        cpu.pc = entry;
        cpu.msr = 0x2030; // FP available, instruction and data translation on
        cpu.spr[SPR_HID0] = 0x0011_C464;
        cpu.spr[SPR_HID4] = 0x8200_0000;
        let slices = Rc::new(RefCell::new(Slices { hw: hw.clone(), end: 0, until_retraces: 0, limit: 0, stop: false, interrupts: 0, decrementers: 0, samples: None, pending: None }));
        let memcpy_validator = (version == Version::E1
            && std::env::var("NSMBW_RUST_MEMCPY").as_deref() == Ok("validate"))
            .then(memcpy_validation::Validator::new);
        if memcpy_validator.is_some() {
            eprintln!("memcpy validation enabled for eight calls using the interpreter");
        }
        let native_memcpy = (addrs.memcpy != 0)
            .then(|| native_memcpy::NativeCopy::new(addrs.memcpy..MEMCPY_END));
        Ok(Self { memcpy_validator, native_memcpy, live_fifo, live_fifo_on, e1_ring_copy: None, native_bodies: Vec::new(), native_filter: BodyFilter::default(), native_rel_pending: Vec::new(), native_rel_skip: Default::default(), native_void: Default::default(), native_float: Vec::new(), native_pair: Vec::new(), native_lockstep: false, native_accounted: false, direct: Direct::default(), in_native: false, native_budget: 0, accounted_entry_budgets: Vec::new(), native_per_body: Vec::new(), native_pending: None, native_frame: (0, 0, 0), native_shadow: None, native_validated: 0, native_failed: 0, native_game_report: (0, 0), native_inconclusive: 0, lockstep_why: std::env::var_os("NSMBW_RUST_LOCKSTEP_STATS").filter(|v| v != "0").map(|_| Box::new([0; 31])), cpu, mem, hw, gx_trace_sites: Vec::new(), ios_version, linked: Vec::new(), link_calls: Vec::new(), steps: 0, slices, idle_cycles: 0, blocks: Blocks::new(&addrs.special), light_textures: Default::default(), aux_effects: true, recomp: None, recomp_steps: 0, recomp_entries: 0, display: Default::default(), version, addrs })
    }

    /// Registers a Rust body that replaces the guest function at `addr`.
    ///
    /// Only interpreted code dispatches these; recompiled code uses the hooks
    /// baked into `game-recomp`. The switch is opt-in: callers decide when to
    /// register.
    pub fn register_native(&mut self, addr: u32, body: NativeBody) {
        let function = NativeFunction {
            body,
            gpr_only: false,
        };
        self.register_body(addr, RegisteredBody::Function(function));
    }

    /// For generated word/void adapters that only consume GPR inputs.
    /// Neither the adapter nor its body may inspect hook-entry registers.
    ///
    /// # Original
    /// Host-side registration of a generated adapter with integer arguments.
    ///
    /// # Confidence
    /// The adapter template is checked at build time. Each new registration
    /// replaces the input requirements and invalidates the nested binding.
    pub fn register_native_gpr(&mut self, addr: u32, body: NativeBody, returns_void: bool) {
        let function = NativeFunction {
            body,
            gpr_only: true,
        };
        self.register_ram_body(addr, RegisteredBody::Function(function), returns_void);
    }

    /// Registers a list iterator whose only result is the head or next link.
    /// Keep the normal adapter for calls that need full guest execution.
    pub fn register_native_list_next(&mut self, addr: u32, body: NativeBody) {
        self.register_native(addr, body);
        if !self.native_void.contains(&addr) && !self.native_pair.contains(&addr) {
            self.direct.list_next.push(addr);
        }
    }

    /// Mark the E1 wrappers for the original machine-state read and write.
    /// Retain the registered adapter for all other execution modes.
    pub fn register_native_msr(&mut self, addr: u32, body: NativeBody) {
        match addr {
            MSR_GET => self.register_native(addr, body),
            MSR_SET => self.register_native_void(addr, body),
            _ => unreachable!("unexpected MSR helper"),
        }
        if self.version == Version::E1
            && self.native_void.contains(&addr) == (addr == MSR_SET)
            && !self.native_pair.contains(&addr)
            && !self.native_float.contains(&addr)
        {
            self.direct.msr_helpers.push(addr);
        }
    }

    /// Registers a RAM-only C operation at a caller-verified interpreter entry.
    /// The original instructions run when the operation cannot use guest RAM.
    /// The active native mode controls register and cycle accounting.
    pub fn register_ram_libc(&mut self, addr: u32, operation: ram_libc::RamLibc) {
        self.register_ram_body(addr, RegisteredBody::RamLibc(operation), false);
    }

    /// Registers a void alarm initializer at a caller-verified entry. The
    /// current PPC leaf must match the RAM-only two-word initializer.
    pub fn register_ram_alarm_create(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamClearPair, true);
    }

    /// Registers the accounted E1 OSSetAlarmUserData word store.
    pub fn register_ram_alarm_set_user_data(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarmUserData(ram_alarm_cancel::AlarmUserData::Set),
            false,
        );
    }

    /// Registers the accounted E1 OSGetAlarmUserData word load.
    pub fn register_ram_alarm_get_user_data(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarmUserData(ram_alarm_cancel::AlarmUserData::Get),
            false,
        );
    }

    /// Registers a guarded SDK `OSCancelAlarm` body with verified DEC rearm in accounted mode.
    pub fn register_ram_alarm_cancel(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::Cancel),
            false,
        );
    }

    /// Registers the exact raw E1 OSGetTime leaf in accounted mode.
    pub fn register_ram_read_time_base(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamReadTimeBase, false);
    }

    /// Registers the adjusted E1 __OSGetSystemTime wrapper in accounted mode.
    pub fn register_ram_read_system_time(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::ReadAdjustedClock),
            false,
        );
    }

    /// Registers the masked internal alarm walk up to its original cancellation call.
    pub fn register_ram_alarm_cancel_internal(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::CancelInternal),
            false,
        );
    }

    /// Registers guarded one-shot and periodic lanes of the SDK's `InsertAlarm` helper.
    pub fn register_ram_alarm_insert(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::Insert),
            false,
        );
    }

    /// Registers the guarded E1 `OSSetAlarm` wrapper up to its guest insertion call.
    pub fn register_ram_alarm_set_one_shot(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::SetOneShot),
            false,
        );
    }

    /// Registers the guarded E1 `OSSetPeriodicAlarm` wrapper up to its guest insertion call.
    pub fn register_ram_alarm_set_periodic(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamAlarm(ram_alarm_cancel::AlarmOperation::SetPeriodic),
            false,
        );
    }

    /// Registers a guest `OSInitThreadQueue` at a caller-verified entry. It
    /// clears the head and tail of the guest queue in accounted or lockstep mode.
    pub fn register_ram_thread_queue_init(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamClearPair, false);
    }

    /// Registers E1 OSInitCond through its shared queue initializer.
    pub fn register_ram_condition_init(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamConditionInit, false);
    }

    /// Registers the E1 SDK's guarded wait-to-ready splice.
    pub fn register_ram_thread_wake(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Wake),
            false,
        );
    }

    /// Registers the E1 OSSignalCond tail call and its guarded wake path.
    pub fn register_ram_condition_signal(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::ConditionSignal),
            false,
        );
    }

    /// Registers E1 OSWaitCond's mutex release through the guest scheduler hold.
    pub fn register_ram_condition_wait_release(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::ConditionWaitRelease),
            false,
        );
    }

    /// Registers the E1 OSSleepThread insertion through the guest scheduler call.
    pub fn register_ram_thread_sleep(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Sleep),
            false,
        );
    }

    /// Registers E1 OSYieldThread through its original forced scheduler call.
    pub fn register_ram_thread_yield(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Yield),
            false,
        );
    }

    /// Registers E1 SelectThread's forced enqueue up to the original OSSaveContext.
    pub fn register_ram_thread_select_forced(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::SelectForced),
            false,
        );
    }

    /// Registers the E1 OSCreateThread prefix through its original OSInitContext call.
    pub fn register_ram_thread_create(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Create),
            false,
        );
    }

    /// Registers guarded E1 OSCancelThread selection at the normal entry.
    pub fn register_ram_thread_cancel(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Cancel),
            false,
        );
    }

    /// Registers the suspended READY OSCancelThread prefix through guest mutex cleanup.
    pub fn register_ram_thread_cancel_suspended(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelSuspended),
            false,
        );
    }

    /// Registers the linked READY OSCancelThread prefix through guest mutex cleanup.
    pub fn register_ram_thread_cancel_ready(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelReady),
            false,
        );
    }

    /// Registers the nonmutex WAITING cancellation prefix through guest mutex cleanup.
    pub fn register_ram_thread_cancel_waiting(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelWaiting),
            false,
        );
    }

    /// Registers OSCancelThread's joinable self-cancellation prefix.
    pub fn register_ram_thread_cancel_running(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelRunning),
            false,
        );
    }

    /// Registers OSCancelThread's detached self-cancellation prefix.
    pub fn register_ram_thread_cancel_running_detached(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelRunningDetached),
            false,
        );
    }

    /// Registers OSCancelThread's detached READY or nonmutex WAITING path.
    pub fn register_ram_thread_cancel_queued_detached(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::CancelQueuedDetached),
            false,
        );
    }

    /// Registers the joinable E1 OSExitThread prefix through its original mutex cleanup call.
    pub fn register_ram_thread_exit(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Exit),
            false,
        );
    }

    /// Registers E1 OSJoinThread up to its original join queue sleep call.
    pub fn register_ram_thread_join(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Join),
            false,
        );
    }

    /// Registers E1 OSDetachThread through its original join queue wakeup call.
    pub fn register_ram_thread_detach(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Detach),
            false,
        );
    }

    /// Registers E1 OSSuspendThread through the scheduler call for a first self-suspend.
    pub fn register_ram_thread_suspend(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Suspend),
            false,
        );
    }

    /// Registers the E1 SDK's guarded suspend-count and ready admission paths.
    pub fn register_ram_thread_resume(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Resume),
            false,
        );
    }

    /// Registers the guarded READY path of the E1 SDK's SetEffectivePriority helper.
    pub fn register_ram_thread_priority(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::Priority),
            false,
        );
    }

    /// Registers the guarded E1 OSDisableScheduler counter update.
    pub fn register_scheduler_disable(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::SchedulerDisable),
            false,
        );
    }

    /// Registers the guarded E1 OSEnableScheduler counter update.
    pub fn register_scheduler_enable(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::SchedulerEnable),
            false,
        );
    }

    /// Registers the guarded E1 OSSetSwitchThreadCallback slot exchange.
    pub fn register_ram_thread_switch_callback(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::SwitchCallback),
            false,
        );
    }

    /// Registers the E1 SDK's four-word OSMutex initializer in accounted mode.
    pub fn register_ram_mutex_init(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MutexInit),
            false,
        );
    }

    /// Registers the E1 SDK's uncontended and recursive OSMutex acquisition paths.
    pub fn register_ram_mutex_lock(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MutexLock),
            false,
        );
    }

    /// Registers the guarded nonblocking E1 OSMutex acquisition in accounted mode.
    pub fn register_ram_mutex_try_lock(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MutexTryLock),
            false,
        );
    }

    /// Registers recursive and guarded final OSMutex releases in accounted mode.
    pub fn register_ram_mutex_unlock(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MutexUnlock),
            false,
        );
    }

    /// Registers the masked first release in E1 __OSUnlockAllMutex.
    pub fn register_ram_mutex_unlock_all(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MutexUnlockAll),
            false,
        );
    }

    /// Registers a verified `OSClearContext` entry for accounted and lockstep modes.
    pub fn register_ram_context_clear(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamContextClear, false);
    }

    /// Registers a verified `OSInitContext` entry for accounted and lockstep modes.
    pub fn register_ram_context_init(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamContextInit, false);
    }

    /// Registers a verified `OSSaveContext` entry for accounted and lockstep modes.
    pub fn register_ram_context_save(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamContextSave, false);
    }

    /// Registers both E1 OSSetCurrentContext returns and the shorter owner-only variant.
    pub fn register_ram_context_install_owner(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamContextInstallOwner, false);
    }

    /// Registers a guarded cooperative `OSLoadContext` in accounted mode.
    pub fn register_ram_context_load(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamContextLoad, false);
    }

    /// Registers a verified SDK interrupt-mask leaf for accounted execution.
    pub fn register_interrupt_mask(&mut self, addr: u32, operation: interrupts::InterruptMask) {
        self.register_ram_body(addr, RegisteredBody::InterruptMask(operation), false);
    }

    /// Registers a verified `OSGetCurrentContext` entry for accounted and lockstep modes.
    pub fn register_ram_current_context(&mut self, addr: u32) {
        let body = RegisteredBody::RamCurrentRecord(threads::CurrentGuestRecord::Context);
        self.register_ram_body(addr, body, false);
    }

    /// Registers a verified `OSGetCurrentThread` entry for accounted and lockstep modes.
    pub fn register_ram_current_thread(&mut self, addr: u32) {
        let body = RegisteredBody::RamCurrentRecord(threads::CurrentGuestRecord::Thread);
        self.register_ram_body(addr, body, false);
    }

    /// Registers the verified E1 OSGetThreadPriority leaf.
    pub fn register_ram_thread_base_priority(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamThreadBasePriority, false);
    }

    /// Registers the verified E1 OSIsThreadTerminated leaf in accounted mode.
    pub fn register_ram_thread_terminated(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamThreadTerminated, false);
    }

    /// Registers a verified `OSSetCurrentHeap` entry. In accounted and lockstep
    /// modes the hook exchanges the guest SDA heap word and returns its old value.
    pub fn register_ram_heap_set_current(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamHeapSetCurrent, false);
    }

    /// Registers the masked E1 MEMSetAllocModeForExpHeap halfword update.
    pub fn register_ram_exp_heap_set_alloc_mode(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::HeapAllocMode),
            false,
        );
    }

    /// Registers the masked E1 MEMSetGroupIDForExpHeap halfword exchange.
    pub fn register_ram_exp_heap_set_group_id(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::HeapGroupId),
            false,
        );
    }

    /// Registers a verified `MEMGetSizeForMBlockExpHeap` entry. Accounted and
    /// lockstep executions read the raw size word from an eligible guest header.
    pub fn register_ram_exp_heap_block_size(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamExpHeapBlockSize, false);
    }

    /// Registers the clear-mode E1 front selection through its original guest carve.
    pub fn register_ram_exp_heap_alloc_front(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpAlloc(
                heap::ExpAllocDirection::Front,
            )),
            false,
        );
    }

    /// Registers the clear-mode E1 tail selection through its original guest carve.
    pub fn register_ram_exp_heap_alloc_tail(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpAlloc(
                heap::ExpAllocDirection::Tail,
            )),
            false,
        );
    }

    /// Registers a verified E1 expandable heap unlink through its guest recycle call.
    pub fn register_ram_exp_heap_free(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpFree),
            false,
        );
    }

    /// Registers the free-list detach after the original allocation carve saver.
    pub fn register_ram_exp_heap_carve_detach(&mut self, addr: u32) {
        if let Some(join) = heap::ExpCarveDetach::discover(&self.mem, addr) {
            if self.native_body(join.resume).is_none() {
                self.register_body(
                    join.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::ExpCarveDetach(addr)),
                );
            }
        }
    }

    /// Registers the EXPH list splice after the original heap mutex lock.
    pub fn register_ram_exp_heap_free_locked(&mut self, addr: u32) {
        if let Some(join) = heap::LockedExpFree::discover(&self.mem, addr) {
            if self.native_body(join.resume).is_none() {
                self.register_body(
                    join.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::ExpFreeLocked(addr)),
                );
            }
        }
    }

    /// Registers the verified E1 expandable heap shrink and adjacent-record growth paths.
    pub fn register_ram_exp_heap_resize(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpResize),
            false,
        );
    }

    /// Registers the EXPH shrink join after the original heap mutex lock.
    pub fn register_ram_exp_heap_resize_locked_shrink(&mut self, addr: u32) {
        if let Some(join) = heap::LockedExpShrink::discover(&self.mem, addr) {
            if self.native_body(join.resume).is_none() {
                self.register_body(
                    join.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::ExpResizeLockedShrink(addr)),
                );
            }
        }
    }

    /// Registers the guarded unlocked lane of E1 MEMGetTotalFreeSizeForExpHeap.
    pub fn register_ram_exp_heap_free_bytes(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpFreeBytes),
            false,
        );
    }

    /// Registers the guarded unlocked lane of E1 MEMGetAllocatableSizeForExpHeapEx.
    pub fn register_ram_exp_heap_allocatable_bytes(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpAllocatableBytes),
            false,
        );
    }

    /// Registers the guarded unlocked E1 MEMAdjustExpHeap lane.
    pub fn register_ram_exp_heap_adjust(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpAdjust),
            false,
        );
    }

    /// Registers the guarded unlocked E1 expandable-heap recycle helper.
    pub fn register_ram_exp_heap_recycle(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::ExpRecycle),
            false,
        );
    }

    /// Registers the guarded unlocked E1 frame-heap state restore.
    pub fn register_ram_frame_heap_restore(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameRestore),
            false,
        );
    }

    /// Registers the guarded unlocked E1 MEMAdjustFrmHeap lane.
    pub fn register_ram_frame_heap_adjust(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameAdjust),
            false,
        );
    }

    /// Registers the guarded unlocked E1 MEMAllocFromFrmHeapEx lane without fill.
    pub fn register_ram_frame_heap_alloc(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameAlloc),
            false,
        );
    }

    /// Registers the guarded E1 MEMInitList leaf in accounted mode.
    pub fn register_ram_heap_list_init(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamHeapListInit, true);
    }

    /// Registers the checked E1 heap-list removal leaf.
    pub fn register_ram_heap_list_remove(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::List(heap::HeapListOperation::Remove)),
            true,
        );
    }

    /// Registers the checked E1 heap-list append leaf.
    pub fn register_ram_heap_list_append(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::List(heap::HeapListOperation::Append)),
            true,
        );
    }

    /// Registers the FRMH descriptor writes before the original MEMInitList call.
    pub fn register_ram_frame_init_prefix(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameInitPrefix),
            true,
        );
    }

    /// Registers expandable-heap publication after the original shared initializer.
    pub fn register_ram_exp_heap_create(&mut self, addr: u32) {
        if let Some(tail) = heap::ExpCreateTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(
                    tail.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::ExpCreateTail(addr)),
                );
            }
        }
    }

    /// Registers frame-heap publication after the original shared initializer.
    pub fn register_ram_frame_heap_create(&mut self, addr: u32) {
        if let Some(tail) = heap::FrameCreateTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(
                    tail.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::FrameCreateTail(addr)),
                );
            }
        }
    }

    /// Registers FRMH invalidation after the original shared heap unlock.
    pub fn register_ram_frame_finalize_tail(&mut self, addr: u32) {
        if let Some(tail) = heap::FrameFinalizeTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(
                    tail.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::FrameFinalizeTail(addr)),
                );
            }
        }
    }

    /// Registers the guarded unlocked E1 MEMFreeToFrmHeap lane.
    pub fn register_ram_frame_heap_free(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameFree),
            false,
        );
    }

    /// Registers the guarded E1 frame-heap capacity query.
    pub fn register_ram_frame_heap_capacity(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameCapacity),
            false,
        );
    }

    /// Registers the guarded unlocked E1 MEMRecordStateForFrmHeap lane without fill.
    pub fn register_ram_frame_heap_record(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::FrameRecord),
            false,
        );
    }

    /// Registers a verified unit-heap free entry. The unlocked RAM path is
    /// available in accounted and lockstep modes.
    pub fn register_ram_unit_heap_free(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamUnitHeapFree, false);
    }

    /// Registers the new unit heap's free chain after the guest initializer.
    pub fn register_ram_unit_heap_create(&mut self, addr: u32) {
        if let Some(tail) = heap::UnitCreateTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(
                    tail.resume,
                    RegisteredBody::RamHeapCall(heap::HeapOperation::UnitCreateTail(addr)),
                );
            }
        }
    }

    /// Registers the guarded unlocked E1 MEMCountFreeBlockForUnitHeap lane.
    pub fn register_ram_unit_heap_free_count(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::UnitFreeCount),
            false,
        );
    }

    /// Registers the verified unlocked lane of the E1 SDK's unit heap allocator.
    pub fn register_ram_unit_heap_alloc(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamHeapCall(heap::HeapOperation::UnitAlloc),
            false,
        );
    }

    /// Registers a guest message-ring operation at a verified interpreter entry.
    /// These use accounted or lockstep execution. Sends and receives also
    /// require nonblocking arguments and masked interrupts.
    pub fn register_ram_message(&mut self, addr: u32, operation: ram_message::RamMessage) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamMessage(operation),
            operation == ram_message::RamMessage::Init,
        );
    }

    /// Registers an E1 transfer that chooses a returning, wakeup, or blocking
    /// path from the live queue. All paths share the same entry budget.
    pub fn register_ram_message_adaptive(&mut self, addr: u32, operation: ram_message::RamMessage) {
        if operation == ram_message::RamMessage::Init {
            self.register_ram_message(addr, operation);
            return;
        }
        self.register_ram_body(addr, RegisteredBody::RamMessageAdaptive(operation), false);
    }

    /// Registers the guarded E1 OSReceiveMessage path up to the guest sender wakeup.
    pub fn register_ram_message_receive_wake(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MessageReceiveWake),
            false,
        );
    }

    /// Registers the guarded E1 OSSendMessage path up to the guest receiver wakeup.
    pub fn register_ram_message_send_wake(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamThread(ram_thread_wake::ThreadOperation::MessageSendWake),
            false,
        );
    }

    /// Registers a void RAM affine operation at a caller-verified interpreter entry.
    /// The original runs when the FPU, storage mode, or operands are unsuitable.
    pub fn register_ram_affine(&mut self, addr: u32, operation: ram_affine::RamAffine) {
        self.register_ram_body(addr, RegisteredBody::RamAffine(operation), true);
    }

    /// Registers a void paired-single matrix routine with float RAM storage.
    pub fn register_ram_matrix(&mut self, addr: u32, operation: ram_affine::RamMatrix) {
        self.register_ram_body(addr, RegisteredBody::RamMatrix(operation), true);
    }

    /// Registers the returning PSMTXInverse entry for accounted execution.
    pub fn register_ram_matrix_inverse(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamMatrixInverse(ram_affine::RamInverse::Affine),
            false,
        );
    }

    /// Registers the returning PSMTXInvXpose entry for accounted execution.
    pub fn register_ram_matrix_inverse_transpose(&mut self, addr: u32) {
        self.register_ram_body(
            addr,
            RegisteredBody::RamMatrixInverse(ram_affine::RamInverse::Transpose),
            false,
        );
    }

    /// Registers the GQR0 float PSMTXQuat entry for accounted execution.
    pub fn register_ram_quaternion(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamQuaternion, true);
    }

    /// Registers a scalar projection builder at a verified SDK entry.
    pub fn register_ram_projection(&mut self, addr: u32, operation: ram_affine::RamProjection) {
        self.register_ram_body(addr, RegisteredBody::RamProjection(operation), true);
    }

    /// Registers the perspective matrix builder with its guest tangent call.
    pub fn register_ram_perspective(&mut self, addr: u32) {
        self.register_matrix_tail(addr, matrix_tail::MatrixKind::Perspective);
    }

    /// Registers the light projection builder with its guest tangent call.
    pub fn register_ram_light_perspective(&mut self, addr: u32) {
        self.register_matrix_tail(addr, matrix_tail::MatrixKind::LightPerspective);
    }

    /// Registers the look-at matrix stores after the original basis calls.
    pub fn register_ram_look_at(&mut self, addr: u32) {
        self.register_matrix_tail(addr, matrix_tail::MatrixKind::LookAt);
    }

    fn register_matrix_tail(&mut self, addr: u32, kind: matrix_tail::MatrixKind) {
        if let Some(tail) = matrix_tail::MatrixTail::discover(&self.mem, addr, kind) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(tail.resume, RegisteredBody::RamMatrixTail(addr, kind));
            }
        }
    }

    /// Registers an SDK light-object initializer for accounted RAM writes.
    pub fn register_gx_light_init(&mut self, addr: u32, operation: gx_light_init::LightInit) {
        self.register_ram_body(addr, RegisteredBody::RamGxLightInit(operation), true);
    }

    /// Registers an SDK XF upload for accounted FIFO execution.
    pub fn register_gx_matrix_upload(&mut self, addr: u32, operation: gx_matrix::MatrixUpload) {
        self.register_ram_body(addr, RegisteredBody::RamGxMatrix(operation), true);
    }

    /// Registers a guest GX projection record getter or setter.
    pub fn register_gx_projection_state(
        &mut self,
        addr: u32,
        operation: gx_projection::ProjectionState,
    ) {
        self.register_ram_body(addr, RegisteredBody::RamGxProjection(operation), true);
    }

    /// Registers a guest GX viewport setter.
    pub fn register_gx_viewport_state(&mut self, addr: u32, operation: gx_viewport::ViewportState) {
        self.register_ram_body(addr, RegisteredBody::RamGxViewport(operation), true);
    }

    /// Registers GX scissor readback or an ordered GX register write.
    pub fn register_gx_register_state(&mut self, addr: u32, operation: gx_registers::RegisterState) {
        self.register_ram_body(addr, RegisteredBody::RamGxRegisters(operation), true);
    }

    /// Registers an explicitly selected GX texture-object field operation.
    pub fn register_gx_texture_object(&mut self, addr: u32, operation: gx_texobj::TextureObject) {
        self.register_ram_body(addr, RegisteredBody::RamGxTexObj(operation), false);
    }

    /// Registers the checked state tail of an SDK texture constructor.
    pub fn register_gx_texobj_init_tail(
        &mut self,
        addr: u32,
        constructor: gx_texobj_init::Constructor,
    ) {
        if let Some(tail) = gx_texobj_init::InitTail::discover(&self.mem, addr, constructor) {
            if self.native_body(tail.resume).is_none() {
                self.blocks.add_stops(&[tail.resume]);
                self.register_body(
                    tail.resume,
                    RegisteredBody::RamGxTexInitTail(addr, constructor),
                );
            }
        }
    }

    /// Registers only GXLoadTlut's descriptor stores after the second flush.
    pub fn register_gx_load_tlut_tail(&mut self, addr: u32) {
        if let Some(tail) = gx_tlut_tail::TlutTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                self.register_body(tail.resume, RegisteredBody::RamGxTlutTail(addr));
            }
        }
    }

    /// Registers only the shared state stores after GXLoadTexObjPreLoaded's FIFO path.
    pub fn register_gx_preloaded_tail(&mut self, addr: u32) {
        if let Some(tail) = gx_preloaded_tail::PreloadedTail::discover(&self.mem, addr) {
            if self.native_body(tail.resume).is_none() {
                // Indexed draws fall through to the join after their final BP
                // packet. Let the interpreter dispatch there without polling.
                self.blocks.add_stops(&[tail.resume]);
                self.register_body(tail.resume, RegisteredBody::RamGxPreloadedTail(addr));
            }
        }
    }

    /// Registers PSMTXRotTrig's E1 argument layout and float GQR0 stores.
    pub fn register_ram_rotation_trig(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamRotationTrig, true);
    }

    /// Registers the arbitrary-axis matrix builder called after guest sine and cosine.
    pub fn register_ram_rotation_axis(&mut self, addr: u32) {
        self.register_ram_body(addr, RegisteredBody::RamRotationAxis, true);
    }

    /// Registers a void GQR0 float vector operation at a caller-verified interpreter entry.
    /// The original runs when the FPU, storage mode, or operands are unsuitable.
    pub fn register_ram_vector(&mut self, addr: u32, operation: ram_vector::RamVector) {
        self.register_ram_body(addr, RegisteredBody::RamVector(operation), true);
    }

    /// Registers a GQR0 float vector routine with a scalar f1 result.
    /// Accounted and lockstep mode preserve the original's paired CPU state.
    pub fn register_ram_vector_scalar(&mut self, addr: u32, operation: ram_vector::RamVectorScalar) {
        self.register_ram_body(addr, RegisteredBody::RamVectorScalar(operation), true);
        self.native_float.push(addr);
    }

    fn register_ram_body(&mut self, addr: u32, body: RegisteredBody, returns_void: bool) {
        self.native_void.remove(addr);
        self.native_float.retain(|a| *a != addr);
        self.native_pair.retain(|a| *a != addr);
        if returns_void {
            self.native_void.insert(addr);
        }
        self.register_body(addr, body);
    }

    fn register_body(&mut self, addr: u32, body: RegisteredBody) {
        // A new binding at the same address cannot inherit leaf eligibility.
        self.direct.list_next.retain(|&pc| pc != addr);
        self.direct.msr_helpers.retain(|&pc| pc != addr);
        if !self.direct.rel_leaves.is_empty() {
            self.direct.rel_leaves.remove(&addr);
        }
        match self.native_bodies.binary_search_by_key(&addr, |(a, _)| *a) {
            Ok(i) => self.native_bodies[i].1 = body,
            Err(i) => self.native_bodies.insert(i, (addr, body)),
        }
        self.native_filter.insert(addr);
    }

    /// Registers a body for a function that returns nothing. Its checks
    /// compare RAM only: what such a function leaves in `r3` is whatever its
    /// last instruction or callee put there (sometimes a stack address), which
    /// no caller reads.
    pub fn register_native_void(&mut self, addr: u32, body: NativeBody) {
        self.register_native(addr, body);
        self.native_void.insert(addr);
    }

    /// Registers a body for a function that returns a float in `f1` (the body
    /// reports it with [`set_native_f1`]). Its checks compare RAM and `f1`.
    pub fn register_native_float(&mut self, addr: u32, body: NativeBody) {
        self.register_native_void(addr, body);
        if !self.native_float.contains(&addr) {
            self.native_float.push(addr);
        }
    }

    /// Registers a body for a function that returns an `r3:r4` pair (the body
    /// returns `r3` and reports `r4` with [`set_native_r4`]). Its checks
    /// compare RAM, `r3`, and `r4`.
    pub fn register_native_pair(&mut self, addr: u32, body: NativeBody) {
        self.register_native(addr, body);
        if !self.native_pair.contains(&addr) {
            self.native_pair.push(addr);
        }
    }

    /// Registers a Rust body for a REL function, by its location in the
    /// module: it is switched in once the module links (`OSLink` returns),
    /// at the address the module was loaded at. `kind`: 0 returns a word,
    /// 1 nothing (see [`Self::register_native_void`]), 2 a float.
    pub fn register_native_rel(&mut self, at: RelAddress, body: NativeBody, kind: u8) {
        if let Some(addr) = resolve_rel_address_in_memory(&self.mem, at, 4, true) {
            self.register_native_kind(at, addr, body, kind);
        } else {
            self.native_rel_pending.push((at, body, kind));
        }
    }

    /// Install before registering any REL bodies. A sweep reports loaded PCs,
    /// which can overlap unrelated analysis placeholders.
    pub fn set_native_rel_skip(&mut self, addresses: std::collections::HashSet<u32>) {
        self.native_rel_skip = addresses;
    }

    fn register_native_kind(&mut self, at: RelAddress, addr: u32, body: NativeBody, kind: u8) -> bool {
        if self.native_rel_skip.contains(&addr) {
            return false;
        }
        match kind {
            1 => self.register_native_void(addr, body),
            2 => self.register_native_float(addr, body),
            _ => self.register_native(addr, body),
        }
        self.direct.register_rel_leaf(at, addr, kind);
        true
    }

    /// REL bodies still waiting for their module to link.
    pub fn native_rel_pending(&self) -> usize {
        self.native_rel_pending.len()
    }

    /// Keeps only the registered bodies whose address satisfies `keep`.
    pub fn retain_native(&mut self, keep: impl Fn(u32) -> bool) {
        self.native_bodies.retain(|(a, _)| keep(*a));
        self.native_filter = BodyFilter::default();
        for (addr, _) in &self.native_bodies {
            self.native_filter.insert(*addr);
        }
    }

    /// Lockstep mode: run the original, validate the body against it on the
    /// first `budget` switched calls, and keep the original's state.
    pub fn set_native_lockstep(&mut self, on: bool, budget: u32) {
        if on {
            self.mem.track_writes();
        }
        self.native_lockstep = on;
        self.live_fifo_on.set(on);
        self.native_accounted = false;
        self.native_budget = if on { budget } else { 0 };
        self.accounted_entry_budgets.clear();
    }

    /// Accounted replacement: run the body on live state and take the exact
    /// CPU/cycles from the original run on the shadow, for `budget` calls.
    pub fn set_native_accounted(&mut self, on: bool, budget: u32) {
        if on {
            self.mem.track_writes();
        }
        self.native_accounted = on;
        self.native_lockstep = false;
        self.native_budget = if on { budget } else { 0 };
        self.accounted_entry_budgets.clear();
    }

    /// Gives explicit SDK sites independent budgets in accounted mode.
    /// Other registered bodies retain the shared budget.
    pub fn set_sdk_accounted_budget(&mut self, sites: impl Iterator<Item = u32>, budget: u32) {
        self.accounted_entry_budgets = sites.map(|site| (site, budget)).collect();
        self.accounted_entry_budgets
            .sort_unstable_by_key(|&(site, _)| site);
        self.accounted_entry_budgets.dedup_by_key(|(site, _)| *site);
    }

    fn accounted_budget(&self, pc: u32) -> u32 {
        match self
            .accounted_entry_budgets
            .binary_search_by_key(&pc, |&(site, _)| site)
        {
            Ok(index) => self.accounted_entry_budgets[index].1,
            Err(_) => self.native_budget,
        }
    }

    fn consume_accounted_budget(&mut self, pc: u32) {
        match self
            .accounted_entry_budgets
            .binary_search_by_key(&pc, |&(site, _)| site)
        {
            Ok(index) => self.accounted_entry_budgets[index].1 -= 1,
            Err(_) => self.native_budget -= 1,
        }
    }

    /// (validated, failed) lockstep comparisons so far.
    pub fn native_report(&self) -> (u64, u64) {
        (self.native_validated, self.native_failed)
    }

    /// Captures the effective game-body profile and shared budget at startup,
    /// after hook installation and before replay loads a checkpoint or runs code.
    pub fn native_game_profile(&self) -> Option<(u32, Vec<u8>)> {
        if !self.native_accounted {
            return None;
        }
        // Use guest identities and ABI kinds for a fingerprint that survives
        // executable changes and host/guest address relocation of pending RELs.
        let main = self.native_bodies.iter().filter_map(|(addr, body)| {
            if !matches!(body, RegisteredBody::Function(_)) {
                return None;
            }
            let kind = u32::from(self.native_void.contains(addr))
                | (u32::from(self.native_float.contains(addr)) << 1)
                | (u32::from(self.native_pair.contains(addr)) << 2);
            Some([0, 0, *addr, kind])
        });
        let rel = self
            .native_rel_pending
            .iter()
            .map(|(at, _, kind)| [at.module, at.section, at.offset, u32::from(*kind)]);
        let mut records: Vec<_> = main.chain(rel).collect();
        if records.is_empty() {
            return None;
        }
        // Pending modules have no load addresses yet. Include the live-PC
        // exclusions in the accounted profile so distinct filters cannot alias.
        records.extend(self.native_rel_skip.iter().map(|&pc| [u32::MAX, 0, pc, 0]));
        records.sort_unstable();
        let bytes = records.into_iter().flatten().flat_map(u32::to_be_bytes);
        Some((self.native_budget, bytes.collect()))
    }

    /// Successful live accounted game calls and failed calls rolled back to PPC.
    pub fn native_game_report(&self) -> (u64, u64) {
        self.native_game_report
    }

    /// Audited calls left uncompared, including unsupported RAM operands.
    pub fn native_inconclusive(&self) -> u64 {
        self.native_inconclusive
    }

    /// The body whose lockstep call is still waiting for the original to
    /// return. Only one call is checked at a time, so while one waits (a
    /// function that never returns, like a thread's main loop) no other body
    /// is checked: a run that ends with one waiting proves little.
    pub fn native_waiting(&self) -> Option<u32> {
        self.native_pending.as_ref().map(|p| p.addr)
    }

    /// Per body: address, then (validated, failed, inconclusive) lockstep calls.
    pub fn native_per_body(&self) -> Vec<(u32, u64, u64, u64)> {
        self.native_per_body.iter().map(|(a, s)| (*a, s[1], s[2], s[3])).collect()
    }

    /// The per-body counters for `addr` (slot 0: calls begun; then
    /// validated, failed, inconclusive).
    fn body_stats(&mut self, addr: u32) -> &mut [u64; 4] {
        let i = match self.native_per_body.iter().position(|(a, _)| *a == addr) {
            Some(i) => i,
            None => {
                self.native_per_body.push((addr, [0; 4]));
                self.native_per_body.len() - 1
            }
        };
        &mut self.native_per_body[i].1
    }

    /// How many Rust bodies are registered.
    pub fn native_count(&self) -> usize {
        self.native_bodies.len()
    }

    #[inline]
    fn native_body(&self, pc: u32) -> Option<RegisteredBody> {
        self.native_filter.lookup(pc, &self.native_bodies)
    }

    fn message_thread_operation(
        &self,
        body: RegisteredBody,
    ) -> Option<ram_thread_wake::ThreadOperation> {
        use ram_message::RamMessage;
        use ram_thread_wake::ThreadOperation;

        let RegisteredBody::RamMessageAdaptive(operation) = body else {
            return None;
        };
        if self.native_accounted && operation.blocked_ring(&self.mem, &self.cpu.gpr).is_some() {
            return Some(ThreadOperation::MessageBlock(operation));
        }
        if !operation.has_wake_waiters(&self.mem, self.cpu.gpr[3]) {
            return None;
        }
        match operation {
            RamMessage::Send => Some(ThreadOperation::MessageSendWake),
            RamMessage::Receive => Some(ThreadOperation::MessageReceiveWake),
            RamMessage::Init => None,
        }
    }

    /// Runs the Rust body at `pc`, if one is registered: sets `r3` to its
    /// result and returns to `lr`. Returns whether a body ran.
    fn run_native(&mut self, pc: u32) -> bool {
        if self.in_native && (self.native_accounted || self.native_lockstep) {
            return false;
        }
        if self.native_accounted {
            let Some(body) = self.native_body(pc) else { return false };
            // A dispatch probe is not an attempt. Only create a stats row
            // once the selected handler has an outcome to record.
            if self.accounted_budget(pc) == 0
                || self
                    .native_per_body
                    .iter()
                    .any(|(addr, stats)| *addr == pc && stats[0] == u64::MAX)
            {
                return false;
            }
            if self.message_thread_operation(body).is_some()
                || matches!(
                    body,
                    RegisteredBody::RamContextLoad
                        | RegisteredBody::RamAlarm(_)
                        | RegisteredBody::RamThread(_)
                        | RegisteredBody::RamHeapCall(_)
                        | RegisteredBody::InterruptMask(_)
                        | RegisteredBody::RamMatrixTail(..)
                        | RegisteredBody::RamGxTlutTail(_)
                        | RegisteredBody::RamGxPreloadedTail(_)
                        | RegisteredBody::RamGxTexInitTail(..)
                )
            {
                return false;
            }
            return self.accounted(pc, body);
        }
        if self.native_lockstep {
            // The original always runs; the body is checked on a shadow.
            let thread = self.mem.read_u32(CURRENT_THREAD).unwrap_or(0);
            if self.native_pending.is_some() {
                let (switched, at_return, crossed) = {
                    let pending = self.native_pending.as_mut().unwrap();
                    pending.switched |= thread != pending.thread;
                    (
                        pending.switched,
                        pending.return_to == pc && self.cpu.gpr[1] == pending.sp,
                        pending.crossed_slice,
                    )
                };
                if at_return {
                    self.finish_with_parent();
                    // The ordinary dispatcher would have discarded this call
                    // at the poll. Do not swallow a hook at its return site.
                    if !crossed {
                        return true;
                    }
                } else if switched {
                    // A suspended thread may never return to this frame.
                    self.discard_lockstep(Why::ThreadSwitch);
                } else if !crossed
                    || self.native_body(pc).is_none()
                    || self.body_stats(pc)[0] >= u64::from(self.native_budget)
                {
                    return false;
                }
            }
            let Some(body) = self.native_body(pc) else { return false };
            if self.message_thread_operation(body).is_some()
                || matches!(
                    body,
                    RegisteredBody::RamContextLoad
                        | RegisteredBody::RamAlarm(_)
                        | RegisteredBody::RamThread(_)
                        | RegisteredBody::RamHeapCall(_)
                        | RegisteredBody::InterruptMask(_)
                        | RegisteredBody::RamMatrixTail(..)
                        | RegisteredBody::RamGxTlutTail(_)
                        | RegisteredBody::RamGxPreloadedTail(_)
                        | RegisteredBody::RamGxTexInitTail(..)
                )
                || body.writes_gx_fifo()
            {
                return false;
            }
            if !matches!(
                body,
                RegisteredBody::RamThreadTerminated
                    | RegisteredBody::RamGxTexObj(_)
                    | RegisteredBody::RamContextInstallOwner
                    | RegisteredBody::RamConditionInit
                    | RegisteredBody::RamHeapListInit
                    | RegisteredBody::RamReadTimeBase
                    | RegisteredBody::RamAlarmUserData(_)
            )
                && self.body_stats(pc)[0] < u64::from(self.native_budget)
            {
                self.begin_lockstep(pc, body);
            }
            return false;
        }
        let body = self.native_body(pc);
        let checked_nested = self.checked_nested_sync(pc, body);
        if !checked_nested
            && !body.is_some_and(|b| b.supports_entry(&self.cpu) && !b.requires_accounting())
        {
            return false;
        }
        if !self.direct_allowed(pc, self.cpu.lr) {
            return false;
        }
        // Single-shot atomic uncontended mutex transitions never push a host
        // Rust frame and never sleep, so they are safe on any thread with
        // FPU/EE either on or off.
        if self.direct.integer_leaves
            && matches!(body, Some(RegisteredBody::Function(_)))
            && matches!(pc, integer_sync::LOCK | integer_sync::UNLOCK)
        {
            return self.try_direct_sync(pc).is_some();
        }
        let thread = self.mem.read_u32(CURRENT_THREAD).unwrap_or(0);
        if self.in_native && thread != self.direct.thread {
            if self.direct.integer_leaves && matches!(body, Some(RegisteredBody::Function(_))) {
                if matches!(pc, 0x801B_1140 | 0x801B_1160 | 0x801B_1180)
                    && self.try_direct_interrupt_mask(pc)
                {
                    return true;
                }
                if matches!(
                    pc,
                    integer_sync::SEND_EVENT | integer_sync::GKI_SEND | integer_sync::BTA_SEND
                ) && self.try_direct_sync(pc).is_some()
                {
                    return true;
                }
            }
            self.direct.other_thread += 1;
            return false;
        }
        if checked_nested {
            return self.try_direct_sync(pc).is_some();
        }
        let Some(body) = body else { return false };
        // The general lock adapter can sleep. Only the checked paths may
        // handle these mutex entries on the live host stack.
        if matches!(pc, integer_sync::LOCK | integer_sync::UNLOCK) {
            return false;
        }
        // With the FPU off the FPRs are another thread's (the OS switches
        // them lazily): take the exception that loads this one's, as its
        // next float instruction would, and come back here. With interrupts
        // off too this may be an interrupt handler. Only the audited leaves
        // can run without touching another thread's FPRs or changing the MSR.
        if self.direct.needs_fpu_restore(pc, self.cpu.msr) {
            if self.cpu.msr & MSR_EE != 0 {
                self.cpu.exception(0x800, pc);
                return true;
            }
            // Use checked transitions for the SDK paths that cannot run
            // through their normal adapters with the guest FPU suspended.
            if self.direct.integer_leaves
                && matches!(body, RegisteredBody::Function(_))
                && match pc {
                    integer_sync::GKI_DISABLE
                    | integer_sync::GKI_ENABLE
                    | integer_sync::GETBUF
                    | integer_sync::GETPOOLBUF
                    | integer_sync::ENQUEUE
                    | integer_sync::DEQUEUE
                    | integer_sync::CANCEL
                    | integer_sync::TV_FORMAT
                    | integer_sync::READ_MBOX
                    | integer_sync::GKI_SEND
                    | integer_sync::BTA_SEND
                    | integer_sync::SEND_EVENT
                    | integer_sync::FREEBUF
                    | integer_sync::AX_SERVICE
                    | integer_sync::AX_CALLBACK
                    | integer_sync::AX_VOICE
                    | integer_sync::AX_AUX_A
                    | integer_sync::AX_AUX_B
                    | integer_sync::AX_AUX_C
                    | integer_sync::DVD_FIRST
                    | integer_sync::DVD_POP
                    | integer_sync::DVD_UNLINK
                    | integer_sync::WUD_BUSY
                    | integer_sync::WUD_UPDATE_SC
                    | integer_sync::DVD_WORK
                    | integer_sync::GX_THREAD
                    | integer_sync::FRAME_ALLOC
                    | integer_sync::EXP_FREE
                    | integer_sync::SC_STATUS
                    | integer_sync::SPEAKER_UPDATE
                    | integer_sync::SPEAKER_EXEC
                    | integer_sync::OS_GET_TIME
                    | integer_sync::USB_LOG
                    | integer_sync::WAKE_THREAD
                    | threads::INSTALL_CONTEXT => self.try_direct_sync(pc).is_some(),
                    _ => self.try_direct_interrupt_mask(pc) || self.try_direct_msr(pc),
                }
            {
                return true;
            }
            if pc == MEMCPY.0
                && self.direct.integer_leaves
                && self.version == Version::E1
                && matches!(body, RegisteredBody::Function(_))
                && self.cpu.lr != OS_EXIT_THREAD.0
                && !self.interpreter_observes_body(pc, MEMCPY_END - 4)
                && integer_copy::try_copy(&mut self.cpu, &mut self.mem, self.slices.borrow().end)
            {
                self.direct.calls += 1;
                return true;
            }
            self.direct.fpu_off += 1;
            return false;
        }
        // A thread's main function: it returns only when the thread ends, and
        // until then nothing else could run as Rust.
        if self.cpu.lr == OS_EXIT_THREAD.0 {
            return false;
        }
        self.execute_direct(pc, body, thread)
    }

    fn checked_nested_sync(&self, pc: u32, body: Option<RegisteredBody>) -> bool {
        // DIRECT_ORIGINAL deliberately excludes the sleeping receive adapter.
        // Only the checked transfer can intercept it during a nested call.
        self.in_native
            && self.direct.integer_leaves
            && match body {
                None => pc == integer_sync::RECEIVE,
                Some(RegisteredBody::Function(_)) => {
                    matches!(
                        pc,
                        integer_sync::SEND
                            | integer_sync::RECEIVE
                            | integer_sync::WAKE_THREAD
                            | integer_sync::TRY_LOCK
                            | integer_sync::WPAD_INIT
                            | integer_sync::END_PAD
                    )
                }
                _ => false,
            }
    }

    fn direct_allowed(&self, pc: u32, lr: u32) -> bool {
        // The run loop's hooks replace or watch these originals.
        if self.addrs.may_be_special(pc) && self.addrs.special.binary_search(&pc).is_ok() {
            return false;
        }
        if self.direct.polling || (!self.direct.off.is_empty() && self.direct.off.contains_key(&pc))
        {
            return false;
        }
        // Privileged SPR/MSR wrapper shims call their own address to reach an
        // instruction Rust has no form for; ordinary recursive bodies (e.g.
        // nw4r::lyt::Pane tree walks, std::sort) may recurse natively up to
        // MAX_DIRECT_DEPTH.
        if self.in_native
            && ((pc == self.native_frame.0
                && lr == CALL_RETURN
                && (is_self_forwarding_shim(pc) || self.direct.msr_helpers.contains(&pc)))
                || self.direct.depth >= MAX_DIRECT_DEPTH)
        {
            return false;
        }
        // A body called by a body runs the original unless nesting is asked
        // for, and even then only on the thread the outer ones are on: bodies
        // return in the order the host's stack holds them, and two threads'
        // calls need not.
        // Not while the console starts up (no module linked yet): those bodies
        // run once, and `OSInit` hangs with them nested.
        if self.in_native && (!self.direct.nest || self.linked.is_empty() || !nest_allowed(pc)) {
            return false;
        }
        true
    }

    #[inline(always)]
    fn execute_direct(&mut self, pc: u32, body: RegisteredBody, thread: u32) -> bool {
        self.direct.calls += 1;
        self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
        let gprs = self.cpu.gpr;
        // A nested integer adapter needs neither snapshot. Its own calls
        // still see the live CPU, including FP arguments and results.
        let short = self.in_native && matches!(body, RegisteredBody::Function(f) if f.gpr_only);
        let snapshot;
        let fprs = if short {
            &[[0.0; 2]; 32]
        } else {
            snapshot = self.cpu.fpr;
            &snapshot
        };
        let lr = self.cpu.lr;
        let saved_frame = self.native_frame;
        self.native_frame = (pc, gprs[1], 0);
        let nested = core::mem::replace(&mut self.in_native, true);
        self.direct.depth = self.direct.depth.saturating_add(1);
        self.direct.thread = thread;
        let outer_entry = (!short).then(|| set_hook_entry(self.cpu.hook_entry_regs()));
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            run_native(pc, body, self, &gprs, fprs, lr)
        }));
        if let Some(entry) = outer_entry {
            set_hook_entry(entry);
        }
        self.direct.depth = self.direct.depth.saturating_sub(1);
        self.in_native = nested;
        self.native_frame = saved_frame;
        let ret = match panicked {
            // A body that faults in direct context (e.g. __start calling a
            // guest helper on loader registers) is disabled for the run
            // and the original executes instead, as on a lockstep panic.
            // Writes it made before panicking are not rolled back: direct
            // mode is a test-build mode, accounted mode is the safe one.
            Err(_) => {
                self.direct.off.insert(pc, DirectOff::Panicked);
                self.cpu.gpr = gprs;
                self.cpu.lr = lr;
                self.cpu.pc = pc;
                self.native_inconclusive += 1;
                return false;
            }
            Ok(ret) => ret,
        };
        let Some(ret) = ret else { return false };
        // A generated `Void` adapter returns 0, but its original usually
        // leaves r3 holding what it was given (a constructor returns `this`)
        // and some callers read it.
        self.cpu.gpr[3] = if matches!(body, RegisteredBody::Function(_)) && self.native_void.contains(&pc) {
            gprs[3]
        } else {
            ret
        };
        if let Some(f1) = take_native_f1().filter(|_| self.native_float.contains(&pc)) {
            self.cpu.fpr[1][0] = f1;
        }
        if let Some(r4) = take_native_r4().filter(|_| self.native_pair.contains(&pc)) {
            self.cpu.gpr[4] = r4;
        }
        self.cpu.pc = self.cpu.lr;
        true
    }

    /// Whether a guest call now comes from a body direct mode is running.
    fn direct_body_running(&self) -> bool {
        self.in_native && !self.native_accounted && !self.native_lockstep
    }

    /// Running totals for the window title: calls the Rust rewrite's bodies
    /// ran, and all the game's function calls, interpreted or recompiled.
    pub fn call_counts(&self) -> (u64, u64) {
        let rust = if self.native_accounted || self.native_lockstep { 0 } else { self.direct.calls };
        (rust, self.cpu.calls + self.direct.guest_calls)
    }

    /// Direct mode: bodies run, guest calls they made, calls left to the
    /// original for the thread and for the FPU, and the bodies that went back
    /// to the original for good.
    pub fn native_direct_report(&self) -> Option<([u64; 4], Vec<(u32, DirectOff)>)> {
        if self.native_accounted || self.native_lockstep || self.native_bodies.is_empty() {
            return None;
        }
        let mut off: Vec<_> = self.direct.off.iter().map(|(&a, &why)| (a, why)).collect();
        off.sort_unstable_by_key(|&(a, _)| a);
        let d = &self.direct;
        Some(([d.calls, d.guest_calls, d.other_thread, d.fpu_off], off))
    }

    /// Subset of guest calls that went straight to a registered Rust function.
    pub fn native_nested_calls(&self) -> u64 {
        self.direct.nested_calls
    }

    // Only ordinary adapters can return without entering the interpreter.
    // Leave FPU exceptions, checked SDK transitions and observers on the
    // normal path. It owns fallback accounting, including thread skips.
    #[inline]
    fn nested_function(&mut self, pc: u32) -> Option<NativeFunction> {
        if self.cpu.msr & guest_cpu::MSR_FP == 0 {
            return None;
        }
        self.nested_function_ignoring_fp(pc)
    }

    #[inline]
    fn nested_function_ignoring_fp(&mut self, pc: u32) -> Option<NativeFunction> {
        if !self.direct_body_running()
            || !self.link_calls.is_empty()
            || self.display.watching()
            || self.direct.polling
            || !self.direct.nest
            || self.linked.is_empty()
            || self.direct.depth >= MAX_DIRECT_DEPTH
            || (self.native_frame.0 == pc
                && (is_self_forwarding_shim(pc) || self.direct.msr_helpers.contains(&pc)))
            || matches!(pc, CALL_RETURN | integer_sync::LOCK | integer_sync::UNLOCK)
        {
            return None;
        }
        let slot = BodyFilter::slot(pc);
        let disabled = self.direct.off.len();
        let function = match self.native_filter.nested.get(slot).copied().flatten() {
            Some((addr, count, function)) if addr == pc && count == disabled => function,
            _ => self.resolve_nested(pc, slot, disabled)?,
        };
        if self.checked_nested_sync(pc, Some(RegisteredBody::Function(function)))
            || self.mem.read_u32(CURRENT_THREAD).unwrap_or(0) != self.direct.thread
        {
            return None;
        }
        Some(function)
    }

    // The special-address list and environment filters are fixed for the run.
    // Never cache the active thread, a caller's own address or its CPU state.
    #[inline(never)]
    fn resolve_nested(&mut self, pc: u32, slot: usize, disabled: usize) -> Option<NativeFunction> {
        let RegisteredBody::Function(function) = self.native_body(pc)? else {
            return None;
        };
        if !self.direct_allowed(pc, CALL_RETURN) {
            return None;
        }
        let nested = &mut self.native_filter.nested;
        if nested.is_empty() {
            nested.resize(BodyFilter::SLOTS, None);
        }
        nested[slot] = Some((pc, disabled, function));
        Some(function)
    }

    // Each MSR wrapper calls its own address to execute one privileged
    // instruction and a blr. Retire both only if the return cannot poll.
    fn nested_msr(&mut self, pc: u32, args: &[u32], fprs: &[f64]) -> Option<GuestCallResult> {
        if args.len() > 1
            || !fprs.is_empty()
            || !self.direct.msr_helpers.contains(&pc)
            || self.cpu.cycles.saturating_add(2) >= self.slices.borrow().end
            || self.cpu.msr & guest_cpu::MSR_FP_FORCE != 0
            || self.recomp.is_some()
            || !self.gx_trace_sites.is_empty()
            || self.native_filter.may_contain(pc + 4)
            || (self.addrs.may_be_special(pc + 4)
                && self.addrs.special.binary_search(&(pc + 4)).is_ok())
        {
            return None;
        }
        if self.cpu.msr & guest_cpu::MSR_FP == 0
            && (!self.direct.integer_leaves || self.cpu.msr & MSR_EE != 0)
        {
            return None;
        }
        self.nested_function_ignoring_fp(pc)?;
        let code = match pc {
            MSR_GET => 0x7c60_00a6_4e80_0020u64,
            MSR_SET => 0x7c60_0124_4e80_0020u64,
            _ => return None,
        };
        if self.mem.ram(pc, 8)? != code.to_be_bytes() {
            return None;
        }
        let mut result = self.call_result();
        if pc == MSR_SET {
            result.r3 = args.first().copied().unwrap_or(result.r3);
            self.cpu.msr = result.r3;
        } else {
            result.r3 = self.cpu.msr;
        }
        let caller_pc = self.cpu.pc;
        self.cpu.finish_native_leaf(pc + 4);
        self.cpu.pc = caller_pc;
        self.cpu.cycles += 2;
        self.steps += 2;
        // Count the wrapper and its self-call exactly as call_in_place does.
        let _ = take_native_f1();
        let _ = take_native_r4();
        self.direct.guest_calls += 2;
        self.direct.calls += 1;
        self.direct.nested_calls += 1;
        self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
        Some(result)
    }

    // Both list iterators take (list, previous) and only read RAM. With
    // access charging off they cannot poll or call out, so there is no
    // need to decode the caller's frame or copy the CPU into an adapter.
    #[inline]
    fn nested_list_next(&mut self, pc: u32, args: &[u32], fprs: &[f64]) -> Option<GuestCallResult> {
        let &[list, previous] = args else { return None };
        if !fprs.is_empty() {
            return None;
        }
        let (r3, _) = self.scan_list(pc, list, previous, 0, &|_, _| false)?;
        Some(GuestCallResult {
            r3,
            r4: previous,
            ..self.call_result()
        })
    }

    /// A guest call from a body direct mode is running: what the original's
    /// `bl` would have done. The callee runs on the live thread, below the
    /// original's frame at `stack_top`, with the machine state as it is:
    /// interrupts are delivered, threads may switch, and what it changes in
    /// the MSR, the SPRs and the timers stays. ([`System::call_guest`] is for
    /// calls from outside the game: it undoes all of that, which left
    /// `OSDisableInterrupts` without effect and the boot in `PPCHalt`.)
    fn call_in_place(&mut self, addr: u32, gprs: &[u32], fprs: &[f64], stack_top: u32) -> Result<GuestCallResult, String> {
        if gprs.len() > 8 || fprs.len() > 8 {
            return Err("guest call exceeds the argument registers".into());
        }
        self.direct.guest_calls += 1;
        // Cache range loops are no-ops (`replace` returns to `lr` immediately):
        // skip the full register save/restore and `run_in_place` dispatch.
        if addr != 0
            && self.link_calls.is_empty()
            && !self.display.watching()
            && self.gx_trace_sites.is_empty()
            && self.addrs.return_at_once[..DC_LOOPS].contains(&addr)
        {
            let mut result = self.call_result();
            if let Some(&r3) = gprs.first() {
                result.r3 = r3;
            }
            if let Some(&r4) = gprs.get(1) {
                result.r4 = r4;
            }
            for (slot, &val) in result.r5_r10.iter_mut().zip(gprs.get(2..).unwrap_or(&[])) {
                *slot = val;
            }
            self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
            return Ok(result);
        }
        let nested = if self.cpu.msr & guest_cpu::MSR_FP != 0 {
            self.nested_function(addr)
        } else if fprs.is_empty()
            && self.direct.integer_leaves
            && !self.direct.needs_fpu_restore(addr, self.cpu.msr)
        {
            self.nested_function_ignoring_fp(addr)
        } else {
            None
        };
        if let Some(function) = nested {
            // Adapters have no mutable CPU access. Their own guest calls and
            // interrupt polls restore the caller. Save only the registers we
            // overwrite and defer a full save until we need guest execution.
            let saved = (self.cpu.gpr[1], self.cpu.lr, self.cpu.pc);
            let args: [u32; 8] = self.cpu.gpr[3..11].try_into().unwrap();
            self.cpu.gpr[1] = stack_top;
            self.set_call_args(addr, gprs, fprs);
            let result = self.call_nested_adapter(addr, function, stack_top);
            self.cpu.gpr[3..11].copy_from_slice(&args);
            (self.cpu.gpr[1], self.cpu.lr, self.cpu.pc) = saved;
            self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
            return result.map_err(|e| format!("call to {addr:#010x} {e}"));
        }
        let caller = (self.cpu.gpr, self.cpu.cr, self.cpu.xer, self.cpu.lr, self.cpu.ctr, self.cpu.pc);
        self.cpu.gpr[1] = stack_top;
        if !fprs.is_empty() && self.cpu.msr & guest_cpu::MSR_FP == 0 {
            // An earlier call slept: have the OS load this thread's FPRs first.
            self.cpu.exception(0x800, CALL_RETURN);
            self.run_in_place(stack_top)?;
        }
        self.set_call_args(addr, gprs, fprs);
        if addr == STRCMP.0 && self.try_direct_strcmp(true) {
            if self.cpu.cycles >= self.slices.borrow().end && !self.direct.polling {
                self.poll_in_place();
            }
        } else if matches!(
            addr,
            integer_sync::LOCK
                | integer_sync::UNLOCK
                | integer_sync::SEND_EVENT
                | integer_sync::GKI_SEND
                | integer_sync::BTA_SEND
        ) && matches!(self.native_body(addr), Some(RegisteredBody::Function(_)))
            && self.try_direct_sync_with_budget(addr, u64::MAX).is_some()
        {
            if self.cpu.cycles >= self.slices.borrow().end && !self.direct.polling {
                self.poll_in_place();
            }
        } else if self.cpu.msr & (guest_cpu::MSR_FP | MSR_EE) == 0
            && self.direct.integer_leaves
            && matches!(self.native_body(addr), Some(RegisteredBody::Function(_)))
            && ((matches!(addr, 0x801B_1140 | 0x801B_1160 | 0x801B_1180)
                && self.try_direct_interrupt_mask(addr))
                || (matches!(
                    addr,
                    integer_sync::USB_LOG
                        | integer_sync::OS_GET_TIME
                        | integer_sync::SC_STATUS
                        | integer_sync::WUD_UPDATE_SC
                        | integer_sync::CANCEL
                        | integer_sync::GKI_DISABLE
                        | integer_sync::GKI_ENABLE
                        | integer_sync::READ_MBOX
                        | integer_sync::FREEBUF
                        | integer_sync::GETBUF
                        | integer_sync::GETPOOLBUF
                        | integer_sync::ENQUEUE
                        | integer_sync::DEQUEUE
                ) && self.try_direct_sync_with_budget(addr, u64::MAX).is_some()))
        {
            if self.cpu.cycles >= self.slices.borrow().end && !self.direct.polling {
                self.poll_in_place();
            }
        } else {
            self.run_in_place(stack_top)
                .map_err(|e| format!("call to {addr:#010x} {e}"))?;
        }
        let result = self.call_result();
        self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
        (
            self.cpu.gpr,
            self.cpu.cr,
            self.cpu.xer,
            self.cpu.lr,
            self.cpu.ctr,
            self.cpu.pc,
        ) = caller;
        Ok(result)
    }

    #[inline]
    fn set_call_args(&mut self, addr: u32, gprs: &[u32], fprs: &[f64]) {
        self.cpu.gpr[3..3 + gprs.len()].copy_from_slice(gprs);
        for (register, &value) in self.cpu.fpr[1..].iter_mut().zip(fprs) {
            register[0] = value;
        }
        self.cpu.lr = CALL_RETURN;
        self.cpu.pc = addr;
    }

    fn call_nested_adapter(
        &mut self,
        addr: u32,
        function: NativeFunction,
        sp: u32,
    ) -> Result<GuestCallResult, String> {
        let thread = self.direct.thread;
        let retraces = self.hw.borrow().retraces;
        let end = self.slices.borrow().end;
        let returned = self.execute_direct(addr, RegisteredBody::Function(function), thread);
        if returned {
            self.direct.nested_calls += 1;
            if self.cpu.cycles < end && self.link_calls.is_empty() {
                return Ok(self.call_result());
            }
        }
        // On panic the adapter is now disabled and the original must run.
        // On a slice crossing resume after the return branch, exactly once.
        let caller = (self.cpu.gpr, self.cpu.cr, self.cpu.xer, self.cpu.ctr);
        let result = self
            .resume_in_place(sp, thread, retraces, end, returned)
            .map(|()| self.call_result());
        (self.cpu.gpr, self.cpu.cr, self.cpu.xer, self.cpu.ctr) = caller;
        result
    }

    fn call_result(&self) -> GuestCallResult {
        GuestCallResult {
            r3: self.cpu.gpr[3],
            r4: self.cpu.gpr[4],
            f1: self.cpu.fpr[1][0],
            r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]),
        }
    }

    /// Lets a body reached through another body's guest call run as Rust too.
    pub fn set_native_direct_nest(&mut self, nest: bool) {
        self.direct.nest = nest;
        self.direct.integer_leaves = nest
            && self.version == Version::E1
            && std::env::var("NSMBW_RUST_BODIES_FP_LEAVES").as_deref() == Ok("1");
    }

    /// Sets what each guest memory access costs a body in direct mode.
    pub fn set_native_direct_cycles(&mut self, per_access: u64) {
        self.direct.access_cycles = per_access;
    }

    /// Ends a slice in the middle of a body: the hardware runs up to the
    /// clock and a pending interrupt is handled, between two of its accesses.
    fn poll_in_place(&mut self) {
        let caller = (self.cpu.gpr, self.cpu.cr, self.cpu.xer, self.cpu.lr, self.cpu.ctr, self.cpu.pc);
        let sp = self.frame_base();
        self.cpu.gpr[1] = sp;
        self.cpu.pc = CALL_RETURN;
        self.end_slice();
        if self.cpu.pc != CALL_RETURN {
            self.direct.polling = true;
            let ran = self.run_in_place(sp);
            self.direct.polling = false;
            if let Err(e) = ran {
                eprintln!("interrupt in the Rust body for {:#010x} {e}", self.native_frame.0);
            }
        }
        (self.cpu.gpr, self.cpu.cr, self.cpu.xer, self.cpu.lr, self.cpu.ctr, self.cpu.pc) = caller;
        self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
    }

    /// Runs the guest until this thread is back at [`CALL_RETURN`] with its
    /// stack at `sp`, ending slices as [`System::run_field`] does.
    fn run_in_place(&mut self, sp: u32) -> Result<(), String> {
        let thread = self.mem.read_u32(CURRENT_THREAD).unwrap_or(0);
        let retraces = self.hw.borrow().retraces;
        let end = self.slices.borrow().end;
        self.resume_in_place(sp, thread, retraces, end, false)
    }

    fn resume_in_place(
        &mut self,
        sp: u32,
        thread: u32,
        retraces: u64,
        mut end: u64,
        mut after_branch: bool,
    ) -> Result<(), String> {
        let mut switched = false;
        loop {
            if after_branch && self.cpu.cycles >= end {
                after_branch = false;
                self.finish_slice(&mut end);
                if self.shutdown_requested() {
                    return Err("stopped: Wii shut down".into());
                }
                switched |= self.mem.read_u32(CURRENT_THREAD).unwrap_or(0) != thread;
                if self.hw.borrow().retraces > retraces + CALL_FIELDS {
                    return Err(format!("did not return in {CALL_FIELDS} fields"));
                }
                continue;
            }
            let pc = self.cpu.pc;
            if pc == CALL_RETURN && self.cpu.gpr[1] == sp {
                if self.link_calls.last().is_some_and(|c| c.1 == CALL_RETURN) {
                    let (header, _) = self.link_calls.pop().unwrap();
                    self.record_link(header);
                }
                if switched && self.hw.borrow().retraces > retraces {
                    self.direct.off.insert(self.native_frame.0, DirectOff::Slept);
                }
                return Ok(());
            }
            if !self.link_calls.is_empty()
                || self.display.watching()
                || self.addrs.may_be_special(pc)
                || self.native_body(pc).is_some()
                || (matches!(pc, integer_sync::RECEIVE | PTMF_SCALL) && self.direct.integer_leaves)
            {
                if self.before(pc) {
                    self.finish_slice(&mut end);
                    switched |= self.mem.read_u32(CURRENT_THREAD).unwrap_or(0) != thread;
                    continue;
                }
                if self.cpu.pc != pc {
                    // Answered on the host: that was its `blr`.
                    after_branch = true;
                    continue;
                }
            }
            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks).map_err(|e| format!("stopped: {e:?}"))?;
            self.steps += u64::from(n);
            after_branch = branch;
        }
    }

    /// Snapshots the pre-call machine into the shadow and lets the original
    /// run. The comparison happens when control returns to `lr`.
    fn begin_lockstep(&mut self, pc: u32, body: RegisteredBody) {
        let return_to = self.cpu.lr & !3;
        if return_to == 0 || return_to == pc {
            return;
        }
        let crosses_poll = body.exact_ram_cycle_bound().is_some_and(|cycles| {
            self.cpu.cycles.saturating_add(cycles) >= self.slices.borrow().end
        });
        if crosses_poll
            || matches!(body, RegisteredBody::RamThreadBasePriority
                if threads::thread_base_priority(&self.mem, pc, self.cpu.gpr[3]).is_none())
            || matches!(body, RegisteredBody::RamExpHeapBlockSize
            if heap::exp_heap_block_size(&self.mem, pc, self.cpu.gpr[3]).is_none())
            || matches!(body, RegisteredBody::RamUnitHeapFree
                if heap::unit_heap_free_inputs(&self.mem, pc, &self.cpu.gpr).is_none())
            || matches!(body, RegisteredBody::RamContextClear
                if threads::context_clear_inputs(&self.mem, pc, self.cpu.gpr[3]).is_none())
            || matches!(body, RegisteredBody::RamContextInit
                if threads::context_init_inputs(&self.mem, pc, self.cpu.gpr[3], self.cpu.lr).is_none())
            || matches!(body, RegisteredBody::RamContextSave
                if threads::context_save_inputs(&self.mem, pc, &self.cpu).is_none())
            || matches!(body, RegisteredBody::RamCurrentRecord(record)
                if record.read(&self.mem, pc).is_none())
        {
            // An ineligible call may fault or cross a hardware poll before returning.
            self.native_inconclusive += 1;
            self.why(Why::RamBodyPoll);
            let stats = self.body_stats(pc);
            stats[0] += 1;
            stats[3] += 1;
            return;
        }
        // Lane DE: snapshot the DSP mailbox/IPC registers before the
        // original runs (the peek pops nothing). `0x801D5990` opens with
        // a native poll loop on the mailbox ready bit: with an empty
        // queue at entry the message it waits for can only arrive by a
        // later hardware advance, which the frozen snapshot cannot
        // supply, and the shadow loop would never end -- decline the
        // check instead. (A mail already queued with a future deadline
        // is in the snapshot and polls ready at once; see MmioSnapshot.)
        // `load` copies RAM only, so capturing before it is equivalent.
        let snapshot = MMIO_SNAPSHOT
            .contains(&pc)
            .then(|| MmioSnapshot::capture(&self.hw));
        if pc == 0x801D_5990
            && snapshot.as_ref().is_some_and(|s| s.dsp.queue.is_empty())
        {
            self.native_inconclusive += 1;
            self.why(Why::DspMailbox);
            let stats = self.body_stats(pc);
            stats[0] += 1;
            stats[3] += 1;
            return;
        }
        if self.native_pending.is_none() {
            *self.live_fifo.borrow_mut() = FifoLog::default();
        }
        let parent = self.suspend_lockstep(return_to);
        let shadow = self.native_shadow.get_or_insert_with(ShadowRuntime::new);
        if !shadow.load(&self.cpu, &self.mem) {
            self.why(Why::ShadowLoad);
            if let Some(parent) = parent {
                self.decline_pending(parent.pending, Why::ShadowLoad);
            }
            return;
        }
        if let Some(snap) = snapshot {
            *shadow.mmio_snapshot.borrow_mut() = Some(snap);
        }
        self.native_pending = Some(PendingNative {
            addr: pc,
            return_to,
            cpu: self.cpu.clone(),
            sp: self.cpu.gpr[1],
            exceptions: self.cpu.exceptions,
            ios_writes: self.hw.borrow().ios_writes,
            tb_reads: self.cpu.tb_reads,
            thread: self.mem.read_u32(CURRENT_THREAD).unwrap_or(0),
            switched: false,
            crossed_slice: false,
            fifo_mark: self.live_fifo.borrow().bytes.len(),
            parent,
        });
        // The original's time-base reads, replayed to the body on the shadow.
        self.cpu.tb_record = Some(Box::default());
        self.body_stats(pc)[0] += 1;
    }

    fn suspend_lockstep(&mut self, return_to: u32) -> Option<Box<SuspendedCall>> {
        let pending = self.native_pending.take()?;
        // A tail entry can share the caller's return. Keep the existing
        // priority of the new hook in that case and at the depth limit.
        let mut suspended = 0;
        let mut up = pending.parent.as_deref();
        while let Some(call) = up {
            suspended += 1;
            up = call.pending.parent.as_deref();
        }
        if !pending.crossed_slice
            || return_to == pending.return_to
            || self.cpu.gpr[1] >= pending.sp
        {
            self.decline_pending(pending, Why::NestedOther);
            return None;
        }
        let mut pending = pending;
        if suspended >= MAX_SUSPENDED {
            // Keep the newest parents: drop only the oldest suspended call.
            let mut cur = &mut pending;
            while cur.parent.as_ref().is_some_and(|p| p.pending.parent.is_some()) {
                cur = &mut cur.parent.as_mut().unwrap().pending;
            }
            let oldest = cur.parent.take().unwrap();
            self.decline_pending(oldest.pending, Why::NestedDepthCap);
        }
        let mut parent = Box::new(SuspendedCall {
            pending,
            pages: Vec::new(),
        });
        if !parent.capture(&self.mem, &self.native_shadow.as_ref().unwrap().mem) {
            self.decline_pending(parent.pending, Why::ReplayPagesCap);
            return None;
        }
        Some(parent)
    }

    /// Always validate the child first. A parent can resume only if its
    /// entire entry image is recoverable, and must still pass replay_return.
    fn finish_with_parent(&mut self) {
        let Some(mut parent) = self.native_pending.as_mut().and_then(|p| p.parent.take()) else {
            self.finish_lockstep();
            return;
        };
        let child = self.native_pending.as_ref().unwrap();
        let resume = !child.switched
            && self.cpu.exceptions == parent.pending.exceptions
            && self.cpu.tb_reads == parent.pending.tb_reads
            && self.hw.borrow().ios_writes == parent.pending.ios_writes
            && parent.capture(&self.mem, &self.native_shadow.as_ref().unwrap().mem);
        self.finish_lockstep();
        let shadow = self.native_shadow.as_mut().unwrap();
        // Remove child-only shadow writes, including writes by failed bodies.
        if !resume || !shadow.load(&parent.pending.cpu, &self.mem) {
            self.decline_pending(parent.pending, Why::ParentResume);
            return;
        }
        for (addr, bytes) in parent.pages {
            shadow
                .mem
                .ram_mut(addr, PAGE)
                .unwrap()
                .copy_from_slice(&bytes);
        }
        // Keep these shadow dirty bits for the parent's replay and RAM check.
        self.native_pending = Some(parent.pending);
    }

    /// Runs the body on the shadow's pre-call state and compares its RAM and
    /// r3 with what the original left in the live machine.
    fn finish_lockstep(&mut self) {
        let record = self.cpu.tb_record.take();
        let Some(mut pending) = self.native_pending.take() else {
            return;
        };
        // At an end-of-slice return there is no continuation check for the parent.
        if let Some(parent) = pending.parent.take() {
            self.decline_pending(parent.pending, Why::SliceEndDrop);
        }
        // 0x801A9B90 (PPCSync, lane EF-A1) is `sc; blr`: the original's
        // single exception has no RAM effect and the body returns at once,
        // so the exceptions clause alone must not skip its check.
        // A call that read the time base is checkable when the shadow can be
        // fed the very values the original read, in order: every read was
        // logged, the call stayed inside one slice, and the body is Rust that
        // reads time through guest calls. Anything else stays inconclusive.
        let tb_reads = self.cpu.tb_reads.wrapping_sub(pending.tb_reads);
        let tb_log = record.filter(|log| {
            tb_reads != 0
                && !log.bad
                && log.reads.len() as u64 == tb_reads
                && matches!(self.native_body(pending.addr), Some(RegisteredBody::Function(_)))
        });
        let early = if self.cpu.exceptions != pending.exceptions && pending.addr != 0x801A_9B90 {
            Some(Why::ExceptionOrIrq)
        } else if self.hw.borrow().ios_writes != pending.ios_writes {
            Some(Why::IosReply)
        } else if self.cpu.tb_reads != pending.tb_reads
            && tb_log.is_none()
            && !TB_TIMING_EXEMPT.contains(&pending.addr)
        {
            Some(Why::MftbUnreplayed)
        } else if pending.switched {
            Some(Why::ThreadSwitch)
        } else {
            None
        };
        if let Some(why) = early {
            self.why(why);
            self.native_inconclusive += 1;
            self.body_stats(pending.addr)[3] += 1;
            return;
        }
        let Some(body) = self.native_body(pending.addr) else { return };
        let fifo = self.hw.borrow().cpu_fifo();
        let live_fifo = {
            let log = self.live_fifo.borrow();
            (!log.overflow).then(|| log.bytes.get(pending.fifo_mark..).map(<[u8]>::to_vec)).flatten()
        };
        let Some(shadow) = self.native_shadow.as_mut() else { return };
        let replay = if pending.crossed_slice {
            shadow.replay_return(&pending, &self.mem, &mut self.cpu, &self.addrs, self.aux_effects, tb_log.as_deref(), live_fifo.as_deref(), fifo)
        } else {
            Ok(())
        };
        if let Err(why) = replay {
            self.why(why);
            self.native_inconclusive += 1;
            self.body_stats(pending.addr)[3] += 1;
            return;
        }
        // The body's guest calls run where the original's callees did: below
        // its frame on the same (copied) stack.
        let frame = original_frame(&shadow.mem, pending.addr, pending.sp);
        shadow.stack_top = frame.map_or(SHADOW_STACK_TOP, |size| pending.sp.wrapping_sub(size));
        // Dead stack below the original's frame: its callees' frames lie
        // below `sp - frame`, so the window reaches that far (a 16 KiB
        // aligned frame such as 0x800CEC10's otherwise hides them).
        let below = 0x4000 + frame.unwrap_or(0);
        if MMIO_READ_DELEGATE.contains(&pending.addr) {
            *shadow.mmio_hw.borrow_mut() = Some(self.hw.clone());
        }
        shadow.begin_attribution(pending.addr);
        let replayed = tb_log.is_some() && !TB_TIMING_EXEMPT.contains(&pending.addr);
        shadow.cpu.tb_replay = tb_log.filter(|_| replayed);
        // A panicking body fails the call (builds that unwind; release aborts).
        let run = if body.supports_entry(&pending.cpu) {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
                run_accounted_body(pending.addr, body, shadow, &pending.cpu)
            }))
        } else {
            Ok(None)
        };
        // Replayed exactly: every logged read was served, none unmatched.
        let tb_exact = shadow
            .cpu
            .tb_replay
            .take()
            .is_some_and(|log| !log.bad && log.next == log.reads.len());
        let r3 = match run {
            Ok(Some(r3)) => r3,
            Ok(None) => {
                self.why(Why::BodyNone);
                self.native_inconclusive += 1;
                self.body_stats(pending.addr)[3] += 1;
                return;
            }
            Err(_) => {
                self.native_failed += 1;
                self.body_stats(pending.addr)[2] += 1;
                // Its later calls would panic too: stop checking it.
                self.body_stats(pending.addr)[0] = u64::from(self.native_budget);
                return;
            }
        };
        shadow.mmio_hw.borrow_mut().take();
        shadow.mmio_snapshot.borrow_mut().take();
        let ignore = [
            (pending.sp.saturating_sub(below), pending.sp.saturating_add(0x1000)),
            (self.cpu.gpr[1].saturating_sub(below), self.cpu.gpr[1].saturating_add(0x1000)),
            (CALL_STACK_TOP.saturating_sub(0x8000), CALL_STACK_TOP.saturating_add(0x1000)),
            (CALL_SCRATCH.saturating_sub(0x1000), CALL_SCRATCH.saturating_add(0x1000)),
            (CURRENT_THREAD, CURRENT_THREAD.saturating_add(0x10)),
            GUEST_LOCALS,
            // Gather-pipe bursts reach the FIFO only at the end of the slice.
            fifo,
        ];
        let diff = if body.exact_ram_cycle_bound().is_some()
            || body.leaf_return_offset().is_some()
            || matches!(body, RegisteredBody::RamLibc(ram_libc::RamLibc::Wmemcpy))
        {
            first_ram_difference(&shadow.mem, &self.mem, &[], None)
        } else {
            first_ram_difference(&shadow.mem, &self.mem, &ignore, Some(pending.sp))
        };
        // The 8 bytes around the first difference, body's then original's.
        let around = diff.map(|a| {
            let at = a & !3;
            let read = |m: &Mem| m.ram(at, 8).map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>());
            (at, read(&shadow.mem), read(&self.mem))
        });
        let f1 = take_native_f1();
        let r4 = take_native_r4();
        let f1_ok = !self.native_float.contains(&pending.addr)
            || f1.map(f64::to_bits) == Some(self.cpu.fpr[1][0].to_bits());
        let r4_ok = !self.native_pair.contains(&pending.addr)
            || r4 == Some(self.cpu.gpr[4]);
        let r3_ok =
            (self.native_void.contains(&pending.addr) || r3 == self.cpu.gpr[3]) && f1_ok && r4_ok;
        let cross_mmio = pending.crossed_slice && shadow.mmio_other.get();
        // The body's gather-pipe bytes must be the original's, byte for byte.
        let body_fifo = std::mem::take(&mut *shadow.fifo.borrow_mut());
        let fifo_unknown = body_fifo.overflow || (live_fifo.is_none() && !body_fifo.bytes.is_empty());
        let fifo_diff = match live_fifo.as_deref() {
            Some(live) if live != body_fifo.bytes => fifo_diff_text(&body_fifo.bytes, live),
            _ => String::from("none"),
        };
        let attribution = attribution(
            &shadow.nested,
            &body_fifo,
            live_fifo.as_deref().filter(|live| *live != body_fifo.bytes).map(|live| first_fifo_diff(&body_fifo.bytes, live)),
        );
        let fifo_bad = !fifo_unknown && live_fifo.as_deref().is_some_and(|live| live != body_fifo.bytes);
        if diff.is_none()
            && r3_ok
            && !fifo_bad
            && (cross_mmio || fifo_unknown || (replayed && !tb_exact))
        {
            let reason = if cross_mmio {
                Why::CrossSliceMmio
            } else if fifo_unknown {
                Why::ReplayMmioFifo
            } else {
                Why::TbInexact
            };
            self.why(reason);
            self.native_inconclusive += 1;
            self.body_stats(pending.addr)[3] += 1;
        } else if diff.is_none() && r3_ok && !fifo_bad {
            self.native_validated += 1;
            self.body_stats(pending.addr)[1] += 1;
        } else {
            self.native_failed += 1;
            self.body_stats(pending.addr)[2] += 1;
            // The first mismatch of each body.
            let orig_f1 = self.cpu.fpr[1][0];
            if self.body_stats(pending.addr)[2] == 1 {
                eprintln!(
                    "native lockstep mismatch at {:#010x}: first_diff={diff:?} fifo_bad={fifo_bad} (body {} bytes, orig {:?}) fifo_diff={fifo_diff}{attribution} r3 body={r3:#010x} orig={:#010x} r4 body={r4:?} orig={:#010x} f1 body={f1:?} orig={orig_f1} (call r3={:#010x} r4={:#010x} sp={:#010x}; bytes at {:?} body={:?} orig={:?})",
                    pending.addr, body_fifo.bytes.len(), live_fifo.as_ref().map(Vec::len), self.cpu.gpr[3], self.cpu.gpr[4], pending.cpu.gpr[3], pending.cpu.gpr[4], pending.sp,
                    around.as_ref().map(|t| format!("{:#010x}", t.0)), around.as_ref().and_then(|t| t.1.clone()), around.as_ref().and_then(|t| t.2.clone()),
                );
            }
        }
    }

    /// Accounted replacement: run the original on the shadow for its exact
    /// CPU and cycles, run the body on the live pre-call state, and commit.
    /// If RAM differs outside the stack/scratch windows, the original's RAM
    /// is restored and the comparison counts as a failure.
    fn accounted(&mut self, pc: u32, body: RegisteredBody) -> bool {
        let return_to = self.cpu.lr & !3;
        if return_to == 0 || return_to == pc {
            return false;
        }
        // Accounted execution resumes at LR without dispatching its arrival hooks.
        let leaf_offset = match body {
            RegisteredBody::RamAffine(operation) => operation.paired_return_offset(),
            RegisteredBody::RamMatrix(operation) => operation.leaf_return_offset(),
            RegisteredBody::RamVector(operation) => operation
                .ordered_return_offset()
                .or_else(|| body.leaf_return_offset()),
            _ => body.leaf_return_offset(),
        };
        let leaf_terminal = leaf_offset.and_then(|offset| pc.checked_add(offset));
        let half_angle = matches!(
            body,
            RegisteredBody::RamVector(ram_vector::RamVector::HalfAngle)
        );
        let adaptive_receive = self.version == Version::E1
            && pc == integer_sync::RECEIVE
            && matches!(
                body,
                RegisteredBody::RamMessageAdaptive(ram_message::RamMessage::Receive)
            );
        let short_receive = adaptive_receive && self.receive_uses_short_prologue();
        let e1_receive = adaptive_receive && !short_receive;
        let checked_code = if short_receive {
            Some(integer_sync::SHORT_RECEIVE_SPANS)
        } else {
            body.checked_call_code()
        };
        let observable_call = checked_code.is_some_and(|code| {
            pc != code[0].0
                || code.iter().any(|&(start, last)| {
                    self.interpreter_observes_body(start, last)
                        || self.gx_trace_sites.binary_search(&start).is_ok()
                        || (start != pc && self.native_body(start).is_some())
                })
        });
        let wide_copy = matches!(body, RegisteredBody::RamLibc(ram_libc::RamLibc::Wmemcpy));
        let wide_tail = if wide_copy {
            ram_libc::wide_copy_tail(&self.mem, pc, MEMCPY.0)
        } else {
            None
        };
        let observable_wide_copy = wide_copy
            && (wide_tail.is_none_or(|tail| self.interpreter_observes_body(pc, tail))
                || self.interpreter_observes_body(MEMCPY.0, MEMCPY_END - 4)
                || self.native_body(MEMCPY.0).is_some()
                || self.gx_trace_sites.binary_search(&MEMCPY.0).is_ok()
                || self.gx_trace_sites.binary_search(&return_to).is_ok()
                || self.memcpy_uses_interpreter());
        let observable_return = (leaf_offset.is_some()
            || checked_code.is_some()
            || wide_copy
            || matches!(
                body,
                RegisteredBody::RamContextInit
                    | RegisteredBody::RamContextSave
                    | RegisteredBody::RamConditionInit
            ))
            && (!self.link_calls.is_empty()
                || self.display.watching()
                || self.addrs.special.binary_search(&return_to).is_ok()
                || self.native_body(return_to).is_some());
        let observable_leaf = leaf_offset.is_some()
            && (leaf_terminal.is_none_or(|terminal| self.interpreter_observes_body(pc, terminal))
                || self.gx_trace_sites.binary_search(&return_to).is_ok());
        let observable_condition_init = matches!(body, RegisteredBody::RamConditionInit)
            && (self.interpreter_observes_body(pc, pc)
                || self.interpreter_observes_body(
                    ram_init::CONDITION_INIT_TARGET,
                    ram_init::CONDITION_INIT_TARGET_BLR,
                )
                || self.native_body(ram_init::CONDITION_INIT_TARGET).is_some()
                || self.gx_trace_sites.binary_search(&ram_init::CONDITION_INIT_TARGET).is_ok()
                || self.gx_trace_sites.binary_search(&return_to).is_ok());
        let observable_flush = match body {
            RegisteredBody::RamGxRegisters(operation) => operation.texture_flush_range()
                .is_some_and(|(start, end)| {
                    self.interpreter_observes_body(start, end)
                        || self.gx_trace_sites.binary_search(&start).is_ok()
                        || self.native_body(start).is_some_and(|body| !matches!(
                            body, RegisteredBody::RamGxRegisters(gx_registers::RegisterState::FlushTextureState)
                        ))
                }),
            _ => false,
        };
        if observable_return
            || observable_leaf
            || observable_call
            || observable_wide_copy
            || observable_condition_init
            || observable_flush
            || (!e1_receive && !body.supports_entry(&self.cpu))
            || !e1_receive
                && matches!(body, RegisteredBody::RamMessage(operation) | RegisteredBody::RamMessageAdaptive(operation)
                if !operation.can_execute(&self.mem, &self.cpu.gpr))
            || matches!(body, RegisteredBody::RamClearPair
                if !ram_init::can_clear_pair(&self.mem, pc, self.cpu.gpr[3]))
            || matches!(body, RegisteredBody::RamHeapSetCurrent
                if heap::current_heap_slot(&self.mem, pc, self.cpu.gpr[13]).is_none())
            || matches!(body, RegisteredBody::RamExpHeapBlockSize
                if heap::exp_heap_block_size(&self.mem, pc, self.cpu.gpr[3]).is_none())
            || matches!(body, RegisteredBody::RamUnitHeapFree
                if heap::unit_heap_free_inputs(&self.mem, pc, &self.cpu.gpr).is_none())
            || matches!(body, RegisteredBody::RamContextClear
                if threads::context_clear_inputs(&self.mem, pc, self.cpu.gpr[3]).is_none())
            || matches!(body, RegisteredBody::RamContextInit
                if threads::context_init_inputs(&self.mem, pc, self.cpu.gpr[3], self.cpu.lr).is_none())
            || matches!(body, RegisteredBody::RamContextSave
                if threads::context_save_inputs(&self.mem, pc, &self.cpu).is_none())
            || matches!(body, RegisteredBody::RamCurrentRecord(record)
                if record.read(&self.mem, pc).is_none())
        {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        }
        let end = self.slices.borrow().end;
        let leaf = match body {
            _ if e1_receive => self
                .accounted_receive(end)
                .map_or(AccountedLeaf::Unsupported, AccountedLeaf::Retired),
            RegisteredBody::RamThreadBasePriority => {
                threads::run_thread_base_priority(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamThreadTerminated => {
                threads::run_thread_terminated(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamContextInstallOwner => {
                threads::run_context_install_owner(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamConditionInit => {
                ram_init::run_condition_init(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamHeapListInit => {
                ram_init::run_heap_list_init(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamReadTimeBase => {
                ram_alarm_cancel::run_raw_time_base(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamAlarmUserData(operation) => {
                operation.run(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamMatrixInverse(operation) => {
                ram_affine::run_inverse(operation, pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamQuaternion => {
                ram_affine::run_quaternion(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamLibc(operation) => {
                operation.run_byte_search(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamVectorScalar(operation) => {
                ram_vector::run_scalar(operation, pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamVector(operation) => {
                operation.run_ordered_leaf(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamAffine(operation) => {
                operation.run_paired_point_leaf(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamMatrix(operation) => {
                operation.run_leaf(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamGxLightInit(operation) => {
                operation.run(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamGxMatrix(operation) => {
                operation.run(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamGxTexObj(operation) => {
                operation.run(pc, &mut self.cpu, &mut self.mem, end)
            }
            RegisteredBody::RamGxRegisters(operation)
                if operation != gx_registers::RegisterState::GetScissor =>
            {
                operation.run(pc, &mut self.cpu, &mut self.mem, end)
            }
            _ => AccountedLeaf::Unsupported,
        };
        match leaf {
            AccountedLeaf::Retired(retired) => {
                self.steps += retired;
                self.native_validated += 1;
                self.body_stats(pc)[1] += 1;
                self.consume_accounted_budget(pc);
                return true;
            }
            AccountedLeaf::Poll => return false,
            AccountedLeaf::Unsupported
                if e1_receive
                    || body.writes_gx_fifo()
                    || matches!(
                        body,
                        RegisteredBody::RamThreadBasePriority
                            | RegisteredBody::RamThreadTerminated
                            | RegisteredBody::RamContextInstallOwner
                            | RegisteredBody::RamConditionInit
                            | RegisteredBody::RamHeapListInit
                            | RegisteredBody::RamReadTimeBase
                            | RegisteredBody::RamAlarmUserData(_)
                            | RegisteredBody::RamMatrixInverse(_)
                            | RegisteredBody::RamGxTexObj(_)
                            | RegisteredBody::RamQuaternion
                    ) =>
            {
                self.native_inconclusive += 1;
                self.body_stats(pc)[3] += 1;
                return false;
            }
            AccountedLeaf::Unsupported => {}
        }
        let pre_cpu = self.cpu.clone();
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        if !shadow.load(&pre_cpu, &self.mem) {
            self.native_shadow = Some(shadow);
            return false;
        }
        let shadow_steps = if let Some(tail) = wide_tail {
            shadow
                .run_function(pc, MEMCPY.0, 2, &[(pc, tail)])
                .and_then(|wrapper| {
                    shadow
                        .run_function(MEMCPY.0, return_to, 1_000_000, &[(MEMCPY.0, MEMCPY_END - 4)])
                        .map(|callee| wrapper + callee)
                })
        } else if let Some(code) = checked_code {
            let max_steps = if half_angle || short_receive { 512 } else { 1_000_000 };
            shadow.run_function(pc, return_to, max_steps, code)
        } else {
            let leaf = leaf_terminal.map(|last| (pc, last));
            shadow.run_function(pc, return_to, 1_000_000, leaf.as_slice())
        };
        let Some(shadow_steps) = shadow_steps else {
            self.native_shadow = Some(shadow);
            return false;
        };
        if (leaf_offset.is_some()
            || wide_copy
            || checked_code.is_some()
            || MMIO_READ_DELEGATE.contains(&pc)
            // Accounted mode runs the body live (its pop/doorbell then
            // happen once, on the live device, as they should) and the
            // original on the shadow, where no snapshot is taken: the
            // shadow original would read the mailbox/IPC windows as 0.
            // Decline exactly as for a delegated body.
            || MMIO_SNAPSHOT.contains(&pc))
            && shadow.mmio_accessed.get()
        {
            self.native_shadow = Some(shadow);
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        }
        if !matches!(body, RegisteredBody::Function(_)) && shadow.cpu.cycles >= self.slices.borrow().end {
            // SDK commands can poll inside a loop or at the terminal branch.
            // Leave either poll on the guest path before modifying live RAM.
            self.native_shadow = Some(shadow);
            return false;
        }
        let shadow_cpu = shadow.cpu.clone();
        let ignore = ignore_ranges(pre_cpu.gpr[1], shadow_cpu.gpr[1]);
        let saved_steps = self.steps;
        let saved_frame = self.native_frame;
        self.in_native = true;
        self.native_frame = (pc, pre_cpu.gpr[1], 0);
        // A panicking body (e.g. 0x801B4890 self-installing CURRENT_THREAD)
        // must not kill an accounted test run: disable it and take the
        // inconclusive path below, as a lockstep panic does.
        let mut panicked = false;
        let r3 = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            run_accounted_body(pc, body, self, &pre_cpu)
        })) {
            Ok(r3) => r3,
            Err(_) => {
                self.body_stats(pc)[0] = u64::MAX;
                panicked = true;
                None
            }
        };
        let f1 = take_native_f1();
        let r4 = take_native_r4();
        self.in_native = false;
        let Some(r3) = r3 else {
            self.native_frame = saved_frame;
            if panicked {
                // The body ran live and may have corrupted RAM before
                // panicking; commit the shadow original's result (as the
                // mismatch path does) instead of re-running the original
                // over the damage.
                copy_all_ram(&shadow.mem, &mut self.mem);
                self.cpu = shadow_cpu;
                self.cpu.pc = return_to;
                self.steps = saved_steps + shadow_steps;
                self.native_inconclusive += 1;
                self.body_stats(pc)[3] += 1;
                self.native_shadow = Some(shadow);
                return true;
            }
            self.native_shadow = Some(shadow);
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let exact_ram = body.exact_ram_cycle_bound().is_some() || leaf_offset.is_some() || wide_copy;
        let diff = if exact_ram {
            first_ram_difference(&self.mem, &shadow.mem, &[], None)
        } else {
            first_ram_difference(&self.mem, &shadow.mem, &ignore, Some(pre_cpu.gpr[1]))
        };
        // A caller-local result can lie inside a stack span that the shadow
        // comparison ignores. Validate the exact destination before copying it.
        let diff = diff.or_else(|| {
            let (dest, len) = match body {
                RegisteredBody::RamVector(ram_vector::RamVector::HalfAngle) => (pre_cpu.gpr[5], 12),
                RegisteredBody::RamLibc(operation) if checked_code.is_some() => {
                    operation.locale_output(&self.mem, &pre_cpu.gpr, r3)
                }
                _ => return None,
            };
            (len != 0 && self.mem.ram(dest, len) != shadow.mem.ram(dest, len)).then_some(dest)
        });
        let f1_ok = !self.native_float.contains(&pc)
            || f1.map(f64::to_bits) == Some(shadow_cpu.fpr[1][0].to_bits());
        let r4_ok = !self.native_pair.contains(&pc) || r4 == Some(shadow_cpu.gpr[4]);
        if diff.is_none() && f1_ok && r4_ok && (self.native_void.contains(&pc) || r3 == shadow_cpu.gpr[3]) {
            if !exact_ram {
                // Take the original's ignored stack and scratch for full-RAM parity.
                copy_ranges(&shadow.mem, &mut self.mem, &ignore);
            }
            self.native_validated += 1;
            self.body_stats(pc)[1] += 1;
            if matches!(body, RegisteredBody::Function(_)) {
                self.native_game_report.0 += 1;
            }
        } else {
            copy_all_ram(&shadow.mem, &mut self.mem);
            self.native_failed += 1;
            self.body_stats(pc)[2] += 1;
            if matches!(body, RegisteredBody::Function(_)) {
                self.native_game_report.1 += 1;
            }
            if self.native_failed <= 3 {
                eprintln!(
                    "native accounted mismatch at {pc:#010x}: first_diff={diff:?} r3 body={r3:#010x} orig={:#010x} f1 body={f1:?} orig={}",
                    shadow_cpu.gpr[3], shadow_cpu.fpr[1][0],
                );
            }
        }
        self.cpu = shadow_cpu;
        self.cpu.pc = return_to;
        self.steps = saved_steps + shadow_steps;
        self.consume_accounted_budget(pc);
        self.native_shadow = Some(shadow);
        true
    }

    fn interpreter_observes_body(&self, pc: u32, terminal: u32) -> bool {
        let body = pc..=terminal;
        self.recomp.is_some()
            || !self.link_calls.is_empty()
            || self.display.watching()
            || self.addrs.special.iter().any(|addr| body.contains(addr))
            || self.gx_trace_sites.iter().any(|addr| *addr != pc && body.contains(addr))
            || self
                .native_bodies
                .get(self.native_bodies.partition_point(|(addr, _)| *addr <= pc))
                .is_some_and(|(addr, _)| *addr <= terminal)
    }

    /// A verified cooperative OSLoadContext transfers to SRR0, so it cannot
    /// complete through the returning-body dispatcher.
    fn try_accounted_context_load(&mut self, pc: u32, end: u64) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(load) = threads::CooperativeContextLoad::check(&self.mem, pc, self.cpu.gpr[3]) else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        if self.interpreter_observes_body(pc, load.rfi_pc) {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        }
        if self.cpu.cycles.saturating_add(load.cycles) >= end {
            return false;
        }

        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let cycles = load.cycles;
        if !shadow.load(&self.cpu, &self.mem)
            || !run_through(&mut shadow.cpu, &mut shadow.mem, load.rfi_pc, cycles)
        {
            self.native_shadow = Some(shadow);
            return false;
        }
        let Some(mut resumed) = load.restore(&self.cpu, &mut shadow.mem) else {
            self.native_shadow = Some(shadow);
            return false;
        };
        let same_cpu = same_cpu_state(&mut resumed, &mut shadow.cpu);
        let ram_diff = first_ram_difference(&self.mem, &shadow.mem, &[], None);
        self.native_shadow = Some(shadow);
        self.consume_accounted_budget(pc);
        if !same_cpu || ram_diff.is_some() {
            self.native_failed += 1;
            self.body_stats(pc)[2] += 1;
            if self.native_failed <= 3 {
                eprintln!("native OSLoadContext mismatch at {pc:#010x}: cpu_equal={same_cpu} first_diff={ram_diff:?}");
            }
            return false;
        }
        self.cpu = resumed;
        self.steps += cycles;
        self.native_validated += 1;
        self.body_stats(pc)[1] += 1;
        true
    }

    /// Direct mode for `PPCMfmsr` / `PPCMtmsr` with FP and EE clear.
    fn try_direct_msr(&mut self, pc: u32) -> bool {
        if !self.direct.msr_helpers.contains(&pc)
            || self.cpu.lr == OS_EXIT_THREAD.0
            || self.cpu.lr & !3 == 0
            || self.cpu.msr & guest_cpu::MSR_FP_FORCE != 0
            || self.cpu.cycles.saturating_add(2) >= self.slices.borrow().end
            || self.interpreter_observes_body(pc, pc + 4)
        {
            return false;
        }
        let code = match pc {
            MSR_GET => 0x7c60_00a6_4e80_0020u64,
            MSR_SET => 0x7c60_0124_4e80_0020u64,
            _ => return false,
        };
        let return_to = self.cpu.lr & !3;
        let (Some(bytes), Some(ret_word)) = (self.mem.ram(pc, 8), self.mem.ram(return_to, 4))
        else {
            return false;
        };
        if bytes.as_ptr_range().contains(&ret_word.as_ptr()) || bytes != code.to_be_bytes() {
            return false;
        }
        if pc == MSR_SET {
            self.cpu.msr = self.cpu.gpr[3];
        } else {
            self.cpu.gpr[3] = self.cpu.msr;
        }
        self.cpu.cycles += 2;
        self.cpu.finish_native_leaf(pc + 4);
        self.steps += 2;
        self.direct.calls += 1;
        true
    }

    /// Direct mode with FP and EE clear. Decline before mutating live state.
    fn try_direct_interrupt_mask(&mut self, pc: u32) -> bool {
        use interrupts::InterruptMask;
        let operation = match pc {
            0x801B_1140 => InterruptMask::Disable,
            0x801B_1160 => InterruptMask::Enable,
            0x801B_1180 => InterruptMask::Restore,
            _ => return false,
        };
        if self.cpu.lr == OS_EXIT_THREAD.0 || self.cpu.msr & guest_cpu::MSR_FP_FORCE != 0 {
            return false;
        }
        let Some(plan) = operation.check(&self.mem, pc, &self.cpu) else {
            return false;
        };
        // A pending IRQ is taken at a branch ending a slice, not at mtmsr.
        // Leave both Restore's internal polls and a due BLR to the run loop.
        if self.cpu.cycles.saturating_add(plan.cycles) >= self.slices.borrow().end
            || self.interpreter_observes_body(pc, plan.blr)
        {
            return false;
        }
        plan.apply_direct(&mut self.cpu);
        self.direct.calls += 1;
        true
    }

    /// Preserves the poll at the leaf's BLR and defers an earlier branch poll
    /// to PowerPC before changing MSR.
    fn try_accounted_interrupt_mask(
        &mut self,
        pc: u32,
        end: u64,
        operation: interrupts::InterruptMask,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(plan) = operation.check(&self.mem, pc, &self.cpu) else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        if self.interpreter_observes_body(pc, plan.blr) {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        }
        if plan.inner_poll.is_some_and(|cycles| self.cpu.cycles.saturating_add(cycles) >= end) {
            return false;
        }

        let Some(mut candidate) = plan.apply(&self.cpu, &mut self.mem) else {
            return false;
        };
        // The verified leaf only reads executable RAM. Replay on a CPU copy
        // without copying RAM or advancing the System's hardware.
        let mut original = self.cpu.clone();
        self.consume_accounted_budget(pc);
        if !run_through(&mut original, &mut self.mem, plan.blr, plan.cycles)
            || !same_cpu_state(&mut candidate, &mut original)
        {
            self.native_failed += 1;
            self.body_stats(pc)[2] += 1;
            if self.native_failed <= 3 {
                eprintln!("native interrupt mask mismatch at {pc:#010x}: {operation:?}");
            }
            return false;
        }
        self.cpu = candidate;
        self.steps += plan.cycles;
        self.native_validated += 1;
        self.body_stats(pc)[1] += 1;
        true
    }

    /// Commits a proved alarm mutation and the original caller-frame stores.
    /// Both the check and the original execution finish before any live write.
    fn try_accounted_alarm(
        &mut self,
        pc: u32,
        end: u64,
        operation: ram_alarm_cancel::AlarmOperation,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(alarm) = ram_alarm_cancel::AlarmMutation::check(operation, &self.mem, pc, &self.cpu)
            .filter(|alarm| !self.interpreter_observes_body(pc, alarm.terminal_bound()))
        else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let checked = if shadow.load(&self.cpu, &self.mem) {
            alarm.verify(&mut shadow.cpu, &mut shadow.mem, end, |entry, terminal| {
                self.interpreter_observes_body(entry, terminal)
                    || self.native_body(entry).is_some()
                    || self.gx_trace_sites.binary_search(&entry).is_ok()
            })
        } else {
            None
        };
        let Some(stores) = checked else {
            self.native_shadow = Some(shadow);
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let next = shadow.cpu.clone();
        self.native_shadow = Some(shadow);
        for (address, value) in stores {
            self.mem
                .write_u32(address, value)
                .expect("verified alarm store");
        }
        self.steps += next.cycles - self.cpu.cycles;
        self.cpu = next;
        self.consume_accounted_budget(pc);
        self.native_validated += 1;
        self.body_stats(pc)[1] += 1;
        true
    }

    /// Commits the verified thread path at BL to the scheduler or BLR to its caller.
    fn try_accounted_thread(
        &mut self,
        pc: u32,
        end: u64,
        operation: ram_thread_wake::ThreadOperation,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(thread) = ram_thread_wake::ThreadMutation::check(operation, &self.mem, pc, &self.cpu)
            .filter(|thread| !self.interpreter_observes_body(pc, thread.terminal_bound()))
        else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let checked = if shadow.load(&self.cpu, &self.mem) {
            thread.verify(&mut shadow.cpu, &mut shadow.mem, end, |entry, terminal| {
                self.interpreter_observes_body(entry, terminal)
                    || self.gx_trace_sites.binary_search(&entry).is_ok()
                    || match self.native_body(entry) {
                        None => false,
                        Some(RegisteredBody::InterruptMask(interrupts::InterruptMask::Disable)) => {
                            !self.receive_disable_hook(operation, entry, terminal)
                        }
                        Some(_) => true,
                    }
            })
        } else {
            None
        };
        let Some(stores) = checked else {
            self.native_shadow = Some(shadow);
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let next = shadow.cpu.clone();
        self.native_shadow = Some(shadow);
        for store in stores {
            store.apply(&mut self.mem);
        }
        self.steps += next.cycles - self.cpu.cycles;
        self.cpu = next;
        self.consume_accounted_budget(pc);
        self.native_validated += 1;
        self.body_stats(pc)[1] += 1;
        true
    }

    /// Commits a verified heap return or preserves the original helper handoff.
    fn try_accounted_heap_call(
        &mut self,
        pc: u32,
        end: u64,
        operation: heap::HeapOperation,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(call) = heap::HeapCall::check(operation, &self.mem, pc, &self.cpu)
            .filter(|call| !self.interpreter_observes_body(pc, call.terminal_bound()))
        else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let checked = if shadow.load(&self.cpu, &self.mem) {
            call.verify(&mut shadow.cpu, &mut shadow.mem, end, |entry, terminal| {
                self.interpreter_observes_body(entry, terminal)
                    || self.native_body(entry).is_some()
                    || self.gx_trace_sites.binary_search(&entry).is_ok()
            })
        } else {
            None
        };
        let Some(stores) = checked else {
            self.native_shadow = Some(shadow);
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let next = shadow.cpu.clone();
        self.native_shadow = Some(shadow);
        self.commit_accounted_heap_stores(pc, next, stores)
    }

    fn try_accounted_heap_list(
        &mut self,
        pc: u32,
        end: u64,
        operation: heap::HeapListOperation,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(call) = heap::HeapListCall::check(operation, &self.mem, pc, &self.cpu)
            .filter(|call| !self.interpreter_observes_body(pc, call.terminal))
        else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let checked = if shadow.load(&self.cpu, &self.mem) {
            call.verify(&mut shadow.cpu, &mut shadow.mem, end)
                .map(|stores| (shadow.cpu.clone(), stores))
        } else {
            None
        };
        self.native_shadow = Some(shadow);
        let Some((next, stores)) = checked else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(pc, next, stores)
    }

    fn try_accounted_frame_init_prefix(&mut self, pc: u32, end: u64) -> bool {
        if !self.native_accounted || self.accounted_budget(pc) == 0 || self.in_native {
            return false;
        }
        let Some(prefix) = heap::FrameInitPrefix::check(&self.mem, pc, &self.cpu)
            .filter(|prefix| !self.interpreter_observes_body(pc, prefix.terminal))
        else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let checked = if shadow.load(&self.cpu, &self.mem) {
            prefix
                .verify(&mut shadow.cpu, &mut shadow.mem, end, |entry, terminal| {
                    self.interpreter_observes_body(entry, terminal)
                        || self.native_body(entry).is_some()
                        || self.gx_trace_sites.binary_search(&entry).is_ok()
                })
                .map(|stores| (shadow.cpu.clone(), stores))
        } else {
            None
        };
        self.native_shadow = Some(shadow);
        let Some((next, stores)) = checked else {
            self.native_inconclusive += 1;
            self.body_stats(pc)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(pc, next, stores)
    }

    fn try_accounted_unit_create_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::UnitCreateTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal))
            .and_then(|tail| {
                let stores = tail.plan(&self.cpu, &self.mem)?;
                Some((tail, stores))
            });
        let Some((tail, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && tail
                .verify(&mut shadow.cpu, &mut shadow.mem, end, &stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_exp_carve_detach(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::ExpCarveDetach::discover(&self.mem, entry)
            .filter(|join| {
                join.resume == pc && !self.interpreter_observes_body(pc, join.terminal_bound)
            })
            .and_then(|join| {
                let stores = join.plan(&self.cpu, &self.mem)?;
                Some((join, stores))
            });
        let Some((join, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && join
                .verify(&mut shadow.cpu, &mut shadow.mem, end, stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_exp_create_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::ExpCreateTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal))
            .and_then(|tail| {
                let stores = tail.plan(&self.cpu, &self.mem, end)?;
                Some((tail, stores))
            });
        let Some((tail, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && tail
                .verify(&mut shadow.cpu, &mut shadow.mem, stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_exp_free_locked(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::LockedExpFree::discover(&self.mem, entry)
            .filter(|join| join.resume == pc && !self.interpreter_observes_body(pc, join.terminal))
            .and_then(|join| {
                let stores = join.plan(&self.cpu, &self.mem)?;
                Some((join, stores))
            });
        let Some((join, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && join
                .verify(&mut shadow.cpu, &mut shadow.mem, end, stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_exp_resize_locked_shrink(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::LockedExpShrink::discover(&self.mem, entry)
            .filter(|join| join.resume == pc && !self.interpreter_observes_body(pc, join.terminal))
            .and_then(|join| {
                let stores = join.plan(&self.cpu, &self.mem)?;
                Some((join, stores))
            });
        let Some((join, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && join
                .verify(&mut shadow.cpu, &mut shadow.mem, end, stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_frame_create_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::FrameCreateTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal))
            .and_then(|tail| {
                let stores = tail.plan(&self.cpu, &self.mem, end)?;
                Some((tail, stores))
            });
        let Some((tail, stores)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && tail
                .verify(&mut shadow.cpu, &mut shadow.mem, stores)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, stores)
    }

    fn try_accounted_frame_finalize_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let prepared = heap::FrameFinalizeTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal))
            .and_then(|tail| {
                let store = tail.plan(&self.cpu, &self.mem, end)?;
                Some((tail, store))
            });
        let Some((tail, store)) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let mut shadow = self.native_shadow.take().unwrap_or_else(ShadowRuntime::new);
        let next = (shadow.load(&self.cpu, &self.mem)
            && tail
                .verify(&mut shadow.cpu, &mut shadow.mem, store)
                .is_some())
        .then(|| shadow.cpu.clone());
        self.native_shadow = Some(shadow);
        let Some(next) = next else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.commit_accounted_heap_stores(entry, next, [store])
    }

    fn commit_accounted_heap_stores(
        &mut self,
        entry: u32,
        next: Cpu,
        stores: impl IntoIterator<Item = ram_thread_wake::Store>,
    ) -> bool {
        for store in stores {
            store.apply(&mut self.mem);
        }
        self.steps += next.cycles - self.cpu.cycles;
        self.cpu = next;
        self.consume_accounted_budget(entry);
        self.native_validated += 1;
        self.body_stats(entry)[1] += 1;
        true
    }

    /// Installs native matrix words after the last guest helper has returned.
    fn try_accounted_matrix_tail(
        &mut self,
        pc: u32,
        end: u64,
        entry: u32,
        kind: matrix_tail::MatrixKind,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let matrix = matrix_tail::MatrixTail::discover(&self.mem, entry, kind)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal))
            .and_then(|tail| tail.prepare(&self.cpu, &mut self.mem, end))
            .filter(|matrix| {
                let target = matrix.cpu.pc;
                target != 0
                    && self.addrs.special.binary_search(&target).is_err()
                    && self.native_body(target).is_none()
                    && self.gx_trace_sites.binary_search(&target).is_err()
            });
        let Some(matrix) = matrix else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        let Some(output) = self.mem.ram_mut(matrix.destination, kind.matrix_bytes()) else {
            return false;
        };
        for (bytes, word) in output.as_chunks_mut::<4>().0.iter_mut().zip(matrix.words) {
            *bytes = word.to_be_bytes();
        }
        self.steps += matrix.cpu.cycles - self.cpu.cycles;
        self.cpu = matrix.cpu;
        self.consume_accounted_budget(entry);
        self.native_validated += 1;
        self.body_stats(entry)[1] += 1;
        true
    }

    fn try_accounted_gx_tlut_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let tail = gx_tlut_tail::TlutTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal));
        if tail
            .as_ref()
            .is_some_and(|tail| end.saturating_sub(self.cpu.cycles) <= tail.steps())
        {
            return false;
        }
        let prepared = tail
            .and_then(|tail| tail.prepare(&self.cpu, &mut self.mem))
            .filter(|prepared| {
                let target = prepared.cpu.pc;
                target != 0
                    && self.addrs.special.binary_search(&target).is_err()
                    && self.native_body(target).is_none()
                    && self.gx_trace_sites.binary_search(&target).is_err()
            });
        let Some(prepared) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.steps += prepared.cpu.cycles - self.cpu.cycles;
        self.cpu = prepared.publish(&mut self.mem);
        self.consume_accounted_budget(entry);
        self.native_validated += 1;
        self.body_stats(entry)[1] += 1;
        true
    }

    fn try_accounted_gx_preloaded_tail(&mut self, pc: u32, end: u64, entry: u32) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let tail = gx_preloaded_tail::PreloadedTail::discover(&self.mem, entry)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal));
        if tail
            .as_ref()
            .is_some_and(|tail| end.saturating_sub(self.cpu.cycles) <= tail.steps())
        {
            return false;
        }
        let prepared = tail
            .and_then(|tail| tail.prepare(&self.cpu, &mut self.mem))
            .filter(|prepared| {
                let target = prepared.cpu.pc;
                target != 0
                    && self.addrs.special.binary_search(&target).is_err()
                    && self.native_body(target).is_none()
                    && self.gx_trace_sites.binary_search(&target).is_err()
            });
        let Some(prepared) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.steps += prepared.cpu.cycles - self.cpu.cycles;
        self.cpu = prepared.publish(&mut self.mem);
        self.consume_accounted_budget(entry);
        self.native_validated += 1;
        self.body_stats(entry)[1] += 1;
        true
    }

    fn try_accounted_gx_tex_init_tail(
        &mut self,
        pc: u32,
        end: u64,
        entry: u32,
        constructor: gx_texobj_init::Constructor,
    ) -> bool {
        if !self.native_accounted || self.accounted_budget(entry) == 0 || self.in_native {
            return false;
        }
        let tail = gx_texobj_init::InitTail::discover(&self.mem, entry, constructor)
            .filter(|tail| tail.resume == pc && !self.interpreter_observes_body(pc, tail.terminal));
        if tail
            .as_ref()
            .is_some_and(|tail| end.saturating_sub(self.cpu.cycles) <= tail.steps())
        {
            return false;
        }
        let prepared = tail
            .and_then(|tail| tail.prepare(&self.cpu, &mut self.mem))
            .filter(|prepared| {
                let target = prepared.cpu.pc;
                target != 0
                    && self.addrs.special.binary_search(&target).is_err()
                    && self.native_body(target).is_none()
                    && self.gx_trace_sites.binary_search(&target).is_err()
            });
        let Some(prepared) = prepared else {
            self.native_inconclusive += 1;
            self.body_stats(entry)[3] += 1;
            return false;
        };
        self.steps += prepared.cpu.cycles - self.cpu.cycles;
        self.cpu = prepared.publish(&mut self.mem);
        self.consume_accounted_budget(entry);
        self.native_validated += 1;
        self.body_stats(entry)[1] += 1;
        true
    }

    /// Direct-mode single-shot E1 `__ptmf_scall` (`0x802DCBFC`) resolver.
    /// Validates the 10-word thunk text, resolves direct or virtual member
    /// descriptors with exact volatile register & cycle parity, and sets
    /// `cpu.pc` to the resolved target so `before()` can immediately dispatch
    /// into a registered Rust body.
    fn try_direct_ptmf(&mut self, ignore_slice_end: bool) -> Option<u32> {
        if self.native_lockstep
            || self.native_accounted
            || !self.direct.integer_leaves
            || self.version != Version::E1
            || self.linked.is_empty()
            || self.interpreter_observes_body(PTMF_SCALL, PTMF_SCALL + 36)
        {
            return None;
        }
        let code_bytes = self.mem.ram(PTMF_SCALL, 4 * PTMF_SCALL_CODE.len())?;
        if !code_bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .eq(PTMF_SCALL_CODE.iter().copied())
        {
            return None;
        }
        let desc = self.mem.ram(self.cpu.gpr[12], 12)?;
        let [delta_b, index_b, target_b] = desc.as_chunks::<4>().0 else {
            return None;
        };
        let this_delta = i32::from_be_bytes(*delta_b);
        let vtable_index = i32::from_be_bytes(*index_b);
        let raw_target = u32::from_be_bytes(*target_b);
        let new_r3 = self.cpu.gpr[3].wrapping_add_signed(this_delta);
        let (cr0_cond, resolved, cycles) = if vtable_index < 0 {
            (8u32, raw_target, 8u64)
        } else {
            let cond = if vtable_index == 0 { 2u32 } else { 4u32 };
            let table_bytes = self.mem.ram(new_r3.wrapping_add(raw_target), 4)?;
            let table = u32::from_be_bytes(table_bytes.try_into().ok()?);
            let fn_bytes = self.mem.ram(table.wrapping_add(vtable_index as u32), 4)?;
            let resolved = u32::from_be_bytes(fn_bytes.try_into().ok()?);
            (cond, resolved, 10u64)
        };
        if !ignore_slice_end && self.cpu.cycles.saturating_add(cycles) >= self.slices.borrow().end {
            return None;
        }
        self.cpu.gpr[0] = this_delta as u32;
        self.cpu.gpr[11] = vtable_index as u32;
        self.cpu.gpr[12] = resolved;
        self.cpu.gpr[3] = new_r3;
        self.cpu.cr = (self.cpu.cr & 0x0fff_ffff) | ((cr0_cond | (self.cpu.xer >> 31)) << 28);
        self.cpu.ctr = resolved;
        self.cpu.cycles += cycles;
        self.steps += cycles;
        let saved_lr = self.cpu.lr;
        self.cpu.lr = resolved;
        self.cpu.finish_native_leaf(PTMF_SCALL + 36);
        self.cpu.lr = saved_lr;
        let next = self.cpu.pc;
        self.direct.calls += 1;
        Some(next)
    }

    /// Bookkeeping before the instruction at `pc`: `OSLink` calls and
    /// returns. Returns true when the scheduler is idle with interrupts on;
    /// the clock then jumps to the next video line and the slice should end.
    fn before(&mut self, pc: u32) -> bool {
        if pc == PTMF_SCALL {
            if let Some(target) = self.try_direct_ptmf(true) {
                let _ = self.run_native(target);
            }
            return false;
        }
        if self.run_native(pc) {
            return false;
        }
        // A registered strcmp body is validated in lockstep against this
        // same native shortcut running live (the shadow runs the body), so
        // in lockstep the shortcut must still fire live: letting the PPC
        // strcmp run instead would change volatile registers and cycles
        // versus the baseline replay that defines the gate. In accounted
        // mode the exact-steps contract needs the PPC body (lane CO fix).
        // In direct mode, execute the exact-cycle/register E1 native strcmp
        // so both top-level and nested callers skip the interpreter loop
        // while preserving patched guest code and exact RAM/audio parity.
        if pc == self.addrs.strcmp && !self.native_lockstep && self.native_body(pc).is_some() {
            if !self.native_accounted {
                self.try_direct_strcmp(true);
            }
            return false;
        }
        let a = &self.addrs;
        if replace(&mut self.cpu, &mut self.mem, a, pc, self.aux_effects) {
            // `replace` already jumped to `lr`, so the interpreter never calls
            // `before(return_to)`: a check opened by `run_native(pc)` above
            // would leak into the caller. strcmp/sqrt are bit-exact shortcuts
            // and validate here; anything else (host-f32 reverb, return-at-once
            // loops) closes inconclusive.
            if self.native_pending.as_ref().is_some_and(|p| p.addr == pc) {
                if pc == a.strcmp || pc == a.sqrt {
                    self.finish_with_parent();
                } else {
                    self.discard_lockstep(Why::HleReplace);
                }
            }
            return false;
        }
        if pc == a.strcmp {
            return false;
        }
        if self.display.watching() {
            self.display_return(pc);
        }
        if self.addrs.display_hooks.contains(&pc) && self.display_hook(pc) {
            return false;
        }
        // The run loops execute the instruction at `pc` right after this
        // (no interrupt in between), so a call the hook lets run is drawn
        // before the hook can see it again.
        if pc == self.addrs.draw_and_capture && self.light_textures.skip(&self.cpu, &mut self.mem) {
            self.cpu.pc = self.cpu.lr;
            return false;
        }
        if pc == self.addrs.idle_loop && self.cpu.msr & MSR_EE != 0 && self.mem.read_u32(self.addrs.run_queue_bits) == Ok(0) {
            let skip = hw::CYCLES_PER_LINE - self.cpu.cycles % hw::CYCLES_PER_LINE;
            self.cpu.cycles += skip;
            self.idle_cycles += skip;
            return true;
        }
        if pc == self.addrs.os_link || pc == self.addrs.os_link_fixed {
            self.link_calls.push((self.cpu.gpr[3], self.cpu.lr));
        } else if self.link_calls.last().is_some_and(|c| c.1 == pc) {
            let (header, _) = self.link_calls.pop().unwrap();
            self.record_link(header);
        }
        false
    }


    /// Advances the hardware to the CPU clock and delivers a pending
    /// external or decrementer interrupt.
    fn end_slice(&mut self) {
        if let Some(pending) = self.native_pending.as_mut() {
            // A hardware poll can write RAM without taking an interrupt, for
            // example when it publishes a queued GX FIFO burst. Check an
            // already-returned call before those writes reach live RAM.
            pending.switched |= self.mem.read_u32(CURRENT_THREAD).unwrap_or(0) != pending.thread;
            if self.cpu.pc == pending.return_to && self.cpu.gpr[1] == pending.sp {
                self.finish_lockstep();
            } else {
                self.discard_lockstep(Why::SliceEndDrop);
            }
        }
        self.slices.borrow_mut().end_slice(&mut self.cpu, &mut self.mem);
    }

    fn discard_lockstep(&mut self, why: Why) {
        self.cpu.tb_record = None;
        if let Some(pending) = self.native_pending.take() {
            self.decline_pending(pending, why);
        }
    }

    fn why(&mut self, why: Why) {
        if let Some(counts) = self.lockstep_why.as_deref_mut() {
            counts[why as usize] += 1;
        }
    }

    fn decline_pending(&mut self, pending: PendingNative, why: Why) {
        self.native_inconclusive += 1;
        self.why(why);
        self.body_stats(pending.addr)[3] += 1;
        if let Some(parent) = pending.parent {
            self.decline_pending(parent.pending, why);
        }
    }

    pub fn interrupts(&self) -> u64 {
        self.slices.borrow().interrupts
    }

    pub fn decrementers(&self) -> u64 {
        self.slices.borrow().decrementers
    }

    /// Open a FIFO trace and make watched interpreter addresses block
    /// boundaries so each reached site can be correlated with the trace.
    pub fn start_gx_trace(&mut self, path: &Path, sites: Vec<u32>) -> Result<(), String> {
        self.start_gx_trace_with_ram(path, sites, Vec::new())
    }

    /// Also capture selected guest RAM ranges at the watched instructions.
    pub fn start_gx_trace_with_ram(
        &mut self,
        path: &Path,
        mut sites: Vec<u32>,
        ram_watches: Vec<GxRamWatch>,
    ) -> Result<(), String> {
        if self.recomp.is_some() {
            return Err("GX PC tracing requires the interpreter".into());
        }
        if sites.is_empty()
            || sites
                .iter()
                .any(|&site| site & 3 != 0 || self.mem.ram(site, 4).is_none())
        {
            return Err("GX trace sites must be aligned guest RAM addresses".into());
        }
        sites.sort_unstable();
        sites.dedup();
        if ram_watches
            .iter()
            .any(|watch| sites.binary_search(&watch.pc()).is_err())
        {
            return Err("GX trace RAM capture requires a watched PC".into());
        }
        let trace = hw::GxTrace::create_with_ram(path, ram_watches)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        self.blocks.add_stops(&sites);
        self.gx_trace_sites = sites;
        self.hw.borrow_mut().set_gx_trace(trace);
        Ok(())
    }

    fn trace_gx_pc(&self, pc: u32) {
        if self.gx_trace_sites.binary_search(&pc).is_ok() {
            let mut hw = self.hw.borrow_mut();
            hw.trace_gx_pc(
                self.cpu.cycles,
                self.steps,
                pc,
                self.cpu.lr,
                &self.cpu.gpr[3..=10],
            );
            hw.trace_gx_pc_ram(pc, &self.cpu.gpr, &self.mem);
        }
    }

    /// Registers recompiled code; it ends slices itself through
    /// [`Slices::end_slice`], and calls the function-replacing hooks itself
    /// ([`replace`]; set `aux_effects` first).
    pub fn set_recomp(&mut self, mut rt: guest_cpu::recomp::Rt) {
        if self.memcpy_uses_interpreter() || !self.gx_trace_sites.is_empty() {
            return;
        }
        let (slices, leave) = (self.slices.clone(), self.slices.clone());
        rt.set_slice_end(
            Box::new(move |c, m| {
                let mut s = slices.borrow_mut();
                s.advance(c, m).then_some(s.end)
            }),
            Box::new(move |c| leave.borrow_mut().take(c)),
        );
        let (aux_effects, addrs) = (self.aux_effects, self.addrs.clone());
        rt.set_hook(Box::new(move |c, m, pc| replace(c, m, &addrs, pc, aux_effects)));
        self.recomp = Some(rt);
    }

    /// Runs up to `n` instructions, calling `after(cpu, mem, pc)` after each
    /// one (`pc` is the instruction just executed); it returns false to stop
    /// early. Then advances the hardware and delivers a pending interrupt.
    /// Returns false if the callback stops the slice or the guest shuts down.
    pub fn run_slice(
        &mut self,
        n: u64,
        after: impl FnMut(&mut Cpu, &mut Mem, u32) -> bool,
    ) -> Result<bool, Stop> {
        self.run_slice_inner(n, None, after)
    }

    fn run_slice_inner(
        &mut self,
        n: u64,
        return_to: Option<u32>,
        mut after: impl FnMut(&mut Cpu, &mut Mem, u32) -> bool,
    ) -> Result<bool, Stop> {
        if self.shutdown_requested() {
            return Ok(false);
        }
        let watch_stream_lifetime = self.e1_ring_copy.as_ref().is_some_and(nw4r_stream::E1RingCopy::active);
        let mut keep_going = true;
        for _ in 0..n {
            let pc = self.cpu.pc;
            self.trace_gx_pc(pc);
            if watch_stream_lifetime {
                self.observe_e1_ring_lifetime(pc);
            }
            if self.before(pc) {
                break;
            }
            if self.cpu.pc != pc {
                // A native body or OS hook can already have returned.
                // The host call's return address holds argument data.
                if return_to == Some(self.cpu.pc) {
                    keep_going = false;
                    break;
                }
                self.trace_gx_pc(self.cpu.pc);
                if watch_stream_lifetime {
                    self.observe_e1_ring_lifetime(self.cpu.pc);
                }
            }
            self.cpu.step(&mut self.mem)?;
            self.steps += 1;
            if return_to == Some(self.cpu.pc) || !after(&mut self.cpu, &mut self.mem, pc) {
                keep_going = false;
                break;
            }
        }
        self.end_slice();
        Ok(keep_going && !self.shutdown_requested())
    }

    /// The guest's shutdown or idle request has reached its final IPC reply.
    pub fn shutdown_requested(&self) -> bool {
        self.hw.borrow().ios.shutdown_requested()
    }

    /// Runs the guest until a VI retrace (the end of a field) or until
    /// `cpu.cycles` reaches `limit`, in slices ([`SLICE`]), through the
    /// decoded-block cache and recompiled code if registered.
    pub fn run_field(&mut self, limit: u64) -> Result<(), Stop> {
        if self.shutdown_requested() {
            return Ok(());
        }
        if self.memcpy_validator.is_some() {
            self.run_field_inner::<true, false>(limit)
        } else if self.native_memcpy.is_some()
            || self
                .e1_ring_copy
                .as_ref()
                .is_some_and(nw4r_stream::E1RingCopy::active)
        {
            self.run_field_inner::<false, true>(limit)
        } else {
            self.run_field_inner::<false, false>(limit)
        }
    }

    /// Whether the configured memcpy experiment uses the interpreter dispatcher.
    pub fn memcpy_uses_interpreter(&self) -> bool {
        self.memcpy_validator.is_some()
            || self.native_memcpy.is_some()
            || self
                .e1_ring_copy
                .as_ref()
                .is_some_and(nw4r_stream::E1RingCopy::active)
    }

    /// Counts only calls and bytes written by the native hook to live RAM.
    pub fn native_memcpy_commits(&self) -> Option<(u64, u64)> {
        self.native_memcpy
            .as_ref()
            .map(native_memcpy::NativeCopy::commits)
    }

    fn run_field_inner<const VALIDATE_MEMCPY: bool, const NATIVE_MEMCPY: bool>(
        &mut self,
        limit: u64,
    ) -> Result<(), Stop> {
        {
            let mut s = self.slices.borrow_mut();
            s.until_retraces = self.hw.borrow().retraces;
            s.limit = limit;
            s.stop = false;
            s.end = self.cpu.cycles + SLICE;
        }
        // Whether the last instruction run was a branch: slices end only
        // there. Recompiled code checks after its own branches.
        let mut after_branch = false;
        // With recompiled code, the few instructions between an interrupt's
        // return and the next block start are stepped: decoding interpreter
        // blocks at such odd addresses costs more than running them.
        let mut probe = PROBE;
        // `Slices::end` and `stop` change only when a slice ends (here or in
        // recompiled code), so they are read back only then.
        let mut end = self.cpu.cycles + SLICE;
        loop {
            if VALIDATE_MEMCPY {
                if let Some(result) = self.memcpy_validator.as_mut().unwrap().finish(&self.cpu, &self.mem) {
                    result.report();
                }
            }
            if after_branch && self.cpu.cycles >= end {
                after_branch = false;
                if self.finish_slice(&mut end) {
                    return Ok(());
                }
                continue;
            }
            let pc = self.cpu.pc;
            self.trace_gx_pc(pc);
            if NATIVE_MEMCPY {
                self.observe_e1_ring_read(pc);
            }
            let native_body = self.native_body(pc);
            let retired_branch = match native_body {
                // RFI ends its decoded block but is not a hardware poll.
                Some(RegisteredBody::RamContextLoad) if self.try_accounted_context_load(pc, end) => {
                    Some(false)
                }
                Some(RegisteredBody::InterruptMask(operation))
                    if self.try_accounted_interrupt_mask(pc, end, operation) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamAlarm(operation))
                    if self.try_accounted_alarm(pc, end, operation) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamThread(operation))
                    if self.try_accounted_thread(pc, end, operation) =>
                {
                    Some(true)
                }
                Some(body @ RegisteredBody::RamMessageAdaptive(_)) if self.native_accounted => self
                    .message_thread_operation(body)
                    .filter(|&operation| self.try_accounted_thread(pc, end, operation))
                    .map(|_| true),
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::FrameInitPrefix)) => {
                    self.try_accounted_frame_init_prefix(pc, end).then_some(true)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::FrameCreateTail(entry))) => {
                    self.try_accounted_frame_create_tail(pc, end, entry).then_some(false)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::ExpCreateTail(entry))) => {
                    self.try_accounted_exp_create_tail(pc, end, entry).then_some(false)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::ExpCarveDetach(entry))) => {
                    self.try_accounted_exp_carve_detach(pc, end, entry).then_some(false)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::UnitCreateTail(entry))) => {
                    self.try_accounted_unit_create_tail(pc, end, entry).then_some(false)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::ExpFreeLocked(entry))) => {
                    self.try_accounted_exp_free_locked(pc, end, entry).then_some(true)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::ExpResizeLockedShrink(entry))) => {
                    self.try_accounted_exp_resize_locked_shrink(pc, end, entry).then_some(true)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::FrameFinalizeTail(entry))) => {
                    self.try_accounted_frame_finalize_tail(pc, end, entry).then_some(false)
                }
                Some(RegisteredBody::RamHeapCall(heap::HeapOperation::List(operation))) => {
                    self.try_accounted_heap_list(pc, end, operation).then_some(true)
                }
                Some(RegisteredBody::RamHeapCall(operation))
                    if self.try_accounted_heap_call(pc, end, operation) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamMatrixTail(entry, kind))
                    if self.try_accounted_matrix_tail(pc, end, entry, kind) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamGxTlutTail(entry))
                    if self.try_accounted_gx_tlut_tail(pc, end, entry) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamGxPreloadedTail(entry))
                    if self.try_accounted_gx_preloaded_tail(pc, end, entry) =>
                {
                    Some(true)
                }
                Some(RegisteredBody::RamGxTexInitTail(entry, constructor))
                    if self.try_accounted_gx_tex_init_tail(pc, end, entry, constructor) =>
                {
                    Some(true)
                }
                _ => None,
            };
            if let Some(branch) = retired_branch {
                after_branch = branch;
                continue;
            }
            if NATIVE_MEMCPY && pc == MEMCPY.0 {
                if let Some(retired) = self.try_e1_ring_copy(end) {
                    self.steps += retired;
                    after_branch = true;
                    continue;
                }
            }
            if NATIVE_MEMCPY
                && pc == self.addrs.memcpy
                && self.link_calls.is_empty()
                && !self.display.watching()
                && native_body.is_none()
            {
                let native = self.native_memcpy.as_mut().unwrap();
                if let Some(retired) = native.try_copy(&mut self.cpu, &mut self.mem, end, &self.addrs.special) {
                    self.steps += retired;
                    after_branch = true;
                    continue;
                }
            }
            if VALIDATE_MEMCPY && pc == MEMCPY.0 && native_body.is_none() {
                self.memcpy_validator.as_mut().unwrap().begin(&self.cpu, &self.mem);
            }
            if (!self.link_calls.is_empty()
                || self.display.watching()
                || self.addrs.may_be_special(pc)
                || native_body.is_some()
                || self.native_pending.is_some()
                || (pc == PTMF_SCALL && self.direct.integer_leaves))
                && self.before(pc)
            {
                // Idle: the clock jumped; end the slice here.
                if self.finish_slice(&mut end) {
                    return Ok(());
                }
                continue;
            }
            // Recompiled code from here if there is any (not while `OSLink`
            // runs: its return is watched at every block). It returns with
            // nothing run if its code changed or the FPU is off.
            if let Some(rt) = self.recomp.as_mut().filter(|_| self.link_calls.is_empty()) {
                if let Some(f) = rt.lookup(pc) {
                    self.recomp_entries += 1;
                    let before = self.cpu.cycles;
                    rt.end = end;
                    rt.depth = 0;
                    if let Err(e) = f(&mut self.cpu, &mut self.mem, rt) {
                        // At the failing instruction, as the interpreter leaves it.
                        self.cpu.pc = e.pc();
                        return Err(e);
                    }
                    let ran = self.cpu.cycles - before;
                    if ran != 0 {
                        self.steps += ran;
                        self.recomp_steps += ran;
                        after_branch = false;
                        probe = PROBE;
                        // It may have ended slices itself.
                        let s = self.slices.borrow();
                        if s.stop {
                            return Ok(());
                        }
                        end = s.end;
                        continue;
                    }
                    after_branch = self.step_one()?;
                    continue;
                }
                if probe > 0 {
                    probe -= 1;
                    after_branch = self.step_one()?;
                    continue;
                }
            }
            if self.cpu.pc != pc {
                self.trace_gx_pc(self.cpu.pc);
                if NATIVE_MEMCPY {
                    self.observe_e1_ring_lifetime(self.cpu.pc);
                }
            }
            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks)?;
            self.steps += u64::from(n);
            after_branch = branch;
        }
    }

    /// The call made no time-base reads, or every one is in the recording
    /// (so [`ShadowRuntime::replay_return`] can serve it back in order).
    fn tb_reads_replayable(&self, p: &PendingNative) -> bool {
        let reads = self.cpu.tb_reads.wrapping_sub(p.tb_reads);
        reads == 0
            || self
                .cpu
                .tb_record
                .as_deref()
                .is_some_and(|log| !log.bad && log.reads.len() as u64 == reads)
    }

    /// Ends the slice; `end` becomes the next one's. True if the run is over.
    fn finish_slice(&mut self, end: &mut u64) -> bool {
        if let Some(validator) = &mut self.memcpy_validator {
            validator.cancel_at_slice_boundary();
        }
        // A nested call that has just returned is checked before the poll;
        // its suspended parent then resumes and may itself cross this poll.
        if self.native_pending.as_ref().is_some_and(|p| {
            p.parent.is_some() && self.cpu.pc == p.return_to && self.cpu.gpr[1] == p.sp
        }) {
            self.finish_with_parent();
        }
        // Opt-in lockstep only. Never delay a poll, retain a check across
        // fields, or use a device snapshot/delegated read across a poll.
        let extend = self.native_pending.as_ref().is_some_and(|p| {
            self.native_shadow.as_ref().is_some_and(|s| s.replay_slices)
                && (self.cpu.pc != p.return_to || self.cpu.gpr[1] != p.sp)
                && self.cpu.cycles.saturating_sub(p.cpu.cycles) < REPLAY_CYCLES
                && self.cpu.exceptions == p.exceptions
                && self.tb_reads_replayable(p)
                && self.mem.ram(CURRENT_THREAD, 4) == Some(p.thread.to_be_bytes().as_slice())
                && matches!(self.native_body(p.addr), Some(RegisteredBody::Function(_)))
                && !MMIO_SNAPSHOT.contains(&p.addr)
                && !MMIO_READ_DELEGATE.contains(&p.addr)
        });
        if extend {
            let running = self
                .slices
                .borrow_mut()
                .end_slice(&mut self.cpu, &mut self.mem);
            let pending = self.native_pending.as_mut().unwrap();
            if running && self.hw.borrow().ios_writes == pending.ios_writes {
                pending.crossed_slice = true;
            } else {
                // Not running: the field ended (the host works between fields) or an
                // interrupt was taken inside the call (the replay would not take it).
                let why = if running {
                    Why::ExtendIos
                } else if self.slices.borrow().stop {
                    Why::ExtendDrop
                } else {
                    Why::ExtendIrq
                };
                self.discard_lockstep(why);
            }
        } else {
            // Say which clause of `extend` refused, so the statistics split
            // `slice_end_drop` (behaviour is unchanged: end_slice drops it).
            if let Some(p) = self.native_pending.as_ref() {
                if self.cpu.pc != p.return_to || self.cpu.gpr[1] != p.sp {
                    let why = if !self.native_shadow.as_ref().is_some_and(|s| s.replay_slices) {
                        Why::SliceNoReplay
                    } else if self.cpu.cycles.saturating_sub(p.cpu.cycles) >= REPLAY_CYCLES {
                        Why::SliceCycles
                    } else if self.cpu.exceptions != p.exceptions {
                        Why::SliceExceptions
                    } else if !self.tb_reads_replayable(p) {
                        Why::SliceTimebase
                    } else if self.mem.ram(CURRENT_THREAD, 4) != Some(p.thread.to_be_bytes().as_slice()) {
                        Why::SliceThread
                    } else if !matches!(self.native_body(p.addr), Some(RegisteredBody::Function(_))) {
                        Why::SliceBodyKind
                    } else {
                        Why::SliceMmioBody
                    };
                    self.discard_lockstep(why);
                }
            }
            self.end_slice();
        }
        let s = self.slices.borrow();
        *end = s.end;
        s.stop
    }

    /// One interpreted instruction; true if it was a branch.
    fn step_one(&mut self) -> Result<bool, Stop> {
        let branch = self.mem.read_u32(self.cpu.pc).is_ok_and(guest_cpu::is_branch);
        self.cpu.step(&mut self.mem)?;
        self.steps += 1;
        Ok(branch)
    }

    /// Calls guest function `addr` with `args` in r3.. from the host, between
    /// fields, and returns its r3; the CPU is then put back as it was (the
    /// clock keeps the time the call took). For tools (`--course`) and the
    /// Settings window's Power-Up: the call must not wait or switch threads.
    ///
    /// It runs with interrupts off and the FPU on (so no exception can reach
    /// the guest OS), on a stack in MEM2 above the game's, which nothing
    /// else uses. `data` is copied to 0x80001800 first, for pointer
    /// arguments: low memory the game leaves unused (debuggers and cheat
    /// handlers live there on a real Wii).
    pub fn call_guest(&mut self, addr: u32, args: &[u32], data: &[u8]) -> Result<u32, String> {
        assert!(args.len() <= 8 && data.len() <= CALL_SCRATCH_CAPACITY);
        self.call_guest_with_registers(addr, args, &[], data)
            .map(|result| result.r3)
    }

    /// [`System::call_guest`] for a function that touches the OS's threads
    /// (locks and unlocks a mutex, signals a condition) and needs a big
    /// stack, such as the game's `SaveGame`, whose NAND copy takes 16 KiB.
    /// It runs as a thread of its own that is never switched out: the OS's
    /// current thread is a blank one at 0x80001800 and the scheduler is held
    /// as `OSDisableScheduler` holds it (a thread it wakes runs at the next
    /// reschedule), on [`System::call_guest`]'s 64 KiB stack.
    /// `None`, and nothing run, where the guest stopped with interrupts off:
    /// in a critical section, whose OS state may be half updated.
    pub fn call_guest_as_thread(&mut self, addr: u32, args: &[u32]) -> Option<Result<u32, String>> {
        // Interrupts on, or one just taken (only ever with them on) and its
        // handler not started.
        let just_taken = matches!(self.cpu.pc, 0x500 | 0x900) && self.cpu.spr[guest_cpu::SPR_SRR1] & MSR_EE != 0;
        if self.cpu.msr & MSR_EE == 0 && !just_taken {
            return None;
        }
        let reschedule = RESCHEDULE.va();
        let (thread, held) = (self.mem.read_u32(CURRENT_THREAD).ok()?, self.mem.read_u32(reschedule).ok()?);
        let _ = self.mem.write_u32(CURRENT_THREAD, CALL_SCRATCH);
        let _ = self.mem.write_u32(reschedule, held.wrapping_add(1));
        let r = self.call_guest(addr, args, &[0; OS_THREAD_SIZE]);
        let _ = self.mem.write_u32(CURRENT_THREAD, thread);
        let _ = self.mem.write_u32(reschedule, held);
        Some(r)
    }

    /// Resolve a range in a live REL section. Code addresses require an
    /// executable section and room for a full aligned PowerPC instruction.
    pub fn resolve_rel_address(
        &self,
        address: RelAddress,
        len: usize,
        executable: bool,
    ) -> Option<u32> {
        resolve_rel_address_in_memory(&self.mem, address, len, executable)
    }

    /// Runs the same synchronous guest call as [`Self::call_guest`] with
    /// register arguments for a fixed-prototype call. Integer words go to
    /// r3ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÂ¢Ã¢â€šÂ¬Ã…â€œr10 and scalar floating-point values go to f1ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÂ¢Ã¢â€šÂ¬Ã…â€œf8. The caller lays
    /// out register pairs. Stack arguments are unsupported.
    pub fn call_guest_with_registers(
        &mut self,
        addr: u32,
        gprs: &[u32],
        fprs: &[f64],
        data: &[u8],
    ) -> Result<GuestCallResult, String> {
        self.invoke_guest_call(addr, gprs, fprs, data, CALL_STACK_TOP)
    }

    fn invoke_guest_call(
        &mut self,
        addr: u32,
        gprs: &[u32],
        fprs: &[f64],
        data: &[u8],
        stack_top: u32,
    ) -> Result<GuestCallResult, String> {
        const RETURN: u32 = CALL_SCRATCH; // never executed: the call stops there
        if gprs.len() > 8 || fprs.len() > 8 || data.len() > CALL_SCRATCH_CAPACITY {
            return Err("guest call exceeds the argument registers or scratch area".into());
        }
        let saved = self.cpu.clone();
        self.mem.ram_mut(CALL_SCRATCH, data.len()).ok_or("scratch memory")?.copy_from_slice(data);
        let _ = self.mem.write_u32(stack_top, 0); // end of the back chain
        self.cpu.gpr[1] = stack_top;
        self.cpu.gpr[3..3 + gprs.len()].copy_from_slice(gprs);
        for (register, &value) in self.cpu.fpr[1..].iter_mut().zip(fprs) {
            register[0] = value;
        }
        self.cpu.lr = RETURN;
        self.cpu.pc = addr;
        self.cpu.msr = (self.cpu.msr & !MSR_EE) | guest_cpu::MSR_FP;
        let mut result = Err(format!("call to {addr:#010x} did not return"));
        for _ in 0..1000 {
            match self.run_slice_inner(10_000, Some(RETURN), |_, _, _| true) {
                Ok(false) if self.shutdown_requested() => {
                    result = Err(format!("call to {addr:#010x} stopped: Wii shut down"));
                    break;
                }
                Ok(_) if self.cpu.pc == RETURN => {
                    // The slice stops before `before` sees the return, so a
                    // lockstep check of the called function ends here.
                    if self.native_pending.as_ref().is_some_and(|p| p.return_to == RETURN && p.sp == self.cpu.gpr[1]) {
                        self.finish_lockstep();
                    }
                    result = Ok(GuestCallResult {
                        r3: self.cpu.gpr[3],
                        r4: self.cpu.gpr[4],
                        f1: self.cpu.fpr[1][0],
                        r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]),
                    });
                    break;
                }
                Ok(_) => {}
                Err(e) => {
                    result = Err(format!("call to {addr:#010x} stopped: {e:?}"));
                    break;
                }
            }
        }
        let cycles = self.cpu.cycles;
        self.cpu = saved;
        self.cpu.cycles = cycles;
        result
    }

    fn record_link(&mut self, header: u32) {
        let m = &mut self.mem;
        let id = m.read_u32(header).unwrap_or(0);
        let count = m.read_u32(header + 0xC).unwrap_or(0).min(64);
        let table = m.read_u32(header + 0x10).unwrap_or(0);
        let sections: Vec<(u32, u32, bool)> = (0..count)
            .filter_map(|i| {
                let off = m.read_u32(table + 8 * i).ok()?;
                let size = m.read_u32(table + 8 * i + 4).ok()?;
                (size != 0).then_some((off & !1, size, off & 1 != 0))
            })
            .collect();
        let ok = self.cpu.gpr[3] != 0;
        if ok {
            let pending = core::mem::take(&mut self.native_rel_pending);
            let mut switched = 0;
            for (at, body, kind) in pending {
                match (at.module == id).then(|| resolve_rel_address_in_memory(&self.mem, at, 4, true)).flatten() {
                    Some(addr) => {
                        switched += usize::from(self.register_native_kind(at, addr, body, kind));
                    }
                    None => self.native_rel_pending.push((at, body, kind)),
                }
            }
            if switched > 0 {
                let text = resolve_rel_address_in_memory(&self.mem, RelAddress { module: id, section: 1, offset: 0 }, 4, true);
                eprintln!("rust bodies: {switched} REL bodies switched in for module {id} (text at {:#010x})", text.unwrap_or(0));
            }
        }
        self.linked.push(LinkedModule { id, header, ok, sections, at_step: self.steps });
    }
}

impl GuestRuntime for System {
    fn memory_for_access(&mut self) -> (&mut Mem, bool) {
        if self.direct.access_cycles == 0 && self.direct_body_running() {
            (&mut self.mem, true)
        } else {
            (self.memory(), false)
        }
    }

    /// In direct mode each access costs the body [`Direct::access_cycles`]:
    /// its stand-in for the instructions the original ran, and what ends a
    /// loop that polls something an interrupt or the hardware changes.
    fn memory(&mut self) -> &mut Mem {
        if self.direct.access_cycles != 0 && self.direct_body_running() {
            self.cpu.cycles += self.direct.access_cycles;
            if self.cpu.cycles >= self.direct.poll_at {
                self.poll_in_place();
            }
        }
        &mut self.mem
    }

    /// Moves the frame [`GuestRuntime::frame_base`] reports. Direct mode's
    /// guest calls run below it, the accounted mode's on [`CALL_STACK_TOP`].
    fn enter_frame(&mut self, addr: u32) -> u32 {
        let saved = self.native_frame.2;
        let size = original_frame(&self.mem, addr, self.native_frame.1).unwrap_or(0);
        self.native_frame.2 = saved.wrapping_add(size);
        saved
    }

    fn leave_frame(&mut self, saved: u32) {
        self.native_frame.2 = saved;
    }

    fn frame_base(&mut self) -> u32 {
        let (addr, sp, lowered) = self.native_frame;
        if sp == 0 {
            return 0;
        }
        let size = original_frame(&self.mem, addr, sp).unwrap_or(0);
        sp.wrapping_sub(size).wrapping_sub(lowered)
    }

    fn resolve_rel_address(&self, address: RelAddress, len: usize, executable: bool) -> Option<u32> {
        System::resolve_rel_address(self, address, len, executable)
    }

    #[inline]
    fn scan_list(
        &mut self,
        pc: u32,
        list: u32,
        mut previous: u32,
        max_skip: u32,
        skip: &dyn Fn(&Mem, u32) -> bool,
    ) -> Option<(u32, u32)> {
        if !self.direct.list_next.contains(&pc)
            || self.direct.access_cycles != 0
            || self.cpu.cycles >= self.slices.borrow().end
        {
            return None;
        }
        if self.cpu.msr & guest_cpu::MSR_FP == 0
            && (!self.direct.integer_leaves || self.cpu.msr & MSR_EE != 0)
        {
            return None;
        }
        self.nested_function_ignoring_fp(pc)?;
        // Bind the offset only when following a non-null node. No writes,
        // interrupts or guest calls can change it during this bounded walk.
        let mut offset = 0;
        let mut skipped = 0;
        let node = loop {
            let link = if previous == 0 {
                list
            } else {
                if offset == 0 {
                    let bytes = self.mem.ram(list.checked_add(10)?, 2)?;
                    offset = u32::from(u16::from_be_bytes(bytes.try_into().ok()?)) + 4;
                }
                previous.checked_add(offset)?
            };
            let node = ram_alarm_cancel::word(&self.mem, link)?;
            if node == 0 || skipped == max_skip.min(1023) || !skip(&self.mem, node) {
                break node;
            }
            skipped += 1;
            previous = node;
        };
        // Only commit after every link read succeeds. A failed speculative
        // read leaves the normal adapter free to handle the first call.
        let _ = take_native_f1();
        let _ = take_native_r4();
        let calls = u64::from(skipped) + 1;
        self.direct.guest_calls += calls;
        self.direct.calls += calls;
        self.direct.nested_calls += calls;
        self.direct.poll_at = self.cpu.cycles + POLL_CYCLES;
        Some((node, skipped))
    }

    fn call_registers(
        &mut self,
        addr: u32,
        gprs: &[u32],
        fprs: &[f64],
    ) -> Result<GuestCallResult, String> {
        if self.direct_body_running() {
            if matches!(addr, MSR_GET | MSR_SET) {
                if let Some(result) = self.nested_msr(addr, gprs, fprs) {
                    return Ok(result);
                }
            }
            if let Some(result) = self.nested_list_next(addr, gprs, fprs) {
                return Ok(result);
            }
            let stack_top = self.frame_base();
            return self.call_in_place(addr, gprs, fprs, stack_top);
        }
        self.call_guest_with_registers(addr, gprs, fprs, &[])
    }

    fn call_frame_with_scratch(
        &mut self,
        addr: u32,
        gprs: &[GuestWord],
        fprs: &[f64],
        stack: &[u8],
        scratch: &mut [u8],
    ) -> Result<GuestCallResult, String> {
        let len = scratch.len();
        if gprs.len() > 8 || fprs.len() > 8 || len > CALL_SCRATCH_CAPACITY {
            return Err("guest call exceeds the argument registers or scratch area".into());
        }
        if stack.len() > CALL_STACK_ARG_CAPACITY {
            return Err("guest call exceeds the stack argument area".into());
        }
        // Direct mode keeps the buffer on the game's stack, as the original
        // keeps its locals: a nested body's must not land on its caller's.
        let direct = self.direct_body_running();
        let base = if direct { self.frame_base() } else { CALL_STACK_TOP };
        let (scratch_at, base) = if direct {
            let at = base.wrapping_sub(len as u32) & !31;
            (at, at)
        } else {
            (CALL_SCRATCH, base)
        };
        let mut words = [0; 8];
        for (word, arg) in words.iter_mut().zip(gprs) {
            *word = match *arg {
                GuestWord::Immediate(value) => value,
                GuestWord::ScratchOffset(offset) if offset < len => scratch_at + offset as u32,
                GuestWord::ScratchOffset(_) => {
                    return Err("guest scratch offset is outside the buffer".into());
                }
            };
        }

        let mut saved = [0; CALL_SCRATCH_CAPACITY];
        let saved = &mut saved[..len];
        saved.copy_from_slice(self.mem.ram(scratch_at, len).ok_or("scratch memory")?);
        let stack_top = base - stack.len().next_multiple_of(16) as u32;
        let mut stack_backup = [0; CALL_STACK_ARG_CAPACITY + CALL_STACK_LINKAGE];
        let frame_len = if stack.is_empty() {
            0
        } else {
            CALL_STACK_LINKAGE + stack.len()
        };
        let stack_backup = &mut stack_backup[..frame_len];
        if frame_len != 0 {
            let frame = self
                .mem
                .ram_mut(stack_top, frame_len)
                .ok_or("guest call stack")?;
            stack_backup.copy_from_slice(frame);
            frame[CALL_STACK_LINKAGE..].copy_from_slice(stack);
        }
        let result = if direct {
            self.mem.ram_mut(scratch_at, len).ok_or("scratch memory")?.copy_from_slice(scratch);
            self.call_in_place(addr, &words[..gprs.len()], fprs, stack_top)
        } else {
            self.invoke_guest_call(addr, &words[..gprs.len()], fprs, scratch, stack_top)
        };
        if frame_len != 0 {
            self.mem
                .ram_mut(stack_top, frame_len)
                .ok_or("guest call stack")?
                .copy_from_slice(stack_backup);
        }
        let ram = self.mem.ram_mut(scratch_at, len).ok_or("scratch memory")?;
        if result.is_ok() {
            scratch.copy_from_slice(ram);
        }
        ram.copy_from_slice(saved);
        result
    }
}

use guest_mem::snap::{Snap, Snapshot};

impl Snapshot for LinkedModule {
    fn snap(&mut self, s: &mut Snap) {
        guest_mem::snap!(s; self.id, self.header, self.ok, self.sections, self.at_step);
    }
}

impl Default for LinkedModule {
    fn default() -> Self {
        Self { id: 0, header: 0, ok: false, sections: Vec::new(), at_step: 0 }
    }
}

/// First bytes of a save state; the number changes with the layout.
const STATE_MAGIC: &[u8; 8] = b"NSMBWst7";

impl System {
    /// The whole machine as bytes (docs/PORT_PLAN.md, section 12): CPU, RAM,
    /// hardware, IOS, GX registers and the HLE state. Decoded blocks are
    /// left out (rebuilt), and NAND files are on disk, not in the state.
    ///
    /// Light-texture keys are forgotten first, here and in the state, so the
    /// next redraw runs on the saving machine and on a loader alike, and a
    /// loader gets its textures (which live on the host GPU) back.
    pub fn save_state(&mut self) -> Vec<u8> {
        self.light_textures.forget();
        let mut s = Snap::saver();
        self.snap_all(&mut s);
        s.into_bytes()
    }

    /// Loads a state from [`System::save_state`] into a booted system.
    pub fn load_state(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        self.cancel_e1_ring_copy();
        let disc = self.mem.ram(0x8000_0000, 8).map(<[u8]>::to_vec);
        let mut s = Snap::loader(bytes);
        self.snap_all(&mut s);
        self.display.forget();
        s.finish()?;
        // The disc header the state's game booted from: another version's
        // state cannot run on this one's code.
        let state = self.mem.ram(0x8000_0000, 8).map(<[u8]>::to_vec);
        if let (Some(d), Some(st)) = (&disc, &state) {
            if d[..6] != st[..6] || d[7] != st[7] {
                return Err(format!("this state is from {} revision {}, not this disc ({} revision {})", String::from_utf8_lossy(&st[..6]), st[7], String::from_utf8_lossy(&d[..6]), d[7]));
            }
        }
        // The state's modules are linked already, so `OSLink` won't switch in
        // the REL bodies waiting for them: do it from the module list in RAM.
        let pending = core::mem::take(&mut self.native_rel_pending);
        let mut switched = 0;
        for (at, body, kind) in pending {
            match resolve_rel_address_in_memory(&self.mem, at, 4, true) {
                Some(addr) => {
                    switched += usize::from(self.register_native_kind(at, addr, body, kind));
                }
                None => self.native_rel_pending.push((at, body, kind)),
            }
        }
        if switched > 0 {
            eprintln!("rust bodies: {switched} REL bodies switched in from the loaded state's modules");
        }
        Ok(())
    }

    fn snap_all(&mut self, s: &mut Snap) {
        s.tag(&STATE_MAGIC[..4].try_into().unwrap());
        s.tag(&STATE_MAGIC[4..].try_into().unwrap());
        guest_mem::snap!(s; self.cpu, self.mem);
        self.hw.borrow_mut().snap(s);
        {
            let mut sl = self.slices.borrow_mut();
            guest_mem::snap!(s; self.linked, self.link_calls, self.steps, sl.interrupts, sl.decrementers, self.idle_cycles, self.light_textures);
        }
        s.tag(b"END ");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_void_membership_is_exact_at_boundaries_and_on_removal() {
        let mut void = VoidBodies::default();
        let entries = [
            0x8000_0000,
            0x8000_00fc,
            0x8000_0100,
            0x817f_fffc,
            0x8180_0000,
            0x8000_0001,
        ];
        for addr in entries {
            assert!(!void.contains(&addr));
            void.insert(addr);
        }
        assert!(!void.contains(&0x8000_0002));
        assert!(!void.contains(&0x9000_0000));
        for addr in entries {
            assert!(void.contains(&addr));
            void.remove(addr);
            assert!(!void.contains(&addr));
        }
    }

    #[test]
    fn direct_frame_prefix_matches_decoder_after_live_code_changes() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let pc = 0x8000_1000;
        for words in [
            [0x9421_8000, 0, 0],
            [0x7c08_02a6, 0x9421_ffe0, 0],
            [0x4800_0005, 0x9421_ffe0, 0],
            [0x7c08_02a6, 0x3980_ffc0, 0x7c21_616e],
        ] {
            for (i, word) in words.into_iter().enumerate() {
                mem.write_u32(pc + i as u32 * 4, word).unwrap();
            }
            let sp = 0x8170_0010;
            assert_eq!(
                original_frame(&mem, pc, sp),
                Some(prologue::frame_size_with_sp(words, sp))
            );
        }
        assert_eq!(original_frame(&mem, 0x817f_fffc, 0), None);
    }

    #[test]
    fn body_lookup_survives_collisions_rebinding_and_index_shifts() {
        use RegisteredBody::{RamClearPair, RamConditionInit, RamReadTimeBase};

        let mut filter = BodyFilter::default();
        let a = 0x8000_1000;
        let b = a + (BodyFilter::SLOTS as u32 * 16);
        let outside = 0x9000_1000;
        filter.insert(outside);
        let mut bodies = vec![(outside, RamReadTimeBase)];
        assert!(matches!(
            filter.lookup(outside, &bodies),
            Some(RamReadTimeBase)
        ));
        filter.insert(a);
        filter.insert(b);
        bodies.insert(0, (a, RamClearPair));
        bodies.insert(1, (b, RamConditionInit));
        assert!(matches!(filter.lookup(a, &bodies), Some(RamClearPair)));
        assert!(matches!(filter.lookup(b, &bodies), Some(RamConditionInit)));
        assert!(filter.lookup(b + 1, &bodies).is_none());
        bodies[1].1 = RamReadTimeBase;
        assert!(matches!(filter.lookup(b, &bodies), Some(RamReadTimeBase)));
        bodies.remove(0);
        assert!(matches!(filter.lookup(b, &bodies), Some(RamReadTimeBase)));
        assert!(filter.lookup(a, &bodies).is_none());
    }

    #[test]
    fn direct_integer_leaves_only_bypass_restore_with_interrupts_off() {
        let mut direct = Direct::default();
        let leaf = 0x801A_00C0;
        assert!(direct.needs_fpu_restore(leaf, 0));
        direct.integer_leaves = true;
        assert!(!direct.needs_fpu_restore(leaf, 0));
        assert!(direct.needs_fpu_restore(leaf, MSR_EE));
        for pc in [0x801B_1140, 0x801B_1180, 0x801B_2F40, 0x801B_5D80, leaf + 4] {
            assert!(direct.needs_fpu_restore(pc, 0));
            assert!(!direct.needs_fpu_restore(pc, guest_cpu::MSR_FP));
        }
    }

    #[test]
    fn native_memcpy_dispatches_for_disjoint_ram_and_declines_aliases() {
        let addrs = Addrs::with_memcpy(true);
        let entry = 0x8000_4364;
        assert!(addrs.special.contains(&entry));
        assert!(addrs.may_be_special(entry));
        assert!(!Addrs::with_memcpy(false).special.contains(&entry));

        let mut cpu = Cpu::new();
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let mut rt =
            guest_cpu::recomp::Rt::new(&[], &mut mem, &addrs.special, &addrs.special).unwrap();
        let special = addrs.special.clone();
        rt.set_hook(Box::new(move |c, m, pc| replace(c, m, &addrs, pc, true)));

        let src = 0x8000_2000;
        let dst = 0x8000_2010;
        mem.write_u32(src, 0x1122_3344).unwrap();
        cpu.pc = entry;
        cpu.lr = 0x8000_1000;
        cpu.gpr[3] = dst;
        cpu.gpr[4] = src;
        cpu.gpr[5] = 4;

        assert!(!rt.hook(&mut cpu, &mut mem, entry));
        assert_eq!(mem.read_u32(dst), Ok(0));
        assert_eq!(cpu.pc, entry);
        // lwz r6,0(r4); stw r6,0(r3); blr.
        mem.write_u32(entry, (32 << 26) | (6 << 21) | (4 << 16)).unwrap();
        mem.write_u32(entry + 4, (36 << 26) | (6 << 21) | (3 << 16)).unwrap();
        mem.write_u32(entry + 8, 0x4e80_0020).unwrap();
        let mut native = native_memcpy::NativeCopy::new(entry..entry + 12);
        assert_eq!(native.try_copy(&mut cpu, &mut mem, 3, &special), Some(3));
        assert_eq!(mem.read_u32(dst), Ok(0x1122_3344));
        assert_eq!(cpu.gpr[3], dst);
        assert_eq!(cpu.pc, cpu.lr);

        cpu.pc = entry;
        cpu.gpr[3] = src + 1;
        cpu.gpr[4] = 0xc000_2000;
        assert_eq!(native.try_copy(&mut cpu, &mut mem, 20, &special), None);
        assert_eq!(cpu.pc, entry);
        assert_eq!(cpu.gpr[3], src + 1);
        assert_eq!(mem.read_u32(src), Ok(0x1122_3344));
    }

    #[test]
    fn rel_address_uses_original_section_indices_and_live_module_membership() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let first = 0x8000_9000;
        let module = 0x8000_9100;
        let table = 0x8000_a000;
        let code = 0x8000_b000;
        let data = 0x9000_c000;

        mem.write_u32(0x8000_30c8, first).unwrap();
        mem.write_u32(first, 3).unwrap();
        mem.write_u32(first + 4, module).unwrap();
        mem.write_u32(module, 7).unwrap();
        mem.write_u32(module + 8, first).unwrap();
        mem.write_u32(module + 12, 4).unwrap();
        mem.write_u32(module + 16, table).unwrap();
        // Section 0 and section 2 are empty. Indices 1 and 3 are stable.
        mem.write_u32(table + 8, code | 1).unwrap();
        mem.write_u32(table + 12, 16).unwrap();
        mem.write_u32(table + 24, data).unwrap();
        mem.write_u32(table + 28, 32).unwrap();

        let addr = RelAddress {
            module: 7,
            section: 1,
            offset: 12,
        };
        assert_eq!(
            resolve_rel_address_in_memory(&mem, addr, 4, true),
            Some(code + 12)
        );
        assert_eq!(resolve_rel_address_in_memory(&mem, addr, 5, true), None);
        assert_eq!(
            resolve_rel_address_in_memory(&mem, RelAddress { offset: 1, ..addr }, 4, true),
            None
        );
        assert_eq!(
            resolve_rel_address_in_memory(&mem, RelAddress { section: 2, ..addr }, 1, false),
            None
        );
        let data_addr = RelAddress {
            section: 3,
            offset: 31,
            ..addr
        };
        assert_eq!(
            resolve_rel_address_in_memory(&mem, data_addr, 0, false),
            Some(data + 31)
        );
        assert_eq!(
            resolve_rel_address_in_memory(&mem, data_addr, 2, false),
            None
        );
        assert_eq!(
            resolve_rel_address_in_memory(
                &mem,
                RelAddress {
                    offset: 0,
                    ..data_addr
                },
                4,
                true
            ),
            None
        );
        assert_eq!(
            resolve_rel_address_in_memory(
                &mem,
                RelAddress {
                    section: u32::MAX,
                    ..addr
                },
                1,
                false
            ),
            None
        );

        // Detaching the module leaves its bytes in RAM but removes its address.
        mem.write_u32(first + 4, 0).unwrap();
        assert_eq!(resolve_rel_address_in_memory(&mem, addr, 4, true), None);
    }

    #[test]
    fn rel_address_declines_invalid_list_and_section_pointers() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        let module = 0x8000_9100;
        let address = RelAddress {
            module: 7,
            section: 0,
            offset: 0,
        };
        mem.write_u32(0x8000_30c8, module).unwrap();
        mem.write_u32(module, 7).unwrap();
        mem.write_u32(module + 12, 1).unwrap();
        mem.write_u32(module + 16, 0xcc00_0000).unwrap();
        assert_eq!(resolve_rel_address_in_memory(&mem, address, 4, false), None);

        mem.write_u32(module, 6).unwrap();
        mem.write_u32(module + 4, module).unwrap();
        assert_eq!(resolve_rel_address_in_memory(&mem, address, 4, false), None);
    }
}

#[cfg(test)]
mod fifo_diff_tests {
    use super::fifo_diff_text;

    #[test]
    fn names_the_first_differing_byte() {
        let (a, b) = ([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], [1, 2, 3, 4, 5, 6, 0xff, 8, 9, 10]);
        assert_eq!(fifo_diff_text(&a, &b), "@0x6 (window from 0x2) body=030405060708090a orig=03040506ff08090a");
        // A length difference is reported where the shorter log ends.
        assert_eq!(fifo_diff_text(&a[..9], &a), "@0x9 (window from 0x5) body=06070809-------- orig=060708090a------");
    }
}

#[cfg(test)]
mod attribution_tests {
    use super::*;

    /// A differing gather byte is traced to the nested callee that wrote it.
    #[test]
    fn fifo_writer_is_the_nested_callee() {
        const OUTER: u32 = 0x8029_d340;
        const INNER: u32 = 0x8029_bab0;
        let mut shadow = ShadowRuntime::new();
        shadow.diag.set(true);
        shadow.begin_attribution(OUTER);
        shadow.mem.write_u32(0xCC00_8000, 0x1111_1111).unwrap(); // 0..4: outer
        let saved = shadow.enter_frame(INNER);
        shadow.mem.write_u32(0xCC00_8000, 0x2222_2222).unwrap(); // 4..8: inner
        shadow.leave_frame(saved);
        shadow.mem.write_u32(0xCC00_8000, 0x3333_3333).unwrap(); // 8..12: outer again
        let log = std::mem::take(&mut *shadow.fifo.borrow_mut());
        assert_eq!(log.bytes.len(), 12);
        assert_eq!((log.writer_of(0), log.writer_of(5), log.writer_of(8)), (Some(OUTER), Some(INNER), Some(OUTER)));
        let mut orig = log.bytes.clone();
        orig[6] ^= 1;
        let at = first_fifo_diff(&log.bytes, &orig);
        assert_eq!(at, 6);
        assert_eq!(
            attribution(&shadow.nested, &log, Some(at)),
            " nested=[0x8029bab0] fifo_writer=0x8029bab0"
        );
        assert_eq!(attribution(&[], &log, None), "");
    }

    /// Nothing is recorded when diagnostics are off.
    #[test]
    fn attribution_is_off_without_stats() {
        let mut shadow = ShadowRuntime::new();
        shadow.diag.set(false);
        shadow.begin_attribution(1);
        let saved = shadow.enter_frame(2);
        shadow.mem.write_u32(0xCC00_8000, 1).unwrap();
        shadow.leave_frame(saved);
        assert!(shadow.nested.is_empty() && shadow.fifo.borrow().spans.is_empty());
    }
}
