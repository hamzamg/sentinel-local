# Threat Model — Sentinel Local

**Method:** asset/trust-boundary analysis with STRIDE-style review.  
**Last reviewed:** 2026-11-24.

## 1. Assets

1. **Endpoint integrity** — the Windows host and its security controls must not be weakened by Sentinel Local.
2. **Telemetry integrity** — process, network, persistence and event data must be accurate, attributable and not silently lost.
3. **Local privacy** — command lines, paths, user names and network endpoints may be sensitive.
4. **User trust** — alerts and reports must not overstate certainty.
5. **Application data** — SQLite database, reports, exports, logs and baseline approvals.
6. **Application code** — Rust backend, WebView bundle, rule files and dependencies.

## 2. Adversaries and threats

| Actor / threat | Goal | Relevance |
|---|---|---|
| Malicious local process (unprivileged) | Persist, connect out, evade snapshots | High — the monitored scenario |
| Compromised user account | Modify startup/tasks, clear user-visible evidence | High |
| Local administrator / kernel malware | Disable logging, tamper with drivers | Detectable only partially; out of scope to prevent |
| Another local user | Read Sentinel data or inject UI content | Medium — per-user LocalAppData, no network listener |
| Supply-chain attacker | Malicious dependency or update | Medium — lockfiles, review, no auto-update in v1 |
| WebView compromise via rendered content | Execute privileged commands | High-impact but constrained by typed IPC, no shell |
| Physical access | Read local evidence, alter DB | Medium — no full-disk encryption claim; app cannot solve |
| Accidental misuse | Bulk-trust baseline, ignore warnings | Medium — UI copy, explicit trust reasons |

## 3. Trust boundaries

```text
[Windows kernel / event sources]  (higher trust, but not assumed incorruptible)
        │ read-only APIs / fixed PowerShell adapters
[Rust collector + normalizer]     (trusted application core)
        │ parameterized SQL / typed models
[(SQLite/WAL) local database]     (integrity depends on OS account + file ACLs)
        │ allowlisted Tauri commands
[Rust command layer]              (validates every input)
        │ typed JSON
[WebView UI]                      (least trusted application layer)
```

- The WebView never receives raw handles, shell access, SQL or arbitrary file paths.
- Data from Windows, Sysmon and PowerShell is **untrusted input**: XML fields, process names, command lines and task arguments are parsed defensively, length-limited, escaped in the UI and redacted.
- Rule files are local configuration, but are still schema-validated and bounded (no code execution, no `eval`).

## 4. STRIDE review

| Category | Threat | Mitigation |
|---|---|---|
| Spoofing | A process reuses a name/PID to look familiar | Identity = PID + creation time + path (and GUID when Sysmon exists); no name-only trust |
| Tampering | Event log cleared / audit policy changed | High-severity rules for 1102/4719 when readable; explicit coverage warnings |
| Tampering | Database modified locally | WAL + transactions + audit log; local admin can still alter files (documented) |
| Repudiation | User denies trust/alert action | `audit_log` records alert transitions and baseline approvals |
| Information disclosure | Command lines contain tokens/passwords | Secret-pattern redaction before storage/display/export; no memory/keyboard/screen capture |
| Information disclosure | Telemetry sent to Internet | No network client in the product; no remote content; CSP blocks remote origins |
| Denial of service | Log flood / collector queue saturation | Bounded queues, backpressure counters, retention, dedup, rule rate limits |
| Elevation of privilege | WebView invokes arbitrary executable | No shell plugin; command allowlist; no path/command input |
| Elevation of privilege | Malicious rule file executes code | Declarative TOML only; validated schema |
| Elevation of privilege | App requests admin by default | Standard user; elevation only as an explicit, documented future option |

## 5. High-risk scenarios and expected behavior

### A. New unsigned binary in `%TEMP%` starts a network connection

Observed as a new process fact with `path_scope = temp`, `signature = unsigned/unknown`, then network facts tied to the same PID/creation time. Rules may produce an `Unusual`/`Suspicious` alert with evidence and confidence. The app does **not** call it malware or kill it.

### B. New Run key points to a user-writable path

Detected by startup snapshot diff if the entry is new after the baseline. The alert includes old/new values (redacted) and the path classification. A legitimate portable app can trigger this; false-positive notes are shown.

### C. Security log is unreadable

The source health page shows `Unauthorized`, the coverage matrix marks logon/audit events unavailable, and the Overview does not claim full monitoring. No Windows policy is changed automatically.

### D. Sysmon channel unreadable

The Sysmon service/driver can be running while the standard user cannot read its
Operational channel. Process/network collection remains snapshot-based. The app
displays `Unauthorized` and lowers confidence for correlation rules that depend
on those event streams; it does not claim event coverage from service state alone.

### E. Alert flood

Duplicate key = rule + entity + stable context. Repeats within the dedup window update last-seen/evidence count instead of creating new alerts. Per-rule rate limiting prevents unbounded growth.

## 6. Out of scope / cannot be detected reliably

- Kernel-mode rootkits and firmware implants.
- Fileless malware that never creates a process, service, task, startup entry or network endpoint visible to snapshots.
- Command lines not exposed by the OS without reading another process's memory (we do not do that).
- Packet payloads, TLS content, DNS contents without Sysmon.
- Attacks completed and fully cleaned up between snapshots.
- Attribution of an action to a human actor.
- Proof that a machine is not compromised.

## 7. Residual risks

1. Polling gaps are inherent. The UI states this rather than hiding it.
2. Standard-user runtime cannot read the Security log. The user may approve elevation later.
3. Local administrators can edit the database and logs. The application is not a tamper-proof evidence vault.
4. Defender history may include stale or unrelated PUA records. The app treats them as context, not proof.
5. The first baseline is unreviewed. Bulk trust would weaken detection; the UI requires a reason per approval.
6. Tauri/WebView2 and third-party crates add supply-chain risk. Dependencies are locked and reviewed; no auto-update in v1.
