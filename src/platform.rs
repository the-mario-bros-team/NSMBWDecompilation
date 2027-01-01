//! Wii / Broadway low-level access helpers.
//!
//! The target is big-endian PowerPC; byte-wise volatile access keeps host
//! `cargo check` semantics independent of the host endianness.
//!
//! These are host-side helpers, not recovered functions. They model the
//! primitive loads, stores and indirect calls used by the reconstruction.
//!
//! The `guest-memory` feature routes loads, stores, and indirect calls through
//! `with_guest_runtime`. A `with_guest_memory` scope supports memory access alone.
//! The legacy helpers panic on missing scopes, invalid addresses, and guest faults.

/// Broadway's single-precision multiply (`fmuls`, `ps_mul`): the multiplier
/// (frC) keeps only 25 significant bits, the product is rounded to single.
/// Matches `guest_cpu::fp` (`force25`, `round_single`), which is the oracle.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fmuls(a: f64, c: f64) -> f32 {
    let c = if c.is_finite() {
        let b = c.to_bits();
        f64::from_bits((b & 0xFFFF_FFFF_F800_0000).wrapping_add(b & 0x0800_0000))
    } else {
        c
    };
    // Host optimizers may commute operands or canonicalize known NaNs.
    // Preserve the input payload and distinguish invalid zero * infinity.
    if a.is_nan() {
        return quiet_single(a);
    }
    if c.is_nan() {
        return quiet_single(c);
    }
    if (a == 0.0 && c.is_infinite()) || (c == 0.0 && a.is_infinite()) {
        return f32::from_bits(0xffc0_0000);
    }
    (a * c) as f32
}

/// Broadway's single-precision add (`fadds`): the double sum, rounded once
/// to single, as the interpreter does it.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fadds(a: f64, b: f64) -> f32 {
    if a.is_nan() {
        return quiet_single(a);
    }
    if b.is_nan() {
        return quiet_single(b);
    }
    (a + b) as f32
}

/// Broadway's single-precision subtract (`fsubs`): the double difference,
/// rounded once to single, as the interpreter does it.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fsubs(a: f64, b: f64) -> f32 {
    if a.is_nan() {
        return quiet_single(a);
    }
    if b.is_nan() {
        return quiet_single(b);
    }
    (a - b) as f32
}

/// Broadway's fused negative multiply-subtract (`fnmsubs`, `ps_nmsub`):
/// `-(a * c - b)` with one rounding to double, then to single; the
/// multiplier (frC) keeps 25 significant bits as in [`fmuls`]. Matches
/// `guest_cpu::fp` (`fma`, `force25`, `round_single`), which is the oracle.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`; without
/// `guest-memory` (host type-check only) the product is not fused.
#[inline]
pub fn fnmsubs(a: f64, c: f64, b: f64) -> f32 {
    -fmsubs(a, c, b)
}

/// Round and quiet a NaN without changing its sign or payload.
///
/// # Original
/// Host-side helper for single-precision operations.
///
/// # Confidence
/// high - the single quiet bit is bit 22 of the stored word.
#[inline]
fn quiet_single(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) as u32 & 0x8000_0000;
    let payload = (bits >> 29) as u32 & 0x003f_ffff;
    f32::from_bits(sign | 0x7fc0_0000 | payload)
}

/// `a * c + b` with one rounding to double (frC keeps 25 significant bits),
/// as the interpreter's fused single ops compute it before rounding to single.
#[inline]
fn fused(a: f64, c: f64, b: f64) -> f32 {
    // Match the interpreter's A, C, B priority even when the host FMA
    // instruction would swap multiplicands to reuse a destination register.
    if a.is_nan() || c.is_nan() || b.is_nan() {
        // A cast of a constant NaN can discard its payload entirely.
        return quiet_single(if a.is_nan() { a } else if c.is_nan() { c } else { b });
    }
    let c = if c.is_finite() {
        let bits = c.to_bits();
        f64::from_bits((bits & 0xFFFF_FFFF_F800_0000).wrapping_add(bits & 0x0800_0000))
    } else {
        c
    };
    #[cfg(feature = "guest-memory")]
    {
        guest_cpu::fp::fma(a, c, b) as f32
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        (a * c + b) as f32
    }
}

/// Broadway's fused multiply-add (`fmadds`, `ps_madd`, `ps_madds0/1`):
/// `a * c + b`, rounded once to single. See [`fnmsubs`].
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fmadds(a: f64, c: f64, b: f64) -> f32 {
    fused(a, c, b)
}

/// Broadway's fused multiply-subtract (`fmsubs`, `ps_msub`): `a * c - b`,
/// rounded once to single. See [`fnmsubs`].
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fmsubs(a: f64, c: f64, b: f64) -> f32 {
    // A fused subtract preserves a NaN subtrahend. Negating it first
    // changes its sign before the host FMA can propagate it (ps_msub).
    if b.is_nan() && !a.is_nan() && !c.is_nan() {
        return quiet_single(b);
    }
    fused(a, c, -b)
}

/// Broadway's fused negative multiply-add (`fnmadds`, `ps_nmadd`):
/// `-(a * c + b)`, rounded once to single. See [`fnmsubs`].
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - same arithmetic as the interpreter's `fp_single`.
#[inline]
pub fn fnmadds(a: f64, c: f64, b: f64) -> f32 {
    -fused(a, c, b)
}

/// Broadway's reciprocal square-root estimate (`frsqrte`, `ps_rsqrte`) as the
/// emulator computes it (`guest_cpu::fp::rsqrt_estimate`, the oracle).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high with `guest-memory`; without it (host type-check only) a Newton
/// square root stands in, since this `no_std` crate has no `f64::sqrt`.
#[inline]
pub fn frsqrte(v: f64) -> f64 {
    #[cfg(feature = "guest-memory")]
    {
        guest_cpu::fp::rsqrt_estimate(v)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let mut y = if v > 0.0 { f64::from_bits((v.to_bits() >> 1) + 0x1FF8_0000_0000_0000) } else { v };
        for _ in 0..6 {
            y = 0.5 * (y + v / y);
        }
        1.0 / y
    }
}

#[cfg(feature = "guest-memory")]
extern crate std;

#[cfg(feature = "guest-memory")]
use core::{cell::RefCell, ptr::NonNull};
#[cfg(feature = "guest-memory")]
use guest_cpu::{GuestCallResult, GuestRuntime, GuestWord, RelAddress};
#[cfg(feature = "guest-memory")]
use guest_mem::{Fault, Mem};
#[cfg(feature = "guest-memory")]
use std::string::String;

#[cfg(feature = "guest-memory")]
struct GuestContext {
    memory: Option<NonNull<Mem>>,
    runtime: Option<NonNull<dyn GuestRuntime>>,
}

#[cfg(feature = "guest-memory")]
impl GuestContext {
    // A borrowed runtime leaves neither a memory loan nor a runtime here.
    // Keep the empty check on first access, off the cached memory path.
    const EMPTY: Self = Self {
        memory: None,
        runtime: None,
    };

    fn runtime(runtime: NonNull<dyn GuestRuntime>) -> Self {
        Self {
            memory: None,
            runtime: Some(runtime),
        }
    }

    #[inline]
    fn memory(&mut self) -> &mut Mem {
        // SAFETY: the context is exclusively borrowed through the access,
        // including MMIO. Discard the loan before reborrowing the runtime
        // (frame_base and access_guest_runtime), even when a call unwinds.
        if let Some(mut memory) = self.memory {
            return unsafe { memory.as_mut() };
        }
        self.first_access()
    }

    #[inline(never)]
    fn first_access(&mut self) -> &mut Mem {
        let runtime = self.runtime.as_mut().expect("guest memory is not in scope");
        let runtime = unsafe { runtime.as_mut() };
        let (memory, reusable) = runtime.memory_for_access();
        // Borrowing from the runtime can poll an interrupt or switch
        // memory. Charged accesses come through here on every read.
        bump_guest_epoch();
        if !reusable {
            return memory;
        }
        let mut loan = NonNull::from(memory);
        self.memory = Some(loan);
        unsafe { loan.as_mut() }
    }
}

#[cfg(feature = "guest-memory")]
std::thread_local! {
    static GUEST_CONTEXT: RefCell<GuestContext> = const { RefCell::new(GuestContext::EMPTY) };
    /// Guest accesses since the runtime scope began (see [`RUNAWAY_LIMIT`]).
    static ACCESSES: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    /// Active `in_frame` recursion depth on this thread (guards cyclic guest pointers).
    static FRAME_DEPTH: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
}

/// Maximum `in_frame` nesting depth before treating a recursive walk as cyclic.
/// Real Wii call stacks stay well under 32 frames; capping at 128 prevents
/// cyclic guest pointers (e.g. fuzz inputs in `diff-test`) from overflowing
/// the host stack and lets `catch_unwind` turn them into ordinary failures.
#[cfg(feature = "guest-memory")]
const MAX_FRAME_DEPTH: u32 = 128;

/// A body that makes more guest accesses than this in one call is stuck in a
/// loop (a wrong exit test): it panics, so the checker fails the call instead
/// of hanging. The longest checked bodies make a few thousand.
#[cfg(feature = "guest-memory")]
const RUNAWAY_LIMIT: u64 = 20_000_000;

#[cfg(feature = "guest-memory")]
#[inline]
fn count_access() {
    let used = ACCESSES.get();
    if used < RUNAWAY_LIMIT {
        ACCESSES.set(used + 1);
        return;
    }
    check_access_limit();
}

#[cfg(feature = "guest-memory")]
#[cold]
#[inline(never)]
fn check_access_limit() {
    // A frame guard can reenter the runtime during unwind. Only check
    // for a second panic at the limit, keeping the counter saturated.
    assert!(
        std::thread::panicking(),
        "Rust body ran away: more than {RUNAWAY_LIMIT} guest accesses in one call"
    );
}

/// Runs a synchronous call with `mem` backing the platform memory helpers.
///
/// The previous context is restored when the call returns or unwinds. A memory
/// operation holds an exclusive borrow through MMIO, so MMIO callbacks cannot
/// reenter these helpers.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - scopes the port's existing guest memory.
#[cfg(feature = "guest-memory")]
pub fn with_guest_memory<T>(mem: &mut Mem, f: impl FnOnce() -> T) -> T {
    // A memory-only scope has a loan from the start. It skips first_access,
    // which normally invalidates the previous runtime's native records.
    bump_guest_epoch();
    with_guest_context(
        GuestContext {
            memory: Some(NonNull::from(mem)),
            runtime: None,
        },
        f,
    )
}

/// Runs a synchronous call with the runtime backing platform memory and calls.
///
/// Install this scope between guest fields. A guest call or MMIO operation
/// borrows the runtime until it returns, preventing reentry into this scope.
/// The previous scope is restored on return or unwind.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - connects the platform helpers to the port's guest runtime.
#[cfg(feature = "guest-memory")]
pub fn with_guest_runtime<T>(
    runtime: &mut (dyn GuestRuntime + 'static),
    f: impl FnOnce() -> T,
) -> T {
    // A body can run inside another's guest call: the outer count goes on after.
    // Restore via Drop so unwinding never leaks a runaway counter into the caller.
    struct RestoreAccesses(u64);
    impl Drop for RestoreAccesses {
        fn drop(&mut self) {
            ACCESSES.with(|a| a.set(self.0));
        }
    }
    let _restore = RestoreAccesses(ACCESSES.with(|a| a.replace(0)));
    with_guest_context(GuestContext::runtime(NonNull::from(runtime)), f)
}

#[cfg(feature = "guest-memory")]
fn with_guest_context<T>(context: GuestContext, f: impl FnOnce() -> T) -> T {
    struct Restore<'a> {
        slot: &'a RefCell<GuestContext>,
        previous: GuestContext,
    }

    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            // An outer scope may still have a reusable loan. Its next
            // access must not reuse a record from the inner memory.
            if self.previous.memory.is_some() {
                bump_guest_epoch();
            }
            self.slot
                .replace(core::mem::replace(&mut self.previous, GuestContext::EMPTY));
        }
    }

    GUEST_CONTEXT.with(|slot| {
        let _restore = Restore {
            slot,
            previous: slot.replace(context),
        };
        f()
    })
}

