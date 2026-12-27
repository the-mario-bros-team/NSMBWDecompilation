use super::super::{hex, install, sha256, verify};
use crate::Download;
use std::{fs, path::PathBuf};

fn release(bytes: &[u8]) -> Download {
    Download {
        name: "release-windows-x64.zip".into(),
        url: "https://example.org/release".into(),
        size: bytes.len() as u64,
        sha256: Some(hex(&sha256(bytes))),
    }
}

#[test]
fn every_single_bit_change_rejects() {
    let body = [0x5a; 65];
    let d = release(&body);
    for n in 0..body.len() * 8 {
        let mut altered = body;
        altered[n / 8] ^= 1 << (n % 8);
        assert!(verify(&d, &altered).unwrap_err().contains("SHA-256"));
    }
}
#[test]
fn missing_digest_rejects_matching_size() {
    let mut d = release(b"ok");
    d.sha256 = None;
    assert!(verify(&d, b"ok").is_err());
}
#[test]
fn no_whitespace_or_prefix_in_digest() {
    let mut d = release(b"body");
    let valid = d.sha256.take().unwrap();
    for bad in [
        format!("{valid} "),
        format!("sha256:{valid}"),
        valid[..63].to_owned(),
    ] {
        d.sha256 = Some(bad);
        assert!(verify(&d, b"body").is_err());
    }
}
#[test]
fn uppercase_digest_is_accepted() {
    let mut d = release(b"body");
    d.sha256.as_mut().unwrap().make_ascii_uppercase();
    verify(&d, b"body").unwrap();
}
#[test]
fn appended_bytes_reject_before_digest() {
    let d = release(b"body");
    assert!(verify(&d, b"body\0").unwrap_err().contains("incomplete"));
}

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn fixture(label: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("install-{}-{label}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let f = Fixture(root);
    fs::create_dir(f.0.join("stage")).unwrap();
    fs::write(f.0.join("app"), b"v1").unwrap();
    fs::write(f.0.join("stage/app"), b"v2").unwrap();
    f
}
impl Fixture {
    fn run(&self, names: &[&str]) -> Result<(), String> {
        install(
            &self.0.join("stage"),
            &self.0,
            &names.iter().map(PathBuf::from).collect::<Vec<_>>(),
        )
    }
    fn restored(&self) {
        assert_eq!(fs::read(self.0.join("app")).unwrap(), b"v1");
        assert!(!self.0.join("app.old").exists());
    }
}

#[test]
fn rollback_removes_new_files_and_restores_replacements() {
    let f = fixture("mixed");
    fs::write(f.0.join("stage/new"), b"new").unwrap();
    assert!(f.run(&["app", "new", "absent"]).is_err());
    f.restored();
    assert!(!f.0.join("new").exists());
}
#[test]
fn blocked_parent_triggers_rollback() {
    let f = fixture("parent");
    fs::write(f.0.join("bin"), b"keep").unwrap();
    fs::create_dir(f.0.join("stage/bin")).unwrap();
    fs::write(f.0.join("stage/bin/tool"), b"new").unwrap();
    assert!(f.run(&["app", "bin/tool"]).is_err());
    f.restored();
    assert_eq!(fs::read(f.0.join("bin")).unwrap(), b"keep");
}
#[test]
fn installed_directory_is_never_replaced() {
    let f = fixture("directory");
    fs::create_dir(f.0.join("user")).unwrap();
    fs::write(f.0.join("user/save"), b"save").unwrap();
    fs::write(f.0.join("stage/user"), b"file").unwrap();
    assert!(f.run(&["app", "user"]).is_err());
    f.restored();
    assert_eq!(fs::read(f.0.join("user/save")).unwrap(), b"save");
}
#[test]
fn staged_directory_cannot_replace_executable() {
    let f = fixture("badstage");
    fs::create_dir(f.0.join("stage/tool")).unwrap();
    fs::write(f.0.join("tool"), b"old").unwrap();
    assert!(f.run(&["app", "tool"]).is_err());
    f.restored();
    assert_eq!(fs::read(f.0.join("tool")).unwrap(), b"old");
}
#[test]
fn rollback_leaves_numbered_backups_intact() {
    let f = fixture("backups");
    for ext in ["old", "old1", "old2"] {
        fs::write(f.0.join(format!("app.{ext}")), ext).unwrap();
    }
    assert!(f.run(&["app", "missing"]).is_err());
    assert_eq!(fs::read(f.0.join("app")).unwrap(), b"v1");
    for ext in ["old", "old1", "old2"] {
        assert_eq!(
            fs::read_to_string(f.0.join(format!("app.{ext}"))).unwrap(),
            ext
        );
    }
    assert!(!f.0.join("app.old3").exists());
}
