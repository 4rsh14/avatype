//! Path-safety guards for anything whose name comes from remote
//! metadata or an archive listing. Model packs themselves are single
//! gzip files installed by `avatype-core` under manifest-validated
//! names (no archive entries at all); these guards cover update
//! artifacts and any future archive-based payload, so extraction can
//! never write outside its destination directory.

use std::path::{Component, Path, PathBuf};

use crate::error::{Error, Result};

/// Validate one archive/metadata entry name and join it under `base`.
/// Rejects absolute paths, `..`/`.` components, backslashes, Windows
/// drive prefixes, NUL/control characters and empty components. The
/// result is additionally checked to stay under `base` component-wise
/// (defence in depth; no filesystem access, so no symlink races here —
/// callers must still refuse to extract through symlinked parents).
pub fn safe_join(base: &Path, entry: &str) -> Result<PathBuf> {
    validate_entry_name(entry)?;
    let mut out = base.to_path_buf();
    for part in entry.split('/') {
        out.push(part);
    }
    if !out.starts_with(base) {
        return Err(Error::Integrity(format!(
            "entry {entry:?} escapes its destination directory"
        )));
    }
    Ok(out)
}

pub fn validate_entry_name(entry: &str) -> Result<()> {
    let bad = |why: &str| {
        Err(Error::Integrity(format!(
            "unsafe archive entry {entry:?}: {why}"
        )))
    };
    if entry.is_empty() || entry.len() > 512 {
        return bad("empty or implausibly long name");
    }
    if entry.chars().any(|c| c.is_control()) {
        return bad("control characters in name");
    }
    if entry.contains('\\') {
        return bad("backslashes are not allowed");
    }
    if entry.starts_with('/') {
        return bad("absolute path");
    }
    // Windows drive / UNC-ish prefixes ("C:", "C:/...").
    let bytes = entry.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return bad("drive-absolute path");
    }
    for part in entry.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return bad("empty, '.' or '..' path component");
        }
    }
    // Belt and braces: the std component view must agree.
    for component in Path::new(entry).components() {
        if !matches!(component, Component::Normal(_)) {
            return bad("non-normal path component");
        }
    }
    Ok(())
}

/// Kind of an archive entry, as reported by whatever lists the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    /// Symlinks/hardlinks/devices/FIFOs are never extracted.
    Link,
    Other,
}

#[derive(Clone, Debug)]
pub struct ArchiveEntry {
    pub name: String,
    pub kind: EntryKind,
    pub size_bytes: u64,
}

/// Validate a whole archive listing before extracting any of it:
/// every name safe, no links/special files, no duplicate names, and
/// total uncompressed size within `max_total_bytes` (zip-bomb guard).
/// Returns the destination path for each entry, in order.
pub fn validate_archive_entries(
    base: &Path,
    entries: &[ArchiveEntry],
    max_total_bytes: u64,
) -> Result<Vec<PathBuf>> {
    let mut seen = std::collections::HashSet::new();
    let mut total: u64 = 0;
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry.kind {
            EntryKind::File | EntryKind::Directory => {}
            EntryKind::Link | EntryKind::Other => {
                return Err(Error::Integrity(format!(
                    "archive entry {:?} is a link or special file; refusing to extract",
                    entry.name
                )));
            }
        }
        if !seen.insert(entry.name.clone()) {
            return Err(Error::Integrity(format!(
                "archive repeats entry {:?}",
                entry.name
            )));
        }
        total = total.saturating_add(entry.size_bytes);
        if total > max_total_bytes {
            return Err(Error::Integrity(format!(
                "archive expands past the {max_total_bytes}-byte limit; refusing"
            )));
        }
        out.push(safe_join(base, &entry.name)?);
    }
    Ok(out)
}

/// A single safe file name (no directory part) derived from untrusted
/// input such as a URL path segment; `None` when nothing safe remains.
pub fn safe_file_name(candidate: &str) -> Option<String> {
    let name = candidate.rsplit('/').next().unwrap_or("");
    // Strip any query/fragment remnants a caller forgot to remove.
    let name = name.split(['?', '#']).next().unwrap_or("");
    if name.is_empty()
        || name.len() > 200
        || name == "."
        || name == ".."
        || name.starts_with('.')
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+'))
    {
        return None;
    }
    Some(name.to_string())
}

/// Redact a URL for logs/diagnostics: scheme + host + path only.
/// Query strings (signed-URL tokens), fragments and userinfo never
/// reach a log line.
pub fn redact_url(url: &str) -> String {
    let no_fragment = url.split('#').next().unwrap_or("");
    let no_query = no_fragment.split('?').next().unwrap_or("");
    match no_query.split_once("://") {
        Some((scheme, rest)) => {
            let rest = match rest.split_once('@') {
                // userinfo@host/... -> host/... (only when @ precedes /)
                Some((userinfo, after)) if !userinfo.contains('/') => after,
                _ => rest,
            };
            format!("{scheme}://{rest}")
        }
        None => no_query.to_string(),
    }
}

