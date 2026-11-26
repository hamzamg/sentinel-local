# Detection Rules — Sentinel Local

Rules are declarative TOML files in `config/detection-rules/`. They are loaded at startup, schema-validated, and stored with a content hash. No rule can execute code.

## 1. Rule schema

```toml
id = "SL-0001"
name = "Short human title"
description = "What is observed and why it may matter."
severity = "medium"            # informational | low | medium | high | critical
confidence = "medium"          # low | medium | high
base_score = 32                # 0-100 contribution before modifiers
enabled = true
version = 1
data_sources = ["process"]
event_kinds = ["process_created"]
false_positive_notes = "..."
recommended_investigation = ["..."]
mitre_attack = ["T1204"]       # only when a documented mapping exists

[match]
path_scopes = ["temp", "appdata", "downloads", "public", "programdata", "user_profile"]
signature_statuses = ["unsigned", "invalid", "unknown"]
exclude_system_paths = true
min_indicators = 2
command_line_contains = []
command_line_indicators = []
command_line_min = 0
require_external = false
require_repeated = false
min_session_count = 0
new_since_baseline = false

[correlation]                  # optional
sequence = []
window_seconds = 0
group_by = "entity_key"
threshold = 0
```

Supported match fields are deliberately small:

- `path_scopes`: `windows`, `program_files`, `user_profile`, `temp`, `appdata`, `downloads`, `public`, `programdata`, `driver_store`, `other`.
- `signature_statuses`: `valid`, `unsigned`, `invalid`, `unknown`.
- `names`, `exclude_names`: case-insensitive process/task/service names.
- `command_line_contains`: required lowercase substrings after redaction.
- `command_line_indicators` + `command_line_min`: count multiple independent command-line indicators.
- `accounts`: service/task principals (substring match against account/user).
- `event_ids`: native event IDs.
- `min_indicators`: number of independent suspicious attributes required.
- `new_since_baseline`: only fire for entities absent from the reviewed baseline.
- `require_external`, `require_repeated`, `min_session_count`: network behavior.

Score modifiers (applied after a match, each recorded in `score_contributions`):

| Modifier | Points |
|---|---|
| User-writable path | +8 |
| Unsigned or invalid signature | +10 |
| Signature unavailable | +4 |
| External (non-loopback, non-private) destination | +6 |
| Repeated connection | +5 |
| Sensitive account (SYSTEM / LOCAL SERVICE / NETWORK SERVICE) | +12 |
| Security control interaction | +15 |

Severity mapping: `0–19 informational`, `20–39 low`, `40–59 medium`, `60–79 high`, `80–100 critical`. A rule's declared severity caps the alert severity so a single low-confidence indicator cannot produce `Critical`.

## 2. Initial rule set

| ID | Name | Logic (summary) | Severity / confidence | Key false positives | MITRE |
|---|---|---|---|---|---|
| SL-0001 | New executable from user-writable path | New process; path scope user-writable; signature unsigned/invalid/unknown; not a known system path | Medium / medium | Portable apps, developer tools, installers | T1204 |
| SL-0002 | New persistence from user-writable path | New service **or** scheduled task whose executable is user-writable or unsigned | Medium / medium | Updaters, vendor agents, portable task runners | T1543.003, T1053.005 |
| SL-0003 | Startup change after new executable | New Run/RunOnce/Startup entry correlated with a new process in the previous 10 minutes | Medium / medium | Installers/updaters configuring auto-start | T1547.001 |
| SL-0004 | Unusual scripting command line | PowerShell/WSH/HTA process with encoded/obfuscated/download indicators (≥2 indicators) | Medium / medium | Legitimate admin scripts, installers, Intune | T1059.001 |
| SL-0005 | Repeated external connection | Unknown-signer process connects to the same external endpoint ≥5 times with low interval variance | Medium / low-medium | Telemetry, sync clients, chat apps | T1071.001 |
| SL-0006 | New executable in startup or service path | New startup entry/service pointing at a user-writable path or a new unsigned binary | Low / low-medium | Portable apps, user-installed services | T1547.001 |
| SL-0007 | Sensitive-account service from unusual path | New service running as SYSTEM/NetworkService/LocalService with a user-writable path or invalid signature | High / medium | Legitimate third-party services installed under Program Files are excluded | T1543.003 |
| SL-0008 | Security control service change | New/changed service for Defender, EventLog, Sysmon, or a monitoring channel-related service | High / medium | Windows servicing, approved endpoint tools | T1562.001 |
| SL-0009 | Repeated failed logons | ≥5 security 4625 events for the same account within 10 minutes | Medium / medium | User mistyping, stale credentials, service accounts | T1110.001 |
| SL-0010 | Security log cleared / audit policy changed | Security 1102 or 4719, or System log-cleared event | High / high | Authorized administrative maintenance | T1070.001, T1562.002 |
| SL-0011 | New or unusual driver | New driver outside DriverStore/System32 drivers, or invalid signature, or user-writable path | Medium / medium | Vendor driver installs, hardware utilities | T1543 (context only) |
| SL-0012 | Correlated process → persistence → network chain | Same entity/path: new user-writable process, then startup/task persistence, then external connection within 15 minutes | High / medium | Software installers and updaters can produce all three | T1204, T1547, T1071 |

`SL-0011` intentionally does **not** map to a kernel-level ATT&CK technique unless the evidence supports it. The MITRE column is explanatory context, not proof.

## 3. Correlation

- Group by `entity_key`: process GUID when available, otherwise normalized image path; fall back to `pid:creation_time`.
- Sequence stages must occur in order within the declared window (default 15 minutes).
- The alert records each stage's event/fact ID and timestamp. Missing stages are shown as gaps, not guessed.
- Without readable Sysmon events, process-created and network-connected facts come from snapshots; the UI labels the confidence as snapshot-limited.
- Repeated connections use first-seen/last-seen and observed repeat count; they do not claim the process is malicious.

## 4. Deduplication and suppression

- Dedup key: rule + entity + stable context (`remote endpoint` for network rules, task path for tasks, account for logons).
- An open alert within 6 hours is updated (last-seen, evidence count, score if higher) instead of duplicated.
- A resolved/false-positive alert can be re-opened by new evidence; it creates a fresh alert with a link to the prior one.
- Trusted items require a written reason and expire by default after 90 days. Broad wildcard trust is rejected.
- Rate limit: 20 new alerts per rule per hour; excess is counted and reported in health. It is not silently discarded.

## 5. Explainability contract

Every alert includes:

1. Rule ID, version and name.
2. Score with each contribution.
3. Confidence and its reason (e.g., "snapshot-based, Sysmon channel unavailable").
4. Evidence list with timestamps and redacted fields.
5. False-positive notes from the rule.
6. Recommended investigation steps.
7. A clear statement of what the evidence does **not** prove.

No alert text uses "infected", "hacked" or "malware confirmed" unless external evidence explicitly supports it. Use `Observed`, `Unusual`, `Suspicious`, `High confidence`, `Confirmed by external evidence`.
