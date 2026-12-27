//! Verified, resumable, atomic model downloads.
//!
//! A pack file is downloaded to `<install_as>.gz.part`, resumed with an
//! HTTP Range request when possible, verified against the manifest
//! SHA-256, decompressed to a temp file and atomically renamed into
//! place. A corrupt or partial file is never visible as installed.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::manifest::{Manifest, Pack, PackFile};
use crate::{Error, Result};

#[derive(Clone, Debug)]
pub enum Progress {
    Downloading { file: String, done: u64, total: u64 },
    Verifying { file: String },
    Installing { file: String },
    Done { file: String },
    AlreadyInstalled { file: String },
}

pub struct ModelManager {
    pub dir: PathBuf,
    pub manifest: Manifest,
}

/// Platform-conventional model directory.
/// Linux: ~/.local/share/avatype/models, Windows: %LOCALAPPDATA%/AvaType/models,
/// macOS: ~/Library/Application Support/AvaType/models.
/// Mobile shells pass their app-private directory explicitly.
pub fn default_model_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("AvaType").join("models");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/AvaType/models");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("avatype").join("models");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/avatype/models")
}

impl ModelManager {
    pub fn new(dir: PathBuf, manifest: Manifest) -> Self {
        Self { dir, manifest }
    }

    pub fn with_default_dir() -> Result<Self> {
        Ok(Self::new(default_model_dir(), Manifest::embedded()?))
    }

    pub fn installed_path(&self, file: &PackFile) -> PathBuf {
        self.dir.join(&file.install_as)
    }

    pub fn is_installed(&self, pack: &Pack) -> bool {
        pack.files
            .iter()
            .filter(|f| !f.optional)
            .all(|f| self.installed_path(f).is_file())
    }

    /// Install every missing file of a pack. `cancel` is polled during
    /// download; partial downloads stay as .part for later resume.
    pub fn ensure_pack(
        &self,
        pack: &Pack,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        for file in &pack.files {
            if self.installed_path(file).is_file() {
                on_progress(Progress::AlreadyInstalled {
                    file: file.install_as.clone(),
                });
                continue;
            }
            self.install_file(file, cancel, on_progress)?;
        }
        Ok(())
    }

    fn install_file(
        &self,
        file: &PackFile,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(Progress),
    ) -> Result<()> {
        let part = self.dir.join(format!("{}.gz.part", file.install_as));
        let url = self.manifest.file_url(file)?;
        download_resumable(&url, &part, file.bytes, cancel, &mut |done| {
            on_progress(Progress::Downloading {
                file: file.install_as.clone(),
                done,
                total: file.bytes,
            })
        })?;

        on_progress(Progress::Verifying {
            file: file.install_as.clone(),
        });
        let actual = sha256_file(&part)?;
        if actual != file.sha256.to_lowercase() {
            // Never keep a corrupt download around to be resumed into.
            let _ = std::fs::remove_file(&part);
            return Err(Error::Msg(format!(
                "checksum mismatch for {}: expected {}, got {}",
                file.path, file.sha256, actual
            )));
        }

        on_progress(Progress::Installing {
            file: file.install_as.clone(),
        });
        install_gz_atomically(&part, &self.installed_path(file))?;
        let _ = std::fs::remove_file(&part);
        on_progress(Progress::Done {
            file: file.install_as.clone(),
        });
        Ok(())
    }

    /// Manual/offline install: verify and install a .gz the user already
    /// has (e.g. copied from another machine), without any network.
    pub fn install_local_gz(&self, file: &PackFile, gz_path: &Path) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let actual = sha256_file(gz_path)?;
        if actual != file.sha256.to_lowercase() {
            return Err(Error::Msg(format!(
                "checksum mismatch for {}: expected {}, got {}",
                file.path, file.sha256, actual
            )));
        }
        install_gz_atomically(gz_path, &self.installed_path(file))
    }
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn install_gz_atomically(gz_path: &Path, dest: &Path) -> Result<()> {
    let tmp = dest.with_extension("tmp");
    {
        let input = std::fs::File::open(gz_path)?;
        let mut decoder = flate2::read::GzDecoder::new(input);
        let mut out = std::fs::File::create(&tmp)?;
        std::io::copy(&mut decoder, &mut out)?;
        out.flush()?;
        out.sync_all()?;
    }
    std::fs::rename(&tmp, dest)?;
    Ok(())
}

fn download_resumable(
    url: &str,
    part: &Path,
    expected_bytes: u64,
    cancel: &AtomicBool,
    on_done: &mut dyn FnMut(u64),
) -> Result<()> {
    let mut have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > expected_bytes {
        std::fs::remove_file(part)?;
        have = 0;
    }
    if have == expected_bytes {
        on_done(have);
        return Ok(());
    }

    let mut last_err = String::new();
    for attempt in 0..3 {
        match download_once(url, part, have, cancel, on_done) {
            Ok(()) => {
                let got = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
                if got == expected_bytes {
                    return Ok(());
                }
                // Short read (connection dropped): resume on next attempt.
                last_err = format!("short download: {got}/{expected_bytes} bytes");
                have = got;
                if attempt < 2 {
                    std::thread::sleep(std::time::Duration::from_secs(1 << attempt));
                }
            }
            Err(e) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err(Error::Msg("download cancelled".into()));
                }
                last_err = e.to_string();
                have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
                if attempt < 2 {
                    std::thread::sleep(std::time::Duration::from_secs(1 << attempt));
                }
            }
        }
    }
    Err(Error::Msg(format!(
        "download failed after retries: {last_err}"
    )))
}

