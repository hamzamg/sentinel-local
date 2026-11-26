# User Guide

## The short version

Sentinel Local shows what it can observe on this endpoint, why a rule matched,
and what it cannot see. A finding is **not** proof of compromise. Review the
evidence, the confidence and the false-positive notes before acting.

The application is read-only by default: it never kills, deletes, quarantines,
disables or automatically changes Windows security settings. The only exception
is the explicit, elevated coverage approval flow described under Settings; it
uses fixed commands and the exact confirmation phrase.

## Pages

### Overview

Shows monitoring status, the number of active processes/endpoints/services/tasks/
drivers, open alerts by severity, Defender and firewall posture, source health,
baseline status and the latest timeline entries. Warnings explain missing
coverage (Sysmon channel unauthorized, Security log unreadable, monitoring paused).

### Processes

Current process snapshot. Use search and path-scope filters. Open a row to see:

- path, parent PID, user, session and creation time;
- redacted command line;
- Authenticode status and publisher/signer when available;
- SHA-256 (on request);
- related network endpoints and alerts.

Buttons "Hash file" and "Verify signature" read the file; they do not execute it.
An unsigned file is not automatically malicious.

### Network

TCP/UDP endpoints with owning process, local/remote address, state, session
count and first/last seen. "External only" is a heuristic based on private,
loopback and link-local ranges. It is not a reputation verdict. No packet
payloads are collected.

### Services / Startup / Scheduled tasks / Drivers

Snapshot inventories. "New" means the item was not in the reviewed baseline or
is currently flagged as new; review it in context. Task arguments and service
arguments are redacted/hidden. Shortcut `.lnk` targets are resolved through the
read-only Windows Shell API when available; a missing target or blocked COM call
remains `Unknown` rather than being guessed.

### Event timeline

Normalized Windows/Sysmon events with channel, provider, event ID, level and
redacted fields. Use the time range and filters to investigate. Security events
appear only if the Security log is readable (typically requires elevation or
Event Log Readers membership).

### Reports

Daily and weekly reports are Markdown. **Preview** renders headings, lists, code
and GFM tables in a lazy-loaded safe renderer; raw HTML is not enabled.

### Alerts

Alerts are explainable findings, not convictions. Each includes:

- rule ID/name, severity, confidence and 0–100 score with contributions;
- why it was flagged and what the evidence shows;
- false-positive considerations and investigation steps;
- evidence timeline and related entity;
- status and analyst notes;
- evidence export with a preview step.

Statuses: New → Acknowledged → Investigating → Resolved / False positive.
Resolving an alert does not change anything on Windows. Exporting evidence writes
a JSON file under `...\exports`. When the notification threshold is met, the
Windows toast contains only the title and a short explanation. Clicking it brings
the window forward; the app then opens the matching alert by id. Toast delivery and
the test-notification action were verified on this workstation; the click handoff
remains E2E-tested, so confirm it once on each new deployment.

### Investigations

Derived from open high/critical alerts. Use it as a starting point; the
underlying evidence and notes remain on the alert.

### Reports

Daily and weekly Markdown + JSON files. "Generate daily/weekly" writes a report
for the selected/current period. Today's daily report is refreshed by the
scheduler while the app runs. Reports are local files; nothing is uploaded.

### Data sources & health

Shows each source's state, last success, last error, coverage note, checkpoints
and gap counts. Useful states:

- **Healthy** — recent read succeeded.
- **Degraded** — partial read or normalization errors.
- **Unauthorized** — Security log needs elevation/Event Log Readers.
- **Disabled** — channel is disabled (e.g., Task Scheduler Operational).
- **Unavailable** — source does not exist.
- **Unauthorized** — source exists but the current account cannot read it (e.g., Sysmon/Security channel).
- **Error** — adapter/DB/API failure.

The database integrity check is informational; it does not repair the database.

### Settings

Settings is organized into deep-linked tabs:

- **General** — pause monitoring, notification threshold, retention, reports and
  the launch-at-login note. Notifications never contain command lines or secrets.
