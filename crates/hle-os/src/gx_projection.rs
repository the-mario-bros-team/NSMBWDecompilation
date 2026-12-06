//! E1 GX projection record and pending-update bit in guest memory.

use guest_mem::Mem;

const GX_STATE_OFFSET: u32 = 0x4ef8;
const PROJECTION: u32 = 0x528;
const DIRTY: u32 = 0x5fc;
const PROJECTION_DIRTY: u32 = 0x0800_0000;
const PERSPECTIVE_MARKER: u32 = 0x4dd8;
const ORTHOGRAPHIC_MARKER: u32 = 0x4dd4;
pub(super) const RECORD_BYTES: usize = 28;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionState {
    SetMatrix,
    SetVector,
    GetVector,
}

impl ProjectionState {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::SetMatrix => 0x60,
            Self::SetVector => 0x48,
            Self::GetVector => 0x3c,
        }
    }

    pub(super) fn execute(self, mem: &mut Mem, r2: u32, pointer: u32, mode: u32) -> Option<()> {
        if pointer & 3 != 0 {
            return None;
        }
        let address = record_address(mem, r2)?;
        let record = mem.ram(address, RECORD_BYTES)?;
        if self == Self::GetVector {
            let output = mem.ram(pointer, RECORD_BYTES)?;
            if overlaps(record, output) {
                return None;
            }
            let mut staged: [u8; RECORD_BYTES] = record.try_into().ok()?;
            let marker = if staged[..4] == [0; 4] {
                PERSPECTIVE_MARKER
            } else {
                ORTHOGRAPHIC_MARKER
            };
            let marker = read_word(mem, r2.checked_sub(marker)?)?;
            staged[..4].copy_from_slice(&marker.to_be_bytes());
            mem.ram_mut(pointer, RECORD_BYTES)?.copy_from_slice(&staged);
            return Some(());
        }

        let source_bytes = if self == Self::SetMatrix {
            48
        } else {
            RECORD_BYTES
        };
        let source = mem.ram(pointer, source_bytes)?;
        let dirty_address = address.checked_add(DIRTY - PROJECTION)?;
        let dirty = mem.ram(dirty_address, 4)?;
        if overlaps(source, record) || overlaps(source, dirty) {
            return None;
        }
        let dirty = u32::from_be_bytes(dirty.try_into().ok()?) | PROJECTION_DIRTY;
        let words = source.as_chunks::<4>().0;
        let staged = if self == Self::SetMatrix {
            let column = if mode == 1 { 3 } else { 2 };
            [
                mode.to_be_bytes(),
                words[0],
                words[column],
                words[5],
                words[column + 4],
                words[10],
                words[11],
            ]
        } else {
            let marker = f32::from_bits(read_word(mem, r2.checked_sub(PERSPECTIVE_MARKER)?)?);
            let mode = u32::from(f32::from_be_bytes(words[0]) != marker);
            [
                mode.to_be_bytes(),
                words[1],
                words[2],
                words[3],
                words[4],
                words[5],
                words[6],
            ]
        };
        mem.ram_mut(address, RECORD_BYTES)?
            .copy_from_slice(staged.as_flattened());
        mem.ram_mut(dirty_address, 4)?
            .copy_from_slice(&dirty.to_be_bytes());
        Some(())
    }
}

pub(super) fn state_slot(r2: u32) -> Option<u32> {
    r2.checked_sub(GX_STATE_OFFSET)
}

pub(super) fn record_address(mem: &Mem, r2: u32) -> Option<u32> {
    state_address(mem, r2)?.checked_add(PROJECTION)
}

pub(super) fn state_address(mem: &Mem, r2: u32) -> Option<u32> {
    let state = read_word(mem, state_slot(r2)?)?;
    (state & 3 == 0).then_some(state)
}

pub(super) fn read_word(mem: &Mem, address: u32) -> Option<u32> {
    (address & 3 == 0).then_some(())?;
    Some(u32::from_be_bytes(mem.ram(address, 4)?.try_into().ok()?))
}

pub(super) fn overlaps(a: &[u8], b: &[u8]) -> bool {
    let start_a = a.as_ptr().addr();
    let start_b = b.as_ptr().addr();
    start_a < start_b + b.len() && start_b < start_a + a.len()
}