// Keep the thread-local key visible to the optimizer at each scalar access.
#[cfg(feature = "guest-memory")]
#[inline(always)]
pub(crate) fn access_guest_memory<T>(
    addr: usize,
    write: bool,
    access: impl FnOnce(&mut Mem, u32) -> Result<T, Fault>,
) -> T {
    assert!(
        addr <= u32::MAX as usize,
        "guest address is wider than 32 bits"
    );
    let addr = addr as u32;
    count_access();
    flush_touched_locals(addr);
    let result = GUEST_CONTEXT.with(|slot| {
        let mut context = slot.borrow_mut();
        access(context.memory(), addr)
            .unwrap_or_else(|fault| panic!("guest memory fault: {fault:?}"))
    });
    // An ordinary load through an existing loan in cached MEM1 or MEM2
    // cannot change a GuestLocal. Stores can alias an exported local.
    // Keep invalidating for other addresses, including device reads.
    if write || addr & 0xE000_0000 != 0x8000_0000 {
        bump_guest_epoch();
    }
    result
}

/// Lends the differential machine's private register file to a CPU primitive.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - the runtime must opt in and supply both halves of the same machine.
#[cfg(feature = "guest-memory")]
pub(crate) fn with_isolated_cpu(f: impl FnOnce(&mut guest_cpu::Cpu, &mut Mem)) {
    access_guest_runtime(|runtime| {
        let (cpu, mem) = runtime.isolated_cpu().ok_or("isolated CPU required")?;
        f(cpu, mem);
        Ok(())
    })
    .expect("guest register write failed");
}

/// Call a guest callback with the alternate r1 set up by a stack switch.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - the isolated machine owns the stack and restores the caller.
#[cfg(feature = "guest-memory")]
pub(crate) fn call_on_stack(addr: u32, gprs: &[u32], sp: u32) {
    access_guest_runtime(|runtime| runtime.call_on_stack(addr & !3, gprs, sp))
        .expect("guest stack switch failed");
}

/// Calls a guest address with r3–r10 and f1–f8 register arguments.
///
/// Callers lay out any register pairs and pass single-precision inputs as
/// widened scalar values. Stack arguments and varargs are unsupported.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - forwards register arguments and returns to the port.
#[cfg(feature = "guest-memory")]
pub fn call_registers(addr: usize, gprs: &[u32], fprs: &[f64]) -> Result<GuestCallResult, String> {
    let addr = u32::try_from(addr).map_err(|_| "guest address is wider than 32 bits")?;
    access_guest_runtime(|runtime| runtime.call_registers(addr, gprs, fprs))
}

/// Calls a guest function using a temporary buffer for pointer arguments.
///
/// Offsets refer to bytes in `scratch`. The caller encodes values in guest
/// byte order and supplies enough space for each pointed-to value. On
/// success the guest's output replaces the buffer contents.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - uses the port's bounded scratch buffer and fixed register ABI.
#[cfg(feature = "guest-memory")]
pub fn call_registers_with_scratch(
    addr: usize,
    gprs: &[GuestWord],
    fprs: &[f64],
    scratch: &mut [u8],
) -> Result<GuestCallResult, String> {
    call_frame_with_scratch(addr, gprs, fprs, &[], scratch)
}

/// Calls a guest function with explicit outgoing stack argument bytes.
///
/// Encode stack arguments in guest byte order, starting at `r1 + 8`, and
/// include ABI padding between arguments. The runtime aligns the frame and
/// preserves the outgoing argument area when the call returns.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - follows the fixed-prototype PowerPC EABI stack layout.
#[cfg(feature = "guest-memory")]
pub fn call_frame_with_scratch(
    addr: usize,
    gprs: &[GuestWord],
    fprs: &[f64],
    stack: &[u8],
    scratch: &mut [u8],
) -> Result<GuestCallResult, String> {
    let addr = u32::try_from(addr).map_err(|_| "guest address is wider than 32 bits")?;
    access_guest_runtime(|runtime| {
        runtime.call_frame_with_scratch(addr, gprs, fprs, stack, scratch)
    })
}

/// The REL sections at their analysis addresses (`tools/rel2elf.mjs
/// --address-layout`): `(start, size, module id, section index)`. The Rust
/// for the four RELs was written against these placeholder addresses
/// (`docs/REL.md`); the game loads the modules elsewhere.
pub const REL_SECTIONS: &[(u32, u32, u32, u32)] = &[
    (0x8050_00E0, 0x1FB8, 1, 1), // d_profileNP text
    (0x8050_2098, 0x8, 1, 2), // d_profileNP data
    (0x8050_20A0, 0xC, 1, 3), // d_profileNP data
    (0x8050_20B0, 0x1D8, 1, 4), // d_profileNP data
    (0x8050_2288, 0x15FC, 1, 5), // d_profileNP data
    (0x8050_3900, 0x208, 1, 6), // d_profileNP bss
    (0x8060_00F0, 0x1C6004, 2, 1), // d_basesNP text
    (0x807C_60F4, 0x4FC, 2, 2), // d_basesNP data
    (0x807C_65F0, 0xC, 2, 3), // d_basesNP data
    (0x807C_6600, 0xA5FC, 2, 4), // d_basesNP data
    (0x807D_0C00, 0x51CB8, 2, 5), // d_basesNP data
    (0x8082_2900, 0x12484, 2, 6), // d_basesNP bss
    (0x80A0_00F0, 0x12A428, 3, 1), // d_enemiesNP text
    (0x80B2_A518, 0x28C, 3, 2), // d_enemiesNP data
    (0x80B2_A7A4, 0xC, 3, 3), // d_enemiesNP data
    (0x80B2_A7B0, 0x8610, 3, 4), // d_enemiesNP data
    (0x80B3_2DC0, 0x3B678, 3, 5), // d_enemiesNP data
    (0x80B6_E500, 0xB4E0, 3, 6), // d_enemiesNP bss
    (0x80C0_00F0, 0x5702C, 4, 1), // d_en_bossNP text
    (0x80C5_711C, 0x6C, 4, 2), // d_en_bossNP data
    (0x80C5_7188, 0xC, 4, 3), // d_en_bossNP data
    (0x80C5_7198, 0x21F0, 4, 4), // d_en_bossNP data
    (0x80C5_9388, 0x13520, 4, 5), // d_en_bossNP data
    (0x80C6_C900, 0x487C, 4, 6), // d_en_bossNP bss
];

/// The REL location of a placeholder address: `(module, section, offset)`.
/// One past a section's end counts as in it (end pointers).
///
/// # Original
/// Host-side adapter; no binary address. The table mirrors the REL section
/// layout that `rel2elf` validates.
///
/// # Confidence
/// high - the same table backs [`rel`], and `rel2elf` checks the layout.
pub fn rel_location(placeholder: u32) -> Option<(u32, u32, u32)> {
    REL_SECTIONS
        .iter()
        .find(|&&(start, size, ..)| placeholder >= start && placeholder - start <= size)
        .map(|&(start, _, module, section)| (module, section, placeholder - start))
}

/// A word that can hold an address, for [`rel`].
pub trait RelWord: Copy {
    fn to_u32(self) -> u32;
    fn from_u32(value: u32) -> Self;
}

impl RelWord for u32 {
    fn to_u32(self) -> u32 {
        self
    }
    fn from_u32(value: u32) -> Self {
        value
    }
}

impl RelWord for usize {
    fn to_u32(self) -> u32 {
        self as u32
    }
    fn from_u32(value: u32) -> Self {
        value as usize
    }
}

impl RelWord for i32 {
    fn to_u32(self) -> u32 {
        self as u32
    }
    fn from_u32(value: u32) -> Self {
        value as i32
    }
}

impl RelWord for i64 {
    fn to_u32(self) -> u32 {
        self as u32
    }
    fn from_u32(value: u32) -> Self {
        i64::from(value)
    }
}

impl RelWord for u64 {
    fn to_u32(self) -> u32 {
        self as u32
    }
    fn from_u32(value: u32) -> Self {
        u64::from(value)
    }
}

/// The live address of a REL placeholder address (see [`REL_SECTIONS`]):
/// the module's section base from the game's module list plus the offset.
/// Without `guest-memory` the placeholder is returned unchanged.
///
/// # Original
/// Host-side adapter: what the REL's relocations make of the address.
///
/// # Confidence
/// high - the section layout is validated by `rel2elf`; the base comes
/// from the live module list.
///
/// # Panics
/// If the address is no placeholder or its module is not linked.
pub fn rel<W: RelWord>(placeholder: W) -> W {
    #[cfg(feature = "guest-memory")]
    {
        let address = placeholder.to_u32();
        let (module, section, offset) =
            rel_location(address).unwrap_or_else(|| panic!("{address:#010x} is no REL placeholder"));
        let base = resolve_rel_address(RelAddress { module, section, offset: 0 }, 1, false)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("REL module {module} section {section} is not linked ({address:#010x})"));
        W::from_u32(base + offset)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        placeholder
    }
}

/// Looks up a byte range in a linked REL section using the active runtime.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - uses the port's live module list.
#[cfg(feature = "guest-memory")]
pub fn resolve_rel_address(
    address: RelAddress,
    len: usize,
    executable: bool,
) -> Result<Option<u32>, String> {
    access_guest_runtime(|runtime| Ok(runtime.resolve_rel_address(address, len, executable)))
}

/// Calls an executable REL location with the same ABI as [`call_registers`].
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - resolves and dispatches within the same runtime borrow.
#[cfg(feature = "guest-memory")]
pub fn call_rel_registers(
    address: RelAddress,
    gprs: &[u32],
    fprs: &[f64],
) -> Result<GuestCallResult, String> {
    access_guest_runtime(|runtime| {
        let addr = runtime
            .resolve_rel_address(address, 4, true)
            .ok_or("REL entry is unavailable or not executable")?;
        runtime.call_registers(addr, gprs, fprs)
    })
}

/// The compiler's null test of a member's address (`addic. rD,rA,offset` /
/// `beq`, the guard around an embedded object's destructor): `base + offset`
/// computed in 32 bits, so it is zero when the sum wraps to 0, as in the
/// original.
///
/// # Original
/// Host-side adapter: the `addic.` and the `beq` after it.
///
/// # Confidence
/// high - one 32-bit add and a compare.
#[inline]
pub fn member_addr_nonzero(base: usize, offset: usize) -> bool {
    (base as u32).wrapping_add(offset as u32) != 0
}

/// Make the caller's saved single available to nested guest prologues.
///
/// # Original
/// An lfs writes the widened single to both lanes of the nonvolatile f31.
///
/// # Confidence
/// high - scoped like in_frame, including restoration during unwinding.
pub(crate) fn with_f31<R>(_value: f32, body: impl FnOnce() -> R) -> R {
    #[cfg(feature = "guest-memory")]
    let _guard = {
        struct Restore([f64; 2]);
        impl Drop for Restore {
            fn drop(&mut self) {
                let _ = access_guest_runtime(|runtime| Ok(runtime.replace_f31(self.0)));
            }
        }
        let wide = f64::from_bits(guest_cpu::fp::single_to_double(_value.to_bits()));
        access_guest_runtime(|runtime| Ok(runtime.replace_f31([wide; 2])))
            .ok()
            .flatten()
            .map(Restore)
    };
    body()
}

/// Runs `body`, the Rust for the original function at `addr`, called from
/// another Rust body: its guest calls then run one original frame lower, as
/// the original's callees did. Only the lockstep checker's shadow uses this
/// (callees that read stack bytes nobody wrote see the same leftovers).
///
/// # Original
/// Host-side adapter: the original's `bl` into `addr` and its prologue.
///
/// # Confidence
/// high - no effect on the game; it only moves the checker's stack.
pub fn in_frame<R>(addr: u32, body: impl FnOnce() -> R) -> R {
    #[cfg(feature = "guest-memory")]
    {
        struct FrameGuard {
            saved: u32,
        }
        impl Drop for FrameGuard {
            fn drop(&mut self) {
                FRAME_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
                let _ = access_guest_runtime(|runtime| {
                    runtime.leave_frame(self.saved);
                    Ok(())
                });
            }
        }
        let depth = FRAME_DEPTH.with(|d| {
            let next = d.get() + 1;
            d.set(next);
            next
        });
        let saved = access_guest_runtime(|runtime| Ok(runtime.enter_frame(addr))).unwrap_or(0);
        let _guard = FrameGuard { saved };
        assert!(
            depth <= MAX_FRAME_DEPTH,
            "Rust body exceeded max recursion depth ({MAX_FRAME_DEPTH}) at 0x{addr:08x}"
        );
        body()
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let _ = addr;
        body()
    }
}

