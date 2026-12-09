# SigmaOS-uscan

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

## See Also

- SigmaOS-dpkg-parsechangelog — changelog stanza parser
- SigmaOS-debtags — tag database tooling
- SigmaOS-apt-rdepends — dependency graph walker
