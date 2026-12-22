# SigmaOS-uscan Component Wiki

uscan-compatible debian/watch parser, upstream version extraction (regex capture groups), and dpkg version comparison

## Overview

SigmaOS-uscan is a SigmaOS component. **Kind:** library · **Category:** packaging

**Provides:** `uscan`, `sigmaos-uscan`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 10 unit tests green; clippy -D warnings clean; fmt clean; tests/build-deb.sh: dpkg-deb pack + --help

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** HTTP directory-listing fetch (offline mode stays default); mangle options (downloadurlmangle/filenamemangle); version-script plugins

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