/// The runtime's [`GuestRuntime::frame_base`]: where the original function
/// now running as Rust has its frame, or 0 when that is unknown (no runtime
/// in scope). Touches no memory, so it neither flushes locals nor counts as a
/// guest access.
#[cfg(feature = "guest-memory")]
fn frame_base() -> u32 {
    GUEST_CONTEXT.with(|slot| {
        let Ok(mut active) = slot.try_borrow_mut() else {
            return 0;
        };
        let context = &mut *active;
        let Some(runtime) = context.runtime.as_mut() else {
            return 0;
        };
        context.memory = None;
        // SAFETY: as in `access_guest_runtime`.
        unsafe { runtime.as_mut() }.frame_base()
    })
}

#[cfg(feature = "guest-memory")]
fn access_guest_runtime<T>(
    run: impl FnOnce(&mut dyn GuestRuntime) -> Result<T, String>,
) -> Result<T, String> {
    /// Puts the scope back when the operation returns or unwinds.
    struct Lent<'a>(&'a RefCell<GuestContext>, NonNull<dyn GuestRuntime>);
    impl Drop for Lent<'_> {
        fn drop(&mut self) {
            self.0.replace(GuestContext::runtime(self.1));
        }
    }
    count_access();
    flush_guest_locals();
    let result = GUEST_CONTEXT.with(|slot| {
        let mut active = slot
            .try_borrow_mut()
            .map_err(|_| "guest runtime is already in use")?;
        let Some(runtime) = active.runtime else {
            return Err("guest runtime is not in scope".into());
        };
        // The slot is empty until the operation returns, so nothing can
        // reach the runtime through it meanwhile; a guest call that comes
        // to another body opens that body's own scope in it.
        *active = GuestContext::EMPTY;
        drop(active);
        let mut lent = Lent(slot, runtime);
        // SAFETY: the scope owns the exclusive reference, lent out here alone.
        run(unsafe { lent.1.as_mut() })
    });
    // The guest ran: any local it can see may have changed.
    bump_guest_epoch();
    result
}

#[cfg(feature = "guest-memory")]
fn call_word(addr: usize, gprs: &[u32]) -> u32 {
    // Keep the full ABI at the runtime boundary. The integer helpers
    // only need r3, so avoid passing the other registers on to callers.
    call_registers(addr, gprs, &[])
        .expect("guest call failed")
        .r3
}

/// Reads one byte from a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models the PowerPC byte load used by
/// the reconstructed functions.
///
/// # Safety
/// `addr` must be readable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn read_u8(addr: usize) -> u8 {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, false, Mem::read_u8)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        core::ptr::read_volatile(addr as *const u8)
    }
}

/// Reads a big-endian `u16` from a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC halfword load.
///
/// # Safety
/// `addr..addr+2` must be readable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn read_u16(addr: usize) -> u16 {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, false, Mem::read_u16)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        u16::from_be_bytes([read_u8(addr), read_u8(addr + 1)])
    }
}

/// Reads a big-endian `u32` from a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC word load.
///
/// # Safety
/// `addr..addr+4` must be readable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn read_u32(addr: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, false, Mem::read_u32)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        u32::from_be_bytes([
            read_u8(addr),
            read_u8(addr + 1),
            read_u8(addr + 2),
            read_u8(addr + 3),
        ])
    }
}

/// Reads a big-endian `i32` from a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC signed word load.
///
/// # Safety
/// `addr..addr+4` must be readable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn read_i32(addr: usize) -> i32 {
    read_u32(addr) as i32
}

/// Reads a 32-bit IEEE-754 float from a virtual address (big-endian bits).
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC single-precision load.
///
/// # Safety
/// `addr..addr+4` must be readable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn read_f32(addr: usize) -> f32 {
    f32::from_bits(read_u32(addr))
}

/// Writes a 32-bit IEEE-754 float to a virtual address (big-endian bits).
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC single-precision store.
///
/// # Safety
/// `addr..addr+4` must be writable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn write_f32(addr: usize, value: f32) {
    write_u32(addr, value.to_bits());
}

/// Writes one byte to a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC byte store.
///
/// # Safety
/// `addr` must be writable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn write_u8(addr: usize, value: u8) {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, true, |mem, addr| mem.write_u8(addr, value));
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        core::ptr::write_volatile(addr as *mut u8, value);
    }
}

/// Writes a big-endian `u16` to a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC halfword store.
///
/// # Safety
/// `addr..addr+2` must be writable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn write_u16(addr: usize, value: u16) {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, true, |mem, addr| mem.write_u16(addr, value));
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let b = value.to_be_bytes();
        for (i, byte) in b.iter().enumerate() {
            write_u8(addr + i, *byte);
        }
    }
}

/// Writes a big-endian `u32` to a virtual address.
///
/// # Original
/// Host-side helper; no binary address. Models a PowerPC word store.
///
/// # Safety
/// `addr..addr+4` must be writable in the target's address space.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn write_u32(addr: usize, value: u32) {
    #[cfg(feature = "guest-memory")]
    {
        access_guest_memory(addr, true, |mem, addr| mem.write_u32(addr, value));
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let b = value.to_be_bytes();
        for (i, byte) in b.iter().enumerate() {
            write_u8(addr + i, *byte);
        }
    }
}

/// Writes a signed 32-bit big-endian value.
///
/// # Original
/// Host-side helper; no binary address. Models the PowerPC `stw` store used by
/// the reconstructed code.
///
/// # Safety
/// `addr..addr+4` must be writable in the target's address space.
///
/// # Confidence
/// high - reuses [`write_u32`].
#[inline]
pub unsafe fn write_i32(addr: usize, value: i32) {
    write_u32(addr, value as u32);
}

/// Calls a PowerPC function by absolute address with no arguments.
///
/// # Original
/// Host-side helper; no binary address. Models the PowerPC EABI indirect call
/// used throughout the reconstruction.
///
/// # Safety
/// `addr` must point to a function with this ABI. The direct call path
/// requires a PowerPC target or an ABI-compatible host.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call0(addr: usize) {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[]);
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn() = core::mem::transmute(addr);
        f()
    }
}

/// Calls a PowerPC function with one integer argument.
///
/// # Original
/// Host-side helper; no binary address. The argument is passed in `r3`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call1(addr: usize, a: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn(u32) -> u32 = core::mem::transmute(addr);
        f(a)
    }
}

/// Calls a PowerPC function with two integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in `r3`/`r4`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call2(addr: usize, a: u32, b: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn(u32, u32) -> u32 = core::mem::transmute(addr);
        f(a, b)
    }
}

/// A list iterator call that may pass over nodes rejected by a pure test
/// of N consecutive words. Always check the returned node in the caller.
///
/// # Original
/// Host-side helper for the MEM and NW4R heap searches.
///
/// # Safety
/// Same as calling `call2(next, list, previous)` for each visited node.
/// The test must reject exactly the nodes the caller would pass over.
///
/// # Confidence
/// Only the direct runtime can batch registered, read-only list operations.
#[inline]
pub(crate) unsafe fn list_candidate<const N: usize>(
    next: usize,
    list: u32,
    previous: u32,
    offset: usize,
    miss: impl Fn([u32; N]) -> bool,
) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        let next = u32::try_from(next).expect("guest address is wider than 32 bits");
        let offset = u32::try_from(offset).expect("list field offset exceeds 32 bits");
        let skip = |mem: &Mem, node: u32| {
            let Some(start) = node.checked_add(offset) else {
                return false;
            };
            let Some(bytes) = mem.ram(start, N * 4) else {
                return false;
            };
            let (words, _) = bytes.as_chunks::<4>();
            miss(core::array::from_fn(|i| u32::from_be_bytes(words[i])))
        };
        access_guest_runtime(|runtime| {
            // The scope already charged one iterator call. Each additional
            // miss replaces N reads and the following iterator call.
            let cost = N as u64 + 1;
            let limit = RUNAWAY_LIMIT.saturating_sub(ACCESSES.get()) / cost;
            if let Some((node, skipped)) =
                runtime.scan_list(next, list, previous, limit as u32, &skip)
            {
                let extra = u64::from(skipped) * cost;
                ACCESSES.set(ACCESSES.get() + extra);
                GUEST_EPOCH.set(guest_epoch().wrapping_add(extra));
                return Ok(node);
            }
            runtime
                .call_registers(next, &[list, previous], &[])
                .map(|r| r.r3)
        })
        .expect("guest call failed")
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let _ = (offset, miss);
        call2(next, list, previous)
    }
}

/// Calls a PowerPC function with three integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in `r3`/`r4`/`r5`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call3(addr: usize, a: u32, b: u32, c: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b, c])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn(u32, u32, u32) -> u32 = core::mem::transmute(addr);
        f(a, b, c)
    }
}

/// Calls a PowerPC function with four integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in
/// `r3`/`r4`/`r5`/`r6`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call4(addr: usize, a: u32, b: u32, c: u32, d: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b, c, d])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(addr);
        f(a, b, c, d)
    }
}

/// Calls a PowerPC function with five integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in
/// `r3`..`r7`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call5(addr: usize, a: u32, b: u32, c: u32, d: u32, e: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b, c, d, e])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn(u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(addr);
        f(a, b, c, d, e)
    }
}

/// Calls a PowerPC function with six integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in
/// `r3`..`r8`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call6(addr: usize, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b, c, d, e, f])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let func: extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(addr);
        func(a, b, c, d, e, f)
    }
}

/// Calls a PowerPC function with seven integer arguments.
///
/// # Original
/// Host-side helper; no binary address. Arguments are passed in
/// `r3`..`r9`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call7(addr: usize, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        call_word(addr, &[a, b, c, d, e, f, g])
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let func: extern "C" fn(u32, u32, u32, u32, u32, u32, u32) -> u32 =
            core::mem::transmute(addr);
        func(a, b, c, d, e, f, g)
    }
}

/// Calls a PowerPC function that returns a 64-bit value in `r3:r4`.
///
/// # Original
/// Host-side helper; no binary address. Used for `OSGetTime`-style functions.
///
/// # Safety
/// `addr` must point to a function returning `u64` with this ABI.
///
/// # Confidence
/// high - mechanical wrapper.
#[inline]
pub unsafe fn call_u64(addr: usize) -> u64 {
    #[cfg(feature = "guest-memory")]
    {
        let result = call_registers(addr, &[], &[]).expect("guest call failed");
        (u64::from(result.r3) << 32) | u64::from(result.r4)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let f: extern "C" fn() -> u64 = core::mem::transmute(addr);
        f()
    }
}

// ---------------------------------------------------------------------------
// Locals whose address the game sees
// ---------------------------------------------------------------------------
//
// The original functions keep these on the guest stack and pass their
// address to other guest code. The transcription made them Rust locals, whose
// address means nothing to the guest. A `GuestLocal` gives such a local a
// guest address and keeps the two copies in step.

/// Where `GuestLocal`s live with `guest-memory`: 1 MiB of MEM2 above the
/// game's memory (which ends at 0x93400000), clear of `System::call_guest`'s
/// stack and the portrait at 0x93420000. The body checker ignores it, as it
/// ignores the stacks. Keep in step with `GUEST_LOCALS` in `hle-os`.
pub const GUEST_LOCALS: (u32, u32) = (0x9380_0000, 0x9390_0000);

/// A value that can be stored in guest memory in the guest's byte order.
///
/// `Elem` is what `as_ptr` points to: the element for an array, the value
/// itself for a scalar, so pointer arithmetic keeps its meaning.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - big-endian scalars, arrays element by element.
pub trait GuestPod: Copy + 'static {
    type Elem;
    /// Bytes the value takes in guest memory.
    const SIZE: usize;
    /// # Safety
    /// `addr..addr + SIZE` must be writable guest memory.
    unsafe fn store(&self, addr: usize);
    /// # Safety
    /// `addr..addr + SIZE` must be readable guest memory.
    unsafe fn load(&mut self, addr: usize);
}

macro_rules! guest_pod_scalar {
    ($($t:ty: $size:expr, |$s:ident, $a:ident| $store:expr, |$b:ident| $load:expr;)*) => {$(
        impl GuestPod for $t {
            type Elem = $t;
            const SIZE: usize = $size;
            #[inline]
            unsafe fn store(&self, $a: usize) {
                let $s = *self;
                $store
            }
            #[inline]
            unsafe fn load(&mut self, $b: usize) {
                *self = $load;
            }
        }
    )*};
}

