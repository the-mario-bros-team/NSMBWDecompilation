//! E1 disc and NAND requests, file records, waiting-list links and FST destinations.
//! Keep each callback and interrupt transition between its original operands.
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk;

pub(super) mod light;
#[cfg(all(test, feature = "guest-memory"))]
mod tests;

macro_rules! record {
    ($name:ident, $host:ident; $($fields:tt)+) => {
        #[derive(Clone, Copy)]
        pub(in crate::runtime) struct $name(u32);

        impl $name {
            pub(in crate::runtime) fn at(base: usize) -> Self {
                Self(base as u32)
            }

            record!(@fields $host, u32, read_u32, write_u32; $($fields)+);
        }
    };
    (@fields $host:ident, $ty:ty, $read:ident, $write:ident; $( $field:ident $(, $set:ident)? = $offset:literal; )+) => {
            $(
                pub(super) unsafe fn $field(self) -> $ty {
                    let a = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    {
                        platform::access_guest_memory(a, false, |m, addr| {
                            match direct_sdk::$host::observe(m, self.0) {
                                Some(record) => Ok(record.$field),
                                None => m.$read(addr),
                            }
                        })
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    platform::$read(a)
                }

                $(pub(super) unsafe fn $set(self, value: $ty) {
                    let a = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    platform::access_guest_memory(a, true, |m, addr| {
                        m.$write(addr, value)?;
                        direct_sdk::$host::observe(m, self.0);
                        Ok(())
                    });
                    #[cfg(not(feature = "guest-memory"))]
                    platform::$write(a, value);
                })?
            )+
    }
}

record!(NandRequest, NandRequest;
    callback, set_callback = 4;
    file, set_file = 8;
    status, set_status = 0x14;
    attribute = 0x20;
    owner = 0x24;
    group = 0x28;
    other = 0x2c;
    kind, set_kind = 0x88;
);

record!(NandFile, NandFile;
    fd, set_fd = 0;
    original_fd, set_original_fd = 4;
);

impl NandFile {
    record!(@fields NandFile, u8, read_u8, write_u8;
        access, set_access = 0x88;
        stage, set_stage = 0x89;
        mark, set_mark = 0x8a;
    );

    pub(super) fn paths(self) -> (usize, usize) {
        #[cfg(feature = "guest-memory")]
        let (original, temp) = direct_sdk::nand_paths(self.0);
        #[cfg(not(feature = "guest-memory"))]
        let (original, temp) = (self.0.wrapping_add(8), self.0.wrapping_add(0x48));
        (original as usize, temp as usize)
    }

    pub(super) unsafe fn opened(self, result: u32) {
        #[cfg(feature = "guest-memory")]
        let (result, mark) = direct_sdk::nand_status(result, true);
        #[cfg(not(feature = "guest-memory"))]
        let mark = 1;
        self.set_fd(result);
        self.set_mark(mark);
    }

    pub(super) unsafe fn closed(self) {
        #[cfg(feature = "guest-memory")]
        let (_, mark) = direct_sdk::nand_status(0, false);
        #[cfg(not(feature = "guest-memory"))]
        let mark = 2;
        self.set_mark(mark);
    }
}

record!(Links, DvdLinks;
    next, set_next = 0;
    prev, set_prev = 4;
);

record!(Command, DvdCommand;
    command, set_command = 8;
    state, set_state = 12;
    offset, set_offset = 16;
    length, set_length = 20;
    address, set_address = 24;
    transfer_size, set_transfer_size = 28;
    transferred, set_transferred = 32;
    id = 36;
    callback, set_callback = 40;
);

record!(File, DvdFile;
    offset, set_offset = 48;
    size, set_size = 52;
    callback, set_callback = 56;
);

record!(FstBuffer, DvdFstBuffer;
    address = 56;
    capacity = 60;
);

impl Command {
    pub(super) unsafe fn prepare(self, dst: u32, read: Option<(u32, u32)>, callback: u32) {
        #[cfg(feature = "guest-memory")]
        let (kind, address, length, offset, transferred, callback) = {
            let c = direct_sdk::DvdCommand::prepare(dst, read, callback);
            (
                c.command,
                c.address,
                c.length,
                c.offset,
                c.transferred,
                c.callback,
            )
        };
        #[cfg(not(feature = "guest-memory"))]
        let (kind, address, length, offset, transferred, callback) = match read {
            Some((size, position)) => (1, dst, size, position, 0, callback),
            None => (14, dst, 32, 0, 0, callback),
        };
        self.set_command(kind);
        self.set_address(address);
        self.set_length(length);
        if read.is_some() {
            self.set_offset(offset);
        }
        self.set_transferred(transferred);
        self.set_callback(callback);
    }
}

impl File {
    // NW4R captures all fifteen source words before writing the stream.
    pub(in crate::runtime) unsafe fn words(self) -> [u32; 15] {
        core::array::from_fn(|i| {
            let address = self.0.wrapping_add(i as u32 * 4) as usize;
            #[cfg(feature = "guest-memory")]
            {
                platform::access_guest_memory(address, false, |m, addr| {
                    match direct_sdk::DvdFile::observe(m, self.0) {
                        Some(file) => Ok(file.word(i)),
                        None => m.read_u32(addr),
                    }
                })
            }
            #[cfg(not(feature = "guest-memory"))]
            platform::read_u32(address)
        })
    }
}
