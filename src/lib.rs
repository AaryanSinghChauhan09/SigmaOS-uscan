// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! uscan-compatible `debian/watch` model.
//!
//! devscripts' `uscan` reads `debian/watch`, fetches upstream directory
//! listings, extracts the newest upstream version via regex capture groups,
//! and compares it against the newest Debian changelog version. This module
//! implements the file format, the regex→version extraction, and the
//! dpkg version comparison — the offline-decidable parts.

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Errors parsing `debian/watch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    /// A `key = value` line was malformed.
    BadLine(usize, String),
    /// `version = N` had a non-numeric value.
    BadVersion(usize, String),
    /// A watch line had no usable URL.
    EmptyUrl(usize),
}

impl std::fmt::Display for WatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadLine(n, s) => write!(f, "watch line {n}: cannot parse {s:?}"),
            Self::BadVersion(n, v) => write!(f, "watch line {n}: bad version {v:?}"),
            Self::EmptyUrl(n) => write!(f, "watch line {n}: empty URL"),
        }
    }
}

impl std::error::Error for WatchError {}

/// One watch entry: an upstream URL plus optional directory, version-script
/// and mangle options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchEntry {
    /// The URL pattern; may contain `(...)` capture groups and escapes.
    pub url: String,
    /// Local download directory (the field after the URL, e.g. `debian`).
    pub dir: String,
    /// Version script name (third field, e.g. `debian`, `uscan`).
    pub version_script: String,
    /// The raw watch URL used as the match regex (set when it contains a
    /// `(...)` capture group).
    pub version_pattern: Option<String>,
}

/// Parsed `debian/watch` file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchFile {
    /// `version = N` format version (currently 3).
    pub version: u32,
    /// `opts = "..."` — key/value watch options.
    pub opts: BTreeMap<String, String>,
    /// Watch entries in file order.
    pub entries: Vec<WatchEntry>,
}

/// Strip `\` escapes used in watch URLs for display purposes.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            if let Some(n) = it.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Parse `debian/watch` content.
///
/// Format: `version = N`, `opts = "k=v k2=v2"`, then one watch line per
/// entry — whitespace-separated `URL [dir] [version-script]`.
pub fn parse_watch(text: &str) -> Result<WatchFile, WatchError> {
    let mut wf = WatchFile {
        version: 3,
        ..WatchFile::default()
    };
    for (lineno, raw) in text.lines().enumerate() {
        let lineno = lineno + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim().trim_matches('"').trim();
            match k {
                "version" => {
                    wf.version = v
                        .parse()
                        .map_err(|_| WatchError::BadVersion(lineno, v.to_string()))?;
                    continue;
                }
                "opts" => {
                    // `key = value` pairs; `=` may be space-separated.
                    let compact = v.replace(" = ", "=");
                    for pair in compact.split_whitespace() {
                        if let Some((ok, ov)) = pair.split_once('=') {
                            wf.opts.insert(ok.to_string(), ov.to_string());
                        }
                    }
                    continue;
                }
                _ => {}
            }
        }
        // Watch line: URL [dir] [version-script]
        let mut fields = line.split_whitespace();
        let url = fields.next().unwrap_or("").to_string();
        if url.is_empty() {
            return Err(WatchError::EmptyUrl(lineno));
        }
        let dir = fields.next().unwrap_or("").to_string();
        let version_script = fields.next().unwrap_or("debian").to_string();
        // The watch URL *is* the regex uscan applies to directory-listing
        // lines; keep it raw (escapes intact) for matching, unescaped for
        // display.
        let version_pattern = url.contains('(').then(|| url.clone());
        wf.entries.push(WatchEntry {
            version_pattern,
            url: unescape(&url),
            dir,
            version_script,
        });
    }
    Ok(wf)
}

/// Match `pat` against `text` (search, not anchored); returns the first
/// capture-group contents.
fn regex_match(pat: &str, text: &str) -> Option<String> {
    for start in 0..=text.len() {
        let mut caps = Vec::new();
        if let Some(end) = m_seq(pat, text.as_bytes(), start, &mut caps) {
            // With capture groups uscan uses group 1; without, the whole match.
            return Some(match caps.into_iter().next() {
                Some(c) => c,
                None => text[start..end].to_string(),
            });
        }
    }
    None
}

/// One regex atom: literal byte, `.`, class, group, or escape.
enum Atom<'a> {
    Lit(u8),
    Any,
    Class(&'a str),
    Group(&'a str),
    Escape(u8), // shorthand kind: b'd'|b'w'|b's' or literal byte
}

/// Parse the atom at `pat[0..]`; returns (atom, bytes_consumed).
fn parse_atom(pat: &str) -> Option<(Atom<'_>, usize)> {
    let pb = pat.as_bytes();
    if pb.is_empty() {
        return None;
    }
    match pb[0] {
        b'(' => {
            let mut depth = 1usize;
            let mut j = 1;
            while j < pb.len() && depth > 0 {
                match pb[j] {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            if depth != 0 {
                return None;
            }
            Some((Atom::Group(&pat[1..j - 1]), j))
        }
        b'[' => {
            let close = pat.find(']')?;
            Some((Atom::Class(&pat[1..close]), close + 1))
        }
        b'.' => Some((Atom::Any, 1)),
        b'\\' if pb.len() > 1 => Some((Atom::Escape(pb[1]), 2)),
        c => Some((Atom::Lit(c), 1)),
    }
}

/// Does atom match a single byte at `tb[ti]`?
fn atom_matches(atom: &Atom<'_>, tb: &[u8], ti: usize) -> bool {
    if ti >= tb.len() {
        return false;
    }
    let b = tb[ti];
    match atom {
        Atom::Lit(c) => b == *c,
        Atom::Any => true,
        Atom::Class(cls) => class_match(cls, b),
        Atom::Group(_) => false, // handled separately
        Atom::Escape(n) => match n {
            b'd' => b.is_ascii_digit(),
            b'w' => b.is_ascii_alphanumeric() || b == b'_',
            b's' => b.is_ascii_whitespace(),
            other => b == *other,
        },
    }
}

/// Maximum repetitions for a quantified atom.
const MAX_REP: usize = 512;

/// Match `pat` against `tb` starting at `ti`, appending captures to `caps`.
/// Returns end position on success. Backtracking: greedy quantifiers try
/// longest first.
fn m_seq(pat: &str, tb: &[u8], ti: usize, caps: &mut Vec<String>) -> Option<usize> {
    if pat.is_empty() {
        return Some(ti);
    }
    let (atom, used) = parse_atom(pat)?;
    let mut rest = &pat[used..];
    // Optional quantifier.
    let (min, max) = match rest.as_bytes().first() {
        Some(b'?') => {
            rest = &rest[1..];
            (0, 1)
        }
        Some(b'*') => {
            rest = &rest[1..];
            (0, MAX_REP)
        }
        Some(b'+') => {
            rest = &rest[1..];
            (1, MAX_REP)
        }
        _ => (1, 1),
    };

    match atom {
        Atom::Group(inner) => {
            // Find the longest group text tb[ti..e] such that `inner`
            // matches it completely AND the continuation `rest` matches
            // after e. (uscan patterns have at most one capture group.)
            for e in (ti..=tb.len()).rev() {
                let mut sub = Vec::new();
                let matched_full =
                    m_seq(inner, &tb[ti..e], 0, &mut sub).is_some_and(|end| end == e - ti);
                if !matched_full {
                    continue;
                }
                let mut trial = caps.clone();
                trial.push(String::from_utf8_lossy(&tb[ti..e]).into_owned());
                trial.extend(sub);
                if let Some(fin) = m_seq(rest, tb, e, &mut trial) {
                    *caps = trial;
                    return Some(fin);
                }
            }
            None
        }
        _ => {
            // Count consecutive atom matches, then backtrack longest-first.
            let mut count = 0usize;
            while count < max && atom_matches(&atom, tb, ti + count) {
                count += 1;
            }
            if count < min {
                return None;
            }
            for c in (min..=count).rev() {
                let mut trial = caps.clone();
                if let Some(fin) = m_seq(rest, tb, ti + c, &mut trial) {
                    *caps = trial;
                    return Some(fin);
                }
            }
            None
        }
    }
}

/// Char-class matcher: `[^...]`, ranges `a-z`, literals.
fn class_match(class: &str, b: u8) -> bool {
    let cb = class.as_bytes();
    let mut i = 0;
    let neg = cb.first() == Some(&b'^');
    if neg {
        i = 1;
    }
    let mut matched = false;
    while i < cb.len() {
        if i + 2 < cb.len() && cb[i + 1] == b'-' {
            if cb[i] <= b && b <= cb[i + 2] {
                matched = true;
            }
            i += 3;
        } else {
            if cb[i] == b {
                matched = true;
            }
            i += 1;
        }
    }
    matched != neg
}

/// Extract a candidate version from `text` using an entry's version pattern.
pub fn extract_version(entry: &WatchEntry, text: &str) -> Option<String> {
    let pat = entry.version_pattern.as_deref()?;
    regex_match(pat, text).filter(|v| !v.is_empty())
}

/// The newest version found among `candidates` (filenames or URLs) for an
/// entry — mirrors uscan scanning a directory listing.
pub fn newest_version(entry: &WatchEntry, candidates: &[String]) -> Option<String> {
    let mut best: Option<String> = None;
    for c in candidates {
        if let Some(v) = extract_version(entry, c) {
            let better = match &best {
                None => true,
                Some(b) => deb_version_compare(&v, b) == Ordering::Greater,
            };
            if better {
                best = Some(v);
            }
        }
    }
    best
}

/// dpkg version comparison (`dpkg --compare-versions` semantics).
///
/// Format: `[epoch:]upstream[-debian_revision]`. Returns `Ordering` of `a`
/// vs `b`. Non-digit runs compare byte-wise with `~` sorting *before* everything.
pub fn deb_version_compare(a: &str, b: &str) -> Ordering {
    let (ea, ua) = split_epoch(a);
    let (eb, ub) = split_epoch(b);
    ea.cmp(&eb).then_with(|| ver_cmp(ua, ub))
}

fn split_epoch(v: &str) -> (u64, &str) {
    if let Some((e, rest)) = v.split_once(':') {
        (e.parse().unwrap_or(0), rest)
    } else {
        (0, v)
    }
}

/// Compare `upstream[-revision]` per Debian rules.
fn ver_cmp(a: &str, b: &str) -> Ordering {
    let (au, ad) = split_revision(a);
    let (bu, bd) = split_revision(b);
    upstream_cmp(au, bu).then_with(|| upstream_cmp(ad, bd))
}

fn split_revision(v: &str) -> (&str, &str) {
    // Debian revision is after the LAST hyphen.
    match v.rfind('-') {
        Some(i) => (&v[..i], &v[i + 1..]),
        None => (v, ""),
    }
}

/// Compare two version strings digit/non-digit run aware; `~` sorts lowest.
fn upstream_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.as_bytes().iter().peekable();
    let mut bi = b.as_bytes().iter().peekable();
    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return Ordering::Equal,
            // Debian rule: `~` sorts before everything, including
            // end-of-part — a `~`-led remainder loses to exhaustion.
            (None, Some(&&y)) => {
                return if y == b'~' {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
            (Some(&&x), None) => {
                return if x == b'~' {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            (Some(&&x), Some(&&y)) => {
                if x == b'~' {
                    ai.next();
                    continue;
                }
                if y == b'~' {
                    bi.next();
                    continue;
                }
                if x.is_ascii_digit() && y.is_ascii_digit() {
                    // Compare digit runs numerically (strip leading zeros).
                    let mut na = String::new();
                    while let Some(&&d) = ai.peek() {
                        if !d.is_ascii_digit() {
                            break;
                        }
                        na.push(d as char);
                        ai.next();
                    }
                    let mut nb = String::new();
                    while let Some(&&d) = bi.peek() {
                        if !d.is_ascii_digit() {
                            break;
                        }
                        nb.push(d as char);
                        bi.next();
                    }
                    let ta = na.trim_start_matches('0');
                    let tb = nb.trim_start_matches('0');
                    let ord = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                } else {
                    // Non-digit: compare byte-wise; letters sort by ASCII,
                    // but Debian rule: any non-digit sorts before digits and
                    // '~' before everything — handle '~' already above.
                    let ord = x.cmp(&y);
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    ai.next();
                    bi.next();
                }
            }
        }
    }
}

/// Result of comparing an upstream version with the Debian changelog one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Upstream == Debian version.
    UpToDate,
    /// Upstream > Debian version — a new release exists.
    NewUpstream,
    /// Upstream < Debian version (distro revision ahead of upstream).
    DebianNewer,
}

/// Compare upstream vs Debian versions.
pub fn status(upstream: &str, debian: &str) -> Status {
    match deb_version_compare(upstream, debian) {
        Ordering::Equal => Status::UpToDate,
        Ordering::Greater => Status::NewUpstream,
        Ordering::Less => Status::DebianNewer,
    }
}

/// Extract the newest version from `debian/changelog` content: the version
/// in the first `name (version) distribution;` stanza header.
pub fn latest_changelog_version(changelog: &str) -> Option<String> {
    for line in changelog.lines() {
        let l = line.trim();
        if l.starts_with('#') || l.is_empty() {
            continue;
        }
        // Format: `pkgname (1.2.3-4) unstable;`
        if let Some(open) = l.find('(') {
            if let Some(close) = l[open..].find(')') {
                let ver = &l[open + 1..open + close];
                if !ver.is_empty() && !ver.contains(' ') {
                    return Some(ver.to_string());
                }
            }
        }
        return None;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic_watch() {
        let w = parse_watch(
            "version = 3\n\
             opts = \"compression = gz\"\n\
             https://example.com/foo/(.+)\\.tar\\.gz debian uscan\n",
        )
        .unwrap();
        assert_eq!(w.version, 3);
        assert_eq!(w.opts.get("compression").map(String::as_str), Some("gz"));
        assert_eq!(w.entries.len(), 1);
        let e = &w.entries[0];
        assert_eq!(e.url, "https://example.com/foo/(.+).tar.gz");
        assert_eq!(e.dir, "debian");
        assert_eq!(e.version_script, "uscan");
        assert_eq!(
            e.version_pattern.as_deref(),
            Some(r"https://example.com/foo/(.+)\.tar\.gz")
        );
    }

    #[test]
    fn parse_multi_group_keeps_full_pattern() {
        let w = parse_watch("http://x/(foo)-([0-9.]+)\\.tgz debian\n").unwrap();
        assert_eq!(
            w.entries[0].version_pattern.as_deref(),
            Some(r"http://x/(foo)-([0-9.]+)\.tgz")
        );
    }

    #[test]
    fn comments_and_blanks_skipped() {
        let w = parse_watch("# hi\n\nversion = 3\n# another\nhttp://x/y debian\n").unwrap();
        assert_eq!(w.entries.len(), 1);
    }

    #[test]
    fn bad_version_line() {
        assert!(matches!(
            parse_watch("version = abc\n"),
            Err(WatchError::BadVersion(1, _))
        ));
    }

    #[test]
    fn version_extract_literal_and_regex() {
        let e = WatchEntry {
            url: String::new(),
            dir: String::new(),
            version_script: String::new(),
            version_pattern: Some(r"\d+\.\d+".to_string()),
        };
        assert_eq!(
            extract_version(&e, "foo-1.2.tar.gz").as_deref(),
            Some("1.2")
        );
        let e2 = WatchEntry {
            version_pattern: Some(r"foo-(\d+)".to_string()),
            ..e.clone()
        };
        // group capture returns group content
        assert_eq!(extract_version(&e2, "foo-42").as_deref(), Some("42"));
    }

    #[test]
    fn newest_version_picks_highest() {
        let e = WatchEntry {
            url: String::new(),
            dir: String::new(),
            version_script: String::new(),
            version_pattern: Some(r"v(\d+\.\d+)".to_string()),
        };
        let cands = vec![
            "pkg-v1.0.tar.gz".to_string(),
            "pkg-v1.10.tar.gz".to_string(),
            "pkg-v1.9.tar.gz".to_string(),
        ];
        assert_eq!(newest_version(&e, &cands).as_deref(), Some("1.10"));
    }

    #[test]
    fn deb_version_compare_basics() {
        assert_eq!(deb_version_compare("1.0", "1.0"), Ordering::Equal);
        assert_eq!(deb_version_compare("1.10", "1.9"), Ordering::Greater);
        assert_eq!(deb_version_compare("1.0-1", "1.0"), Ordering::Greater);
        assert_eq!(deb_version_compare("1:1.0", "1.0"), Ordering::Greater);
        assert_eq!(deb_version_compare("1.0~rc1", "1.0"), Ordering::Less);
        assert_eq!(deb_version_compare("2.0", "10.0"), Ordering::Less);
    }

    #[test]
    fn status_mapping() {
        assert_eq!(status("2.0", "1.9-1"), Status::NewUpstream);
        assert_eq!(status("1.9", "1.9-1"), Status::DebianNewer);
        assert_eq!(status("1.9-1", "1.9-1"), Status::UpToDate);
    }

    #[test]
    fn changelog_version_first_entry() {
        let cl = "mypkg (1.2.3-4) unstable; urgency=medium\n\n  * stuff\n\n-- \n";
        assert_eq!(latest_changelog_version(cl).as_deref(), Some("1.2.3-4"));
        assert_eq!(latest_changelog_version("# comment\n\n"), None);
    }

    #[test]
    fn tilde_sorts_before_everything() {
        assert_eq!(
            deb_version_compare("1.0~beta", "1.0~alpha"),
            Ordering::Greater
        );
        assert_eq!(deb_version_compare("1.0~", "1.0"), Ordering::Less);
    }
}
