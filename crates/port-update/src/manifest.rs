//! Stable release metadata shared by update checks and installation.
#![forbid(unsafe_code)]

use super::{Download, Release, ASSET_SUFFIX, VERSION};
use serde_json::Value;

pub(super) const MAX_BYTES: u64 = 2 << 30;

fn parts(version: &str) -> Option<Vec<u64>> {
    version
        .split('.')
        .map(|s| {
            if s.bytes().all(|b| b.is_ascii_digit()) {
                s.parse().ok()
            } else {
                None
            }
        })
        .collect()
}

fn untag(tag: &str) -> &str {
    tag.strip_prefix(['v', 'V']).unwrap_or(tag)
}

/// Compare stable numeric releases, padding absent components with zeros.
/// Neither an invalid version nor a prerelease authorizes an upgrade.
pub fn is_newer(remote: &str, local: &str) -> bool {
    let (Some(mut r), Some(mut l)) = (parts(untag(remote.trim())), parts(untag(local.trim())))
    else {
        return false;
    };
    let n = r.len().max(l.len());
    r.resize(n, 0);
    l.resize(n, 0);
    r > l
}

/// HTTPS or a local HTTP test server. Reject ambiguous authorities, including
/// userinfo that could turn a loopback address into an external host.
pub fn is_web_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    if url
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\\'))
    {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match authority.split_once(':') {
        Some((host, port))
            if port.bytes().all(|b| b.is_ascii_digit())
                && port.parse::<u16>().is_ok_and(|p| p > 0) =>
        {
            host
        }
        Some(_) => return false,
        None => authority,
    };
    if host
        .split('.')
        .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    {
        return false;
    }
    scheme.eq_ignore_ascii_case("https")
        || (scheme.eq_ignore_ascii_case("http")
            && (host == "127.0.0.1" || host.eq_ignore_ascii_case("localhost")))
}

fn validate(d: &Download) -> Result<(), String> {
    if !d.name.to_ascii_lowercase().ends_with(ASSET_SUFFIX) || !is_web_url(&d.url) {
        return Err("invalid Windows release asset or URL".into());
    }
    if !(1..=MAX_BYTES).contains(&d.size) {
        return Err("missing or invalid release download size".into());
    }
    if !d
        .sha256
        .as_ref()
        .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("missing or invalid release SHA-256".into());
    }
    Ok(())
}

// Release is public and may have been cached across a restart or constructed
// independently of check_from. Always check against the running build here.
pub(super) fn for_install(release: &Release) -> Result<&Download, String> {
    if !is_newer(&release.version, VERSION) {
        return Err("the update must be a newer stable version than this build".into());
    }
    let d = release
        .download
        .as_ref()
        .ok_or("this release has no download for Windows")?;
    validate(d)?;
    Ok(d)
}

pub(super) fn parse_release(json: &str) -> Result<Release, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("invalid release JSON: {e}"))?;
    let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().trim().to_string();
    let tag = text(&v, "tag_name");
    let version = untag(&tag).to_string();
    if parts(&version).is_none()
        || ["draft", "prerelease"]
            .iter()
            .any(|k| v.get(*k).is_some_and(|flag| flag.as_bool() != Some(false)))
    {
        return Err("expected a stable numeric release tag".into());
    }
    let mut name = text(&v, "name");
    if name.is_empty() {
        name.clone_from(&version);
    }
    let page = Some(text(&v, "html_url"))
        .filter(|url| is_web_url(url))
        .unwrap_or_default();
    let mut download = None;
    if let Some(assets) = v.get("assets") {
        for a in assets.as_array().ok_or("invalid release assets")? {
            let name = text(a, "name");
            if !name.to_ascii_lowercase().ends_with(ASSET_SUFFIX) {
                continue;
            }
            if download.is_some() {
                return Err("ambiguous Windows release assets".into());
            }
            let d = Download {
                name,
                url: text(a, "browser_download_url"),
                size: a["size"].as_u64().unwrap_or_default(),
                sha256: text(a, "digest")
                    .strip_prefix("sha256:")
                    .map(str::to_ascii_lowercase),
            };
            validate(&d)?;
            download = Some(d);
        }
    }
    Ok(Release {
        version,
        name,
        notes: text(&v, "body"),
        page,
        download,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn invalid_tags_cannot_upgrade_or_make_the_local_build_look_older() {
        for tag in [
            "9..0",
            "9.",
            "9beta",
            "9.0-rc1",
            "+9",
            "vV9",
            "18446744073709551616",
        ] {
            assert!(!is_newer(tag, "1"));
            assert!(!is_newer("10", tag));
            assert!(parse_release(&json!({"tag_name":tag}).to_string()).is_err());
        }
        assert!(!is_newer("V2.0.0.0", "2"));
        assert!(is_newer("2.0.0.1", "2"));
    }

    #[test]
    fn requires_one_verifiable_windows_asset() {
        let asset = json!({"name":"port-windows-x64.zip","browser_download_url":"https://example.org/x",
            "size":12,"digest":format!("sha256:{}", "AB".repeat(32))});
        let v = json!({"tag_name":"v9","assets":[asset]});
        let parse = |v: &Value| parse_release(&v.to_string());
        let mut release = parse(&v).unwrap();
        assert_eq!(
            for_install(&release).unwrap().sha256.as_deref(),
            Some("ab".repeat(32).as_str())
        );
        release.download.as_mut().unwrap().sha256 = None;
        assert!(for_install(&release).is_err());
        for (key, value) in [
            ("digest", json!(null)),
            ("digest", json!("sha256:00")),
            ("size", json!(-1)),
            ("size", json!(MAX_BYTES + 1)),
            ("browser_download_url", json!("http://other/x")),
        ] {
            let mut bad = v.clone();
            bad["assets"][0][key] = value;
            assert!(parse(&bad).is_err());
        }
        for (key, value) in [
            ("assets", json!([asset, asset])),
            ("assets", json!({})),
            ("draft", json!(true)),
            ("prerelease", json!("false")),
        ] {
            let mut bad = v.clone();
            bad[key] = value;
            assert!(parse(&bad).is_err());
        }
    }

    #[test]
    fn rejects_ambiguous_authorities() {
        for u in [
            "https:///a",
            "http://localhost:80@other/a",
            "https://host:0",
            "https://host:65536",
            "http://localhost\\other",
            "https://user@host/a",
            "http://localhost.evil/",
        ] {
            assert!(!is_web_url(u));
        }
    }
}
