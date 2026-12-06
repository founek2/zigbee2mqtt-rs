//! node-semver in loose mode (`semver.valid(v, true)`, `semver.gt(a, b, true)`), as herdsman uses it
//! for firmware versions (`softwareBuildID`).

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

/// `semver.valid(a, true)`
pub fn valid_loose(a: &str) -> bool {
    parse(a).is_some()
}

/// `semver.valid(a, true) && semver.lt(a, b, true)`: false when either isn't a valid version.
pub fn lt_loose(a: &str, b: &str) -> bool {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => compare(&a, &b) == Ordering::Less,
        _ => false,
    }
}

/// `semver.valid(a, true) && semver.gt(a, b, true)`: false when either isn't a valid version.
pub fn gt_loose(a: &str, b: &str) -> bool {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => compare(&a, &b) == Ordering::Greater,
        _ => false,
    }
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
}