/// Validate a URL that release metadata or a caller wants us to fetch.
/// HTTPS only, except plain HTTP to a loopback host when the caller
/// explicitly allows it (local development/testing). No userinfo, no
/// whitespace/control characters, host required.
pub fn validate_fetch_url(url: &str, allow_loopback_http: bool) -> Result<()> {
    let bad = |why: &str| {
        Err(Error::InvalidArgument(format!(
            "refusing update URL {}: {why}",
            redact_url(url)
        )))
    };
    if url.is_empty() || url.len() > 4096 || url.chars().any(|c| c.is_control() || c == ' ') {
        return bad("empty, over-long or contains whitespace/control characters");
    }
    let (scheme, rest) = match url.split_once("://") {
        Some(pair) => pair,
        None => return bad("missing scheme"),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return bad("missing host");
    }
    if authority.contains('@') {
        return bad("userinfo in URLs is not allowed");
    }
    let host = authority
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
        .map(|(h, _)| h)
        .unwrap_or(authority)
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    if host.is_empty() {
        return bad("missing host");
    }
    match scheme {
        "https" => Ok(()),
        "http"
            if allow_loopback_http
                && matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1") =>
        {
            Ok(())
        }
        "http" => bad("plain HTTP is not allowed for updates; HTTPS required"),
        _ => bad("only HTTPS update URLs are allowed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_join_accepts_normal_entries() {
        let base = Path::new("/tmp/avatype-updates");
        assert_eq!(
            safe_join(base, "AvaType.app/Contents/Info.plist").unwrap(),
            base.join("AvaType.app/Contents/Info.plist")
        );
        assert_eq!(safe_join(base, "avatype").unwrap(), base.join("avatype"));
    }

    #[test]
    fn safe_join_rejects_traversal() {
        let base = Path::new("/tmp/avatype-updates");
        for entry in [
            "../evil",
            "a/../../evil",
            "a/../b",
            "/etc/passwd",
            "/tmp/avatype-updates/../evil",
            "..",
            ".",
            "./x",
            "a//b",
            "a/",
            "",
            "a\\..\\evil",
            "C:/Windows/evil",
            "c:evil",
            "a\0b",
        ] {
            assert!(safe_join(base, entry).is_err(), "must reject {entry:?}");
        }
    }

    #[test]
    fn archive_validation_rejects_links_dupes_and_bombs() {
        let base = Path::new("/tmp/avatype-updates");
        let file = |name: &str, size: u64| ArchiveEntry {
            name: name.into(),
            kind: EntryKind::File,
            size_bytes: size,
        };
        assert!(validate_archive_entries(base, &[file("a/b.txt", 10)], 100).is_ok());
        // Traversal anywhere poisons the whole archive.
        assert!(
            validate_archive_entries(base, &[file("ok.txt", 1), file("../evil", 1)], 100).is_err()
        );
        // Symlink entry.
        let link = ArchiveEntry {
            name: "link".into(),
            kind: EntryKind::Link,
            size_bytes: 0,
        };
        assert!(validate_archive_entries(base, &[link], 100).is_err());
        // Duplicate names.
        assert!(validate_archive_entries(base, &[file("a", 1), file("a", 1)], 100).is_err());
        // Zip bomb: declared expansion past the cap.
        assert!(validate_archive_entries(base, &[file("a", 60), file("b", 60)], 100).is_err());
    }

    #[test]
    fn file_name_and_url_helpers() {
        assert_eq!(
            safe_file_name("https://x.test/dl/AvaType-0.4.0.AppImage?sig=secret"),
            Some("AvaType-0.4.0.AppImage".into())
        );
        assert_eq!(safe_file_name("../evil"), Some("evil".into()));
        assert_eq!(safe_file_name(".."), None);
        assert_eq!(safe_file_name(".hidden"), None);
        assert_eq!(safe_file_name("a b.apk"), None);
        assert_eq!(
            redact_url("https://user:pass@host.test/a/b.apk?token=secret#frag"),
            "https://host.test/a/b.apk"
        );
        assert!(validate_fetch_url("https://host.test/x.json", false).is_ok());
        assert!(validate_fetch_url("http://host.test/x.json", false).is_err());
        assert!(validate_fetch_url("http://127.0.0.1:8080/x.json", true).is_ok());
        assert!(validate_fetch_url("http://127.0.0.1:8080/x.json", false).is_err());
        assert!(validate_fetch_url("https://user@host.test/x", false).is_err());
        assert!(validate_fetch_url("file:///etc/passwd", true).is_err());
        assert!(validate_fetch_url("https:///no-host", false).is_err());
    }
}
