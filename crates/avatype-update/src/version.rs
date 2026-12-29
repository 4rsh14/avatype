//! Semantic-version parsing/comparison (semver 2.0 precedence,
//! including prereleases) with no extra dependency. Build metadata
//! (`+...`) is preserved for display but ignored for precedence,
//! exactly as semver requires. A leading `v` is accepted on input and
//! never produced on output.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Dot-separated prerelease identifiers; empty = release.
    pub prerelease: Vec<String>,
    pub build: Option<String>,
}

fn bad(s: &str) -> Error {
    Error::InvalidMetadata(format!("invalid version {s:?}"))
}

fn parse_core_num(s: &str, whole: &str) -> Result<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(bad(whole));
    }
    s.parse().map_err(|_| bad(whole))
}

fn valid_ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

impl Version {
    pub fn parse(input: &str) -> Result<Version> {
        let s = input.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        if s.is_empty() || s.len() > 128 || s.chars().any(|c| c.is_control() || c == ' ') {
            return Err(bad(input));
        }
        let (rest, build) = match s.split_once('+') {
            Some((r, b)) => {
                if b.split('.').any(|i| !valid_ident(i)) {
                    return Err(bad(input));
                }
                (r, Some(b.to_string()))
            }
            None => (s, None),
        };
        let (core, prerelease) = match rest.split_once('-') {
            Some((c, pre)) => {
                let ids: Vec<String> = pre.split('.').map(str::to_string).collect();
                for id in &ids {
                    if !valid_ident(id) {
                        return Err(bad(input));
                    }
                    // Numeric prerelease identifiers: no leading zeros.
                    if id.bytes().all(|b| b.is_ascii_digit()) && id.len() > 1 && id.starts_with('0')
                    {
                        return Err(bad(input));
                    }
                }
                (c, ids)
            }
            None => (rest, Vec::new()),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(bad(input));
        }
        Ok(Version {
            major: parse_core_num(parts[0], input)?,
            minor: parse_core_num(parts[1], input)?,
            patch: parse_core_num(parts[2], input)?,
            prerelease,
            build,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.prerelease.is_empty()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.prerelease.is_empty() {
            write!(f, "-{}", self.prerelease.join("."))?;
        }
        if let Some(b) = &self.build {
            write!(f, "+{b}")?;
        }
        Ok(())
    }
}

/// Semver precedence. Build metadata does not participate.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let core =
            (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch));
        if core != Ordering::Equal {
            return core;
        }
        match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
            (true, true) => Ordering::Equal,
            // A release outranks every prerelease of the same core.
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for (a, b) in self.prerelease.iter().zip(&other.prerelease) {
                    let ord = cmp_prerelease_ident(a, b);
                    if ord != Ordering::Equal {
                        return ord;
                    }
                }
                // Shorter list is lower when it is a prefix of the longer.
                self.prerelease.len().cmp(&other.prerelease.len())
            }
        }
    }
}

fn cmp_prerelease_ident(a: &str, b: &str) -> Ordering {
    let an = a.bytes().all(|c| c.is_ascii_digit());
    let bn = b.bytes().all(|c| c.is_ascii_digit());
    match (an, bn) {
        (true, true) => {
            // No leading zeros (validated), so length then lex = numeric.
            a.len().cmp(&b.len()).then_with(|| a.cmp(b))
        }
        // Numeric identifiers rank below alphanumeric ones.
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Version::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// Compare dotted numeric OS versions ("14.2", "10.0.22631", "26").
/// Missing components count as 0. Non-numeric input is an error, so a
/// malformed `min_os_version` can never silently pass.
pub fn cmp_os_version(a: &str, b: &str) -> Result<Ordering> {
    fn parts(s: &str) -> Result<Vec<u64>> {
        if s.is_empty() || s.len() > 64 {
            return Err(Error::InvalidMetadata(format!("invalid OS version {s:?}")));
        }
        s.split('.')
            .map(|p| {
                if p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()) {
                    return Err(Error::InvalidMetadata(format!("invalid OS version {s:?}")));
                }
                p.parse::<u64>()
                    .map_err(|_| Error::InvalidMetadata(format!("invalid OS version {s:?}")))
            })
            .collect()
    }
    let (pa, pb) = (parts(a)?, parts(b)?);
    for i in 0..pa.len().max(pb.len()) {
        let ord = pa
            .get(i)
            .copied()
            .unwrap_or(0)
            .cmp(&pb.get(i).copied().unwrap_or(0));
        if ord != Ordering::Equal {
            return Ok(ord);
        }
    }
    Ok(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn precedence_including_prereleases() {
        // The canonical semver 2.0 ordering example.
        let chain = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for w in chain.windows(2) {
            assert!(v(w[0]) < v(w[1]), "{} < {}", w[0], w[1]);
        }
        assert!(v("0.4.0") > v("0.3.9"));
        assert!(v("2.0.0") > v("1.999.999"));
        assert!(v("1.0.0-1") < v("1.0.0-alpha")); // numeric < alphanumeric
        assert!(v("v1.2.3") == v("1.2.3"));
        // Build metadata ignored for precedence, kept for display.
        assert_eq!(v("1.0.0+build.5").cmp(&v("1.0.0")), Ordering::Equal);
        assert_eq!(v("1.0.0-rc.1+build").to_string(), "1.0.0-rc.1+build");
        assert!(v("0.4.0-beta.1").is_prerelease());
        assert!(!v("0.4.0").is_prerelease());
    }

    #[test]
    fn malformed_versions_rejected() {
        for s in [
            "",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.x",
            "1.2.3-",
            "1.2.3-alpha..1",
            "1.2.3-01",
            "1.2.3+",
            "1.2.3 ",
            "a.b.c",
            "-1.2.3",
            "99999999999999999999.0.0",
        ] {
            // Note: surrounding whitespace is trimmed, so "1.2.3 " parses.
            if s == "1.2.3 " {
                assert!(Version::parse(s).is_ok());
            } else {
                assert!(Version::parse(s).is_err(), "must reject {s:?}");
            }
        }
    }

    #[test]
    fn os_version_compare() {
        assert_eq!(cmp_os_version("14.2", "14.10").unwrap(), Ordering::Less);
        assert_eq!(
            cmp_os_version("10.0.22631", "10.0").unwrap(),
            Ordering::Greater
        );
        assert_eq!(cmp_os_version("26", "26.0.0").unwrap(), Ordering::Equal);
        assert!(cmp_os_version("14.x", "14").is_err());
        assert!(cmp_os_version("", "14").is_err());
        assert!(cmp_os_version("14..1", "14").is_err());
    }
}