guest_pod_scalar! {
    u8: 1, |v, a| write_u8(a, v), |a| read_u8(a);
    i8: 1, |v, a| write_u8(a, v as u8), |a| read_u8(a) as i8;
    bool: 1, |v, a| write_u8(a, u8::from(v)), |a| read_u8(a) != 0;
    u16: 2, |v, a| write_u16(a, v), |a| read_u16(a);
    i16: 2, |v, a| write_u16(a, v as u16), |a| read_u16(a) as i16;
    u32: 4, |v, a| write_u32(a, v), |a| read_u32(a);
    i32: 4, |v, a| write_u32(a, v as u32), |a| read_u32(a) as i32;
    // Guest words: the transcription keeps addresses in `usize`.
    usize: 4, |v, a| write_u32(a, v as u32), |a| read_u32(a) as usize;
    isize: 4, |v, a| write_u32(a, v as u32), |a| read_u32(a) as i32 as isize;
    f32: 4, |v, a| write_u32(a, v.to_bits()), |a| f32::from_bits(read_u32(a));
    u64: 8, |v, a| { write_u32(a, (v >> 32) as u32); write_u32(a + 4, v as u32) },
        |a| (u64::from(read_u32(a)) << 32) | u64::from(read_u32(a + 4));
    i64: 8, |v, a| { write_u32(a, (v >> 32) as u32); write_u32(a + 4, v as u32) },
        |a| ((u64::from(read_u32(a)) << 32) | u64::from(read_u32(a + 4))) as i64;
    f64: 8, |v, a| { let b = v.to_bits(); write_u32(a, (b >> 32) as u32); write_u32(a + 4, b as u32) },
        |a| f64::from_bits((u64::from(read_u32(a)) << 32) | u64::from(read_u32(a + 4)));
}

// The first word uses the normal access path to acquire the memory loan.
// Only plain RAM can combine the remaining writes without losing observers.
#[cfg(feature = "guest-memory")]
fn store_word_tail<T: Copy>(addr: usize, tail: &[T], encode: impl Fn(T) -> [u8; 4]) -> bool {
    let Ok(start) = u32::try_from(addr) else {
        return false;
    };
    let used = ACCESSES.get();
    let count = tail.len() as u64;
    if HAS_DIRTY_LOCALS.get() || count > RUNAWAY_LIMIT.saturating_sub(used) {
        return false;
    }
    GUEST_CONTEXT.with(|slot| {
        let mut context = slot.borrow_mut();
        // Reacquiring memory can poll the runtime or switch banks.
        if context.memory.is_none() {
            return false;
        }
        let mem = context.memory();
        let len = tail.len() * 4;
        if !mem.is_untracked_ram_range(start, len + 4) {
            return false;
        }
        let Some(dst) = mem.ram_mut(start + 4, len) else {
            return false;
        };
        for (out, &word) in dst.as_chunks_mut::<4>().0.iter_mut().zip(tail) {
            *out = encode(word);
        }
        ACCESSES.set(used + count);
        GUEST_EPOCH.set(guest_epoch().wrapping_add(count));
        true
    })
}

impl<E: GuestPod, const N: usize> GuestPod for [E; N] {
    type Elem = E;
    const SIZE: usize = E::SIZE * N;
    #[inline]
    unsafe fn store(&self, addr: usize) {
        for (i, e) in self.iter().enumerate() {
            e.store(addr + i * E::SIZE);
            #[cfg(feature = "guest-memory")]
            if N >= 12 && E::SIZE == 4 && i == 0 {
                // Other four-byte GuestPod types can have custom encodings.
                let values: &dyn core::any::Any = self;
                let done = if let Some(words) = values.downcast_ref::<[u32; N]>() {
                    store_word_tail(addr, &words[1..], u32::to_be_bytes)
                } else if let Some(words) = values.downcast_ref::<[f32; N]>() {
                    store_word_tail(addr, &words[1..], f32::to_be_bytes)
                } else {
                    false
                };
                if done {
                    return;
                }
            }
        }
    }
    #[inline]
    unsafe fn load(&mut self, addr: usize) {
        for (i, e) in self.iter_mut().enumerate() {
            e.load(addr + i * E::SIZE);
        }
    }
}

#[cfg(feature = "guest-memory")]
const NOT_IN_FRAME: u32 = u32::MAX;
#[cfg(feature = "guest-memory")]
const LOCAL_HOST: u8 = 0; // the Rust copy is current
#[cfg(feature = "guest-memory")]
const LOCAL_GUEST: u8 = 1; // the guest copy is current (the Rust one may lag)

#[cfg(feature = "guest-memory")]
trait DirtyLocal {
    /// # Safety
    /// The local must still be alive and where it was registered.
    unsafe fn flush(&self);
    /// The guest range the local occupies, `start..end`.
    fn span(&self) -> (u32, u32);
}

#[cfg(feature = "guest-memory")]
struct LocalArena {
    top: u32,
    live: u32,
    spans: std::vec::Vec<(u32, u32)>,
}

#[cfg(feature = "guest-memory")]
std::thread_local! {
    /// Bumped whenever the guest may have written memory (a guest call or a
    /// platform store), so a `GuestLocal` re-reads only when it must.
    static GUEST_EPOCH: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    /// Locals the Rust code changed after handing out their address: they
    /// are written back before the guest next sees memory.
    static DIRTY_LOCALS: RefCell<std::vec::Vec<(*const (), *const dyn DirtyLocal)>> =
        const { RefCell::new(std::vec::Vec::new()) };
    // Most loads and stores have no locals to flush. Avoid borrowing the
    // thread-local vector on that path, including during a recursive store.
    static HAS_DIRTY_LOCALS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    static LOCAL_ARENA: RefCell<LocalArena> =
        const { RefCell::new(LocalArena { top: GUEST_LOCALS.0, live: 0, spans: std::vec::Vec::new() }) };
}

#[cfg(feature = "guest-memory")]
#[inline(always)]
fn bump_guest_epoch() {
    GUEST_EPOCH.with(|e| e.set(e.get().wrapping_add(1)));
}

#[cfg(feature = "guest-memory")]
pub(crate) fn guest_epoch() -> u64 {
    GUEST_EPOCH.with(|e| e.get())
}

#[cfg(feature = "guest-memory")]
#[inline]
fn flush_guest_locals() {
    if !HAS_DIRTY_LOCALS.replace(false) {
        return;
    }
    let dirty = DIRTY_LOCALS.with(|d| d.take());
    for (_, local) in dirty {
        // SAFETY: a local leaves the list when it is dropped.
        unsafe { (*local).flush() };
    }
}

/// Writes back the dirty locals that a platform load or store at `addr` touches
/// (at most 8 bytes). The others stay dirty, because the Rust code may still
/// hold the `&mut` it is filling one through, as in
/// `for slot in local.iter_mut() { *slot = read_u32(..) }`: written back here,
/// its later elements would never reach the guest.
#[cfg(feature = "guest-memory")]
#[inline]
fn flush_touched_locals(addr: u32) {
    if !HAS_DIRTY_LOCALS.get() {
        return;
    }
    flush_overlapping_locals(addr);
}

#[cfg(feature = "guest-memory")]
#[cold]
#[inline(never)]
fn flush_overlapping_locals(addr: u32) {
    // `flush` stores through the platform, which comes back here: take one
    // local out at a time and release the list before writing it.
    while let Some((_, local)) = DIRTY_LOCALS.with(|d| {
        let mut d = d.borrow_mut();
        let i = d.iter().position(|&(_, local)| {
            // SAFETY: a local leaves the list when it is dropped.
            let (start, end) = unsafe { &*local }.span();
            addr < end && addr.saturating_add(8) > start
        })?;
        let removed = d.swap_remove(i);
        HAS_DIRTY_LOCALS.set(!d.is_empty());
        Some(removed)
    }) {
        // SAFETY: as above.
        unsafe { (*local).flush() };
    }
}

/// A local of an original function whose address the game is given.
///
/// It derefs to the value. `as_ptr`/`as_mut_ptr` return its address: with
/// `guest-memory` a guest address in [`GUEST_LOCALS`], where the value is
/// written in the guest's byte order; without it the host address, as
/// before. Reads through the deref pick up what the guest wrote since; a
/// write through the deref reaches guest memory before the guest next
/// runs or a platform helper next touches the local's bytes.
///
/// Do not move a `GuestLocal` after handing out its address (the rewrite
/// never does: values are copied out with `*`).
///
/// # Original
/// Host-side adapter: the original's stack slots.
///
/// # Confidence
/// high - every access syncs through the platform helpers.
pub struct GuestLocal<T: GuestPod> {
    value: core::cell::UnsafeCell<T>,
    #[cfg(feature = "guest-memory")]
    addr: core::cell::Cell<u32>,
    /// [`GuestLocal::at_frame`]'s offset from the original's `r1`, or
    /// [`NOT_IN_FRAME`] for a local in [`GUEST_LOCALS`].
    #[cfg(feature = "guest-memory")]
    frame_offset: u32,
    /// [`GuestLocal::at_frame_unwritten`]: adopt the slot's bytes until a
    /// Rust write or the first export takes ownership of them.
    #[cfg(feature = "guest-memory")]
    keep_slot: core::cell::Cell<bool>,
    #[cfg(feature = "guest-memory")]
    state: core::cell::Cell<u8>,
    #[cfg(feature = "guest-memory")]
    epoch: core::cell::Cell<u64>,
}

impl<T: GuestPod> GuestLocal<T> {
    /// Wraps `value`; no guest memory is taken until its address is.
    #[inline]
    pub const fn new(value: T) -> Self {
        GuestLocal {
            value: core::cell::UnsafeCell::new(value),
            #[cfg(feature = "guest-memory")]
            addr: core::cell::Cell::new(0),
            #[cfg(feature = "guest-memory")]
            frame_offset: NOT_IN_FRAME,
            #[cfg(feature = "guest-memory")]
            keep_slot: core::cell::Cell::new(false),
            #[cfg(feature = "guest-memory")]
            state: core::cell::Cell::new(LOCAL_HOST),
            #[cfg(feature = "guest-memory")]
            epoch: core::cell::Cell::new(0),
        }
    }

    /// Wraps `value` for the original's stack slot at `r1 + offset`, where
    /// `r1` is the original function's own frame (its entry `sp` minus its
    /// `stwu` size). Callees then see the same addresses as in the original,
    /// and the same leftovers in the bytes around it that nobody writes.
    /// Without a known frame (no runtime, or no `guest-memory`) it is a
    /// plain [`GuestLocal::new`].
    ///
    /// # Original
    /// Host-side adapter: the original's stack slot itself.
    ///
    /// # Confidence
    /// high - the frame comes from the runtime ([`GuestRuntime::frame_base`]).
    pub const fn at_frame(offset: u32, value: T) -> Self {
        let mut local = Self::new(value);
        #[cfg(feature = "guest-memory")]
        {
            local.frame_offset = offset;
        }
        #[cfg(not(feature = "guest-memory"))]
        let _ = offset;
        local
    }

    /// [`GuestLocal::at_frame`] for a slot the original does not initialise
    /// (an object its constructor fills): the bytes already there are kept
    /// and read back, instead of being overwritten with `placeholder`.
    /// `placeholder` is used only where there is no known frame.
    ///
    /// # Original
    /// Host-side adapter: the original's uninitialised stack slot.
    ///
    /// # Confidence
    /// high - see [`GuestLocal::at_frame`].
    pub const fn at_frame_unwritten(offset: u32, placeholder: T) -> Self {
        let mut local = Self::at_frame(offset, placeholder);
        #[cfg(feature = "guest-memory")]
        {
            local.keep_slot = core::cell::Cell::new(true);
        }
        local
    }

    /// The address the game is given (see the type's docs).
    ///
    /// # Original
    /// Host-side adapter: the address of the original's stack slot.
    ///
    /// # Confidence
    /// high - see [`GuestLocal`].
    #[inline]
    pub fn as_ptr(&self) -> *const T::Elem {
        self.as_mut_ptr()
    }

    /// The address the game is given (see the type's docs).
    ///
    /// # Original
    /// Host-side adapter: the address of the original's stack slot.
    ///
    /// # Confidence
    /// high - see [`GuestLocal`].
    #[inline]
    pub fn as_mut_ptr(&self) -> *mut T::Elem {
        #[cfg(feature = "guest-memory")]
        {
            self.export() as *mut T::Elem
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            self.value.get() as *mut T::Elem
        }
    }

