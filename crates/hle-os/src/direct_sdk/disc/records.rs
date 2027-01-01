//! DVD command blocks shared by the runtime and the checked E1 handlers.
//! The lead 48 bytes also appear in file descriptors. Waiting-list sentinels
//! have only the first two words. No native pointers are written to RAM.
use super::{word, Mem};
use crate::direct_sdk::ipc::records::observe;

unsafe extern "C" {
    fn ogws_dvd_read(block: *mut Command, dst: u32, size: u32, offset: u32, callback: u32);
    fn ogws_dvd_inquiry(block: *mut Command, info: u32, callback: u32);
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Command {
    pub next: u32,
    pub prev: u32,
    pub command: u32,
    pub state: u32,
    pub offset: u32,
    pub length: u32,
    pub address: u32,
    pub transfer_size: u32,
    pub transferred: u32,
    pub id: u32,
    pub callback: u32,
    pub user: u32,
}

fn decode<const N: usize>(bytes: &[u8]) -> [u32; N] {
    let words = bytes.as_chunks::<4>().0;
    std::array::from_fn(|i| u32::from_be_bytes(words[i]))
}

impl Command {
    /// Prepare a read or inquiry before issueCommand.
    ///
    /// # Original
    /// E1 0x801CECC0 and 0x801CEDB0.
    /// # Confidence
    /// Only reads publish an offset. Neither operation initializes links.
    pub fn prepare(dst: u32, read: Option<(u32, u32)>, callback: u32) -> Self {
        let mut block = Self::default();
        // SAFETY: repr(C) DVDCommandBlock, no guest pointer dereference
        // or retained references. Both helpers populate only this record.
        unsafe {
            match read {
                Some((size, offset)) => ogws_dvd_read(&mut block, dst, size, offset, callback),
                None => ogws_dvd_inquiry(&mut block, dst, callback),
            }
        }
        block
    }

    fn decode(bytes: &[u8]) -> Self {
        let [next, prev, command, state, offset, length, address, transfer_size, transferred, id, callback, user] =
            decode(bytes);
        Self {
            next,
            prev,
            command,
            state,
            offset,
            length,
            address,
            transfer_size,
            transferred,
            id,
            callback,
            user,
        }
    }

    /// Read a command from either E1 RAM mirror.
    ///
    /// # Original
    /// E1 0x801CE2E0, completion and cancellation.
    /// # Confidence
    /// A callback or separate store can replace any word before the next read.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 48]| Self::decode(b))
    }

    fn words(self) -> [u32; 12] {
        [
            self.next,
            self.prev,
            self.command,
            self.state,
            self.offset,
            self.length,
            self.address,
            self.transfer_size,
            self.transferred,
            self.id,
            self.callback,
            self.user,
        ]
    }

    pub(super) fn field(m: &Mem, base: u32, offset: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|c| c.words()[offset as usize / 4])
            .or_else(|| word(m, base.wrapping_add(offset)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File {
    pub block: Command,
    pub offset: u32,
    pub size: u32,
    pub callback: u32,
}

impl File {
    /// Read the command prefix and the three file-specific words.
    ///
    /// # Original
    /// E1 0x801CA990, DVDFastOpen.
    /// # Confidence
    /// The SDK file callback is distinct from the command callback at 0x28.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 60]| {
            let [offset, size, callback] = decode(&b[48..]);
            Self {
                block: Command::decode(b),
                offset,
                size,
                callback,
            }
        })
    }

    /// Select one of the fifteen words copied into a DVD stream.
    ///
    /// # Original
    /// E1 0x8022A064..0x8022A0A8.
    /// # Confidence
    /// The stream constructor captures the whole source before storing.
    pub fn word(self, index: usize) -> u32 {
        match index {
            12 => self.offset,
            13 => self.size,
            14 => self.callback,
            _ => self.block.words()[index],
        }
    }

    pub(super) fn field(m: &Mem, base: u32, offset: u32) -> Option<u32> {
        Self::observe(m, base)
            .map(|f| f.word(offset as usize / 4))
            .or_else(|| word(m, base.wrapping_add(offset)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Links {
    pub next: u32,
    pub prev: u32,
}

impl Links {
    /// Read a queue sentinel or the two link words at the front of a command.
    ///
    /// # Original
    /// E1 0x801CFA70, four circular waiting lists.
    /// # Confidence
    /// Eight bytes suffice even when no full command is available.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base, |b: &[u8; 8]| {
            let [next, prev] = decode(b);
            Self { next, prev }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FstBuffer {
    pub address: u32,
    pub capacity: u32,
}

impl FstBuffer {
    /// Read the FST buffer and its capacity from the boot information.
    ///
    /// # Original
    /// E1 0x801CAE90, FST reload on disc change.
    /// # Confidence
    /// These two words at 0x38 and 0x3C are outside DVDCommandBlock.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base.wrapping_add(0x38), |b: &[u8; 8]| {
            let [address, capacity] = decode(b);
            Self { address, capacity }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_sdk::{checks::NoIo, select};
    use guest_cpu::direct::Session;

    #[test]
    fn command_fields_follow_ogws_and_fit_the_file_prefix() {
        assert_eq!(std::mem::size_of::<Command>(), 48);
        assert_eq!(std::mem::offset_of!(Command, callback), 40);
        assert_eq!(
            Command::prepare(66, Some((7, 14)), 21).words(),
            [0, 0, 1, 0, 14, 7, 66, 0, 0, 0, 21, 0]
        );
        assert_eq!(
            Command::prepare(77, None, 22).words(),
            [0, 0, 14, 0, 0, 32, 77, 0, 0, 0, 22, 0]
        );
        let _session = Session::start_with_native(&[], false, true, select).unwrap();
        let mut mem = Mem::new(Box::new(NoIo));
        let base = 0x9000_1001;
        for i in 0..15 {
            mem.write_u32(base + 4 * i, 0xbeef_0000 + i).unwrap();
        }
        let file = File::observe(&mem, base).unwrap();
        assert_eq!(file.block, Command::observe(&mem, base).unwrap());
        for i in 0..15 {
            assert_eq!(file.word(i), 0xbeef_0000 + i as u32);
        }
        mem.raw_write_u32((base + 40) | 0x4000_0000, 88);
        assert_eq!(File::observe(&mem, base).unwrap().block.callback, 88);
        assert_eq!(Command::observe(&mem, base).unwrap().callback, 88);
    }
}
