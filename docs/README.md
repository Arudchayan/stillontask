# StillOnTask — Documentation Index

Research, design and decisions for **StillOnTask**: a featherweight, free, MIT-licensed, local-first Windows attention monitor that sees your foreground app and browser base domain, enforces rules you write in TOML, and nudges you back with a personality you choose — from a gentle question to a bleeped, animated roast.

**Start here → [docs/decisions/0001-product-decisions.md](decisions/0001-product-decisions.md)** (locked decisions) · **[docs/research/00-synthesis.md](research/00-synthesis.md)** (Rev 3 — plan of record).

## Implementation status (pre-alpha)

In the repository now: `sot-core` (pure rule engine + TOML round-trip writer), `sot-store` (AEAD + DPAPI key wrap), `sot-copy` (66 built-in English L0–L2 lines), `sot-bridge` + `stillontask-nm` (protocol v1, hardened multi-client `PipeHub`, pinned extension ID), `sot-platform-windows` (foreground hook/UWP/idle/session/power/meeting guard/DPAPI/autostart/metrics), `sot-surface-windows` (compact translucent no-activate card/notice bar, Today window, dark Settings window), `stillontask` (tray runtime: config, engine, encrypted snapshots, bridge ingest, compact warning bars, cards, Today, Settings wiring, export/delete data, menu), `companion/` (monitoring-only WXT MV3 extension + host registration scripts), `packaging/` (unsigned per-user NSIS installer + release staging) and CI workflows. Verified: real-browser E2E in Edge 159 and Chrome for Testing 151 ([report](design/11-browser-e2e.md)); independent security/code audit ([report](design/12-alpha-audit.md), findings fixed except noted items). Not yet verified: latest NSIS installer edits compiled on a machine with NSIS 3, clean-VM install/upgrade/uninstall, real-browser run with the final audit-fix build, fuzz targets. Next milestones are in [README.md](../README.md) and the synthesis.

## Locked decisions (31 Dec 2026)

| | |
|---|---|
| **Name** | **StillOnTask** (companion = StillOnTask Companion; Overstay is only an upstream code donor) |
| **Price & licence** | **Free, MIT everything** — no Pro, no paywall, no pre-orders, no revenue gates |
| **Signing** | **None for now** — unsigned builds, SHA-256 checksums, manual updates only while unsigned, README SmartScreen guidance |
| **L4 Savage** | **Bleeped profanity only at L4**, in an animated "crazy" card (Hex-style glossy mascot + bloodshot eyes + glitch type + censor bars), pre-rendered ≤3 MiB asset, reduced-motion / no-flash fallbacks, 18+ opt-in |
| **Platforms** | **Windows first** (6-week slim alpha after a 3-day week-0 gate); macOS then Linux ports after Windows v1.0; `sot-core` portable + CI-tested on all three from day one |
| **Quality** | Plan-driven, no slop: pure tested core, property/fuzz tests, CI gates, footprint benchmarks, `unsafe` isolated, no dead code |

## Decisions & plan

| Doc | What's inside |
|---|---|
| [decisions/0001-product-decisions.md](decisions/0001-product-decisions.md) | Locked decisions D1–D6 + engineering standards |
| [research/00-synthesis.md](research/00-synthesis.md) | Rev 3 plan of record: slim alpha scope, spikes, architecture, nudge system, security, launch, validation |

## Research (wave 1)

| Doc | What's inside |
|---|---|
| [01-competitive-landscape.md](research/01-competitive-landscape.md) | 30+ tools, 2026 pricing, user sentiment, white space, positioning, features not to build |
| [02-windows-detection-footprint.md](research/02-windows-detection-footprint.md) | Win32 detection, browser URL options, games, idle, stack benchmarks, auto-start, reference architecture, spikes |
| [03-security-privacy-antitamper.md](research/03-security-privacy-antitamper.md) | Threat model, data minimization, SQLCipher + DPAPI, extension/native-messaging security, anti-tamper ethics, signing/updates design, compliance, P0 checklist |
| [04-behavioral-nudges.md](research/04-behavioral-nudges.md) | Digital self-control evidence, nudge taxonomy, roast assessment, 0–4 ladder, triggers/caps, measurement plan |
| [05-product-ux-market.md](research/05-product-ux-market.md) | Segments, name check, layered config UX, MVP scoping, launch playbook, 30/60/90 plan, interview guide |

## Design (wave 2)

| Doc | What's inside |
|---|---|
| [06-overstay-integration-audit.md](design/06-overstay-integration-audit.md) | Overstay code audit, companion protocol, native-messaging manifests, file-level change map, effort |
| [07-nudge-delivery-ux.md](design/07-nudge-delivery-ux.md) | Toast/no-activate card/tray engineering, delivery state machine, timing, edge cases, test matrix |
| [08-config-rule-engine.md](design/08-config-rule-engine.md) | TOML v1 schema, precedence, state machine, SQLite DDL, explain/dry-run, presets, CLI |
| [09-architecture-review.md](design/09-architecture-review.md) | Adversarial review: contradictions, schedule realism, security deltas, M1–M10, go/no-go |
| [10-tone-guide-copy-library.md](design/10-tone-guide-copy-library.md) | Voice principles, guardrails, 129-line copy library, UI microcopy, pack schema, QA |
| [11-browser-e2e.md](design/11-browser-e2e.md) | Real-browser verification (Edge 159, Chrome for Testing 151), procedure, evidence, cleanup, manual Chrome steps |
| [12-alpha-audit.md](design/12-alpha-audit.md) | Independent security/correctness audit: findings, verified-good checklist, test gaps, conditional GO |

## The plan in 60 seconds

- **Week 0 gate (3 days):** spikes S1 bridge + extension IDs · S2 SQLCipher + DPAPI on MSVC · S3 Win32 skeleton + footprint.
- **Slim alpha (6 weeks, v0.1.0):** Rust + pure Win32/GDI, SQLCipher+DPAPI, TOML rules (budgets/schedules/groups), L0–L2 nudges (generic toast + no-activate card), monitoring-only Chrome/Edge companion (`storage`+`tabs`+`nativeMessaging`) + `stillontask-nm.exe` host, opt-in auto-start, unsigned NSIS + checksums, 10–20 testers.
- **Public beta (v0.2):** Slint dashboard, Snarky opt-in, games, Firefox, stores/winget, weekly report, CLI, hot reload, WASAPI spike, L4 animated bleeped card (after S6).
- **v1.0:** free strict enforcement, profiles, packs, accessibility, launch.
- **Then:** macOS port (+6–10 focused weeks) → Linux port (+5–9, Wayland best-effort).
- **Ladder:** 0 Quiet → 1 Gentle (default after short preview) → 2 Coach → 3 Snarky (18+) → 4 Savage (18+, bleeped, animated). No "Nuclear".
- **Trust:** local-only, base domains only, no admin/service/hooks/UIA/WASAPI in v0.1, generic toasts, no tracker network code, MIT.
