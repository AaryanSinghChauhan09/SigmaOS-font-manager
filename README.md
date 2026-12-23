# SigmaOS-font-manager

> Font manager for SigmaOS

Installs, lists, and manages fonts for the SigmaOS desktop — user and
system font directories, fontconfig integration, and activation.

## Details

- **Kind:** binary (`sigmaos_font_manager`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **Depends on:** `SigmaOS-system`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-font-manager <add|list> [path]
sigmaos-font-manager --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-fonts](https://github.com/AaryanSinghChauhan09/SigmaOS-fonts)
- [SigmaOS-fonts](https://github.com/AaryanSinghChauhan09/SigmaOS-fonts)

## Depends on

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