    /// The address of element `index`'s first item: what `a[index].as_ptr()`
    /// (a row of a 2-D array) or `a[index..].as_ptr()` gave on the host array.
    ///
    /// # Original
    /// Host-side adapter: an address inside the original's stack slot.
    ///
    /// # Confidence
    /// high - element size from [`GuestPod::SIZE`].
    #[inline]
    pub fn elem_ptr(&self, index: usize) -> *mut <T::Elem as GuestPod>::Elem
    where
        T::Elem: GuestPod,
    {
        #[cfg(feature = "guest-memory")]
        {
            (self.export() + index * <T::Elem as GuestPod>::SIZE) as *mut _
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            // SAFETY: pointer arithmetic only; callers index within the array.
            unsafe { (self.value.get() as *mut T::Elem).add(index) as *mut _ }
        }
    }

    #[cfg(feature = "guest-memory")]
    fn export(&self) -> usize {
        if self.addr.get() == 0 && self.frame_offset != NOT_IN_FRAME {
            let base = frame_base();
            if base != 0 {
                self.addr.set(base.wrapping_add(self.frame_offset));
                if self.keep_slot.get() && self.state.get() == LOCAL_HOST {
                    // Nothing written yet: take the slot as it is (read back
                    // on the next deref, as the epoch differs).
                    self.keep_slot.set(false);
                    self.state.set(LOCAL_GUEST);
                    self.epoch.set(guest_epoch().wrapping_sub(1));
                }
            }
        }
        if self.addr.get() == 0 {
            let addr = LOCAL_ARENA.with(|arena| {
                let mut arena = arena.borrow_mut();
                let at = arena.top.next_multiple_of(16);
                let end = at as usize + T::SIZE.max(1);
                assert!(end <= GUEST_LOCALS.1 as usize, "guest locals area is full");
                arena.top = end as u32;
                arena.live += 1;
                arena.spans.push((at, end as u32));
                at
            });
            self.addr.set(addr);
        }
        if self.state.get() == LOCAL_HOST {
            self.forget_dirty();
            // SAFETY: the slot is ours and inside guest RAM.
            unsafe { (*self.value.get()).store(self.addr.get() as usize) };
            self.state.set(LOCAL_GUEST);
            self.epoch.set(guest_epoch());
        }
        self.addr.get() as usize
    }

    #[cfg(feature = "guest-memory")]
    fn pull(&self) {
        if self.keep_slot.get() && self.addr.get() == 0 && self.frame_offset != NOT_IN_FRAME {
            let base = frame_base();
            if base != 0 {
                // SAFETY: no reference into the value outlives a deref.
                unsafe { (*self.value.get()).load(base.wrapping_add(self.frame_offset) as usize) };
            }
            return;
        }
        if self.state.get() == LOCAL_GUEST && self.epoch.get() != guest_epoch() {
            // SAFETY: no reference into the value outlives a deref.
            unsafe { (*self.value.get()).load(self.addr.get() as usize) };
            self.epoch.set(guest_epoch());
        }
    }

    #[cfg(feature = "guest-memory")]
    fn forget_dirty(&self) {
        let me = self as *const Self as *const ();
        DIRTY_LOCALS.with(|d| {
            let mut d = d.borrow_mut();
            d.retain(|&(id, _)| id != me);
            HAS_DIRTY_LOCALS.set(!d.is_empty());
        });
    }
}

#[cfg(feature = "guest-memory")]
impl<T: GuestPod> DirtyLocal for GuestLocal<T> {
    unsafe fn flush(&self) {
        (*self.value.get()).store(self.addr.get() as usize);
        self.state.set(LOCAL_GUEST);
        self.epoch.set(guest_epoch());
    }

    fn span(&self) -> (u32, u32) {
        let start = self.addr.get();
        (start, start + T::SIZE as u32)
    }
}

impl<T: GuestPod> core::ops::Deref for GuestLocal<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        #[cfg(feature = "guest-memory")]
        self.pull();
        // SAFETY: syncs happen only inside these methods.
        unsafe { &*self.value.get() }
    }
}

impl<T: GuestPod> core::ops::DerefMut for GuestLocal<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        #[cfg(feature = "guest-memory")]
        {
            self.pull();
            self.keep_slot.set(false);
            if self.addr.get() != 0 && self.state.get() == LOCAL_GUEST {
                self.state.set(LOCAL_HOST);
                let me = self as *const Self;
                DIRTY_LOCALS.with(|d| {
                    d.borrow_mut().push((me as *const (), me as *const dyn DirtyLocal));
                    HAS_DIRTY_LOCALS.set(true);
                });
            }
        }
        self.value.get_mut()
    }
}

impl<T: GuestPod> Drop for GuestLocal<T> {
    fn drop(&mut self) {
        #[cfg(feature = "guest-memory")]
        if self.addr.get() != 0 {
            self.forget_dirty();
            if !(GUEST_LOCALS.0..GUEST_LOCALS.1).contains(&self.addr.get()) {
                // A stack slot (`at_frame`): not the arena's to reclaim.
                return;
            }
            LOCAL_ARENA.with(|arena| {
                let mut arena = arena.borrow_mut();
                arena.live -= 1;
                let start = self.addr.get();
                if let Some(pos) = arena.spans.iter().rposition(|&(s, _)| s == start) {
                    arena.spans.swap_remove(pos);
                }
                arena.top = arena
                    .spans
                    .iter()
                    .map(|&(_, end)| end)
                    .max()
                    .unwrap_or(GUEST_LOCALS.0);
            });
        }
    }
}

/// One argument as the PowerPC EABI passes it: a word in the next GPR, a
/// 64-bit value in an aligned GPR pair, or a float widened into the next FPR.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuestSlot {
    Word(u32),
    Pair(u64),
    Float(f64),
}

/// A Rust argument type that a guest function receives in registers.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - the EABI's integer, pair and float classes.
pub trait GuestArg {
    fn slot(self) -> GuestSlot;
}

macro_rules! guest_word_arg {
    ($($t:ty => |$v:ident| $e:expr),* $(,)?) => {$(
        impl GuestArg for $t {
            #[inline]
            fn slot(self) -> GuestSlot {
                let $v = self;
                GuestSlot::Word($e)
            }
        }
    )*};
}

guest_word_arg! {
    u32 => |v| v,
    i32 => |v| v as u32,
    u16 => |v| u32::from(v),
    i16 => |v| v as i32 as u32,
    u8 => |v| u32::from(v),
    i8 => |v| v as i32 as u32,
    bool => |v| u32::from(v),
    usize => |v| u32::try_from(v).expect("guest call argument is wider than 32 bits"),
}

impl GuestArg for u64 {
    #[inline]
    fn slot(self) -> GuestSlot {
        GuestSlot::Pair(self)
    }
}

impl GuestArg for f32 {
    #[inline]
    fn slot(self) -> GuestSlot {
        let bits = self.to_bits();
        let f64_val = if (bits & 0x7f80_0000) == 0x7f80_0000 && (bits & 0x007f_ffff) != 0 {
            let sign = u64::from(bits >> 31) << 63;
            let frac = u64::from(bits & 0x007f_ffff) << 29;
            f64::from_bits(sign | 0x7ff0_0000_0000_0000 | frac)
        } else {
            f64::from(self)
        };
        GuestSlot::Float(f64_val)
    }
}

impl GuestArg for f64 {
    #[inline]
    fn slot(self) -> GuestSlot {
        GuestSlot::Float(self)
    }
}

/// Whether `addr` is null or inside guest RAM (MEM1, MEM2, their uncached
/// mirrors, or the locked cache), so it can be handed to the guest as is.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - the Wii's RAM map.
pub fn is_guest_pointer(addr: usize) -> bool {
    const RANGES: [(usize, usize); 5] = [
        (0x8000_0000, 0x8180_0000),
        (0x9000_0000, 0x9400_0000),
        (0xC000_0000, 0xC180_0000),
        (0xD000_0000, 0xD400_0000),
        (0xE000_0000, 0xE000_4000),
    ];
    addr == 0 || RANGES.iter().any(|&(lo, hi)| (lo..hi).contains(&addr))
}

fn pointer_slot(addr: usize) -> GuestSlot {
    // A host pointer (usually `&mut local`) means nothing to the guest. Such a
    // call needs `call_registers_with_scratch`; stop here instead of letting
    // the guest write through a truncated host address.
    assert!(
        is_guest_pointer(addr),
        "host pointer {addr:#x} passed to a guest call (needs call_registers_with_scratch)"
    );
    GuestSlot::Word(addr as u32)
}

impl<T> GuestArg for *mut T {
    #[inline]
    fn slot(self) -> GuestSlot {
        pointer_slot(self as usize)
    }
}

impl<T> GuestArg for *const T {
    #[inline]
    fn slot(self) -> GuestSlot {
        pointer_slot(self as usize)
    }
}

/// A Rust return type read back from `r3`, `r3:r4` or `f1`.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - the EABI's return registers.
pub trait GuestRet {
    fn from_registers(r3: u32, r4: u32, f1: f64) -> Self;
}

macro_rules! guest_ret {
    ($($t:ty => |$r3:ident, $r4:ident, $f1:ident| $e:expr),* $(,)?) => {$(
        impl GuestRet for $t {
            #[inline]
            fn from_registers($r3: u32, $r4: u32, $f1: f64) -> Self {
                let _ = ($r3, $r4, $f1);
                $e
            }
        }
    )*};
}

guest_ret! {
    () => |r3, r4, f1| (),
    u32 => |r3, r4, f1| r3,
    i32 => |r3, r4, f1| r3 as i32,
    u16 => |r3, r4, f1| r3 as u16,
    i16 => |r3, r4, f1| r3 as i16,
    u8 => |r3, r4, f1| r3 as u8,
    i8 => |r3, r4, f1| r3 as i8,
    bool => |r3, r4, f1| r3 as u8 != 0,
    usize => |r3, r4, f1| r3 as usize,
    u64 => |r3, r4, f1| (u64::from(r3) << 32) | u64::from(r4),
    f32 => |r3, r4, f1| f1 as f32,
    f64 => |r3, r4, f1| f1,
}

/// Bytes of outgoing stack arguments a [`guest_call`] can lay out.
pub const GUEST_CALL_STACK_BYTES: usize = 64;

/// The registers and stack words for one call, laid out per the EABI.
#[derive(Debug, PartialEq)]
pub struct GuestArgs {
    pub gprs: [u32; 8],
    pub gpr_count: usize,
    pub fprs: [f64; 8],
    pub fpr_count: usize,
    /// Big-endian bytes from `r1 + 8`.
    pub stack: [u8; GUEST_CALL_STACK_BYTES],
    pub stack_len: usize,
}

impl GuestArgs {
    /// Lays out `slots` in order. Integers past `r10` go to the stack (pairs
    /// 8-aligned, and a pair never splits across `r10`); more than eight
    /// floats panics, since no caller needs them.
    ///
    /// # Original
    /// Host-side adapter with no guest address.
    ///
    /// # Confidence
    /// high - the EABI's argument rules; see the tests below.
    pub fn layout(slots: &[GuestSlot]) -> Self {
        let mut args = GuestArgs {
            gprs: [0; 8],
            gpr_count: 0,
            fprs: [0.0; 8],
            fpr_count: 0,
            stack: [0; GUEST_CALL_STACK_BYTES],
            stack_len: 0,
        };
        for slot in slots {
            match *slot {
                GuestSlot::Word(word) if args.gpr_count < 8 => {
                    args.gprs[args.gpr_count] = word;
                    args.gpr_count += 1;
                }
                GuestSlot::Word(word) => args.push_stack(&word.to_be_bytes(), 4),
                GuestSlot::Pair(pair) => {
                    args.gpr_count += args.gpr_count & 1;
                    if args.gpr_count < 8 {
                        args.gprs[args.gpr_count] = (pair >> 32) as u32;
                        args.gprs[args.gpr_count + 1] = pair as u32;
                        args.gpr_count += 2;
                    } else {
                        args.gpr_count = 8;
                        args.push_stack(&pair.to_be_bytes(), 8);
                    }
                }
                GuestSlot::Float(value) => {
                    assert!(args.fpr_count < 8, "guest call has more than eight float arguments");
                    args.fprs[args.fpr_count] = value;
                    args.fpr_count += 1;
                }
            }
        }
        args
    }

