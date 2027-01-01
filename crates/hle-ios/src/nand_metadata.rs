//! Durable Wii FS attributes and child insertion order, outside the NAND tree.
//!
//! The pending operation and previous table share one atomically replaced
//! file. Recovery uses the host namespace to settle an interrupted IPC call.
//! The lock serializes IOS instances using the same NAND folder.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::{Component, Path, PathBuf};

use crate::nand::Identity;

const LEGACY_VERSION: &[u8] = b"NA01";
const VERSION: &[u8] = b"NA02";
// More than the Wii's inode capacity even with long keys.
const MAX_INDEX_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Attributes {
    owner: u32,
    group: u16,
    owner_mode: u8,
    group_mode: u8,
    other_mode: u8,
    flags: u8,
}

impl Default for Attributes {
    fn default() -> Self {
        Self {
            owner: 0x1000,
            group: 0,
            owner_mode: 3,
            group_mode: 3,
            other_mode: 3,
            flags: 0,
        }
    }
}

// NA01 and NA02 store the two big-endian IDs followed by the four
// attribute bytes, without the IPC path or the compiler's padding.
fn decode_attributes(bytes: [u8; 10]) -> Attributes {
    Attributes {
        owner: u32::from_be_bytes(bytes[..4].try_into().unwrap()),
        group: u16::from_be_bytes(bytes[4..6].try_into().unwrap()),
        owner_mode: bytes[6],
        group_mode: bytes[7],
        other_mode: bytes[8],
        flags: bytes[9],
    }
}

// Existing recovery fixtures use the original ten-byte constructor.
#[cfg(test)]
use decode_attributes as Attributes;

impl Attributes {
    fn packed(self) -> [u8; 10] {
        let mut bytes = [0; 10];
        bytes[..4].copy_from_slice(&self.owner.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.group.to_be_bytes());
        bytes[6..].copy_from_slice(&[
            self.owner_mode,
            self.group_mode,
            self.other_mode,
            self.flags,
        ]);
        bytes
    }

    pub(crate) fn owner(self) -> u32 {
        self.owner
    }

    pub(crate) fn with_identity(mut self, identity: Option<Identity>) -> Self {
        if let Some(identity) = identity {
            self.owner = identity.uid;
            self.group = identity.gid;
        }
        self
    }

    fn allows(self, identity: Identity, mode: u8) -> bool {
        let granted = if self.owner == identity.uid {
            self.owner_mode
        } else if self.group == identity.gid {
            self.group_mode
        } else {
            self.other_mode
        };
        granted & mode == mode
    }

    /// Create commands carry modes and flags. IOS supplies the owner and
    /// group, which use this port's existing title identity defaults.
    pub(crate) fn from_ipc(record: &[u8], creating: bool) -> Self {
        let mut bytes = Self::default().packed();
        if !creating {
            bytes[..6].copy_from_slice(&record[..6]);
        }
        bytes[6..].copy_from_slice(&record[0x46..0x4a]);
        decode_attributes(bytes)
    }

    pub(crate) fn write_ipc(self, record: &mut [u8]) {
        let bytes = self.packed();
        record[..6].copy_from_slice(&bytes[..6]);
        record[0x46..0x4a].copy_from_slice(&bytes[6..]);
    }
}

pub(crate) enum Mutation {
    Create(PathBuf, Attributes),
    Remove(PathBuf),
    Move {
        from: PathBuf,
        to: PathBuf,
        replaced: Option<PathBuf>,
    },
}

#[derive(Default)]
struct Table {
    entries: BTreeMap<PathBuf, Attributes>,
    pending: Option<Mutation>,
    insertion_order: Vec<PathBuf>,
}

pub(crate) struct Metadata {
    root: PathBuf,
    path: PathBuf,
    table: Table,
    _lock: File,
}

