# ADR 0001 — Product decisions locked by the builder

**Date:** 31 December 2026
**Status:** Accepted
**Decider:** Arudchayan
**Supersedes:** open decisions in [00-synthesis.md §11](../research/00-synthesis.md) (Rev 2)

## Context

Wave 1 research + wave 2 design produced a plan of record with four pricing/licence options, a name question, a signing route question, and a profanity policy question open. The builder answered them and added two requirements: an animated, "crazy" L4 Savage card (reference: the Hex mascot at <https://anoma.ly/hex/>, rendered with the Bloodshot codebase at `E:\Repos\bloodshot`), and a desire for Linux/macOS support.

## Decisions

### D1 — Name: StillOnTask

Keep **StillOnTask** as the product name. Do not rename to Overstay. The companion extension is **StillOnTask Companion**; Overstay remains an upstream code donor only.

- Register `stillontask.com` + `.app`/`.io`/`.dev` (unregistered on 31 Dec 2026) and the GitHub org/npm scope/handles.
- Confusability with StayOnTask / StillOnIt / OnTask / Still remains. A knockout search is **advisory, not a gate**; do not spend on logo/packaging before it, but do not delay building on it.

### D2 — Licence & price: MIT, free

**Everything is MIT-licensed and free.** No Pro tier, no licence keys, no paywall, no pre-orders, no pricing validation. The desktop app, `stillontask-nm.exe`, companion extension, core crates, config schema and starter packs are MIT. Optional GitHub Sponsors / donations only; privacy and features are never gated.

Consequences:
- Validation gates track **usage, retention, feedback and false positives** — never revenue.
- The FAQ/README lead with "free, open source (MIT), no account".
- Community contributions are welcome; use DCO (MIT needs no CLA).
- The "v1.0 paid launch" milestone becomes **v1.0 feature launch**; strict enforcement is a free feature.

### D3 — Code signing: none for now (unsigned releases)

No certificate procurement in week 0. Ship unsigned per-user binaries and accept the trade-offs:

- SmartScreen will show "Windows protected your PC / unknown publisher" until reputation accumulates. Document the one-click "More info → Run anyway" and publish SHA-256 checksums on every release.
- **No silent auto-update while unsigned.** Auto-updating an unsigned executable is a supply-chain hole. Updates stay manual (download from GitHub Releases, verify checksum, run installer). Once an Authenticode identity exists, the signed-manifest updater design in `03-security-privacy-antitamper.md` §5.4 can be enabled.
- Still submit Defender/VirusTotal false-positive reports; still avoid packers/UPX and hooks; still test Smart App Control and state "Smart App Control may block unsigned builds".
- Revisit signing only if install conversion or AV reputation blocks adoption. Signing is never a security boundary: no admin/service/hooks regardless.
- Privacy/security docs must not claim "signed binaries" or "verified publisher" until true.

### D4 — Schedule & quality bar: follow the plan, no slop

The plan is scope- and gate-driven, not calendar-driven. Estimates (3-day week-0 gate; 6-week slim alpha; 24–30 weeks to v1.0) assume focused full-time work; part-time stretches the calendar, never the scope.

**Engineering standards (every part efficient and tested):**
- `sot-core` is pure Rust: no OS calls, no I/O, no `std::time::SystemTime::now()`; an injected clock/time source drives all rule, escalation, scheduling and state-machine logic. ≥90% line coverage on `sot-core`, plus property tests for state transitions and fuzz targets for every untrusted parser (TOML config, packs, imports, native-message frames).
- All OS/unsafe code lives in the platform adapter (`sot-platform-windows` first). Every `unsafe` block has a `// SAFETY:` comment; `#![forbid(unsafe_code)]` in core.
- `cargo fmt --check` + `clippy -D warnings` + `cargo test` + `cargo deny` (licences/advisories) in CI; lockfiles committed; dependency additions need a reason (small, maintained, licence-compatible).
- Every feature/behaviour has an acceptance test first (unit, integration, or scripted UI check). Bug fixes add a regression test. No TODO/FIXME in shipped code; no dead code.
- Footprint/perf budget is tested: a `--benchmark` soak mode samples private working set, CPU time, handles, DB size and startup latency; regressions block release.
- No speculative abstraction: rule schema/config is versioned (`schema = 1`) with migrations; protocol `v1` with N-1 compatibility tests.
- Every security/privacy claim in README/store has a matching test or documented check where testable (e.g., no-HTTP-client link check, egress test, parser fuzz).
- Small, reviewable commits; ADRs for decisions; changelog per release.

### D5 — L4 profanity: bleeped, animated, "crazy" (Hex / Bloodshot-inspired)

Profanity is allowed **only at Level 4 (Savage)**, always censored:

- **Text:** bleeped/censored forms only (e.g., `f***ing`, `s***`, or an animated censor bar/glyph replacement). No slurs ever. L0–L3 stay profanity-free.
- **Audio:** optional bleep tone, **off by default**, respects quiet hours/fullscreen/sound settings.
- **Presentation:** the L4 card is the one animated surface. Visual direction: a glossy black mascot character (the Hex-style egg/blob) with expressive **bloodshot eyes** and "crazy" energy — squash-and-stretch, eye twitch, pupils dilating, glitch/jitter typography, censor bleep bars snapping over the censored word. It roasts the moment, not the person.
- **Implementation:** pre-render the mascot animation offline (Bloodshot at `E:\Repos\bloodshot`, or any offline renderer) into a lightweight asset pack — e.g. an animated WebP/APNG or a small frame sheet (≤3 MiB, 256–320 px, 12–15 fps, 1.5–3 s loop) — played by the native card via WIC/GDI+ or Direct2D. **No live 3D/GPU engine in the tray process**, no WebView, no network. Asset loads lazily only when L4 fires, then unloads.
- **Accessibility/safety:** no flashing faster than 3 Hz (photosensitivity); honors Windows "Show animations" / reduced-motion by falling back to a static card; the card remains `WS_EX_NOACTIVATE`; text is readable by screen readers via the accessible-cards mode; 18+ self-declared opt-in, max 1/day and 3/week; "This went too far" instantly drops tone to Coach for 7 days and retires the line/pack.
- **Scope:** L4 ships after the slim alpha (public beta/v1.0). Alpha (L0–L2) uses the static Win32 card only. The asset pipeline is prototyped in the beta, not before.

### D6 — Platforms: Windows first, macOS/Linux designed in now, shipped after

**Yes, cross-platform is feasible — as later milestones, without slowing the Windows slim alpha.**

Architecture requirements now:
- `sot-core` (rules, state machine, config, nudge policy, stats) is 100% platform-agnostic. UI is separated from the engine; Slint (software renderer) is cross-platform and can back the dashboard on all three OSes later; cards/tray stay thin per-OS shells.
- The companion extension is already cross-browser and cross-OS (Chrome/Edge/Firefox native messaging; host manifest paths differ per OS).
- CI compiles `sot-core` for Linux/macOS targets and runs its tests there from day one (no Windows-only types leaking into core).
- Platform facts to plan around:
  - **macOS:** foreground app via `NSWorkspace.frontmostApplication` (no special permission); idle via `CGEventSourceSecondsSinceLastEventType`; lock/sleep via `NSWorkspace` notifications; login item via `SMAppService`/LaunchAgent; menu bar via `NSStatusItem`; notifications via `UNUserNotificationCenter`; native messaging manifests under `~/Library/Application Support/…/NativeMessagingHosts` and `~/Library/Application Support/Mozilla/NativeMessagingHosts`. No accessibility permission needed for app-level tracking (only window titles would need it — we don't persist titles). Unsigned builds hit Gatekeeper (right-click → Open; notarization needs the $99/yr Apple Developer account — deferred under D3).
  - **Linux:** X11 foreground window via EWMH (`_NET_ACTIVE_WINDOW`, `_NET_WM_PID`); idle via logind/DBus or XScreenSaver; autostart via XDG `.desktop`; notifications via `org.freedesktop.Notifications`; tray via StatusNotifierItem; native messaging manifests under `~/.config/google-chrome/NativeMessagingHosts` and `~/.mozilla/native-messaging-hosts`. **Wayland has no universal API for the focused application** — best-effort per compositor (KDE/KWin, wlroots-based) or graceful degradation to extension-provided **site tracking + idle**, which still covers the majority of the product value. Flatpak/Snap sandboxing complicates native messaging — ship distro packages/AppImage first.
- **Sequencing:** Windows alpha → Windows public beta → Windows v1.0 → **macOS port (estimate +6–10 focused weeks)** → **Linux port (estimate +5–9 focused weeks; Wayland best-effort)**. Any port is allowed to be community-contributed under MIT; keep platform adapters small so this is realistic.

## Consequences

- Synthesis Rev 3 reflects D1–D6 (free/MIT, no signing, L4 bleeped/animated, platform strategy, engineering quality bar, validation gates without revenue).
- The "Open decisions" list shrinks to: when/if to sign, strict-enforcement scope, macOS/Linux order, final visual identity, contribution process.
- Revenue is no longer a risk or a gate; sustainability is (maintainer time, issue load, release cadence).
- Unsigned distribution and no auto-update are accepted; README must say so plainly.