fn host_in_no_proxy(url: &str) -> bool {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or("")
        .split(['/', ':'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    if host == "localhost" || host == "127.0.0.1" || host == "::1" {
        return true;
    }
    let no_proxy = std::env::var("NO_PROXY")
        .or_else(|_| std::env::var("no_proxy"))
        .unwrap_or_default();
    no_proxy.split(',').any(|entry| {
        let entry = entry.trim().trim_start_matches('.').to_lowercase();
        !entry.is_empty() && (host == entry || host.ends_with(&format!(".{entry}")))
    })
}

fn download_once(
    url: &str,
    part: &Path,
    have: u64,
    cancel: &AtomicBool,
    on_done: &mut dyn FnMut(u64),
) -> Result<()> {
    // Honour HTTPS_PROXY etc. (corporate / filtered networks, Iran included).
    // Honour NO_PROXY ourselves: ureq's env proxy ignores it, which would
    // send localhost / LAN model mirrors through a corporate proxy.
    let use_proxy = !host_in_no_proxy(url);
    let builder = ureq::AgentBuilder::new().try_proxy_from_env(use_proxy);
    #[cfg(feature = "native-tls")]
    let builder = builder.tls_connector(std::sync::Arc::new(
        native_tls::TlsConnector::new().map_err(|e| Error::Msg(format!("tls: {e}")))?,
    ));
    let agent = builder.build();
    let mut req = agent.get(url);
    if have > 0 {
        req = req.set("Range", &format!("bytes={have}-"));
    }
    let resp = req.call().map_err(|e| Error::Msg(format!("http: {e}")))?;
    let resumed = resp.status() == 206;
    let mut out = if resumed && have > 0 {
        std::fs::OpenOptions::new().append(true).open(part)?
    } else {
        std::fs::File::create(part)?
    };
    let mut done = if resumed { have } else { 0 };
    let mut reader = resp.into_reader();
    let mut buf = [0u8; 64 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            out.flush()?;
            return Err(Error::Msg("download cancelled".into()));
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        done += n as u64;
        on_done(done);
    }
    out.flush()?;
    out.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gz_bytes(data: &[u8]) -> Vec<u8> {
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    #[test]
    fn local_install_verifies_and_decompresses() {
        let dir = std::env::temp_dir().join(format!("avatype-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let gz = gz_bytes(b"hello model");
        let gz_path = dir.join("m.tzf.gz");
        std::fs::write(&gz_path, &gz).unwrap();
        let sha: String = Sha256::digest(&gz)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let file = PackFile {
            path: "models/m.tzf.gz".into(),
            bytes: gz.len() as u64,
            sha256: sha,
            install_as: "m.tzf".into(),
            optional: false,
        };
        let mm = ModelManager::new(dir.join("models"), Manifest::embedded().unwrap());
        mm.install_local_gz(&file, &gz_path).unwrap();
        assert_eq!(
            std::fs::read(mm.installed_path(&file)).unwrap(),
            b"hello model"
        );

        // Corrupt file must be rejected and not installed.
        let bad = PackFile {
            sha256: "0".repeat(64),
            install_as: "bad.tzf".into(),
            ..file.clone()
        };
        assert!(mm.install_local_gz(&bad, &gz_path).is_err());
        assert!(!mm.installed_path(&bad).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_resumes_with_range() {
        use std::io::{Read as _, Write as _};
        let payload = vec![7u8; 100_000];
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_payload = payload.clone();
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut req = [0u8; 2048];
                let n = sock.read(&mut req).unwrap();
                let req = String::from_utf8_lossy(&req[..n]).to_string();
                if let Some(range) = req.lines().find(|l| l.to_lowercase().starts_with("range:")) {
                    let start: usize = range
                        .trim_start_matches(|c: char| !c.is_ascii_digit())
                        .trim_end_matches('-')
                        .parse()
                        .unwrap();
                    let body = &server_payload[start..];
                    write!(sock, "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                    sock.write_all(body).unwrap();
                } else {
                    // First attempt: send half, then drop (simulated failure).
                    write!(
                        sock,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        server_payload.len()
                    )
                    .unwrap();
                    sock.write_all(&server_payload[..50_000]).unwrap();
                }
            }
        });
        let dir = std::env::temp_dir().join(format!("avatype-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let part = dir.join("f.part");
        let cancel = AtomicBool::new(false);
        download_resumable(
            &format!("http://{addr}/f.gz"),
            &part,
            payload.len() as u64,
            &cancel,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&part).unwrap(), payload);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
