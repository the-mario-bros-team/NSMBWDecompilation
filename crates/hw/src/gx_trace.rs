//! Optional raw FIFO provenance for correlating guest code with GX commands.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::Path;

use guest_mem::Mem;

/// A guest RAM range relative to a GPR at a watched instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GxRamWatch {
    pc: u32,
    register: u8,
    offset: i32,
    size: u16,
}

impl GxRamWatch {
    pub fn new(pc: u32, register: u8, offset: i32, size: u16) -> Option<Self> {
        (pc & 3 == 0 && register < 32 && size != 0).then_some(Self {
            pc,
            register,
            offset,
            size,
        })
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }
}

pub struct GxTrace {
    writer: BufWriter<File>,
    field: Option<u64>,
    epoch: u64,
    error: Option<io::Error>,
    ram_watches: Vec<GxRamWatch>,
}

impl GxTrace {
    pub fn create(path: &Path) -> io::Result<Self> {
        Self::create_with_ram(path, Vec::new())
    }

    pub fn create_with_ram(path: &Path, mut ram_watches: Vec<GxRamWatch>) -> io::Result<Self> {
        let file = OpenOptions::new().write(true).create_new(true).open(path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "gx-trace-v1")?;
        ram_watches.sort_by_key(GxRamWatch::pc);
        Ok(Self {
            writer,
            field: None,
            epoch: 0,
            error: None,
            ram_watches,
        })
    }

    pub(super) fn record(&mut self, line: fmt::Arguments<'_>) {
        if let Some(field) = self.field {
            if self.error.is_none() {
                self.error = writeln!(self.writer, "{field} {line}").err();
            }
        }
    }

    pub(super) fn is_active(&self) -> bool {
        self.field.is_some() && self.error.is_none()
    }

    pub(super) fn begin(&mut self, field: u64, cycle: u64, written: u64, drained: u64) {
        self.field = Some(field);
        let epoch = self.epoch;
        self.record(format_args!(
            "begin epoch={epoch} cycle={cycle} written={written} drained={drained}"
        ));
    }

    pub(super) fn reset(&mut self, written: u64) {
        self.epoch += 1;
        let epoch = self.epoch;
        self.record(format_args!(
            "reset epoch={epoch} written={written} drained=0"
        ));
    }

    pub(super) fn finish(
        &mut self,
        cycle: u64,
        written: u64,
        drained: u64,
        complete: bool,
    ) -> io::Result<()> {
        let status = if complete { "end" } else { "abort" };
        self.record(format_args!(
            "{status} cycle={cycle} written={written} drained={drained}"
        ));
        self.field = None;
        match self.error.take() {
            Some(error) => Err(error),
            None => self.writer.flush(),
        }
    }

    pub(super) fn burst(&mut self, offset: u64, addr: u32, linked: bool, data: &[u8; 32]) {
        self.record(format_args!(
            "burst offset={offset} addr={addr:08x} linked={} data={}",
            u8::from(linked),
            HexBlock(data)
        ));
    }

    pub(super) fn capture_ram(&mut self, pc: u32, gprs: &[u32; 32], mem: &Mem) {
        if !self.is_active() {
            return;
        }
        let first = self.ram_watches.partition_point(|watch| watch.pc < pc);
        for i in first..self.ram_watches.len() {
            let GxRamWatch {
                pc: at,
                register,
                offset,
                size,
            } = self.ram_watches[i];
            if at != pc {
                break;
            }
            let addr = gprs[usize::from(register)].wrapping_add_signed(offset);
            match mem.ram(addr, usize::from(size)) {
                Some(data) => self.record(format_args!(
                    "ram at={pc:08x} base=r{register} offset={offset} addr={addr:08x} size={size} state=read data={}",
                    HexBlock(data)
                )),
                None => self.record(format_args!(
                    "ram at={pc:08x} base=r{register} offset={offset} addr={addr:08x} size={size} state=unavailable"
                )),
            }
        }
    }

    pub(super) fn memory_read(&mut self, fifo_end: u64, read: gx::FifoMemoryRead<'_>) {
        match read {
            gx::FifoMemoryRead::DisplayList {
                addr,
                size,
                payload,
            } => {
                self.display_list(gx::DisplayListCall {
                    fifo_end,
                    addr,
                    size,
                    payload,
                });
            }
            gx::FifoMemoryRead::IndexedXfWord {
                op,
                addr,
                xf,
                list_offset,
                data,
            } => {
                let context = list_offset
                    .map(|offset| format!(" list_offset={offset}"))
                    .unwrap_or_default();
                match data {
                    Some(word) => self.record(format_args!(
                        "indexed-xf fifo_end={fifo_end} op={op:02x} addr={addr:08x} xf={xf:03x}{context} data={}",
                        HexBlock(word)
                    )),
                    None => self.record(format_args!(
                        "indexed-xf fifo_end={fifo_end} op={op:02x} addr={addr:08x} xf={xf:03x}{context} state=unavailable"
                    )),
                }
            }
        }
    }

    fn display_list(&mut self, call: gx::DisplayListCall<'_>) {
        use gx::DisplayListPayload;

        let gx::DisplayListCall {
            fifo_end,
            addr,
            size,
            payload,
        } = call;
        match payload {
            DisplayListPayload::Read(data) => self.record(format_args!(
                "display-list fifo_end={fifo_end} addr={addr:08x} size={size} state=read data={}",
                HexBlock(data)
            )),
            DisplayListPayload::Unavailable => self.record(format_args!(
                "display-list fifo_end={fifo_end} addr={addr:08x} size={size} state=unavailable"
            )),
            DisplayListPayload::NestedSkipped { list_offset } => self.record(format_args!(
                "display-list fifo_end={fifo_end} addr={addr:08x} size={size} state=nested-skipped list_offset={list_offset}"
            )),
        }
    }
}

struct HexBlock<'a>(&'a [u8]);

impl fmt::Display for HexBlock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn aborted_field_and_checkpoint_restore_are_distinct_in_the_trace() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("hw-gx-trace-{}-{stamp}", std::process::id()));
        let mut trace = GxTrace::create(&path).unwrap();

        trace.begin(4, 100, 0, 0);
        trace.burst(0, 0x2000, true, &[0x11; 32]);
        trace.finish(140, 36, 32, false).unwrap();

        // Restore a checkpoint with four bytes still in the gather pipe.
        trace.reset(4);
        trace.begin(5, 90, 4, 0);
        trace.burst(0, 0x2000, false, &[0x22; 32]);
        trace.finish(130, 32, 32, true).unwrap();

        let log = std::fs::read_to_string(&path).unwrap();
        drop(trace);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            log,
            concat!(
                "gx-trace-v1\n",
                "4 begin epoch=0 cycle=100 written=0 drained=0\n",
                "4 burst offset=0 addr=00002000 linked=1 data=1111111111111111111111111111111111111111111111111111111111111111\n",
                "4 abort cycle=140 written=36 drained=32\n",
                "5 begin epoch=1 cycle=90 written=4 drained=0\n",
                "5 burst offset=0 addr=00002000 linked=0 data=2222222222222222222222222222222222222222222222222222222222222222\n",
                "5 end cycle=130 written=32 drained=32\n",
            )
        );
    }
}
