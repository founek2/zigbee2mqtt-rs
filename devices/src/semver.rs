//! node-semver (`semver.valid(v)`, `semver.gt(a, b)`), strict or in loose mode (`semver.gt(a, b,
//! true)`), as herdsman uses it for firmware versions (`softwareBuildID`).

use std::cmp::Ordering;

/// A prerelease identifier: numeric ones sort before alphanumeric ones.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier<'a> {
    Numeric(u64),
    Alpha(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
struct Version<'a> {
    main: [u64; 3],
    prerelease: Vec<Identifier<'a>>,
}

/// `Number.MAX_SAFE_INTEGER`: larger numbers are invalid.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

fn number(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok().filter(|n| *n <= MAX_SAFE_INTEGER)
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

/// node-semver's `LOOSE` regex: `^[v=\s]*X.Y.Z(-?PRERELEASE)?(+BUILD)?$` on the trimmed string;
/// numbers may have leading zeros.
fn parse(version: &str) -> Option<Version<'_>> {
    let v = version
        .trim()
        .trim_start_matches(['v', '=', ' ', '\t', '\n', '\r']);
    let (v, build) = v.split_once('+').map_or((v, None), |(v, b)| (v, Some(b)));
    if build.is_some_and(|b| {
        b.split('.')
            .any(|p| p.is_empty() || !p.chars().all(is_ident_char))
    }) {
        return None;
    }
    // the patch number ends at the first non-digit; `-` before the prerelease is optional
    let mut parts = v.splitn(3, '.');
    let (major, minor, rest) = (parts.next()?, parts.next()?, parts.next()?);
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (patch, prerelease) = rest.split_at(digits);
    let prerelease = prerelease.strip_prefix('-').unwrap_or(prerelease);
    let prerelease = if prerelease.is_empty() && !rest[digits..].starts_with('-') {
        vec![]
    } else {
        prerelease
            .split('.')
            .map(|p| match number(p) {
                Some(n) => Some(Identifier::Numeric(n)),
                // `\d*[a-zA-Z-][a-zA-Z0-9-]*`
                None if !p.is_empty() && p.chars().all(is_ident_char) => Some(Identifier::Alpha(p)),
                None => None,
            })
            .collect::<Option<_>>()?
    };
    Some(Version {
        main: [number(major)?, number(minor)?, number(patch)?],
        prerelease,
    })
}

fn compare(a: &Version, b: &Version) -> Ordering {
    a.main.cmp(&b.main).then_with(|| {
        // a version with a prerelease is lower than the same version without
        match (a.prerelease.is_empty(), b.prerelease.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => a.prerelease.cmp(&b.prerelease),
        }
    })
}

/// node-semver's strict `FULL` regex: `^v?X.Y.Z(-PRERELEASE)?(+BUILD)?$` on the trimmed string;
/// numbers have no leading zeros. A strictly valid version parses the same in loose mode.
fn valid_strict(version: &str) -> bool {
    let v = version.trim();
    let v = v.strip_prefix('v').unwrap_or(v);
    let (v, build) = v.split_once('+').map_or((v, None), |(v, b)| (v, Some(b)));
    let ident = |p: &str| !p.is_empty() && p.chars().all(is_ident_char);
    // `0|[1-9]\d*`
    let numeric = |p: &str| number(p).is_some() && (p == "0" || !p.starts_with('0'));
    if build.is_some_and(|b| !b.split('.').all(ident)) {
        return false;
    }
    let (main, prerelease) = v.split_once('-').map_or((v, None), |(m, p)| (m, Some(p)));
    let parts: Vec<&str> = main.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| numeric(p))
        && prerelease.is_none_or(|pre| {
            pre.split('.')
                .all(|p| numeric(p) || (ident(p) && !p.bytes().all(|b| b.is_ascii_digit())))
        })
}

/// `semver.valid(version)` (strict) / `semver.valid(version, true)` (`loose`).
pub fn valid(version: &str, loose: bool) -> bool {
    if loose {
        parse(version).is_some()
    } else {
        valid_strict(version)
    }
}

/// `a` compared with `b` by node-semver, `None` when either isn't a valid version (strict, or
/// loose with `loose`).
pub fn compare_versions(a: &str, b: &str, loose: bool) -> Option<Ordering> {
    let valid = loose || (valid_strict(a) && valid_strict(b));
    if !valid {
        return None;
    }
    Some(compare(&parse(a)?, &parse(b)?))
}

/// `semver.valid(a, true) && semver.lt(a, b, true)`: false when either isn't a valid version.
pub fn lt_loose(a: &str, b: &str) -> bool {
    compare_versions(a, b, true) == Some(Ordering::Less)
}

/// `semver.valid(a, true) && semver.gt(a, b, true)`: false when either isn't a valid version.
pub fn gt_loose(a: &str, b: &str) -> bool {
    compare_versions(a, b, true) == Some(Ordering::Greater)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_versions_like_node_semver() {
        // leading zeros are allowed in loose mode: 1.0.012 is 1.0.12
        assert!(gt_loose("1.0.021", "1.0.012"));
        assert!(gt_loose("2.3.086", "1.0.012"));
        assert!(!gt_loose("1.0.012", "1.0.012"));
        assert!(!gt_loose("1.0.12", "1.0.012"));
        assert!(!gt_loose("1.0.002", "1.0.012"));
        assert!(gt_loose("v1.0.13", "1.0.012"));
        assert!(gt_loose("=1.0.13", "1.0.012"));
        // herdsman issue 23863: not a valid semver
        assert!(!gt_loose("1.1.1.0-5.7.2.0", "1.0.012"));
        assert!(!gt_loose("1.2", "1.0.012"));
        assert!(!gt_loose("", "1.0.012"));
        // prereleases sort below the release; numeric below alphanumeric identifiers
        assert!(!gt_loose("1.0.12-beta", "1.0.012"));
        assert!(gt_loose("1.0.13-beta", "1.0.012"));
        assert!(gt_loose("1.0.12-beta", "1.0.12-1"));
        assert!(gt_loose("1.0.12beta.2", "1.0.12-beta.1"));
        assert!(gt_loose("1.0.13+build.5", "1.0.012"));
        assert!(!gt_loose("1.0.13+", "1.0.012"));
    }

    #[test]
    fn strict_versions_like_node_semver() {
        let gt = |a| compare_versions(a, "3.4.0", false) == Some(Ordering::Greater);
        assert!(gt("3.4.1"));
        assert!(gt(" v3.5.0 "));
        assert!(gt("4.0.0-rc.1"));
        assert!(gt("3.4.1+build.7"));
        assert!(!gt("3.4.0"));
        assert!(!gt("3.4.0-rc.1"));
        // valid only in loose mode
        assert!(!gt("3.04.1"));
        assert!(!gt("=3.5.0"));
        assert!(!gt("3.5.0beta"));
        assert!(!gt("3.5.0-01"));
        assert!(compare_versions("3.04.1", "3.4.0", true) == Some(Ordering::Greater));
        // not versions at all
        assert!(!gt("3.5"));
        assert!(!gt("3.5.0.1"));
        assert!(!gt(""));
        assert!(valid("3.4.0", false) && valid("3.04.0", true) && !valid("3.04.0", false));
        assert!(!valid("3.4", true));
    }
}
