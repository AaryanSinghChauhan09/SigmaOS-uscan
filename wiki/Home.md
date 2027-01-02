# SigmaOS-uscan

uscan-compatible debian/watch parser, upstream version extraction (regex capture groups), and dpkg version comparison

**Status:** Stable · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `uscan`, `sigmaos-uscan`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 10 unit tests green; clippy -D warnings clean; fmt clean; tests/build-deb.sh: dpkg-deb pack + --help`
- **Next milestone:** HTTP directory-listing fetch (offline mode stays default); mangle options (downloadurlmangle/filenamemangle); version-script plugins

## Overview

Category: packaging
Kind: library
Language: Rust

`uscan`-compatible upstream-version scanner (devscripts). Parses
`debian/watch` — `version = N`, `opts = "..."`, and watch lines
`URL [dir] [version-script]` — extracts candidate versions from
filenames/URLs via the first `(...)` capture group (regex subset:
literals, `.`, `* + ?`, `[...]` classes, `\d \w \s`, groups), picks the
newest with full dpkg version ordering (epoch, `~`, digit runs,
upstream/debian-revision split), and compares it against the newest
`debian/changelog` version.

## Usage

```sh
uscan scan CANDIDATES...   # candidate filenames/URLs, one per line
uscan status UP DEB        # version comparison
```

Options: `--watch=FILE` (default `debian/watch`), `--changelog=FILE`
(default `debian/changelog`).

## Library

`parse_watch`, `WatchEntry::version_pattern`, `extract_version`,
`newest_version`, `deb_version_compare`, `status`,
`latest_changelog_version`.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-uscan_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian
overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-uscan` — deliberately **not**
`/usr/bin/uscan` — so it cannot collide with devscripts. Depends:
`libc6`. `tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## What's next

- Declared next milestone: HTTP directory-listing fetch (offline mode stays default); mangle options (downloadurlmangle/filenamemangle); version-script plugins
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-dpkg-parsechangelog — changelog stanza parser
- SigmaOS-debtags — tag database tooling
- SigmaOS-apt-rdepends — dependency graph walker

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-uscan)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
