# Security Policy

StillOnTask is a local-first, per-user Windows attention monitor. It has no server, no accounts and no network client in the desktop app or companion extension. Security and privacy claims are kept deliberately narrow; this page describes what is and is not protected, and how to report a problem.

## Supported versions

StillOnTask is **pre-alpha**. There is no stable release and no supported version line.

| Version | Supported |
|---|---|
| `main` / latest pre-alpha build | Best effort — fixes land on `main` and in the next published build |
| Any older pre-alpha build | No |

No backports, no security guarantees, and no bug bounty program. Builds are unsigned (see below).

## Reporting a vulnerability

Please report suspected vulnerabilities **privately**:

1. Use **GitHub Security Advisories**: repository **Security** tab → **Report a vulnerability** (<https://github.com/Arudchayan/stillontask/security/advisories/new>).
2. Do **not** open a public issue, discussion or pull request for a suspected vulnerability. If advisories are unavailable to you, open a minimal issue asking for a private channel — without details.
3. Include:
   - affected component (`stillontask`, `stillontask-nm`, `sot-core`, `sot-store`, `sot-bridge`, companion extension, installer/packaging, CI) and commit or version;
   - Windows version and, for the companion, browser and version;
   - steps to reproduce, a proof of concept if possible, and the impact you expect;
   - any suggested fix or mitigation.
4. Test only on your own machine and accounts, with test data. Do not access other people's machines or data, and do not run denial-of-service tests against anyone else.
5. Give us a reasonable window to investigate and ship a fix before publishing; we will coordinate disclosure with you in the advisory. Credit is given in the advisory/release notes if you want it. No payment can be promised.

This is a volunteer, pre-alpha project, so responses are best effort.

## Scope

### In scope

- **Caller allowlist and protocol** in `stillontask-nm.exe`, `sot-bridge` and the companion: escaping the exact-origin allowlist in release builds, bypassing frame/JSON validation (size cap, schema, `hello` ordering, `seq` monotonicity), or getting unauthorised output onto stdout.
- **Pipe and host spoofing:** pre-creating or squatting the per-user named pipe, spoofing the host or app side of the pipe, injecting forged observations, or reading data from the pipe. The pipe is per-user and same-user processes are outside the trust boundary, so these are defence-in-depth issues — but we still want reports.
- **Parser and memory-safety bugs** in untrusted input: TOML config (`sot-core`), native-messaging frames (`sot-bridge`), encrypted store records and JSON (`sot-store`), and later packs/imports. Panics, crashes or unbounded resource use reachable from malformed input at a trust boundary are in scope.
- **Path and file handling:** path traversal or arbitrary file write/delete through config, data, log or staging paths; the installer/uninstaller deleting or modifying files outside `%LOCALAPPDATA%\Programs\StillOnTask` and `%LOCALAPPDATA%\StillOnTask`.
- **Privacy leaks:** persisting or transmitting full URLs, paths, page titles, page content or keystrokes; adding telemetry or network requests to the app or companion; logging sensitive data; the extension collecting more than the base domain and the focus/audible/reason flags; the extension gaining permissions, host permissions, content scripts or remote code.
- **Installer and uninstaller:** touching registry keys or files belonging to other applications, requesting elevation, blocking or breaking uninstall, or failing to remove the `StillOnTask` Run value, the generated native-host manifest, or the `com.stillontask.host` keys it created.
- **Extension popup:** XSS or script injection in the popup, or any way for a web page to reach the extension's native-messaging port. (The popup renders static local UI and the extension has no content scripts.)
- **Build, packaging and release chain:** command injection or path abuse in `packaging/build-release.ps1`, the NSIS script or GitHub Actions workflows; tampered or mismatched artifacts/checksums; workflow permission or pinning problems.
- **Surprise privilege or persistence:** anything that elevates, installs a service/driver, adds hooks beyond the documented out-of-context foreground WinEvent hook, writes outside `HKCU`/`%LOCALAPPDATA%`, or enables auto-start without explicit opt-in.

### Out of scope

- **Same-user malware, administrators and physical access.** Anything running as your user, SYSTEM/administrators, keyloggers, screen capture, debuggers, or someone using your unlocked session is outside the threat model. DPAPI + AEAD are privacy hygiene, not a boundary against them.
- **Key loss after a password reset or profile corruption.** History becoming unreadable is a documented consequence of DPAPI user-scope keys.
- **Unsigned-binary friction.** SmartScreen "unknown publisher" warnings, Defender/antivirus false positives, and Smart App Control blocking unsigned builds are known trade-offs of shipping unsigned; report AV false positives to us as a bug, but the warning itself is not a vulnerability. Code signing and auto-update are intentionally deferred.
- **Debug-only overrides.** `STILLONTASK_DEV_ORIGIN` and `STILLONTASK_PIPE_NAME` are honoured only by debug builds and compiled out of release builds; a release build that honours them *is* in scope. The companion's pinned public manifest key and derived extension ID (`gmhmgdaeinjaaajfejdjidgeclaemmjb`) are intentional; the private key is not stored in this repository.
- **Third-party dependencies or browsers** with no reachable impact on StillOnTask (report upstream; tell us if it affects us).
- **Social engineering, phishing, or attacks requiring the user's own admin rights.**
- **Feature requests, UX issues and ordinary bugs** — use the public issue tracker.

## Threat model and security design (pre-alpha)

**Assets:** app/site usage aggregates, rule and nudge state, ignored-domain lists, and the integrity of rules and config.

**Assumptions and boundaries:**

- **Local-only.** No accounts, no telemetry, no analytics, no crash uploads. The desktop app and companion contain no network client. Updates are manual while builds are unsigned.
- **Data at rest.** Usage state is stored as XChaCha20-Poly1305 AEAD records in `%LOCALAPPDATA%\StillOnTask\data\`; the random 256-bit key is wrapped by Windows DPAPI in current-user scope (`CRYPTPROTECT_UI_FORBIDDEN`). There is no plaintext fallback. Tampering fails authentication. Config (`config.toml`), extension `ignoredDomains` and a manual **Export data…** file (`export.json`) are plaintext by design and documented.
- **Unsigned distribution.** No Authenticode signature. Every release publishes SHA-256 checksums; there is no silent auto-update while unsigned (auto-updating an unsigned executable would be a supply-chain hole). Users must verify checksums before running a build.
- **Extension least privilege.** The companion requests only `storage`, `tabs` and `nativeMessaging` — no host permissions, content scripts, `declarativeNetRequest`, history or cookies. The URL is reduced to a base domain inside the browser; incognito, intranet and restricted pages yield only a reason code. A build-time manifest guard fails the build if permissions grow or the pinned extension key/ID drifts. The manifest pins a public `key`, giving the same stable extension ID (`gmhmgdaeinjaaajfejdjidgeclaemmjb`) in Chrome, Edge and Brave; the private key is not in the repository.
- **Native host and pipe.** `stillontask-nm.exe` is a separate, tiny binary with no database, config, UI or network. It authorises caller arguments against a compiled allowlist (exact origin match, no wildcards or prefixes; debug-only override compiled out of release builds), validates every frame against protocol v1, and relays only validated frames between browser stdio and the per-user pipe `\\.\pipe\StillOnTask.<user SID>`, which the tray serves. The pipe uses a current-user-only DACL, fail-closed first-instance creation, peer image/session checks on both ends, a cap of 8 concurrent clients and 20 ms frame pacing. The allowlist check is defence in depth: any process running as the user can launch the host with any arguments, so the real boundaries are the per-user pipe and the browser's own native-host manifest lookup. Firefox add-on IDs are not wired yet (the Firefox allowlist is empty).
- **No invasive APIs in the alpha.** No administrator rights, no Windows service, no driver, no UIAccess, no global keyboard/mouse hooks, no UI Automation, no browser CDP or history database inspection, no WASAPI/audio capture, no clipboard, screenshots, microphone or camera. Idle time uses `GetLastInputInfo`; foreground tracking uses an out-of-context `EVENT_SYSTEM_FOREGROUND` hook plus a 1 Hz poll.
- **Auto-start is opt-in.** The app never enables auto-start on its own; opt-in writes only the `StillOnTask` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with `--autostart`.
- **Per-user installer.** `RequestExecutionLevel user`: no elevation, installs to `%LOCALAPPDATA%\Programs\StillOnTask`, writes only its own files, Start Menu shortcut, `HKCU\Software\StillOnTask`, its own Add/Remove Programs entry, the `StillOnTask` Run value on removal, and the `com.stillontask.host` native-messaging manifest/keys for Chrome, Edge and Brave. Uninstall is never blocked and asks before deleting `%LOCALAPPDATA%\StillOnTask`.

**Known pre-alpha limitations (being closed during the alpha):**

- An independent pre-alpha security/correctness audit ([`docs/design/12-alpha-audit.md`](docs/design/12-alpha-audit.md)) found no Critical or High defects and returned a conditional GO for a small private alpha. Its Medium findings were fixed (transient store I/O no longer triggers a reset; re-entrant tray window-procedure handling; configured idle threshold; snooze button cap; per-monitor DPI; meeting-app suppression; installer upgrade/ownership changes; bridge rebind and client caps). Residual items: pipe name is per-user rather than per-session (a second RDP/console session of the same user cannot use site tracking); no idle read timeout on connected clients (client cap and frame pacing exist); `%LOCALAPPDATA%\StillOnTask\data\` relies on the per-user profile ACL without an extra protected DACL or reparse-point check; parser fuzz targets are planned but not yet added.
- The latest installer changes (running-tray close, conditional registry-key removal) are syntax-reviewed but not NSIS-compiled here, and the installer has not yet been verified on a clean Windows VM (install, upgrade with app/browser running, uninstall with/without data). Treat pre-alpha builds as unreviewed for production use.
- Real-browser end-to-end verification passed in Edge 159 and Chrome for Testing 151 ([`docs/design/11-browser-e2e.md`](docs/design/11-browser-e2e.md)) before the audit-fix build; that build was re-verified with the real native host and two concurrent host connections. Branded Chrome 159 requires manual unpacked-extension loading.
- The companion is not listed on any extension store yet, Firefox is not wired (its add-on allowlist is empty), and the pinned extension ID/key flow assumes the extension is loaded with the manifest key generated from `companion/scripts/extension-key.mjs`.
- No code signing, no reproducible-build attestation and no signed updater yet.

## Hardening tips for users

- Download only from the official release page and verify the SHA-256 checksum against `SHA256SUMS.txt` (or the installer's `.sha256` file) before running anything.
- Do not disable Smart App Control, Defender or other Windows security features to run pre-alpha builds.
- Use a standard (non-administrator) Windows account for daily use.
- Keep `config.toml` free of secrets; it is plaintext. Treat `--log` files as private.
- If you no longer trust an installation: uninstall with data deletion, or manually remove `%LOCALAPPDATA%\StillOnTask`, `%LOCALAPPDATA%\Programs\StillOnTask`, and the `com.stillontask.host` registry entries under `HKCU\Software\...\NativeMessagingHosts`.
