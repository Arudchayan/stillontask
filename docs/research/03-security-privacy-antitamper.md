# StillOnTask — Threat Model, Privacy Architecture, Anti-Tamper & Distribution Security

**Date:** 31 December 2026  
**Status:** design research for v1 (not legal advice)  
**Scope:** Windows tray app, optional MV3 browser companion, native-messaging bridge, update channel, and a future optional sync/cloud feature.  
**Prior work reviewed:** Overstay (`E:\Repos\FocusTime`): local-only MV3 extension, time per base domain stored by local hour, 365-day default retention, typing-challenge unlock, strict mode, no `history` permission (`README.md`, `PRIVACY.md`, `wxt.config.ts`, `src/core/schema.ts`, `src/storage/index.ts`).

## Bottom line

- **Same-user malware, administrators, and physical access are not solvable client-side.** DPAPI, SQLCipher, code signing, and "locked" modes raise cost and protect against other users, offline copies, and casual tampering; they do not stop code running as the signed-in user. State this in the privacy policy and avoid "unbypassable" claims.
- **The biggest privacy win is not cryptography; it is not collecting the data.** Store registrable domains, app/game identifiers, and seconds in coarse time buckets. Do not persist full URLs, paths, queries, window titles, page content, keystrokes, screenshots, audio, or clipboard.
- **Encrypt the local database and isolate the network-using code.** SQLCipher with a random key wrapped by user-scope DPAPI, plus explicit user-only ACLs, is the v1 baseline. Put update checks in a separate updater process that has no database access; the tracker process should contain no network code.
- **Anti-tamper should be friction, not warfare.** Time locks, typed challenges, delays, visible countdowns, and tamper-*evident* records work. Blocking Task Manager, blocking uninstallers, killing processes, kernel drivers, and Safe Mode persistence look like unwanted software to Microsoft and antivirus vendors, and they are still bypassable by an administrator.
- **The browser companion can request far fewer permissions than Overstay.** For monitoring only, `tabs` + `nativeMessaging` + `storage` is sufficient. Never enable Chrome/Edge remote debugging or use UI Automation to scrape URLs.

---

## 1. Threat model

### 1.1 Assumptions, data flow, and trust boundaries

The reference design is a per-user, medium-integrity Windows application with no administrator rights, no service, and no kernel driver in v1. Processing steps:

```text
[Foreground app/game] --process id/name only--> [Tracker in tray process]
[Active browser tab] --domain only--> [MV3 extension] --stdio--> [Native host] --pipe--> [Tracker]
[Tracker] -> in-memory current bucket -> [SQLCipher DB + DPAPI-wrapped key]
[Config / roast packs / imports] -> strict validator -> [Tracker/DB]
[Separate updater] -> signed manifest/package over HTTPS -> [Updater verifies; signed installer/restart applies]
```

Trust boundaries:

1. **User session boundary.** Everything running as the same Windows user is inside the boundary. Other user accounts, guests, and offline disk readers are outside it.
2. **Browser boundary.** Web pages and content scripts are untrusted. The extension service worker is trusted code but runs in a browser profile that the user (and same-user malware) can modify.
3. **Import boundary.** Shared roast packs, config files, backups, and CSV/JSON imports are untrusted input, even if they look friendly.
4. **Network boundary.** Update metadata, downloads, and any future cloud service are untrusted until signature-verified.
5. **Future cloud boundary.** Sync changes the legal and threat model; it must not be added as an ordinary feature without a new review.

Threat modeling should use STRIDE for technical threats and LINDDUN for privacy harms, and be revisited whenever the attack surface changes, such as adding sync, blocking, or LLM roasts [R1][R2].

### 1.2 Assets

| Asset | Why it matters | Sensitivity |
|---|---|---|
| Usage history (domains, apps, games, times) | Reveals interests, mental health, relationships, work, political/sexual/health topics, habits | High |
| Current activity / window titles / full URLs | Most granular and most invasive; never needed in persistence | Very high |
| Limits, settings, strictness and lock state | Integrity is the product's value; tampering bypasses commitment | High (integrity) |
| Local encryption key, config MAC key | Compromise exposes all local history or allows undetected policy edits | High |
| Authenticode and update-signing keys | Compromise enables signed malware under the publisher's name | Critical |
| Reputation and publisher identity | Trust is existential; one signed bad release or PUA classification is costly | Critical |
| User's browser session, credentials, OS integrity | Must be untouched; StillOnTask should never expand its blast radius | Critical |
| Roast packs and user-generated text | Malicious input, injection, harassment, or defacement | Medium |

**Primary attack surfaces:** (1) local files — SQLCipher DB, key blob, policy marker, exports, logs, crash dumps, temp/WAL files; (2) IPC — browser extension → native host stdio → named pipe → tracker; (3) browser APIs and the extension service worker; (4) update manifest, download, and installer execution; (5) untrusted imports — roast packs, configs, backups; (6) OS integration — auto-start task/Run key, native-host registry entries, WER exclusion, notifications; (7) any future network/sync endpoint; and (8) the developer's release pipeline and signing keys. Each surface is mapped to mitigations in §2–§5.

### 1.3 Adversaries and their capabilities

| Adversary | Capability | Primary goals |
|---|---|---|
| Future self ("impulse adversary") | Can click quit, edit files, change clock, reinstall, use another browser; usually not a malware author | Escape limits/nudges with minimum effort |
| Other local user / guest | Own account, may read world-readable files, cannot read victim DPAPI blobs by default | Snoop history, change limits, annoy |
| Same-user infostealer or malware | Runs as the user, scans AppData, reads browser data, calls DPAPI, can read process memory, can kill/restart processes | Exfiltrate browsing/activity history, credentials, install persistence |
| Forensic / offline attacker | Copy of disk, backup, or exported file; may know user password or possess domain backup keys | Recover history or prove what sites were visited |
| Malicious or compromised extension / web page | Can call permitted extension APIs; web pages can influence extension messages | Read URLs/history, forge usage, pivot to native host |
| Network attacker | Intercept or block update/cloud traffic; cannot break TLS or Ed25519 signatures with current cryptography | Serve old/malicious updates, freeze updates, observe metadata |
| Release-pipeline attacker | Compromises repo, CI workflow, package registry, or signing identity | Publish signed backdoored release |
| Malicious pack/config author | Supplies roast packs or config files to a user | Inject content, crash app, corrupt policy, socially engineer |
| Social engineer | Fake support, fake update, fake "unlock" site, phishing | Steal credentials or payment, convince user to disable protections |
| Misusing employer/parent (not an external attacker) | Uses app for covert monitoring of others | Covert surveillance; legal and reputational harm |

### 1.4 Threat register

Likelihood (L) and impact (I) are relative to a typical solo consumer installation: Low/Medium/High, impact Critical for signing keys. Mitigations are detailed in later sections.

| # | Threat | L / I | Mitigation (section) |
|---|---|---|---|
| T1 | Future self bypasses commitment: quits app, edits DB/config, changes clock, deletes lock state, uninstalls, or uses another browser | High / Medium | Friction tiers, time lock + challenge + delay, monotonic timing, redundant sealed lock state, tamper-*evident* events; no Task Manager blocking. Be honest that per-user locks are bypassable (§4). |
| T2 | Other local user reads usage DB/config or edits limits | Medium / High | User-scope DPAPI + SQLCipher; LocalAppData ACLs; never `CRYPTPROTECT_LOCAL_MACHINE`; no readable filenames/logs; separate Windows accounts (§2.4). |
| T3 | Same-user infostealer scans AppData, memory, or calls DPAPI | Medium / High | Minimize persisted data, encrypt DB, no plaintext logs/temp/exports, exclude WER, don't keep keys on disk unwrapped; accept residual risk; signing + updates reduce malware ingress (§2, §5). |
| T4 | Forensic/offline access to disk or backup | Medium / Medium | User-scope DPAPI (not LocalMachine), SQLCipher, no data in Roaming AppData, recommend BitLocker/device encryption, warn exports leave the boundary (§2.4, §2.7). |
| T5 | Compromised or malicious browser extension reads/forges usage | Medium / Medium | Minimal permissions, active tab only, skip incognito, no host permissions unless blocking, fixed extension IDs, receive-only native host, schema/size validation, no privileged commands (§3). |
| T6 | Network exfiltration or telemetry from tracker, extension, or UI assets | Low / High | Core tracker has no network code; separate updater with no DB access; no analytics/fonts/CDN; CI egress test; explicit disclosure of update requests (§5.4, §6.5). |
| T7 | Update-channel compromise serves malicious or rolled-back build | Low / Critical | Ed25519-signed manifest, pinned keys, hash/size checks, version floor, staged rollout, TLS, protected release workflow, offline update key (§5.4). |
| T8 | Malicious shared roast pack or imported config/backup exploits parser, UI, or policy | Medium / Medium | Data-only JSON, strict schema with unknown fields denied, byte/count/length limits, plain-text rendering, no HTML/eval/template engine/URLs, no auto-apply to locked policy (§2.5). |
| T9 | Social engineering: fake support, fake updater, fake unlock page | Medium / High | Sign every binary, publish verification steps, no remote unlock, support never asks for passwords/PINs, clear recovery docs, official domain/repo only (§4.5, §5.2). |
| T10 | Over-privileged admin/SYSTEM service, driver, or always-elevated UI | Medium / High | Per-user medium-IL v1; no service/driver; future service scoped narrowly and reviewed separately; UI never elevated; least-privilege IPC (§4.4, §7.2). |
| T11 | DLL hijacking / unsafe DLL search path / malicious working directory | Low / High | Fully qualified paths; `SetDefaultDllDirectories` / `LOAD_LIBRARY_SEARCH_*`; `DefaultDllImportSearchPaths` for P/Invoke; never load from CWD, `%TEMP%`, or PATH; sign binaries (§5.1, §7.2). |
| T12 | Unsafe IPC: named-pipe squatting, permissive ACL, unauthenticated peer, oversized/fuzzed messages | Low–Medium / High | `FILE_FLAG_FIRST_PIPE_INSTANCE`, explicit user-only DACL, reject remote clients, verify server owner SID, no impersonation, size caps, strict message schema, no secrets returned (§3.2, §7.2). |
| T13 | Remote debugging (CDP), DevTools, or UIAccess/UI Automation fallback exposes browser content | Low / High | Never enable CDP or release devtools; no `debugger` permission; use extension APIs; no UIA fallback; if extension is absent, record only browser app time (§3.3). |
| T14 | Future sync/cloud stores plaintext history server-side or widens breach impact | Medium / High | Separate threat model and DPIA; explicit opt-in; E2E encryption with user-held key; minimal metadata; no silent migration; DSAR/export/delete; DPA; strong account auth (§1.4, §6). |
| T15 | Logs, crash dumps, clipboard, temp files, notifications, or exports leak URLs/titles | Medium / Medium | No sensitive fields in logs; WER exclusion via `WerAddExcludedApplication`; no custom crash upload; clipboard never read; SQLCipher `temp_store=MEMORY`; generic notifications; encrypted exports by default (§2.6). |
| T16 | Dependency, GitHub Action, or package-registry supply-chain compromise | Low / High | Lockfiles, audit tools, minimal dependencies, SHA-pinned Actions, read-only `GITHUB_TOKEN`, OIDC for signing, protected release environment, offline update key, SBOM, provenance (§5.5). |
| T17 | AV/EDR or PUA misclassification blocks download/install or scares users | Medium / Medium | No keyboard hooks, input synthesis, UIA scraping, process killing, Task Manager blocking, packers, or Safe Mode tricks; consistent signing; submit false positives; transparent docs (§5.6). |
| T18 | Misuse for covert employee/parental monitoring | Medium / High (legal/reputational) | Self-monitoring positioning; no remote admin/stealth mode; visible tray/icon; ToS prohibits covert monitoring of others; no accounts/cloud in v1 (§6.3). |
| T19 | Extension disabled, removed, or unsupported browser; site coverage silently incomplete | Medium / Low | Record browser app time only, surface "site tracking unavailable" in UI, never present partial data as complete (§3.1). |
| T20 | Clock rollback, task deletion, or fresh-profile bypass of per-user locks | High / Medium | Use monotonic time for sessions; cross-check wall clock; flag anomalies; explain Safe Mode/new-account/admin bypasses; do not pretend Locked is unbypassable on admin accounts (§4.3). |

**Out of scope:** a compromised OS or administrator, kernel malware, hardware keyloggers, coercive physical access, and a user who deliberately reverse-engineers the binary. These can only be mitigated partially with BitLocker, Secure Boot, separate standard-user accounts, and physical security.