    fn push_stack(&mut self, bytes: &[u8], align: usize) {
        let at = self.stack_len.next_multiple_of(align);
        let end = at + bytes.len();
        assert!(end <= GUEST_CALL_STACK_BYTES, "guest call stack arguments overflow");
        self.stack[at..end].copy_from_slice(bytes);
        self.stack_len = end;
    }
}

#[cfg(feature = "guest-memory")]
fn register_words(slots: &[GuestSlot]) -> Option<[u32; 8]> {
    let mut gprs = [0; 8];
    for (reg, slot) in gprs.get_mut(..slots.len())?.iter_mut().zip(slots) {
        let GuestSlot::Word(word) = *slot else {
            return None;
        };
        *reg = word;
    }
    Some(gprs)
}

/// Calls the guest function at `addr` with typed arguments, for
/// [`guest_fn!`]. Panics if the call fails, like the legacy helpers.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - forwards to [`call_registers`] or, with stack arguments,
/// [`call_frame_with_scratch`].
#[cfg(feature = "guest-memory")]
pub fn guest_call<R: GuestRet>(addr: usize, slots: &[GuestSlot]) -> R {
    // Skip the full layout for words through r10. Keep one call_registers
    // site so the runtime checks can still inline for mixed arguments.
    let registers = register_words(slots);
    let args;
    let (gprs, fprs, stack) = if let Some(words) = &registers {
        (&words[..slots.len()], &[][..], &[][..])
    } else {
        args = GuestArgs::layout(slots);
        (
            &args.gprs[..args.gpr_count],
            &args.fprs[..args.fpr_count],
            &args.stack[..args.stack_len.next_multiple_of(4)],
        )
    };
    let result = if stack.is_empty() {
        call_registers(addr, gprs, fprs)
    } else {
        let mut words = [GuestWord::Immediate(0); 8];
        for (word, &value) in words.iter_mut().zip(gprs) {
            *word = GuestWord::Immediate(value);
        }
        call_frame_with_scratch(addr, &words[..gprs.len()], fprs, stack, &mut [])
    };
    let result = result.unwrap_or_else(|error| panic!("guest call to {addr:#010x} failed: {error}"));
    R::from_registers(result.r3, result.r4, result.f1)
}

/// A callable for the guest function at `addr` with the given `fn` type:
/// `let f = platform::guest_fn!(addr, fn(u32, f32) -> u32); f(this, x)`.
///
/// With `guest-memory` it is a closure that runs the function on the guest
/// CPU through [`guest_call`]. Without it, it is the legacy host function
/// pointer (a transmute of `addr`), unchanged.
///
/// # Original
/// Host-side adapter with no guest address.
///
/// # Confidence
/// high - mechanical; [`GuestArgs::layout`] carries the ABI.
macro_rules! guest_fn {
    ($addr:expr, fn($($t:ty),* $(,)?) $(-> $r:ty)?) => {
        $crate::platform::guest_fn!(
            @build $addr; [$($t),*]; []; [p0 p1 p2 p3 p4 p5 p6 p7 p8 p9 p10 p11 p12 p13 p14 p15]; $($r)?
        )
    };
    (@build $addr:expr; [$t:ty $(, $rest:ty)*]; [$($done:tt)*]; [$n:ident $($names:ident)*]; $($r:ty)?) => {
        $crate::platform::guest_fn!(
            @build $addr; [$($rest),*]; [$($done)* ($n: $t)]; [$($names)*]; $($r)?
        )
    };
    (@build $addr:expr; []; [$(($n:ident: $t:ty))*]; [$($unused:ident)*]; $($r:ty)?) => {{
        let addr: usize = ($addr) as usize;
        #[cfg(feature = "guest-memory")]
        let function = move |$($n: $t),*| -> $crate::platform::guest_fn!(@ret $($r)?) {
            $crate::platform::guest_call(
                addr,
                &[$($crate::platform::GuestArg::slot($n)),*],
            )
        };
        #[cfg(not(feature = "guest-memory"))]
        #[allow(unused_unsafe)]
        let function = unsafe {
            core::mem::transmute::<usize, extern "C" fn($($t),*) $(-> $r)?>(addr)
        };
        function
    }};
    (@ret) => { () };
    (@ret $r:ty) => { $r };
}
pub(crate) use guest_fn;

#[cfg(test)]
mod guest_args_tests {
    use super::*;

    #[test]
    fn words_pairs_and_floats_take_their_own_registers() {
        let args = GuestArgs::layout(&[
            1u32.slot(),
            0x1122_3344_5566_7788u64.slot(),
            2.5f32.slot(),
            (-1i16).slot(),
            7.0f64.slot(),
        ]);
        // r3 = 1, r4 skipped so the pair is r5:r6, then r7.
        assert_eq!(&args.gprs[..args.gpr_count], &[1, 0, 0x1122_3344, 0x5566_7788, 0xFFFF_FFFF]);
        assert_eq!(&args.fprs[..args.fpr_count], &[2.5, 7.0]);
        assert_eq!(args.stack_len, 0);
    }

    #[test]
    fn words_past_r10_go_to_the_stack_in_order() {
        let slots: [GuestSlot; 10] = core::array::from_fn(|i| (i as u32 + 1).slot());
        let args = GuestArgs::layout(&slots);
        assert_eq!(args.gprs, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(&args.stack[..args.stack_len], &[0, 0, 0, 9, 0, 0, 0, 10]);
    }

    #[test]
    fn a_pair_never_splits_across_r10() {
        let mut slots = [GuestSlot::Word(0); 8];
        for (i, slot) in slots.iter_mut().enumerate().take(7) {
            *slot = (i as u32).slot();
        }
        slots[7] = 0x0102_0304_0506_0708u64.slot();
        let args = GuestArgs::layout(&slots);
        assert_eq!(args.gpr_count, 8);
        assert_eq!(&args.stack[..args.stack_len], &[1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn host_pointers_are_refused() {
        assert_eq!((0x8040_0000usize as *mut u32).slot(), GuestSlot::Word(0x8040_0000));
        assert_eq!(core::ptr::null::<u8>().slot(), GuestSlot::Word(0));
        let mut local = 0u32;
        let host = &mut local as *mut u32;
        if !is_guest_pointer(host as usize) {
            extern crate std;
            assert!(std::panic::catch_unwind(|| host.slot()).is_err());
        }
    }

    #[test]
    fn returns_come_from_r3_r4_and_f1() {
        assert_eq!(u64::from_registers(1, 2, 0.0), 0x1_0000_0002);
        assert_eq!(i16::from_registers(0xFFFF, 0, 0.0), -1);
        assert_eq!(f32::from_registers(0, 0, 0.5), 0.5);
    }
}

#[cfg(all(test, feature = "guest-memory"))]
mod tests {
    use super::*;
    use guest_mem::{Mmio, NullMmio};
    use std::boxed::Box;

    // Model an lfs without a host float cast, which can canonicalize NaNs
    // at compile time before the arithmetic helper even sees its input.
    fn loaded_single(bits: u32) -> f64 {
        let wide = guest_cpu::fp::single_to_double(bits);
        assert_eq!(guest_cpu::fp::double_to_single(wide), bits);
        f64::from_bits(wide)
    }

    #[test]
    fn paired_payload_priority_and_invalid_product() {
        let a = loaded_single(0x7fe3_fb78);
        let c = loaded_single(0xffff_ff80);
        let b = loaded_single(0xffff_ff81);
        assert_eq!(fmadds(a, c, b).to_bits(), 0x7fe3_fb78);
        assert_eq!(fmadds(1.0, c, b).to_bits(), 0xffff_ff80);
        assert_eq!(fmuls(1.0, c).to_bits(), 0xffff_ff80);
        assert_eq!(fmuls(f64::INFINITY, 0.0).to_bits(), 0xffc0_0000);
    }

    #[test]
    fn opposite_nan_signs_survive_paired_arithmetic() {
        let neg = loaded_single(0xffff_ffff);
        let pos = loaded_single(0x7fc0_0123);
        assert_eq!(fmuls(neg, pos).to_bits(), 0xffff_ffff);
        assert_eq!(fadds(pos, neg).to_bits(), 0x7fc0_0123);
        assert_eq!(fsubs(neg, pos).to_bits(), 0xffff_ffff);
        assert_eq!(fmsubs(2.0, 3.0, neg).to_bits(), 0xffff_ffff);
        assert_eq!(fnmsubs(2.0, 3.0, neg).to_bits(), 0x7fff_ffff);
        assert_eq!(fnmsubs(2.0, 3.0, 7.0), 1.0);
    }

    struct TestRuntime(Mem);

    #[test]
    fn access_limit_stops_the_next_store_and_allows_frame_cleanup() {
        let mut outer = TestRuntime(Mem::new(Box::new(NullMmio)));
        let mut inner = TestRuntime(Mem::new(Box::new(NullMmio)));
        let at = 0x8000_0100;
        with_guest_runtime(&mut outer, || {
            ACCESSES.set(RUNAWAY_LIMIT - 1);
            let fault = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                with_guest_runtime(&mut inner, || {
                    assert_eq!(ACCESSES.get(), 0);
                    ACCESSES.set(RUNAWAY_LIMIT - 2);
                    in_frame(0x8000_2000, || unsafe {
                        write_u32(at, 42);
                        assert_eq!(ACCESSES.get(), RUNAWAY_LIMIT);
                        write_u32(at, 43);
                    });
                });
            }))
            .unwrap_err();
            let message = fault.downcast_ref::<String>().unwrap();
            assert!(message.contains("Rust body ran away"));
            assert_eq!(inner.0.read_u32(at as u32), Ok(42));
            assert_eq!(FRAME_DEPTH.get(), 0);
            assert_eq!(ACCESSES.get(), RUNAWAY_LIMIT - 1);
            unsafe { write_u32(at, 17) };
            assert_eq!(ACCESSES.get(), RUNAWAY_LIMIT);
        });
        assert_eq!(outer.0.read_u32(at as u32), Ok(17));
    }

    #[test]
    fn access_limit_stops_a_read_before_flushing_a_dirty_local() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        let slot = with_guest_runtime(&mut runtime, || {
            let mut local = GuestLocal::new(1u32);
            let slot = local.as_mut_ptr() as usize;
            *local = 2;
            let epoch = guest_epoch();
            ACCESSES.set(RUNAWAY_LIMIT);
            let fault =
                std::panic::catch_unwind(|| access_guest_memory(slot, false, Mem::read_u32))
                    .unwrap_err();
            let message = fault.downcast_ref::<String>().unwrap();
            assert!(message.contains("Rust body ran away"));
            assert_eq!(ACCESSES.get(), RUNAWAY_LIMIT);
            assert_eq!(guest_epoch(), epoch);
            assert!(HAS_DIRTY_LOCALS.get());
            slot
        });
        assert_eq!(runtime.0.read_u32(slot as u32), Ok(1));
    }

