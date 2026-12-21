# SigmaOS-arch-install-scripts — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-arch-install-scripts` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Arch install scripts port — guided install planning
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `arch-install-scripts` · Version `0.1.0` · Kind `component` · Category `unclassified`
- **Declared Maturity:** `Beta` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** cargo test: install-plan tests pass
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 8 source file(s), 630 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `log`, `thiserror`
- **CI Workflows:** `component-ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-arch-install-scripts.git` · Last Commit: `1db0fa9 (2026-12-08) fix: Cargo.toml license field Apache-2.0 -> GPL-3.0-or-later` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `install-plan`, `disk-layout`, `pacstrap`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Not Registered
- **GitHub Wiki Staging (`wiki/`):** Missing
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `pacman-contrib` -> Resolved to sibling `SigmaOS-pacman-contrib` (Maturity: `Stable`, LOC: 3320)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Developer Tools, CLI, VCS, Testing & Documentation)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** ripgrep & fd (parallel traversal & zero-alloc streaming); git & Jujutsu (content-addressed history & clean CLI UX); cargo-nextest & git-cliff (structured test/changelog automation).

- Provide fast startup, deterministic exit codes, and both human-readable and `--json` machine-readable output.
- Stream large files/directories incrementally without loading unbounded buffers into RAM.
- Follow Unix composability: read stdin/write stdout cleanly, errors to stderr, no unexpected side effects.
- Test CLI flag parsing, invalid arguments, and non-zero exit codes using AAA unit/integration tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Generate clean component documentation in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.1a Debian-Edition Readiness

- [ ] Scope is Arch-track (pacstrap-based). Document that the Debian
      edition uses d-i preseed via `SigmaOS-ISO` instead; do not port
      pacstrap logic to Debian targets.
- [ ] Keep scripts `bash -n` clean and covered by `scripts/build-deb.sh`
      packaging tests if shipped as `.deb`.

### 4.2 Architecture & Feature Roadmap (Developer Tools, CLI, VCS, Testing & Documentation)

1. Standardize `--json` + human CLI output, deterministic exit codes, and streaming zero-alloc I/O (ripgrep/git-cliff pattern).
2. Add comprehensive CLI integration tests covering invalid flags, stdin/stdout pipes, and non-zero failure paths.
3. Publish shell completions, manpages, and clean `wiki/` documentation.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** cargo test: install-plan tests pass
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