impl Metadata {
    pub(crate) fn open(root: &Path) -> io::Result<Self> {
        let root = fs::canonicalize(root)?;
        let name = root.file_name().ok_or_else(invalid)?;
        let mut filename = std::ffi::OsString::from(".hle-ios-");
        filename.push(name);
        filename.push(".attrs");
        let path = root.with_file_name(&filename);
        filename.push(".lock");
        let lock_path = root.with_file_name(filename);
        check_private_file(&lock_path)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        lock.lock()?;

        check_private_file(&path)?;
        let table = match File::open(&path) {
            Ok(file) => {
                let mut bytes = Vec::new();
                file.take(MAX_INDEX_BYTES + 1).read_to_end(&mut bytes)?;
                if bytes.len() as u64 > MAX_INDEX_BYTES {
                    return Err(invalid());
                }
                Table::decode(&bytes)?
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Table::default(),
            Err(error) => return Err(error),
        };
        let mut store = Self {
            root,
            path,
            table,
            _lock: lock,
        };
        if store.table.pending.is_some() {
            store.settle(true)?;
            // Reading remains possible when the existing intent can be
            // recovered but cleaning it up fails. The next mutation retries.
            let _ = store.save();
        }
        Ok(store)
    }

    /// Selects the mounted title's UID while holding the shared NAND lock.
    /// An existing table can acquire a new assignment during the mount.
    pub(crate) fn title_identity(&self, title: u64, gid: u16) -> io::Result<Option<Identity>> {
        const FIRST_PPC_UID: u32 = 0x1000;
        const SYSTEM_MENU: u64 = 0x0000_0001_0000_0002;
        let path = self.root.join("sys/uid.sys");
        match crate::nand::usage_metadata(&self.root, &path) {
            Ok(meta) if !meta.is_file() => return Ok(None),
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidInput
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error),
            Ok(_) => {}
        }
        let mut bytes = fs::read(&path)?;
        let (records, remainder) = bytes.as_chunks::<12>();
        if !remainder.is_empty() {
            return Ok(None);
        }

        let mut assigned_uid = None;
        let mut known_uids = BTreeSet::new();
        let mut known_titles = BTreeSet::new();
        for entry in records {
            let entry_title = u64::from_be_bytes(entry[..8].try_into().unwrap());
            let uid = u32::from_be_bytes(entry[8..].try_into().unwrap());
            if uid < FIRST_PPC_UID || !known_uids.insert(uid) || !known_titles.insert(entry_title) {
                return Ok(None);
            }
            if entry_title == title {
                assigned_uid = Some(uid);
            }
        }
        if let Some(uid) = assigned_uid {
            return Ok(Some(Identity { uid, gid }));
        }

        let uid = if let Some(&last) = known_uids.last() {
            let Some(next) = last.checked_add(1) else {
                return Ok(None);
            };
            next
        } else if title != SYSTEM_MENU {
            // IOS reserves the first PPC assignment for the System Menu.
            bytes.extend_from_slice(&SYSTEM_MENU.to_be_bytes());
            bytes.extend_from_slice(&FIRST_PPC_UID.to_be_bytes());
            FIRST_PPC_UID + 1
        } else {
            FIRST_PPC_UID
        };
        bytes.extend_from_slice(&title.to_be_bytes());
        bytes.extend_from_slice(&uid.to_be_bytes());
        super::commit_nand_file(&path, &bytes)?;
        Ok(Some(Identity { uid, gid }))
    }

    pub(crate) fn attributes(&self, path: &Path) -> io::Result<Attributes> {
        let key = self.existing_key(path)?;
        Ok(self.table.entries.get(&key).copied().unwrap_or_default())
    }

    pub(crate) fn require_access(
        &self,
        path: &Path,
        identity: Option<Identity>,
        mode: u8,
    ) -> io::Result<()> {
        if let Some(identity) = identity {
            if !self.attributes(path)?.allows(identity, mode) {
                return Err(ErrorKind::PermissionDenied.into());
            }
        }
        Ok(())
    }

    pub(crate) fn require_parent_access(
        &self,
        path: &Path,
        identity: Option<Identity>,
        mode: u8,
    ) -> io::Result<()> {
        self.require_access(path.parent().ok_or_else(invalid)?, identity, mode)
    }

