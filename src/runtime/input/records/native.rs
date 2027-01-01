//! Native records live for a direct SDK session. Each type owns four slots,
//! keyed by physical RAM offset so cached and uncached pointers agree.
//! No guest pointer, memory loan or mutable slot survives an access.
use crate::platform;
use guest_cpu::direct::with_native_state;
use guest_mem::{Fault, Mem};

pub(super) trait Scalar: Copy {
    fn read(m: &mut Mem, addr: u32) -> Result<Self, Fault>;
    fn write(self, m: &mut Mem, addr: u32) -> Result<(), Fault>;
}

macro_rules! scalar {
    ($bits:ty, $read:ident, $write:ident; $($ty:ty),+) => {$(
        impl Scalar for $ty {
            fn read(m: &mut Mem, addr: u32) -> Result<Self, Fault> {
                Ok(Self::from_be_bytes(m.$read(addr)?.to_be_bytes()))
            }
            fn write(self, m: &mut Mem, addr: u32) -> Result<(), Fault> {
                m.$write(addr, <$bits>::from_be_bytes(self.to_be_bytes()))
            }
        }
    )+}
}
scalar!(u8, read_u8, write_u8; u8, i8);
scalar!(u16, read_u16, write_u16; u16, i16);
scalar!(u32, read_u32, write_u32; u32, i32, f32);

pub(super) trait Record: Sized + 'static {
    const SIZE: usize;
    const OVERLAPS: bool;
    fn decode(bytes: &[u8]) -> Self;
}

struct Slot<R> {
    key: usize,
    epoch: u64,
    value: R,
}

struct Bank<R> {
    ports: [Option<Slot<R>>; 4],
    next: usize,
}

impl<R> Default for Bank<R> {
    fn default() -> Self {
        Self {
            ports: [const { None }; 4],
            next: 0,
        }
    }
}

impl<R: Record> Bank<R> {
    fn current(&mut self, key: usize, bytes: &[u8], write: bool) -> &mut R {
        let epoch = platform::guest_epoch();
        let index = self
            .ports
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.key == key))
            .unwrap_or_else(|| {
                let i = self.next;
                self.next = (i + 1) % self.ports.len();
                i
            });
        let port = &mut self.ports[index];
        // A new loan, callback or separate store may change any field.
        // An overlapping report or calibration write also updates other
        // signed, unsigned or narrower projections of the same bytes.
        if (write && R::OVERLAPS)
            || !port
                .as_ref()
                .is_some_and(|s| s.key == key && s.epoch == epoch)
        {
            *port = Some(Slot {
                key,
                epoch,
                value: R::decode(bytes),
            });
        }
        let slot = port.as_mut().unwrap();
        // access_guest_memory advances the epoch once on a successful store.
        slot.epoch = epoch.wrapping_add(write as u64);
        &mut slot.value
    }
}

pub(super) fn field<R: Record, T: Scalar>(
    base: u32,
    offset: usize,
    value: Option<T>,
    project: impl FnOnce(&mut R) -> &mut T,
) -> T {
    let addr = base.wrapping_add(offset as u32);
    platform::access_guest_memory(addr as usize, value.is_some(), |m, a| {
        // Publish only after the original scalar store has succeeded.
        if let Some(v) = value {
            v.write(m, a)?;
        }
        let key = m.view().offset(base, R::SIZE);
        if let (Some(key), Some(bytes)) = (key, m.ram(base, R::SIZE)) {
            if let Some(result) = with_native_state(|bank: &mut Bank<R>| {
                let slot = project(bank.current(key, bytes, value.is_some()));
                if let Some(v) = value {
                    *slot = v;
                }
                *slot
            }) {
                return Ok(result);
            }
        }
        // Partial layouts, MMIO and sessions without a native backend.
        match value {
            Some(v) => Ok(v),
            None => T::read(m, a),
        }
    })
}
