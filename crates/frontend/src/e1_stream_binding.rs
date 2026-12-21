//! Explicit stream binding for a local E1 seeded replay.

use std::{fs, path::Path, sync::Arc};

use hle_os::{nw4r_stream::E1StreamRefill, System};

#[derive(Clone)]
pub struct Binding {
    digest: [u8; 32],
    seed_field: u64,
    seed_cycles: u64,
    partition_file_start: u64,
    file: Arc<[u8]>,
    refill: E1StreamRefill,
    source_vpbs: Vec<u32>,
}

impl Binding {
    pub fn read(path: &Path) -> Result<Self, String> {
        let error = |message: String| format!("--e1-stream-binding {}: {message}", path.display());
        let text = fs::read_to_string(path).map_err(|e| error(e.to_string()))?;
        let mut fields = text
            .parse::<toml::Table>()
            .map_err(|e| error(e.to_string()))?;
        let snapshot = fields
            .remove("brstm")
            .and_then(|value| value.as_str().map(str::to_owned))
            .filter(|name| !name.is_empty())
            .ok_or_else(|| error("expected a BRSTM snapshot path in brstm".into()))?;
        let source_vpbs = fields
            .remove("source_vpbs")
            .and_then(|value| {
                let sources = value.as_array()?;
                if !matches!(sources.len(), 1 | 2) {
                    return None;
                }
                sources
                    .iter()
                    .map(|value| u32::try_from(value.as_integer()?).ok())
                    .collect::<Option<Vec<_>>>()
            })
            .ok_or_else(|| error("expected one or two source_vpbs addresses".into()))?;
        let seed_field = integer(&mut fields, "seed_field").map_err(error)?;
        let seed_cycles = integer(&mut fields, "seed_cycles").map_err(error)?;
        let partition_file_start = integer(&mut fields, "partition_file_start").map_err(error)?;
        let refill = E1StreamRefill {
            player: integer(&mut fields, "player").map_err(error)?,
            file_stream: integer(&mut fields, "file_stream").map_err(error)?,
            offset: integer(&mut fields, "read_offset").map_err(error)?,
            bytes_per_channel: integer(&mut fields, "bytes_per_channel").map_err(error)?,
            slot: integer(&mut fields, "slot").map_err(error)?,
            bytes_read: integer(&mut fields, "bytes_read").map_err(error)?,
        };
        if let Some(key) = fields.keys().next() {
            return Err(error(format!("unknown field {key}")));
        }
        if refill.bytes_read == 0
            || refill.bytes_read > 0x4000
            || refill
                .bytes_per_channel
                .checked_mul(source_vpbs.len() as u32)
                != Some(refill.bytes_read)
        {
            return Err(error(
                "bytes_read must equal the padded channel width times the source count".into(),
            ));
        }
        let snapshot = path
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .join(snapshot);
        let file =
            fs::read(&snapshot).map_err(|e| error(format!("{}: {e}", snapshot.display())))?;
        let sha256 = port_update::install::sha256;
        let mut identity = b"E1 stream binding v1\0".to_vec();
        identity.extend(sha256(text.as_bytes()));
        identity.extend(sha256(&file));
        Ok(Self {
            digest: sha256(&identity),
            seed_field,
            seed_cycles,
            partition_file_start,
            file: file.into(),
            refill,
            source_vpbs,
        })
    }

    pub fn input_report(&self) -> String {
        let digest = port_update::install::hex(&self.digest);
        let calls = self.source_vpbs.len();
        let bytes = self.refill.bytes_read;
        format!("E1 stream binding input v1: sha256={digest} calls={calls} bytes={bytes}")
    }

    pub fn queue(&self, system: &mut System, field: u64) -> Result<(), &'static str> {
        if field != self.seed_field || system.cpu.cycles != self.seed_cycles {
            return Err("the loaded seed field or cycle differs from the captured binding");
        }
        system.queue_e1_mounted_ring_copy(
            self.partition_file_start,
            &self.file,
            self.refill,
            &self.source_vpbs,
        )
    }
}

fn integer<T: TryFrom<i64>>(fields: &mut toml::Table, key: &str) -> Result<T, String> {
    fields
        .remove(key)
        .and_then(|value| T::try_from(value.as_integer()?).ok())
        .ok_or_else(|| format!("expected a nonnegative integer in {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn binding_reads_hex_addresses_and_snapshot_relative_to_the_manifest() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("e1-stream-binding-{}-{stamp}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("binding.toml");
        let file = dir.join("snapshot.brstm");
        fs::write(&file, b"authored test bytes").unwrap();
        let text = concat!(
            "brstm = 'snapshot.brstm'\nseed_field = 18\nseed_cycles = 12345\n",
            "partition_file_start = 0x8000\nplayer = 0x8000a000\nfile_stream = 0x8000c000\n",
            "read_offset = 0x140\nbytes_per_channel = 32\nslot = 1\nbytes_read = 32\n",
            "source_vpbs = [0x80012000]\n",
        );
        fs::write(&path, text).unwrap();
        let binding = Binding::read(&path).unwrap();
        assert_eq!(&*binding.file, b"authored test bytes");
        assert_eq!((binding.seed_field, binding.seed_cycles), (18, 12345));
        assert_eq!(binding.partition_file_start, 0x8000);
        assert_eq!(binding.refill.player, 0x8000_a000);
        assert_eq!(binding.source_vpbs, [0x8001_2000]);
        assert_eq!(
            binding.input_report(),
            concat!(
                "E1 stream binding input v1: sha256=",
                "355da02d1d7695737c782c3351dcc984c3725ed465b70dd5555e39f2a83a7ae7",
                " calls=1 bytes=32"
            )
        );
        fs::write(&file, b"changed test bytes").unwrap();
        assert_ne!(
            Binding::read(&path).unwrap().input_report(),
            binding.input_report()
        );
        fs::write(&path, text.replace("bytes_read = 32", "bytes_read = 64")).unwrap();
        assert!(Binding::read(&path).err().unwrap().contains("bytes_read"));
        fs::remove_file(file).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