    pub(crate) fn sort_directory(&self, path: &Path, names: &mut [String]) -> io::Result<()> {
        let parent = self.existing_key(path)?;
        let positions: BTreeMap<_, _> = self
            .table
            .insertion_order
            .iter()
            .enumerate()
            .filter(|(_, key)| key.parent() == Some(parent.as_path()))
            .filter_map(|(position, key)| key.file_name().map(|name| (name, position)))
            .collect();
        let position = |name: &str| positions.get(OsStr::new(name));
        names.sort_by(|a, b| position(b).cmp(&position(a)).then_with(|| a.cmp(b)));
        Ok(())
    }

    pub(crate) fn set(&mut self, path: &Path, attributes: Attributes) -> io::Result<()> {
        let key = self.existing_key(path)?;
        if self.table.entries.get(&key).copied().unwrap_or_default() == attributes {
            return Ok(());
        }
        self.update(key, attributes);
        self.save()
    }

    pub(crate) fn create(
        &mut self,
        path: &Path,
        attributes: Attributes,
        dir: bool,
    ) -> io::Result<()> {
        if self.present_key(path)?.is_some() {
            return Err(ErrorKind::AlreadyExists.into());
        }
        let key = self.new_key(path)?;
        self.apply(Mutation::Create(key, attributes), || {
            if dir {
                fs::create_dir(path)
            } else {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(path)
                    .map(drop)
            }
        })
    }

    pub(crate) fn remove(&mut self, path: &Path) -> io::Result<()> {
        let key = self.existing_key(path)?;
        self.apply(Mutation::Remove(key), || {
            if path.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
        })
    }

