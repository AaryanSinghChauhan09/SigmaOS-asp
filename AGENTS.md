# AGENTS.md — SigmaOS-asp

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: Arch build server/abs tooling wrapper for package build management
**Interconnects with**:
- SigmaOS-makepkg (package building)
- SigmaOS-arch-rebuild (dependency tracking)
- SigmaOS-pacman (repository publishing)
- SigmaOS-yay (AUR build integration)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain build entry management with repository isolation
2. **Testing**: Add integration tests with mock build server responses
3. **Performance**: Optimize for large build queues (1000+ concurrent builds)
4. **Security**: Validate build URLs and signatures before execution
5. **Interconnectivity**: Integrate with SigmaOS-makepkg for automated build triggers

## Inspiration from Open Source Components

Architecture inspired by:
- Arch Build Server (ABS)
- Gentoo Portage build system
- Fedora Koji build system

## Repository Skill

- Read `.agents/skills/sigmaos-asp-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