    #[test]
    fn guest_memory_is_unavailable_during_a_runtime_loan_and_after_exit() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        let at = 0x8000_0100;
        let check_empty = || {
            assert_eq!(frame_base(), 0);
            assert!(call_registers(0x8000_2000, &[], &[]).is_err());
            let fault = std::panic::catch_unwind(|| unsafe { read_u32(at) }).unwrap_err();
            let message = fault
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| fault.downcast_ref::<&str>().copied());
            assert_eq!(message, Some("guest memory is not in scope"));
        };
        with_guest_runtime(&mut runtime, || {
            unsafe { write_u32(at, 17) };
            access_guest_runtime(|_| {
                check_empty();
                Ok(())
            })
            .unwrap();
            assert_eq!(unsafe { read_u32(at) }, 17);
        });
        check_empty();
    }

    #[test]
    fn memory_loans_end_before_runtime_reentry_and_unwind() {
        struct Switching {
            ram: [Mem; 2],
            index: usize,
            accesses: usize,
        }

        impl GuestRuntime for Switching {
            fn memory(&mut self) -> &mut Mem {
                self.accesses += 1;
                &mut self.ram[self.index]
            }

            fn memory_for_access(&mut self) -> (&mut Mem, bool) {
                let reuse = self.index == 0;
                (self.memory(), reuse)
            }

            fn frame_base(&mut self) -> u32 {
                self.index ^= 1;
                0
            }

            fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
                None
            }

            fn call_registers(
                &mut self,
                _: u32,
                _: &[u32],
                _: &[f64],
            ) -> Result<GuestCallResult, String> {
                self.index ^= 1;
                panic!("unwind after switching banks")
            }

            fn call_frame_with_scratch(
                &mut self,
                _: u32,
                _: &[GuestWord],
                _: &[f64],
                _: &[u8],
                _: &mut [u8],
            ) -> Result<GuestCallResult, String> {
                unreachable!()
            }
        }

        let mut runtime = Switching {
            ram: core::array::from_fn(|_| Mem::new(Box::new(NullMmio))),
            index: 0,
            accesses: 0,
        };
        with_guest_runtime(&mut runtime, || unsafe {
            let at = 0x8000_1000;
            write_u32(at, 17);
            assert_eq!(read_u32(at), 17);
            frame_base();
            write_u32(at, 42);
            assert_eq!(read_u32(at), 42);
            frame_base();
            assert_eq!(read_u32(at), 17);
            let result = std::panic::catch_unwind(|| call_registers(0x8000_2000, &[], &[]));
            assert!(result.is_err());
            assert_eq!(read_u32(at), 42);
        });
        assert_eq!(runtime.accesses, 5);
    }

    impl GuestRuntime for TestRuntime {
        fn memory(&mut self) -> &mut Mem {
            &mut self.0
        }

        fn resolve_rel_address(
            &self,
            address: RelAddress,
            len: usize,
            executable: bool,
        ) -> Option<u32> {
            match (
                address.module,
                address.section,
                address.offset,
                len,
                executable,
            ) {
                (7, 1, 0, 4, true) => Some(0x8000_2000),
                (7, 3, 0, 1, false) => Some(0x9000_1000),
                _ => None,
            }
        }

        fn call_registers(
            &mut self,
            addr: u32,
            gprs: &[u32],
            fprs: &[f64],
        ) -> Result<GuestCallResult, std::string::String> {
            assert_eq!(addr, 0x8000_2000);
            let calls = self.0.read_u8(0x8000_0100).unwrap();
            self.0.write_u8(0x8000_0100, calls + 1).unwrap();
            let value: u32 = gprs.iter().zip(1..).map(|(word, index)| word * index).sum();
            Ok(GuestCallResult {
                r3: 0x8000_0000 | value,
                r4: 0x1234_5678,
                f1: fprs.iter().copied().sum(),
                r5_r10: [0; 6],
            })
        }

        fn call_frame_with_scratch(
            &mut self,
            _addr: u32,
            gprs: &[GuestWord],
            _fprs: &[f64],
            stack: &[u8],
            scratch: &mut [u8],
        ) -> Result<GuestCallResult, String> {
            if !scratch.is_empty() || gprs.len() != 8 {
                return Err("scratch is unavailable in this fixture".into());
            }
            // Stack-argument calls report the stack words they were given.
            let words = stack.chunks(4).map(|w| u32::from_be_bytes(w.try_into().unwrap()));
            Ok(GuestCallResult {
                r3: words.fold(0, |sum, word| sum * 100 + word),
                r4: stack.len() as u32,
                f1: 0.0,
                r5_r10: [0; 6],
            })
        }
    }

    #[test]
    fn dirty_locals_survive_partial_flush_drop_and_reuse() {
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut mem, || unsafe {
            let mut a = GuestLocal::new(1u32);
            let mut b = GuestLocal::new(2u32);
            let first = a.as_mut_ptr() as usize;
            let second = b.as_mut_ptr() as usize;
            *a = 3;
            *b = 4;
            assert_eq!(read_u32(first), 3);
            assert!(HAS_DIRTY_LOCALS.get());
            *a = 5;
            drop(a);
            flush_guest_locals();
            assert!(!HAS_DIRTY_LOCALS.get());
            assert_eq!(read_u32(second), 4);
            *b = 6;
            assert_eq!(read_u32(second), 6);
            assert!(!HAS_DIRTY_LOCALS.get());
        });
    }

    #[test]
    fn cached_ram_reads_keep_guest_locals_current_until_a_possible_write() {
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut mem, || unsafe {
            let words = GuestLocal::new([7u32; 16]);
            let slot = words.as_ptr() as usize;
            let before = ACCESSES.get();
            for i in 0..16 {
                assert_eq!(read_u32(0x8000_0100 + i * 4), 0);
                assert_eq!(words[i], 7);
            }
            assert_eq!(ACCESSES.get() - before, 16);
            write_u32(slot, 42);
            assert_eq!(words[0], 42);
            let epoch = guest_epoch();
            read_u32(0xCC00_0080);
            assert_ne!(guest_epoch(), epoch);
        });

        // A runtime that does not lend RAM across accesses may have
        // advanced the guest even when the caller asked for a read.
        let mut runtime = TestRuntime(mem);
        with_guest_runtime(&mut runtime, || unsafe {
            for _ in 0..2 {
                let epoch = guest_epoch();
                read_u32(0x9000_0100);
                assert_ne!(guest_epoch(), epoch);
            }
        });
    }

    #[test]
    fn matrix_loads_preserve_bits_epochs_and_dirty_locals() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mut words: [u32; 12] = core::array::from_fn(|i| i as u32);
        words[4] = 0x8000_0000;
        words[11] = 0xffc1_2345;
        with_guest_memory(&mut mem, || unsafe {
            for addr in [0x8000_0ffd, 0x9000_0ffd, 0xc000_0ffd] {
                words.store(addr);
                let start = (ACCESSES.get(), guest_epoch());
                let mut values = [0.0f32; 12];
                values.load(addr);
                assert_eq!(values.map(f32::to_bits), words);
                assert_eq!(ACCESSES.get() - start.0, 12);
                let epochs = if addr == 0xc000_0ffd { 12 } else { 0 };
                assert_eq!(guest_epoch().wrapping_sub(start.1), epochs);
            }
            let mut local = GuestLocal::new(0u32);
            let slot = local.as_mut_ptr() as usize;
            *local = 42;
            let mut result = [0u32; 12];
            result.load(slot - 16);
            assert_eq!(result[4], 42);
            assert!(!HAS_DIRTY_LOCALS.get());
        });
    }

    #[test]
    fn matrix_loads_preserve_polling_and_partial_faults() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || unsafe {
            let epoch = guest_epoch();
            [0u32; 12].load(0x8000_0100);
            assert_eq!(guest_epoch().wrapping_sub(epoch), 12);
            let mut mem = Mem::new(Box::new(NullMmio));
            with_guest_memory(&mut mem, || {
                for (addr, limit) in [(0x817f_fff4, 0), (0x8000_0100, RUNAWAY_LIMIT - 3)] {
                    ACCESSES.set(limit);
                    let mut words = [7u32; 12];
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        words.load(addr);
                    }));
                    assert!(result.is_err());
                    assert_eq!(words[..3], [0; 3]);
                    assert_eq!(words[3..], [7; 9]);
                }
            });
        });
    }

    #[test]
    fn matrix_concat_reads_both_operands_before_overlapping_stores() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let a = 0x8000_0101;
        let b = 0x9000_0ff5;
        with_guest_memory(&mut mem, || unsafe {
            write_f32(0x8042_95a0, 0.0);
            write_f32(0x8042_95a4, 1.0);
            for out in [a, b, a + 4] {
                [1f32, 0., 0., 2., 0., 2., 0., 3., 0., 0., 3., 4.].store(a);
                [1f32, 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.].store(b);
                let start = (ACCESSES.get(), guest_epoch());
                crate::runtime::dvd::psmtx_concat(a, b, out);
                assert_eq!(ACCESSES.get() - start.0, 38);
                assert_eq!(guest_epoch().wrapping_sub(start.1), 12);
                let mut product = [0f32; 12];
                product.load(out);
                assert_eq!(
                    product,
                    [1., 2., 3., 6., 10., 12., 14., 19., 27., 30., 33., 40.]
                );
            }
        });
    }

    #[test]
    fn word_arrays_preserve_bytes_counters_and_dirty_pages() {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.track_writes();
        mem.clear_dirty();
        let at = 0x9000_0ffbu32;
        let words: [u32; 1030] = core::array::from_fn(|i| 0x1234_0000 + i as u32);
        let mut floats = [-0.0f32; 12];
        floats[11] = f32::from_bits(0xffc1_2345);
        with_guest_memory(&mut mem, || unsafe {
            let start = (ACCESSES.get(), guest_epoch());
            words.store(at as usize);
            floats.store(0x8000_0100);
            assert_eq!(ACCESSES.get() - start.0, 1042);
            assert_eq!(guest_epoch().wrapping_sub(start.1), 1042);
        });
        assert_eq!(
            mem.dirty_pages().collect::<std::vec::Vec<_>>(),
            [0x8000_0000, 0x9000_0000, 0x9000_1000, 0x9000_2000]
        );
        for (i, word) in words.into_iter().enumerate() {
            assert_eq!(mem.read_u32(at + i as u32 * 4), Ok(word));
        }
        assert_eq!(mem.read_u32(at - 4), Ok(0));
        assert_eq!(mem.read_u32(at + 4120), Ok(0));
        assert_eq!(mem.read_u32(0x8000_0104), Ok(0x8000_0000));
        assert_eq!(mem.read_u32(0x8000_012c), Ok(0xffc1_2345));
    }

    #[test]
    fn word_arrays_preserve_watch_code_and_local_order() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let at = 0x8000_0100u32;
        let view = mem.view();
        let chunk = view.offset(at, 48).unwrap() / guest_mem::CHUNK;
        assert!(view.watch(chunk));
        let (page, _) = mem.mark_code(at, 48).unwrap();
        let before = (view.chunk_gen(chunk), mem.code_gen(page));
        with_guest_memory(&mut mem, || unsafe {
            [17u32; 12].store(at as usize);
            let mut local = GuestLocal::new(0u32);
            let slot = local.as_mut_ptr() as usize;
            *local = 42;
            [19u32; 12].store(slot - 16);
            assert!(!HAS_DIRTY_LOCALS.get());
            assert_eq!(*local, 19);
        });
        assert_eq!(view.chunk_gen(chunk) - before.0, 12);
        assert_eq!(mem.code_gen(page) - before.1, 12);
    }

    #[test]
    fn word_arrays_respect_per_access_runtime_and_limit() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || unsafe {
            let epoch = guest_epoch();
            [1u32; 12].store(0x8000_0100);
            // Every store must reacquire memory on this runtime.
            assert_eq!(guest_epoch().wrapping_sub(epoch), 24);
        });
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_runtime(&mut runtime, || {
            ACCESSES.set(RUNAWAY_LIMIT - 3);
            with_guest_memory(&mut mem, || {
                let result = std::panic::catch_unwind(|| unsafe {
                    [7u32; 12].store(0x8000_0100);
                });
                assert!(result.is_err());
            });
        });
        assert_eq!(mem.read_u32(0x8000_0108), Ok(7));
        assert_eq!(mem.read_u32(0x8000_010c), Ok(0));
    }

    #[test]
    fn guest_locals_share_their_bytes_with_the_guest() {
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut mem, || unsafe {
            let mut pos = GuestLocal::new([1.5f32, -2.0, 0.25]);
            let at = pos.as_mut_ptr() as usize;
            assert_eq!(at, GUEST_LOCALS.0 as usize);
            // Exported in the guest's byte order.
            assert_eq!(read_u32(at), 1.5f32.to_bits());
            // A guest write is seen by the next Rust read...
            write_f32(at + 4, 9.0);
            assert_eq!(pos[1], 9.0);
            // ...and a Rust write by the next guest read.
            pos[2] = 4.0;
            assert_eq!(read_f32(at + 8), 4.0);
            assert_eq!(*pos, [1.5, 9.0, 4.0]);

            let mut word = GuestLocal::new(0u32);
            let w = word.as_mut_ptr() as usize;
            assert_eq!(w, at + 16);
            write_u32(w, 7);
            assert_eq!(*word, 7);
            *word += 1;
            assert_eq!(read_u32(w), 8);
            // Pointer arithmetic keeps the element size.
            assert_eq!(pos.as_ptr().add(2) as usize, at + 8);
            drop(word);
            drop(pos);
            // The area is reused once every local is gone.
            let again = GuestLocal::new(0u16);
            assert_eq!(again.as_ptr() as usize, GUEST_LOCALS.0 as usize);
        });
    }

    #[test]
    fn a_local_filled_from_guest_memory_reaches_the_guest_whole() {
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut mem, || unsafe {
            let source = 0x8000_0100usize;
            for word in 0..3 {
                write_u32(source + word * 4, 10 + word as u32);
            }
            let mut local = GuestLocal::new([0u32; 3]);
            let at = local.as_mut_ptr() as usize;
            for (word, slot) in local.iter_mut().enumerate() {
                *slot = read_u32(source + word * 4);
            }
            assert_eq!(local.as_mut_ptr() as usize, at);
            assert_eq!([read_u32(at), read_u32(at + 4), read_u32(at + 8)], [10, 11, 12]);
        });
    }

    #[test]
    fn guest_call_words_fill_registers_then_spill() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || {
            let entry = 0x8000_2000;
            let slots: [GuestSlot; 9] = core::array::from_fn(|i| (i as u32 + 1).slot());
            let epoch = guest_epoch();
            for n in 0..=8 {
                let weighted: u32 = (1..=n as u32).map(|i| i * i).sum();
                let result = guest_call::<u64>(entry, &slots[..n]);
                let expected = (u64::from(0x8000_0000 | weighted) << 32) | 0x1234_5678;
                assert_eq!(result, expected);
            }
            assert_eq!(guest_call::<u64>(entry, &slots), (9 << 32) | 4);
            assert_eq!(ACCESSES.get(), 10);
            assert_eq!(guest_epoch().wrapping_sub(epoch), 10);
        });
    }

    #[test]
    fn guest_call_keeps_float_and_aligned_pair_boundaries() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || {
            let entry = 0x8000_2000;
            let mut slots = [GuestSlot::Word(1); 8];
            slots[7] = GuestSlot::Float(2.5);
            assert_eq!(guest_call::<f64>(entry, &slots), 2.5);
            slots[7] = GuestSlot::Pair((2 << 32) | 3);
            // Seven words leave only r10, so the entire pair goes on the stack.
            assert_eq!(guest_call::<u64>(entry, &slots), (203 << 32) | 8);
            slots[6] = slots[7];
            // Six words leave exactly r9:r10 for the pair.
            let expected = 0x8000_0000 | (21 + 7 * 2 + 8 * 3);
            assert_eq!(guest_call::<u32>(entry, &slots[..7]), expected);
            assert_eq!(ACCESSES.get(), 3);
        });
    }

    #[test]
    fn guest_fn_passes_typed_arguments_and_returns() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || {
            let entry = 0x8000_2000usize;
            // Words take r3, r4 in order; the float goes to f1.
            let words = guest_fn!(entry, fn(u32, f32, usize) -> u32);
            assert_eq!(words(1, 0.5, 2), 0x8000_0005);
            let floats = guest_fn!(entry, fn(f32, f64) -> f32);
            assert_eq!(floats(0.5, 0.25), 0.75);
            let pair = guest_fn!(entry, fn() -> u64);
            assert_eq!(pair(), 0x8000_0000_1234_5678);
            let signed = guest_fn!(entry, fn(i16) -> i32);
            // -1 is sign-extended to 0xFFFF_FFFF in r3.
            assert_eq!(signed(-1), -1);
            let nothing = guest_fn!(entry, fn(u32));
            nothing(3);
            let ten = guest_fn!(
                entry,
                fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u64
            );
            assert_eq!(ten(1, 2, 3, 4, 5, 6, 7, 8, 9, 10), (910 << 32) | 8);
            assert_eq!(unsafe { read_u8(0x8000_0100) }, 5);
        });
    }

    /// A runtime that only reports a frame base.
    struct FrameRuntime(Mem, u32);

    impl GuestRuntime for FrameRuntime {
        fn memory(&mut self) -> &mut Mem {
            &mut self.0
        }
        fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
            None
        }
        fn call_registers(&mut self, _: u32, _: &[u32], _: &[f64]) -> Result<GuestCallResult, std::string::String> {
            Err("no calls".into())
        }
        fn call_frame_with_scratch(
            &mut self,
            _: u32,
            _: &[GuestWord],
            _: &[f64],
            _: &[u8],
            _: &mut [u8],
        ) -> Result<GuestCallResult, std::string::String> {
            Err("no calls".into())
        }
        fn frame_base(&mut self) -> u32 {
            self.1
        }
    }

    #[test]
    fn frame_locals_sit_at_the_original_stack_slot() {
        let mut runtime = FrameRuntime(Mem::new(Box::new(NullMmio)), 0x8040_0000);
        with_guest_runtime(&mut runtime, || unsafe {
            write_u32(0x8040_0014, 0xAABB_CCDD);
            let cell = GuestLocal::at_frame(8, [1u32, 2, 3]);
            assert_eq!(cell.as_ptr() as u32, 0x8040_0008);
            assert_eq!(read_u32(0x8040_0010), 3);
            // The byte after it is the original's leftover, untouched.
            assert_eq!(read_u32(0x8040_0014), 0xAABB_CCDD);
            let kept = GuestLocal::at_frame_unwritten(0x14, 0u32);
            assert_eq!(*kept, 0xAABB_CCDD);
            assert_eq!(kept.as_ptr() as u32, 0x8040_0014);
            assert_eq!(*kept, 0xAABB_CCDD);
            assert_eq!(read_u32(0x8040_0014), 0xAABB_CCDD);
            // Writing to an unwritten frame local before its first export must
            // flush the written fields while preserving untouched stack bytes.
            write_u32(0x8040_0020, 0x1111_1111);
            write_u32(0x8040_0024, 0x2222_2222);
            write_u32(0x8040_0028, 0x3333_3333);
            let mut partial = GuestLocal::at_frame_unwritten(0x20, [0u32; 3]);
            partial[0] = 0xDEAD_BEEF;
            partial[2] = 0xCAFE_BABE;
            assert_eq!(partial.as_ptr() as u32, 0x8040_0020);
            assert_eq!(read_u32(0x8040_0020), 0xDEAD_BEEF);
            assert_eq!(read_u32(0x8040_0024), 0x2222_2222);
            assert_eq!(read_u32(0x8040_0028), 0xCAFE_BABE);
            drop(partial);
            drop(cell);
            drop(kept);
            // Frame locals never take arena space.
            let arena = GuestLocal::new(0u32);
            assert_eq!(arena.as_ptr() as u32, GUEST_LOCALS.0);
        });
        let mut runtime = FrameRuntime(Mem::new(Box::new(NullMmio)), 0);
        with_guest_runtime(&mut runtime, || {
            // No known frame: a plain arena local.
            let local = GuestLocal::at_frame(8, 5u32);
            assert_eq!(local.as_ptr() as u32, GUEST_LOCALS.0);
            assert_eq!(*local, 5);
        });
    }

    #[test]
    fn guest_call_helpers_use_the_scoped_runtime_and_return_registers() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        with_guest_runtime(&mut runtime, || unsafe {
            let entry = 0x8000_2000;
            call0(entry);
            assert_eq!(crate::runtime::os::call0_ret(entry), 0x8000_0000);
            assert_eq!(call1(entry, 1), 0x8000_0001);
            assert_eq!(call2(entry, 1, 2), 0x8000_0005);
            assert_eq!(call3(entry, 1, 2, 3), 0x8000_000e);
            assert_eq!(call4(entry, 1, 2, 3, 4), 0x8000_001e);
            assert_eq!(call5(entry, 1, 2, 3, 4, 5), 0x8000_0037);
            assert_eq!(call6(entry, 1, 2, 3, 4, 5, 6), 0x8000_005b);
            assert_eq!(call7(entry, 1, 2, 3, 4, 5, 6, 7), 0x8000_008c);
            assert_eq!(call_u64(entry), 0x8000_0000_1234_5678);
            let r = call_registers(entry, &[4, 5], &[1.25, -2.5]).unwrap();
            assert_eq!((r.r3, r.r4, r.f1), (0x8000_000e, 0x1234_5678, -1.25));
            assert_eq!(read_u8(0x8000_0100), 11);
        });
        assert!(call_registers(0x8000_2000, &[], &[]).is_err());
    }

    #[test]
    fn relative_calls_use_only_resolved_executable_sections() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        let code = RelAddress {
            module: 7,
            section: 1,
            offset: 0,
        };
        let data = RelAddress { section: 3, ..code };
        let missing = RelAddress { module: 8, ..code };
        with_guest_runtime(&mut runtime, || {
            assert_eq!(
                resolve_rel_address(data, 1, false).unwrap(),
                Some(0x9000_1000)
            );
            assert_eq!(resolve_rel_address(missing, 1, false).unwrap(), None);
            assert!(call_rel_registers(data, &[2], &[2.5]).is_err());
            assert!(call_rel_registers(missing, &[], &[]).is_err());
            let returned = call_rel_registers(code, &[2], &[2.5]).unwrap();
            assert_eq!((returned.r3, returned.f1), (0x8000_0002, 2.5));
            assert_eq!(unsafe { read_u8(0x8000_0100) }, 1);
        });
        assert!(resolve_rel_address(code, 4, true).is_err());
    }

    #[test]
    fn memory_only_scope_restores_the_runtime_after_an_unwind() {
        let mut runtime = TestRuntime(Mem::new(Box::new(NullMmio)));
        let mut inner = Mem::new(Box::new(NullMmio));
        with_guest_runtime(&mut runtime, || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                with_guest_memory(&mut inner, || {
                    assert!(call_registers(0x8000_2000, &[], &[]).is_err());
                    panic!("inner scope");
                });
            }));
            assert!(result.is_err());
            assert_eq!(unsafe { call1(0x8000_2000, 1) }, 0x8000_0001);
        });
    }

    #[test]
    fn platform_helpers_read_and_write_big_endian_ram() {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.ram_mut(0x8000_0100, 8)
            .unwrap()
            .copy_from_slice(&[0x81, 0x23, 0x45, 0x67, 0x3f, 0xc0, 0, 0]);

        with_guest_memory(&mut mem, || unsafe {
            let addr = 0xc000_0100;
            assert_eq!(read_u8(addr), 0x81);
            assert_eq!(read_u16(addr + 1), 0x2345);
            assert_eq!(read_u32(addr), 0x8123_4567);
            assert_eq!(read_i32(addr), -2_128_394_905);
            assert_eq!(read_f32(addr + 4), 1.5);
            write_u8(addr, 0x7e);
            write_u16(addr + 1, 0x1234);
            write_u32(addr + 3, 0x5678_9abc);
            write_i32(addr + 7, -2);
            write_f32(addr + 11, -2.5);
        });

        assert_eq!(
            mem.ram(0x8000_0100, 15).unwrap(),
            &[0x7e, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xff, 0xff, 0xff, 0xfe, 0xc0, 0x20, 0, 0]
        );
    }

    #[test]
    fn platform_passes_word_accesses_to_mmio_at_full_width() {
        struct Register(u32);

        impl Mmio for Register {
            fn read(&mut self, addr: u32, width: u32) -> u32 {
                assert_eq!((addr, width), (0xcc00_0080, 4));
                self.0
            }

            fn write(&mut self, addr: u32, width: u32, value: u32) {
                assert_eq!((addr, width), (0xcc00_0080, 4));
                self.0 = value;
            }
        }

        let mut mem = Mem::new(Box::new(Register(0)));
        with_guest_memory(&mut mem, || unsafe {
            write_u32(0xcc00_0080, 0x1234_5678);
            assert_eq!(read_u32(0xcc00_0080), 0x1234_5678);
        });
    }

    #[test]
    #[should_panic(expected = "guest memory fault")]
    fn unmapped_guest_address_reports_a_fault() {
        let mut mem = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut mem, || unsafe { read_u32(0x8180_0000) });
    }

    #[test]
    fn guest_memory_scope_restores_the_outer_memory_after_an_unwind() {
        let mut outer = Mem::new(Box::new(NullMmio));
        let mut inner = Mem::new(Box::new(NullMmio));
        with_guest_memory(&mut outer, || {
            unsafe { write_u8(0x8000_0100, 0xaa) };
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                with_guest_memory(&mut inner, || unsafe {
                    write_u8(0x8000_0100, 0xbb);
                    read_u8(0x8180_0000);
                });
            }));
            assert!(result.is_err());
            assert_eq!(unsafe { read_u8(0x8000_0100) }, 0xaa);
        });

        assert_eq!(inner.read_u8(0x8000_0100), Ok(0xbb));
        assert!(std::panic::catch_unwind(|| unsafe { read_u8(0x8000_0100) }).is_err());
    }
}
