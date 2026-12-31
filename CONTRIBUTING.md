# Contributing to StillOnTask

Thanks for helping. StillOnTask is free, MIT-licensed and local-first, and it stays that way: no paid tier, no telemetry, no accounts. Contributions of code, tests, docs, copy and bug reports are welcome.

By participating you agree to be decent to other people. Harassment, personal attacks and bigotry are not tolerated; maintainers may edit or remove contributions and comments that break that, or block accounts if needed.

## Licence and DCO

- Everything in this repository is licensed under the **MIT License** ([LICENSE](LICENSE)). By contributing, you agree your contribution is licensed under the same terms (inbound = outbound).
- **No CLA.** Every commit must be signed off under the **Developer Certificate of Origin 1.1** (<https://developercertificate.org/>):

  ```text
  Signed-off-by: Your Name <you@example.com>
  ```

  Add it automatically with `git commit -s`. The sign-off is a short statement that you wrote the change or have the right to submit it under the project's licence. Use a real name and a reachable address you control; pseudonymous GitHub handles are fine if that is how you publish.

## Security and privacy issues

**Do not open a public issue for a suspected vulnerability or privacy leak.** Follow [SECURITY.md](SECURITY.md) and report it privately through GitHub Security Advisories. This includes anything that would send data off the machine, widen extension permissions, weaken the native-host/pipe checks, or expose URLs, titles or page content.

Privacy promises in the docs are treated as testable requirements. If you change what is stored, logged, sent or requested, update [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md), the README privacy summary and the config example in the same pull request.

## Development setup

Requirements:

- **Rust 1.94+** (stable, MSVC toolchain on Windows). Linux contributors can work on the portable crates.
- **Node.js 24** and npm for `companion/` (`package.json` requires Node ≥ 20).
- **NSIS 3** (optional) only if you are testing the Windows installer.
- Windows 11 x64 is the primary target; Windows 10 22H2 is best effort.

Run the same gates as CI before opening a pull request.

Rust (from the repository root):

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p stillontask -p stillontask-nm
```

Companion:

```powershell
cd companion
npm ci
npm test
npm run typecheck
npm run build      # also runs scripts/check-manifest.mjs
```

The companion manifest pins a public extension key (`companion/scripts/extension-key.mjs`) that yields the stable extension ID checked by `scripts/check-manifest.mjs`, `crates/stillontask-nm/src/auth.rs` and `packaging/windows/stillon-task.nsi`. Do not rotate that key or ID in isolation; change all of them together, and never put a private key in the repository.

Portable crates on Linux/macOS (what the Linux CI job runs):

```sh
cargo test -p sot-core -p sot-store -p sot-copy
cargo check -p sot-bridge --lib
```

Packaging, if you touch `packaging/`:

```powershell
pwsh -File packaging/build-release.ps1 -Nsis
```

## Quality bar

StillOnTask aims for plan-driven, tested work rather than slop. A pull request should meet the parts of this list that apply to it:

- **Scoped and small.** One concern per PR; scoped `fmt`/`clippy`/tests are fine while iterating, but the full CI must be green before merge.
- **Tests are part of the feature.** Every behaviour gets an acceptance test (unit or integration); every bug fix adds a regression test. `sot-core` targets ≥ 90 % line coverage.
- **Untrusted input is tested adversarially.** Property tests for state machines and transitions; fuzz targets for every untrusted parser (TOML config, nudge/rule packs, imports, native-message frames). Add or extend them when you add or change a parser.
- **`sot-core` stays pure.** No OS calls, no file or network I/O, no `std::time::SystemTime::now()` — all time and activity enter through injected `Now` and `Observation` values. `#![forbid(unsafe_code)]`; no Windows-only types leak into portable crates.
- **`unsafe` discipline.** All OS/`unsafe` code lives in platform adapters. Every `unsafe` block carries a `// SAFETY:` comment that states why it is sound. No `unwrap()`/`expect()` on runtime input; errors are typed.
- **No dead code, no shipped TODOs.** Remove commented-out code and speculative abstractions; track follow-up work as issues. Fix the cause rather than adding a `TODO`/`FIXME`.
- **Versioned formats.** Config schema (`schema = 1`) and protocol (`v1`) are versioned with migrations and N-1 compatibility tests when they change. Parsers are strict (`deny_unknown_fields`, size caps, bounded allocations).
- **Dependencies need a reason.** Keep them small, maintained and licence-compatible (MIT-compatible; no GPL/AGPL/SSPL). Every new dependency is justified in the PR description; lockfiles (`Cargo.lock`, `companion/package-lock.json`) are committed.
- **Claims match tests.** If the README or docs make a security/privacy/behaviour claim, add a matching test or documented check where testable (for example a manifest guard, egress/link check or parser fuzz target).
- **Docs and decisions.** Update `README.md`, `docs/`, `config.example.toml`, `PRIVACY.md` or `SECURITY.md` when behaviour changes. Record product or architecture decisions that change direction as a short ADR under `docs/decisions/`.
- **No personal data in the repo.** No real usage logs, domains you would not share publicly, tokens or secrets in commits, issues or screenshots.

## Issues and pull requests

**Issues** are for bugs and concrete proposals. Include:

- version or commit, Windows version, and browser version if the companion is involved;
- what you did, what you expected, what happened;
- minimal reproduction steps (a config snippet that parses from the example is ideal);
- logs or screenshots only if you are comfortable sharing them — `--log` output contains app executable names and window classes, so redact anything personal.

**Pull requests** should:

- branch from `main` and stay focused;
- describe what changed and why, and link the issue it closes (`Fixes #123`);
- list new dependencies and why they are needed;
- state which checks you ran;
- add screenshots for user-visible changes.

A maintainer review and green CI are required before merge. Maintainers may ask for changes, push small fixups, or squash/rebase commits to keep history clean while preserving your sign-off.

## Commit style

- Imperative, lowercase summary under ~72 characters, scoped by area when useful: `core: clamp quiet-hours levels`, `companion: skip intranet hosts`, `windows: handle explorer restart`, `docs: explain unsigned installs`, `ci: pin checkout action`.
- Separate subject and body with a blank line. The body explains **why** and any trade-offs, not just what.
- Sign off every commit (`git commit -s`). If you amend or rebase, keep your `Signed-off-by` line.
- Squash fixup commits before requesting final review when practical.

## Where to start

- [`docs/README.md`](docs/README.md) — docs index; start with [ADR 0001](docs/decisions/0001-product-decisions.md) and the [synthesis](docs/research/00-synthesis.md).
- The "Features and status" table in the [README](README.md) shows what is merged and what the alpha still needs.
- Good first contributions: tests for existing behaviour, tightening docs against the code, accessibility and copy checks for L0–L2 nudges, and additional property tests for `sot-core` and `sot-bridge`.
- Not planned: paid tiers, accounts, cloud sync, mobile apps, kernel/service locks, AI-generated roasts, parental or employee monitoring.