---

## 2. Data minimization and local storage design

### 2.1 What to collect and what never to collect

| Data | v1 decision | Rationale |
|---|---|---|
| Full URL, path, query string, fragment | **Never persist or log**; extension reduces to registrable domain before sending | Paths/queries leak searches, private documents, password-reset tokens, account IDs, and health/financial topics [R21]. |
| Registrable domain (eTLD+1, e.g. `twitter.com`, `youtube.com`) | **Persist** inside encrypted DB; user can group `twitter.com` and `x.com` under one limit like Overstay | Minimum needed to attribute browser time. Use public-suffix parsing; handle private suffixes deliberately. |
| Intranet/private hostnames, IP literals, localhost | **Do not persist by default**; bucket as "Other" unless user opts in per target | Internal hostnames can reveal employer, customer, or home-lab details; low utility for public-site limits. |
| Incognito/InPrivate tabs | **Do not track**; extension must skip `tab.incognito` and users should not grant incognito access | Respect user intent; prevents surprising retention of sensitive browsing. |
| Page title / window title | **Never persist, log, notify, or export**; avoid reading where possible | Titles reveal document names, email subjects, patient names, game/chat content. Distinguish apps/games by process identity instead. |
| App/game identity | Persist stable label: executable base name + signer/publisher for desktop apps; sanitized slug; Steam/known game ID matched from process identity | Full executable paths can contain the Windows username (`C:\Users\alice\...`) and reveal installed software; store `app:firefox`, not the full path. |
| Page content, DOM, keystrokes, clipboard, screenshots, audio, microphone | **Never** | Not needed for time tracking; would turn the app into spyware and trigger AV/legal risk. |
| Usage events with timestamps (site-switch log) | **Not persisted**; aggregate in memory and write buckets | Raw event logs are far more sensitive than totals. |
| Settings, limits, strictness, lock events | Persist, protected and integrity-checked | Needed for function and commitment integrity. |
| Network telemetry | **None**, hard-coded off | Trust is existential; no analytics even "anonymous" ones. |

**Browser-side reduction.** If the extension computes the domain, the native host and tracker never see the full URL. Use a maintained public-suffix library such as `tldts` (Overstay uses `allowPrivateDomains: false`, so all `*.github.io` pages share `github.io`) [Overstay `src/core/domain.ts`]. Document whether private suffixes are merged; merging is more private and easier to limit, though it can over-attribute shared-hosting domains. Skip `chrome://`, `edge://`, `about:`, file, extension, and non-http(s) URLs.

### 2.2 Aggregation granularity and retention

Raw events are unnecessary. Track the current target in memory and flush seconds to a bucket every 30–60 seconds and on target change, idle, lock, suspend, or shutdown. Count only while the session is unlocked and the user is active (idle threshold configurable; Overstay defaults to 60 seconds).

| Bucket | Resolution | Default retention | Purpose |
|---|---|---|---|
| Minute bucket | 1 minute | **2 days** (current + previous day) | Accurate restarts, current-day limit counting, today's timeline |
| Hour bucket | 1 hour | **30 days** | Weekly rhythm and recent patterns |
| Daily total | 1 day | **90 days** | Long-term trends and limit history |
| Max cap | — | **365 days** (configurable 7–365) | Aligns with privacy expectations without indefinite retention |
| Commitment/integrity events | Event time only | **30 days after session ends** | Show "commitment broken/abandoned"; no activity context |

This is intentionally tighter than Overstay's 365-day hourly history. Rollups should run during daily maintenance: build hours/days, verify checksums, then delete expired detail. Use one local day key based on the user's configured reset hour; do not store timezone or location. On uninstall, drop the database and key.

### 2.3 Hashing vs plaintext inside the database

Unkeyed hashing of domains or URLs is **not anonymization**. The domain space is small and enumerable: an attacker with a hash and a list of popular domains can recompute hashes and identify most entries. Research on hashing for privacy shows that one-to-one hashes enable re-identification and discrimination attacks on enumerable identifiers, and Safe Browsing analyses showed that even truncated hashes of domain names can be re-identified [R10][R11]. Hashing also breaks display, limits, and grouping unless a lookup map is retained, which defeats the purpose.

Keyed HMAC with a random per-install key protects a *stolen copy of the hash file* from offline dictionary attacks only when the key is not stolen with it. If the key is protected by user-scope DPAPI, a same-user attacker can decrypt it; if it is stored in the same config, it adds nothing. HMAC is also deterministic, so it links records over time and still permits frequency analysis.

**Recommendation:** do not field-hash domains. Encrypt the whole database with SQLCipher and keep domain labels in plaintext *inside* the encrypted database. Use a random per-install HMAC key only for optional pseudonymous export ("share anonymous stats") if that feature is ever added; never ship it as the primary protection. Never put domains, app names, or URLs in file names, registry value names, log messages, or notification text.

### 2.4 Encryption at rest: DPAPI + SQLCipher (and its limits)

**What DPAPI protects.** `CryptProtectData` with default user scope typically allows decryption only by the same user on the same computer; `CRYPTPROTECT_LOCAL_MACHINE` allows *any* user on the computer to decrypt and must not be used. A roaming user profile is a documented exception, and an administrator password reset (not a user-initiated change) can make data unrecoverable [R3][R4]. DPAPI attaches a MAC, but Microsoft recommends application-level integrity checks because error behavior on tampering is not fully reliable [R4].

**What DPAPI does not protect.** Any process running as the same user can call `CryptUnprotectData` on the same blob. That is precisely how infostealers harvest browser secrets despite DPAPI, and why Google added App-Bound Encryption—which attackers then targeted via remote debugging and memory access [R7][R8][R9]. An optional-entropy value compiled into the app is not a secret; it raises the bar only for generic DPAPI-dump tools. Do not describe DPAPI as protection against malware running as the user.

**Recommended baseline:**

1. Generate a random 256-bit SQLCipher key with the OS CSPRNG at first run.
2. Wrap it with user-scope `CryptProtectData` (`CRYPTPROTECT_UI_FORBIDDEN`, no LocalMachine flag, optional app entropy as a minor speed bump) and store the blob in `%LOCALAPPDATA%\StillOnTask\data\key.dpapi`.
3. Open SQLCipher with the raw key; never use a human passphrase as the database key. SQLCipher does not store the password/key and leaves key management to the application; a random key held in a platform keystore/DPAPI is the documented pattern [R5][R6].
4. Store the DB and `-wal`/`-shm`/journal only under `%LOCALAPPDATA%\StillOnTask\data\`, with an explicit DACL granting only the current user (and SYSTEM for backup/restore if needed). Never use `%APPDATA%` Roaming. SQLCipher encrypts WAL and journal pages; still set `PRAGMA temp_store=MEMORY`, `PRAGMA secure_delete=ON`, and keep rollups short [R6].
5. If the key cannot be unprotected or the DB fails integrity checks, **do not fall back to plaintext**. Explain that local history is unreadable and offer reset. For commitment state, losing the key must not silently unlock; follow the documented recovery path (§4.3).

**SQLCipher vs SQLite Encryption Extension (SEE) vs wrapping a whole plain SQLite file.** SQLCipher is open source (verify current license and build flags) and integrates with Rust (`rusqlite`/bundled SQLCipher) and many C# wrappers; SEE is a commercial SQLite extension. Both encrypt pages transparently once open. Encrypting only selected fields or wrapping a plain DB file with DPAPI leaves plaintext temp files, journals, WAL, and row counts/metadata, and is easy to get wrong. If binary size or build complexity rules out SQLCipher, the next best option is an audited AEAD record store (e.g., AES-256-GCM or XChaCha20-Poly1305 with a DPAPI-wrapped random key), not field-level obfuscation or a hand-rolled cipher.

**TPM/Windows Hello / App-Bound options.** A TPM-backed key or Windows Hello gate can harden a *Locked* tier or protect exports, but unattended auto-start tracking must open the DB without a user prompt, so the ordinary baseline remains user-scope DPAPI. App-Bound Encryption is Chrome-specific infrastructure and not a general SDK for third-party apps; building a privileged identity-check service would add far more attack surface and admin burden than it removes. Revisit only with a dedicated security review.

### 2.5 Config, lock state, and shared roast-pack integrity

- **Config and lock state:** serialize the policy (tier, limits, lock window, rules hash) into a canonical form and store `HMAC-SHA256(key_mac, canonical_bytes)`. Keep `key_mac` wrapped by user-scope DPAPI in a separate file. If HMAC verification fails, do not crash and do not silently accept the edit: for Normal, restore defaults; for Stubborn, mark the commitment `tamper` and apply the recovery delay (§4.4). This detects casual edits, sync corruption, and unsophisticated tampering—not a same-user attacker who can call the app or read memory.
- **Redundant lock marker:** keep the sealed commitment record in the SQLCipher DB and a second sealed copy in `HKCU\Software\StillOnTask\State`. HKCU is user-writable, so this is not a security boundary; it raises the bar for naive database deletion and lets the app detect partial tampering. If one is missing or invalid while the other says a lock is active, record a tamper event. Clearing both is equivalent to bypass; do not pretend otherwise.
- **Shared roast packs:** treat as untrusted text, not code. Use a JSON schema with `deny_unknown_fields`, maximum file size (e.g., 256 KiB), maximum entries (e.g., 500), maximum characters per entry (e.g., 280), allowed fields only (`format`, `id`, `name`, `locale`, `entries[]` with `min_percent`, `level`, `text`). Reject control characters, HTML, scripts, links, and template syntax beyond a fixed allowlist of placeholders (e.g., `{target}`, `{over_minutes}`). Render as plain text. Never use a general template engine, `eval`, dynamic class loading, or Markdown-to-HTML rendering for packs [R55][R57]. If packs are ever distributed as ZIP, validate every entry path inside the destination and reject links (Zip Slip) [R56]; simpler to require a single JSON file.
- **Curated packs:** optional Ed25519 signature from the developer key lets the UI show "verified pack"; unsigned packs remain allowed but clearly labeled, and can never alter limits, lock state, or privacy settings.

### 2.6 Logs, crash dumps, clipboard, notifications, and uninstall

| Surface | Risk | Rule |
|---|---|---|
| Application logs | Domain/app names, error paths, tokens | Production logging off or `error` only with stable event codes (e.g., `DB_OPEN_FAILED`); never log URLs, titles, target names, keys, or message payloads [R21]. If a user opts into diagnostic logs, redact/aggregate and warn before sharing. |
| Windows Error Reporting / crash dumps | Minidumps can contain decrypted pages, keys, current domain in memory | Call `WerAddExcludedApplication(L"stillontask.exe", FALSE)` and same for native host/updater; no Sentry/custom upload. Note: an administrator can still configure LocalDumps machine-wide, and OS diagnostics outside the app's control may collect crash data depending on Windows settings [R12][R13][R14][R15]. |
| Error UI / telemetry | Reveals names in screenshots or reports | Generic crash dialog with error code; copy details only after confirming no sensitive data; no automatic screenshot. |
| Clipboard | Windows clipboard history/cloud sync can retain copied text; reading clipboard snoops unrelated data | Never read clipboard. Typing challenges ignore paste/drop and do not touch clipboard APIs. Never copy history/domains to clipboard except an explicit user "Copy" action, with a warning that clipboard history may retain it [R82]. |
| Temp files / SQLite spill | Plaintext pages in `%TEMP%` | Keep all data under the ACL'd data directory; SQLCipher with in-memory temp store; no plaintext CSV/JSON staging; atomic temp files stay in the data directory (encrypted or immediately renamed with user-only ACL); crash-safe write pattern. |
| Notifications / toasts | Windows Action Center and lock screen retain toast text | Default to generic text ("A limit is almost up", "Your break starts now"). If names are shown, make it opt-in and exclude sensitive names; never put URLs/titles in toasts. Microsoft Store policy likewise forbids confidential info in notifications [R66]. |
| Exports and backups | Leave DPAPI/SQLCipher boundary; may sync to cloud drives | Explicit user action only; warn that exports are unencrypted unless "encrypted export" is checked; default to encrypted export (passphrase + Argon2id + AEAD) or at minimum a prominent warning; plaintext CSV requires confirmation; save via user-chosen path, no silent copy to Desktop/OneDrive. |
| Uninstall | Leftover DB, autostart task, registry keys, native-host manifests, WER exclusion | Uninstaller removes DB (including `-wal`/`-shm`), `key.dpapi`, policy marker, autostart entry/task, HKCU native-host registry keys, Start Menu shortcut, WER exclusion, and caches; confirm deletion and tell the user exported files are not removed. MSIX package data is cleaned automatically [R44]. |
| Roaming / Backups / Windows Search indexing | Roaming AppData can sync encrypted blobs (DPAPI may still decrypt under roaming profiles); indexers can read plaintext | LocalAppData only; mark data folder not-to-index; keep DB encrypted; warn users who back up the whole profile. |

### 2.7 Recommended schema and privacy defaults

All tables below live inside the SQLCipher database. `meta` and `settings` are integrity-protected; `usage_*` tables contain only aggregate counts.

```sql
CREATE TABLE meta (
  key TEXT PRIMARY KEY,
  value BLOB NOT NULL              -- schema_version; no PII
);

CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL              -- typed, validated, HMAC-covered policy
);

CREATE TABLE targets (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('app','game','site')),
  target_key TEXT NOT NULL,        -- 'site:youtube.com', 'app:firefox', 'game:steam:730'
  display_name TEXT NOT NULL,      -- user-facing label; never a URL/title
  UNIQUE (kind, target_key)
);

CREATE TABLE limits (
  id INTEGER PRIMARY KEY,
  target_id INTEGER NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
  daily_seconds INTEGER NOT NULL CHECK (daily_seconds BETWEEN 60 AND 86340),
  weekday_mask INTEGER NOT NULL CHECK (weekday_mask BETWEEN 0 AND 127),
  enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE usage_minute (
  day TEXT NOT NULL,               -- local reset-day, YYYY-MM-DD
  minute INTEGER NOT NULL CHECK (minute BETWEEN 0 AND 1439),
  target_id INTEGER NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
  seconds INTEGER NOT NULL CHECK (seconds BETWEEN 0 AND 60),
  PRIMARY KEY (day, minute, target_id)
) WITHOUT ROWID;

CREATE TABLE usage_hour (
  day TEXT NOT NULL,
  hour INTEGER NOT NULL CHECK (hour BETWEEN 0 AND 23),
  target_id INTEGER NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
  seconds INTEGER NOT NULL CHECK (seconds BETWEEN 0 AND 3600),
  PRIMARY KEY (day, hour, target_id)
) WITHOUT ROWID;

CREATE TABLE usage_day (
  day TEXT NOT NULL,
  target_id INTEGER NOT NULL REFERENCES targets(id) ON DELETE CASCADE,
  seconds INTEGER NOT NULL CHECK (seconds BETWEEN 0 AND 86340),
  PRIMARY KEY (day, target_id)
) WITHOUT ROWID;

CREATE TABLE commitments (
  id INTEGER PRIMARY KEY,
  tier TEXT NOT NULL CHECK (tier IN ('normal','stubborn','locked')),
  started_at INTEGER NOT NULL,
  ends_at INTEGER,
  rules_hash BLOB NOT NULL,
  ended_reason TEXT CHECK (ended_reason IN ('expired','challenge','abandoned','tamper','uninstall'))
);

CREATE TABLE integrity_events (
  id INTEGER PRIMARY KEY,
  ts INTEGER NOT NULL,
  kind TEXT NOT NULL               -- 'policy_mac_bad', 'clock_rollback', 'state_missing'
);
```

**Default settings (privacy-first, configurable unless marked hard):**

| Setting | Default | Notes |
|---|---|---|
| `minute_retention_days` | 2 | Range 1–14 |
| `hour_retention_days` | 30 | Range 7–180 |
| `daily_retention_days` | 90 | Range 7–365; maximum cap 365 |
| `store_window_titles` / `store_full_urls` | **hard false** | No UI toggle; never persist |
| `track_intranet_hosts` | false | Public registrable domains only |
| `track_incognito` | **hard false** | Extension must skip incognito |
| `notify_show_target_name` | false | Generic toasts by default |
| `telemetry_enabled` | **hard false** | No code path in tracker/extension |
| `auto_update` | true (if online) / false for "zero-network mode" | Update check only fetches a static signed manifest, with no usage data; document IP exposure (§6.5) |
| `export_format` | encrypted backup | Plaintext JSON/CSV requires explicit confirmation |
| `strictness` | Normal | Normal / Stubborn / Locked (§4.4) |

Do not create a table for raw site events, window titles, or URLs. If a future feature needs path-level limits (Overstay's roadmap mentions `youtube.com/shorts`), store only the matching category label (e.g., `youtube.com/shorts`) client-side after a clear opt-in; never store full query strings.

---

## 3. Browser-side security

### 3.1 Permissions: what the companion extension actually needs

Chrome's permission warnings describe API capabilities, not how narrowly the code behaves. `tabs` warns "Read your browsing history"; `<all_urls>` warns "Read and change all your data on all websites"; `webNavigation` also warns "Read your browsing history"; `history` warns "Read and change your browsing history on all your signed-in devices" [R58][R61]. Adding a warning-bearing permission in an update disables the extension until the user accepts it [R60][R61]. Some warnings are merged: `tabs` + `<all_urls>` shows the broader host warning, and `tabs` + `history` shows the broader history warning [R61].

| Capability | Overstay (existing) | StillOnTask companion v1 | Notes |
|---|---|---|---|
| `storage` | Yes | Yes | Local settings/queue; no warning |
| `tabs` | Yes | **Yes, if tracking automatically** | Needed to read active tab URL; warning "Read your browsing history". The API can read all tabs, so code must process only the active tab of the focused normal window and never enumerate/store other tabs [R58][R60]. |
| `activeTab` | No | No | No install warning, but only grants temporary access after a user gesture; unsuitable for continuous tracking [R59]. |
| `nativeMessaging` | No | **Yes** | Starts the native host and frames JSON on stdio [R22]. |
| Host permissions (`<all_urls>`) | Yes | **No for monitoring-only** | Needed for content scripts, cross-origin fetch, or `declarativeNetRequest` redirects. Add only as `optional_host_permissions` if site blocking returns, with an explicit in-product explanation [R60][R61]. |
| `webNavigation` | No | No | Not needed for active-tab domain; same warning as `tabs` [R58]. |
| `history` | No | **No** | Overbroad; not needed and never use it [R58]. |
| `declarativeNetRequestWithHostAccess` | Yes | No for v1 (nudges only) | Justified in Overstay because it redirects blocked sites to a local block page. If StillOnTask blocks later, request host access optionally and review the warning impact [R58]. |
| `idle`, `alarms`, `notifications` | Yes | Not needed in extension | Native app owns idle detection, timers, and native Windows toasts; avoids duplicate tracking logic. |
| `cookies`, `scripting`, `webRequest`, `debugger` | No | **No** | Not needed; `debugger` would expose CDP and is a red line. |
| Content scripts | None needed | None | Service worker only. With no content script, web pages cannot directly message the extension; still validate `sender` on any runtime message and never expose `onMessageExternal` [R22]. |

For Firefox, native messaging uses `allowed_extensions` rather than `allowed_origins`, and the add-on ID belongs in `browser_specific_settings` [R25]. Overstay also declares `data_collection_permissions: { required: ['none'] }` for Firefox 140+; keep equivalent honest declarations if StillOnTask ships there. Start with Chromium (Chrome/Edge) and add Firefox only after the native-host protocol and manifest differences are tested.

**Accuracy of browser data.** The companion should send only `{v, type:"activity", domain, active, idle, ts}` to the native host, where `domain` is already reduced to a registrable domain (or omitted when unknown/incognito/restricted). Skip incognito even if the user grants access. If the extension is missing, disabled, or unsupported, the tracker must record browser *application* time with site unknown and show "site tracking inactive" in the UI, rather than silently guessing.

### 3.2 Native-messaging host hardening

Native messaging is a real privilege boundary only for browser-originated commands, not for a same-user attacker. The recently published "Native Menace" analysis found that Chromium and Firefox search user-level host manifests before system-level ones; on Windows, an unprivileged process can write `HKCU\...\NativeMessagingHosts\...` and shadow a machine-wide manifest. It also showed that extension IDs/origins can be spoofed outside the store using a custom browser profile, and that the protocol has no built-in channel authentication or integrity protection [R23][R24]. Design accordingly:

1. **Manifest and registration.** Use a reverse-DNS host name (e.g., `com.stillontask.host`), `"type": "stdio"`, an absolute `path` to the dedicated host binary in the install directory, and `allowed_origins` listing only the exact published extension IDs (Chrome Web Store and Edge Add-ons IDs as applicable), never wildcards [R22][R24]. Register under Chrome and Edge keys (`HKCU\Software\Google\Chrome\NativeMessagingHosts\<name>`, `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\<name>`) and Firefox's key if supported. Edge checks HKCU before HKLM, 32-bit view before 64-bit, and falls back to Chromium/Chrome keys; list both store IDs in one manifest if sharing it [R24]. Remove these keys on uninstall.
2. **Dedicated minimal host.** `stillontask-nm.exe` has no UI, no network, no database access, no settings write access, and no admin. It accepts only activity events and returns a tiny acknowledgment. It never answers "what did I use today?", "unlock", "change limit", "open URL", or "run update." If the tracker is not running, exit cleanly; do not launch elevated binaries.
3. **Caller validation.** Chrome/Edge pass `chrome-extension://<id>/` as argv[1] on Windows, plus `--parent-window=...` [R22][R24]. Check argv[1] against the exact allowlist before reading stdin (defense in depth; not a security boundary [R23]). Also require the host to be launched by the browser or by a same-user process—do not treat origin as proof of trust.
4. **Framing.** Each message is a 4-byte length in native byte order followed by UTF-8 JSON; host→browser messages are capped at 1 MB, while browser→host messages can be up to 64 MiB [R22]. Cap incoming messages much lower (e.g., 16 KiB), reject length 0 or > cap before allocating, and read exactly the declared bytes. In C/C++, set stdin/stdout to `_O_BINARY` to avoid CRLF corruption [R22]; Rust stdio is binary by default.
5. **Strict schema.** Validate with a typed parser that denies unknown fields: exactly one message type (`activity`), version integer, domain format (LDH/Punycode labels, length ≤ 253, no path/colon/whitespace), booleans, timestamp integer within a small window, bounded `ts`. Drop malformed messages silently or log only an error code to `stderr`; never echo payloads.
6. **Protocol hygiene.** Only protocol frames go to `stdout`; any diagnostic text goes to `stderr`, and production logging is off [R22]. Never let an unhandled panic print a backtrace/domain to stdout. Exit on EOF; do not keep detached background workers.
7. **Bridge to the tracker over a named pipe.** If the native host forwards events to the tray process, create the pipe with `FILE_FLAG_FIRST_PIPE_INSTANCE` to prevent squatting, an explicit DACL granting only the current user (and no Anonymous/Everyone), and remote clients rejected [R19][R20]. The host should connect with identification-level security and verify the pipe server's owner SID before sending; the server should validate the client's session/user and every message. Use a bounded message size and no impersonation. Do not expose a localhost HTTP/WebSocket API as an alternative; any local process (and sometimes web pages) can reach loopback, and CORS is not authentication.
8. **One-way data flow.** The extension cannot read history, limits, or keys from the host. If the extension ever needs settings, push only a minimal `tracking_on/off` flag; never return usage totals. A compromised extension should be able to corrupt today's site attribution (bounded by rate limits and server-side sanity checks), not exfiltrate the user's history.
9. **Extension-side hygiene.** No remote code, no `eval`, no external scripts/fonts/images, default MV3 CSP, no analytics. Validate `sender.id`/`sender.url` if message listeners are added. Keep the extension source public and reproducible; the CWS review is easier when the listing explains exactly why `tabs` and `nativeMessaging` are needed.
10. **Deployment note.** A dev extension ID differs from the published store ID [R24]. Make the ID a build-time constant; after publishing, update the host manifest and test both Chrome and Edge. Never ship a wildcard or temporary ID in a release.

### 3.3 Why no DevTools Protocol or UI Automation fallback

**Remote debugging is not an option.** Enabling `--remote-debugging-port` or `--remote-debugging-pipe` gives a local client full control of tabs, cookies, storage, navigation, and JavaScript execution. Infostealers have increasingly used Chrome remote debugging to bypass browser cookie protections, and SpecterOps demonstrated enabling CDP inside an already-running browser process [R7][R8][R9]. Chrome 136+ ignores these switches for the default data directory unless a non-default `--user-data-dir` is supplied [R7]; that "fix" is not acceptable for StillOnTask because it would require a separate profile (no user sessions/extensions) and still exposes complete browser control. Never enable CDP in the companion, and ensure any WebView2/Electron/Tauri UI shell disables DevTools and remote debugging in release builds. Do not request the `debugger` permission.

**UI Automation is not a safe fallback.** UIA can read window content across process boundaries, including browser omniboxes/pages, and changes with browser/Accessibility implementations. To cross integrity levels it requires the `uiAccess` manifest flag, Authenticode signing, installation in a secure location such as Program Files, and Microsoft explicitly says UIAccess should not be used by applications that are not assistive technologies [R28]. UIA has also been used as an EDR-evasion and UI-manipulation technique [R29]. It is brittle, invasive, and could expose page content way beyond a domain. **Recommendation:** no UIA in v1. Without the extension, count the browser as an app (or use a user-configured manual site entry), not a scraped URL.

**Other browser-data shortcuts to reject:** reading Chrome/Edge History SQLite files, cookies, or Local State; injecting into browser processes; screen-scraping the address bar; OCR/screenshot analysis; global keyboard hooks; audio capture. Each creates far more risk than the feature is worth and will draw AV/EDR attention.

### 3.4 How Overstay's permissions compare

Overstay's manifest requests `storage`, `tabs`, `idle`, `alarms`, `notifications`, `declarativeNetRequestWithHostAccess`, and `<all_urls>` (`wxt.config.ts`). That is a coherent least-privilege set *for an extension whose job is to block arbitrary sites*: DNR redirection needs host access, and `tabs` needs privileged URL access. It does **not** request `history`, `cookies`, `webRequest`, or `scripting`, and PRIVACY.md accurately says it does not read page content or store full URLs/titles. Its permission set is still broad enough to produce the strongest host warning; users must trust the code, which is why the local-only, no-network, open-source posture matters.

StillOnTask differs in four ways:

1. **No host permission if it only nudges.** Drop `<all_urls>` and `declarativeNetRequestWithHostAccess` unless/when blocking ships; that removes the "read and change all your data on all websites" warning at the cost of not redirecting sites.
2. **Native host adds a new boundary.** Overstay has no native messaging or IPC beyond browser APIs. StillOnTask must treat the native host as untrusted-input software and keep it receive-only, schema-validated, and DB-free.
3. **Encryption and integrity move to the app.** `browser.storage.local` is protected mainly by the OS user profile; Overstay's JSON/CSV exports are plaintext and its retention is 365 days (`PRIVACY.md`, `src/core/schema.ts`). StillOnTask should use SQLCipher/DPAPI, tighter default retention, and encrypted exports.
4. **Claims must match network behavior.** Overstay can truthfully say it makes no network requests. If StillOnTask checks for updates, its privacy policy must disclose that request (and IP exposure) even though no usage data is sent—see §6.5.

---

## 4. Anti-tamper for a commitment device

### 4.1 What competitors actually ship

| Product | Mechanisms | What it resists | Limits and lessons |
|---|---|---|---|
| **Cold Turkey** (Windows/macOS) | Requires admin. Locks: timer, random-text typing (1–999 chars), time range, password (Pro), restart. Locked blocks fail the uninstaller, require the browser extension, disable some settings, and block the installer/time changes; "Frozen Turkey" locks, logs off, or shuts down the PC [R30]. | Casual disabling, uninstalling, disabling extension, changing clock/settings during a lock | Still bypassable by an administrator, Safe Mode, or another OS/tool; blocking installers/updates causes support pain. Strong friction, not a security boundary. |
| **Freedom** (Windows/macOS/mobile) | Locked Mode prevents quit/logout/uninstall during an active session and blocks edits/removals; Windows options can also block Task Manager and Settings. Weekly early exit is on by default; optional daily 5-minute break; support cannot end sessions [R31][R32]. | Impulse quitting, uninstall, Task Manager kill, settings changes (with options) | Account/cloud required; blocking Task Manager/Settings is aggressive and can look like unwanted software; escape valves are deliberately built in. |
| **SelfControl** (macOS, open source) | Privileged helper/daemon rewrites `/etc/hosts` and pf firewall rules; block survives restart and deleting the app; a daemon checks integrity every 15 seconds and re-adds rules; known issue: editing `/etc/hosts` removes the block while running [R33]. | App deletion/restart during a block; casual hosts edits | Admin can stop the daemon or edit hosts; still a good model for a transparent, minimal, open-source supervisor. |
| **Brick** (phone accessory) | Physical NFC tag: tap to brick, tap again to unbrick; strict mode blocks deleting blocked apps; five emergency "unbricks" then support must refresh them [R35][R36]. | Impulse use when the tag is far away; app deletion in strict mode | Defeated if the tag is carried; physical separation is the active ingredient. Hardware is out of scope for a Windows-only v1. |
| **FocusMe** (Windows) | Admin install; "Extra Protection Service" restarts the app, guards files, can run in Safe Mode, kills tampering processes, blocks process suspension, blocks Task Managers/Settings, protects uninstall/startup/switch user/sign out [R34]. | Standard users; casual Task Manager/uninstall/startup cleaners | Heavy, aggressive, likely AV/PUA friction; an administrator can still stop/delete it. Not a good model for a self-owned admin account. |
| **Overstay** (prior work) | Typing challenge with escalating sentence length, 5-minute grace, strict mode with no override; no uninstall/password/service protection; browser-only [Overstay README]. | Impulse override inside the browser | No defense against disabling the extension, another browser, or uninstalling; intentionally simple and local. |

### 4.2 Mechanism-by-mechanism evaluation

| Mechanism | Real effect without admin/SYSTEM | How it is bypassed | Security, AV/PUA, and ethics | Verdict |
|---|---|---|---|---|
| **Password / PIN gate** | Stops casual changes in the UI; Argon2id verifier with attempt throttling raises guessing cost | Delete/replace local DB, offline edit, reinstall, new Windows profile; a forgotten PIN locks the owner out | No OS protection; recovery burden; suitable mainly for an accountability partner's PIN | Optional in Stubborn; never claim it secures local files |
| **Delayed edits / cooldown** | High behavioral friction; defeats impulse | Wait, kill app, reboot, change clock | Zero system risk; transparent; allows a deliberate decision | **Recommended core mechanism** |
| **Typing challenge** | Moderate friction; engages deliberate reasoning; Overstay already uses it | Typing slowly/automation; copy-paste must be blocked in the UI | Low risk; accessibility concern (offer non-typing alternative for motor impairments); avoid shaming | **Recommended core mechanism** |
| **Task Scheduler logon task** | Starts app reliably at logon; per-user task can restart on failure; no stored password with interactive token [R38][R39] | User deletes/disables task; Safe Mode; new profile | Low risk; visible and standard; not tamper-proof | **Recommended for auto-start**, not anti-tamper |
| **Windows service** | Can supervise policy and relaunch agents; standard user cannot stop an ACL-hardened service; auto-restart [R37] | Any administrator can stop/delete it (UAC); Safe Mode unless registered; offline edit | High design complexity and privilege risk; over-privileged services are a top attack surface; AV scrutiny | **Only optional Locked/partner tier**, separate review, not v1 |
| **Running elevated** | No real anti-tamper benefit for a self-owned admin account | UAC self-approval, Task Manager, Safe Mode | Expands blast radius; UI/tray/DB should never be elevated | **Never elevate the tray app** |
| **Watchdog processes** | Restarts a killed peer after a delay | Kill both, delete files, Safe Mode, reboot | Arms race; CPU/battery use; terminates/relaunches look malicious; no boundary | **Do not build** |
| **HKLM/HKCU registry policies** | HKLM can enforce settings machine-wide with admin; HKCU is user-editable | Admin edits/deletes; policy conflicts; system damage | Invasive, poor uninstall story, often blocked in managed environments | **Do not use for self-monitoring** |
| **Blocking Task Manager / Settings / uninstaller** | Blocks the obvious UI route | `taskkill`, renamed tools, another admin session, Safe Mode, boot media; backups | Triggers "lack of control"/tampering concerns; harms user; can get app classified as unwanted [R40] | **Never** |
| **Kernel driver / minifilter** | Strongest technical enforcement (block process launch, registry/file protection) | Admin can disable/remove; boot media | Requires signed, attested driver; huge attack surface, BSOD/security risk, AV scrutiny | **Never for v1** |
| **SafeBoot service registration** | Makes a service start in Safe Mode, closing that common bypass | Admin removes it or uses WinRE/another account | Looks like malware persistence; Microsoft treats Safe Mode exploitation as tampering behavior [R40] | **Avoid**; revisit only if a real partner/admin product exists |
| **Physical token (FIDO2/NFC)** | Strong friction if token is stored away from PC; analogous to Brick [R35][R36] | Token kept nearby; loss; cloning/recovery | Requires hardware and recovery design; strong commitment-device property | **Optional future, not v1 baseline** |
| **Clock checks / monotonic timers** | Detects rollback and sleep jumps; session countdown survives clock changes while running | Admin changes clock while app is off; offline registry edit | Low risk; should flag anomalies rather than silently fail open | **Recommended supporting control** |
| **Restart-to-unlock rule** | Mild friction; gives a legitimate escape if the UI is stuck | Restart | Low risk; Cold Turkey offers it [R30] | Optional |

### 4.3 Honest bypass analysis

- **As the same non-admin user:** you can kill the process, delete `%LOCALAPPDATA%\StillOnTask`, clear HKCU entries, uninstall the app, disable the extension, switch to another browser/profile, or use a VM. A per-user Stubborn lock only raises the effort and makes the decision visible. Removing app data resets the state; redundant sealed markers catch naive single-file deletion but not a user who clears everything.
- **As an administrator on your own PC:** every client-side lock falls. You can stop/delete a service, boot Safe Mode, create a new admin account, use Windows Recovery Environment, take ownership of files, unload drivers, or edit the registry offline. UAC is a confirmation prompt, not a boundary against the account owner.
- **Safe Mode:** starts Windows with minimal drivers and services; third-party per-user startup apps and ordinary services do not run. FocusMe explicitly adds a "Run in Safe Mode" option, confirming that default behavior [R34]. Registering under `SafeBoot` is technically possible but has the malware-like persistence concern noted above.
- **New Windows account:** per-user tasks, HKCU Run entries, and LocalAppData databases are absent in a new profile, so monitoring and limits disappear. A machine-wide Locked service could cover sessions only if the day-to-day account is a standard user and the administrator password is held by someone else; an admin can create another admin account.
- **Clock:** `GetTickCount64`/interrupt-time counters are monotonic across sleep for elapsed session time; wall-clock schedules reset at the configured hour. Persist the last-seen wall time and flag backward jumps or missing intervals. This is tamper-*evident*; an offline editor can change the target timestamp.
- **Coverage gaps:** another browser without the extension, private windows, portable browsers, VMs, mobile devices, web wrappers, or a reinstall reduce site accuracy. Show a "site tracking via extension: active/inactive" status so the user is not misled.

**What is realistically enforceable without admin/SYSTEM:** reliability (auto-start, crash restart), friction (time lock, typed challenge, cooldown, escalating unlock cost), integrity detection (HMAC/sealed state, tamper events), and visibility (countdown, abandoned-commitment record). Nothing prevents a determined same-user or admin from stopping monitoring.

### 4.4 Recommended tiered strictness

| Tier | Install / privilege | Behavior | Unlock/change path | Honest limit | v1? |
|---|---|---|---|---|---|
| **Normal** | Per-user, no admin | Limits and nudges; instant setting changes; can pause/quit freely; auto-start visible in Startup Apps/Task Scheduler | No lock; confirm destructive resets; export backup | A habit aid, not a commitment device | **Yes (default)** |
| **Stubborn** | Per-user, no admin; Task Scheduler logon task + auto-restart; config HMAC + sealed duplicate lock marker | A "commitment" (e.g., 2h deep-work block or daily limits) can be started; editing locked limits, ending early, or quitting the app opens a deliberate flow: 2-minute cooldown, then type a generated passage (length/escalation grows with repeated attempts) with paste blocked. Exiting via Task Manager or deleting files is not prevented; on next launch it is recorded as `abandoned`/`tamper` and shown in the UI. No blocking of Task Manager, Settings, uninstall, or other processes. | Finish the time window; or complete cooldown + challenge + optional partner PIN to end early; time ends it automatically; uninstall always possible after cooldown/challenge | Any same-user with file access can bypass (kill, delete, reinstall, clock, new browser); defeats impulse, not determination | **Yes** |
| **Locked** | Optional, explicit admin-consented install; standard daily Windows account + separate admin/accountability partner; supervisor service + non-admin agent | Machine-wide policy enforced by a minimal supervisor service (auto-restart, hardened ACL against stop/delete by the standard user) while the agent runs in the user session; tracks browser/site coverage and shows lock status; agent exit is relaunched; partner/admin is the only early release path | Admin/partner PIN or credentials; natural expiry; controlled uninstall by admin | On an admin self-use account it is only a UAC speed bump. Safe Mode, another admin account, WinRE, or removing the service defeats it. Requires dedicated security review; no SafeBoot registration, no Task Manager blocking, no kernel driver | **Deferred (v2)** |

**Practical advice for the solo author:** ship Normal and Stubborn first. Use Task Scheduler (interactive token, least privilege, no stored password) for reliable auto-start and restart-on-failure, but do not call it protection [R38][R39]. Give Stubborn a clear "End commitment" dialog that names the cost and records the abandonment; that voluntary record is often more motivating than a hidden kill-blocker. Delay Locked until there is a real accountability-partner workflow; a service that only annoys the same admin owner adds risk without adding enforcement.

### 4.5 Where the line is between a commitment device and malware-like behavior

Microsoft's unwanted-software and PUA criteria are a useful red line: software must give notice and consent for what it does, must not disguise its presence, must let users start/stop/revoke it, must use standard install/uninstall, and must not evade security products, tamper with security settings, or exploit Safe Mode [R40]. A commitment device changes the cost of the next click; malware removes the user's agency.

**In bounds:** an informed, visible lock; countdown; explicit "start commitment"; cooldown; typed challenge; partner PIN with rate limiting; a tamper event shown after the fact; exit allowed with a recorded cost; natural expiry; admin recovery path; plain-text roasts that the user chooses; no hidden background process names.

**Out of bounds for StillOnTask:** hiding the tray icon or process; blocking Task Manager, Settings, Control Panel, uninstaller, or other apps; killing processes; preventing shutdown/restart/logoff; kernel drivers; disabling security tools or asking users to add broad Defender exclusions; Safe Mode persistence; boot/recovery tampering; fake error dialogs; holding data hostage; remote unlock by "support"; escalating roasts into harassment or threats; collecting data for third parties. The moment a feature only works by keeping the owner from inspecting or removing the software, it is no longer a commitment device.

---

## 5. OS hardening and secure coding for a tray app

### 5.1 Language choice, process isolation, and binary mitigations

| Dimension | Rust | C# / .NET |
|---|---|---|
| Memory safety | Strong compile-time guarantees; `unsafe` is explicit and auditable | Managed memory safety; P/Invoke and unsafe blocks remain |
| Footprint | Small native binary, no runtime; good fit for "ultra-lightweight" | Self-contained runtime is tens of MB; NativeAOT/trimming helps; single-file extraction can create temp files and AV noise |
| Win32 access | `windows-rs`; keep `unsafe` in a small platform crate; `#![forbid(unsafe_code)]` elsewhere | P/Invoke with `DefaultDllImportSearchPaths`; watchdog/GC overhead small but non-zero |
| Toolchain maturity | Excellent; CFG support is toolchain/flag dependent; audit `unsafe` and `build.rs` | Mature Windows tooling, debugging, MSIX templates; larger dependency surface |
| Recommendation | **Preferred for v1** given the lightweight/security goals | Acceptable if development speed dominates; measure footprint and AV results before committing |

**Rust notes.** Rust's ownership model removes whole classes of memory-safety bugs, but `unsafe` blocks, FFI, and proc-macros/build scripts remain attack surface; enable Windows exploit mitigations and verify the produced PE rather than assuming [R51][R53]. CFG is available in rustc through `-C control-flow-guard` on Windows targets, but it is off by default; enable it (e.g., `-C control-flow-guard=y`), confirm what your stable toolchain emits, and inspect with `dumpbin`/BinSkim [R52][R53][R54]. Set release profile options deliberately: `panic = "abort"` (smaller, no unwinding; pair with WER exclusion so crash dumps are less likely), `overflow-checks = true` where the overhead is acceptable, LTO, one codegen unit, and stripped release symbols kept privately for debugging. Do not pack, obfuscate, or UPX the binary. For C#, compile with the standard Windows mitigations, use `DefaultDllImportSearchPaths` on every P/Invoke, and avoid single-file extraction to temp directories [R18].

**Binary loading.** Call `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32)` (or an explicit narrower set) before loading libraries; use fully qualified paths with `LoadLibraryEx` and `LOAD_LIBRARY_SEARCH_*`; never load from the current directory, `%TEMP%`, or `PATH` [R16][R17]. Do not set the process working directory to user-writable locations. Check PE headers in CI for ASLR (`DYNAMICBASE`/`HIGHENTROPYVA`), DEP/NX, CFG, and stack cookies [R52]. These mitigations limit exploitation of a bug; they do not replace eliminating the bug or reducing the attack surface.

**Recommended process model (v1):**

| Process | Privilege | Network | Data access | Role and hardening |
|---|---|---|---|---|
| `stillontask.exe` (tray/tracker/UI) | Medium IL, standard user, `asInvoker` | **None** (no HTTP stack or updater code linked) | Owns SQLCipher DB and DPAPI-wrapped key; reads/writes LocalAppData | Foreground/idle sampling, bucketing, limits, nudges, config validation, named-pipe server for native-host events; single-instance mutex; no admin manifest, no UIAccess, no hooks, no input synthesis, no audio/mic/screenshot |
| `stillontask-nm.exe` (native-messaging host) | Medium IL, standard user, started by browser | None | No DB, no config writes | Minimal stdio bridge; validates origin argument, frame size, and schema; forwards activity events over the named pipe; exits if tracker is absent (§3.2) |
| `stillontask-update.exe` (updater) | Medium IL, standard user | HTTPS to fixed update endpoints only | **No DB access**; staging and verification only | Fetches static manifest, verifies Ed25519 signature, version floor, size/hash, and Authenticode signature of the downloaded installer/package; hands off to the signed installer or restart helper (§5.4) |
| `StillOnTaskService.exe` (Locked tier, later) | Least privilege that works; defer until v2 | None | Policy/status only, no usage DB | Supervisory role only; no arbitrary command channel; separate review (§4.4) |
| Browser extension (Chrome/Edge MV3) | Browser sandbox | None | `storage` + active tab domain only | Sends domain events to native host; no content scripts, no host permissions for v1 (§3) |

**Auto-start:** use a per-user logon mechanism that is visible to the user. HKCU `Run` is simplest; a per-user Task Scheduler task with an interactive-token logon trigger, no stored password, least privilege, and restart-on-failure is more reliable for Stubborn and is still user-removable [R38][R39]. Do not run at boot as a service in v1; do not hide from Startup Apps/Task Manager. "Game detection" should use process identity (image name/version info/AppUserModelID or known game ID), never process memory reads or injection into game/anti-cheat processes; sample the foreground window at about 1 Hz, not in a tight loop that looks like `GetForegroundWindow` spam to EDR.

### 5.2 Code signing, SmartScreen, and certificate options

Sign every executable that ships: installer, uninstaller, tray app, native host, updater, and helper DLLs. Use SHA-256, a trusted timestamp, and one consistent publisher identity; do not modify binaries after signing. Unsigned or self-signed releases trigger SmartScreen ("Windows protected your PC"), may be blocked by Smart App Control, and are unsuitable for public distribution [R41][R43].

| Option (as of Dec 2026) | Cost | Who can use it | SmartScreen / Store | Notes |
|---|---|---|---|---|
| **Microsoft Store MSIX** (Store re-signs) | Free signing; Store account fee may apply | Worldwide | **No SmartScreen warning**; Store-distributed | Best default for commercial distribution; per-user install; no certificate to manage. MSI/EXE submissions must be signed by you [R41][R43]. |
| **Azure Artifact Signing** (formerly Trusted Signing) | Basic **$9.99/month** (5,000 signatures, then $0.005 each); Premium $99.99/month (100,000 signatures); not pro-rated [R42] | Organizations in USA, Canada, EU, UK; **individuals only in USA and Canada**; paid Azure subscription; identity validation [R41][R83] | Reputation builds over time; **initial warnings expected**; not Store-eligible | Microsoft-recommended non-Store route; keys held in Microsoft HSMs; integrates with CI/OIDC; no USB token. If you are an individual outside the US/Canada, this route is unavailable. |
| **OV certificate** (DigiCert, Sectigo, etc.) | Roughly $150–$300/year [R41] | Worldwide | Same as Artifact Signing (reputation builds over time) | Private key on HSM/USB token; automation requires a cloud HSM or manual signing; another reason Store MSIX is attractive for a solo developer. |
| **EV certificate** | Roughly $400+/year [R41] | Worldwide | **No longer bypasses SmartScreen** (change in 2024); same reputation-building path | Premium buys enterprise credibility, not instant SmartScreen trust; not justified for v1 just for warnings [R41][R43]. |
| **Self-signed / unsigned** | Free | Dev/test | Blocks or warns public users | Self-signed only for local development; never ship. |

**SmartScreen mechanics.** Reputation uses the file hash and the signing certificate's publisher reputation; new files may warn until they accumulate clean downloads, which Microsoft says can take weeks and hundreds of clean installs. Reputation does not transfer across different publisher identities, and changing certificates resets or weakens it [R43]. Budget for early-adopter warnings, publish release verification steps, and keep one signing identity. Microsoft Store distribution avoids download warnings entirely [R41][R43].

**Key custody.** Prefer Artifact Signing or Store signing so the Authenticode private key never lives on a laptop or in GitHub. If using OV, keep the token/HSM offline and never commit a PFX. Use a **separate** Ed25519 update-signing key stored offline; do not reuse the Authenticode key for manifest signatures.

### 5.3 Installer and data layout

- **Per-user install (v1, simplest):** `%LOCALAPPDATA%\Programs\StillOnTask\` (binaries) and `%LOCALAPPDATA%\StillOnTask\data\` (DB, keys, policy). No admin prompt; uninstall removes per-user files. The install directory is writable by the same user, so it does not protect against same-user malware—but neither does anything else in that session; the goal is avoiding elevation and blast radius. Never put data in Program Files (write virtualization/ACL errors) or Roaming AppData.
- **Program Files install (optional, admin):** binary directory becomes read-only to standard users, reducing casual tampering and enabling future Locked/partner mode. Cost: UAC at install/update and a machine-wide uninstall. Do not request admin for normal monitoring just to "look secure".
- **MSIX (recommended for Store/commercial):** per-user install, files under `Program Files\WindowsApps` are read-only to the app and tamper-checked at launch, app state is separated, and uninstall is clean [R44]. Full-trust MSIX (medium IL) can still run a tray app and use most Win32 APIs; AppContainer is stronger isolation but likely incompatible with global foreground/process visibility, tray integration, and native messaging—prototype before promising it [R45][R46]. Validate auto-start, native-messaging registration, Task Scheduler behavior, and any future service under MSIX packaging; if Locked needs a machine-wide service, it may require a separate classic installer.
- **Winget:** publish an installer manifest with the signed installer URL and SHA-256. It helps discoverability and verification but is not a substitute for signing or SmartScreen reputation.
- **Installer behavior:** write only what you own (HKCU keys, LocalAppData, Start Menu shortcut, native-host registry entries, auto-start entry). No custom scripts from the network, no bundled extras, no PATH modification, no machine-wide firewall rules. The uninstaller must always complete after any active commitment is resolved (Normal: immediately; Stubborn: cooldown/challenge or natural expiry; Locked: admin release) and delete all app data as described in §2.6.

### 5.4 Auto-update security

TLS alone is not enough: the update server, CDN, GitHub release, or DNS could be compromised. TUF-style metadata exists to defend against arbitrary software, rollback, freeze, and mix-and-match attacks by signing metadata with role keys, tracking versions, and enforcing expiry [R47][R48].

**Recommended updater design:**

1. **Isolation.** The updater is a separate unsigned-input parser with no DB access; it only downloads, verifies, and hands a verified package to the installer/restart helper. The tracker never parses update metadata.
2. **Signed manifest.** Serve a static JSON manifest over HTTPS from a fixed host (GitHub Releases asset or static CDN path). Include `schema`, `channel`, `version` (strictly increasing integer), `min_supported_version`, `published_at`, `expires_at`, `artifacts[]` with `arch`, `kind`, `url`, `size`, `sha256`, and signed rollout metadata. Sign a domain-separated canonical encoding with Ed25519 (`stillontask-update-v1\0` prefix); pin the public key in the binary.
3. **Verify in order.** Signature and canonicalization → `expires_at` not stale → offered version ≥ installed version (or an explicitly signed emergency rollback) → download from HTTPS with a size cap → exact byte length and SHA-256 → Authenticode signature of the installer/package and expected publisher → apply. Reject any mismatch and keep the current version.
4. **Rollback/freeze protection.** Store the highest accepted manifest version and a monotonic update counter in DPAPI/HMAC-sealed state outside the app DB and never accept a lower version without an explicitly signed rollback. Enforce manifest expiry with local-clock sanity checks. TUF's full role separation (root, targets, snapshot, timestamp) is the gold standard; for a solo dev, an offline root key that signs a rotated release key, a long-lived release key, and a short-lived timestamp manifest are a pragmatic subset [R47][R48][R49].
5. **Key custody.** Sign the update manifest **offline** with an Ed25519 key on a hardware token or air-gapped machine, or with a cloud HSM requiring manual/human approval. The release workflow builds, tests, and uploads artifacts; a separate human-approved step (or offline signing) creates the manifest. Do not put a raw update key in GitHub Actions secrets. If a workflow can sign and publish without a human, a compromised workflow can ship malware that passes every signature check [R50].
6. **Staged rollout.** Manifest includes a rollout percentage; each install computes a local bucket from a random install secret and only takes the update if `bucket < percentage`. No install identifier is sent to the server. Start at 5–10%, watch crash/false-positive reports, then promote.
7. **Distribution choice.** On GitHub Releases, an attacker with repo write could replace assets, but cannot forge the detached manifest signature. A self-hosted CDN adds control but also cost and a temptation to add analytics; if used, serve only static manifest/artifact files with no tracking IDs and no query identifiers. Update checks inherently expose IP address and user-agent to the host—disclose this.
8. **Recovery.** Publish a key-rotation/incident plan: rotate the release key with the offline root, revoke a compromised Authenticode certificate through the CA, publish a security advisory, and offer a manual download path. Keep an explicit "updates disabled" state visible, not silent.

For v1, "automatic update check + manual confirmation to install" is a good compromise; automatic install can follow once signing and manifest verification are tested end to end.

### 5.5 Supply-chain hygiene for a solo developer

| Area | Minimum v1 | Stronger |
|---|---|---|
| Repository access | 2FA/passkeys on GitHub, branch protection on `main`, required review for your own release PRs where practical, secret scanning + push protection, no long-lived npm/Azure tokens in repo | Hardware security keys, signed commits/tags, CODEOWNERS on `.github/workflows` [R50] |
| Dependencies | Commit lockfiles; run `cargo audit`, `cargo deny`, `npm audit`/OSV-Scanner in CI; minimize crates/packages; review new dependencies; pin Rust toolchain; check licenses | `cargo vet`, dependency cooldown/quarantine, reproducible dependency mirrors, remove unnecessary `build.rs`/postinstall scripts |
| CI/CD | Pin third-party Actions to full commit SHAs; top-level `permissions: contents: read`; never use `pull_request_target` with secrets; build releases only from protected tags; use a protected `release` environment with required approval | Build provenance/attestations, SLSA-style levels, two-person review when a collaborator joins, separate signing workflow that cannot be modified by a normal PR |
| npm publishing (if applicable) | OIDC trusted publishing, staged publish with 2FA approval, disallow traditional tokens, provenance [R49] | Limit trusted publisher to one workflow/environment; verify tarball contents before promotion; note provenance proves which workflow built the package, not that the code is benign [R49][R50] |
| Signing | Authenticode via Store or Artifact Signing OIDC scoped to release environment; offline update signing key | Hardware-backed keys, dual control, documented rotation/revocation drill |
| Release artifacts | SHA-256 checksums, signed manifest, SBOM (CycloneDX or SPDX), source tag/archive, release notes with security fixes | Reproducible builds with published instructions and independent verification, transparency log/provenance |
| Verification | CI runs tests, lint, dependency audit, PE hardening checks, extension bundle scan for network calls/remote code; manually verify downloaded installer before publishing | External security review before Locked/cloud features; fuzzing native-host/config parsers |

### 5.6 Avoiding Defender/AV false positives and PUA classification

Monitoring apps touch APIs that malware also uses, so false positives happen: ActivityWatch users reported Defender alerts on its watcher binaries, and Mouse Jiggler (which synthesizes input) has repeatedly been flagged as a trojan [R80][R81]. Microsoft's criteria describe "unwanted software" behaviors including lack of notice/choice, hiding or disguising activity, preventing users from stopping/removing software, and tampering/evasion; PUA categories explicitly include evasion and poor reputation [R40].

**Design rules:**

- **Idle:** use `GetLastInputInfo` + a wrap-safe tick calculation; do not install `WH_KEYBOARD_LL`/`WH_MOUSE_LL` via `SetWindowsHookEx`, which is the canonical keylogger pattern and will draw AV and user distrust [R26][R27]. Note `GetLastInputInfo` is session-specific and its tick value can move non-monotonically on injected input; clamp negative values and use it only for idle heuristics, never security decisions [R26].
- **Foreground/app tracking:** poll at ~1 Hz, read process image name/version info, cache results, and stop when locked/idle. Avoid anti-cheat process memory reads, overlays, DLL injection, and `SendInput`.
- **No audio, microphone, loopback, screenshots, clipboard, or browser-file readers.** If media-aware tracking is ever needed, use the extension's audible-tab state, not OS audio capture.
- **No packaging/obfuscation:** no UPX, no self-extracting runtime, no hidden auto-start, no process killing, no Task Manager blocking, no Safe Mode persistence.
- **Sign every build consistently** and publish a short "How it works / APIs we use" page. Submit suspected false positives to Microsoft's Security Intelligence portal and document the outcome; never tell users to disable Defender or exclude whole folders.

---

## 6. Privacy, legal, compliance, and AI roasts

*This section is engineering-oriented research, not legal advice. Get counsel before commercial launch, especially if adding sync, accounts, employer/parental use, or LLM features.*

### 6.1 GDPR and UK GDPR

**Local self-monitoring.** The GDPR does not apply to processing by a natural person in the course of a purely personal or household activity with no connection to professional/commercial activity (Art. 2(2)(c), Recital 18) [R69]. The EDPB's connected-vehicle guidance applies the same reasoning to apps that process data locally and send nothing to the manufacturer/controller; it also stresses that providers of the means must still build privacy and security by design [R68]. The CNIL's 2025 mobile-app recommendation goes further: a publisher that merely supplies software, where the user decides, processing is local and compartmentalized, and the publisher cannot access the data, may not be a controller for that processing [R70]. For StillOnTask's local-only, no-account v1, this is a strong position—but it is fact-specific, and regulators can differ.

**When it changes.** If StillOnTask adds cloud sync, accounts, remote LLM roasts, analytics, or is sold as an employee/parental monitoring service, the developer will generally be a controller (or processor) and must address lawful basis (contract or legitimate interests, not "consent" by default for everything), transparency, data minimization and storage limitation, Art. 28 processor terms, Art. 32 security, breach handling, and data-subject rights. UK GDPR mirrors these duties; the ICO's right-to-erasure guidance gives a one-month response window where applicable [R71][R72].

**Practical steps even for local-only v1:** publish a privacy policy describing exactly what is stored, where, for how long, and how to delete it; make deletion in-app and on uninstall actually work (and explain backups/exports); honor deletion requests by explaining the developer holds no server-side copy and giving self-service steps; collect no analytics; design privacy by default (ICO/UK GDPR Art. 25) [R72]. If data is ever sent to a subprocessor, sign a DPA and list the subprocessor in the policy.

### 6.2 CCPA/CPRA

The CCPA applies to for-profit businesses doing business in California that collect consumers' personal information and meet a threshold: over $26.625 million in annual gross revenue, buying/selling/sharing the personal information of 100,000+ consumers or households, or deriving 50%+ of annual revenue from selling/sharing it [R73][R74]. California's definition of personal information expressly includes internet or network activity such as browsing history [R74]. A solo-developer, local-only v1 with no accounts, analytics, or sales is very likely below those thresholds and not a "business" under the CCPA, and it does not sell or share data. Do not advertise "CCPA compliant" as a blanket claim. If sync, accounts, or analytics arrive and thresholds are met, add a notice at collection, deletion/correction/opt-out-of-sale-or-share paths (don't sell/share at all), sensitive-PI limits, and service-provider terms [R73][R74].

### 6.3 Parental monitoring, employee monitoring, and COPPA

- **Product posture:** StillOnTask is a *self*-monitoring tool. Keep it visible, user-installed, locally administered, with no remote fleet dashboard or stealth mode. Parents may choose to install it on a family PC, but it should not be marketed as a parental-control or employee-monitoring product without a separate compliance review.
- **Children and teens:** COPPA applies to operators of commercial websites/online services directed to children under 13 that collect, use, or disclose personal information from children, with a verifiable parental consent requirement [R77]. The amended COPPA Rule was effective June 23, 2025, with most compliance obligations due by April 22, 2026 [R78]. A general-audience, local-only desktop app that does not direct itself to under-13s and transmits nothing to the developer is far from COPPA's core case, but marketing to kids/teens, accounts, cloud sync, or remote roasts would require fresh analysis. Do not claim "COPPA compliant" or "kid-safe" casually, and do not design roasts to be humiliating or unsafe for minors.
- **Employees:** employer use is monitoring of workers. Laws and labor obligations vary (notice/consultation, works councils, state monitoring laws, NLRA Section 7 concerns about surveillance chilling protected concerted activity) [R75][R76]. EFF's bossware reporting documents how invasive and opaque workplace monitoring harms workers [R75]. If an employer wants this, they need notice, proportionality, and legal review; the product should not add remote administration, hidden collection, or manager dashboards by default. Put an acceptable-use clause in the EULA/ToS prohibiting covert monitoring of other people.

### 6.4 Store requirements

**Chrome Web Store.** Any extension handling user data must post an accurate, current privacy policy covering collection, use, sharing, and parties with whom data is shared; this applies even when data is only processed/stored locally [R63][R65]. Limited Use requires data use to be necessary for the disclosed single purpose, prominently disclosed, and not used for ads, creditworthiness, or unrelated transfers; the developer must certify compliance [R62]. The July 2026 policy update (enforcement from 1 August 2026) tightens this to data *strictly necessary* to the single purpose and expands prominent-disclosure duties [R64]. For StillOnTask: single purpose = self-monitoring screen/site/app time and limits; justify `tabs` and `nativeMessaging`; fill the Privacy practices tab accurately (active-tab domain tracking is likely web-history/user-activity data—confirm definitions with current CWS guidance rather than checking "no data"); disclose local processing and export/uninstall behavior; no remote code; no analytics.

**Microsoft Store.** Policy 10.5.1 requires a privacy policy for products that access, collect, or transmit Personal Information, and explicitly names Desktop Bridge/Win32 products; the policy must describe what is accessed, how it is used, stored, secured, with whom it is disclosed, and user controls [R66][R67]. 10.5.2 requires opt-in consent before sharing with third parties; 10.5.4 requires modern cryptography for stored/transmitted personal information; 10.5.5 requires purpose limitation and express consent for highly sensitive data; 10.5.8 requires compliance with children's privacy laws [R66]. Notifications must not contain information a customer would reasonably consider confidential (10.9.3) [R66]. Products must not disable platform safety/comfort features (10.2) [R66]. Anti-tamper features that block uninstall/Task Manager or use Safe Mode persistence may also fail Microsoft's unwanted-software/PUA criteria, even if they never ship as malware [R40]. Submit MSIX for Store signing unless you have a compelling reason to use an MSI/EXE (which you must sign yourself) [R41].

### 6.5 What claims can be made?

| Claim | Safe? | Conditions / safer wording |
|---|---|---|
| "No telemetry, no analytics, no ads, no accounts" | **Yes, if enforced** | No analytics SDK, no crash upload, no remote fonts/images; add CI egress/static checks. |
| "100% local" / "No data leaves your device" | **Only in zero-network mode** | Auto-update checks or remote roasts make this false or misleading; even WER/OS/browser activity is outside your control. If updates are on, say: "Your usage data never leaves your device. The only network request is a signed update check, which sends no identifiers beyond your IP address and standard HTTPS metadata." |
| "No browsing history stored" | **Yes, if precise** | Say "we store only base-domain time totals, app/game names, and settings—no URLs, paths, queries, or page titles." Do not say "no history" if minute-level/domain history is stored locally. |
| "Encrypted at rest / key protected by Windows DPAPI" | **Yes, with caveat** | Add: "does not protect against malware or someone who can use your Windows account." Avoid "bank-grade/military-grade." |
| "We never see your data" | **Yes for local-only** | False if sync, remote LLM, or crash uploads are introduced. |
| "Anonymous data" | **No** | Domain/app/time data is personal data and pseudonymous at best; avoid the word "anonymous." |
| "GDPR/CCPA compliant" | **Avoid as a slogan** | Use "local-only by design; see privacy policy"; get jurisdiction-specific review before compliance claims, especially with accounts/sync. |
| "COPPA compliant / kid-safe" | **Avoid unless built and reviewed for it** | Do not target under-13 users; don't add social/roast features for minors without expert review. |
| "Tamper-proof / unbypassable / locked mode" | **No** | Say "friction + tamper-evident"; document exactly what is and is not enforced (§4). |
| "Works in every browser/private window" | **No** | Site coverage requires the extension in that browser; show tracking status honestly. |

**Verify with an egress and disk test before publishing claims:** run tracker and native host for 24 hours with outbound traffic blocked except the updater, confirm no requests; confirm `usage.db` contains no plaintext target strings with `strings`/hex inspection; run `strings` over logs/temp/exports; test a second Windows user cannot read the first user's data; test uninstall leaves no registry keys, task, or data.

### 6.6 Future sync/cloud (design gate)

Do not add sync as an ordinary feature. If it is ever built: explicit opt-in separate from local use; end-to-end encryption so the server stores only ciphertext (key derived from a user passphrase via Argon2id or paired-device key exchange, never escrowed); minimal metadata (account identifier, device count, ciphertext size/timestamps—avoid IP logs); account protection with passkeys/2FA and recovery-code design that does not silently escrow the content key; separate threat model/DPIA, DPA, privacy policy, DSAR and deletion flow; no analytics or ad tech; client-side encryption before upload; no domains/usage in server logs; an independent security review before launch [R68][R69][R72]. A "sync" that sends plaintext domains to your server destroys the trust position and makes the developer a controller of sensitive behavioral data.

### 6.7 AI/LLM-generated roasts

**v1 recommendation: no LLM.** Use local, curated template packs with deterministic grading based on overage, streak, time of day, and user-selected tone. This keeps the "no data leaves device" property, zero per-nudge cost, offline functioning, and no model-provider dependency. Template text is data, not code (§2.5).

If remote generation is ever offered:

- **Consent and opt-in:** off by default, separate switch, plain explanation of exactly what is sent. Update privacy policy, CWS privacy tab, Microsoft Store listing, and marketing claims.
- **Minimize what is sent:** prefer derived context such as "28 minutes over a 30-minute limit on a social site; tone: funny; level 3," not domain names, URLs, window titles, or a history dump. If target names are needed for the joke, make sending them a separate explicit opt-in.
- **Vendor terms:** named subprocessor, DPA, no training on user data, retention limit/zero-retention if available, region, and deletion. Remember that prompt/response logs at the provider are still a data transfer.
- **Treat model output as untrusted:** plain text only, strict length limit, no HTML/Markdown links, no commands/tool calls, no automatic actions; render with a text control that cannot execute markup; rate-limit requests; fall back to local templates on failure.
- **Prompt injection and leakage:** OWASP's LLM Top 10 lists prompt injection (LLM01) and sensitive-information disclosure (LLM02) as core risks; system prompts are not security controls and restrictions can be bypassed [R79]. A malicious roast pack or a crafted app name must never become instructions to the model or trigger tool use. Send only allowlisted fields, never secrets, and keep the model outside any privilege path. If the goal is just funny/harsh roasts, templates are safer and better.

---

## 7. Deliverables

### 7.1 Prioritized v1 security checklist

**P0 — required before daily use or any distribution**

- [ ] Written threat model/data-flow diagram in repo; `SECURITY.md` with private vulnerability reporting; privacy policy with retention, export, and deletion details.
- [ ] Data minimization enforced by schema and tests: no URL/path/query/title fields; extension reduces to registrable domain; skip incognito and intranet/IP hosts by default.
- [ ] SQLCipher with random 256-bit key; key wrapped with user-scope DPAPI (`CRYPTPROTECT_UI_FORBIDDEN`); explicit user-only ACL on LocalAppData data dir; no plaintext fallback or temp spill; WAL/journal encrypted.
- [ ] Core tracker has no network code; updater is a separate DB-free process; no analytics, remote fonts, CDN assets, or crash upload; egress test passes; claims match actual behavior.
- [ ] No admin manifest, service, driver, UIAccess, keyboard/mouse hooks, UIA, CDP/devtools, clipboard reads, audio/mic capture, or screenshots in v1.
- [ ] Extension requests only `storage`, `tabs` (if auto-tracking), `nativeMessaging`; no host permissions for monitoring-only; no content scripts; fixed store IDs; validate `sender`; skip incognito.
- [ ] Native host: `allowed_origins` pinned to published IDs; exact origin check; ≤16 KiB inbound cap; strict typed schema; 4-byte native-endian framing; stdout carries only protocol frames; no DB/network/admin; receive-only; clean uninstall of registry keys.
- [ ] Named pipe (if host forwards events): `FILE_FLAG_FIRST_PIPE_INSTANCE`, current-user-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`, owner-SID check, no impersonation, bounded frames.
- [ ] `WerAddExcludedApplication` for tracker/native host/updater; no custom crash upload; production logs carry stable codes only—never domains, titles, URLs, keys, or payloads.
- [ ] Notifications generic by default; exports encrypted or explicitly confirmed; clipboard never read; temp files under encrypted/ACL'd store.
- [ ] Strict parsing for config, packs, imports, and backups: deny unknown fields, byte/count/length caps, plain-text rendering, no template engine/eval/HTML/links; no auto-apply to an active lock.
- [ ] If auto-update is enabled: Ed25519 signature over canonical manifest with pinned key; version floor/expiry; SHA-256/size; HTTPS fixed host; Authenticode verification of installer; staged rollout; rollback protection; offline update key.
- [ ] All shipped PEs signed with one publisher identity and timestamp; Store MSIX or Artifact Signing/OV; signing keys never in repo or long-lived CI secrets.
- [ ] Repo: 2FA, branch protection, lockfiles, dependency audit in CI, Actions pinned to commit SHAs, read-only `GITHUB_TOKEN`, protected release environment with approval.
- [ ] Uninstall removes DB/keys, autostart, native-host registry keys, WER exclusion, shortcuts, and caches; clean-VM test passes; uninstall is never blocked forever.
- [ ] Stubborn (if included): visible Task Scheduler auto-start, cooldown + typed challenge, HMAC-sealed duplicate lock state, honest bypass documentation, no Task Manager blocking/process killing.

**P1 — required before public/commercial release**

- [ ] MSIX package tested (tray, auto-start, native messaging, uninstall) or signed per-user installer with the same test matrix; winget manifest optional; early-adopter SmartScreen messaging ready.
- [ ] Fuzz tests for native-message, config, pack, and import parsers; tests for retention rollups, tamper detection, update rollback/failure, and uninstall cleanup.
- [ ] SBOM, SHA-256 checksums, source tag/archive, provenance/attestation, documented build steps; PE hardening check (ASLR/DEP/CFG) in CI.
- [ ] Egress test, second-user ACL test, clean-VM install/uninstall test, persistence/startup test, and AV/VirusTotal scan; false-positive submission plan.
- [ ] Privacy policy/ToS/EULA reviewed; store privacy tabs accurate; no unsupported compliance claims; ToS prohibits covert monitoring of others.
- [ ] Update signing drill and key-rotation/certificate-revocation incident plan; security advisory template.
- [ ] Locked tier: separate design/security review before any supervisor service; standard-user daily account + separate admin/partner; no SafeBoot registration, Task Manager blocking, or kernel driver.

**P2 — later maturity**

- [ ] External penetration test/audit before sync, remote LLM roasts, or Locked tier; re-review threat model after any new network/permission/IPC capability.
- [ ] If sync is pursued: E2E design, DPIA, DPA, independent cryptography review, passkeys/2FA, deletion/export tests.
- [ ] Hardware-backed commitment option (FIDO2/NFC tag stored away from PC); TPM-backed key for exports/Locked where available.
- [ ] Bug bounty or vulnerability disclosure program, transparency report, independent reproducible-build verification scripts.

### 7.2 Recommended process and permission model

| Component | Account / integrity | Network | Data and privileges | Start / lifecycle |
|---|---|---|---|---|
| Tray/tracker (`stillontask.exe`) | Standard user, medium IL, `asInvoker` | None | SQLCipher DB + DPAPI-wrapped key; foreground/idle polling; named-pipe server; no admin, hooks, UIA, audio, screenshots, clipboard | Visible per-user logon task (or HKCU Run); single instance; restart on failure |
| Native host (`stillontask-nm.exe`) | Standard user, medium IL, launched by browser | None | No DB; validates frames/schema; pipe client; receive-only | On browser connection; exits when closed; manifest HKCU keys |
| Updater (`stillontask-update.exe`) | Standard user, medium IL | HTTPS to fixed update hosts | No DB; verifies Ed25519 manifest/hash/Authenticode; stages package | On user-triggered check, scheduled check, or manual download |
| Browser extension | Browser sandbox | None | `storage`, `tabs`, `nativeMessaging`; active tab domain + incognito flag only | Service worker; no content scripts, no host permissions for v1 |
| Supervisor service (Locked, deferred) | Least privilege feasible; admin-consented install | None | Policy/status only; no usage DB; no arbitrary command pipe | Only if Locked/partner tier is built and reviewed |

Additional rules: data files under `%LOCALAPPDATA%\StillOnTask\data\` with explicit current-user DACL; binaries under `%LOCALAPPDATA%\Programs\StillOnTask\` (v1) or read-only Program Files/Store; pipe name includes the user SID, no localhost HTTP/WebSocket; no admin action reachable over IPC; no long-lived machine-wide state outside the documented registry keys/task.

### 7.3 Data schema and privacy defaults (summary)

Use the schema in §2.7: `targets`, `limits`, `usage_minute`, `usage_hour`, `usage_day`, `commitments`, `integrity_events`, plus sealed `settings`/`meta`. Defaults: minute detail **2 days**, hourly **30 days**, daily totals **90 days**, hard cap **365**; hard-off for URLs/titles/incognito/telemetry; intranet tracking off; generic notifications; encrypted export default; auto-update if online, separate static signed manifest only; uninstall deletes all data and keys. No raw events, no paths, no page content, no clipboard, no audio.

### 7.4 Things NOT to do

- Do not store full URLs, query strings, page titles, window titles, page content, keystrokes, screenshots, audio, or clipboard contents—anywhere, including logs, crash reports, exports, or notifications.
- Do not use unkeyed hashes of domains as "anonymization," and do not store a hash key beside the hashes.
- Do not call `CryptProtectData` with `CRYPTPROTECT_LOCAL_MACHINE` for user data, or claim DPAPI stops same-user malware.
- Do not enable Chrome/Edge remote debugging (`--remote-debugging-port`, `--remote-debugging-pipe`), ship DevTools enabled in a WebView shell, or request the `debugger` permission.
- Do not use UI Automation/UIAccess, keyboard hooks (`SetWindowsHookEx`), browser history files, cookie DBs, process memory reads, input injection, overlays, or audio capture for tracking.
- Do not run the tray app, browser host, or database as administrator/SYSTEM; no kernel driver, always-elevated UI, LocalSystem service, or `uiAccess` manifest in v1.
- Do not build "protection" that blocks Task Manager, Settings, uninstallers, process-killing, watchdogs, Safe Mode persistence, or shutdown/logoff. It invites AV/PUA flags, violates user control, and is bypassable.
- Do not promise "unbypassable," "tamper-proof," "100% private" with network updates, or "GDPR/CCPA compliant" without a real analysis.
- Do not allow wildcard `allowed_origins`, remote code in the extension, unrestricted WebAccessibleResources, `onMessageExternal`, or unauthenticated localhost APIs.
- Do not give the native host database access, privileged commands, or network access; do not return history/limits to the extension.
- Do not log domains, app names, paths, URLs, keys, or message payloads; do not upload crash dumps; do not ask users to disable Defender or add broad folder exclusions.
- Do not render roast-pack text as HTML/Markdown with links or use a template engine; do not let packs mutate limits, lock state, or privacy settings.
- Do not add accounts, sync, analytics, or remote LLM roasts as a "small update"; each is a new trust boundary requiring a rewritten policy, store disclosures, and security review.
- Do not ship unsigned binaries; do not put Authenticode/update private keys in the repo, environment variables, logs, or long-lived CI secrets; do not let a workflow publish an update manifest without human/offline signing.
- Do not auto-install updates without signature, hash/size, version-floor, expiry, and Authenticode verification; do not trust TLS/GitHub release channel alone.
- Do not silently remove or hide user data on upgrade; do not leave data behind on uninstall; do not delete user-chosen export files on uninstall.
- Do not advertise compatibility with browsers or sites you do not actively track; always show when site tracking is inactive.

---

## References

[R1] OWASP Cheat Sheet Series, "Threat Modeling Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html  
[R2] OWASP Cheat Sheet Series, "Attack Surface Analysis Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Attack_Surface_Analysis_Cheat_Sheet.html  
[R3] Microsoft Learn, "CryptProtectData function (dpapi.h)." https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata  
[R4] Microsoft Learn, "CryptUnprotectData function (dpapi.h)." https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptunprotectdata  
[R5] Zetetic, "SQLCipher Database Key Material and Selection." https://www.zetetic.net/sqlcipher/database-key-material/  
[R6] Zetetic, "SQLCipher Design — Security Approach and Features." https://www.zetetic.net/sqlcipher/design/  
[R7] Chrome for Developers, "Changes to remote debugging switches to improve security" (17 Mar 2025). https://developer.chrome.com/blog/remote-debugging-port  
[R8] Elastic Security Labs, "Katz and Mouse Game: MaaS Infostealers Adapt to Patched Chrome Defenses" (28 Oct 2024). https://www.elastic.co/security-labs/threat-command/katz-and-mouse-game  
[R9] SpecterOps, "Return of the Cookie Monster" (13 Aug 2026). https://specterops.io/blog/2026/08/13/chrome-devtools-protocol-cookie-theft/  
[R10] "The Pitfalls of Hashing for Privacy," IEEE Communications Surveys & Tutorials (2017). https://doi.org/10.1109/comst.2017.2747598  
[R11] "A Privacy Analysis of Google and Yandex Safe Browsing," IEEE/IFIP DSN (2016). https://doi.org/10.1109/dsn.2016.39  
[R12] Microsoft Learn, "Collecting User-Mode Dumps." https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps  
[R13] Microsoft Learn, "WER Settings." https://learn.microsoft.com/en-us/windows/win32/wer/wer-settings  
[R14] Microsoft Learn, "WerAddExcludedApplication function (werapi.h)." https://learn.microsoft.com/en-us/windows/win32/api/werapi/nf-werapi-weraddexcludedapplication  
[R15] Microsoft Learn, "Configure Windows diagnostic data in your organization." https://learn.microsoft.com/en-us/windows/privacy/configure-windows-diagnostic-data-in-your-organization  
[R16] Microsoft Learn, "Dynamic-Link Library Security." https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security  
[R17] Microsoft Learn, "SetDefaultDllDirectories function (libloaderapi.h)." https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-setdefaultdlldirectories  
[R18] Microsoft Learn, "CA5392: Use DefaultDllImportSearchPaths attribute for P/Invokes." https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/ca5392  
[R19] Microsoft Learn, "Inter-process communication with gRPC — Security considerations." https://learn.microsoft.com/en-us/aspnet/core/grpc/interprocess?view=aspnetcore-11.0  
[R20] Microsoft Learn (MSDN Magazine archive), "Protect Your Apps and User Info with Defensive Coding Techniques." https://learn.microsoft.com/en-us/archive/msdn-magazine/2004/november/protect-your-apps-and-user-info-with-defensive-coding-techniques  
[R21] OWASP Cheat Sheet Series, "Logging Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html  
[R22] Chrome for Developers, "Native messaging." https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging  
[R23] "The Native Menace: Host-to-Browser Cross-Boundary Attacks via Native Messaging," arXiv:2611.04291 (3 Nov 2026). https://arxiv.org/html/2611.04291  
[R24] Microsoft Learn, "Native messaging" (Microsoft Edge extensions). https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging  
[R25] MDN, "Native manifests." https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests  
[R26] Microsoft Learn, "GetLastInputInfo function (winuser.h)." https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo  
[R27] Microsoft Learn, "LowLevelKeyboardProc callback function." https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc  
[R28] Microsoft Learn, "Security Considerations for Assistive Technologies." https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview  
[R29] Akamai Security Research, "Teaching an Old Framework New Tricks: The Dangers of Windows UI Automation" (11 Dec 2024). https://www.akamai.com/blog/security-research/windows-ui-automation-attack-technique-evades-edr  
[R30] Cold Turkey, "User Guide." https://getcoldturkey.com/support/user-guide/  
[R31] Freedom Help Center, "Locked Mode." https://support.freedom.to/en/articles/1802927-locked-mode  
[R32] Freedom Help Center, "How to prevent uninstallation of the Freedom app." https://support.freedom.to/en/articles/6116638-how-to-prevent-uninstallation-of-the-freedom-app  
[R33] SelfControl, GitHub repository and source (`Daemon/SCDaemon.m`, `Daemon/SCDaemonBlockMethods.m`, issues). https://github.com/selfcontrolapp/selfcontrol  
[R34] FocusMe, "Windows" documentation. https://docs.focusme.com/platforms/windows/  
[R35] NBC News Select, "Brick App Blocker Review: We Tried it for Two Weeks" (19 Feb 2026). https://www.nbcnews.com/select/shopping/brick-phone-app-blocker-review-rcna259740  
[R36] The Verge, "I tried 'Bricking' my phone to fix my brain" (2 Aug 2025). https://www.theverge.com/column/717498/brick-phone-screen-time-apps  
[R37] Microsoft Learn, "About Services." https://learn.microsoft.com/en-us/windows/win32/services/about-services  
[R38] Microsoft Learn, "Security Contexts for Tasks." https://learn.microsoft.com/en-us/windows/win32/taskschd/security-contexts-for-running-tasks  
[R39] Microsoft Learn, "Task Security Hardening." https://learn.microsoft.com/en-us/windows/win32/taskschd/task-security-hardening  
[R40] Microsoft Learn, "How Microsoft identifies malware and potentially unwanted applications." https://learn.microsoft.com/en-us/defender-xdr/criteria  
[R41] Microsoft Learn, "Code signing options for Windows app developers." https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options  
[R42] Microsoft Azure, "Artifact Signing — Pricing." https://azure.microsoft.com/en-us/pricing/details/artifact-signing/  
[R43] Microsoft Learn, "SmartScreen reputation for Windows app developers." https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation  
[R44] Microsoft Learn, "MSIX containerization overview." https://learn.microsoft.com/en-us/windows/msix/msix-containerization-overview  
[R45] Microsoft Learn, "MSIX AppContainer apps." https://learn.microsoft.com/en-us/windows/msix/msix-container  
[R46] Microsoft Learn, "App capability declarations." https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations  
[R47] The Update Framework (TUF), "Security." https://theupdateframework.com/docs/security/  
[R48] The Update Framework, "The Update Framework Specification." https://theupdateframework.github.io/specification/latest/  
[R49] npm Docs, "Trusted publishing for npm packages." https://docs.npmjs.com/trusted-publishers/  
[R50] Corgea, "Miasma poisoned Red Hat Cloud Services npm packages through trusted publishing" (2 Jun 2026). https://corgea.com/research/redhat-cloud-services-npm-miasma-shai-hulud-worm  
[R51] The rustc book, "Exploit Mitigations." https://doc.rust-lang.org/stable/rustc/exploit-mitigations.html  
[R52] Microsoft Learn, "Control Flow Guard for platform security." https://learn.microsoft.com/en-us/windows/win32/secbp/control-flow-guard  
[R53] Microsoft Security Response Center, "Control Flow Guard for Clang/LLVM and Rust" (17 Aug 2020). https://www.microsoft.com/en-us/msrc/blog/2020/08/control-flow-guard-for-clang-llvm-and-rust  
[R54] The rustc book, "Codegen options — `control-flow-guard`." https://doc.rust-lang.org/rustc/codegen-options/index.html  
[R55] OWASP Cheat Sheet Series, "Deserialization Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Deserialization_Cheat_Sheet.html  
[R56] OWASP Cheat Sheet Series, "Path Traversal Prevention Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Path_Traversal_Prevention_Cheat_Sheet.html  
[R57] OWASP Cheat Sheet Series, "Input Validation Cheat Sheet." https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html  
[R58] Chrome for Developers, "Permissions" (permissions list and warnings). https://developer.chrome.com/docs/extensions/reference/permissions-list  
[R59] Chrome for Developers, "The 'activeTab' permission." https://developer.chrome.com/docs/extensions/develop/concepts/activeTab  
[R60] Chrome for Developers, "Declare permissions." https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions  
[R61] Chrome for Developers, "Permission warning guidelines." https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings  
[R62] Chrome Web Store, "Limited Use." https://developer.chrome.com/docs/webstore/program-policies/limited-use  
[R63] Chrome Web Store, "Privacy Policies." https://developer.chrome.com/docs/webstore/program-policies/privacy  
[R64] Chrome for Developers, "Chrome Web Store policy updates: Enhancing user privacy and platform integrity" (1 Jul 2026). https://developer.chrome.com/blog/cws-policy-updates-2026  
[R65] Chrome Web Store, "Updated Privacy Policy & Secure Handling Requirements" (User Data FAQ). https://developer.chrome.com/docs/webstore/program-policies/user-data-faq  
[R66] Microsoft Learn, "Microsoft Store Policies" (version 7.20, effective 22 Oct 2026). https://learn.microsoft.com/en-us/windows/apps/publish/store-policies  
[R67] Microsoft Learn, "Privacy policy and support info for MSIX app." https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info  
[R68] European Data Protection Board, "Guidelines 01/2020 on processing personal data in the context of connected vehicles and mobility related applications." https://www.edpb.europa.eu/documents/guideline/guidelines-012020-on-processing-personal-data-in-the-context-of-connected_en  
[R69] Regulation (EU) 2016/679 (GDPR), EUR-Lex. https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng  
[R70] CNIL, "Recommendation on mobile applications" (Deliberation No. 2025-024, 27 Mar 2025). https://cnil.fr/sites/default/files/2025-05/recommendation-mobiles-app.pdf  
[R71] UK ICO, "Right to erasure." https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-to-erasure  
[R72] UK ICO, "Data protection by design and by default." https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/accountability-and-governance/guide-to-accountability-and-governance/data-protection-by-design-and-by-default  
[R73] California Privacy Protection Agency, "Frequently Asked Questions (FAQs)." https://cppa.ca.gov/faq  
[R74] California Civil Code § 1798.140 (CCPA definitions), California Legislative Information. https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=CIV&sectionNum=1798.140.  
[R75] Electronic Frontier Foundation, "Inside the Invasive, Secretive 'Bossware' Tracking Workers" (30 Jun 2020). https://www.eff.org/deeplinks/2020/06/inside-invasive-secretive-bossware-tracking-workers  
[R76] Electronic Frontier Foundation, "EFF Agrees With the NLRB: Workers Need Protection Against Bossware" (14 Dec 2022). https://www.eff.org/deeplinks/2022/12/eff-agrees-nlrb-workers-need-protection-against-bossware  
[R77] U.S. eCFR, "16 CFR Part 312 — Children's Online Privacy Protection Rule." https://www.ecfr.gov/current/title-16/part-312  
[R78] Federal Register, "Children's Online Privacy Protection Rule" (22 Apr 2025). https://www.federalregister.gov/documents/2025/04/22/2025-05904/childrens-online-privacy-protection-rule  
[R79] OWASP GenAI Security Project, "Top 10 for LLM Applications 2025" (LLM01 Prompt Injection; LLM02 Sensitive Information Disclosure). https://genai.owasp.org/llm-top-10/  
[R80] ActivityWatch Forum, "Windows Defender alert" (false-positive reports and discussion). https://forum.activitywatch.net/t/windows-defender-alert/82  
[R81] Mouse Jiggler, GitHub issue #101, "Antivirus detects Mouse Jiggler as some type of trojan or other malware." https://github.com/arkane-systems/mousejiggler/issues/101  
[R82] OWASP MASWE-0030, "Improper Use of the Clipboard." https://mas.owasp.org/MASWE/MASVS-PLATFORM/MASWE-0030/  
[R83] Microsoft Learn Q&A, "Artifact Signing" eligibility and subscription requirements (30 Sep 2026). https://learn.microsoft.com/en-us/answers/questions/6020935/artifact-signing  

