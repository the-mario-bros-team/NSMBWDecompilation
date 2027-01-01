//! E1 drive requests, file records, waiting-list links and FST destinations.
//! Keep each callback and interrupt transition between its original operands.
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

macro_rules! record {
    ($name:ident, $host:ident; $( $field:ident $(, $set:ident)? = $offset:literal; )+) => {
        #[derive(Clone, Copy)]
        pub(in crate::runtime) struct $name(u32);

        impl $name {
            pub(in crate::runtime) fn at(base: usize) -> Self {
                Self(base as u32)
            }

            $(
                pub(super) unsafe fn $field(self) -> u32 {
                    let a = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    {
                        platform::access_guest_memory(a, false, |m, addr| {
                            match direct_sdk::$host::observe(m, self.0) {
                                Some(record) => Ok(record.$field),
                                None => m.read_u32(addr),
                            }
                        })
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    platform::read_u32(a)
                }

                $(pub(super) unsafe fn $set(self, value: u32) {
                    let a = self.0.wrapping_add($offset) as usize;
                    #[cfg(feature = "guest-memory")]
                    platform::access_guest_memory(a, true, |m, addr| {
                        m.write_u32(addr, value)?;
                        direct_sdk::$host::observe(m, self.0);
                        Ok(())
                    });
                    #[cfg(not(feature = "guest-memory"))]
                    platform::write_u32(a, value);
                })?
            )+
        }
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
