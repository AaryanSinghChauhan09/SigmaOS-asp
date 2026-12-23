# SigmaOS-asp

SigmaOS asp component - Arch build server/abs tooling wrapper.

## Features

- Build entry management (add, remove, list)
- Repository support (core, extra, community, multilib, testing variants)
- Active build tracking
- Build queue management
- JSON persistence at `$XDG_STATE_HOME/sigmaos/asp.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-asp add <package> <repo> <version> <url>
sigmaos-asp remove <package>
sigmaos-asp activate <package>
sigmaos-asp deactivate <package>
sigmaos-asp enqueue <package>
sigmaos-asp dequeue
sigmaos-asp list
sigmaos-asp list-repo <repo>
sigmaos-asp save
sigmaos-asp load
```

## License

GPL-3.0-or-later

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