- **Collection** — process, network, service, persistence, Defender and event-poll
  intervals.
- **Appearance** — language (English/العربية), theme (light/dark/system).
- **Detection rules** — local TOML path and an enabled switch per rule. The
  switch changes only the local copy and reloads immediately.
- **Coverage & approvals** — admin session status, a visible **Restart as
  administrator** button, Sysmon/Security readability, Task Scheduler channel and
  audit-policy switches. Live status is shown when the session is elevated, and
  every change is retained in an append-only history with before/after state.
  A test-notification button helps verify the Windows toast handoff.
- **Baseline** — select an item, give a **specific reason**, optionally set
  expiry, and approve. Wildcard/bulk trust is rejected.
- **Data & backup** — local paths, database backup, backup listing and restore,
  diagnostics export and a shortcut to the privacy policy. Restore requires the
  exact phrase `RESTORE LOCAL BACKUP`, creates a safety copy first, replaces the
  live database and restarts the application.
- **Audit log** — local record of rule toggles, coverage changes and privileged
  actions.

Coverage changes require an elevated session, the exact confirmation phrase and
are written to the audit log; audit changes write an `auditpol` backup first.
Sysmon/Security channel read access also requires the elevated session. Tables
provide page sizes 10/20/30/50/100; the baseline list, reports, health lists and
audit log do too.

### About and the sidebar

The **About** item at the bottom of the sidebar opens four tabs:

- **About** — version, local data folder, current session and safety boundaries.
- **Privacy** — local-only data, redaction, retention, backups and no network
  egress.
- **Terms** — plain-language terms and the observational-monitoring limit.
- **Admin guide** — a short library for Security/Sysmon channel access, the Task
  Scheduler channel, audit-policy subcategories and restarting as administrator.

The sidebar collapses to an icon rail with its own toggle. Collapsed nav items
show a custom tooltip. The nav scrolls independently so the baseline footer stays
visible; expanded and collapsed layouts both keep Settings and About reachable.

## Reading severity and confidence

| Severity | Meaning |
|---|---|
| Informational | Context only |
| Low | Unusual but weak/ambiguous |
| Medium | Warrants review |
| High | Strong indicator or correlated behavior |
| Critical | Multiple strong indicators (rare; rules cap their severity) |

Confidence is lowered when the evidence is snapshot-only and the Sysmon channel is unreadable.
Scores explain contributions; they are not probabilities.

## Baseline

The first snapshot is labelled **Initial / Unreviewed**, not Trusted. Approval is
per item and requires a reason. A trusted item suppresses rule hits for that
entity; this is deliberate and should be used only after verification. Trusted
items expire when an expiry is set.

## What to do with an alert

1. Read "Why it was flagged" and the score breakdown.
2. Check the false-positive notes.
3. Compare the image path, signer, parent process, user and network endpoint.
4. Confirm with the user/administrator whether the activity was expected.
5. Add a note describing what you verified.
6. Acknowledge/Investigate, then Resolve or mark False positive.
7. Export the evidence before destructive changes if an incident is real.

Do **not** disable Defender, delete files, or stop services as a first response
based only on this tool.

## Keyboard and accessibility

- Tab/Shift+Tab moves through controls; focus rings are visible.
- Enter/Space opens table rows.
- Escape closes drawers/modals.
- Drawers and modals use dialog semantics.
- RTL/LTR is applied at the document root; tables and code use safe wrapping.
- Reduced-motion preferences are respected.

## Limits

- Snapshot polling can miss very short processes/connections.
- Without Sysmon or elevated/read permission, there are no process-create/network-connect/registry events. An elevated read-only run verified Sysmon ingestion.
- The Security log is unreadable as a standard user; elevated read-only verification succeeded. The default unelevated run reports `Unauthorized`.
- Task Scheduler Operational is now enabled and readable on this host; task snapshots remain active as a fallback.
- No packet capture, TLS inspection, memory scanning or kernel rootkit coverage.
- The local database is not encrypted and is not a tamper-evident vault.
