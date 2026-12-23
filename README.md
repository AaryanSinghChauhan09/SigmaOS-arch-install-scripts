# SigmaOS-arch-install-scripts

> Part of [SigmaOS](https://github.com/AaryanSinghChauhan09) — a modular, rolling-release operating system.

## Overview

Arch install scripts port — guided install planning.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Interconnect

`tools-sigmaos.sh` provides install/uninstall/status/info for fleet
orchestration. See `COMPONENT.toml` for the machine-readable contract.

## License

GPL-3.0-or-later

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
- [SigmaOS-pacman-contrib](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman-contrib) — pacman-contrib utilities for SigmaOS. Provides additional utilities that extend pacman's functionality. Inspired by Arch Linux pacman-contrib.