    pub(crate) fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let old = self.existing_key(from)?;
        let new = self.new_key(to)?;
        let replaced = self.present_key(to)?;
        self.apply(
            Mutation::Move {
                from: old,
                to: new,
                replaced,
            },
            || fs::rename(from, to),
        )
    }

    fn apply(
        &mut self,
        change: Mutation,
        operation: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.table.pending = Some(change);
        self.save()?;
        let result = operation();
        // A durable intent already describes the host operation. Once it runs,
        // an unavailable metadata disk can delay clearing the intent without
        // losing the update or turning a successful create into a retry.
        if self.settle(result.is_ok()).is_ok() {
            let _ = self.save();
        }
        result
    }

    fn settle(&mut self, changed: bool) -> io::Result<()> {
        match self.table.pending.take() {
            Some(Mutation::Create(path, attrs)) if changed => {
                if let Some(key) = self.present_key(&self.root.join(path))? {
                    self.table.insertion_order.retain(|old| old != &key);
                    self.table.insertion_order.push(key.clone());
                    self.update(key, attrs);
                }
            }
            Some(Mutation::Remove(path)) => {
                // Recursive deletes can remove some entries before failing.
                let descendants: BTreeSet<_> = self
                    .table
                    .entries
                    .keys()
                    .chain(&self.table.insertion_order)
                    .filter(|key| key.starts_with(&path))
                    .collect();
                let stale = descendants
                    .into_iter()
                    .filter_map(|key| match self.present_key(&self.root.join(key)) {
                        Ok(Some(_)) => None,
                        Ok(None) => Some(Ok(key.clone())),
                        Err(error) => Some(Err(error)),
                    })
                    .collect::<io::Result<BTreeSet<_>>>()?;
                self.table
                    .insertion_order
                    .retain(|key| !stale.contains(key));
                for key in stale {
                    self.table.entries.remove(&key);
                }
            }
            Some(Mutation::Move { from, to, replaced }) if changed => {
                // A failed rename leaves the source in place. Checking its
                // actual spelling also handles a case-only rename on Windows.
                if self.present_key(&self.root.join(&from))?.as_ref() == Some(&from) {
                    return Ok(());
                }
                if let Some(destination) = self.present_key(&self.root.join(&to))? {
                    let mut moved = Vec::new();
                    self.table.entries.retain(|key, attrs| {
                        if let Ok(suffix) = key.strip_prefix(&from) {
                            moved.push((destination.join(suffix), *attrs));
                            return false;
                        }
                        !key.starts_with(&destination)
                            && !replaced.as_ref().is_some_and(|old| key.starts_with(old))
                    });
                    self.table.entries.extend(moved);
                    let order = &mut self.table.insertion_order;
                    order.retain_mut(|key| {
                        if replaced.as_ref() == Some(key) {
                            *key = destination.clone();
                            true
                        } else if key == &from {
                            false
                        } else if let Ok(suffix) = key.strip_prefix(&from) {
                            *key = destination.join(suffix);
                            true
                        } else {
                            !key.starts_with(&destination)
                                && !replaced.as_ref().is_some_and(|old| key.starts_with(old))
                        }
                    });
                    // A move to an unused name inserts a new child. Replacing
                    // an existing child keeps that child's position.
                    if replaced.is_none() {
                        order.push(destination);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn update(&mut self, key: PathBuf, attrs: Attributes) {
        if attrs == Attributes::default() {
            self.table.entries.remove(&key);
        } else {
            self.table.entries.insert(key, attrs);
        }
    }

    fn save(&self) -> io::Result<()> {
        // Unlike a guest file, the private index must never write through
        // a pre-existing link to an unrelated entry.
        check_private_file(&self.path)?;
        let bytes = self.table.encode()?;
        if bytes.len() as u64 > MAX_INDEX_BYTES {
            return Err(invalid());
        }
        super::commit_nand_file(&self.path, &bytes)
    }

    fn existing_key(&self, path: &Path) -> io::Result<PathBuf> {
        let meta = fs::symlink_metadata(path)?;
        if crate::nand::is_link(&meta) {
            return self.new_key(path);
        }
        fs::canonicalize(path)?
            .strip_prefix(&self.root)
            .map(Path::to_owned)
            .map_err(|_| invalid())
    }

    fn new_key(&self, path: &Path) -> io::Result<PathBuf> {
        let parent = fs::canonicalize(path.parent().ok_or_else(invalid)?)?;
        let parent = parent.strip_prefix(&self.root).map_err(|_| invalid())?;
        let name = path.file_name().ok_or_else(invalid)?;
        #[cfg(windows)]
        let name = {
            let verbatim = matches!(path.components().next(), Some(Component::Prefix(prefix)) if prefix.kind().is_verbatim());
            if verbatim {
                name
            } else {
                // Canonicalized parents use verbatim paths. Reproduce the
                // ordinary Win32 spelling before rebuilding the durable key.
                let normalized = name
                    .to_str()
                    .ok_or_else(invalid)?
                    .trim_end_matches(['.', ' ']);
                if !valid_component(normalized) {
                    return Err(invalid());
                }
                std::ffi::OsStr::new(normalized)
            }
        };
        Ok(parent.join(name))
    }

    fn present_key(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        match self.existing_key(path) {
            Ok(key) => Ok(Some(key)),
            Err(error)
                if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

fn check_private_file(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !crate::nand::is_link(&meta) => Ok(()),
        Ok(_) => Err(invalid()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

impl Table {
    fn encode(&self) -> io::Result<Vec<u8>> {
        let mut bytes = if self.insertion_order.is_empty() {
            LEGACY_VERSION.to_vec()
        } else {
            VERSION.to_vec()
        };
        let count = u32::try_from(self.entries.len()).map_err(|_| invalid())?;
        bytes.extend_from_slice(&count.to_be_bytes());
        for (key, attrs) in &self.entries {
            put_key(&mut bytes, key)?;
            bytes.extend_from_slice(&attrs.packed());
        }
        match &self.pending {
            None => bytes.push(0),
            Some(Mutation::Create(path, attrs)) => {
                bytes.push(1);
                put_key(&mut bytes, path)?;
                bytes.extend_from_slice(&attrs.packed());
            }
            Some(Mutation::Remove(path)) => {
                bytes.push(2);
                put_key(&mut bytes, path)?;
            }
            Some(Mutation::Move { from, to, replaced }) => {
                bytes.push(3);
                put_key(&mut bytes, from)?;
                put_key(&mut bytes, to)?;
                bytes.push(u8::from(replaced.is_some()));
                if let Some(key) = replaced {
                    put_key(&mut bytes, key)?;
                }
            }
        }
        if !self.insertion_order.is_empty() {
            let count = u32::try_from(self.insertion_order.len()).map_err(|_| invalid())?;
            bytes.extend_from_slice(&count.to_be_bytes());
            for key in &self.insertion_order {
                put_key(&mut bytes, key)?;
            }
        }
        Ok(bytes)
    }

    fn decode(mut bytes: &[u8]) -> io::Result<Self> {
        let has_order = bytes.starts_with(VERSION);
        bytes = bytes
            .strip_prefix(if has_order { VERSION } else { LEGACY_VERSION })
            .ok_or_else(invalid)?;
        let count = u32::from_be_bytes(take(&mut bytes)?) as usize;
        if count > bytes.len() / 12 {
            return Err(invalid());
        }
        let mut entries = BTreeMap::new();
        for _ in 0..count {
            let key = read_key(&mut bytes)?;
            let attributes = decode_attributes(take(&mut bytes)?);
            if entries.insert(key, attributes).is_some() {
                return Err(invalid());
            }
        }
        let pending = match take::<1>(&mut bytes)?[0] {
            0 => None,
            1 => Some(Mutation::Create(
                operation_key(&mut bytes)?,
                decode_attributes(take(&mut bytes)?),
            )),
            2 => Some(Mutation::Remove(operation_key(&mut bytes)?)),
            3 => {
                let from = operation_key(&mut bytes)?;
                let to = operation_key(&mut bytes)?;
                let replaced = match take::<1>(&mut bytes)?[0] {
                    0 => None,
                    1 => Some(operation_key(&mut bytes)?),
                    _ => return Err(invalid()),
                };
                Some(Mutation::Move { from, to, replaced })
            }
            _ => return Err(invalid()),
        };
        let mut insertion_order = Vec::new();
        if has_order {
            let count = u32::from_be_bytes(take(&mut bytes)?) as usize;
            if count > bytes.len() / 3 {
                return Err(invalid());
            }
            for _ in 0..count {
                insertion_order.push(operation_key(&mut bytes)?);
            }
            let unique: BTreeSet<_> = insertion_order.iter().collect();
            if unique.len() != insertion_order.len() {
                return Err(invalid());
            }
        }
        if !bytes.is_empty() {
            return Err(invalid());
        }
        Ok(Self {
            entries,
            pending,
            insertion_order,
        })
    }
}

fn put_key(bytes: &mut Vec<u8>, key: &Path) -> io::Result<()> {
    let mut path = String::new();
    for component in key.components() {
        let Component::Normal(part) = component else {
            return Err(invalid());
        };
        if !path.is_empty() {
            path.push('/');
        }
        let part = part
            .to_str()
            .filter(|part| valid_component(part))
            .ok_or_else(invalid)?;
        path.push_str(part);
    }
    let len = u16::try_from(path.len()).map_err(|_| invalid())?;
    bytes.extend_from_slice(&len.to_be_bytes());
    bytes.extend_from_slice(path.as_bytes());
    Ok(())
}

fn read_key(bytes: &mut &[u8]) -> io::Result<PathBuf> {
    let len = u16::from_be_bytes(take(bytes)?) as usize;
    let (path, rest) = bytes.split_at_checked(len).ok_or_else(invalid)?;
    *bytes = rest;
    let path = std::str::from_utf8(path).map_err(|_| invalid())?;
    let mut key = PathBuf::new();
    if !path.is_empty() {
        for part in path.split('/') {
            if !valid_component(part) {
                return Err(invalid());
            }
            key.push(part);
        }
    }
    Ok(key)
}

fn valid_component(part: &str) -> bool {
    !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':', '\0'])
}

fn operation_key(bytes: &mut &[u8]) -> io::Result<PathBuf> {
    let key = read_key(bytes)?;
    if key.as_os_str().is_empty() {
        Err(invalid())
    } else {
        Ok(key)
    }
}

fn take<const N: usize>(bytes: &mut &[u8]) -> io::Result<[u8; N]> {
    let (head, rest) = bytes.split_first_chunk::<N>().ok_or_else(invalid)?;
    *bytes = rest;
    Ok(*head)
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid NAND metadata")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn index_and_pending_create_keep_their_original_bytes() {
        let mut prefix = b"NA01\x00\x00\x00\x01\x00\x01a".to_vec();
        prefix.extend_from_slice(&[0x89, 0xab, 0xcd, 0xef, 0x45, 0x67, 1, 2, 0, 0xf0]);
        prefix.extend_from_slice(b"\x01\x00\x01b");
        prefix.extend_from_slice(&[0, 0, 0x10, 0x12, 0x89, 0xab, 3, 1, 2, 0xff]);
        for ordered in [false, true] {
            let mut bytes = prefix.clone();
            if ordered {
                bytes[3] = b'2';
                bytes.extend_from_slice(b"\x00\x00\x00\x01\x00\x01a");
            }
            let table = Table::decode(&bytes).unwrap();
            assert_eq!(table.entries[Path::new("a")].owner(), 0x89ab_cdef);
            let Some(Mutation::Create(path, attrs)) = &table.pending else {
                panic!("missing pending create");
            };
            assert_eq!(path, Path::new("b"));
            assert_eq!(attrs.owner(), 0x1012);
            assert_eq!(table.encode().unwrap(), bytes);
            for end in 0..bytes.len() {
                assert!(
                    Table::decode(&bytes[..end]).is_err(),
                    "accepted {end} bytes"
                );
            }
        }
    }

    #[test]
    fn ipc_and_identity_preserve_permissions_and_unrelated_bytes() {
        let owner = Identity {
            uid: 0x8123_4567,
            gid: 0x89ab,
        };
        let group = Identity {
            uid: 2,
            gid: owner.gid,
        };
        let other = Identity { uid: 3, gid: 4 };
        for size in [0x4a, 0x4c] {
            for mode in 0u8..64 {
                let mut record = vec![0x5a; size];
                let rights = [mode >> 4, mode >> 2 & 3, mode & 3];
                record[..6].copy_from_slice(&[0x81, 0x23, 0x45, 0x67, 0x89, 0xab]);
                record[0x46..0x49].copy_from_slice(&rights);
                record[0x49] = 0xc0 | mode;
                let attrs = Attributes::from_ipc(&record, false);
                let created = Attributes::from_ipc(&record, true);
                assert_eq!(created.owner(), 0x1000);
                assert_eq!(created.with_identity(Some(owner)), attrs);
                let mut out = vec![0xa5; size];
                attrs.write_ipc(&mut out);
                assert_eq!(&out[..6], &record[..6]);
                assert_eq!(&out[6..0x46], &[0xa5; 64]);
                assert_eq!(&out[0x46..0x4a], &record[0x46..0x4a]);
                assert!(out[0x4a..].iter().all(|&b| b == 0xa5));
                for (id, allowed) in [owner, group, other].into_iter().zip(rights) {
                    for requested in 0..=3 {
                        assert_eq!(
                            attrs.allows(id, requested),
                            allowed & requested == requested
                        );
                    }
                }
            }
        }
    }

    struct Fixture(PathBuf);

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn recovers_namespace_intents_before_and_after_host_operations() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let parent = std::env::temp_dir().join(format!("ios-attrs-{}-{stamp}", std::process::id()));
        fs::create_dir(&parent).unwrap();
        let fixture = Fixture(parent);
        let root = fixture.0.join("nand");
        fs::create_dir(&root).unwrap();
        let old = root.join("old");
        let new = root.join("new");
        fs::create_dir(&old).unwrap();
        let attributes = Attributes([0, 0, 0x10, 7, 9, 8, 1, 2, 3, 4]);
        let move_record = || Mutation::Move {
            from: "old".into(),
            to: "new".into(),
            replaced: None,
        };

        let mut storage = Metadata::open(&root).unwrap();
        storage.create(&old.join("one"), attributes, false).unwrap();
        storage.create(&old.join("two"), attributes, false).unwrap();
        let names = |storage: &Metadata, dir: &Path| {
            let mut names = ["one".to_owned(), "two".to_owned()];
            storage.sort_directory(dir, &mut names).unwrap();
            names
        };
        storage.table.pending = Some(move_record());
        storage.save().unwrap();
        drop(storage);

        let mut storage = Metadata::open(&root).unwrap();
        assert_eq!(storage.attributes(&old.join("one")).unwrap(), attributes);
        assert_eq!(names(&storage, &old), ["two", "one"]);
        assert_eq!(
            storage.attributes(&new.join("one")).unwrap_err().kind(),
            ErrorKind::NotFound
        );
        storage.table.pending = Some(move_record());
        storage.save().unwrap();
        fs::rename(&old, &new).unwrap();
        drop(storage);

        let mut storage = Metadata::open(&root).unwrap();
        assert_eq!(storage.attributes(&new.join("two")).unwrap(), attributes);
        assert_eq!(names(&storage, &new), ["two", "one"]);
        assert!(!storage.table.entries.contains_key(Path::new("old/one")));
        storage.table.pending = Some(Mutation::Remove("new".into()));
        storage.save().unwrap();
        fs::remove_file(new.join("one")).unwrap();
        drop(storage);

        let mut storage = Metadata::open(&root).unwrap();
        assert!(!storage.table.entries.contains_key(Path::new("new/one")));
        assert!(!storage
            .table
            .insertion_order
            .contains(&PathBuf::from("new/one")));
        assert_eq!(storage.attributes(&new.join("two")).unwrap(), attributes);
        storage.table.pending = Some(Mutation::Create("new/one".into(), attributes));
        storage.save().unwrap();
        fs::write(new.join("one"), b"replacement").unwrap();
        drop(storage);

        let storage = Metadata::open(&root).unwrap();
        assert_eq!(storage.attributes(&new.join("one")).unwrap(), attributes);
        assert_eq!(names(&storage, &new), ["one", "two"]);
        assert_eq!(fs::read(new.join("one")).unwrap(), b"replacement");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    }

    #[test]
    fn ios_recovers_a_rename_before_generating_system_files() {
        let fixture = crate::tests::Fixture::new();
        let disc = fixture.disc();
        let root = fixture.0.join("nand");
        drop(crate::Ios::new(&disc, root.clone(), 0).unwrap());
        let old = PathBuf::from("shared2/sys/SYSCONF");
        let new = PathBuf::from("shared2/sys/SYSCONF.old");
        let custom = Attributes([0, 0, 0x10, 7, 0, 8, 1, 2, 3, 4]);
        let mut metadata = Metadata::open(&root).unwrap();
        metadata.set(&root.join(&old), custom).unwrap();
        metadata.table.pending = Some(Mutation::Move {
            from: old.clone(),
            to: new.clone(),
            replaced: None,
        });
        metadata.save().unwrap();
        fs::rename(root.join(&old), root.join(&new)).unwrap();
        drop(metadata);

        let _ios = crate::Ios::new(&disc, root.clone(), 0).unwrap();
        let metadata = Metadata::open(&root).unwrap();
        assert_eq!(metadata.attributes(&root.join(new)).unwrap(), custom);
        assert_eq!(
            metadata.attributes(&root.join(old)).unwrap(),
            Attributes::default()
        );
    }

    #[cfg(windows)]
    #[test]
    fn recover_uses_the_win32_entry_spelling_for_trailing_dots() {
        let fixture = crate::tests::Fixture::new();
        let root = fixture.0.join("nand");
        fs::create_dir(&root).unwrap();
        let attrs = Attributes([0, 0, 0x10, 7, 0, 8, 1, 2, 3, 4]);
        let mut metadata = Metadata::open(&root).unwrap();
        metadata.create(&root.join("test."), attrs, false).unwrap();
        assert_eq!(metadata.attributes(&root.join("test")).unwrap(), attrs);
        metadata
            .rename(&root.join("test"), &root.join("new."))
            .unwrap();
        assert_eq!(metadata.attributes(&root.join("new")).unwrap(), attrs);
    }
}
