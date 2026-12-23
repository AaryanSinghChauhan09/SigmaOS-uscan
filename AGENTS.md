# AGENTS.md — SigmaOS-uscan

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- `debian/watch` parser: `version =`, `opts =`, watch lines with
  URL/dir/version-script fields; first `(...)` group → version pattern.
- Hand-rolled regex subset (`m_seq` backtracking engine): literals, `.`,
  `* + ?`, `[...]` classes, `\d \w \s`, one-level capture groups.
- `deb_version_compare` implements dpkg ordering: epoch, last-hyphen
  revision split, digit-run numeric compare, `~` lowest.
- `latest_changelog_version` reads the first `name (version)` stanza.

## Repository Skill

- Read `.agents/skills/sigmaos-uscan-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
