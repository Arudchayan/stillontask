# StillOnTask

> Still on task? We'll ask — or roast you.

A featherweight, free, MIT-licensed, local-first Windows attention monitor. It sees your foreground app and (with the companion extension) the base domain of the active browser tab, tracks time against rules you write in TOML, and nudges you back with a personality you choose — from a gentle question to an opt-in, bleeped, animated roast.

**Status:** pre-alpha, week-0 spikes. Windows first; macOS/Linux ports follow after Windows v1.0.

## Docs

- [Decisions](docs/decisions/0001-product-decisions.md) · [Plan of record (synthesis Rev 3)](docs/research/00-synthesis.md) · [Docs index](docs/README.md)

## Repo layout

| Path | What |
|---|---|
| `crates/sot-core` | Pure, OS-agnostic engine: config, rules, state machine, nudge policy (no I/O, no OS calls) |
| `crates/sot-store` | Encrypted local store (XChaCha20-Poly1305 + atomic writes + key-wrap trait) |
| `crates/sot-platform-windows` | Win32 adapter: foreground hook, UWP resolution, idle, session/power, DPAPI, autostart |
| `crates/sot-surface-windows` | Nudge surfaces: no-activate card, toast |
| `crates/sot-bridge` | Native-messaging framing, protocol types, per-user pipe helpers |
| `crates/stillontask` | Tray app |
| `crates/stillontask-nm` | Native-messaging host launched by the browser companion |
| `companion/` | Monitoring-only WXT/MV3 extension (Chrome/Edge first) |

## Build

```sh
cargo test --workspace
cargo build --release -p stillontask
```

Requires Rust 1.94+ (MSVC toolchain on Windows) and Node 24+ for `companion/`.

## License

MIT. Free forever — no accounts, no telemetry, no paid tier.